//! End-to-end tests for `bfd bin`.

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use bfd_core::{BinFactor, bin};
use tempfile::TempDir;

fn linear_samples(path: &Path) -> (usize, usize, Vec<u16>) {
    let source = rawler::rawsource::RawSource::new(path)
        .unwrap_or_else(|error| panic!("cannot open {}: {error}", path.display()));
    let decoder = rawler::get_decoder(&source)
        .unwrap_or_else(|error| panic!("cannot decode {}: {error}", path.display()));
    let frame = decoder
        .raw_image(
            &source,
            &rawler::decoders::RawDecodeParams::default(),
            false,
        )
        .unwrap_or_else(|error| panic!("cannot read raw image of {}: {error}", path.display()));
    assert_eq!(frame.cpp, 3, "expected 3 components in {}", path.display());
    assert!(
        matches!(
            frame.photometric,
            rawler::rawimage::RawPhotometricInterpretation::LinearRaw
        ),
        "expected LinearRaw in {}",
        path.display()
    );
    let rawler::rawimage::RawImageData::Integer(samples) = frame.data else {
        panic!("expected integer samples in {}", path.display());
    };
    (frame.width, frame.height, samples)
}

#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "expected samples match the DNG writer's rounding and clamping"
)]
fn scaled_samples(pixels: &[[f32; 3]]) -> Vec<u16> {
    pixels
        .iter()
        .flat_map(|pixel| pixel.iter().copied())
        .map(|value| {
            if value.is_nan() {
                0
            } else {
                let max = f32::from(u16::MAX);
                (value * max).round().clamp(0.0, max) as u16
            }
        })
        .collect()
}

fn bfd_bin(inputs: &[&Path], output: &Path, extra: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_bfd"));
    command.arg("bin");
    for input in inputs {
        command.arg("-i").arg(input);
    }
    command.arg("-o").arg(output).args(extra);
    command.output().expect("bfd should run")
}

fn assert_success(result: &Output) -> String {
    assert!(
        result.status.success(),
        "bin failed: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(
        result.stderr.is_empty(),
        "stderr should be empty, got {:?}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8_lossy(&result.stdout).into_owned()
}

fn assert_failure(result: &Output, message: &str) -> String {
    assert!(!result.status.success(), "{message} should fail");
    let stderr = String::from_utf8_lossy(&result.stderr).into_owned();
    assert!(!stderr.contains("panicked"), "should not panic: {stderr:?}");
    stderr
}

fn write_two_inputs(dir: &TempDir) -> (PathBuf, PathBuf) {
    let (_, mosaic, _) = common::synthetic_scene();
    let first = common::write_input(dir.path(), &mosaic, "a.dng");
    let second = common::write_input(dir.path(), &mosaic, "b.dng");
    (first, second)
}

#[test]
fn bin_writes_expected_samples_for_default_and_factor_four() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let (_, mosaic, _) = common::synthetic_scene();
    let input = common::write_input(dir.path(), &mosaic, "noisy.dng");
    let cases: [(&[&str], BinFactor); 2] =
        [(&[], BinFactor::Two), (&["--factor", "4"], BinFactor::Four)];

    for (extra, factor) in cases {
        let output = dir.path().join(format!("out-{}.dng", factor.side()));
        let result = bfd_bin(&[input.as_path()], &output, extra);

        let stdout = assert_success(&result);
        assert_eq!(
            stdout,
            format!("{} -> {}\n", input.display(), output.display()),
            "unexpected stdout"
        );

        let (width, height, samples) = linear_samples(&output);
        assert_eq!(
            (width, height),
            (
                mosaic.width() / factor.side(),
                mosaic.height() / factor.side()
            ),
            "wrong output size for {factor:?}"
        );
        let expected_image = bin(&mosaic.split(), factor).expect("mosaic bins");
        let expected = scaled_samples(expected_image.pixels());
        assert_eq!(samples, expected, "samples differ for {factor:?}");
    }
}

#[test]
fn pattern_writes_one_linear_dng_per_input_to_a_new_directory() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let (first, second) = write_two_inputs(&dir);
    let output = dir.path().join("out");
    let pattern = format!("{}/*.dng", dir.path().display());

    let result = bfd_bin(&[Path::new(&pattern)], &output, &[]);

    let stdout = assert_success(&result);
    assert!(output.is_dir(), "output should be a directory");
    for input in [&first, &second] {
        let name = input
            .file_name()
            .expect("input has a file name")
            .to_str()
            .expect("temp path is UTF-8");
        let expected = output.join(name);
        assert!(expected.is_file(), "missing output {}", expected.display());
        linear_samples(&expected);
        let line = format!("{} -> {}\n", input.display(), expected.display());
        assert!(stdout.contains(&line), "stdout {stdout:?} missing {line:?}");
    }
}

