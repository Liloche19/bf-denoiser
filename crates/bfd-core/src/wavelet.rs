//! À trous wavelet shrinkage denoiser.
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
//! plane. Each transformed plane is decomposed into five à trous wavelet
//! scales (Starck, Fadili and Murtagh, IEEE TIP 2007) and shrunk with block
//! Wiener shrinkage (Chen, Bui and Krzyzak, Pattern Recognition 2005) using
//! thresholds scaled by `nv`. The inverse Hadamard transform divides the
//! weights back out and is followed by a locally unbiased inverse that adds
//! the variance removed by denoising back before squaring.
//!
//! The removed variance is measured in a 7x7 window as the mean squared
//! difference `v` between the stabilised input `D` and the reconstructed plane `D^`:
//! `z^ = g/4 * (max(D^, 0)^2 + v) - 3/8 * g - s2 / g`, where `s2` is the read
//! variance and `g` the Poisson gain. The algebraic identity
//! `g/4 * E[D^2] = E[z] + 3/8 * g + s2 / g` shows why: averaging `D` before
//! squaring removes variance, and adding `v` back restores it. With all noise
//! removed `v` is about 1 and this is the usual unbiased inverse; with nothing
//! removed `v` is 0 and it is the exact algebraic inverse, so a flat noiseless
//! image and partial strengths stay unbiased. In the pure Gaussian limit
//! (`g = 0`) the transform is linear and `z^ = D^ * s`. That is why this
//! denoiser does not use [`crate::ChannelNoise::unstabilise`], whose
//! correction assumes all the noise is gone.

use crate::denoise::Denoiser;
use crate::f64_to_f32;
use crate::model::{ChannelNoise, NoiseModel};
use crate::mosaic::Channel;
use crate::planes::{Plane, Planes};
use crate::usize_to_f64;

/// Normalised samples at or above this fraction of white are clipped and
/// passed through unchanged. The EOS R7 blue channel saturates 7 to 11 codes
/// below the greens, so this catches near-white clipped samples.
const CLIPPED: f32 = 0.999;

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

/// Inverse area of the 7x7 variance window.
const INV_VARIANCE_AREA: f32 = 1.0 / 49.0;

/// Limits of the red and blue channel balance weights.
const MIN_WEIGHT: f64 = 1.0 / 3.0;
const MAX_WEIGHT: f64 = 3.0;

/// Denoising strength from 0 (off) to 100 (full).
///
/// The strength maps to the shrinkage threshold `lambda = 2 * percent / 100`:
/// 100 is the full threshold 2, while `lambda <= 1` (up to 50) deliberately
/// leaves natural grain, since pure noise keeps about a fraction `1 - lambda`
/// of its amplitude.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Strength(u8);

/// An error returned when a denoising strength is above 100.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("strength {value} is outside 0..=100")]
pub struct StrengthError {
    value: u8,
}

impl Strength {
    /// Creates a strength from a percentage in `0..=100`.
    ///
    /// # Errors
    ///
    /// Returns [`StrengthError`] if `percent` is above 100.
    pub fn new(percent: u8) -> Result<Self, StrengthError> {
        if percent > 100 {
            return Err(StrengthError { value: percent });
        }
        Ok(Self(percent))
    }

    /// Returns the percentage in `0..=100`.
    pub fn percent(self) -> u8 {
        self.0
    }
}

impl std::fmt::Display for Strength {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}", self.percent())
    }
}

#[derive(Debug, Clone, Copy)]
struct Weights {
    channel: [f32; 4],
    noise_variance: f32,
}

impl Weights {
    fn unity() -> Self {
        Self {
            channel: [1.0; 4],
            noise_variance: 1.0,
        }
    }

