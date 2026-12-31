//! End-to-end tests for the provisional `bfd noise` command.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use bfd_core::{CfaPattern, Channel, Mosaic, MosaicFormat, Plane, Planes, PoissonGaussian};
use bfd_io::{Metadata, OutputBits, write_dng};
use tempfile::TempDir;

const NOISE_MODELS: [(f64, f64); 4] = [
    (0.002, 0.003),
    (0.0015, 0.002),
    (0.0015, 0.0021),
    (0.0025, 0.0035),
];

fn smooth_ramp(x: usize, y: usize, width: usize, height: usize) -> f32 {
    let x = f32::from(u16::try_from(x).expect("x fits in u16"));
    let y = f32::from(u16::try_from(y).expect("y fits in u16"));
    let width = f32::from(u16::try_from(width).expect("width fits in u16"));
    let height = f32::from(u16::try_from(height).expect("height fits in u16"));
    0.005 + 0.85 * (x / width) * (0.3 + 0.7 * y / height)
}

fn clean_planes(width: usize, height: usize) -> Planes {
    let planes = std::array::from_fn(|_| {
        let mut data = Vec::with_capacity(width * height);
        for y in 0..height {
            for x in 0..width {
                data.push(smooth_ramp(x, y, width, height));
            }
        }
        Plane::new(width, height, data).expect("valid synthetic plane")
    });
    Planes::new(planes).expect("matching synthetic planes")
}

fn synthetic_noisy_mosaic() -> Mosaic {
    let width = 512;
    let height = 384;
    let mut planes = clean_planes(width, height);
    for (index, channel) in Channel::ALL.into_iter().enumerate() {
        let (gain, sigma) = NOISE_MODELS[index];
        let noise = PoissonGaussian::new(gain, sigma).expect("valid synthetic noise model");
        let seed = u64::try_from(index + 1).expect("seed fits in u64");
        noise
            .apply(planes.get_mut(channel), seed)
            .expect("synthetic signal is in the Poisson range");
    }
    let format =
        MosaicFormat::new(CfaPattern::Rggb, [2047; 4], 16_383, 14).expect("valid synthetic format");
    Mosaic::merge(&planes, format).expect("synthetic planes merge into a mosaic")
}

fn write_input(dir: &TempDir, mosaic: &Mosaic, name: &str) -> PathBuf {
    let path = dir.path().join(name);
    write_dng(
        &path,
        mosaic,
        &Metadata::synthetic(mosaic),
        OutputBits::Original,
    )
    .expect("synthetic DNG should write");
    path
}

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
    let mosaic = synthetic_noisy_mosaic();
    let input = write_input(&dir, &mosaic, "synthetic.dng");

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
        let (true_gain, true_sigma) = NOISE_MODELS[index];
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
    let small = write_input(&dir, &mosaic, "small.dng");
    assert_noise_fails_without_panicking(&small);
}

#[test]
fn noise_help_says_it_is_provisional() {
    let result = Command::new(env!("CARGO_BIN_EXE_bfd"))
        .args(["noise", "--help"])
        .output()
        .expect("bfd should run");

    assert!(result.status.success(), "noise --help should succeed");
    let stdout = String::from_utf8_lossy(&result.stdout);
    assert!(
        stdout.contains("provisional"),
        "help should say provisional: {stdout:?}"
    );
}
