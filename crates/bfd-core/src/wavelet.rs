//! À trous wavelet shrinkage denoiser.
//!
//! Channel balancing, the Hadamard luminance/chrominance transform and the
//! locally unbiased inverse live in the shared [`crate::domain`] module. Each
//! transformed plane is decomposed into five à trous wavelet scales (Starck,
//! Fadili and Murtagh, IEEE TIP 2007) and shrunk with block Wiener shrinkage
//! (Chen, Bui and Krzyzak, Pattern Recognition 2005) using thresholds scaled
//! by `nv`, the noise variance in every transformed plane.

use crate::cast::f64_to_f32;
use crate::channel::Channel;
use crate::denoise::Denoiser;
use crate::domain::{
    ChannelParams, InverseChannel, Rect, Tile, Weights, fill_mirror_maps, hadamard_in_place,
    hadamard_into, horizontal_window_sums, load_stabilised_tile, slices_mut_4,
    unbiased_inverse_tile, vertical_window_sums,
};
use crate::model::NoiseModel;
use crate::planes::{Plane, Planes};
use crate::strength::Strength;

/// Halo read around each tile core, in plane pixels.
///
/// The five à trous smoothings reach `2 * (1 + 2 + 4 + 8 + 16) = 62` pixels,
/// the block energy window adds 3 and the unbiased-inverse variance window
/// adds 3, giving 68.
const MARGIN: usize = 68;

/// Inset of the reconstructed region: the tile core plus 3 pixels for the
/// 7x7 unbiased-inverse variance window.
const RECON_INSET: usize = MARGIN - 3;

/// Number of à trous scales.
const SCALES: usize = 5;

/// Standard deviation of each à trous detail scale for unit white noise.
const SIGMA: [f32; SCALES] = [0.8908, 0.2007, 0.0856, 0.0413, 0.0205];

/// Tile core side length in plane pixels, chosen from benchmarks.
const TILE: usize = 256;

/// À trous wavelet shrinkage with separate luminance and colour strengths.
///
/// The channels are stabilised with the generalized Anscombe transform, then
/// an orthonormal Hadamard transform of `(R, G1, G2, B)` separates luminance
/// from three colour differences. Each of these planes is decomposed into five
/// à trous wavelet scales and every coefficient `d` of scale `j` becomes
/// `d * max(0, 1 - lambda * sigma_j^2 / e)`, with `e` the mean of `d^2` around
/// it and `lambda = 2 * strength / 100`. The default is luma 35 and chroma 50 (chosen by the owner on real R7 photos).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wavelet {
    luma: Strength,
    chroma: Strength,
}

impl Wavelet {
    /// Default luminance strength.
    pub const DEFAULT_LUMA: Strength = Strength(35);
    /// Default chrominance strength.
    pub const DEFAULT_CHROMA: Strength = Strength(50);

    /// Creates a denoiser with the given luminance and colour strengths.
    pub fn new(luma: Strength, chroma: Strength) -> Self {
        Self { luma, chroma }
    }

    /// Returns the luminance strength.
    pub fn luma(&self) -> Strength {
        self.luma
    }

    /// Returns the chrominance strength.
    pub fn chroma(&self) -> Strength {
        self.chroma
    }

    fn denoise_tiled(self, planes: &Planes, noise: &NoiseModel, tile: usize) -> Planes {
        if self.luma.percent() == 0 && self.chroma.percent() == 0 {
            return planes.clone();
        }
        let tile = tile.max(1);
        let width = planes.width();
        let height = planes.height();
        let weights = Weights::from_planes(planes, noise);
        let params = Channel::ALL.map(|channel| {
            ChannelParams::from_noise(noise.get(channel), weights.channel[channel.index()])
        });
        let strengths = [self.luma, self.chroma, self.chroma, self.chroma];
        let mut out: [Vec<f32>; 4] = std::array::from_fn(|_| vec![0.0_f32; width * height]);
        let mut engine = Engine {
            planes,
            params,
            strengths,
            noise_variance: weights.noise_variance,
            width,
            height,
            out: &mut out,
            ws: Workspace::new(tile, width, height),
        };
        let mut tile_y = 0;
        while tile_y < height {
            let tile_h = tile.min(height - tile_y);
            let mut tile_x = 0;
            while tile_x < width {
                let tile_w = tile.min(width - tile_x);
                engine.process_tile(tile_x, tile_y, tile_w, tile_h);
                tile_x += tile_w;
            }
            tile_y += tile_h;
        }
        Planes::from_array(out.map(|data| Plane::from_parts(width, height, data)))
    }
}

