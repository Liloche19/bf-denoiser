//! Binning normalised Bayer planes into RGB pixels.

use crate::channel::Channel;
use crate::error::MosaicError;
use crate::planes::Planes;

/// Side of the square block of photosites that becomes one RGB pixel.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum BinFactor {
    /// 2x2 photosite blocks.
    #[default]
    Two,
    /// 4x4 photosite blocks.
    Four,
}

impl BinFactor {
    /// Returns the block side in photosites: 2 or 4.
    pub const fn side(self) -> usize {
        match self {
            Self::Two => 2,
            Self::Four => 4,
        }
    }
}

/// An RGB image, row-major, one `[R, G, B]` triple per pixel; 0 is black, 1 is white.
#[derive(Debug, Clone, PartialEq)]
pub struct RgbImage {
    width: usize,
    height: usize,
    pixels: Vec<[f32; 3]>,
}

impl RgbImage {
    /// Creates an RGB image whose pixel count matches `width * height`.
    ///
    /// # Errors
    ///
    /// Returns [`MosaicError::ZeroDimension`] if either dimension is zero,
    /// [`MosaicError::DimensionsOverflow`] if the dimensions overflow, or
    /// [`MosaicError::LengthMismatch`] if the pixel count does not match.
    pub fn new(width: usize, height: usize, pixels: Vec<[f32; 3]>) -> Result<Self, MosaicError> {
        if width == 0 || height == 0 {
            return Err(MosaicError::ZeroDimension { width, height });
        }
        let Some(expected) = width.checked_mul(height) else {
            return Err(MosaicError::DimensionsOverflow { width, height });
        };
        if pixels.len() != expected {
            return Err(MosaicError::LengthMismatch {
                width,
                height,
                expected,
                actual: pixels.len(),
            });
        }
        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    /// Returns the image width in pixels.
    pub fn width(&self) -> usize {
        self.width
    }

    /// Returns the image height in pixels.
    pub fn height(&self) -> usize {
        self.height
    }

    /// Returns the row-major `[R, G, B]` pixels.
    pub fn pixels(&self) -> &[[f32; 3]] {
        &self.pixels
    }
}

/// Bins planes into RGB pixels, averaging each channel and preserving highlights.
///
/// Each block is `side / 2` samples wide and tall in every plane: one sample
/// for [`BinFactor::Two`], two for [`BinFactor::Four`]. Red and blue are the
/// mean of their block; green is the mean of the combined G1 and G2 blocks.
/// Rows and columns on the right and bottom that do not fill a block are
/// dropped.
///
/// If any sample in a channel's block is at or above 1.0 (the white level),
/// that output channel is exactly 1.0 and the other channels are unaffected.
/// Averaging a clipped photosite with unclipped ones would give a value below
/// white that looks valid, so the editor would no longer recognise the
/// highlight as blown and would turn it magenta after white balance. Negative
/// samples are not clamped, so averages of dark samples stay unbiased.
///
/// # Errors
///
/// Returns [`MosaicError::ZeroDimension`] with the output size if the planes
/// are too small to fill one block.
pub fn bin(planes: &Planes, factor: BinFactor) -> Result<RgbImage, MosaicError> {
    let k = factor.side() / 2;
    let out_width = planes.width() / k;
    let out_height = planes.height() / k;
    if out_width == 0 || out_height == 0 {
        return Err(MosaicError::ZeroDimension {
            width: out_width,
            height: out_height,
        });
    }
    let pixels = match factor {
        BinFactor::Two => bin_two(planes),
        BinFactor::Four => bin_four(planes),
    };
    RgbImage::new(out_width, out_height, pixels)
}

#[inline]
fn white_clipped(value: f32) -> f32 {
    if value >= 1.0 { 1.0 } else { value }
}

#[inline]
fn mean_two([first, second]: [f32; 2]) -> f32 {
    if first >= 1.0 || second >= 1.0 {
        1.0
    } else {
        first.midpoint(second)
    }
}

#[inline]
fn sum_four([first, second, third, fourth]: [f32; 4]) -> f32 {
    (first + second) + (third + fourth)
}

#[inline]
fn mean_four(samples: [f32; 4]) -> f32 {
    if samples.iter().any(|&value| value >= 1.0) {
        1.0
    } else {
        sum_four(samples) * 0.25
    }
}

#[inline]
fn mean_green_four(green_red: [f32; 4], green_blue: [f32; 4]) -> f32 {
    if green_red
        .iter()
        .chain(&green_blue)
        .any(|&value| value >= 1.0)
    {
        1.0
    } else {
        (sum_four(green_red) + sum_four(green_blue)) * 0.125
    }
}

fn bin_two(planes: &Planes) -> Vec<[f32; 3]> {
    let width = planes.width();
    let height = planes.height();
    let red = planes.get(Channel::R).data();
    let green_red = planes.get(Channel::G1).data();
    let green_blue = planes.get(Channel::G2).data();
    let blue = planes.get(Channel::B).data();
    let mut pixels = vec![[0.0_f32; 3]; width * height];

    let rows = red
        .chunks_exact(width)
        .zip(green_red.chunks_exact(width))
        .zip(green_blue.chunks_exact(width))
        .zip(blue.chunks_exact(width));
    for (rows, out_row) in rows.zip(pixels.chunks_exact_mut(width)) {
        let (((red_row, green_red_row), green_blue_row), blue_row) = rows;
        let values = red_row
            .iter()
            .zip(green_red_row)
            .zip(green_blue_row)
            .zip(blue_row)
            .zip(out_row);
        for (values, out_pixel) in values {
            let (((&red, &green_red), &green_blue), &blue) = values;
            *out_pixel = [
                white_clipped(red),
                mean_two([green_red, green_blue]),
                white_clipped(blue),
            ];
        }
    }
    pixels
}

fn blocks_2x2(block: &[f32], width: usize) -> impl Iterator<Item = [f32; 4]> + '_ {
    let (top, bottom) = block.split_at(width);
    let (top_pairs, _) = top.as_chunks::<2>();
    let (bottom_pairs, _) = bottom.as_chunks::<2>();
    top_pairs.iter().zip(bottom_pairs).map(
        |([top_left, top_right], [bottom_left, bottom_right])| {
            [*top_left, *top_right, *bottom_left, *bottom_right]
        },
    )
}

fn bin_four(planes: &Planes) -> Vec<[f32; 3]> {
    let width = planes.width();
    let out_width = width / 2;
    let out_height = planes.height() / 2;
    let red = planes.get(Channel::R).data();
    let green_red = planes.get(Channel::G1).data();
    let green_blue = planes.get(Channel::G2).data();
    let blue = planes.get(Channel::B).data();
    let mut pixels = vec![[0.0_f32; 3]; out_width * out_height];

    let row_blocks = red
        .chunks_exact(width * 2)
        .zip(green_red.chunks_exact(width * 2))
        .zip(green_blue.chunks_exact(width * 2))
        .zip(blue.chunks_exact(width * 2));
    for (blocks, out_row) in row_blocks.zip(pixels.chunks_exact_mut(out_width)) {
        let (((red_block, green_red_block), green_blue_block), blue_block) = blocks;
        let values = blocks_2x2(red_block, width)
            .zip(blocks_2x2(green_red_block, width))
            .zip(blocks_2x2(green_blue_block, width))
            .zip(blocks_2x2(blue_block, width))
            .zip(out_row);
        for (values, out_pixel) in values {
            let (((red, green_red), green_blue), blue) = values;
            *out_pixel = [
                mean_four(red),
                mean_green_four(green_red, green_blue),
                mean_four(blue),
            ];
        }
    }
    pixels
}
