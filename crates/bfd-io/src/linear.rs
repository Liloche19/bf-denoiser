//! Linear DNG writing for binned RGB images.

use std::path::Path;

use bfd_core::{BinFactor, RgbImage};
use rawler::formats::tiff::Value;
use rawler::imgop::{Dim2, Point, Rect};
use rawler::rawimage::{
    BlackLevel, RawImage, RawImageData, RawPhotometricInterpretation, WhiteLevel,
};
use rawler::tags::DngTag;

use crate::decode::{CropArea, Metadata, mosaic_area};
use crate::dng::{PreviewMode, write_atomic};
use crate::error::Error;

const LINEAR_CPP: usize = 3;
const LINEAR_BPS: usize = 16;

/// Writes a binned RGB image and its metadata as a linear DNG file.
///
/// Samples are the normalised planes scaled to the full 16-bit range:
/// `round(value * 65535)` clamped to `0..=65535`, with NaN written as 0.
/// Values below the channel black level therefore clip to 0. The active area
/// is the whole binned image, and the default crop is scaled to the largest
/// rectangle of whole output pixels inside [`Metadata::default_crop`], or the
/// full image when there is no crop.
///
/// The DNG stays a raw file: linear, without white balance, and with the
/// camera, lens, exposure metadata, color matrices and previews copied from the
/// input. Writing is atomic: the file is created next to the target and only
/// renamed into place once complete.
///
/// # Errors
///
/// Returns [`Error::Mismatch`] if the image dimensions do not match the binned
/// active area of the metadata frame. Returns [`Error::Write`] if the file
/// cannot be created, encoded or renamed into place; a partial file is removed.
pub fn write_linear_dng(
    path: &Path,
    image: &RgbImage,
    factor: BinFactor,
    metadata: &Metadata,
    preview: PreviewMode,
) -> Result<(), Error> {
    let (_, _, mosaic_width, mosaic_height) = mosaic_area(&metadata.frame);
    let width = mosaic_width / factor.side();
    let height = mosaic_height / factor.side();
    if image.width() != width || image.height() != height {
        return Err(Error::Mismatch {
            reason: format!(
                "binned image is {}x{}, metadata active area {mosaic_width}x{mosaic_height} bins to {width}x{height}",
                image.width(),
                image.height()
            ),
        });
    }
    let frame = linear_frame(image, factor, metadata);
    let raw_tags = linear_raw_tags(&metadata.dng_raw_tags);
    write_atomic(path, &frame, metadata, preview, &raw_tags)
}

fn linear_frame(image: &RgbImage, factor: BinFactor, metadata: &Metadata) -> RawImage {
    let source = &metadata.frame;
    let width = image.width();
    let height = image.height();
    let samples = image
        .pixels()
        .as_flattened()
        .iter()
        .copied()
        .map(sample_from_value)
        .collect();
    let crop = scaled_crop(metadata.default_crop(), width, height, factor.side());
    RawImage {
        camera: source.camera.clone(),
        make: source.make.clone(),
        model: source.model.clone(),
        clean_make: source.clean_make.clone(),
        clean_model: source.clean_model.clone(),
        width,
        height,
        cpp: LINEAR_CPP,
        bps: LINEAR_BPS,
        wb_coeffs: source.wb_coeffs,
        whitelevel: WhiteLevel::new(vec![u32::from(u16::MAX); LINEAR_CPP]),
        blacklevel: BlackLevel::new(&[0_u16; LINEAR_CPP], 1, 1, LINEAR_CPP),
        xyz_to_cam: source.xyz_to_cam,
        photometric: RawPhotometricInterpretation::LinearRaw,
        active_area: Some(Rect::new(Point::new(0, 0), Dim2::new(width, height))),
        crop_area: Some(Rect::new(
            Point::new(crop.left, crop.top),
            Dim2::new(crop.width, crop.height),
        )),
        blackareas: Vec::new(),
        orientation: source.orientation,
        data: RawImageData::Integer(samples),
        color_matrix: source.color_matrix.clone(),
        dng_tags: source.dng_tags.clone(),
        fuji_rotation_width: source.fuji_rotation_width,
    }
}

#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the value is rounded and clamped to 0..=u16::MAX before the cast"
)]
fn sample_from_value(value: f32) -> u16 {
    if value.is_nan() {
        return 0;
    }
    let max = f32::from(u16::MAX);
    (value * max).round().clamp(0.0, max) as u16
}

fn scaled_crop(
    crop: Option<CropArea>,
    image_width: usize,
    image_height: usize,
    side: usize,
) -> CropArea {
    let full = CropArea {
        left: 0,
        top: 0,
        width: image_width,
        height: image_height,
    };
    let Some(crop) = crop else {
        return full;
    };
    let left = crop.left.div_ceil(side).min(image_width);
    let top = crop.top.div_ceil(side).min(image_height);
    let right = (crop.left.saturating_add(crop.width) / side).min(image_width);
    let bottom = (crop.top.saturating_add(crop.height) / side).min(image_height);
    if left >= right || top >= bottom {
        return full;
    }
    CropArea {
        left,
        top,
        width: right - left,
        height: bottom - top,
    }
}

