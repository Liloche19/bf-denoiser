//! Dataset tests for RAW decoding, run when `BFD_DATASET` points at the dataset.

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

use bfd_core::{BinFactor, BurstAverage, CfaPattern, Channel, Plane, RgbImage, bin};
use bfd_io::{CropArea, OutputBits, PreviewMode, decode, write_dng, write_linear_dng};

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
        (6984, 4660),
        "iso100 mosaic dimensions"
    );
    assert_eq!(raw.metadata.origin(), (144, 72), "iso100 origin");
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

    let masked = raw.masked.as_ref().expect("iso100 CR3 has a masked border");
    assert_eq!(
        (masked.width(), masked.height()),
        (140, 4660),
        "iso100 masked dimensions"
    );
    assert_eq!(
        masked.format(),
        mosaic.format(),
        "iso100 masked format matches the mosaic"
    );
    let count =
        f64::from(u32::try_from(masked.samples().len()).expect("masked border length fits in u32"));
    let sum: f64 = masked
        .samples()
        .iter()
        .map(|&sample| f64::from(sample))
        .sum();
    let mean = sum / count;
    assert!(
        (mean - 511.0).abs() <= 1.0,
        "iso100 masked mean {mean:.3} should be within 1 ADU of 511"
    );
}

#[test]
fn iso3200_cr3_has_its_own_black_level() {
    let Some(dataset) = common::dataset() else {
        println!("skipped: BFD_DATASET is not set");
        return;
    };
    let path = dataset.join("rafales/iso3200/024A0094.CR3");
    let raw = decode(&path).expect("iso3200 CR3 should decode");
    let mosaic = &raw.mosaic;
    let format = mosaic.format();

    assert_eq!(
        (mosaic.width(), mosaic.height()),
        (6984, 4660),
        "iso3200 mosaic dimensions"
    );
    assert_eq!(raw.metadata.origin(), (144, 72), "iso3200 origin");
    assert_eq!(format.cfa(), CfaPattern::Rggb, "iso3200 CFA pattern");
    assert_eq!(format.black_levels(), [2047; 4], "iso3200 black levels");
    assert_eq!(format.white_level(), 16383, "iso3200 white level");
}

#[test]
fn iso12800_cr3_black_levels_follow_masked_border_average() {
    let Some(dataset) = common::dataset() else {
        println!("skipped: BFD_DATASET is not set");
        return;
    };
    let path = common::first_raw(&dataset, "bias/iso12800");
    let raw = decode(&path).expect("iso12800 CR3 should decode");
    let format = raw.mosaic.format();

    assert_eq!(
        format.black_levels(),
        [2046, 2046, 2047, 2048],
        "iso12800 black levels"
    );
}

#[test]
fn white_level_is_the_sensor_saturation() {
    let Some(dataset) = common::dataset() else {
        println!("skipped: BFD_DATASET is not set");
        return;
    };
    let mut cases = vec![
        (dataset.join("eos70d/hautes-lumieres/IMG_6972.CR2"), 13_583),
        (dataset.join("eos70d/hautes-lumieres/IMG_6973.CR2"), 15_303),
        (dataset.join("eos70d/echelle-iso/IMG_6969.CR2"), 15_303),
        (common::first_raw(&dataset, "eos70d/rafales/iso100"), 13_583),
        (
            common::first_raw(&dataset, "eos70d/rafales/iso1600"),
            15_303,
        ),
        (
            common::first_raw(&dataset, "eos70d/rafales/iso6400"),
            15_303,
        ),
        (common::first_raw(&dataset, "rafales/iso100"), 16_383),
        (common::first_raw(&dataset, "rafales/iso3200"), 16_383),
        (common::first_raw(&dataset, "rafales/iso12800"), 16_383),
        (common::first_raw(&dataset, "bias/iso800"), 16_383),
    ];
    for number in 271..=275 {
        cases.push((
            dataset.join(format!("hautes-lumieres/024A0{number}.CR3")),
            16_383,
        ));
    }
    for (path, expected) in cases {
        let raw = decode(&path)
            .unwrap_or_else(|error| panic!("cannot decode {}: {error}", path.display()));
        assert_eq!(
            raw.mosaic.format().white_level(),
            expected,
            "white level of {}",
            path.display()
        );
        if let Some(masked) = &raw.masked {
            assert_eq!(
                masked.format().white_level(),
                expected,
                "masked white level of {}",
                path.display()
            );
        }
    }
}

