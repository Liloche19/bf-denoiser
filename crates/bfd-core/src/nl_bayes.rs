//! Non-local Bayes (NL-Bayes) denoiser.
//!
//! Channel balancing, the Hadamard luminance/chrominance transform and the
//! locally unbiased inverse live in the shared [`crate::domain`] module. The
//! denoiser follows Lebrun, Buades and Morel (SIAM J. Imaging Sciences 2013).
//! A basic pass groups the most similar patches around every 4-pixel grid
//! reference, estimates their mean `m` and covariance `C`, and filters each
//! patch with `q = m + (I - a (C + r I)^-1)(p - m)` using `a = nv` and
//! `r = 0.05 nv`, where `nv` is the noise variance in every transformed plane.
//! Flat groups become their mean. Every filtered patch is written back and
//! averaged into a whole-image basic estimate. The final pass repeats the
//! search on that basic estimate, takes `m` and `C` from the basic patches and
//! filters the input patches with `a = r = nv`. The strength percentage `s`
//! maps to `fraction = s / 100`, the share of the predicted noise removed.
//! Only the last step applies it: `out = t + fraction * (estimate - t)`,
//! where `t` is the stabilised input. So 0 is the exact identity, 100 removes
//! all the noise the model predicts, and 70 leaves 30% of the grain amplitude.

use std::cmp::Ordering;

use crate::cast::{f64_to_f32, usize_to_f64};
use crate::channel::Channel;
use crate::denoise::Denoiser;
use crate::domain::{
    ChannelParams, InverseChannel, Tile, Weights, fill_mirror_maps, hadamard_in_place,
    load_stabilised_tile, unbiased_inverse_tile,
};
use crate::model::NoiseModel;
use crate::planes::{Plane, Planes};
use crate::strength::Strength;

/// Patch side length in pixels.
const PATCH: usize = 5;

/// Number of pixels in one patch.
const DIM: usize = PATCH * PATCH;

/// Search window radius around a reference patch, in pixels.
const WINDOW_RADIUS: usize = 17;

/// Length of one side of the search window.
const WINDOW_DIAMETER: usize = 2 * WINDOW_RADIUS + 1;

/// Maximum number of candidate patches in one search window.
const MAX_CANDIDATES: usize = WINDOW_DIAMETER * WINDOW_DIAMETER;

/// Spacing of reference patch top-left corners in image pixels.
const GRID: usize = 4;

/// Maximum number of patches kept in the basic estimate pass.
const SIMILAR_BASIC: usize = 60;

/// Maximum number of patches kept in the final estimate pass.
const SIMILAR_FINAL: usize = 40;

/// Group variance below `FLAT * nv` is treated as flat in the basic pass.
const FLAT: f32 = 1.05;

/// Ridge added to the covariance diagonal in the basic pass, times `nv`.
const RIDGE: f32 = 0.05;

/// Tile core side length in plane pixels.
const TILE: usize = 256;

/// Mirror margin for the locally unbiased inverse's 7x7 variance window.
const UNBIASED_MARGIN: usize = 3;

type Patch = [f32; DIM];
type Matrix = [[f32; DIM]; DIM];

/// Computes `a * b + c`, using FMA when the target has the instruction.
#[inline]
fn multiply_add(a: f32, b: f32, c: f32) -> f32 {
    // Baseline x86-64 has no FMA instruction: `f32::mul_add` becomes a call to
    // the `fmaf` library function for every element and blocks vectorisation.
    if cfg!(any(target_arch = "aarch64", target_feature = "fma")) {
        a.mul_add(b, c)
    } else {
        a * b + c
    }
}

/// Non-local Bayes denoiser with separate luminance and colour strengths.
///
/// Two passes work on patches of 5x5 pixels: the basic pass filters each patch
/// with the covariance of its most similar patches and averages all patches
/// written back into a basic estimate; the final pass repeats the search on
/// that basic estimate and filters the input patches with the covariance of
/// the basic patches. Luminance and colour are separated by the shared
/// Hadamard transform. A strength `s` maps to `fraction = s / 100`, and the
/// final blend `t + fraction * (estimate - t)` removes that share of the
/// predicted noise: 0 keeps the input exactly, 100 removes all the noise the
/// model predicts, and 70 leaves 30% of the grain amplitude. The default is
/// luma 70 and chroma 100. With both strengths zero, or with an image smaller
/// than the 5x5 patch, the input planes are returned unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NlBayes {
    luma: Strength,
    chroma: Strength,
}