fn linear_raw_tags(tags: &[(u16, Value)]) -> Vec<(u16, Value)> {
    // DNG raw IFD tags that describe the mosaic grid or its per-CFA noise
    // (warp/denoise opcodes, noise profile, green split, blur radius, ...)
    // no longer hold after binning to RGB; keep only pixel-independent calibration.
    tags.iter()
        .filter(|(tag, _)| is_grid_independent_raw_tag(*tag))
        .cloned()
        .collect()
}

fn is_grid_independent_raw_tag(tag: u16) -> bool {
    [
        DngTag::CameraCalibration1,
        DngTag::CameraCalibration2,
        DngTag::CameraCalibration3,
        DngTag::ForwardMatrix1,
        DngTag::ForwardMatrix2,
        DngTag::ForwardMatrix3,
        DngTag::NoiseReductionApplied,
        DngTag::ProfileGainTableMap,
    ]
    .into_iter()
    .any(|kept| u16::from(kept) == tag)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crops_scale_to_whole_output_pixels() {
        let r7 = CropArea {
            left: 12,
            top: 12,
            width: 6960,
            height: 4640,
        };
        assert_eq!(
            scaled_crop(Some(r7), 3492, 2330, 2),
            CropArea {
                left: 6,
                top: 6,
                width: 3480,
                height: 2320,
            },
            "R7 crop at N=2"
        );
        assert_eq!(
            scaled_crop(Some(r7), 1746, 1165, 4),
            CropArea {
                left: 3,
                top: 3,
                width: 1740,
                height: 1160,
            },
            "R7 crop at N=4"
        );

        let misaligned = CropArea {
            left: 3,
            top: 5,
            width: 11,
            height: 9,
        };
        assert_eq!(
            scaled_crop(Some(misaligned), 16, 16, 2),
            CropArea {
                left: 2,
                top: 3,
                width: 5,
                height: 4,
            },
            "misaligned crop at N=2"
        );
        assert_eq!(
            scaled_crop(Some(misaligned), 16, 16, 4),
            CropArea {
                left: 1,
                top: 2,
                width: 2,
                height: 1,
            },
            "misaligned crop at N=4"
        );

        assert_eq!(
            scaled_crop(None, 300, 260, 2),
            CropArea {
                left: 0,
                top: 0,
                width: 300,
                height: 260,
            },
            "no crop is the full image"
        );
        let tiny = CropArea {
            left: 3,
            top: 5,
            width: 1,
            height: 1,
        };
        assert_eq!(
            scaled_crop(Some(tiny), 16, 16, 2),
            CropArea {
                left: 0,
                top: 0,
                width: 16,
                height: 16,
            },
            "empty scaled crop is the full image"
        );
    }

    #[test]
    fn linear_raw_tags_keep_only_grid_independent_tags() {
        let tags: Vec<(u16, Value)> = [
            DngTag::CameraCalibration1,
            DngTag::CameraCalibration2,
            DngTag::CameraCalibration3,
            DngTag::ForwardMatrix1,
            DngTag::ForwardMatrix2,
            DngTag::ForwardMatrix3,
            DngTag::NoiseReductionApplied,
            DngTag::ProfileGainTableMap,
            DngTag::OpcodeList1,
            DngTag::OpcodeList2,
            DngTag::OpcodeList3,
            DngTag::NoiseProfile,
            DngTag::BayerGreenSplit,
            DngTag::ChromaBlurRadius,
            DngTag::AntiAliasStrength,
        ]
        .into_iter()
        .enumerate()
        .map(|(index, tag)| {
            (
                u16::from(tag),
                Value::Long(vec![u32::try_from(index).expect("tag index fits u32"); 1]),
            )
        })
        .collect();

        let kept = linear_raw_tags(&tags);

        assert_eq!(kept.len(), 8, "only the grid-independent tags are kept");
        for dropped in [
            DngTag::OpcodeList1,
            DngTag::OpcodeList2,
            DngTag::OpcodeList3,
            DngTag::NoiseProfile,
            DngTag::BayerGreenSplit,
            DngTag::ChromaBlurRadius,
            DngTag::AntiAliasStrength,
        ] {
            let dropped_tag = u16::from(dropped);
            assert!(
                !kept.iter().any(|(tag, _)| *tag == dropped_tag),
                "{dropped:?} should be dropped"
            );
        }
        let forward = u16::from(DngTag::ForwardMatrix1);
        assert!(
            kept.iter().any(|(tag, _)| *tag == forward),
            "ForwardMatrix1 should be kept"
        );
    }
}
