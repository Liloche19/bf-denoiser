//! The stabilised luminance and colour domain shared by the denoisers.
//!
//! The four channel planes are first stabilised with the generalized
//! Anscombe transform and balanced so an average grey has equal values in all
//! four: each plane is multiplied by `w_c = sqrt(green / m_c)`, where `m_c` is
//! the mean unclipped sample divided by the gain (or the mean divided by the
//! read noise, squared, at zero gain) and `green` is the mean of the two green
//! `m`; `w_R` and `w_B` are clamped to `[1/3, 3]`. Without this, a neutral thin
//! bright line has energy in the colour-difference planes and chroma shrinkage
//! removes it, tinting the line pink. An orthonormal
//! Hadamard transform then separates luminance from three colour planes; its
//! entries are all ±1/2, so unit white noise scaled by the weights has the
//! same variance `nv = (w_R^2 + 1 + 1 + w_B^2) / 4` in every transformed
//! plane.
//!
//! The inverse Hadamard transform divides the weights back out and is followed
//! by a locally unbiased inverse that adds the variance removed by denoising
//! back before squaring. The removed variance is measured in a 7x7 window as
//! the mean squared difference `v` between the stabilised input `D` and the
//! reconstructed plane `D^`: `z^ = g/4 * (max(D^, 0)^2 + v) - 3/8 * g - s2 / g`,
//! where `s2` is the read variance and `g` the Poisson gain. The algebraic
//! identity `g/4 * E[D^2] = E[z] + 3/8 * g + s2 / g` shows why: averaging `D`
//! before squaring removes variance, and adding `v` back restores it. With all
//! noise removed `v` is about 1 and this is the usual unbiased inverse; with
//! nothing removed `v` is 0 and it is the exact algebraic inverse, so a flat
//! noiseless image and partial strengths stay unbiased. In the pure Gaussian
//! limit (`g = 0`) the transform is linear and `z^ = D^ * s`. That is why the
//! denoisers do not use [`crate::ChannelNoise::unstabilise`], whose correction
//! assumes all the noise is gone.

use crate::cast::{f64_to_f32, usize_to_f64};
use crate::channel::Channel;
use crate::model::{ChannelNoise, NoiseModel};
use crate::planes::Planes;

/// Normalised samples at or above this fraction of white are clipped and
/// passed through unchanged. The EOS R7 blue channel saturates 7 to 11 codes
/// below the greens, so this catches near-white clipped samples.
pub(crate) const CLIPPED: f32 = 0.999;

/// Inverse area of the 7x7 variance window.
const INV_VARIANCE_AREA: f32 = 1.0 / 49.0;

/// Limits of the red and blue channel balance weights.
const MIN_WEIGHT: f64 = 1.0 / 3.0;
const MAX_WEIGHT: f64 = 3.0;

/// Radius of the 7x7 window measuring the removed variance.
const VARIANCE_RADIUS: usize = 3;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Weights {
    pub(crate) channel: [f32; 4],
    pub(crate) noise_variance: f32,
}

impl Weights {
    fn unity() -> Self {
        Self {
            channel: [1.0; 4],
            noise_variance: 1.0,
        }
    }