impl Default for Wavelet {
    fn default() -> Self {
        Self::new(Self::DEFAULT_LUMA, Self::DEFAULT_CHROMA)
    }
}

impl Denoiser for Wavelet {
    fn denoise(&self, planes: &Planes, noise: &NoiseModel) -> Planes {
        (*self).denoise_tiled(planes, noise, TILE)
    }
}

struct Workspace {
    input: [Vec<f32>; 4],
    work: [Vec<f32>; 4],
    buf_a: Vec<f32>,
    buf_b: Vec<f32>,
    diff: Vec<f32>,
    horiz: Vec<f32>,
    sums: Vec<f32>,
    x_map: Vec<usize>,
    y_map: Vec<usize>,
}

impl Workspace {
    fn new(tile: usize, width: usize, height: usize) -> Self {
        let side_x = tile.min(width) + 2 * MARGIN;
        let side_y = tile.min(height) + 2 * MARGIN;
        let len = side_x * side_y;
        let zeros = || vec![0.0_f32; len];
        Self {
            input: std::array::from_fn(|_| zeros()),
            work: std::array::from_fn(|_| zeros()),
            buf_a: zeros(),
            buf_b: zeros(),
            diff: zeros(),
            horiz: zeros(),
            sums: zeros(),
            x_map: vec![0usize; side_x],
            y_map: vec![0usize; side_y],
        }
    }
}

struct Engine<'a> {
    planes: &'a Planes,
    params: [ChannelParams; 4],
    strengths: [Strength; 4],
    noise_variance: f32,
    width: usize,
    height: usize,
    out: &'a mut [Vec<f32>; 4],
    ws: Workspace,
}

impl Engine<'_> {
    fn process_tile(&mut self, tile_x: usize, tile_y: usize, tile_w: usize, tile_h: usize) {
        let tile = Tile {
            x: tile_x,
            y: tile_y,
            width: tile_w,
            height: tile_h,
            image_width: self.width,
            image_height: self.height,
        };
        let bw = tile_w + 2 * MARGIN;
        let bh = tile_h + 2 * MARGIN;
        let len = bw * bh;
        let Engine {
            planes,
            params,
            strengths,
            noise_variance,
            out,
            ws,
            ..
        } = self;
        let noise_variance = *noise_variance;
        let Workspace {
            input,
            work,
            buf_a,
            buf_b,
            diff,
            horiz,
            sums,
            x_map,
            y_map,
        } = ws;

        let x_map = &mut x_map[..bw];
        let y_map = &mut y_map[..bh];
        fill_mirror_maps(MARGIN, &tile, x_map, y_map);
        let x_map: &[usize] = &*x_map;
        let y_map: &[usize] = &*y_map;

        let mut inputs = slices_mut_4(input, len);
        for (c, dst_plane) in inputs.iter_mut().enumerate() {
            let plane_data = planes.get(Channel::ALL[c]).data();
            let dst_plane: &mut [f32] = dst_plane;
            load_stabilised_tile(
                plane_data,
                tile.image_width,
                &params[c],
                x_map,
                y_map,
                dst_plane,
            );
        }

        let mut works = slices_mut_4(work, len);
        {
            let input_refs: [&[f32]; 4] = [inputs[0], inputs[1], inputs[2], inputs[3]];
            let [w0, w1, w2, w3] = &mut works;
            hadamard_into(input_refs, [&mut **w0, &mut **w1, &mut **w2, &mut **w3]);
        }

        {
            let mut scratch = WaveletScratch {
                a: &mut buf_a[..len],
                b: &mut buf_b[..len],
                diff: &mut diff[..len],
                horiz: &mut horiz[..len],
                sums: &mut sums[..len],
                bw,
                bh,
            };
            for (plane, &strength) in works.iter_mut().zip(strengths.iter()) {
                if strength.percent() != 0 {
                    scratch.denoise_plane(plane, strength, noise_variance);
                }
            }
        }

        {
            let [w0, w1, w2, w3] = &mut works;
            hadamard_in_place([&mut **w0, &mut **w1, &mut **w2, &mut **w3]);
        }

        for c in 0..4 {
            let input_c: &[f32] = inputs[c];
            let work_c: &[f32] = works[c];
            let orig_plane = planes.get(Channel::ALL[c]).data();
            let mut channel = InverseChannel {
                params: params[c],
                input: input_c,
                reconstructed: work_c,
                original: orig_plane,
                output: &mut out[c],
                diff: &mut diff[..len],
                horiz: &mut horiz[..len],
                sums: &mut sums[..len],
            };
            unbiased_inverse_tile(MARGIN, &tile, &mut channel);
        }
    }
}