impl NlBayes {
    /// Default luminance strength.
    pub const DEFAULT_LUMA: Strength = Strength(70);
    /// Default chrominance strength.
    pub const DEFAULT_CHROMA: Strength = Strength(100);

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
        let width = planes.width();
        let height = planes.height();
        // Without room for a 5x5 patch there is nothing to estimate.
        if width < PATCH || height < PATCH {
            return planes.clone();
        }
        let tile = tile.max(1);
        let weights = Weights::from_planes(planes, noise);
        let params = Channel::ALL.map(|channel| {
            ChannelParams::from_noise(noise.get(channel), weights.channel[channel.index()])
        });
        let noise_variance = weights.noise_variance;
        let len = width * height;

        let t = domain_planes(planes, &params);
        let grid = ReferenceGrid::new(width, height);

        let basic_config = PassConfig {
            keep: SIMILAR_BASIC,
            flat_threshold: Some(FLAT * noise_variance),
            a: [noise_variance; 4],
            r: [RIDGE * noise_variance; 4],
        };
        let final_config = PassConfig {
            keep: SIMILAR_FINAL,
            flat_threshold: None,
            a: [noise_variance; 4],
            r: [noise_variance; 4],
        };

        let mut workspace = Workspace::new(tile, width, height);
        let mut counts = vec![0_u32; len];
        let mut basic: [Vec<f32>; 4] = std::array::from_fn(|_| vec![0.0_f32; len]);
        {
            let input = PassInput {
                search: &t[0],
                source: std::array::from_fn(|c| t[c].as_slice()),
                guide: None,
            };
            let mut output = PassOutput {
                accum: &mut basic,
                counts: &mut counts,
            };
            run_pass(
                &grid,
                tile,
                &input,
                &basic_config,
                &mut workspace,
                &mut output,
            );
        }
        divide_accumulators(&mut basic, &counts);
        counts.fill(0);

        let mut estimate: [Vec<f32>; 4] = std::array::from_fn(|_| vec![0.0_f32; len]);
        {
            let input = PassInput {
                search: basic[0].as_slice(),
                source: std::array::from_fn(|c| t[c].as_slice()),
                guide: Some(std::array::from_fn(|c| basic[c].as_slice())),
            };
            let mut output = PassOutput {
                accum: &mut estimate,
                counts: &mut counts,
            };
            run_pass(
                &grid,
                tile,
                &input,
                &final_config,
                &mut workspace,
                &mut output,
            );
        }
        divide_accumulators(&mut estimate, &counts);
        drop(counts);
        drop(basic);
        drop(workspace);

        blend(
            &t,
            &mut estimate,
            [self.luma, self.chroma, self.chroma, self.chroma],
        );
        let mut out = t;
        reconstruct(planes, &params, &estimate, &mut out, tile);
        Planes::from_array(out.map(|data| Plane::from_parts(width, height, data)))
    }
}

impl Default for NlBayes {
    fn default() -> Self {
        Self::new(Self::DEFAULT_LUMA, Self::DEFAULT_CHROMA)
    }
}

impl Denoiser for NlBayes {
    fn denoise(&self, planes: &Planes, noise: &NoiseModel) -> Planes {
        (*self).denoise_tiled(planes, noise, TILE)
    }
}

/// Stabilises, balances and Hadamard-transforms the four whole-image planes.
fn domain_planes(planes: &Planes, params: &[ChannelParams; 4]) -> [Vec<f32>; 4] {
    let width = planes.width();
    let height = planes.height();
    let len = width * height;
    let mut buffers: [Vec<f32>; 4] = std::array::from_fn(|_| vec![0.0_f32; len]);
    let x_map: Vec<usize> = (0..width).collect();
    let y_map: Vec<usize> = (0..height).collect();
    for (index, buffer) in buffers.iter_mut().enumerate() {
        load_stabilised_tile(
            planes.get(Channel::ALL[index]).data(),
            width,
            &params[index],
            &x_map,
            &y_map,
            buffer,
        );
    }
    let [t0, t1, t2, t3] = &mut buffers;
    hadamard_in_place([
        t0.as_mut_slice(),
        t1.as_mut_slice(),
        t2.as_mut_slice(),
        t3.as_mut_slice(),
    ]);
    buffers
}

struct ReferenceGrid {
    width: usize,
    height: usize,
    xs: Vec<usize>,
    ys: Vec<usize>,
}

impl ReferenceGrid {
    fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            xs: grid_positions(width),
            ys: grid_positions(height),
        }
    }
}

fn grid_positions(size: usize) -> Vec<usize> {
    let last = size - PATCH;
    let mut positions: Vec<usize> = (0..=last).step_by(GRID).collect();
    if !last.is_multiple_of(GRID) {
        positions.push(last);
    }
    positions
}

