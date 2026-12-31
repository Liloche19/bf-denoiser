//! Single-image Poisson-Gaussian noise estimation.
//!
//! Estimates the Poisson-Gaussian noise model `variance = gain * signal +
//! read_variance` of each CFA channel independently from one image, in the
//! spirit of the Poissonian-Gaussian noise modeling and fitting method of
//! A. Foi, M. Trimeche, V. Katkovnik and K. Egiazarian, "Practical
//! Poissonian-Gaussian noise modeling and fitting for single-image raw-data",
//! IEEE Transactions on Image Processing, 17(10), 2008.
//!
//! Each channel plane is estimated independently in normalised units (0 =
//! black, 1 = white):
//!
//! 1. Each plane is covered by 2x2 Haar cells `(ll, hh, hl, lh)`. For
//!    independent noise of variance `v`, the three detail coefficients have
//!    variance `v` because the transform is orthonormal, and `hh` cancels row
//!    and column offsets and linear gradients.
//! 2. The cells are grouped into non-overlapping 8x8-cell (16x16-pixel)
//!    blocks tiled from the top-left, dropping incomplete blocks at the right
//!    and bottom edges. A block is discarded if any of its 256 pixels reaches
//!    98% of white. For every remaining block the mean `mu` of the 64 `ll`
//!    values and the detail energy `sum(hh^2) + sum((hl - mean(hl))^2) +
//!    sum((lh - mean(lh))^2)` are accumulated. Centring `hl` and `lh` per
//!    block removes smooth gradients, as `hh` does by construction. The
//!    energy has 190 degrees of freedom (`64 + 63 + 63`) and estimates the
//!    noise variance unbiasedly even for Poisson-skewed, heteroscedastic
//!    low-signal blocks, where a pooled median of `|hh|` is biased low.
//! 3. For a pass, the selected blocks are sorted by `(mu, block index)` and
//!    split into `K = min(16, n / 50)` groups of consecutive blocks with sizes
//!    as equal as possible (the first `n % K` groups get one extra block).
//!    Each group yields one level: its mean signal `m` and variance `v`, the
//!    mean block detail energy divided by 190.
//! 4. The model `v = read_variance + gain * m` is fitted by weighted least
//!    squares with weights `1 / v^2`, using closed-form 2x2 normal equations
//!    in `f64`. If every level variance is zero, the channel has no measurable
//!    noise.
//! 5. Pass 1 uses every unclipped block. Passes 2 and 3 additionally require
//!    the block's mean detail variance to be below 1.3 times the previous
//!    pass's model `read_variance + gain * mu`, floored at the previous pass's
//!    smallest positive level variance. A pass with fewer than three level
//!    sets keeps the previous pass's fit. Testing the combined detail energy
//!    also rejects diagonal checkerboard textures whose energy aliases into
//!    `hh` and vanishes from `hl` and `lh`.
//! 6. The final fitted gain and intercept are clamped to at least zero. A
//!    negative intercept, which occurs when the darkest smooth areas are far
//!    brighter than black, is reported as zero; if both clamp to zero the
//!    channel has no measurable noise.

use crate::model::{ChannelNoise, NoiseError, NoiseModel};
use crate::mosaic::Channel;
use crate::planes::{Plane, Planes};
use crate::usize_to_f64;

/// Sample level at or above which a pixel is treated as clipped, 98% of white.
const CLIP_LEVEL: f32 = 0.98;
/// Haar cells along each side of a block.
const CELLS_PER_SIDE: usize = 8;
/// Plane pixels along each side of a block.
const BLOCK_PIXELS: usize = CELLS_PER_SIDE * 2;
/// Haar cells in one block.
const CELLS_PER_BLOCK: usize = CELLS_PER_SIDE * CELLS_PER_SIDE;
/// Degrees of freedom of the three centred Haar detail coefficients per cell.
const DETAIL_DEGREES: usize = CELLS_PER_BLOCK + (CELLS_PER_BLOCK - 1) * 2;
/// Blocks grouped into one noise level set.
const BLOCKS_PER_LEVEL: usize = 50;
/// Maximum number of level sets.
const MAX_LEVELS: usize = 16;
/// Minimum number of level sets needed to fit gain and read variance.
const MIN_LEVELS: usize = 3;
/// Minimum number of usable blocks for the minimum number of level sets.
const MIN_BLOCKS: usize = MIN_LEVELS * BLOCKS_PER_LEVEL;
/// Variance threshold relative to the current model for rejecting edge blocks.
const EDGE_LIMIT: f64 = 1.3;