    fn from_planes(planes: &Planes, noise: &NoiseModel) -> Self {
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

#[derive(Debug, Clone, Copy)]
struct ChannelParams {
    generalized: bool,
    gain: f32,
    stabilise_offset: f32,
    stabilise_scale: f32,
    inverse_scale: f32,
    inverse_offset: f32,
}

impl ChannelParams {
    fn from_noise(noise: ChannelNoise, weight: f32) -> Self {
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
    #[expect(
        clippy::too_many_lines,
        reason = "one tile pass mirrors the eight numbered algorithm steps"
    )]
    fn process_tile(&mut self, tile_x: usize, tile_y: usize, tile_w: usize, tile_h: usize) {
        let bw = tile_w + 2 * MARGIN;
        let bh = tile_h + 2 * MARGIN;
        let len = bw * bh;
        let Engine {
            planes,
            params,
            strengths,
            noise_variance,
            width,
            height,
            out,
            ws,
        } = self;
        let noise_variance = *noise_variance;
        let width = *width;
        let height = *height;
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
        let margin = isize::try_from(MARGIN).expect("margin fits in isize");
        let x_base = isize::try_from(tile_x).expect("tile x fits in isize") - margin;
        let y_base = isize::try_from(tile_y).expect("tile y fits in isize") - margin;
        for (gx, slot) in (x_base..).zip(x_map.iter_mut()) {
            *slot = mirror_index(gx, width);
        }
        for (gy, slot) in (y_base..).zip(y_map.iter_mut()) {
            *slot = mirror_index(gy, height);
        }

        let mut inputs = slices_mut_4(input, len);
        for (c, dst_plane) in inputs.iter_mut().enumerate() {
            let plane_data = planes.get(Channel::ALL[c]).data();
            let dst_plane: &mut [f32] = dst_plane;
            for (by, &sy) in y_map.iter().enumerate() {
                let src_row = &plane_data[sy * width..(sy + 1) * width];
                let dst_row = &mut dst_plane[by * bw..(by + 1) * bw];
                for (slot, &sx) in dst_row.iter_mut().zip(x_map.iter()) {
                    *slot = src_row[sx];
                }
                stabilise_row(&params[c], dst_row);
            }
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

        let recon = Rect {
            x_lo: RECON_INSET,
            x_hi: bw - RECON_INSET,
            y_lo: RECON_INSET,
            y_hi: bh - RECON_INSET,
        };
        let core = Rect {
            x_lo: MARGIN,
            x_hi: bw - MARGIN,
            y_lo: MARGIN,
            y_hi: bh - MARGIN,
        };
        let variance_horiz = Rect {
            x_lo: MARGIN,
            x_hi: bw - MARGIN,
            y_lo: RECON_INSET,
            y_hi: bh - RECON_INSET,
        };
        let diff_slice = &mut diff[..len];
        let horiz_slice = &mut horiz[..len];
        let sums_slice = &mut sums[..len];
        for c in 0..4 {
            let channel = Channel::ALL[c];
            let input_c: &[f32] = inputs[c];
            let work_c: &[f32] = works[c];
            for y in recon.y_lo..recon.y_hi {
                let base = y * bw;
                let input_row = &input_c[base + recon.x_lo..base + recon.x_hi];
                let work_row = &work_c[base + recon.x_lo..base + recon.x_hi];
                let error_row = &mut diff_slice[base + recon.x_lo..base + recon.x_hi];
                for (error_out, (&d, &d_hat)) in
                    error_row.iter_mut().zip(input_row.iter().zip(work_row))
                {
                    *error_out = d - d_hat;
                }
            }
            horizontal_window_sums::<7>(diff_slice, horiz_slice, bw, variance_horiz);
            vertical_window_sums::<7>(horiz_slice, sums_slice, bw, core);

            let orig_plane = planes.get(channel).data();
            let out_plane: &mut [f32] = &mut out[c];
            let params_c = params[c];
            for cy in 0..tile_h {
                let y_buf = MARGIN + cy;
                let y_global = tile_y + cy;
                let buf_start = y_buf * bw + MARGIN;
                let sum_row = &sums_slice[buf_start..buf_start + tile_w];
                let d_hat_row = &work_c[buf_start..buf_start + tile_w];
                let global_start = y_global * width + tile_x;
                let orig_row = &orig_plane[global_start..global_start + tile_w];
                let out_row = &mut out_plane[global_start..global_start + tile_w];
                for (((&window_sum, &d_hat), &orig), out_value) in sum_row
                    .iter()
                    .zip(d_hat_row)
                    .zip(orig_row)
                    .zip(out_row.iter_mut())
                {
                    *out_value = if orig >= CLIPPED {
                        orig
                    } else if params_c.generalized {
                        let positive = d_hat.max(0.0);
                        let unbiased = params_c.inverse_scale
                            * (positive * positive + window_sum * INV_VARIANCE_AREA)
                            - params_c.inverse_offset;
                        unbiased.clamp(0.0, 1.0)
                    } else {
                        (params_c.inverse_scale * d_hat).clamp(0.0, 1.0)
                    };
                }
            }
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
        let lambda = f64_to_f32(f64::from(strength.percent()) * 2.0 / 100.0);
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

#[derive(Debug, Clone, Copy)]
struct Rect {
    x_lo: usize,
    x_hi: usize,
    y_lo: usize,
    y_hi: usize,
}

fn slices_mut_4(buffers: &mut [Vec<f32>; 4], len: usize) -> [&mut [f32]; 4] {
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

fn hadamard_into(inputs: [&[f32]; 4], outputs: [&mut [f32]; 4]) {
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

fn hadamard_in_place(planes: [&mut [f32]; 4]) {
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

fn horizontal_window_sums<const W: usize>(diff: &[f32], horiz: &mut [f32], bw: usize, rect: Rect) {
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

fn vertical_window_sums<const W: usize>(horiz: &[f32], sums: &mut [f32], bw: usize, rect: Rect) {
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
    use crate::f64_to_f32;
    use crate::noise::PoissonGaussian;
    use crate::usize_to_f64;
    use proptest::{prop_assert, proptest};
    use rand::SeedableRng;
    use rand::rngs::StdRng;
    use rand_distr::{Distribution, Normal};

    #[test]
    fn strength_rejects_percent_above_100() {
        let error = Strength::new(101).expect_err("101 is outside 0..=100");
        assert_eq!(error.to_string(), "strength 101 is outside 0..=100");
        assert_eq!(Strength::new(0).expect("zero is valid").percent(), 0);
        assert_eq!(Strength::new(100).expect("100 is valid").percent(), 100);
    }

    #[test]
    fn default_wavelet_uses_documented_strengths() {
        let wavelet = Wavelet::default();
        assert_eq!(wavelet.luma(), Wavelet::DEFAULT_LUMA);
        assert_eq!(wavelet.chroma(), Wavelet::DEFAULT_CHROMA);
        assert_eq!(wavelet.luma().percent(), 35);
        assert_eq!(wavelet.chroma().percent(), 50);
    }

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