    pub(crate) fn from_planes(planes: &Planes, noise: &NoiseModel) -> Self {
        let mut sums = [0.0_f64; 4];
        let mut counts = [0usize; 4];
        for (index, channel) in Channel::ALL.into_iter().enumerate() {
            for &value in planes.get(channel).data() {
                if value < CLIPPED {
                    sums[index] += f64::from(value);
                    counts[index] += 1;
                }
            }
        }
        let mut means = [0.0_f64; 4];
        for (index, channel) in Channel::ALL.into_iter().enumerate() {
            if counts[index] == 0 {
                return Self::unity();
            }
            let mean = sums[index] / usize_to_f64(counts[index]);
            if !mean.is_finite() || mean <= 0.0 {
                return Self::unity();
            }
            let channel_noise = noise.get(channel);
            let gain = channel_noise.gain();
            let m = if gain > 0.0 {
                mean / gain
            } else {
                let scaled = mean / channel_noise.read_noise();
                scaled * scaled
            };
            if !m.is_finite() || m <= 0.0 {
                return Self::unity();
            }
            means[index] = m;
        }
        let green = means[1].midpoint(means[2]);
        if !green.is_finite() || green <= 0.0 {
            return Self::unity();
        }
        let red = (green / means[0]).sqrt().clamp(MIN_WEIGHT, MAX_WEIGHT);
        let blue = (green / means[3]).sqrt().clamp(MIN_WEIGHT, MAX_WEIGHT);
        let noise_variance = (red * red + 2.0 + blue * blue) / 4.0;
        Self {
            channel: [f64_to_f32(red), 1.0, 1.0, f64_to_f32(blue)],
            noise_variance: f64_to_f32(noise_variance),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ChannelParams {
    generalized: bool,
    gain: f32,
    stabilise_offset: f32,
    stabilise_scale: f32,
    inverse_scale: f32,
    inverse_offset: f32,
}

impl ChannelParams {
    pub(crate) fn from_noise(noise: ChannelNoise, weight: f32) -> Self {
        let gain = noise.gain();
        let read_variance = noise.read_variance();
        // The weight multiplies the stabilised plane before the Hadamard
        // transform; folding its inverse into the inverse scales keeps the
        // removed variance and unbiased inverse in the unscaled domain.
        let weight = f64::from(weight);
        if gain > 0.0 {
            Self {
                generalized: true,
                gain: f64_to_f32(gain),
                stabilise_offset: f64_to_f32(0.375 * gain * gain + read_variance),
                stabilise_scale: f64_to_f32(2.0 * weight / gain),
                inverse_scale: f64_to_f32(0.25 * gain / (weight * weight)),
                inverse_offset: f64_to_f32(0.375 * gain + read_variance / gain),
            }
        } else {
            let sigma = read_variance.sqrt();
            Self {
                generalized: false,
                gain: 0.0,
                stabilise_offset: 0.0,
                stabilise_scale: f64_to_f32(weight / sigma),
                inverse_scale: f64_to_f32(sigma / weight),
                inverse_offset: 0.0,
            }
        }
    }
}

fn stabilise_row(params: &ChannelParams, row: &mut [f32]) {
    if params.generalized {
        for value in row {
            let inside = (params.gain * *value + params.stabilise_offset).max(0.0);
            *value = params.stabilise_scale * inside.sqrt();
        }
    } else {
        for value in row {
            *value *= params.stabilise_scale;
        }
    }
}

/// Geometry of one tile core inside the full image.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Tile {
    pub(crate) x: usize,
    pub(crate) y: usize,
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) image_width: usize,
    pub(crate) image_height: usize,
}

/// Builds the mirrored source coordinates of a tile buffer in both axes.
pub(crate) fn fill_mirror_maps(
    margin: usize,
    tile: &Tile,
    x_map: &mut [usize],
    y_map: &mut [usize],
) {
    let margin_isize = isize::try_from(margin).expect("margin fits in isize");
    let x_base = isize::try_from(tile.x).expect("tile x fits in isize") - margin_isize;
    let y_base = isize::try_from(tile.y).expect("tile y fits in isize") - margin_isize;
    for (gx, slot) in (x_base..).zip(x_map.iter_mut()) {
        *slot = mirror_index(gx, tile.image_width);
    }
    for (gy, slot) in (y_base..).zip(y_map.iter_mut()) {
        *slot = mirror_index(gy, tile.image_height);
    }
}

/// Loads one channel of a tile with mirrored margins and stabilises it.
pub(crate) fn load_stabilised_tile(
    plane: &[f32],
    image_width: usize,
    params: &ChannelParams,
    x_map: &[usize],
    y_map: &[usize],
    dst: &mut [f32],
) {
    let bw = x_map.len();
    for (by, &sy) in y_map.iter().enumerate() {
        let src_row = &plane[sy * image_width..(sy + 1) * image_width];
        let dst_row = &mut dst[by * bw..(by + 1) * bw];
        for (slot, &sx) in dst_row.iter_mut().zip(x_map.iter()) {
            *slot = src_row[sx];
        }
        stabilise_row(params, dst_row);
    }
}

/// Per-channel planes and scratch buffers for the locally unbiased inverse.
pub(crate) struct InverseChannel<'a> {
    pub(crate) params: ChannelParams,
    pub(crate) input: &'a [f32],
    pub(crate) reconstructed: &'a [f32],
    pub(crate) original: &'a [f32],
    pub(crate) output: &'a mut [f32],
    pub(crate) diff: &'a mut [f32],
    pub(crate) horiz: &'a mut [f32],
    pub(crate) sums: &'a mut [f32],
}