/// Result of estimating the sensor noise of one image.
#[derive(Debug, Clone, PartialEq)]
pub struct NoiseEstimate {
    model: NoiseModel,
    signal_ranges: [(f64, f64); 4],
    levels: [usize; 4],
}

impl NoiseEstimate {
    /// Returns the fitted noise model of all four CFA channels.
    pub fn model(&self) -> &NoiseModel {
        &self.model
    }

    /// Returns the lowest and highest level mean used in the final fit of `channel`.
    pub fn signal_range(&self, channel: Channel) -> (f64, f64) {
        self.signal_ranges[channel.index()]
    }

    /// Returns the number of level sets used in the final fit of `channel`.
    pub fn levels(&self, channel: Channel) -> usize {
        self.levels[channel.index()]
    }
}

/// Estimates the noise model of every channel of `planes`.
///
/// # Errors
///
/// Returns [`NoiseError::TooFewBlocks`] if a channel has fewer than 150 usable
/// 16x16 blocks, [`NoiseError::NoNoise`] if the image has no measurable noise
/// in a channel, or [`NoiseError::InvalidModel`] if the fitted parameters are
/// not finite.
pub fn estimate_noise(planes: &Planes) -> Result<NoiseEstimate, NoiseError> {
    let mut channels = Vec::with_capacity(Channel::ALL.len());
    let mut signal_ranges = [(0.0, 0.0); 4];
    let mut levels = [0; 4];
    let mut blocks = Vec::new();
    for channel in Channel::ALL {
        let estimate = estimate_channel(channel, planes.get(channel), &mut blocks)?;
        let index = channel.index();
        channels.push(estimate.noise);
        signal_ranges[index] = estimate.signal_range;
        levels[index] = estimate.levels;
    }
    let channels: [ChannelNoise; 4] =
        channels.try_into().map_err(|_| NoiseError::InvalidModel {
            reason: "expected one noise estimate per channel",
        })?;
    Ok(NoiseEstimate {
        model: NoiseModel::new(channels),
        signal_ranges,
        levels,
    })
}

struct Block {
    mu: f64,
    sum_sq: f64,
}

struct ChannelEstimate {
    noise: ChannelNoise,
    signal_range: (f64, f64),
    levels: usize,
}

#[derive(Clone, Copy)]
struct Fit {
    gain: f64,
    read_variance: f64,
    min_positive_variance: f64,
    signal_range: (f64, f64),
    levels: usize,
}

fn estimate_channel(
    channel: Channel,
    plane: &Plane,
    blocks: &mut Vec<Block>,
) -> Result<ChannelEstimate, NoiseError> {
    collect_blocks(plane, blocks);
    let mut order: Vec<usize> = (0..blocks.len()).collect();
    order.sort_unstable_by(|&a, &b| blocks[a].mu.total_cmp(&blocks[b].mu).then(a.cmp(&b)));

    if order.len() < MIN_BLOCKS {
        return Err(NoiseError::TooFewBlocks {
            channel,
            usable: order.len(),
        });
    }
    let mut current = fit_levels(&order, blocks).ok_or(NoiseError::NoNoise { channel })?;

    let mut selected = Vec::with_capacity(order.len());
    let detail_degrees = usize_to_f64(DETAIL_DEGREES);
    for _ in 0..2 {
        let intercept = current.read_variance;
        let gain = current.gain;
        let floor = current.min_positive_variance;
        selected.clear();
        for &index in &order {
            let block = &blocks[index];
            let model = (intercept + gain * block.mu).max(floor);
            let limit = EDGE_LIMIT * model;
            let variance = block.sum_sq / detail_degrees;
            if variance < limit {
                selected.push(index);
            }
        }
        if selected.len() < MIN_BLOCKS {
            continue;
        }
        if let Some(fit) = fit_levels(&selected, blocks) {
            current = fit;
        }
    }

    let gain = current.gain.max(0.0);
    let read_variance = current.read_variance.max(0.0);
    if gain == 0.0 && read_variance == 0.0 {
        return Err(NoiseError::NoNoise { channel });
    }
    Ok(ChannelEstimate {
        noise: ChannelNoise::new(gain, read_variance)?,
        signal_range: current.signal_range,
        levels: current.levels,
    })
}