#[test]
fn several_explicit_inputs_write_to_a_new_directory() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let (first, second) = write_two_inputs(&dir);
    let output = dir.path().join("out");

    let result = Command::new(env!("CARGO_BIN_EXE_bfd"))
        .arg("bin")
        .arg("-i")
        .arg(&first)
        .arg(&second)
        .arg("-o")
        .arg(&output)
        .output()
        .expect("bfd should run");

    let stdout = assert_success(&result);
    assert!(output.is_dir(), "output should be a directory");
    for input in [&first, &second] {
        let name = input
            .file_name()
            .expect("input has a file name")
            .to_str()
            .expect("temp path is UTF-8");
        let expected = output.join(name);
        assert!(expected.is_file(), "missing output {}", expected.display());
        linear_samples(&expected);
        let line = format!("{} -> {}\n", input.display(), expected.display());
        assert!(stdout.contains(&line), "stdout {stdout:?} missing {line:?}");
    }
    assert_eq!(stdout.lines().count(), 2, "expected two progress lines");
}

#[test]
fn refuses_to_overwrite_an_input() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let (_, mosaic, _) = common::synthetic_scene();
    let input = common::write_input(dir.path(), &mosaic, "noisy.dng");
    let before = fs::read(&input).expect("read input before bin");

    let result = bfd_bin(&[input.as_path()], &input, &[]);

    let stderr = assert_failure(&result, "output equal to input");
    assert!(
        stderr.contains(&input.display().to_string()),
        "error should name the file, got {stderr:?}"
    );
    let after = fs::read(&input).expect("read input after bin");
    assert_eq!(after, before, "input file must be unchanged");
}

#[test]
fn rejects_invalid_factors_with_exit_code_two() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let (_, mosaic, _) = common::synthetic_scene();
    let input = common::write_input(dir.path(), &mosaic, "noisy.dng");
    let output = dir.path().join("out.dng");

    for value in ["3", "0", "abc"] {
        let result = bfd_bin(&[input.as_path()], &output, &["--factor", value]);

        assert_eq!(
            result.status.code(),
            Some(2),
            "--factor {value} should be a usage error: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(
            stderr.contains("expected 2 or 4"),
            "error for --factor {value} should explain the valid values, got {stderr:?}"
        );
        assert!(
            !output.exists(),
            "no output should be written for --factor {value}"
        );
    }
}

#[test]
fn binning_a_linear_dng_fails_with_a_readable_error() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let (_, mosaic, _) = common::synthetic_scene();
    let input = common::write_input(dir.path(), &mosaic, "noisy.dng");
    let linear = dir.path().join("linear.dng");
    assert_success(&bfd_bin(&[input.as_path()], &linear, &[]));
    let output = dir.path().join("out.dng");

    let result = bfd_bin(&[linear.as_path()], &output, &[]);

    let stderr = assert_failure(&result, "binning a linear DNG");
    assert!(
        stderr.contains("3 components per pixel") && stderr.contains("already demosaiced"),
        "error should explain why the linear DNG is unsupported, got {stderr:?}"
    );
    assert!(!output.exists(), "no output should be written");
}

#[test]
fn help_lists_bin_and_factor() {
    let result = Command::new(env!("CARGO_BIN_EXE_bfd"))
        .arg("--help")
        .output()
        .expect("bfd should run");
    assert!(result.status.success(), "bfd --help should succeed");
    let stdout = String::from_utf8_lossy(&result.stdout);
    assert!(
        stdout.contains("\n  bin"),
        "help should list bin: {stdout:?}"
    );

    let result = Command::new(env!("CARGO_BIN_EXE_bfd"))
        .args(["bin", "--help"])
        .output()
        .expect("bfd should run");
    assert!(result.status.success(), "bin --help should succeed");
    let stdout = String::from_utf8_lossy(&result.stdout);
    let collapsed = stdout.split_whitespace().collect::<Vec<_>>().join(" ");
    for expected in ["--input", "--output", "--factor", "[default: 2]"] {
        assert!(
            collapsed.contains(expected),
            "bin help should contain {expected:?}: {stdout:?}"
        );
    }
}