#[test]
fn cr2_decodes_with_its_levels() {
    let Some(dataset) = common::dataset() else {
        println!("skipped: BFD_DATASET is not set");
        return;
    };
    let path = dataset.join("eos70d/rafales/iso1600/IMG_6827.CR2");
    let raw = decode(&path).expect("IMG_6827 CR2 should decode");
    let mosaic = &raw.mosaic;
    let format = mosaic.format();

    assert_eq!(
        (mosaic.width(), mosaic.height()),
        (5496, 3670),
        "CR2 mosaic dimensions"
    );
    assert_eq!(raw.metadata.origin(), (72, 38), "CR2 origin");
    assert_eq!(format.cfa(), CfaPattern::Rggb, "CR2 CFA pattern");
    assert_eq!(format.black_levels(), [2048; 4], "CR2 black levels");
    assert_eq!(format.white_level(), 15_303, "CR2 white level");
    assert_eq!(format.bit_depth(), 14, "CR2 bit depth");
    assert_eq!(raw.metadata.model(), "EOS 70D", "CR2 model");

    let masked = raw.masked.as_ref().expect("CR2 has a masked border");
    assert_eq!(
        (masked.width(), masked.height()),
        (68, 3670),
        "CR2 masked dimensions"
    );
    assert_eq!(
        masked.format(),
        format,
        "CR2 masked format matches the mosaic"
    );
}

fn difference_std(first: &Plane, second: &Plane) -> f64 {
    let count = f64::from(u32::try_from(first.data().len()).expect("plane length fits in u32"));
    let sum: f64 = first
        .data()
        .iter()
        .zip(second.data())
        .map(|(&a, &b)| f64::from(a) - f64::from(b))
        .sum();
    let mean = sum / count;
    let squared: f64 = first
        .data()
        .iter()
        .zip(second.data())
        .map(|(&a, &b)| {
            let deviation = f64::from(a) - f64::from(b) - mean;
            deviation * deviation
        })
        .sum();
    (squared / count).sqrt()
}

fn accumulate_g1(paths: &[PathBuf]) -> (Plane, Plane) {
    let mut burst = BurstAverage::new();
    let mut first_g1 = None;
    for (index, path) in paths.iter().enumerate() {
        let raw = decode(path).expect("iso3200 CR3 should decode");
        if index == 0 {
            first_g1 = Some(raw.mosaic.split().get(Channel::G1).clone());
        }
        burst
            .add(&raw.mosaic)
            .expect("burst frames share size and CFA");
        drop(raw);
    }
    let mean = burst.finish().expect("burst has frames");
    let mean_g1 = mean.get(Channel::G1).clone();
    (mean_g1, first_g1.expect("burst has frames"))
}

#[test]
fn burst_average_reduces_temporal_noise() {
    let Some(dataset) = common::dataset() else {
        println!("skipped: BFD_DATASET is not set");
        return;
    };
    let files = common::raws(&dataset, "rafales/iso3200");
    let frames: Vec<PathBuf> = files.into_iter().take(16).collect();
    assert_eq!(frames.len(), 16, "need 16 iso3200 CR3 files for the halves");
    let (a_files, b_files) = frames.split_at(8);

    let (a_mean, a_first) = accumulate_g1(a_files);
    let (b_mean, b_first) = accumulate_g1(b_files);

    let d_single = difference_std(&a_first, &b_first);
    let d_mean = difference_std(&a_mean, &b_mean);
    let ratio = d_mean / d_single;
    println!("d_single = {d_single:.6}, d_mean = {d_mean:.6}, ratio = {ratio:.4}");
    assert!(
        d_mean < 0.5 * d_single,
        "burst mean should reduce temporal noise: d_single {d_single}, d_mean {d_mean}, ratio {ratio}"
    );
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
    let (x, y) = (active.x(), active.y());
    let width = frame.width - x;
    let width = width - width % 2;
    let height = frame.height - y;
    let height = height - height % 2;

    assert_eq!(
        (raw.mosaic.width(), raw.mosaic.height()),
        (width, height),
        "mosaic dimensions"
    );
    assert_eq!((x, y, width, height), (144, 72, 6984, 4660), "active area");
    let rawler::RawImageData::Integer(data) = &frame.data else {
        panic!("expected integer frame data");
    };
    let samples = raw.mosaic.samples();
    for y in 0..height {
        let start = (active.y() + y) * frame.width + x;
        let expected = &data[start..start + width];
        let actual = &samples[y * width..(y + 1) * width];
        assert_eq!(actual, expected, "mosaic row {y} differs from rawler");
    }
}