struct WaveletScratch<'a> {
    a: &'a mut [f32],
    b: &'a mut [f32],
    diff: &'a mut [f32],
    horiz: &'a mut [f32],
    sums: &'a mut [f32],
    bw: usize,
    bh: usize,
}

impl WaveletScratch<'_> {
    fn denoise_plane(&mut self, plane: &mut [f32], strength: Strength, noise_variance: f32) {
        let bw = self.bw;
        let bh = self.bh;
        let lambda = f64_to_f32(strength.factor());
        let thresholds: [f32; SCALES] = std::array::from_fn(|j| {
            let window = if j == 0 { 5.0_f32 } else { 7.0_f32 };
            let sigma = SIGMA[j];
            lambda * noise_variance * sigma * sigma * window * window
        });
        let recon = Rect {
            x_lo: RECON_INSET,
            x_hi: bw - RECON_INSET,
            y_lo: RECON_INSET,
            y_hi: bh - RECON_INSET,
        };
        let a = &mut *self.a;
        let b = &mut *self.b;
        let diff = &mut *self.diff;
        let horiz = &mut *self.horiz;
        let sums = &mut *self.sums;

        let mut inset = smooth(&*plane, horiz, &mut *a, bw, bh, 0, 1);
        let diff_inset = RECON_INSET - 2;
        let diff_rect = Rect {
            x_lo: diff_inset,
            x_hi: bw - diff_inset,
            y_lo: diff_inset,
            y_hi: bh - diff_inset,
        };
        difference(&*plane, &*a, diff, bw, diff_rect);
        let horiz_rect = Rect {
            x_lo: recon.x_lo,
            x_hi: recon.x_hi,
            y_lo: diff_rect.y_lo,
            y_hi: diff_rect.y_hi,
        };
        horizontal_window_sums::<5>(diff, horiz, bw, horiz_rect);
        vertical_window_sums::<5>(horiz, sums, bw, recon);
        zero_region(plane, bw, recon);
        shrink_add(diff, sums, plane, bw, recon, thresholds[0]);

        let mut src: &mut [f32] = a;
        let mut dst: &mut [f32] = b;
        for (j, &threshold) in thresholds.iter().enumerate().skip(1) {
            let step = 1usize << j;
            let new_inset = smooth(&*src, horiz, &mut *dst, bw, bh, inset, step);
            let radius = 3;
            let diff_inset = RECON_INSET - radius;
            let diff_rect = Rect {
                x_lo: diff_inset,
                x_hi: bw - diff_inset,
                y_lo: diff_inset,
                y_hi: bh - diff_inset,
            };
            difference(&*src, &*dst, diff, bw, diff_rect);
            let horiz_rect = Rect {
                x_lo: recon.x_lo,
                x_hi: recon.x_hi,
                y_lo: diff_rect.y_lo,
                y_hi: diff_rect.y_hi,
            };
            horizontal_window_sums::<7>(diff, horiz, bw, horiz_rect);
            vertical_window_sums::<7>(horiz, sums, bw, recon);
            shrink_add(diff, sums, plane, bw, recon, threshold);
            std::mem::swap(&mut src, &mut dst);
            inset = new_inset;
        }
        add_region(&*src, plane, bw, recon);
        debug_assert_eq!(inset, 62, "five scales leave a 62-pixel inset");
    }
}

