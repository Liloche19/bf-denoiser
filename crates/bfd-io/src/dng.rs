//! DNG writing and synthetic metadata.

use std::io::{BufWriter, Seek, Write};
use std::path::Path;

use bfd_core::{CfaPattern, Mosaic, MosaicFormat};
use image::DynamicImage;
use rawler::cfa::{CFA, PlaneColor};
use rawler::decoders::{Camera, RawMetadata};
use rawler::dng::writer::DngWriter;
use rawler::dng::{CropMode, DNG_VERSION_V1_4, DngCompression, DngPhotometricConversion};
use rawler::exif::Exif;
use rawler::formats::tiff::Value;
use rawler::imgop::xyz::Illuminant;
use rawler::imgop::{Dim2, Point, Rect};
use rawler::rawimage::{
    BlackLevel, CFAConfig, RawImage, RawImageData, RawPhotometricInterpretation, WhiteLevel,
};
use rawler::tags::{DngTag, ExifTag, TiffCommonTag};

use crate::decode::{Metadata, cfa_pattern_from, mosaic_area};
use crate::error::Error;

/// The lowest sample precision rawler's lossless JPEG codec accepts.
const MIN_LJPEG_BIT_DEPTH: u8 = 10;
const MAX_BIT_DEPTH: u8 = 16;
/// JPEG quality of the embedded preview, matching dnglab's.
const PREVIEW_JPEG_QUALITY: f32 = 0.75;

const SYNTHETIC_MAKE: &str = "bf-denoiser";
const SYNTHETIC_MODEL: &str = "Synthetic";

/// Bit depth of the written DNG.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum OutputBits {
    /// The mosaic's own depth (14 bits for a Canon R7 CR3).
    #[default]
    Original,
    /// 16 bits: samples and levels shifted left, losslessly.
    Sixteen,
}

/// Whether the written DNG embeds the source file's preview image.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum PreviewMode {
    /// Embed a thumbnail in IFD0 and a JPEG preview when the source has one.
    #[default]
    Embedded,
    /// Write the DNG without preview or thumbnail.
    None,
}

/// Options for [`write_dng_with_options`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct DngOptions {
    /// Bit depth of the written DNG.
    pub bits: OutputBits,
    /// Whether to embed the source file's preview and thumbnail.
    pub preview: PreviewMode,
}

impl DngOptions {
    /// Creates options with the given bit depth and previews embedded.
    pub fn new(bits: OutputBits) -> Self {
        Self {
            bits,
            preview: PreviewMode::Embedded,
        }
    }

    /// Sets whether to embed the source file's preview and thumbnail.
    #[must_use]
    pub fn preview(mut self, preview: PreviewMode) -> Self {
        self.preview = preview;
        self
    }
}

impl Default for DngOptions {
    fn default() -> Self {
        Self::new(OutputBits::Original)
    }
}

