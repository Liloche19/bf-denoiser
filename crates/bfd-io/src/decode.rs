use std::path::Path;

use bfd_core::{CfaPattern, Mosaic, MosaicError, MosaicFormat};
use image::DynamicImage;
use rawler::cfa::{CFA, CFAColor};
use rawler::decoders::{FormatHint, RawDecodeParams, RawMetadata, WellKnownIFD};
use rawler::formats::tiff::{Rational, Value};
use rawler::imgop::{Dim2, Point, Rect};
use rawler::rawimage::{CFAConfig, RawImageData, RawPhotometricInterpretation};
use rawler::rawsource::RawSource;

use crate::error::Error;
use crate::white;

/// A decoded RAW file: the active-area mosaic and what is needed to write it back as a DNG.
#[derive(Debug, Clone)]
pub struct RawImage {
    /// The active-area Bayer mosaic.
    pub mosaic: Mosaic,
    /// The masked optical-black columns left of the image area, as a mosaic
    /// with the same CFA phase and the same format (levels) as `mosaic`; `None`
    /// when the file has no usable masked border (only Canon CR2 and CR3 are
    /// read for now).
    pub masked: Option<Mosaic>,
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
    /// Embedded preview image of the input file, if any.
    pub(crate) preview: Option<DynamicImage>,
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

    /// Returns the mosaic top-left pixel position inside the full sensor frame.
    pub fn origin(&self) -> (usize, usize) {
        self.origin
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
    let mut frame = decoder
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
    let preview = decoder.preview_image(&source, &params).ok().flatten();
    let format_hint = decoder.format_hint();
    extend_cr3_active_area(&mut frame, format_hint);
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
                "image has {} components per pixel, expected 1 for a Bayer mosaic; it is already demosaiced and cannot be denoised again",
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

    let area = mosaic_area(&frame);
    let (origin_x, origin_y, width, height) = area;
    validate_mosaic_area(path, &frame, area)?;
    let format = mosaic_format(
        path,
        &frame,
        frame_samples,
        config,
        format_hint,
        area,
        &exif,
    )?;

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
        masked: masked_mosaic(path, &frame, frame_samples, format_hint, format, area)?,
        metadata: Metadata {
            frame,
            exif,
            dng_raw_tags,
            dng_root_tags,
            xpacket,
            preview,
            origin: (origin_x, origin_y),
            bit_depth: format.bit_depth(),
        },
    })
}

fn validate_mosaic_area(
    path: &Path,
    frame: &rawler::RawImage,
    area: (usize, usize, usize, usize),
) -> Result<(), Error> {
    let (origin_x, origin_y, width, height) = area;
    let fits = origin_x
        .checked_add(width)
        .zip(origin_y.checked_add(height))
        .is_some_and(|(right, bottom)| right <= frame.width && bottom <= frame.height);
    if fits {
        Ok(())
    } else {
        Err(unsupported(
            path,
            "mosaic area does not fit inside the decoded frame".to_owned(),
        ))
    }
}

