//! End-to-end tests for the provisional `bfd convert` command.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use bfd_core::{CfaPattern, Mosaic, MosaicFormat};
use bfd_io::{Metadata, OutputBits, decode, write_dng};
use tempfile::TempDir;

fn synthetic_mosaic() -> Mosaic {
    let format = MosaicFormat::new(CfaPattern::Rggb, [500, 510, 520, 530], 16_383, 14)
        .expect("valid synthetic format");
    let samples = (0..64 * 48)
        .map(|index| u16::try_from((index * 257) % 16_384).expect("sample fits in u16"))
        .collect();
    Mosaic::new(64, 48, samples, format).expect("valid synthetic mosaic")
}

fn write_input(dir: &TempDir) -> (PathBuf, Mosaic) {
    let mosaic = synthetic_mosaic();
    let path = dir.path().join("in.dng");
    write_dng(
        &path,
        &mosaic,
        &Metadata::synthetic(&mosaic),
        OutputBits::Original,
    )
    .expect("synthetic DNG should write");
    (path, mosaic)
}

fn convert(input: &Path, output: &Path, extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_bfd"))
        .arg("convert")
        .arg(input)
        .arg("-o")
        .arg(output)
        .args(extra)
        .output()
        .expect("bfd should run")
}

#[test]
fn convert_writes_an_identical_dng() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let (input, mosaic) = write_input(&dir);
    let output = dir.path().join("out.dng");

    let result = convert(&input, &output, &[]);

    assert!(
        result.status.success(),
        "convert failed: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(
        result.stdout.is_empty(),
        "stdout should be empty, got {:?}",
        String::from_utf8_lossy(&result.stdout)
    );
    assert!(
        result.stderr.is_empty(),
        "stderr should be empty, got {:?}",
        String::from_utf8_lossy(&result.stderr)
    );
    let decoded = decode(&output).expect("written DNG should decode").mosaic;
    assert_eq!(decoded, mosaic, "decoded mosaic differs from input");
}

#[test]
fn convert_bits_16_shifts_losslessly() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let (input, mosaic) = write_input(&dir);
    let output = dir.path().join("out.dng");

    let result = convert(&input, &output, &["--bits", "16"]);

    assert!(
        result.status.success(),
        "convert --bits 16 failed: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    let decoded = decode(&output).expect("written DNG should decode").mosaic;
    let expected = mosaic.to_bit_depth(16).expect("16 bits is deeper");
    assert_eq!(
        decoded, expected,
        "16-bit mosaic differs from shifted input"
    );
}

#[test]
fn convert_no_preview_writes_a_valid_dng() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let (input, mosaic) = write_input(&dir);
    let output = dir.path().join("out.dng");

    let result = convert(&input, &output, &["--no-preview"]);

    assert!(
        result.status.success(),
        "convert --no-preview failed: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    let decoded = decode(&output).expect("written DNG should decode").mosaic;
    assert_eq!(decoded, mosaic, "decoded mosaic differs from input");
}

#[test]
fn convert_rejects_other_bit_depths() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let (input, _) = write_input(&dir);
    let output = dir.path().join("out.dng");

    let result = convert(&input, &output, &["--bits", "12"]);

    assert!(!result.status.success(), "--bits 12 should be rejected");
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(
        stderr.to_ascii_lowercase().contains("error"),
        "expected a clap error, got {stderr:?}"
    );
    assert!(
        stderr.contains("12"),
        "error should name the value, got {stderr:?}"
    );
    assert!(
        !output.exists(),
        "no output should be written on usage error"
    );
}

#[test]
fn missing_input_is_an_error_not_a_panic() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let input = dir.path().join("missing.dng");
    let output = dir.path().join("out.dng");

    let result = convert(&input, &output, &[]);

    assert_eq!(result.status.code(), Some(1), "expected exit status 1");
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(
        stderr.contains("Error"),
        "expected Error prefix, got {stderr:?}"
    );
    assert!(
        stderr.contains(&input.display().to_string()),
        "error should name the input path, got {stderr:?}"
    );
    assert!(!stderr.contains("panicked"), "should not panic: {stderr:?}");
}

#[test]
fn refuses_to_overwrite_its_input() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let (input, _) = write_input(&dir);
    let before = std::fs::read(&input).expect("read input before convert");

    let result = convert(&input, &input, &[]);

    assert!(
        !result.status.success(),
        "converting onto the input should fail"
    );
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(
        stderr.contains(&input.display().to_string()),
        "error should name the path, got {stderr:?}"
    );
    let after = std::fs::read(&input).expect("read input after convert");
    assert_eq!(after, before, "input file must be unchanged");
}

#[test]
fn help_says_convert_is_provisional() {
    let result = Command::new(env!("CARGO_BIN_EXE_bfd"))
        .args(["convert", "--help"])
        .output()
        .expect("bfd should run");

    assert!(result.status.success(), "convert --help should succeed");
    let stdout = String::from_utf8_lossy(&result.stdout);
    assert!(
        stdout.contains("provisional"),
        "help should say provisional: {stdout:?}"
    );
    assert!(
        stdout.contains("--bits"),
        "help should list --bits: {stdout:?}"
    );
    assert!(
        stdout.contains("--no-preview"),
        "help should list --no-preview: {stdout:?}"
    );
}
