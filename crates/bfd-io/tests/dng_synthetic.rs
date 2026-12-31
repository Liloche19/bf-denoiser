//! Synthetic DNG round-trip tests that run without a dataset.

use std::path::Path;

use bfd_core::{CfaPattern, Mosaic, MosaicFormat};
use bfd_io::{
    DngOptions, Error, Metadata, OutputBits, PreviewMode, decode, write_dng, write_dng_with_options,
};
use proptest::prelude::*;

const PATTERNS: [CfaPattern; 4] = [
    CfaPattern::Rggb,
    CfaPattern::Bggr,
    CfaPattern::Grbg,
    CfaPattern::Gbrg,
];

fn synthetic_mosaic(
    pattern: CfaPattern,
    width: usize,
    height: usize,
    black_levels: [u16; 4],
    white_level: u16,
    bit_depth: u8,
) -> Mosaic {
    let format = MosaicFormat::new(pattern, black_levels, white_level, bit_depth)
        .expect("valid synthetic format");
    let samples = (0..width * height)
        .map(|index| match index {
            0 => 0,
            1 => white_level,
            2 => black_levels[3].saturating_sub(1),
            _ => u16::try_from((index * 257) % (usize::from(white_level) + 1))
                .expect("sample fits in u16"),
        })
        .collect();
    Mosaic::new(width, height, samples, format).expect("valid synthetic mosaic")
}

fn round_trip(path: &Path, mosaic: &Mosaic, bits: OutputBits) -> Mosaic {
    let metadata = Metadata::synthetic(mosaic);
    write_dng(path, mosaic, &metadata, bits).expect("synthetic DNG should write");
    let decoded = decode(path).expect("written DNG should decode");
    assert!(
        decoded.masked.is_none(),
        "synthetic DNG should have no masked border"
    );
    decoded.mosaic
}

#[test]
fn synthetic_round_trip_matches_at_fourteen_bits() {
    let dir = tempfile::tempdir().expect("create temp dir");
    for pattern in PATTERNS {
        let mosaic = synthetic_mosaic(pattern, 64, 48, [500, 510, 520, 530], 16_383, 14);
        let path = dir.path().join(format!("{pattern:?}.dng"));

        let decoded = round_trip(&path, &mosaic, OutputBits::Original);

        assert_eq!(decoded, mosaic, "round trip differs for {pattern:?}");
    }
}

#[test]
fn synthetic_round_trip_matches_at_twelve_bits() {
    let dir = tempfile::tempdir().expect("create temp dir");
    for pattern in PATTERNS {
        let mosaic = synthetic_mosaic(pattern, 64, 48, [500, 510, 520, 530], 4000, 12);
        let path = dir.path().join(format!("{pattern:?}.dng"));

        let decoded = round_trip(&path, &mosaic, OutputBits::Original);

        assert_eq!(decoded, mosaic, "round trip differs for {pattern:?}");
    }
}

#[test]
fn twelve_bit_dng_with_white_1000_decodes_as_twelve_bits() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let mosaic = synthetic_mosaic(CfaPattern::Rggb, 64, 48, [100, 110, 120, 130], 1000, 12);
    let path = dir.path().join("x.dng");

    let decoded = round_trip(&path, &mosaic, OutputBits::Original);

    assert_eq!(decoded.format().bit_depth(), 12, "decoded bit depth");
    assert_eq!(decoded, mosaic, "round trip should preserve the mosaic");
}

#[test]
fn sixteen_bit_output_scales_the_mosaic() {
    let dir = tempfile::tempdir().expect("create temp dir");
    for pattern in PATTERNS {
        let mosaic = synthetic_mosaic(pattern, 64, 48, [500, 510, 520, 530], 16_383, 14);
        let path = dir.path().join(format!("{pattern:?}.dng"));

        let decoded = round_trip(&path, &mosaic, OutputBits::Sixteen);

        assert_eq!(
            decoded,
            mosaic.to_bit_depth(16).expect("16 bits is deeper"),
            "16-bit round trip differs for {pattern:?}"
        );
    }
}

#[test]
fn levels_may_change_between_metadata_and_mosaic() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let original = synthetic_mosaic(CfaPattern::Rggb, 64, 48, [500, 510, 520, 530], 16_383, 14);
    let modified = synthetic_mosaic(CfaPattern::Rggb, 64, 48, [600, 610, 620, 630], 15_000, 14);
    let metadata = Metadata::synthetic(&original);
    let path = dir.path().join("x.dng");

    write_dng(&path, &modified, &metadata, OutputBits::Original)
        .expect("levels may differ from metadata");
    let decoded = decode(&path).expect("written DNG should decode").mosaic;

    assert_eq!(decoded, modified);
}

