//! End-to-end tests for `bfd noise`.

mod common;

use std::path::Path;
use std::process::{Command, Output};

use bfd_core::{CfaPattern, Mosaic, MosaicFormat};

fn bfd_noise(input: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_bfd"))
        .arg("noise")
        .arg(input)
        .output()
        .expect("bfd should run")
}

#[test]
fn noise_prints_the_known_noise_of_a_synthetic_file() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let (_, mosaic, models) = common::synthetic_scene();
    let input = common::write_input(dir.path(), &mosaic, "synthetic.dng");

    let result = bfd_noise(&input);

    assert!(
        result.status.success(),
        "noise failed: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(
        result.stderr.is_empty(),
        "stderr should be empty, got {:?}",
        String::from_utf8_lossy(&result.stderr)
    );
    let stdout = String::from_utf8(result.stdout).expect("stdout is UTF-8");
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), 7, "unexpected output lines: {stdout:?}");
    assert_eq!(
        lines[1],
        "channel  read noise (ADU)  gain (ADU/ADU)  signal used (ADU)  levels"
    );
    let range = 14_336.0_f64;
    let labels = ["R", "G1", "G2", "B"];
    for (index, &label) in labels.iter().enumerate() {
        let fields: Vec<&str> = lines[2 + index].split_whitespace().collect();
        assert_eq!(
            fields.len(),
            7,
            "unexpected channel line: {:?}",
            lines[2 + index]
        );
        assert_eq!(fields[0], label, "wrong channel order");
        let read_noise: f64 = fields[1].parse().expect("read noise is a number");
        let gain: f64 = fields[2].parse().expect("gain is a number");
        let (true_gain, true_sigma) = models[index];
        let expected_gain = true_gain * range;
        let expected_read_noise = true_sigma * range;
        let gain_error = (gain - expected_gain).abs() / expected_gain;
        let read_error = (read_noise - expected_read_noise).abs() / expected_read_noise;
        assert!(
            gain_error < 0.05,
            "{label} gain {gain:.3} differs from {expected_gain:.3} by {gain_error:.4}"
        );
        assert!(
            read_error < 0.10,
            "{label} read noise {read_noise:.2} differs from {expected_read_noise:.2} by {read_error:.4}"
        );
        let levels: usize = fields[6].parse().expect("levels is an integer");
        assert!(levels > 0, "{label} reported no levels");
    }
    assert_eq!(
        lines[6], "Read noise from: the image (fit of the noise levels)",
        "wrong read noise source line"
    );
}

fn assert_noise_fails_without_panicking(input: &Path) {
    let result = bfd_noise(input);
    assert!(
        !result.status.success(),
        "noise should fail for {}",
        input.display()
    );
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(
        stderr.contains("cannot estimate the noise of"),
        "expected error context, got {stderr:?}"
    );
    assert!(!stderr.contains("panicked"), "should not panic: {stderr:?}");
}

#[test]
fn noise_reports_errors_without_panicking() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let missing = dir.path().join("missing.dng");
    assert_noise_fails_without_panicking(&missing);

    let format =
        MosaicFormat::new(CfaPattern::Rggb, [2047; 4], 16_383, 14).expect("valid synthetic format");
    let mosaic =
        Mosaic::new(64, 48, vec![8192; 64 * 48], format).expect("valid small synthetic mosaic");
    let small = common::write_input(dir.path(), &mosaic, "small.dng");
    assert_noise_fails_without_panicking(&small);
}

#[test]
fn help_describes_the_noise_command() {
    let result = Command::new(env!("CARGO_BIN_EXE_bfd"))
        .args(["noise", "--help"])
        .output()
        .expect("bfd should run");

    assert!(result.status.success(), "noise --help should succeed");
    let stdout = String::from_utf8_lossy(&result.stdout);
    assert!(
        stdout.contains("noise model"),
        "help should describe the noise model: {stdout:?}"
    );
    assert!(
        !stdout.contains("provisional"),
        "help should not say provisional: {stdout:?}"
    );
}