fn smooth(
    src: &[f32],
    horiz: &mut [f32],
    dst: &mut [f32],
    bw: usize,
    bh: usize,
    inset: usize,
    step: usize,
) -> usize {
    let new_inset = inset + 2 * step;
    let horizontal_rect = Rect {
        x_lo: new_inset,
        x_hi: bw - new_inset,
        y_lo: inset,
        y_hi: bh - inset,
    };
    smooth_horizontal(src, horiz, bw, horizontal_rect, step);
    let dest_rect = Rect {
        x_lo: new_inset,
        x_hi: bw - new_inset,
        y_lo: new_inset,
        y_hi: bh - new_inset,
    };
    smooth_vertical(horiz, dst, bw, dest_rect, step);
    new_inset
}

fn smooth_horizontal(src: &[f32], dst: &mut [f32], bw: usize, rect: Rect, step: usize) {
    for y in rect.y_lo..rect.y_hi {
        let base = y * bw;
        let row = &src[base..base + bw];
        let out_row = &mut dst[base..base + bw];
        let out = &mut out_row[rect.x_lo..rect.x_hi];
        let center = &row[rect.x_lo..rect.x_hi];
        let minus1 = &row[rect.x_lo - step..rect.x_hi - step];
        let plus1 = &row[rect.x_lo + step..rect.x_hi + step];
        let minus2 = &row[rect.x_lo - 2 * step..rect.x_hi - 2 * step];
        let plus2 = &row[rect.x_lo + 2 * step..rect.x_hi + 2 * step];
        for (((((out, &c), &m1), &p1), &m2), &p2) in out
            .iter_mut()
            .zip(center)
            .zip(minus1)
            .zip(plus1)
            .zip(minus2)
            .zip(plus2)
        {
            *out = 0.0625 * (m2 + p2) + 0.25 * (m1 + p1) + 0.375 * c;
        }
    }
}

fn smooth_vertical(src: &[f32], dst: &mut [f32], bw: usize, rect: Rect, step: usize) {
    for y in rect.y_lo..rect.y_hi {
        let out_base = y * bw + rect.x_lo;
        let out = &mut dst[out_base..out_base + (rect.x_hi - rect.x_lo)];
        let center_base = y * bw + rect.x_lo;
        let minus1_base = (y - step) * bw + rect.x_lo;
        let plus1_base = (y + step) * bw + rect.x_lo;
        let minus2_base = (y - 2 * step) * bw + rect.x_lo;
        let plus2_base = (y + 2 * step) * bw + rect.x_lo;
        let len = rect.x_hi - rect.x_lo;
        let center = &src[center_base..center_base + len];
        let minus1 = &src[minus1_base..minus1_base + len];
        let plus1 = &src[plus1_base..plus1_base + len];
        let minus2 = &src[minus2_base..minus2_base + len];
        let plus2 = &src[plus2_base..plus2_base + len];
        for (((((out, &c), &m1), &p1), &m2), &p2) in out
            .iter_mut()
            .zip(center)
            .zip(minus1)
            .zip(plus1)
            .zip(minus2)
            .zip(plus2)
        {
            *out = 0.0625 * (m2 + p2) + 0.25 * (m1 + p1) + 0.375 * c;
        }
    }
}

fn difference(a: &[f32], b: &[f32], diff: &mut [f32], bw: usize, rect: Rect) {
    for y in rect.y_lo..rect.y_hi {
        let base = y * bw;
        let a_row = &a[base + rect.x_lo..base + rect.x_hi];
        let b_row = &b[base + rect.x_lo..base + rect.x_hi];
        let diff_row = &mut diff[base + rect.x_lo..base + rect.x_hi];
        for (out, (&av, &bv)) in diff_row.iter_mut().zip(a_row.iter().zip(b_row)) {
            *out = av - bv;
        }
    }
}