/// Applies the locally unbiased inverse to one channel of a tile.
pub(crate) fn unbiased_inverse_tile(margin: usize, tile: &Tile, channel: &mut InverseChannel<'_>) {
    let bw = tile.width + 2 * margin;
    let bh = tile.height + 2 * margin;
    let recon_inset = margin - VARIANCE_RADIUS;
    let recon = Rect {
        x_lo: recon_inset,
        x_hi: bw - recon_inset,
        y_lo: recon_inset,
        y_hi: bh - recon_inset,
    };
    let core = Rect {
        x_lo: margin,
        x_hi: bw - margin,
        y_lo: margin,
        y_hi: bh - margin,
    };
    let variance_horiz = Rect {
        x_lo: margin,
        x_hi: bw - margin,
        y_lo: recon_inset,
        y_hi: bh - recon_inset,
    };
    for y in recon.y_lo..recon.y_hi {
        let base = y * bw;
        let input_row = &channel.input[base + recon.x_lo..base + recon.x_hi];
        let reconstructed_row = &channel.reconstructed[base + recon.x_lo..base + recon.x_hi];
        let error_row = &mut channel.diff[base + recon.x_lo..base + recon.x_hi];
        for (error_out, (&d, &d_hat)) in error_row
            .iter_mut()
            .zip(input_row.iter().zip(reconstructed_row))
        {
            *error_out = d - d_hat;
        }
    }
    horizontal_window_sums::<7>(channel.diff, channel.horiz, bw, variance_horiz);
    vertical_window_sums::<7>(channel.horiz, channel.sums, bw, core);

    for cy in 0..tile.height {
        let y_buf = margin + cy;
        let y_global = tile.y + cy;
        let buf_start = y_buf * bw + margin;
        let sum_row = &channel.sums[buf_start..buf_start + tile.width];
        let d_hat_row = &channel.reconstructed[buf_start..buf_start + tile.width];
        let global_start = y_global * tile.image_width + tile.x;
        let orig_row = &channel.original[global_start..global_start + tile.width];
        let out_row = &mut channel.output[global_start..global_start + tile.width];
        for (((&window_sum, &d_hat), &orig), out_value) in sum_row
            .iter()
            .zip(d_hat_row)
            .zip(orig_row)
            .zip(out_row.iter_mut())
        {
            *out_value = if orig >= CLIPPED {
                orig
            } else if channel.params.generalized {
                let positive = d_hat.max(0.0);
                let unbiased = channel.params.inverse_scale
                    * (positive * positive + window_sum * INV_VARIANCE_AREA)
                    - channel.params.inverse_offset;
                unbiased.clamp(0.0, 1.0)
            } else {
                (channel.params.inverse_scale * d_hat).clamp(0.0, 1.0)
            };
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Rect {
    pub(crate) x_lo: usize,
    pub(crate) x_hi: usize,
    pub(crate) y_lo: usize,
    pub(crate) y_hi: usize,
}

pub(crate) fn slices_mut_4(buffers: &mut [Vec<f32>; 4], len: usize) -> [&mut [f32]; 4] {
    let [a, b, c, d] = buffers;
    [&mut a[..len], &mut b[..len], &mut c[..len], &mut d[..len]]
}

/// Reflects an index into `0..size` without repeating the edge sample.
fn mirror_index(index: isize, size: usize) -> usize {
    let last = size.saturating_sub(1);
    let Ok(period @ 1..) = isize::try_from(2 * last) else {
        return 0;
    };
    let reflected = index.rem_euclid(period).unsigned_abs();
    reflected.min(2 * last - reflected)
}

pub(crate) fn hadamard_into(inputs: [&[f32]; 4], outputs: [&mut [f32]; 4]) {
    let [i0, i1, i2, i3] = inputs;
    let [o0, o1, o2, o3] = outputs;
    let input_iter = i0.iter().zip(i1).zip(i2).zip(i3);
    let output_iter = o0.iter_mut().zip(o1).zip(o2).zip(o3);
    for ((((&r, &g1), &g2), &b), (((out_l, out_c1), out_c2), out_c3)) in input_iter.zip(output_iter)
    {
        *out_l = 0.5 * (r + g1 + g2 + b);
        *out_c1 = 0.5 * (r + g1 - g2 - b);
        *out_c2 = 0.5 * (r - g1 + g2 - b);
        let c3 = r - g1 - g2 + b;
        *out_c3 = 0.5 * c3;
    }
}

pub(crate) fn hadamard_in_place(planes: [&mut [f32]; 4]) {
    let [p0, p1, p2, p3] = planes;
    for (((q0, q1), q2), q3) in p0.iter_mut().zip(p1).zip(p2).zip(p3) {
        let r = *q0;
        let g1 = *q1;
        let g2 = *q2;
        let b = *q3;
        *q0 = 0.5 * (r + g1 + g2 + b);
        *q1 = 0.5 * (r + g1 - g2 - b);
        *q2 = 0.5 * (r - g1 + g2 - b);
        let c3 = r - g1 - g2 + b;
        *q3 = 0.5 * c3;
    }
}

pub(crate) fn horizontal_window_sums<const W: usize>(
    diff: &[f32],
    horiz: &mut [f32],
    bw: usize,
    rect: Rect,
) {
    let radius = W / 2;
    let out_len = rect.x_hi - rect.x_lo;
    for y in rect.y_lo..rect.y_hi {
        let base = y * bw;
        let row = &diff[base..base + bw];
        let out_row = &mut horiz[base..base + bw];
        let out = &mut out_row[rect.x_lo..rect.x_hi];
        let source = &row[rect.x_lo - radius..rect.x_hi + radius];
        let first = &source[..out_len];
        for (acc, &value) in out.iter_mut().zip(first) {
            *acc = value * value;
        }
        for offset in 1..W {
            let shifted = &source[offset..offset + out_len];
            for (acc, &value) in out.iter_mut().zip(shifted) {
                *acc += value * value;
            }
        }
    }
}

pub(crate) fn vertical_window_sums<const W: usize>(
    horiz: &[f32],
    sums: &mut [f32],
    bw: usize,
    rect: Rect,
) {
    let radius = W / 2;
    let out_len = rect.x_hi - rect.x_lo;
    for y in rect.y_lo..rect.y_hi {
        let out_base = y * bw + rect.x_lo;
        let out = &mut sums[out_base..out_base + out_len];
        let first_base = (y - radius) * bw + rect.x_lo;
        out.copy_from_slice(&horiz[first_base..first_base + out_len]);
        for offset in 1..W {
            let src_base = (y - radius + offset) * bw + rect.x_lo;
            let src = &horiz[src_base..src_base + out_len];
            for (acc, &value) in out.iter_mut().zip(src) {
                *acc += value;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::{prop_assert, proptest};

    fn apply_hadamard(values: [f32; 4]) -> [f32; 4] {
        let mut planes: [Vec<f32>; 4] = values.map(|value| vec![value]);
        {
            let [p0, p1, p2, p3] = &mut planes;
            hadamard_in_place([
                p0.as_mut_slice(),
                p1.as_mut_slice(),
                p2.as_mut_slice(),
                p3.as_mut_slice(),
            ]);
        }
        [planes[0][0], planes[1][0], planes[2][0], planes[3][0]]
    }

    #[test]
    fn hadamard_exact_small_integers() {
        let transformed = apply_hadamard([1.0, 2.0, 3.0, 4.0]);
        assert_eq!(transformed, [5.0, -2.0, -1.0, 0.0]);
        assert_eq!(apply_hadamard(transformed), [1.0, 2.0, 3.0, 4.0]);
    }

    proptest! {
        #[test]
        fn hadamard_is_its_own_inverse(
            (a, b, c, d) in (
                -1e4_f32..=1e4,
                -1e4_f32..=1e4,
                -1e4_f32..=1e4,
                -1e4_f32..=1e4,
            )
        ) {
            let original = [a, b, c, d];
            let once = apply_hadamard(original);
            let sum_in: f32 = original.iter().map(|value| value * value).sum();
            let sum_out: f32 = once.iter().map(|value| value * value).sum();
            prop_assert!(
                (sum_in - sum_out).abs() <= 1e-5 * sum_in.abs().max(1.0),
                "sum of squares changed from {sum_in} to {sum_out} for {original:?}"
            );
            let twice = apply_hadamard(once);
            let scale = original
                .iter()
                .map(|value| value.abs())
                .fold(1.0_f32, f32::max);
            for (got, want) in twice.iter().zip(original) {
                let tolerance = 1e-5 * scale;
                prop_assert!(
                    (got - want).abs() <= tolerance,
                    "input {original:?} transformed twice to {twice:?}"
                );
            }
        }
    }

    #[test]
    fn mirror_index_reflects_without_repeating_edges() {
        assert_eq!(mirror_index(-1, 5), 1);
        assert_eq!(mirror_index(5, 5), 3);
        assert_eq!(mirror_index(6, 5), 2);
        assert_eq!(mirror_index(0, 1), 0);
        assert_eq!(mirror_index(7, 1), 0);
        assert_eq!(mirror_index(-7, 1), 0);
    }
}