#[test]
fn deeper_mosaic_than_metadata_is_accepted_and_preserved() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let base = synthetic_mosaic(CfaPattern::Gbrg, 64, 48, [500, 510, 520, 530], 16_383, 14);
    let deeper = synthetic_mosaic(CfaPattern::Gbrg, 64, 48, [2044; 4], 65_532, 16);
    let metadata = Metadata::synthetic(&base);
    let path = dir.path().join("x.dng");

    write_dng(&path, &deeper, &metadata, OutputBits::Original)
        .expect("deeper mosaic should be accepted");
    let decoded = decode(&path).expect("written DNG should decode").mosaic;

    assert_eq!(decoded, deeper);
}

#[test]
fn dng_without_source_preview_is_valid() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let mosaic = synthetic_mosaic(CfaPattern::Rggb, 64, 48, [500, 510, 520, 530], 16_383, 14);
    let metadata = Metadata::synthetic(&mosaic);

    for (name, options) in [
        ("default", DngOptions::default()),
        (
            "no-preview",
            DngOptions::default().preview(PreviewMode::None),
        ),
    ] {
        let path = dir.path().join(format!("{name}.dng"));
        write_dng_with_options(&path, &mosaic, &metadata, options)
            .expect("DNG without source preview should write");
        let decoded = decode(&path).expect("DNG without source preview should decode");
        assert_eq!(decoded.mosaic, mosaic, "round trip differs for {name}");

        let source = rawler::rawsource::RawSource::new(&path).expect("open written DNG");
        let reader = rawler::get_decoder(&source).expect("decoder for written DNG");
        let params = rawler::decoders::RawDecodeParams::default();
        assert!(
            reader
                .preview_image(&source, &params)
                .expect("read preview")
                .is_none(),
            "{name} should have no preview image"
        );
    }
}

#[test]
fn mismatched_size_is_rejected() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let original = synthetic_mosaic(CfaPattern::Rggb, 64, 48, [500, 510, 520, 530], 16_383, 14);
    let wrong = synthetic_mosaic(CfaPattern::Rggb, 62, 48, [500, 510, 520, 530], 16_383, 14);
    let metadata = Metadata::synthetic(&original);
    let path = dir.path().join("x.dng");

    let error = write_dng(&path, &wrong, &metadata, OutputBits::Original)
        .expect_err("wrong size should fail");

    assert!(
        matches!(error, Error::Mismatch { .. }),
        "expected Mismatch, got {error:?}"
    );
    assert!(!path.exists(), "no file should be created on mismatch");
}

#[test]
fn mismatched_cfa_is_rejected() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let original = synthetic_mosaic(CfaPattern::Rggb, 64, 48, [500, 510, 520, 530], 16_383, 14);
    let wrong = synthetic_mosaic(CfaPattern::Bggr, 64, 48, [500, 510, 520, 530], 16_383, 14);
    let metadata = Metadata::synthetic(&original);
    let path = dir.path().join("x.dng");

    let error = write_dng(&path, &wrong, &metadata, OutputBits::Original)
        .expect_err("wrong CFA should fail");

    assert!(
        matches!(error, Error::Mismatch { .. }),
        "expected Mismatch, got {error:?}"
    );
    assert!(!path.exists(), "no file should be created on mismatch");
}

#[test]
fn writing_into_missing_directory_is_a_write_error_without_file() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let mosaic = synthetic_mosaic(CfaPattern::Rggb, 64, 48, [500, 510, 520, 530], 16_383, 14);
    let metadata = Metadata::synthetic(&mosaic);
    let missing = dir.path().join("missing");
    let path = missing.join("x.dng");

    let error = write_dng(&path, &mosaic, &metadata, OutputBits::Original)
        .expect_err("missing directory should fail");

    assert!(
        matches!(error, Error::Write { .. }),
        "expected Write, got {error:?}"
    );
    assert!(
        error.to_string().contains("x.dng"),
        "message {:?} should name the path",
        error.to_string()
    );
    assert!(!path.exists(), "target file must not exist");
    assert!(!missing.exists(), "missing directory must not be created");
    assert_eq!(
        std::fs::read_dir(dir.path())
            .expect("read temp dir")
            .count(),
        0,
        "no partial file should remain"
    );
}