#[test]
fn cr3_to_dng_keeps_pixels_and_levels() {
    let Some(dataset) = common::dataset() else {
        println!("skipped: BFD_DATASET is not set");
        return;
    };
    let dir = tempfile::tempdir().expect("create temp dir");
    let cr3 = common::first_raw(&dataset, "rafales/iso3200");
    let original = decode(&cr3).expect("iso3200 CR3 should decode");
    let dng = dir.path().join("iso3200.dng");
    write_dng(
        &dng,
        &original.mosaic,
        &original.metadata,
        OutputBits::Original,
    )
    .expect("DNG should write");

    let decoded = decode(&dng).expect("written DNG should decode");

    assert_eq!(decoded.mosaic, original.mosaic, "mosaic round trip");
    assert_eq!(
        decoded.metadata.origin(),
        original.metadata.origin(),
        "origin round trip"
    );
    assert_eq!(decoded.mosaic.format().bit_depth(), 14, "decoded bit depth");
    assert_eq!(
        decoded.metadata.default_crop(),
        original.metadata.default_crop(),
        "default crop"
    );
    assert_eq!(decoded.metadata.make(), "Canon", "make");
    assert_eq!(decoded.metadata.model(), "EOS R7", "model");
}

#[test]
fn cr2_to_dng_keeps_pixels_and_levels() {
    let Some(dataset) = common::dataset() else {
        println!("skipped: BFD_DATASET is not set");
        return;
    };
    let dir = tempfile::tempdir().expect("create temp dir");
    let cr2 = dataset.join("eos70d/rafales/iso1600/IMG_6827.CR2");
    let original = decode(&cr2).expect("IMG_6827 CR2 should decode");
    let dng = dir.path().join("iso1600.dng");
    write_dng(
        &dng,
        &original.mosaic,
        &original.metadata,
        OutputBits::Original,
    )
    .expect("DNG should write");

    let decoded = decode(&dng).expect("written DNG should decode");

    assert_eq!(decoded.mosaic, original.mosaic, "mosaic round trip");
    assert_eq!(
        decoded.metadata.origin(),
        original.metadata.origin(),
        "origin round trip"
    );
    assert_eq!(decoded.mosaic.format().bit_depth(), 14, "decoded bit depth");
    assert_eq!(
        decoded.mosaic.format().white_level(),
        15_303,
        "decoded white level"
    );
    assert_eq!(
        decoded.mosaic.format().black_levels(),
        [2048; 4],
        "decoded black levels"
    );
    assert_eq!(
        decoded.metadata.default_crop(),
        original.metadata.default_crop(),
        "default crop"
    );
    assert_eq!(decoded.metadata.make(), "Canon", "make");
    assert_eq!(decoded.metadata.model(), "EOS 70D", "model");
}

#[test]
fn cr3_to_dng_16_bits() {
    let Some(dataset) = common::dataset() else {
        println!("skipped: BFD_DATASET is not set");
        return;
    };
    let dir = tempfile::tempdir().expect("create temp dir");
    let cr3 = common::first_raw(&dataset, "rafales/iso3200");
    let original = decode(&cr3).expect("iso3200 CR3 should decode");
    let dng = dir.path().join("iso3200-16.dng");
    write_dng(
        &dng,
        &original.mosaic,
        &original.metadata,
        OutputBits::Sixteen,
    )
    .expect("16-bit DNG should write");

    let decoded = decode(&dng).expect("written DNG should decode");

    assert_eq!(
        decoded.mosaic,
        original.mosaic.to_bit_depth(16).expect("16 bits is deeper"),
        "16-bit mosaic round trip"
    );
}

