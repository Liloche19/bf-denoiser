use std::path::Path;

use bfd_core::{CfaPattern, Mosaic, MosaicError, MosaicFormat};
use rawler::cfa::{CFA, CFAColor};
use rawler::decoders::{FormatHint, RawDecodeParams, RawMetadata, WellKnownIFD};
use rawler::formats::tiff::{Rational, Value};
use rawler::rawimage::{CFAConfig, RawImageData, RawPhotometricInterpretation};
use rawler::rawsource::RawSource;

use crate::error::Error;

/// A decoded RAW file: the active-area mosaic and what is needed to write it back as a DNG.
#[derive(Debug, Clone)]
pub struct RawImage {
    /// The active-area Bayer mosaic.
    pub mosaic: Mosaic,
    /// Camera metadata and sensor frame.
    pub metadata: Metadata,
}

/// Camera metadata and sensor frame of a decoded RAW file.
#[derive(Debug, Clone)]
pub struct Metadata {
    /// The full sensor frame exactly as rawler decoded it.
    pub(crate) frame: rawler::RawImage,
    /// EXIF and camera metadata from rawler.
    pub(crate) exif: RawMetadata,
    /// DNG raw IFD tags copied from the input.
    pub(crate) dng_raw_tags: Vec<(u16, Value)>,
    /// DNG root IFD tags copied from the input.
    pub(crate) dng_root_tags: Vec<(u16, Value)>,
    /// XMP packet of the input file, if any.
    pub(crate) xpacket: Option<Vec<u8>>,
    /// Mosaic top-left pixel position inside the sensor frame.
    pub(crate) origin: (usize, usize),
    /// Bit depth of the samples stored in the frame.
    pub(crate) bit_depth: u8,
}

impl Metadata {
    /// Returns rawler's cleaned camera make, for example `"Canon"`.
    pub fn make(&self) -> &str {
        &self.exif.make
    }

    /// Returns rawler's cleaned camera model, for example `"EOS R7"`.
    pub fn model(&self) -> &str {
        &self.exif.model
    }

    /// Returns rawler's recommended crop area relative to the mosaic origin.
    pub fn default_crop(&self) -> Option<CropArea> {
        let crop = self.frame.crop_area?;
        let (origin_x, origin_y) = self.origin;
        let (_, _, mosaic_width, mosaic_height) = mosaic_area(&self.frame);
        let left = crop.x().max(origin_x);
        let top = crop.y().max(origin_y);
        let right = (crop.x() + crop.width()).min(origin_x + mosaic_width);
        let bottom = (crop.y() + crop.height()).min(origin_y + mosaic_height);
        if left >= right || top >= bottom {
            return None;
        }
        Some(CropArea {
            left: left - origin_x,
            top: top - origin_y,
            width: right - left,
            height: bottom - top,
        })
    }
}

/// Rectangle of the recommended crop, relative to the mosaic origin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CropArea {
    /// Left offset in pixels.
    pub left: usize,
    /// Top offset in pixels.
    pub top: usize,
    /// Width in pixels.
    pub width: usize,
    /// Height in pixels.
    pub height: usize,
}