fn collect_blocks(plane: &Plane, blocks: &mut Vec<Block>) {
    blocks.clear();
    let width = plane.width();
    let height = plane.height();
    let data = plane.data();
    let block_cols = width / BLOCK_PIXELS;
    let block_rows = height / BLOCK_PIXELS;
    blocks.reserve(block_cols.saturating_mul(block_rows));
    let cells = usize_to_f64(CELLS_PER_BLOCK);

    for block_row in 0..block_rows {
        let top_block_row = block_row * BLOCK_PIXELS;
        for block_col in 0..block_cols {
            let left = block_col * BLOCK_PIXELS;
            let mut mu_sum = 0.0_f64;
            let mut diagonal_squares = 0.0_f64;
            let mut horizontal_sum = 0.0_f64;
            let mut horizontal_squares = 0.0_f64;
            let mut vertical_sum = 0.0_f64;
            let mut vertical_squares = 0.0_f64;
            let mut clipped = false;
            for cell_row in 0..CELLS_PER_SIDE {
                let top_start = (top_block_row + 2 * cell_row) * width + left;
                let bottom_start = top_start + width;
                let top_row = &data[top_start..top_start + BLOCK_PIXELS];
                let bottom_row = &data[bottom_start..bottom_start + BLOCK_PIXELS];
                let (top_pairs, _) = top_row.as_chunks::<2>();
                let (bottom_pairs, _) = bottom_row.as_chunks::<2>();
                for (top, bottom) in top_pairs.iter().zip(bottom_pairs) {
                    let [a, b] = *top;
                    let [c, d] = *bottom;
                    clipped |=
                        a >= CLIP_LEVEL || b >= CLIP_LEVEL || c >= CLIP_LEVEL || d >= CLIP_LEVEL;
                    let ll = 0.25 * (a + b + c + d);
                    let hh = f64::from(f32::midpoint(a - b - c, d));
                    let hl = f64::from(f32::midpoint(a + b - c, -d));
                    let lh = f64::from(f32::midpoint(a - b + c, -d));
                    mu_sum += f64::from(ll);
                    diagonal_squares += hh * hh;
                    horizontal_sum += hl;
                    horizontal_squares += hl * hl;
                    vertical_sum += lh;
                    vertical_squares += lh * lh;
                }
            }
            if clipped {
                continue;
            }
            let horizontal_centered =
                (horizontal_squares - horizontal_sum * horizontal_sum / cells).max(0.0);
            let vertical_centered =
                (vertical_squares - vertical_sum * vertical_sum / cells).max(0.0);
            blocks.push(Block {
                mu: mu_sum / cells,
                sum_sq: diagonal_squares + horizontal_centered + vertical_centered,
            });
        }
    }
}

