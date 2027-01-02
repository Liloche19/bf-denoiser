//! Synthetic linear DNG round-trip tests that run without a dataset.

use std::path::Path;

use bfd_core::{BinFactor, CfaPattern, Mosaic, MosaicFormat, RgbImage};
use bfd_io::{Error, Metadata, PreviewMode, decode, write_linear_dng};
use rawler::decoders::RawDecodeParams;
use rawler::rawimage::{RawImage, RawImageData, RawPhotometricInterpretation};
use rawler::rawsource::RawSource;

fn synthetic_mosaic(width: usize, height: usize) -> Mosaic {
    let format = MosaicFormat::new(CfaPattern::Rggb, [500, 510, 520, 530], 16_383, 14)
        .expect("valid synthetic format");
    let samples = (0..width * height)
        .map(|index| u16::try_from((index * 257) % 16_384).expect("sample fits u16"))
        .collect();
    Mosaic::new(width, height, samples, format).expect("valid synthetic mosaic")
}

fn read_linear(path: &Path) -> RawImage {
    let source = RawSource::new(path).expect("open written DNG");
    let decoder = rawler::get_decoder(&source).expect("decoder for written DNG");
    decoder
        .raw_image(&source, &RawDecodeParams::default(), false)
        .expect("read linear DNG")
}

#[test]
fn linear_round_trip_keeps_samples_and_levels_for_both_factors() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let values = [0.0_f32, 0.25, 0.5, 0.75, 1.0];
    let expected_values = [0_u16, 16_384, 32_768, 49_151, 65_535];
    let mosaic = synthetic_mosaic(600, 520);
    let metadata = Metadata::synthetic(&mosaic);

    for factor in [BinFactor::Two, BinFactor::Four] {
        let width = 600 / factor.side();
        let height = 520 / factor.side();
        let pixels: Vec<[f32; 3]> = (0..width * height)
            .map(|index| std::array::from_fn(|channel| values[(index + channel) % values.len()]))
            .collect();
        let expected: Vec<u16> = (0..width * height)
            .flat_map(|index| {
                std::array::from_fn::<u16, 3, _>(|channel| {
                    expected_values[(index + channel) % expected_values.len()]
                })
            })
            .collect();
        let image = RgbImage::new(width, height, pixels).expect("valid RGB image");
        let path = dir.path().join(format!("{factor:?}.dng"));

        write_linear_dng(&path, &image, factor, &metadata, PreviewMode::Embedded)
            .expect("linear DNG should write");

        let frame = read_linear(&path);
        assert_eq!(frame.width, width, "width for {factor:?}");
        assert_eq!(frame.height, height, "height for {factor:?}");
        assert_eq!(frame.cpp, 3, "components per pixel for {factor:?}");
        assert!(
            matches!(frame.photometric, RawPhotometricInterpretation::LinearRaw),
            "photometric for {factor:?} is {:?}",
            frame.photometric
        );
        assert_eq!(frame.bps, 16, "bits per sample for {factor:?}");
        assert_eq!(
            frame.whitelevel.0,
            vec![65_535; 3],
            "white level for {factor:?}"
        );
        assert_eq!(frame.blacklevel.cpp, 3, "black level cpp for {factor:?}");
        assert_eq!(
            frame.blacklevel.levels.len(),
            3,
            "black level count for {factor:?}"
        );
        assert!(
            frame
                .blacklevel
                .levels
                .iter()
                .all(|level| level.n == 0 && level.d == 1),
            "black levels for {factor:?} are {:?}",
            frame.blacklevel.levels
        );
        let RawImageData::Integer(samples) = &frame.data else {
            panic!("expected integer samples for {factor:?}");
        };
        assert_eq!(
            samples.as_slice(),
            expected.as_slice(),
            "samples for {factor:?}"
        );
    }
}

#[test]
fn scaling_literals_match_the_written_samples() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let mosaic = synthetic_mosaic(8, 8);
    let metadata = Metadata::synthetic(&mosaic);
    let mut pixels = vec![[0.0_f32; 3]; 16];
    pixels[0] = [0.0, 1.0, 0.5];
    pixels[1] = [-0.01, 1.5, f32::NAN];
    let image = RgbImage::new(4, 4, pixels).expect("valid RGB image");
    let path = dir.path().join("scaling.dng");

    write_linear_dng(
        &path,
        &image,
        BinFactor::Two,
        &metadata,
        PreviewMode::Embedded,
    )
    .expect("linear DNG should write");

    let frame = read_linear(&path);
    let RawImageData::Integer(samples) = frame.data else {
        panic!("expected integer samples");
    };
    assert_eq!(&samples[..6], &[0, 65_535, 32_768, 0, 65_535, 0]);
    assert!(
        samples[6..].iter().all(|&sample| sample == 0),
        "remaining samples should be zero"
    );
}

#[test]
fn mismatched_size_is_rejected_before_creating_a_file() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let mosaic = synthetic_mosaic(64, 48);
    let metadata = Metadata::synthetic(&mosaic);

    for (factor, width, height) in [(BinFactor::Two, 32, 24), (BinFactor::Four, 16, 12)] {
        let wrong = RgbImage::new(width - 1, height, vec![[0.0_f32; 3]; (width - 1) * height])
            .expect("valid RGB image");
        let path = dir.path().join(format!("{factor:?}.dng"));

        let error = write_linear_dng(&path, &wrong, factor, &metadata, PreviewMode::Embedded)
            .expect_err("wrong size should fail");

        assert!(
            matches!(error, Error::Mismatch { .. }),
            "expected Mismatch for {factor:?}, got {error:?}"
        );
        assert!(
            !path.exists(),
            "no file should be created on mismatch for {factor:?}"
        );
    }
}

#[test]
fn decoding_a_linear_dng_is_unsupported() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let mosaic = synthetic_mosaic(64, 48);
    let metadata = Metadata::synthetic(&mosaic);
    let image = RgbImage::new(32, 24, vec![[0.5_f32; 3]; 32 * 24]).expect("valid RGB image");
    let path = dir.path().join("linear.dng");

    write_linear_dng(
        &path,
        &image,
        BinFactor::Two,
        &metadata,
        PreviewMode::Embedded,
    )
    .expect("linear DNG should write");

    let error = decode(&path).expect_err("a linear DNG is not a mosaic");
    assert!(
        matches!(error, Error::Unsupported { .. }),
        "expected Unsupported, got {error:?}"
    );
    let message = error.to_string();
    assert!(
        message.contains("3 components per pixel"),
        "message {message:?} should mention 3 components per pixel"
    );
    assert!(
        message.contains("already demosaiced"),
        "message {message:?} should say it is already demosaiced"
    );
    assert!(
        message.contains("cannot be denoised again"),
        "message {message:?} should say it cannot be denoised again"
    );
}