#[derive(Debug, Clone, Copy, Default)]
struct Candidate {
    distance: f32,
    index: u16,
}

fn compare_candidates(left: Candidate, right: Candidate) -> Ordering {
    left.distance
        .total_cmp(&right.distance)
        .then_with(|| left.index.cmp(&right.index))
}

#[derive(Debug, Clone, Copy)]
struct FilterSpec {
    n: usize,
    a: f32,
    r: f32,
    flat_threshold: Option<f32>,
}

#[derive(Clone, Copy)]
struct PassConfig {
    keep: usize,
    flat_threshold: Option<f32>,
    a: [f32; 4],
    r: [f32; 4],
}

struct PassInput<'a> {
    search: &'a [f32],
    source: [&'a [f32]; 4],
    guide: Option<[&'a [f32]; 4]>,
}

struct PassOutput<'a> {
    accum: &'a mut [Vec<f32>; 4],
    counts: &'a mut [u32],
}

#[derive(Debug, Clone, Copy)]
struct LocalRegion {
    x: usize,
    y: usize,
    width: usize,
    height: usize,
}

struct GroupScratch {
    candidates: Box<[Candidate]>,
    selected: [(usize, usize); SIMILAR_BASIC],
    patches: [Patch; SIMILAR_BASIC],
    guide: [Patch; SIMILAR_BASIC],
    matrix: Matrix,
    inverse: Matrix,
    distances: [f32; WINDOW_DIAMETER],
}

struct Workspace {
    group: GroupScratch,
    local_acc: [Vec<f64>; 4],
    local_count: Vec<u32>,
}

impl Workspace {
    fn new(tile: usize, width: usize, height: usize) -> Self {
        let local_width = (tile.min(width) + 2 * WINDOW_RADIUS + PATCH - 1).min(width);
        let local_height = (tile.min(height) + 2 * WINDOW_RADIUS + PATCH - 1).min(height);
        let local_len = local_width * local_height;
        Self {
            group: GroupScratch {
                candidates: vec![Candidate::default(); MAX_CANDIDATES].into_boxed_slice(),
                selected: [(0, 0); SIMILAR_BASIC],
                patches: [[0.0_f32; DIM]; SIMILAR_BASIC],
                guide: [[0.0_f32; DIM]; SIMILAR_BASIC],
                matrix: [[0.0_f32; DIM]; DIM],
                inverse: [[0.0_f32; DIM]; DIM],
                distances: [0.0_f32; WINDOW_DIAMETER],
            },
            local_acc: std::array::from_fn(|_| vec![0.0_f64; local_len]),
            local_count: vec![0_u32; local_len],
        }
    }
}

fn run_pass(
    grid: &ReferenceGrid,
    tile: usize,
    input: &PassInput<'_>,
    config: &PassConfig,
    workspace: &mut Workspace,
    output: &mut PassOutput<'_>,
) {
    let width = grid.width;
    let height = grid.height;
    let mut tile_y = 0;
    while tile_y < height {
        let tile_h = tile.min(height - tile_y);
        let mut tile_x = 0;
        while tile_x < width {
            let tile_w = tile.min(width - tile_x);
            process_tile(
                grid,
                (tile_x, tile_y),
                (tile_w, tile_h),
                input,
                config,
                workspace,
                output,
            );
            tile_x += tile_w;
        }
        tile_y += tile_h;
    }
}

fn process_tile(
    grid: &ReferenceGrid,
    (tile_x, tile_y): (usize, usize),
    (tile_w, tile_h): (usize, usize),
    input: &PassInput<'_>,
    config: &PassConfig,
    workspace: &mut Workspace,
    output: &mut PassOutput<'_>,
) {
    let width = grid.width;
    let height = grid.height;
    let region = local_region(tile_x, tile_y, tile_w, tile_h, width, height);
    let local_len = region.width * region.height;
    let Workspace {
        group,
        local_acc,
        local_count,
    } = workspace;
    for plane in local_acc.iter_mut() {
        plane[..local_len].fill(0.0_f64);
    }
    local_count[..local_len].fill(0);

    let xs_start = grid.xs.partition_point(|&x| x < tile_x);
    let xs_end = grid.xs.partition_point(|&x| x < tile_x + tile_w);
    let ys_start = grid.ys.partition_point(|&y| y < tile_y);
    let ys_end = grid.ys.partition_point(|&y| y < tile_y + tile_h);
    {
        let mut context = TileContext {
            width,
            height,
            region_x: region.x,
            region_y: region.y,
            region_width: region.width,
            search: input.search,
            source: input.source,
            guide: input.guide,
            config: *config,
            group: &mut *group,
            local_acc: &mut *local_acc,
            local_count: &mut *local_count,
        };
        for &ry in &grid.ys[ys_start..ys_end] {
            for &rx in &grid.xs[xs_start..xs_end] {
                context.process_reference(rx, ry);
            }
        }
    }
    commit_tile(
        output.accum,
        output.counts,
        width,
        region,
        local_acc,
        local_count,
    );
}