#[test]
fn libraw_reads_the_same_pixels() {
    let Some(dataset) = common::dataset() else {
        println!("skipped: BFD_DATASET is not set");
        return;
    };
    let Some(python) = std::env::var_os("BFD_PYTHON").filter(|value| !value.is_empty()) else {
        println!("skipped: BFD_PYTHON is not set");
        return;
    };
    let dir = tempfile::tempdir().expect("create temp dir");
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/compare_libraw.py");
    let cases = [
        common::first_raw(&dataset, "rafales/iso3200"),
        dataset.join("eos70d/rafales/iso1600/IMG_6827.CR2"),
        dataset.join("eos70d/hautes-lumieres/IMG_6972.CR2"),
    ];

    for (index, raw_path) in cases.iter().enumerate() {
        let original = decode(raw_path)
            .unwrap_or_else(|error| panic!("cannot decode {}: {error}", raw_path.display()));
        let dng = dir.path().join(format!("case{index}.dng"));
        write_dng(
            &dng,
            &original.mosaic,
            &original.metadata,
            OutputBits::Original,
        )
        .expect("DNG should write");

        let output = Command::new(&python)
            .arg(&script)
            .arg(raw_path)
            .arg(&dng)
            .output()
            .expect("run compare_libraw.py");

        assert!(
            output.status.success(),
            "compare_libraw.py failed for {}: {}",
            raw_path.display(),
            String::from_utf8_lossy(&output.stderr)
        );
        println!(
            "{}: {}",
            raw_path.display(),
            String::from_utf8_lossy(&output.stdout)
        );
    }
}

fn jpeg_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if !bytes.starts_with(&[0xFF, 0xD8]) {
        return None;
    }
    let mut pos = 2;
    while pos + 4 <= bytes.len() {
        if bytes[pos] != 0xFF {
            return None;
        }
        let mut marker = pos + 1;
        while marker < bytes.len() && bytes[marker] == 0xFF {
            marker += 1;
        }
        if marker >= bytes.len() {
            return None;
        }
        let code = bytes[marker];
        if code == 0xD9 || code == 0xDA {
            break;
        }
        if code == 0x01 || (0xD0..=0xD7).contains(&code) {
            pos = marker + 1;
            continue;
        }
        if marker + 3 > bytes.len() {
            return None;
        }
        let length = usize::from(u16::from_be_bytes([bytes[marker + 1], bytes[marker + 2]]));
        if matches!(code, 0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF) {
            if marker + 8 > bytes.len() {
                return None;
            }
            let height = u16::from_be_bytes([bytes[marker + 4], bytes[marker + 5]]);
            let width = u16::from_be_bytes([bytes[marker + 6], bytes[marker + 7]]);
            return Some((u32::from(width), u32::from(height)));
        }
        pos = marker + 1 + length;
    }
    None
}

fn exiftool_binary(path: &Path, tag: &str) -> Option<Vec<u8>> {
    let output = Command::new("exiftool")
        .args(["-b", tag])
        .arg(path)
        .output()
        .expect("run exiftool");
    assert!(
        output.status.success(),
        "exiftool {tag} failed for {}: {}",
        path.display(),
        String::from_utf8_lossy(&output.stderr)
    );
    (!output.stdout.is_empty()).then_some(output.stdout)
}