impl Metadata {
    /// Metadata for a mosaic with no source file (tests, benchmarks).
    ///
    /// The camera is `"bf-denoiser"` / `"Synthetic"`, the color matrix is the
    /// identity for D65, the white balance is neutral, and the frame is the
    /// mosaic itself.
    pub fn synthetic(mosaic: &Mosaic) -> Metadata {
        let format = mosaic.format();
        let cfa = CFA::new(cfa_name(format.cfa()).unwrap_or("RGGB"));
        let plane_color = PlaneColor::new("RGB");
        let mut camera = Camera::new();
        camera.make = String::from(SYNTHETIC_MAKE);
        camera.model = String::from(SYNTHETIC_MODEL);
        camera.clean_make = String::from(SYNTHETIC_MAKE);
        camera.clean_model = String::from(SYNTHETIC_MODEL);
        camera.cfa = cfa.clone();
        camera.plane_color = plane_color.clone();
        camera.real_bps = usize::from(format.bit_depth());
        camera.color_matrix.insert(
            Illuminant::D65,
            vec![1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        );
        let levels = frame_black_levels(format, (0, 0));
        let black = BlackLevel::new(&levels[..], 2, 2, 1);
        let white = WhiteLevel::new(vec![u32::from(format.white_level())]);
        let photometric = RawPhotometricInterpretation::Cfa(CFAConfig::new(&cfa, &plane_color));
        let frame = RawImage::new_with_data(
            camera,
            RawImageData::Integer(mosaic.samples().to_vec()),
            mosaic.width(),
            mosaic.height(),
            1,
            [1.0; 4],
            photometric,
            Some(black),
            Some(white),
            false,
        );
        let exif = RawMetadata {
            exif: Exif::default(),
            make: SYNTHETIC_MAKE.to_owned(),
            model: SYNTHETIC_MODEL.to_owned(),
            ..RawMetadata::default()
        };
        Metadata {
            frame,
            exif,
            dng_raw_tags: Vec::new(),
            dng_root_tags: Vec::new(),
            xpacket: None,
            preview: None,
            origin: (0, 0),
            bit_depth: format.bit_depth(),
        }
    }
}

/// Writes a mosaic and its metadata as a DNG file.
///
/// The DNG stays a raw file: undemosaiced, linear, without white balance, and
/// with the camera, lens, exposure metadata and color matrices copied from the
/// input. Writing is atomic: the file is created next to the target and only
/// renamed into place once complete.
///
/// Rawler's lossless JPEG codec supports 10 to 16 bits per sample. A mosaic
/// below 10 bits with [`OutputBits::Original`] is rejected; with
/// [`OutputBits::Sixteen`] the samples are shifted to 16 bits instead.
///
/// # Errors
///
/// Returns [`Error::Mismatch`] if the mosaic dimensions, CFA pattern or bit
/// depth do not fit the metadata. Returns [`Error::Unsupported`] if the output
/// bit depth is outside the lossless JPEG range. Returns [`Error::Write`] if
/// the file cannot be created, encoded or renamed into place; a partial file
/// is removed.
pub fn write_dng(
    path: &Path,
    mosaic: &Mosaic,
    metadata: &Metadata,
    bits: OutputBits,
) -> Result<(), Error> {
    write_dng_with_options(path, mosaic, metadata, DngOptions::new(bits))
}

/// Writes a mosaic and its metadata as a DNG file with explicit options.
///
/// # Errors
///
/// Returns [`Error::Mismatch`] if the mosaic dimensions, CFA pattern or bit
/// depth do not fit the metadata. Returns [`Error::Unsupported`] if the output
/// bit depth is outside the lossless JPEG range. Returns [`Error::Write`] if
/// the file cannot be created, encoded or renamed into place; a partial file
/// is removed.
pub fn write_dng_with_options(
    path: &Path,
    mosaic: &Mosaic,
    metadata: &Metadata,
    options: DngOptions,
) -> Result<(), Error> {
    let bits = options.bits;
    validate_mosaic(mosaic, metadata)?;
    let frame = prepare_frame(path, mosaic, metadata, bits)?;
    write_atomic(
        path,
        &frame,
        metadata,
        options.preview,
        &metadata.dng_raw_tags,
    )
}

pub(crate) fn write_atomic(
    path: &Path,
    frame: &RawImage,
    metadata: &Metadata,
    preview_mode: PreviewMode,
    raw_tags: &[(u16, Value)],
) -> Result<(), Error> {
    let preview = match preview_mode {
        PreviewMode::Embedded => metadata.preview.as_ref(),
        PreviewMode::None => None,
    };
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut builder = tempfile::Builder::new();
    // Temporary files are private (0600); the DNG is an ordinary output file.
    #[cfg(unix)]
    builder.permissions(std::os::unix::fs::PermissionsExt::from_mode(0o644));
    let temp = builder
        .tempfile_in(parent)
        .map_err(|source| write_error(path, source))?;
    {
        let mut buffered = BufWriter::new(&temp);
        write_stream(&mut buffered, frame, metadata, raw_tags, preview)
            .map_err(|source| write_error(path, source))?;
        buffered
            .flush()
            .map_err(|source| write_error(path, source))?;
    }
    temp.persist(path).map_err(|error| {
        let tempfile::PersistError { error, file } = error;
        drop(file);
        write_error(path, error)
    })?;
    Ok(())
}

fn validate_mosaic(mosaic: &Mosaic, metadata: &Metadata) -> Result<(), Error> {
    let frame = &metadata.frame;
    let (area_x, area_y, area_width, area_height) = mosaic_area(frame);
    let (origin_x, origin_y) = metadata.origin;
    if (area_x, area_y) != metadata.origin {
        return Err(mismatch(format!(
            "metadata origin ({origin_x}, {origin_y}) does not match the frame active area origin ({area_x}, {area_y})"
        )));
    }
    if mosaic.width() != area_width || mosaic.height() != area_height {
        return Err(mismatch(format!(
            "mosaic is {}x{}, metadata active area is {area_width}x{area_height}",
            mosaic.width(),
            mosaic.height()
        )));
    }
    let RawPhotometricInterpretation::Cfa(config) = &frame.photometric else {
        return Err(mismatch("metadata frame is not a CFA mosaic".to_owned()));
    };
    if frame.cpp != 1 {
        return Err(mismatch(format!(
            "metadata frame has {} components per pixel, expected 1",
            frame.cpp
        )));
    }
    let shifted_cfa = config.cfa.shift(origin_x, origin_y);
    let frame_pattern = cfa_pattern_from(&shifted_cfa, &config.colors.colors)
        .map_err(|reason| mismatch(format!("metadata frame CFA is invalid: {reason}")))?;
    if frame_pattern != mosaic.format().cfa() {
        return Err(mismatch(format!(
            "mosaic CFA {:?} does not match frame CFA {:?}",
            mosaic.format().cfa(),
            frame_pattern
        )));
    }
    if !matches!(config.cfa.unique_colors(), 1 | 3 | 4) {
        return Err(mismatch(format!(
            "frame CFA has {} unique colors, rawler supports 1, 3 or 4",
            config.cfa.unique_colors()
        )));
    }
    if mosaic.format().bit_depth() < metadata.bit_depth {
        return Err(mismatch(format!(
            "mosaic bit depth {} is below metadata bit depth {}",
            mosaic.format().bit_depth(),
            metadata.bit_depth
        )));
    }
    Ok(())
}

fn prepare_frame(
    path: &Path,
    mosaic: &Mosaic,
    metadata: &Metadata,
    bits: OutputBits,
) -> Result<RawImage, Error> {
    let out = match bits {
        OutputBits::Original => mosaic.clone(),
        OutputBits::Sixteen => mosaic.to_bit_depth(16).map_err(|source| Error::Mosaic {
            path: path.to_path_buf(),
            source,
        })?,
    };
    let out_bits = out.format().bit_depth();
    if !(MIN_LJPEG_BIT_DEPTH..=MAX_BIT_DEPTH).contains(&out_bits) {
        return Err(Error::Unsupported {
            path: path.to_path_buf(),
            reason: format!(
                "lossless JPEG supports {MIN_LJPEG_BIT_DEPTH} to {MAX_BIT_DEPTH} bits per sample, got {out_bits}"
            ),
        });
    }
    if out_bits < metadata.bit_depth {
        return Err(mismatch(format!(
            "output bit depth {out_bits} is below metadata bit depth {}",
            metadata.bit_depth
        )));
    }
    validate_frame(&metadata.frame, metadata.bit_depth)?;

    let (origin_x, origin_y, area_width, area_height) = mosaic_area(&metadata.frame);
    let shift = out_bits - metadata.bit_depth;
    let mut frame = metadata.frame.clone();
    // rawler fills these from the camera database, where they can overlap the
    // active area; LibRaw would recompute different black levels from stale
    // MaskedAreas instead of the BlackLevel tag we write.
    frame.blackareas.clear();
    {
        let RawImageData::Integer(samples) = &mut frame.data else {
            return Err(mismatch(
                "metadata frame samples are not integers".to_owned(),
            ));
        };
        if shift > 0 {
            for sample in samples.iter_mut() {
                *sample <<= shift;
            }
        }
        for y in 0..area_height {
            let source_start = y * area_width;
            let target_start = (origin_y + y) * frame.width + origin_x;
            let source = &out.samples()[source_start..source_start + area_width];
            let target = &mut samples[target_start..target_start + area_width];
            target.copy_from_slice(source);
        }
    }
    let format = out.format();
    let levels = frame_black_levels(format, metadata.origin);
    frame.bps = usize::from(out_bits);
    frame.whitelevel = WhiteLevel::new(vec![u32::from(format.white_level())]);
    frame.blacklevel = BlackLevel::new(&levels[..], 2, 2, 1);
    Ok(frame)
}

fn validate_frame(frame: &RawImage, bit_depth: u8) -> Result<(), Error> {
    let Some(max_sample) = max_sample(bit_depth) else {
        return Err(mismatch(format!(
            "metadata bit depth {bit_depth} is outside 1..=16"
        )));
    };
    let full = Rect::new(Point::new(0, 0), Dim2::new(frame.width, frame.height));
    let active = frame.active_area.unwrap_or(full);
    if active
        .p
        .x
        .checked_add(active.d.w)
        .is_none_or(|right| right > frame.width)
        || active
            .p
            .y
            .checked_add(active.d.h)
            .is_none_or(|bottom| bottom > frame.height)
    {
        return Err(mismatch(
            "frame active area does not fit inside the frame".to_owned(),
        ));
    }
    if let Some(crop) = frame.crop_area {
        if crop.p.x < active.p.x || crop.p.y < active.p.y {
            return Err(mismatch(
                "frame crop area starts before the active area".to_owned(),
            ));
        }
        if crop
            .p
            .x
            .checked_add(crop.d.w)
            .is_none_or(|right| right > frame.width)
            || crop
                .p
                .y
                .checked_add(crop.d.h)
                .is_none_or(|bottom| bottom > frame.height)
        {
            return Err(mismatch(
                "frame crop area does not fit inside the frame".to_owned(),
            ));
        }
    }
    let RawImageData::Integer(samples) = &frame.data else {
        return Err(mismatch(
            "metadata frame samples are not integers".to_owned(),
        ));
    };
    let Some(expected_len) = frame
        .width
        .checked_mul(frame.height)
        .and_then(|pixels| pixels.checked_mul(frame.cpp))
    else {
        return Err(mismatch("frame dimensions overflow".to_owned()));
    };
    if samples.len() != expected_len {
        return Err(mismatch(format!(
            "frame has {} samples, expected {expected_len}",
            samples.len()
        )));
    }
    if samples.iter().any(|&sample| sample > max_sample) {
        return Err(mismatch(format!(
            "frame samples exceed the {bit_depth}-bit range"
        )));
    }
    Ok(())
}

fn write_stream<W: Write + Seek>(
    writer: W,
    frame: &RawImage,
    metadata: &Metadata,
    raw_tags: &[(u16, Value)],
    preview: Option<&DynamicImage>,
) -> Result<(), rawler::dng::writer::DngError> {
    let mut dng = DngWriter::new(writer, DNG_VERSION_V1_4)?;
    let mut raw = if preview.is_some() {
        dng.subframe(0)
    } else {
        dng.subframe_on_root(0)
    };
    raw.raw_image(
        frame,
        CropMode::Best,
        DngCompression::Lossless,
        DngPhotometricConversion::Original,
        1,
    )?;
    raw.ifd_mut()
        .copy(raw_tags.iter().map(|(tag, value)| (tag, value)));
    raw.finalize()?;
    if let Some(image) = preview {
        let mut preview_ifd = dng.subframe(1);
        preview_ifd.preview(image, PREVIEW_JPEG_QUALITY)?;
        preview_ifd.finalize()?;
        dng.thumbnail(image)?;
    }
    dng.load_base_tags(frame)?;
    dng.load_metadata(&metadata.exif)?;
    if !dng.root_ifd().contains(ExifTag::Orientation) {
        dng.root_ifd_mut()
            .add_tag(ExifTag::Orientation, frame.orientation.to_u16());
    }
    dng.root_ifd_mut().copy(
        metadata
            .dng_root_tags
            .iter()
            .map(|(tag, value)| (tag, value)),
    );
    remove_unsafe_makernotes(&mut dng, &metadata.dng_root_tags);
    if let Some(xpacket) = &metadata.xpacket {
        dng.xpacket(xpacket)?;
    }
    dng.root_ifd_mut().add_tag(
        TiffCommonTag::Software,
        format!("bf-denoiser {}", env!("CARGO_PKG_VERSION")),
    );
    dng.close()?;
    Ok(())
}

fn remove_unsafe_makernotes<W: Write + Seek>(dng: &mut DngWriter<W>, root_tags: &[(u16, Value)]) {
    let safety = root_tags.iter().find_map(|(tag, value)| {
        if *tag == u16::from(DngTag::MakerNoteSafety)
            && let Value::Short(values) = value
        {
            return Some(values.first().copied().unwrap_or(0));
        }
        None
    });
    if safety == Some(0) {
        dng.exif_ifd_mut().remove_tag(ExifTag::MakerNotes);
    }
}

fn frame_black_levels(format: &MosaicFormat, origin: (usize, usize)) -> [u16; 4] {
    let cfa = format.cfa();
    let mut levels = [0u16; 4];
    for py in 0..2 {
        for px in 0..2 {
            levels[py * 2 + px] = format.black_level(cfa.channel_at(px + origin.0, py + origin.1));
        }
    }
    levels
}

fn cfa_name(pattern: CfaPattern) -> Option<&'static str> {
    match pattern {
        CfaPattern::Rggb => Some("RGGB"),
        CfaPattern::Bggr => Some("BGGR"),
        CfaPattern::Grbg => Some("GRBG"),
        CfaPattern::Gbrg => Some("GBRG"),
        _ => None,
    }
}

fn max_sample(bit_depth: u8) -> Option<u16> {
    match bit_depth {
        1..=15 => Some((1u16 << bit_depth) - 1),
        16 => Some(u16::MAX),
        _ => None,
    }
}

fn mismatch(reason: String) -> Error {
    Error::Mismatch { reason }
}

fn write_error(path: &Path, source: impl std::error::Error + Send + Sync + 'static) -> Error {
    Error::Write {
        path: path.to_path_buf(),
        source: Box::new(source),
    }
}