/// Decodes a camera RAW file into its active-area Bayer mosaic.
///
/// # Errors
///
/// Returns [`Error::Decode`] if the file cannot be read or decoded,
/// [`Error::Unsupported`] if the image is not a 2x2 Bayer mosaic of integer
/// samples, or [`Error::Mosaic`] if the decoded data does not form a valid
/// mosaic.
pub fn decode(path: &Path) -> Result<RawImage, Error> {
    let source = RawSource::new(path).map_err(|error| decode_error(path, error))?;
    let decoder = rawler::get_decoder(&source).map_err(|error| decode_error(path, error))?;
    let params = RawDecodeParams { image_index: 0 };
    let frame = decoder
        .raw_image(&source, &params, false)
        .map_err(|error| decode_error(path, error))?;
    let mut exif = decoder
        .raw_metadata(&source, &params)
        .map_err(|error| decode_error(path, error))?;
    let dng_raw_tags = ifd_tags(
        decoder
            .ifd(WellKnownIFD::VirtualDngRawTags)
            .map_err(|error| decode_error(path, error))?,
    );
    let dng_root_tags = ifd_tags(
        decoder
            .ifd(WellKnownIFD::VirtualDngRootTags)
            .map_err(|error| decode_error(path, error))?,
    );
    let xpacket = decoder
        .xpacket(&source, &params)
        .map_err(|error| decode_error(path, error))?;
    let format_hint = decoder.format_hint();
    if format_hint == FormatHint::CR3 {
        // rawler replaces the input LensModel with the lens database spelling;
        // the matched key is the input's LensModel, so keep it.
        if let Some(name) = exif
            .lens
            .as_ref()
            .and_then(|lens| lens.identifiers.name.as_deref())
        {
            exif.exif.lens_model = Some(name.to_owned());
        }
    }

    if frame.cpp != 1 {
        return Err(unsupported(
            path,
            format!(
                "image has {} components per pixel, expected 1 for a Bayer mosaic",
                frame.cpp
            ),
        ));
    }
    let RawImageData::Integer(frame_samples) = &frame.data else {
        return Err(unsupported(
            path,
            "image samples are floating point, expected integer samples".to_owned(),
        ));
    };
    let RawPhotometricInterpretation::Cfa(config) = &frame.photometric else {
        return Err(unsupported(
            path,
            format!(
                "photometric interpretation is {:?}, expected CFA",
                frame.photometric
            ),
        ));
    };

    let (origin_x, origin_y, width, height) = mosaic_area(&frame);
    let format = mosaic_format(path, &frame, config, format_hint, origin_x, origin_y)?;

    let fits = origin_x
        .checked_add(width)
        .zip(origin_y.checked_add(height))
        .is_some_and(|(right, bottom)| right <= frame.width && bottom <= frame.height);
    if !fits {
        return Err(unsupported(
            path,
            "mosaic area does not fit inside the decoded frame".to_owned(),
        ));
    }
    let Some(capacity) = width.checked_mul(height) else {
        return Err(Error::Mosaic {
            path: path.to_path_buf(),
            source: MosaicError::DimensionsOverflow { width, height },
        });
    };
    let mut samples = Vec::with_capacity(capacity);
    for y in 0..height {
        let start = (origin_y + y) * frame.width + origin_x;
        samples.extend_from_slice(&frame_samples[start..start + width]);
    }
    let mosaic = Mosaic::new(width, height, samples, format).map_err(|source| Error::Mosaic {
        path: path.to_path_buf(),
        source,
    })?;

    Ok(RawImage {
        mosaic,
        metadata: Metadata {
            frame,
            exif,
            dng_raw_tags,
            dng_root_tags,
            xpacket,
            origin: (origin_x, origin_y),
            bit_depth: format.bit_depth(),
        },
    })
}

pub(crate) fn mosaic_area(frame: &rawler::RawImage) -> (usize, usize, usize, usize) {
    let (x, y, width, height) = match frame.active_area {
        Some(area) => (area.x(), area.y(), area.width(), area.height()),
        None => (0, 0, frame.width, frame.height),
    };
    (x, y, width - width % 2, height - height % 2)
}

fn mosaic_format(
    path: &Path,
    frame: &rawler::RawImage,
    config: &CFAConfig,
    format_hint: FormatHint,
    origin_x: usize,
    origin_y: usize,
) -> Result<MosaicFormat, Error> {
    let cfa = config.cfa.shift(origin_x, origin_y);
    let pattern = cfa_pattern(path, &cfa, &config.colors.colors)?;
    let black_levels = black_levels(path, frame, pattern, origin_x, origin_y)?;

    let raw_white = frame
        .whitelevel
        .0
        .first()
        .copied()
        .ok_or_else(|| unsupported(path, "decoded frame has no white level".to_owned()))?;
    let bit_depth = if format_hint == FormatHint::CR3 {
        // rawler reports 16 bits per sample for CR3 regardless of the sensor depth.
        bits_for(raw_white)
    } else {
        u8::try_from(frame.bps)
            .ok()
            .filter(|bits| (1..=16).contains(bits))
            .ok_or_else(|| {
                unsupported(
                    path,
                    format!("bits per sample {} is outside 1..=16", frame.bps),
                )
            })?
    };
    let raw_white = if format_hint == FormatHint::CR3 {
        // rawler reads Canon's LinearityUpperMargin (12735 on the R7) as the white level; the sensor's code range ends at 2^bits - 1, as in LibRaw. See save/raw-io/01-white-level.
        (1u32 << bit_depth) - 1
    } else {
        raw_white
    };
    let white_level = u16::try_from(raw_white).map_err(|_| {
        unsupported(
            path,
            format!("white level {raw_white} does not fit in 16 bits"),
        )
    })?;

    MosaicFormat::new(pattern, black_levels, white_level, bit_depth).map_err(|source| {
        Error::Mosaic {
            path: path.to_path_buf(),
            source,
        }
    })
}