#[test]
fn cr3_to_dng_embeds_preview_and_thumbnail() {
    let Some(dataset) = common::dataset() else {
        println!("skipped: BFD_DATASET is not set");
        return;
    };
    let available = Command::new("exiftool")
        .arg("-ver")
        .output()
        .is_ok_and(|output| output.status.success());
    if !available {
        println!("skipped: exiftool is not available");
        return;
    }
    let dir = tempfile::tempdir().expect("create temp dir");
    let cr3 = dataset.join("rafales/iso3200/024A0094.CR3");
    let original = decode(&cr3).expect("iso3200 CR3 should decode");
    let dng = dir.path().join("iso3200.dng");
    write_dng(
        &dng,
        &original.mosaic,
        &original.metadata,
        OutputBits::Original,
    )
    .expect("DNG should write");

    let preview = exiftool_binary(&dng, "-PreviewImage").expect("DNG should embed a PreviewImage");
    assert!(
        preview.starts_with(&[0xFF, 0xD8]),
        "PreviewImage should start with JPEG SOI, got {:?}",
        preview.get(..2)
    );
    let (width, height) =
        jpeg_dimensions(&preview).expect("PreviewImage should have JPEG dimensions");
    println!("preview dimensions: {width}x{height}");
    assert!(
        width >= 1000 && height >= 600,
        "preview should be large, got {width}x{height}"
    );

    let thumbnail =
        exiftool_binary(&dng, "-ThumbnailTIFF").expect("DNG should embed a ThumbnailTIFF");
    assert!(
        thumbnail.starts_with(b"II*\0") || thumbnail.starts_with(b"MM\0*"),
        "ThumbnailTIFF should be a TIFF image, got {:?}",
        thumbnail.get(..4)
    );
    let json = exiftool_json(&dng);
    for tag in ["IFD0:ImageWidth", "IFD0:ImageHeight"] {
        let value: u32 = exiftool_value(&json, tag)
            .unwrap_or_else(|| panic!("DNG missing {tag}"))
            .parse()
            .unwrap_or_else(|_| panic!("DNG {tag} is not a number"));
        assert!(
            value > 0 && value <= 240,
            "DNG {tag} should be thumbnail-sized, got {value}"
        );
    }

    let decoded = decode(&dng).expect("written DNG should decode");
    assert_eq!(decoded.mosaic, original.mosaic, "mosaic round trip");
}

