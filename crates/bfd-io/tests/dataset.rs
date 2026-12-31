//! Dataset tests for RAW decoding, run when `BFD_DATASET` points at the dataset.

mod common;

use bfd_core::CfaPattern;
use bfd_io::{CropArea, decode};

#[test]
fn iso100_cr3_decodes_with_its_levels() {
    let Some(dataset) = common::dataset() else {
        println!("skipped: BFD_DATASET is not set");
        return;
    };
    let path = common::first_raw(&dataset, "rafales/iso100");
    let raw = decode(&path).expect("iso100 CR3 should decode");
    let mosaic = &raw.mosaic;
    let format = mosaic.format();

    assert_eq!(
        (mosaic.width(), mosaic.height()),
        (6982, 4654),
        "iso100 mosaic dimensions"
    );
    assert_eq!(format.cfa(), CfaPattern::Rggb, "iso100 CFA pattern");
    assert_eq!(format.black_levels(), [511; 4], "iso100 black levels");
    assert_eq!(format.white_level(), 16383, "iso100 white level");
    assert_eq!(format.bit_depth(), 14, "iso100 bit depth");
    assert_eq!(
        raw.metadata.default_crop(),
        Some(CropArea {
            left: 12,
            top: 12,
            width: 6960,
            height: 4640,
        }),
        "iso100 default crop"
    );
    assert_eq!(raw.metadata.make(), "Canon", "iso100 make");
    assert_eq!(raw.metadata.model(), "EOS R7", "iso100 model");
}

#[test]
fn iso3200_cr3_has_its_own_black_level() {
    let Some(dataset) = common::dataset() else {
        println!("skipped: BFD_DATASET is not set");
        return;
    };
    let path = common::first_raw(&dataset, "rafales/iso3200");
    let raw = decode(&path).expect("iso3200 CR3 should decode");
    let format = raw.mosaic.format();

    assert_eq!(format.black_levels(), [2047; 4], "iso3200 black levels");
    assert_eq!(format.white_level(), 16383, "iso3200 white level");
}

#[test]
fn mosaic_matches_rawler_pixels() {
    let Some(dataset) = common::dataset() else {
        println!("skipped: BFD_DATASET is not set");
        return;
    };
    let path = common::first_raw(&dataset, "rafales/iso100");
    let raw = decode(&path).expect("iso100 CR3 should decode");
    let frame = rawler::decode_file(&path).expect("rawler should decode iso100 CR3");
    let active = frame.active_area.expect("iso100 CR3 has an active area");
    let width = active.width() - active.width() % 2;
    let height = active.height() - active.height() % 2;

    assert_eq!(
        (raw.mosaic.width(), raw.mosaic.height()),
        (width, height),
        "mosaic dimensions"
    );
    let rawler::RawImageData::Integer(data) = &frame.data else {
        panic!("expected integer frame data");
    };
    let samples = raw.mosaic.samples();
    for y in 0..height {
        let start = (active.y() + y) * frame.width + active.x();
        let expected = &data[start..start + width];
        let actual = &samples[y * width..(y + 1) * width];
        assert_eq!(actual, expected, "mosaic row {y} differs from rawler");
    }
}