fn cfa_pattern(path: &Path, cfa: &CFA, colors: &[CFAColor]) -> Result<CfaPattern, Error> {
    cfa_pattern_from(cfa, colors).map_err(|reason| unsupported(path, reason))
}

pub(crate) fn cfa_pattern_from(cfa: &CFA, colors: &[CFAColor]) -> Result<CfaPattern, String> {
    if cfa.width != 2 || cfa.height != 2 {
        return Err(format!(
            "CFA pattern is {}x{}, expected a 2x2 Bayer pattern",
            cfa.width, cfa.height
        ));
    }
    let color_at = |row: usize, col: usize| -> Result<CFAColor, String> {
        let index = cfa.color_at(row, col);
        colors
            .get(index)
            .copied()
            .ok_or_else(|| format!("CFA color index {index} is outside the color table"))
    };
    let top_left = color_at(0, 0)?;
    let top_right = color_at(0, 1)?;
    let bottom_left = color_at(1, 0)?;
    let bottom_right = color_at(1, 1)?;
    match (top_left, top_right, bottom_left, bottom_right) {
        (CFAColor::RED, CFAColor::GREEN, CFAColor::GREEN, CFAColor::BLUE) => Ok(CfaPattern::Rggb),
        (CFAColor::BLUE, CFAColor::GREEN, CFAColor::GREEN, CFAColor::RED) => Ok(CfaPattern::Bggr),
        (CFAColor::GREEN, CFAColor::RED, CFAColor::BLUE, CFAColor::GREEN) => Ok(CfaPattern::Grbg),
        (CFAColor::GREEN, CFAColor::BLUE, CFAColor::RED, CFAColor::GREEN) => Ok(CfaPattern::Gbrg),
        colors => Err(format!(
            "CFA colors {colors:?} are not a 2x2 red-green-blue Bayer pattern"
        )),
    }
}

fn black_levels(
    path: &Path,
    frame: &rawler::RawImage,
    pattern: CfaPattern,
    origin_x: usize,
    origin_y: usize,
) -> Result<[u16; 4], Error> {
    let black = frame.blacklevel.shift(origin_x, origin_y);
    let (width, height) = (black.width, black.height);
    if !((width == 1 && height == 1) || (width == 2 && height == 2)) {
        return Err(unsupported(
            path,
            format!("black level repeat pattern is {width}x{height}, expected 1x1 or 2x2"),
        ));
    }
    if black.cpp != 1 {
        return Err(unsupported(
            path,
            format!(
                "black level has {} components per pixel, expected 1",
                black.cpp
            ),
        ));
    }
    let mut levels = [0u16; 4];
    for y in 0..2 {
        for x in 0..2 {
            let index = (y % height) * width + (x % width);
            let rational = black.levels.get(index).copied().ok_or_else(|| {
                unsupported(
                    path,
                    "black level table is smaller than its repeat pattern".to_owned(),
                )
            })?;
            let level = rounded_black_level(path, rational)?;
            levels[pattern.channel_at(x, y).index()] = level;
        }
    }
    Ok(levels)
}

fn rounded_black_level(path: &Path, rational: Rational) -> Result<u16, Error> {
    if rational.d == 0 {
        return Err(unsupported(
            path,
            "black level has a zero denominator".to_owned(),
        ));
    }
    let numerator = u64::from(rational.n);
    let denominator = u64::from(rational.d);
    let rounded = (numerator * 2 + denominator) / (denominator * 2);
    u16::try_from(rounded).map_err(|_| {
        unsupported(
            path,
            format!("black level {rounded} does not fit in 16 bits"),
        )
    })
}

fn bits_for(level: u32) -> u8 {
    (1u8..=16)
        .find(|&bits| (1u32 << bits) > level)
        .unwrap_or(16)
}

fn ifd_tags(ifd: Option<std::rc::Rc<rawler::formats::tiff::IFD>>) -> Vec<(u16, Value)> {
    ifd.map(|ifd| {
        ifd.value_iter()
            .map(|(tag, value)| (*tag, value.clone()))
            .collect()
    })
    .unwrap_or_default()
}

fn decode_error(path: &Path, source: impl std::error::Error + Send + Sync + 'static) -> Error {
    Error::Decode {
        path: path.to_path_buf(),
        source: Box::new(source),
    }
}

fn unsupported(path: &Path, reason: String) -> Error {
    Error::Unsupported {
        path: path.to_path_buf(),
        reason,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_send_sync<T: Send + Sync>() {}

    #[test]
    fn public_types_are_send_and_sync() {
        assert_send_sync::<Metadata>();
        assert_send_sync::<RawImage>();
    }
}