fn fit_levels(selected: &[usize], blocks: &[Block]) -> Option<Fit> {
    let count = selected.len();
    let level_count = (count / BLOCKS_PER_LEVEL).min(MAX_LEVELS);
    if level_count < MIN_LEVELS {
        return None;
    }
    let base_size = count / level_count;
    let extra = count % level_count;
    let mut level_means = [0.0_f64; MAX_LEVELS];
    let mut level_variances = [0.0_f64; MAX_LEVELS];
    let mut start = 0;
    let detail_degrees = usize_to_f64(DETAIL_DEGREES);
    for (group, (mean_slot, variance_slot)) in level_means
        .iter_mut()
        .zip(level_variances.iter_mut())
        .take(level_count)
        .enumerate()
    {
        let size = base_size + usize::from(group < extra);
        let end = start + size;
        let mut sum = 0.0_f64;
        let mut sq_sum = 0.0_f64;
        for &index in &selected[start..end] {
            let block = &blocks[index];
            sum += block.mu;
            sq_sum += block.sum_sq;
        }
        let mean = sum / usize_to_f64(size);
        let variance = sq_sum / (detail_degrees * usize_to_f64(size));
        *mean_slot = mean;
        *variance_slot = variance;
        start = end;
    }

    let mut s0 = 0.0_f64;
    let mut s1 = 0.0_f64;
    let mut s2 = 0.0_f64;
    let mut t0 = 0.0_f64;
    let mut t1 = 0.0_f64;
    let mut min_positive = f64::INFINITY;
    let mut low = f64::INFINITY;
    let mut high = f64::NEG_INFINITY;
    let mut used_levels = 0;
    for (&mean, &variance) in level_means[..level_count]
        .iter()
        .zip(&level_variances[..level_count])
    {
        if variance <= 0.0 || !variance.is_finite() {
            continue;
        }
        let weight = 1.0 / (variance * variance);
        if !weight.is_finite() {
            continue;
        }
        used_levels += 1;
        min_positive = min_positive.min(variance);
        low = low.min(mean);
        high = high.max(mean);
        s0 += weight;
        s1 += weight * mean;
        s2 += weight * mean * mean;
        t0 += weight * variance;
        t1 += weight * mean * variance;
    }
    if used_levels == 0 {
        return None;
    }
    let determinant = s0 * s2 - s1 * s1;
    let (read_variance, gain) = if determinant > 0.0 && determinant.is_finite() {
        let intercept = (s2 * t0 - s1 * t1) / determinant;
        let slope = (s0 * t1 - s1 * t0) / determinant;
        if intercept.is_finite() && slope.is_finite() {
            (intercept, slope)
        } else {
            (t0 / s0, 0.0)
        }
    } else {
        (t0 / s0, 0.0)
    };
    Some(Fit {
        gain,
        read_variance,
        min_positive_variance: min_positive,
        signal_range: (low, high),
        levels: used_levels,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mosaic::{CfaPattern, Mosaic, MosaicFormat};
    use crate::noise::PoissonGaussian;
    use crate::planes::{Plane, Planes};
    use crate::{f64_to_f32, usize_to_f64};
    use proptest::prelude::ProptestConfig;
    use proptest::{prop_assert, proptest};

    const TRUE_MODELS: [(f64, f64); 4] = [
        (0.002, 0.003),
        (0.0015, 0.002),
        (0.0015, 0.0021),
        (0.0025, 0.0035),
    ];

    fn smooth_ramp(x: usize, y: usize, width: usize, height: usize) -> f32 {
        let x_fraction = usize_to_f64(x) / usize_to_f64(width);
        let y_fraction = usize_to_f64(y) / usize_to_f64(height);
        f64_to_f32(0.005 + 0.85 * x_fraction * (0.3 + 0.7 * y_fraction))
    }

    fn mixed_scene(x: usize, y: usize, width: usize, height: usize) -> f32 {
        let smooth_end = width * 6 / 10;
        let texture_end = width * 8 / 10;
        let edge_end = width * 9 / 10;
        if x < smooth_end {
            smooth_ramp(x, y, width, height)
        } else if x < texture_end {
            let phase = if y < height / 2 {
                usize_to_f64(x + y) / 4.0
            } else {
                usize_to_f64(x) / 3.0
            };
            f64_to_f32(0.3 + 0.1 * (2.0 * std::f64::consts::PI * phase).sin())
        } else if x < edge_end {
            if (x / 6 + y / 6) % 2 == 0 { 0.1 } else { 0.6 }
        } else {
            1.5
        }
    }

    fn clean_planes(
        width: usize,
        height: usize,
        scene: fn(usize, usize, usize, usize) -> f32,
    ) -> Planes {
        let planes = std::array::from_fn(|_| {
            let mut data = Vec::with_capacity(width * height);
            for y in 0..height {
                for x in 0..width {
                    data.push(scene(x, y, width, height));
                }
            }
            Plane::new(width, height, data).expect("valid test plane")
        });
        Planes::new(planes).expect("matching test planes")
    }

    fn constant_planes(width: usize, height: usize, value: f32) -> Planes {
        let planes = std::array::from_fn(|_| {
            Plane::new(width, height, vec![value; width * height]).expect("valid test plane")
        });
        Planes::new(planes).expect("matching test planes")
    }

    fn noisy_camera_planes(
        width: usize,
        height: usize,
        scene: fn(usize, usize, usize, usize) -> f32,
        models: [(f64, f64); 4],
    ) -> Planes {
        let mut planes = clean_planes(width, height, scene);
        for (index, channel) in Channel::ALL.into_iter().enumerate() {
            let (gain, sigma) = models[index];
            let noise = PoissonGaussian::new(gain, sigma).expect("valid test noise model");
            let seed = u64::try_from(index + 1).expect("seed fits in u64");
            noise
                .apply(planes.get_mut(channel), seed)
                .expect("test signal is in the Poisson range");
        }
        let format = MosaicFormat::new(CfaPattern::Rggb, [2047; 4], 16_383, 14)
            .expect("valid 14-bit format");
        let mosaic = Mosaic::merge(&planes, format).expect("planes merge into a mosaic");
        mosaic.split()
    }

    fn report(scene: &str, estimate: &NoiseEstimate, truths: [(f64, f64); 4]) {
        for (index, channel) in Channel::ALL.into_iter().enumerate() {
            let (true_gain, true_sigma) = truths[index];
            let noise = estimate.model().get(channel);
            let gain = noise.gain();
            let read_noise = noise.read_noise();
            let levels = estimate.levels(channel);
            let (low, high) = estimate.signal_range(channel);
            println!(
                "{scene} {channel:?}: gain {gain:.6} (true {true_gain:.6}), read noise {read_noise:.6} (true {true_sigma:.6}), levels {levels}, range ({low:.4}, {high:.4})"
            );
        }
    }

    #[test]
    fn smooth_ramp_estimates_known_noise() {
        let planes = noisy_camera_planes(1024, 768, smooth_ramp, TRUE_MODELS);
        let estimate = estimate_noise(&planes).expect("smooth scene has enough blocks");
        report("smooth", &estimate, TRUE_MODELS);
        for (index, channel) in Channel::ALL.into_iter().enumerate() {
            let (true_gain, true_sigma) = TRUE_MODELS[index];
            let got = estimate.model().get(channel);
            let gain = got.gain();
            let read_noise = got.read_noise();
            let gain_error = (gain - true_gain).abs() / true_gain;
            let read_error = (read_noise - true_sigma).abs() / true_sigma;
            assert!(
                gain_error < 0.03,
                "{channel:?} gain {gain:.6} differs from {true_gain:.6} by {gain_error:.4}"
            );
            assert!(
                read_error < 0.05,
                "{channel:?} read noise {read_noise:.6} differs from {true_sigma:.6} by {read_error:.4}"
            );
            let (low, high) = estimate.signal_range(channel);
            assert!(
                low < 0.05,
                "{channel:?} signal range low end {low} is too high"
            );
            assert!(
                high > 0.5,
                "{channel:?} signal range high end {high} is too low"
            );
            let levels = estimate.levels(channel);
            assert!(
                (3..=16).contains(&levels),
                "{channel:?} used {levels} level sets"
            );
        }
    }

    #[test]
    fn mixed_scene_estimates_known_noise() {
        let planes = noisy_camera_planes(1024, 768, mixed_scene, TRUE_MODELS);
        let estimate = estimate_noise(&planes).expect("mixed scene has enough smooth blocks");
        report("mixed", &estimate, TRUE_MODELS);
        for (index, channel) in Channel::ALL.into_iter().enumerate() {
            let (true_gain, true_sigma) = TRUE_MODELS[index];
            let got = estimate.model().get(channel);
            let gain = got.gain();
            let read_noise = got.read_noise();
            let gain_error = (gain - true_gain).abs() / true_gain;
            let read_error = (read_noise - true_sigma).abs() / true_sigma;
            assert!(
                gain_error < 0.05,
                "{channel:?} gain {gain:.6} differs from {true_gain:.6} by {gain_error:.4}"
            );
            assert!(
                read_error < 0.10,
                "{channel:?} read noise {read_noise:.6} differs from {true_sigma:.6} by {read_error:.4}"
            );
            let (low, high) = estimate.signal_range(channel);
            assert!(
                high < 0.98,
                "{channel:?} signal range high end {high} is clipped"
            );
            assert!(
                low < high,
                "{channel:?} signal range ({low}, {high}) is not ordered"
            );
            let levels = estimate.levels(channel);
            assert!(
                (3..=16).contains(&levels),
                "{channel:?} used {levels} level sets"
            );
        }
    }

    #[test]
    fn estimation_is_deterministic() {
        let planes = noisy_camera_planes(1024, 768, mixed_scene, TRUE_MODELS);
        let first = estimate_noise(&planes).expect("first estimate succeeds");
        let second = estimate_noise(&planes).expect("second estimate succeeds");
        assert_eq!(first, second, "same planes must give the same estimate");
    }

    #[test]
    fn tiny_plane_is_too_few_blocks() {
        let planes = constant_planes(40, 40, 0.3);
        let error = estimate_noise(&planes).expect_err("40x40 has only four blocks");
        match error {
            NoiseError::TooFewBlocks { channel, usable } => {
                assert_eq!(channel, Channel::R, "first failing channel should be R");
                assert_eq!(usable, 4, "40x40 has four 16x16 blocks");
            }
            other => panic!("expected TooFewBlocks, got {other:?}"),
        }
    }

    #[test]
    fn fully_saturated_image_is_too_few_blocks() {
        let planes = constant_planes(512, 384, 1.0);
        let error = estimate_noise(&planes).expect_err("all blocks are clipped");
        assert!(
            matches!(error, NoiseError::TooFewBlocks { usable: 0, .. }),
            "expected TooFewBlocks with 0 usable blocks, got {error:?}"
        );
        assert_eq!(
            error.to_string(),
            "not enough smooth, unclipped 16x16 blocks to estimate the noise of channel R: 0 usable, 150 needed"
        );
    }

    #[test]
    fn noiseless_constant_image_is_not_estimable() {
        let planes = constant_planes(512, 384, 0.3);
        let result = estimate_noise(&planes);
        match result {
            Err(NoiseError::NoNoise { channel }) => {
                assert_eq!(channel, Channel::R, "first channel should report no noise");
            }
            Err(NoiseError::TooFewBlocks { .. }) => {}
            other => panic!("expected NoNoise or TooFewBlocks, got {other:?}"),
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(8))]

        #[test]
        fn random_smooth_scene_recovers_model(
            gain in 5e-4_f64..=5e-3,
            sigma in 4e-3_f64..=1e-2,
        ) {
            let planes = noisy_camera_planes(512, 384, smooth_ramp, [(gain, sigma); 4]);
            let estimate = estimate_noise(&planes).expect("smooth scene has enough blocks");
            for channel in Channel::ALL {
                let got = estimate.model().get(channel);
                let got_gain = got.gain();
                let got_read = got.read_noise();
                let gain_error = (got_gain - gain).abs() / gain;
                let read_error = (got_read - sigma).abs() / sigma;
                prop_assert!(
                    gain_error < 0.08,
                    "channel {channel:?}: gain {got_gain} vs {gain}"
                );
                prop_assert!(
                    read_error < 0.25,
                    "channel {channel:?}: read noise {got_read} vs {sigma}"
                );
            }
        }
    }
}