#[test]
fn bit_depths_outside_supported_range_are_unsupported() {
    let dir = tempfile::tempdir().expect("create temp dir");
    for bit_depth in 1..=9 {
        let white_level = u16::try_from((1u32 << bit_depth) - 1).expect("fits u16");
        let mosaic = synthetic_mosaic(CfaPattern::Rggb, 64, 48, [0; 4], white_level, bit_depth);
        let metadata = Metadata::synthetic(&mosaic);
        let path = dir.path().join(format!("{bit_depth}.dng"));

        let error = write_dng(&path, &mosaic, &metadata, OutputBits::Original)
            .expect_err("unsupported bit depth should fail");

        assert!(
            matches!(error, Error::Unsupported { .. }),
            "expected Unsupported for {bit_depth} bits, got {error:?}"
        );
        assert!(!path.exists());
    }
}

#[test]
fn supported_bit_depths_round_trip_the_mosaic() {
    let dir = tempfile::tempdir().expect("create temp dir");
    for bit_depth in 10..=16 {
        let white_level = u16::try_from((1u32 << bit_depth) - 1).expect("fits u16");
        let black_levels = white_level / 32;
        let mosaic = synthetic_mosaic(
            CfaPattern::Grbg,
            8,
            6,
            [black_levels; 4],
            white_level,
            bit_depth,
        );
        let path = dir.path().join(format!("{bit_depth}.dng"));

        let decoded = round_trip(&path, &mosaic, OutputBits::Original);

        assert_eq!(decoded, mosaic, "round trip differs at {bit_depth} bits");
    }
}

fn max_sample_for(bit_depth: u8) -> u16 {
    let max = (1u32 << u32::from(bit_depth)) - 1;
    u16::try_from(max).expect("bit depth is at most 16")
}

fn pattern_strategy() -> impl Strategy<Value = CfaPattern> {
    prop_oneof![
        Just(CfaPattern::Rggb),
        Just(CfaPattern::Bggr),
        Just(CfaPattern::Grbg),
        Just(CfaPattern::Gbrg),
    ]
}

fn format_strategy() -> impl Strategy<Value = MosaicFormat> {
    (pattern_strategy(), 10u8..=16).prop_flat_map(|(pattern, bit_depth)| {
        let max_sample = max_sample_for(bit_depth);
        (
            0u16..max_sample,
            0u16..max_sample,
            0u16..max_sample,
            0u16..max_sample,
        )
            .prop_map(|(r, g1, g2, b)| [r, g1, g2, b])
            .prop_flat_map(move |black_levels| {
                let max_black = *black_levels
                    .iter()
                    .max()
                    .expect("there are four black levels");
                (max_black + 1..=max_sample).prop_map(move |white_level| {
                    MosaicFormat::new(pattern, black_levels, white_level, bit_depth)
                        .expect("generated format is valid")
                })
            })
    })
}

#[derive(Debug, Clone)]
struct SyntheticCase {
    width: usize,
    height: usize,
    format: MosaicFormat,
    samples: Vec<u16>,
}

fn synthetic_case() -> impl Strategy<Value = SyntheticCase> {
    (
        format_strategy(),
        (1usize..=16).prop_map(|half| half * 2),
        (1usize..=16).prop_map(|half| half * 2),
    )
        .prop_flat_map(|(format, width, height)| {
            let samples = prop::collection::vec(0u16..=format.max_sample(), width * height);
            samples.prop_map(move |samples| SyntheticCase {
                width,
                height,
                format,
                samples,
            })
        })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    #[test]
    fn synthetic_dng_round_trip_is_identity(case in synthetic_case()) {
        let SyntheticCase {
            width,
            height,
            format,
            samples,
        } = case;
        let mosaic = Mosaic::new(width, height, samples, format)
            .expect("generated mosaic is valid");
        let dir = tempfile::tempdir().expect("create temp dir");
        let path = dir.path().join("x.dng");

        let decoded = round_trip(&path, &mosaic, OutputBits::Original);

        prop_assert_eq!(decoded, mosaic);
    }
}

#[cfg(unix)]
#[test]
fn written_dng_is_readable_by_everyone() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().expect("create temp dir");
    let path = dir.path().join("permissions.dng");
    let mosaic = synthetic_mosaic(CfaPattern::Rggb, 8, 8, [500; 4], 16_383, 14);

    write_dng(
        &path,
        &mosaic,
        &Metadata::synthetic(&mosaic),
        OutputBits::Original,
    )
    .expect("synthetic DNG should write");

    let mode = std::fs::metadata(&path)
        .expect("DNG exists")
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o644, "DNG mode is {:o}", mode & 0o777);
}