fn exiftool_json(path: &Path) -> String {
    let output = Command::new("exiftool")
        .args(["-j", "-G1", "-a"])
        .arg(path)
        .output()
        .expect("run exiftool");
    assert!(
        output.status.success(),
        "exiftool failed for {}: {}",
        path.display(),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("exiftool output is UTF-8")
}

fn exiftool_numeric_json(path: &Path) -> String {
    let output = Command::new("exiftool")
        .args(["-j", "-G1", "-a", "-n"])
        .arg(path)
        .output()
        .expect("run exiftool");
    assert!(
        output.status.success(),
        "exiftool -n failed for {}: {}",
        path.display(),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("exiftool output is UTF-8")
}

fn json_scalar(raw: &str) -> String {
    let raw = raw.trim().trim_end_matches(',');
    let Some(inner) = raw
        .strip_prefix('"')
        .and_then(|text| text.strip_suffix('"'))
    else {
        return raw.to_owned();
    };
    let mut value = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(character) = chars.next() {
        if character == '\\' {
            match chars.next() {
                Some('n') => value.push('\n'),
                Some('t') => value.push('\t'),
                Some('r') => value.push('\r'),
                Some('"') => value.push('"'),
                Some('\\') => value.push('\\'),
                Some('/') => value.push('/'),
                Some(other) => {
                    value.push('\\');
                    value.push(other);
                }
                None => break,
            }
        } else {
            value.push(character);
        }
    }
    value
}

fn exiftool_value(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\":");
    let start = json.find(&needle)? + needle.len();
    let rest = json[start..].trim_start();
    let end = rest.find('\n').unwrap_or(rest.len());
    Some(json_scalar(&rest[..end]))
}

fn exiftool_tag(json: &str, tag: &str) -> Option<String> {
    for line in json.lines() {
        let line = line.trim_start();
        let Some(rest) = line.strip_prefix('"') else {
            continue;
        };
        let Some((key, value)) = rest.split_once("\":") else {
            continue;
        };
        let name = key.rsplit(':').next().unwrap_or(key);
        if name == tag {
            return Some(json_scalar(value));
        }
    }
    None
}

#[test]
fn exiftool_shows_the_required_tags() {
    let Some(dataset) = common::dataset() else {
        println!("skipped: BFD_DATASET is not set");
        return;
    };
    let available = Command::new("exiftool")
        .arg("-ver")
        .output()
        .is_ok_and(|output| output.status.success());
    if !available {
        println!("skipped: exiftool is not available");
        return;
    }
    let dir = tempfile::tempdir().expect("create temp dir");
    let cr3 = common::first_raw(&dataset, "rafales/iso100");
    let original = decode(&cr3).expect("iso100 CR3 should decode");
    let dng = dir.path().join("iso100.dng");
    write_dng(
        &dng,
        &original.mosaic,
        &original.metadata,
        OutputBits::Original,
    )
    .expect("DNG should write");

    let cr3_json = exiftool_json(&cr3);
    let dng_json = exiftool_json(&dng);

    let cr3_make = exiftool_value(&cr3_json, "IFD0:Make").expect("CR3 Make");
    let dng_make = exiftool_value(&dng_json, "IFD0:Make").expect("DNG Make");
    assert_eq!(dng_make, cr3_make, "Make");
    let cr3_model = exiftool_value(&cr3_json, "IFD0:Model").expect("CR3 Model");
    let dng_model = exiftool_value(&dng_json, "IFD0:Model").expect("DNG Model");
    assert_eq!(dng_model, "EOS R7", "DNG Model");
    assert!(
        cr3_model.ends_with(&dng_model),
        "CR3 Model {cr3_model:?} should end with DNG Model {dng_model:?}"
    );

    for tag in [
        "SerialNumber",
        "LensModel",
        "FNumber",
        "ExposureTime",
        "ISO",
        "FocalLength",
        "DateTimeOriginal",
    ] {
        let key = format!("ExifIFD:{tag}");
        let cr3_value =
            exiftool_value(&cr3_json, &key).unwrap_or_else(|| panic!("CR3 missing {key}"));
        let dng_value =
            exiftool_value(&dng_json, &key).unwrap_or_else(|| panic!("DNG missing {key}"));
        assert_eq!(dng_value, cr3_value, "{tag} differs");
    }

    for tag in [
        "ColorMatrix1",
        "ColorMatrix2",
        "AsShotNeutral",
        "CFAPattern2",
        "ActiveArea",
        "DefaultCropOrigin",
        "DefaultCropSize",
        "Orientation",
    ] {
        let value = exiftool_tag(&dng_json, tag).unwrap_or_else(|| panic!("DNG missing {tag}"));
        assert!(!value.is_empty(), "DNG tag {tag} is empty");
    }
    assert_eq!(
        exiftool_tag(&dng_json, "ActiveArea").expect("DNG ActiveArea"),
        "72 144 4732 7128",
        "ActiveArea"
    );
    assert_eq!(
        exiftool_tag(&dng_json, "DefaultCropOrigin").expect("DNG DefaultCropOrigin"),
        "12 12",
        "DefaultCropOrigin"
    );
    assert_eq!(
        exiftool_tag(&dng_json, "DefaultCropSize").expect("DNG DefaultCropSize"),
        "6960 4640",
        "DefaultCropSize"
    );
    assert_eq!(
        exiftool_tag(&dng_json, "BlackLevel").expect("DNG BlackLevel"),
        "511 511 511 511",
        "BlackLevel"
    );
    assert_eq!(
        exiftool_tag(&dng_json, "WhiteLevel").expect("DNG WhiteLevel"),
        "16383",
        "WhiteLevel"
    );
}

fn exiftool_sub_ifd_value(json: &str, tag: &str) -> Option<String> {
    exiftool_value(json, &format!("SubIFD:{tag}"))
}

fn scaled_crop_expected(
    crop: CropArea,
    image_width: usize,
    image_height: usize,
    side: usize,
) -> (usize, usize, usize, usize) {
    let left = crop.left.div_ceil(side).min(image_width);
    let top = crop.top.div_ceil(side).min(image_height);
    let right = (crop.left + crop.width) / side;
    let right = right.min(image_width);
    let bottom = (crop.top + crop.height) / side;
    let bottom = bottom.min(image_height);
    if left >= right || top >= bottom {
        (0, 0, image_width, image_height)
    } else {
        (left, top, right - left, bottom - top)
    }
}

fn assert_linear_raw_tags(
    linear_json: &str,
    image: &RgbImage,
    crop: CropArea,
    side: usize,
    context: &str,
) {
    assert_eq!(
        exiftool_sub_ifd_value(linear_json, "PhotometricInterpretation").as_deref(),
        Some("34892"),
        "PhotometricInterpretation for {context}"
    );
    assert_eq!(
        exiftool_sub_ifd_value(linear_json, "SamplesPerPixel").as_deref(),
        Some("3"),
        "SamplesPerPixel for {context}"
    );
    assert_eq!(
        exiftool_sub_ifd_value(linear_json, "BitsPerSample").as_deref(),
        Some("16 16 16"),
        "BitsPerSample for {context}"
    );
    assert_eq!(
        exiftool_sub_ifd_value(linear_json, "WhiteLevel").as_deref(),
        Some("65535 65535 65535"),
        "WhiteLevel for {context}"
    );
    assert_eq!(
        exiftool_sub_ifd_value(linear_json, "BlackLevel").as_deref(),
        Some("0 0 0"),
        "BlackLevel for {context}"
    );
    assert_eq!(
        exiftool_sub_ifd_value(linear_json, "ActiveArea"),
        Some(format!("0 0 {} {}", image.height(), image.width())),
        "ActiveArea for {context}"
    );
    let (left, top, width, height) =
        scaled_crop_expected(crop, image.width(), image.height(), side);
    assert_eq!(
        exiftool_sub_ifd_value(linear_json, "DefaultCropOrigin"),
        Some(format!("{left} {top}")),
        "DefaultCropOrigin for {context}"
    );
    assert_eq!(
        exiftool_sub_ifd_value(linear_json, "DefaultCropSize"),
        Some(format!("{width} {height}")),
        "DefaultCropSize for {context}"
    );
}

fn assert_metadata_matches_mosaic(mosaic_json: &str, linear_json: &str, context: &str) {
    for key in [
        "IFD0:Make",
        "IFD0:Model",
        "IFD0:Orientation",
        "IFD0:ColorMatrix1",
        "IFD0:ColorMatrix2",
        "IFD0:CalibrationIlluminant1",
        "IFD0:CalibrationIlluminant2",
        "IFD0:AsShotNeutral",
        "ExifIFD:LensModel",
        "ExifIFD:ISO",
        "ExifIFD:ExposureTime",
        "ExifIFD:FNumber",
        "ExifIFD:FocalLength",
        "ExifIFD:DateTimeOriginal",
    ] {
        let mosaic_value = exiftool_value(mosaic_json, key)
            .unwrap_or_else(|| panic!("mosaic DNG missing {key} for {context}"));
        let linear_value = exiftool_value(linear_json, key)
            .unwrap_or_else(|| panic!("linear DNG missing {key} for {context}"));
        assert_eq!(linear_value, mosaic_value, "{key} differs for {context}");
    }
}

#[test]
fn linear_dng_exiftool_tags_match_the_mosaic_dng() {
    let Some(dataset) = common::dataset() else {
        println!("skipped: BFD_DATASET is not set");
        return;
    };
    let available = Command::new("exiftool")
        .arg("-ver")
        .output()
        .is_ok_and(|output| output.status.success());
    if !available {
        println!("skipped: exiftool is not available");
        return;
    }
    let dir = tempfile::tempdir().expect("create temp dir");
    let raws = [
        common::first_raw(&dataset, "rafales/iso100"),
        dataset.join("eos70d/rafales/iso1600/IMG_6827.CR2"),
    ];

    for (file_index, raw_path) in raws.iter().enumerate() {
        let original = decode(raw_path)
            .unwrap_or_else(|error| panic!("cannot decode {}: {error}", raw_path.display()));
        let crop = original
            .metadata
            .default_crop()
            .expect("dataset frames have a default crop");
        for factor in [BinFactor::Two, BinFactor::Four] {
            let side = factor.side();
            let image = bin(&original.mosaic.split(), factor)
                .unwrap_or_else(|error| panic!("cannot bin {}: {error}", raw_path.display()));
            let mosaic_path = dir.path().join(format!("mosaic{file_index}-{side}.dng"));
            let linear_path = dir.path().join(format!("linear{file_index}-{side}.dng"));
            write_dng(
                &mosaic_path,
                &original.mosaic,
                &original.metadata,
                OutputBits::Original,
            )
            .expect("mosaic DNG should write");
            write_linear_dng(
                &linear_path,
                &image,
                factor,
                &original.metadata,
                PreviewMode::Embedded,
            )
            .expect("linear DNG should write");

            let mosaic_json = exiftool_numeric_json(&mosaic_path);
            let linear_json = exiftool_numeric_json(&linear_path);
            let context = format!("{} at factor {side}", raw_path.display());

            assert_linear_raw_tags(&linear_json, &image, crop, side, &context);
            assert_metadata_matches_mosaic(&mosaic_json, &linear_json, &context);

            let preview = exiftool_binary(&linear_path, "-PreviewImage")
                .unwrap_or_else(|| panic!("linear DNG missing PreviewImage for {context}"));
            assert!(
                preview.starts_with(&[0xFF, 0xD8]),
                "PreviewImage should start with JPEG SOI for {context}"
            );
            let thumbnail = exiftool_binary(&linear_path, "-ThumbnailTIFF")
                .unwrap_or_else(|| panic!("linear DNG missing ThumbnailTIFF for {context}"));
            assert!(
                thumbnail.starts_with(b"II*\0") || thumbnail.starts_with(b"MM\0*"),
                "ThumbnailTIFF should be a TIFF image for {context}"
            );
        }
    }
}

#[test]
fn linear_dng_matches_libraw_binned_pixels() {
    let Some(dataset) = common::dataset() else {
        println!("skipped: BFD_DATASET is not set");
        return;
    };
    let Some(python) = std::env::var_os("BFD_PYTHON").filter(|value| !value.is_empty()) else {
        println!("skipped: BFD_PYTHON is not set");
        return;
    };
    let dir = tempfile::tempdir().expect("create temp dir");
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/check_linear_dng.py");
    let raws = [
        common::first_raw(&dataset, "rafales/iso100"),
        dataset.join("eos70d/rafales/iso1600/IMG_6827.CR2"),
    ];

    for (file_index, raw_path) in raws.iter().enumerate() {
        let original = decode(raw_path)
            .unwrap_or_else(|error| panic!("cannot decode {}: {error}", raw_path.display()));
        for factor in [BinFactor::Two, BinFactor::Four] {
            let side = factor.side();
            let image = bin(&original.mosaic.split(), factor)
                .unwrap_or_else(|error| panic!("cannot bin {}: {error}", raw_path.display()));
            let mosaic_path = dir.path().join(format!("mosaic{file_index}-{side}.dng"));
            let linear_path = dir.path().join(format!("linear{file_index}-{side}.dng"));
            write_dng(
                &mosaic_path,
                &original.mosaic,
                &original.metadata,
                OutputBits::Original,
            )
            .expect("mosaic DNG should write");
            write_linear_dng(
                &linear_path,
                &image,
                factor,
                &original.metadata,
                PreviewMode::Embedded,
            )
            .expect("linear DNG should write");

            let output = Command::new(&python)
                .arg(&script)
                .arg(raw_path)
                .arg(&mosaic_path)
                .arg(&linear_path)
                .arg(side.to_string())
                .output()
                .expect("run check_linear_dng.py");

            assert!(
                output.status.success(),
                "check_linear_dng.py failed for {} at factor {side}: {}",
                raw_path.display(),
                String::from_utf8_lossy(&output.stderr)
            );
            println!(
                "{} at factor {side}: {}",
                raw_path.display(),
                String::from_utf8_lossy(&output.stdout)
            );
        }
    }
}