fn local_region(
    tile_x: usize,
    tile_y: usize,
    tile_w: usize,
    tile_h: usize,
    width: usize,
    height: usize,
) -> LocalRegion {
    let x = tile_x.saturating_sub(WINDOW_RADIUS);
    let y = tile_y.saturating_sub(WINDOW_RADIUS);
    let after = WINDOW_RADIUS + PATCH - 1;
    let x_end = (tile_x + tile_w).saturating_add(after).min(width);
    let y_end = (tile_y + tile_h).saturating_add(after).min(height);
    LocalRegion {
        x,
        y,
        width: x_end - x,
        height: y_end - y,
    }
}

struct TileContext<'a, 'b> {
    width: usize,
    height: usize,
    region_x: usize,
    region_y: usize,
    region_width: usize,
    search: &'a [f32],
    source: [&'a [f32]; 4],
    guide: Option<[&'a [f32]; 4]>,
    config: PassConfig,
    group: &'b mut GroupScratch,
    local_acc: &'b mut [Vec<f64>; 4],
    local_count: &'b mut [u32],
}

impl TileContext<'_, '_> {
    fn process_reference(&mut self, rx: usize, ry: usize) {
        let keep = self.config.keep;
        let n = select_candidates(
            self.search,
            self.width,
            self.height,
            (rx, ry),
            keep,
            self.group,
        );
        let width = self.width;
        let source = self.source;
        let guide_planes = self.guide;
        let config = self.config;
        let region_x = self.region_x;
        let region_y = self.region_y;
        let region_width = self.region_width;
        let GroupScratch {
            selected,
            patches,
            guide,
            matrix,
            inverse,
            ..
        } = self.group;
        for plane_index in 0..4 {
            for (index, &(x, y)) in selected[..n].iter().enumerate() {
                patches[index] = gather_patch(source[plane_index], width, x, y);
            }
            let spec = FilterSpec {
                n,
                a: config.a[plane_index],
                r: config.r[plane_index],
                flat_threshold: config.flat_threshold,
            };
            if let Some(guide_planes) = guide_planes {
                for (index, &(x, y)) in selected[..n].iter().enumerate() {
                    guide[index] = gather_patch(guide_planes[plane_index], width, x, y);
                }
                filter_group(&mut patches[..n], &guide[..n], matrix, inverse, spec);
            } else {
                filter_group(&mut patches[..n], &[], matrix, inverse, spec);
            }
            for (index, &(x, y)) in selected[..n].iter().enumerate() {
                add_patch(
                    &mut self.local_acc[plane_index],
                    region_width,
                    x - region_x,
                    y - region_y,
                    &patches[index],
                );
            }
        }
        for &(x, y) in &selected[..n] {
            increment_patch(self.local_count, region_width, x - region_x, y - region_y);
        }
    }
}

fn commit_tile(
    accum: &mut [Vec<f32>; 4],
    counts: &mut [u32],
    image_width: usize,
    region: LocalRegion,
    local_acc: &[Vec<f64>; 4],
    local_count: &[u32],
) {
    for row in 0..region.height {
        let global_base = (region.y + row) * image_width + region.x;
        let global_end = global_base + region.width;
        let local_base = row * region.width;
        let local_end = local_base + region.width;
        for plane_index in 0..4 {
            let source = &local_acc[plane_index][local_base..local_end];
            let destination = &mut accum[plane_index][global_base..global_end];
            for (value, &increment) in destination.iter_mut().zip(source) {
                *value = f64_to_f32(f64::from(*value) + increment);
            }
        }
        let source = &local_count[local_base..local_end];
        let destination = &mut counts[global_base..global_end];
        for (value, &increment) in destination.iter_mut().zip(source) {
            *value += increment;
        }
    }
}

fn divide_accumulators(accum: &mut [Vec<f32>; 4], counts: &[u32]) {
    for plane in accum {
        for (value, &count) in plane.iter_mut().zip(counts) {
            *value /= f64_to_f32(f64::from(count));
        }
    }
}

fn select_candidates(
    search: &[f32],
    width: usize,
    height: usize,
    reference: (usize, usize),
    keep: usize,
    scratch: &mut GroupScratch,
) -> usize {
    let (ref_x, ref_y) = reference;
    let reference_patch = gather_patch(search, width, ref_x, ref_y);
    let x_lo = ref_x.saturating_sub(WINDOW_RADIUS);
    let x_hi = ref_x.saturating_add(WINDOW_RADIUS).min(width - PATCH);
    let y_lo = ref_y.saturating_sub(WINDOW_RADIUS);
    let y_hi = ref_y.saturating_add(WINDOW_RADIUS).min(height - PATCH);
    let count_x = x_hi - x_lo + 1;
    let GroupScratch {
        candidates,
        selected,
        distances,
        ..
    } = scratch;
    let mut position = 0_u16;
    for candidate_y in y_lo..=y_hi {
        let dist = &mut distances[..count_x];
        dist.fill(0.0);
        for patch_row in 0..PATCH {
            let row_base = (candidate_y + patch_row) * width;
            let row = &search[row_base..row_base + width];
            for patch_col in 0..PATCH {
                let reference_value = reference_patch[patch_row * PATCH + patch_col];
                let shifted = &row[x_lo + patch_col..];
                for (distance, &sample) in dist.iter_mut().zip(shifted) {
                    let difference = sample - reference_value;
                    *distance = multiply_add(difference, difference, *distance);
                }
            }
        }
        for (offset, &distance) in dist.iter().enumerate() {
            let x = x_lo + offset;
            let distance = if x == ref_x && candidate_y == ref_y {
                -1.0
            } else {
                distance
            };
            candidates[usize::from(position)] = Candidate {
                distance,
                index: position,
            };
            position += 1;
        }
    }
    let total = usize::from(position);
    let keep = keep.min(total);
    if total > keep {
        candidates[..total]
            .select_nth_unstable_by(keep - 1, |left, right| compare_candidates(*left, *right));
    }
    for (slot, candidate) in candidates[..keep].iter().enumerate() {
        let local_index = usize::from(candidate.index);
        let row = local_index / count_x;
        let column = local_index - row * count_x;
        selected[slot] = (x_lo + column, y_lo + row);
    }
    keep
}

fn gather_patch(plane: &[f32], width: usize, x: usize, y: usize) -> Patch {
    let mut patch = [0.0_f32; DIM];
    for row in 0..PATCH {
        let start = (y + row) * width + x;
        let source = &plane[start..start + PATCH];
        patch[row * PATCH..(row + 1) * PATCH].copy_from_slice(source);
    }
    patch
}

fn add_patch(accum: &mut [f64], stride: usize, x: usize, y: usize, patch: &Patch) {
    for row in 0..PATCH {
        let start = (y + row) * stride + x;
        let destination = &mut accum[start..start + PATCH];
        let source = &patch[row * PATCH..(row + 1) * PATCH];
        for (value, &increment) in destination.iter_mut().zip(source) {
            *value += f64::from(increment);
        }
    }
}

fn increment_patch(counts: &mut [u32], stride: usize, x: usize, y: usize) {
    for row in 0..PATCH {
        let start = (y + row) * stride + x;
        for cell in &mut counts[start..start + PATCH] {
            *cell += 1;
        }
    }
}

/// Filters one group of patches in place with its Bayesian estimate.
///
/// The group statistics come from `guide` (the basic patches) when it is not
/// empty, otherwise from `patches` itself. The flat test only runs in the basic
/// pass, where `flat_threshold` is `Some(FLAT * nv)`. Each patch becomes
/// `p - a (C + r I)^-1 (p - m)`, and the group is left unchanged if the
/// covariance matrix is not positive definite.
fn filter_group(
    patches: &mut [Patch],
    guide: &[Patch],
    matrix: &mut Matrix,
    inverse: &mut Matrix,
    spec: FilterSpec,
) {
    if let Some(threshold) = spec.flat_threshold {
        let reference = patches[0][0];
        let mut sum = 0.0_f32;
        let mut sum_squares = 0.0_f32;
        for patch in &patches[..spec.n] {
            for &value in patch {
                let offset = value - reference;
                sum += offset;
                sum_squares += offset * offset;
            }
        }
        let m = f64_to_f32(usize_to_f64(DIM * spec.n));
        let variance = (sum_squares - sum * sum / m) / (m - 1.0);
        if variance < threshold {
            let mean = reference + sum / m;
            let constant = [mean; DIM];
            for patch in &mut patches[..spec.n] {
                *patch = constant;
            }
            return;
        }
    }

    let stats: &[Patch] = if guide.is_empty() {
        &patches[..spec.n]
    } else {
        &guide[..spec.n]
    };
    let mut mean = [0.0_f32; DIM];
    for patch in stats {
        for (sum, &value) in mean.iter_mut().zip(patch) {
            *sum += value;
        }
    }
    let inv_n = 1.0 / f64_to_f32(usize_to_f64(spec.n));
    for value in &mut mean {
        *value *= inv_n;
    }

    for row in matrix.iter_mut() {
        row.fill(0.0);
    }
    for patch in stats {
        let mut residual = [0.0_f32; DIM];
        for ((out, &value), &mean_value) in residual.iter_mut().zip(patch).zip(&mean) {
            *out = value - mean_value;
        }
        for (matrix_row, &row_value) in matrix.iter_mut().zip(&residual) {
            for (accumulator, &other) in matrix_row.iter_mut().zip(&residual) {
                *accumulator = multiply_add(row_value, other, *accumulator);
            }
        }
    }
    let scale = if spec.n > 1 {
        1.0 / f64_to_f32(usize_to_f64(spec.n - 1))
    } else {
        0.0
    };
    for i in 0..DIM {
        for j in 0..=i {
            let diagonal = if i == j { spec.r } else { 0.0 };
            let value = matrix[i][j] * scale + diagonal;
            matrix[i][j] = value;
            matrix[j][i] = value;
        }
    }

    if !invert_spd(matrix, inverse) {
        return;
    }

    for patch in &mut patches[..spec.n] {
        let mut residual = [0.0_f32; DIM];
        for ((out, &value), &mean_value) in residual.iter_mut().zip(&*patch).zip(&mean) {
            *out = value - mean_value;
        }
        let mut filtered = [0.0_f32; DIM];
        for (&coefficient, row) in residual.iter().zip(inverse.iter()) {
            for (out, &entry) in filtered.iter_mut().zip(row) {
                *out = multiply_add(coefficient, entry, *out);
            }
        }
        for (value, &delta) in patch.iter_mut().zip(&filtered) {
            *value -= spec.a * delta;
        }
    }
}

fn invert_spd(matrix: &mut Matrix, inverse: &mut Matrix) -> bool {
    if !cholesky_in_place(matrix) {
        return false;
    }
    invert_lower_in_place(matrix);
    inverse_from_lower(matrix, inverse);
    true
}

fn cholesky_in_place(matrix: &mut Matrix) -> bool {
    let mut column = [0.0_f32; DIM];
    for k in 0..DIM {
        let pivot = matrix[k][k];
        if !(pivot.is_finite() && pivot > 0.0) {
            return false;
        }
        let diagonal = pivot.sqrt();
        let inv_diagonal = 1.0 / diagonal;
        matrix[k][k] = diagonal;
        for i in (k + 1)..DIM {
            let value = matrix[i][k] * inv_diagonal;
            matrix[i][k] = value;
            column[i] = value;
        }
        for i in (k + 1)..DIM {
            let factor = column[i];
            let row = &mut matrix[i];
            for (value, &other) in row[k + 1..=i].iter_mut().zip(&column[k + 1..=i]) {
                *value = multiply_add(-factor, other, *value);
            }
        }
    }
    true
}

fn invert_lower_in_place(lower: &mut Matrix) {
    let mut inverse_row = [0.0_f32; DIM];
    for i in 0..DIM {
        let diagonal = lower[i][i];
        let inv_diagonal = 1.0 / diagonal;
        inverse_row[..i].fill(0.0);
        for k in 0..i {
            let coefficient = lower[i][k];
            for (out, &value) in inverse_row[..=k].iter_mut().zip(&lower[k][..=k]) {
                *out = multiply_add(coefficient, value, *out);
            }
        }
        for j in 0..i {
            lower[i][j] = -inverse_row[j] * inv_diagonal;
        }
        lower[i][i] = inv_diagonal;
    }
}

fn inverse_from_lower(lower: &Matrix, inverse: &mut Matrix) {
    for row in inverse.iter_mut() {
        row.fill(0.0);
    }
    for (k, lower_row) in lower.iter().enumerate() {
        for i in 0..=k {
            let coefficient = lower_row[i];
            for j in 0..=i {
                inverse[i][j] = multiply_add(coefficient, lower_row[j], inverse[i][j]);
            }
        }
    }
    for i in 0..DIM {
        for j in 0..i {
            inverse[j][i] = inverse[i][j];
        }
    }
}

/// Blends the transformed final estimate with the stabilised input.
///
/// Strength `s` maps to `fraction = s / 100`, and each plane becomes
/// `t + fraction * (estimate - t)`. Strength 0 keeps `t` bit for bit.
fn blend(t: &[Vec<f32>; 4], estimate: &mut [Vec<f32>; 4], strengths: [Strength; 4]) {
    for (plane_index, &strength) in strengths.iter().enumerate() {
        let source = &t[plane_index];
        let destination = &mut estimate[plane_index];
        if strength.percent() == 0 {
            destination.copy_from_slice(source);
        } else {
            let fraction = f64_to_f32(f64::from(strength.percent()) / 100.0);
            for (value, &original) in destination.iter_mut().zip(source) {
                *value = original + fraction * (*value - original);
            }
        }
    }
}

/// Inverse Hadamard transform and locally unbiased inverse, tile by tile.
///
/// Tiles use a mirrored margin of 3 pixels so the 7x7 removed-variance window
/// reaches every pixel of the core. Clipped samples and the 0..1 clamp come
/// from the shared inverse.
fn reconstruct(
    planes: &Planes,
    params: &[ChannelParams; 4],
    transformed: &[Vec<f32>; 4],
    out: &mut [Vec<f32>; 4],
    tile: usize,
) {
    let width = planes.width();
    let height = planes.height();
    let max_width = tile.min(width) + 2 * UNBIASED_MARGIN;
    let max_height = tile.min(height) + 2 * UNBIASED_MARGIN;
    let scratch_len = max_width * max_height;
    let mut work: [Vec<f32>; 4] = std::array::from_fn(|_| vec![0.0_f32; scratch_len]);
    let mut input = vec![0.0_f32; scratch_len];
    let mut diff = vec![0.0_f32; scratch_len];
    let mut horiz = vec![0.0_f32; scratch_len];
    let mut sums = vec![0.0_f32; scratch_len];
    let mut x_map = vec![0_usize; max_width];
    let mut y_map = vec![0_usize; max_height];

    let mut tile_y = 0;
    while tile_y < height {
        let tile_h = tile.min(height - tile_y);
        let mut tile_x = 0;
        while tile_x < width {
            let tile_w = tile.min(width - tile_x);
            let bw = tile_w + 2 * UNBIASED_MARGIN;
            let bh = tile_h + 2 * UNBIASED_MARGIN;
            let len = bw * bh;
            let image_tile = Tile {
                x: tile_x,
                y: tile_y,
                width: tile_w,
                height: tile_h,
                image_width: width,
                image_height: height,
            };
            let x_slice = &mut x_map[..bw];
            let y_slice = &mut y_map[..bh];
            fill_mirror_maps(UNBIASED_MARGIN, &image_tile, x_slice, y_slice);
            let x_slice: &[usize] = x_slice;
            let y_slice: &[usize] = y_slice;

            for (index, buffer) in work.iter_mut().enumerate() {
                load_mirrored(
                    &transformed[index],
                    width,
                    x_slice,
                    y_slice,
                    &mut buffer[..len],
                );
            }
            {
                let [w0, w1, w2, w3] = &mut work;
                hadamard_in_place([
                    &mut w0[..len],
                    &mut w1[..len],
                    &mut w2[..len],
                    &mut w3[..len],
                ]);
            }
            for index in 0..4 {
                let original = planes.get(Channel::ALL[index]).data();
                load_stabilised_tile(
                    original,
                    width,
                    &params[index],
                    x_slice,
                    y_slice,
                    &mut input[..len],
                );
                let mut channel = InverseChannel {
                    params: params[index],
                    input: &input[..len],
                    reconstructed: &work[index][..len],
                    original,
                    output: &mut out[index],
                    diff: &mut diff[..len],
                    horiz: &mut horiz[..len],
                    sums: &mut sums[..len],
                };
                unbiased_inverse_tile(UNBIASED_MARGIN, &image_tile, &mut channel);
            }
            tile_x += tile_w;
        }
        tile_y += tile_h;
    }
}

fn load_mirrored(
    plane: &[f32],
    image_width: usize,
    x_map: &[usize],
    y_map: &[usize],
    dst: &mut [f32],
) {
    let bw = x_map.len();
    for (by, &sy) in y_map.iter().enumerate() {
        let source_row = &plane[sy * image_width..(sy + 1) * image_width];
        let destination_row = &mut dst[by * bw..(by + 1) * bw];
        for (slot, &sx) in destination_row.iter_mut().zip(x_map) {
            *slot = source_row[sx];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cast::f64_to_f32;
    use crate::test_support::noisy_scene;
    use rand::SeedableRng;
    use rand::rngs::StdRng;
    use rand_distr::{Distribution, Normal};

    #[test]
    fn default_nl_bayes_uses_documented_strengths() {
        let nl_bayes = NlBayes::default();
        assert_eq!(nl_bayes.luma(), NlBayes::DEFAULT_LUMA);
        assert_eq!(nl_bayes.chroma(), NlBayes::DEFAULT_CHROMA);
        assert_eq!(nl_bayes.luma().percent(), 70);
        assert_eq!(nl_bayes.chroma().percent(), 100);
    }

    #[test]
    fn flat_group_filter_is_shift_invariant() {
        let normal = Normal::new(0.0, 1.0).expect("valid normal");
        let n = SIMILAR_BASIC;
        let spec = FilterSpec {
            n,
            a: 1.0,
            r: RIDGE,
            flat_threshold: Some(FLAT),
        };
        for sigma in [0.5_f32, 3.0] {
            let mut rng = StdRng::seed_from_u64(7);
            let mut patches = [[0.0_f32; DIM]; SIMILAR_BASIC];
            for patch in &mut patches[..n] {
                for value in patch {
                    *value = f64_to_f32(f64::from(sigma) * normal.sample(&mut rng));
                }
            }
            let mut shifted = patches;
            for patch in &mut shifted[..n] {
                for value in patch {
                    *value += 600.0;
                }
            }
            let mut matrix = [[0.0_f32; DIM]; DIM];
            let mut inverse = [[0.0_f32; DIM]; DIM];
            filter_group(&mut patches[..n], &[], &mut matrix, &mut inverse, spec);
            filter_group(&mut shifted[..n], &[], &mut matrix, &mut inverse, spec);
            for (index, (base, shifted)) in patches[..n].iter().zip(&shifted[..n]).enumerate() {
                for (column, (&base, &shifted)) in base.iter().zip(shifted).enumerate() {
                    let error = (shifted - (base + 600.0)).abs();
                    assert!(
                        error <= 1e-2,
                        "sigma {sigma}, patch {index}, sample {column}: \
                         shifted {shifted} vs base + 600 = {} (error {error})",
                        base + 600.0
                    );
                }
            }
        }
    }

    #[test]
    fn spd_inverse_times_matrix_is_identity() {
        let normal = Normal::new(0.0, 0.5).expect("valid normal");
        let mut rng = StdRng::seed_from_u64(0x5EED);
        for matrix_index in 0..3 {
            let mut g = [[0.0_f32; DIM]; DIM];
            for row in &mut g {
                for value in row {
                    *value = f64_to_f32(normal.sample(&mut rng));
                }
            }
            let mut matrix = [[0.0_f32; DIM]; DIM];
            for i in 0..DIM {
                for j in 0..DIM {
                    let mut sum = 0.0_f32;
                    for k in 0..DIM {
                        sum += g[i][k] * g[j][k];
                    }
                    matrix[i][j] = sum + if i == j { 1.0 } else { 0.0 };
                }
            }
            let original = matrix;
            let mut inverse = [[0.0_f32; DIM]; DIM];
            let inverted = invert_spd(&mut matrix, &mut inverse);
            assert!(inverted, "matrix {matrix_index} was not positive definite");
            let mut product = [[0.0_f32; DIM]; DIM];
            for (row, inverse_row) in product.iter_mut().zip(&inverse) {
                for (&coefficient, original_row) in inverse_row.iter().zip(&original) {
                    for (out, &value) in row.iter_mut().zip(original_row) {
                        *out += coefficient * value;
                    }
                }
            }
            let mut max_error = 0.0_f32;
            for (i, row) in product.iter().enumerate() {
                for (j, &value) in row.iter().enumerate() {
                    let expected = if i == j { 1.0 } else { 0.0 };
                    max_error = max_error.max((value - expected).abs());
                }
            }
            assert!(
                max_error <= 1e-3,
                "matrix {matrix_index} inverse error was {max_error}"
            );
        }
    }

    #[test]
    fn result_does_not_depend_on_the_tile_size() {
        let width = 300;
        let height = 210;
        let (planes, model) = noisy_scene(width, height);
        let nl_bayes = NlBayes::default();
        let reference = nl_bayes.denoise_tiled(&planes, &model, 64);
        for tile in [100, 1024] {
            let other = nl_bayes.denoise_tiled(&planes, &model, tile);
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
                max_difference <= 1e-5,
                "tile {tile} differs from tile 64 by {max_difference}"
            );
        }
    }
}