fn extend_cr3_active_area(frame: &mut rawler::RawImage, format_hint: FormatHint) {
    if format_hint != FormatHint::CR3 {
        return;
    }
    let Some(area) = frame.active_area else {
        return;
    };
    if area.x() > frame.width || area.y() > frame.height {
        return;
    }
    // rawler uses the IAD1 active-area right/bottom offsets, which stop up to
    // 5 px short of the full sensor on Canon bodies; like LibRaw, the visible
    // area runs from the left/top masked borders to the sensor's right/bottom.
    let width = frame.width - area.x();
    let height = frame.height - area.y();
    frame.active_area = Some(Rect::new(
        Point::new(area.x(), area.y()),
        Dim2::new(width - width % 2, height - height % 2),
    ));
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
    samples: &[u16],
    config: &CFAConfig,
    format_hint: FormatHint,
    area: (usize, usize, usize, usize),
    exif: &RawMetadata,
) -> Result<MosaicFormat, Error> {
    let (origin_x, origin_y, _, _) = area;
    let cfa = config.cfa.shift(origin_x, origin_y);
    let pattern = cfa_pattern(path, &cfa, &config.colors.colors)?;
    let masked = if has_masked_border(format_hint) {
        masked_black_levels(path, frame, samples, pattern, area)?
    } else {
        None
    };
    let black_levels = match masked {
        Some(levels) => levels,
        None => black_levels(path, frame, pattern, origin_x, origin_y)?,
    };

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
    let metadata_white = u16::try_from(raw_white).map_err(|_| {
        unsupported(
            path,
            format!("white level {raw_white} does not fit in 16 bits"),
        )
    })?;
    let white_level = if has_masked_border(format_hint) {
        let max_code = u16::try_from((1u32 << bit_depth) - 1).map_err(|_| {
            unsupported(
                path,
                format!("maximum sample for {bit_depth} bits does not fit in 16 bits"),
            )
        })?;
        let histograms = white::channel_histograms(samples, frame.width, area, pattern, max_code);
        let iso = white::exif_iso(&exif.exif);
        white::resolve_white_level(&histograms, metadata_white, &exif.model, iso, max_code)
    } else {
        metadata_white
    };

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

/// Returns whether the format has a masked optical-black border that is read.
fn has_masked_border(format_hint: FormatHint) -> bool {
    matches!(format_hint, FormatHint::CR2 | FormatHint::CR3)
}

/// Extracts the masked optical-black columns left of the image area.
///
/// The strip starts at the smallest column at least 2 with the image's column
/// parity, so it has the image's CFA phase and an even width, and covers the
/// image rows. Only Canon CR2 and CR3 files are read; it is `None` when the
/// strip is narrower than 32 pixels.
fn masked_mosaic(
    path: &Path,
    frame: &rawler::RawImage,
    samples: &[u16],
    format_hint: FormatHint,
    format: MosaicFormat,
    area: (usize, usize, usize, usize),
) -> Result<Option<Mosaic>, Error> {
    if !has_masked_border(format_hint) {
        return Ok(None);
    }
    let (origin_x, origin_y, _, height) = area;
    let Some(x_end) = origin_x.checked_sub(2) else {
        return Ok(None);
    };
    let x_start = 2 + origin_x % 2;
    if x_end <= x_start {
        return Ok(None);
    }
    let width = x_end - x_start;
    if width < 32 {
        return Ok(None);
    }
    let Some(capacity) = width.checked_mul(height) else {
        return Err(Error::Mosaic {
            path: path.to_path_buf(),
            source: MosaicError::DimensionsOverflow { width, height },
        });
    };
    let mut masked = Vec::with_capacity(capacity);
    for y in origin_y..origin_y + height {
        let start = y * frame.width + x_start;
        masked.extend_from_slice(&samples[start..start + width]);
    }
    Mosaic::new(width, height, masked, format)
        .map(Some)
        .map_err(|source| Error::Mosaic {
            path: path.to_path_buf(),
            source,
        })
}

/// Averages the masked left border per CFA channel, truncating the quotient.
///
/// `LibRaw` computes CR2 and CR3 black levels from the masked-border samples and
/// divides each channel's sum by its count with integer arithmetic, so the
/// fractional average is truncated toward zero rather than rounded (matching
/// `LibRaw`'s `black_level_per_channel`). The border is inset by two pixels and
/// spans the active rows, as in `LibRaw`'s masked-pixel average.
fn masked_black_levels(
    path: &Path,
    frame: &rawler::RawImage,
    samples: &[u16],
    pattern: CfaPattern,
    area: (usize, usize, usize, usize),
) -> Result<Option<[u16; 4]>, Error> {
    let (origin_x, origin_y, _, height) = area;
    if origin_x <= 4 {
        return Ok(None);
    }
    let row_end = origin_y.saturating_add(height).min(frame.height);
    let y_start = origin_y.min(row_end);
    let x_start = 2;
    let x_end = origin_x - 2;
    if x_end <= x_start || y_start >= row_end {
        return Ok(None);
    }
    let mut sums = [0u64; 4];
    let mut counts = [0u64; 4];
    for y in y_start..row_end {
        let row = y * frame.width;
        for x in x_start..x_end {
            let channel = pattern
                .channel_at((x + origin_x) % 2, (y + origin_y) % 2)
                .index();
            sums[channel] += u64::from(samples[row + x]);
            counts[channel] += 1;
        }
    }
    if counts.contains(&0) {
        return Ok(None);
    }
    let mut levels = [0u16; 4];
    for (index, level) in levels.iter_mut().enumerate() {
        let average = sums[index] / counts[index];
        *level = u16::try_from(average).map_err(|_| {
            unsupported(
                path,
                format!("masked black level {average} does not fit in 16 bits"),
            )
        })?;
    }
    Ok(Some(levels))
}

/// Rounds a rational black level to the nearest integer, with halves up.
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