fn zero_region(plane: &mut [f32], bw: usize, rect: Rect) {
    for y in rect.y_lo..rect.y_hi {
        let base = y * bw;
        plane[base + rect.x_lo..base + rect.x_hi].fill(0.0);
    }
}

fn shrink_add(
    diff: &[f32],
    sums: &[f32],
    recon: &mut [f32],
    bw: usize,
    rect: Rect,
    threshold: f32,
) {
    for y in rect.y_lo..rect.y_hi {
        let base = y * bw;
        let diff_row = &diff[base + rect.x_lo..base + rect.x_hi];
        let sum_row = &sums[base + rect.x_lo..base + rect.x_hi];
        let recon_row = &mut recon[base + rect.x_lo..base + rect.x_hi];
        for ((out, &d), &sum) in recon_row.iter_mut().zip(diff_row).zip(sum_row) {
            let factor = if sum > 0.0 {
                (1.0 - threshold / sum).max(0.0)
            } else {
                0.0
            };
            *out += d * factor;
        }
    }
}

fn add_region(a: &[f32], recon: &mut [f32], bw: usize, rect: Rect) {
    for y in rect.y_lo..rect.y_hi {
        let base = y * bw;
        let a_row = &a[base + rect.x_lo..base + rect.x_hi];
        let recon_row = &mut recon[base + rect.x_lo..base + rect.x_hi];
        for (out, &value) in recon_row.iter_mut().zip(a_row) {
            *out += value;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cast::{f64_to_f32, usize_to_f64};
    use crate::model::ChannelNoise;
    use crate::noise::PoissonGaussian;
    use rand::SeedableRng;
    use rand::rngs::StdRng;
    use rand_distr::{Distribution, Normal};

    #[test]
    fn default_wavelet_uses_documented_strengths() {
        let wavelet = Wavelet::default();
        assert_eq!(wavelet.luma(), Wavelet::DEFAULT_LUMA);
        assert_eq!(wavelet.chroma(), Wavelet::DEFAULT_CHROMA);
        assert_eq!(wavelet.luma().percent(), 35);
        assert_eq!(wavelet.chroma().percent(), 50);
    }

    #[test]
    fn starlet_reconstruction_with_zero_threshold_returns_the_plane() {
        const CORE_W: usize = 96;
        const CORE_H: usize = 64;
        let bw = CORE_W + 2 * MARGIN;
        let bh = CORE_H + 2 * MARGIN;
        let len = bw * bh;
        let original: Vec<f32> = (0..len)
            .map(|index| {
                let x = f64_to_f32(usize_to_f64(index % bw));
                let y = f64_to_f32(usize_to_f64(index / bw));
                (x * 0.13).sin() * 0.5 + (y * 0.17).cos() * 0.3 + 0.2
            })
            .collect();
        let mut plane = original.clone();
        let mut scratch = WaveletScratch {
            a: &mut vec![0.0; len],
            b: &mut vec![0.0; len],
            diff: &mut vec![0.0; len],
            horiz: &mut vec![0.0; len],
            sums: &mut vec![0.0; len],
            bw,
            bh,
        };
        scratch.denoise_plane(&mut plane, Strength::new(0).expect("zero is valid"), 1.0);
        let recon = Rect {
            x_lo: RECON_INSET,
            x_hi: bw - RECON_INSET,
            y_lo: RECON_INSET,
            y_hi: bh - RECON_INSET,
        };
        let mut max_error = 0.0_f32;
        for y in recon.y_lo..recon.y_hi {
            for x in recon.x_lo..recon.x_hi {
                let index = y * bw + x;
                max_error = max_error.max((plane[index] - original[index]).abs());
            }
        }
        assert!(
            max_error <= 1e-5,
            "starlet reconstruction error was {max_error}"
        );
    }

    #[test]
    fn starlet_detail_scales_match_unit_white_noise_sigma() {
        const SIZE: usize = 384;
        let len = SIZE * SIZE;
        let normal = Normal::new(0.0, 1.0).expect("valid unit normal");
        let mut rng = StdRng::seed_from_u64(0x5EED);
        let mut noise: Vec<f32> = (0..len)
            .map(|_| f64_to_f32(normal.sample(&mut rng)))
            .collect();
        let mut next = vec![0.0_f32; len];
        let mut horiz = vec![0.0_f32; len];
        let mut diff = vec![0.0_f32; len];
        let mut inset = 0;
        for (j, &expected) in SIGMA.iter().enumerate() {
            let step = 1usize << j;
            let new_inset = smooth(&noise, &mut horiz, &mut next, SIZE, SIZE, inset, step);
            let rect = Rect {
                x_lo: new_inset,
                x_hi: SIZE - new_inset,
                y_lo: new_inset,
                y_hi: SIZE - new_inset,
            };
            difference(&noise, &next, &mut diff, SIZE, rect);
            let mut sum = 0.0_f64;
            let mut sum_squares = 0.0_f64;
            let mut count = 0usize;
            for y in rect.y_lo..rect.y_hi {
                for &value in &diff[y * SIZE + rect.x_lo..y * SIZE + rect.x_hi] {
                    let value = f64::from(value);
                    sum += value;
                    sum_squares += value * value;
                    count += 1;
                }
            }
            let count = usize_to_f64(count);
            let mean = sum / count;
            let variance = (sum_squares - count * mean * mean) / (count - 1.0);
            let measured = variance.sqrt();
            let tolerance = match j {
                3 => 0.05,
                4 => 0.10,
                _ => 0.03,
            };
            let relative = (measured - f64::from(expected)).abs() / f64::from(expected);
            assert!(
                relative <= tolerance,
                "scale {j} std was {measured}, expected {expected} within {tolerance} relative"
            );
            std::mem::swap(&mut noise, &mut next);
            inset = new_inset;
        }
    }

    fn noisy_scene(width: usize, height: usize) -> (Planes, NoiseModel) {
        let plane = |plane_index: usize| {
            let mut data = Vec::with_capacity(width * height);
            for y in 0..height {
                for x in 0..width {
                    let xf = f64_to_f32(usize_to_f64(x));
                    let yf = f64_to_f32(usize_to_f64(y));
                    let value = match plane_index {
                        0 => 0.18 + 0.10 * (xf / 40.0).sin() * (yf / 55.0).cos(),
                        1 | 2 => 0.30 + 0.15 * (xf / 40.0).sin() * (yf / 55.0).cos(),
                        _ => 0.15 + 0.08 * (xf / 35.0).cos(),
                    };
                    data.push(value);
                }
            }
            Plane::new(width, height, data).expect("valid test plane")
        };
        let planes = [plane(0), plane(1), plane(2), plane(3)];
        let mut planes = Planes::new(planes).expect("matching planes");
        let models = [
            (0.004_f64, 0.004_f64),
            (0.0045, 0.0035),
            (0.0045, 0.0035),
            (0.004, 0.004),
        ];
        for (index, channel) in Channel::ALL.into_iter().enumerate() {
            let (gain, sigma) = models[index];
            let generator = PoissonGaussian::new(gain, sigma).expect("valid noise generator");
            let seed = u64::try_from(index + 1).expect("seed fits in u64");
            generator
                .apply(planes.get_mut(channel), seed)
                .expect("signal is in Poisson range");
        }
        let channels = models.map(|(gain, sigma)| {
            ChannelNoise::new(gain, sigma * sigma).expect("valid channel noise")
        });
        (planes, NoiseModel::new(channels))
    }

    #[test]
    fn result_does_not_depend_on_the_tile_size() {
        let width = 300;
        let height = 210;
        let (planes, model) = noisy_scene(width, height);
        let wavelet = Wavelet::default();
        let reference = wavelet.denoise_tiled(&planes, &model, 64);
        for tile in [100, 1024] {
            let other = wavelet.denoise_tiled(&planes, &model, tile);
            let mut max_difference = 0.0_f32;
            for channel in Channel::ALL {
                for (&left, &right) in reference
                    .get(channel)
                    .data()
                    .iter()
                    .zip(other.get(channel).data())
                {
                    max_difference = max_difference.max((left - right).abs());
                }
            }
            assert!(
                max_difference <= 1e-6,
                "tile {tile} differs from tile 64 by {max_difference}"
            );
        }
    }
}
