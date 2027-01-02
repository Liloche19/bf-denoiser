//! End-to-end tests for `bfd denoise`.

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use bfd_core::{BinFactor, CfaPattern, Channel, Mosaic, MosaicFormat, Planes, RgbImage, bin};
use bfd_io::decode;
use tempfile::TempDir;

fn denoise(inputs: &[&Path], output: &Path, extra: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_bfd"));
    command.arg("denoise");
    for input in inputs {
        command.arg("-i").arg(input);
    }
    command.arg("-o").arg(output).args(extra);
    command.output().expect("bfd should run")
}

fn bfd_bin(input: &Path, output: &Path, extra: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_bfd"));
    command
        .arg("bin")
        .arg("-i")
        .arg(input)
        .arg("-o")
        .arg(output);
    command.args(extra).output().expect("bfd should run")
}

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

fn rgb_mse(samples: &[u16], clean: &RgbImage) -> f64 {
    let mut total = 0.0_f64;
    let mut count = 0_usize;
    for (sample, pixel) in samples.as_chunks::<3>().0.iter().zip(clean.pixels()) {
        for (channel, &value) in sample.iter().enumerate() {
            let actual = f64::from(value) / 65_535.0;
            let expected = f64::from(pixel[channel]);
            let difference = actual - expected;
            total += difference * difference;
            count += 1;
        }
    }
    let count = f64::from(u32::try_from(count).expect("sample count fits in u32"));
    total / count
}

fn assert_success(result: &Output) -> String {
    assert!(
        result.status.success(),
        "denoise failed: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(
        result.stderr.is_empty(),
        "stderr should be empty, got {:?}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8_lossy(&result.stdout).into_owned()
}

fn decoded_mosaic(path: &Path) -> Mosaic {
    decode(path)
        .unwrap_or_else(|error| panic!("cannot decode {}: {error}", path.display()))
        .mosaic
}

fn mean_squared_error(planes: &Planes, reference: &Planes) -> f64 {
    let mut total = 0.0_f64;
    let mut count = 0_usize;
    for channel in Channel::ALL {
        for (&actual, &expected) in planes
            .get(channel)
            .data()
            .iter()
            .zip(reference.get(channel).data())
        {
            let difference = f64::from(actual) - f64::from(expected);
            total += difference * difference;
        }
        count += planes.get(channel).data().len();
    }
    let count = f64::from(u32::try_from(count).expect("pixel count fits in u32"));
    total / count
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
fn one_file_writes_a_dng_closer_to_the_clean_scene() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let (clean, mosaic, _) = common::synthetic_scene();
    let input = common::write_input(dir.path(), &mosaic, "noisy.dng");
    let output = dir.path().join("out.dng");

    let result = denoise(&[input.as_path()], &output, &[]);

    let stdout = assert_success(&result);
    assert_eq!(
        stdout,
        format!("{} -> {}\n", input.display(), output.display()),
        "unexpected stdout"
    );

    let decoded_input = decoded_mosaic(&input);
    let decoded_output = decoded_mosaic(&output);
    assert_eq!(
        (decoded_output.width(), decoded_output.height()),
        (decoded_input.width(), decoded_input.height()),
        "output size differs from input"
    );
    assert_eq!(
        decoded_output.format(),
        decoded_input.format(),
        "output levels or CFA differ from input"
    );
    assert_eq!(decoded_output.format().cfa(), CfaPattern::Rggb);
    assert_eq!(decoded_output.format().black_levels(), [2047; 4]);
    assert_eq!(decoded_output.format().white_level(), 16_383);

    let input_error = mean_squared_error(&decoded_input.split(), &clean);
    let output_error = mean_squared_error(&decoded_output.split(), &clean);
    assert!(
        output_error * 4.0 <= input_error,
        "denoised MSE {output_error:.6e} should be at least 4 times lower than input MSE {input_error:.6e}"
    );
}

#[test]
fn glob_input_writes_to_a_new_directory() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let (first, second) = write_two_inputs(&dir);
    let output = dir.path().join("out");
    let pattern = format!("{}/*.dng", dir.path().display());

    let result = denoise(&[Path::new(&pattern)], &output, &[]);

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
        decoded_mosaic(&expected);
        let line = format!("{} -> {}\n", input.display(), expected.display());
        assert!(stdout.contains(&line), "stdout {stdout:?} missing {line:?}");
    }
}

#[test]
fn two_explicit_inputs_write_to_a_new_directory() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let (first, second) = write_two_inputs(&dir);
    let output = dir.path().join("out");

    // A shell expands an unquoted `*.dng` into several values after one `-i`.
    let result = Command::new(env!("CARGO_BIN_EXE_bfd"))
        .arg("denoise")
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
        let line = format!("{} -> {}\n", input.display(), expected.display());
        assert!(stdout.contains(&line), "stdout {stdout:?} missing {line:?}");
    }
    assert_eq!(stdout.lines().count(), 2, "expected two progress lines");
}

#[test]
fn single_match_pattern_still_writes_to_a_directory() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let (_, mosaic, _) = common::synthetic_scene();
    let input = common::write_input(dir.path(), &mosaic, "only.dng");
    let output = dir.path().join("out");
    let pattern = format!("{}/*.dng", dir.path().display());

    let result = denoise(&[Path::new(&pattern)], &output, &[]);

    let stdout = assert_success(&result);
    let expected = output.join("only.dng");
    assert!(output.is_dir(), "a pattern should write to a directory");
    assert!(expected.is_file(), "missing output {}", expected.display());
    assert_eq!(
        stdout,
        format!("{} -> {}\n", input.display(), expected.display()),
        "unexpected stdout"
    );
}

#[test]
fn same_file_given_twice_is_processed_once() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let (_, mosaic, _) = common::synthetic_scene();
    let input = common::write_input(dir.path(), &mosaic, "noisy.dng");
    let output = dir.path().join("out");
    fs::create_dir_all(&output).expect("create output directory");

    let result = denoise(&[input.as_path(), input.as_path()], &output, &[]);

    let stdout = assert_success(&result);
    assert_eq!(
        stdout.lines().count(),
        1,
        "the same file should be processed once, got {stdout:?}"
    );
    assert!(output.join("noisy.dng").is_file(), "missing output file");
}

#[test]
fn exact_file_name_with_brackets_is_not_treated_as_a_pattern() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let (_, mosaic, _) = common::synthetic_scene();
    let input = common::write_input(dir.path(), &mosaic, "shot[1].dng");
    let output = dir.path().join("out.dng");

    let result = denoise(&[input.as_path()], &output, &[]);

    let stdout = assert_success(&result);
    assert_eq!(
        stdout,
        format!("{} -> {}\n", input.display(), output.display()),
        "the bracket name should resolve as an existing file"
    );
    let decoded = decoded_mosaic(&output);
    assert_eq!(
        decoded.format(),
        mosaic.format(),
        "output keeps the input format"
    );
    assert_eq!(
        (decoded.width(), decoded.height()),
        (mosaic.width(), mosaic.height()),
        "output keeps the input size"
    );
}

#[test]
fn zero_strengths_keep_the_input_mosaic() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let (_, mosaic, _) = common::synthetic_scene();
    let input = common::write_input(dir.path(), &mosaic, "noisy.dng");
    let output = dir.path().join("out.dng");

    let result = denoise(
        &[input.as_path()],
        &output,
        &["--luma", "0", "--chroma", "0"],
    );

    assert_success(&result);
    assert_eq!(
        decoded_mosaic(&output),
        mosaic,
        "zero strengths should preserve every sample"
    );

    let small_format =
        MosaicFormat::new(CfaPattern::Rggb, [2047; 4], 16_383, 14).expect("valid small format");
    let small = Mosaic::new(64, 48, vec![8192; 64 * 48], small_format).expect("valid small mosaic");
    let small_input = common::write_input(dir.path(), &small, "small.dng");
    let small_output = dir.path().join("small-out.dng");
    let result = denoise(
        &[small_input.as_path()],
        &small_output,
        &["--luma", "0", "--chroma", "0"],
    );
    assert_success(&result);
    assert_eq!(
        decoded_mosaic(&small_output),
        small,
        "zero strengths should skip noise estimation even when too few blocks exist"
    );
}

#[test]
fn nlbayes_at_defaults_beats_wavelet_on_the_synthetic_scene() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let (clean, mosaic, _) = common::synthetic_scene();
    let input = common::write_input(dir.path(), &mosaic, "noisy.dng");
    let wavelet_output = dir.path().join("wavelet.dng");
    let nl_bayes_output = dir.path().join("nlbayes.dng");

    assert_success(&denoise(
        &[input.as_path()],
        &wavelet_output,
        &["--algo", "wavelet"],
    ));
    assert_success(&denoise(
        &[input.as_path()],
        &nl_bayes_output,
        &["--algo", "nlbayes"],
    ));

    let wavelet_error = mean_squared_error(&decoded_mosaic(&wavelet_output).split(), &clean);
    let nl_bayes_error = mean_squared_error(&decoded_mosaic(&nl_bayes_output).split(), &clean);
    assert!(
        nl_bayes_error < wavelet_error,
        "NL-Bayes MSE {nl_bayes_error:.6e} should be lower than wavelet MSE {wavelet_error:.6e}"
    );
}

#[test]
fn nl_bayes_alias_writes_the_same_bytes() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let (_, mosaic, _) = common::synthetic_scene();
    let input = common::write_input(dir.path(), &mosaic, "noisy.dng");
    let primary_output = dir.path().join("primary.dng");
    let alias_output = dir.path().join("alias.dng");

    assert_success(&denoise(
        &[input.as_path()],
        &primary_output,
        &["--algo", "nlbayes"],
    ));
    assert_success(&denoise(
        &[input.as_path()],
        &alias_output,
        &["--algo", "nl-bayes"],
    ));

    let primary = fs::read(&primary_output).expect("read primary output");
    let alias = fs::read(&alias_output).expect("read alias output");
    assert_eq!(primary, alias, "nl-bayes alias should write the same bytes");
}

#[test]
fn nlbayes_zero_strengths_keep_the_input_mosaic() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let (_, mosaic, _) = common::synthetic_scene();
    let input = common::write_input(dir.path(), &mosaic, "noisy.dng");
    let output = dir.path().join("out.dng");

    let result = denoise(
        &[input.as_path()],
        &output,
        &["--algo", "nlbayes", "--luma", "0", "--chroma", "0"],
    );

    assert_success(&result);
    assert_eq!(
        decoded_mosaic(&output),
        mosaic,
        "zero strengths should preserve every sample for NL-Bayes"
    );
}

#[test]
fn default_strengths_match_explicit_defaults_and_other_strength_differs() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let (_, mosaic, _) = common::synthetic_scene();
    let input = common::write_input(dir.path(), &mosaic, "noisy.dng");
    let default_output = dir.path().join("default.dng");
    let explicit_output = dir.path().join("explicit.dng");
    let other_output = dir.path().join("other.dng");

    assert_success(&denoise(&[input.as_path()], &default_output, &[]));
    assert_success(&denoise(
        &[input.as_path()],
        &explicit_output,
        &["--luma", "35", "--chroma", "50"],
    ));
    assert_success(&denoise(
        &[input.as_path()],
        &other_output,
        &["--luma", "25", "--chroma", "50"],
    ));

    let default = decoded_mosaic(&default_output);
    let explicit = decoded_mosaic(&explicit_output);
    let other = decoded_mosaic(&other_output);
    assert_eq!(default, explicit, "default strengths should match 35/50");
    assert_ne!(default, other, "25/50 should give a different result");
}

#[test]
fn rejects_invalid_strengths_and_unknown_algorithm() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let (_, mosaic, _) = common::synthetic_scene();
    let input = common::write_input(dir.path(), &mosaic, "noisy.dng");
    let output = dir.path().join("out.dng");

    for (flag, value) in [("--luma", "101"), ("--chroma", "-1"), ("--luma", "abc")] {
        let result = denoise(&[input.as_path()], &output, &[flag, value]);
        let stderr = assert_failure(&result, &format!("{flag} {value}"));
        assert!(
            stderr.to_ascii_lowercase().contains("error"),
            "expected an error for {flag} {value}, got {stderr:?}"
        );
        assert!(
            stderr.contains(value),
            "error for {flag} {value} should name the value, got {stderr:?}"
        );
        assert!(
            !output.exists(),
            "no output should be written for {flag} {value}"
        );
    }

    let result = denoise(&[input.as_path()], &output, &["--algo", "nope"]);
    let stderr = assert_failure(&result, "--algo nope");
    assert!(
        stderr.contains("nope") && stderr.contains("wavelet"),
        "error should name the bad algorithm and the valid one, got {stderr:?}"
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

    let result = denoise(&[input.as_path()], &output, &[]);

    let stderr = assert_failure(&result, "missing input");
    assert!(
        stderr.contains(&input.display().to_string()),
        "error should name the missing input, got {stderr:?}"
    );
    assert!(!output.exists(), "no output should be written");
}

#[test]
fn unmatched_and_invalid_patterns_are_errors_naming_the_pattern() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let output = dir.path().join("out");

    let pattern = dir.path().join("*.nothing");
    let result = denoise(&[pattern.as_path()], &output, &[]);
    let stderr = assert_failure(&result, "unmatched pattern");
    assert!(
        stderr.contains(&pattern.display().to_string()),
        "error should name the unmatched pattern, got {stderr:?}"
    );

    let invalid = dir.path().join("[");
    let result = denoise(&[invalid.as_path()], &output, &[]);
    let stderr = assert_failure(&result, "invalid pattern");
    assert!(
        stderr.contains(&invalid.display().to_string()),
        "error should name the invalid pattern, got {stderr:?}"
    );
    assert!(!output.exists(), "no output directory should be created");
}

#[test]
fn refuses_to_overwrite_an_input() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let (_, mosaic, _) = common::synthetic_scene();
    let input = common::write_input(dir.path(), &mosaic, "noisy.dng");
    let before = fs::read(&input).expect("read input before denoise");

    let result = denoise(&[input.as_path()], &input, &[]);

    let stderr = assert_failure(&result, "output equal to input");
    assert!(
        stderr.contains(&input.display().to_string()),
        "error should name the file, got {stderr:?}"
    );
    let after = fs::read(&input).expect("read input after denoise");
    assert_eq!(after, before, "input file must be unchanged");
}

#[test]
fn refuses_when_a_glob_output_directory_holds_the_inputs() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let (first, second) = write_two_inputs(&dir);
    let first_before = fs::read(&first).expect("read first input");
    let second_before = fs::read(&second).expect("read second input");
    let pattern = format!("{}/*.dng", dir.path().display());

    let result = denoise(&[Path::new(&pattern)], dir.path(), &[]);

    let stderr = assert_failure(&result, "glob output over input directory");
    assert!(
        stderr.contains(".dng"),
        "error should name the conflicting file, got {stderr:?}"
    );
    assert_eq!(
        fs::read(&first).expect("read first input again"),
        first_before,
        "first input must be unchanged"
    );
    assert_eq!(
        fs::read(&second).expect("read second input again"),
        second_before,
        "second input must be unchanged"
    );
}

#[test]
fn two_inputs_with_the_same_output_name_conflict() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let (_, mosaic, _) = common::synthetic_scene();
    let first_dir = dir.path().join("a");
    let second_dir = dir.path().join("b");
    fs::create_dir_all(&first_dir).expect("create first input dir");
    fs::create_dir_all(&second_dir).expect("create second input dir");
    let first = common::write_input(&first_dir, &mosaic, "x.dng");
    let second = common::write_input(&second_dir, &mosaic, "x.dng");
    let output = dir.path().join("out");

    let result = denoise(&[first.as_path(), second.as_path()], &output, &[]);

    let stderr = assert_failure(&result, "same output name");
    assert!(
        stderr.contains(&first.display().to_string()),
        "error should name the first input, got {stderr:?}"
    );
    assert!(
        stderr.contains(&second.display().to_string()),
        "error should name the second input, got {stderr:?}"
    );
    assert!(!output.exists(), "no output directory should be created");
}

#[test]
fn one_bad_file_does_not_stop_the_others() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let (_, mosaic, _) = common::synthetic_scene();
    let good = common::write_input(dir.path(), &mosaic, "good.dng");
    let bad = dir.path().join("bad.dng");
    fs::write(&bad, b"not a RAW file").expect("write bad input");
    let output = dir.path().join("out");

    let result = denoise(&[good.as_path(), bad.as_path()], &output, &[]);

    let stderr = assert_failure(&result, "one bad file among two");
    assert!(
        stderr.contains("1 of 2 files failed"),
        "stderr should report the failure count, got {stderr:?}"
    );
    assert!(
        stderr
            .lines()
            .any(|line| line.starts_with(&format!("error: {}:", bad.display()))),
        "stderr should report the bad file, got {stderr:?}"
    );
    let stdout = String::from_utf8_lossy(&result.stdout);
    let good_output = output.join("good.dng");
    let line = format!("{} -> {}\n", good.display(), good_output.display());
    assert!(stdout.contains(&line), "stdout {stdout:?} missing {line:?}");
    assert!(good_output.is_file(), "the good file should be written");
    decoded_mosaic(&good_output);
}

#[test]
fn denoise_bin_denoises_then_bins_and_beats_plain_binning() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let (clean, mosaic, _) = common::synthetic_scene();
    let input = common::write_input(dir.path(), &mosaic, "noisy.dng");
    let clean_two = bin(&clean, BinFactor::Two).expect("clean planes bin");
    let clean_four = bin(&clean, BinFactor::Four).expect("clean planes bin");
    let baseline_two_path = dir.path().join("baseline-two.dng");
    let baseline_four_path = dir.path().join("baseline-four.dng");
    assert_success(&bfd_bin(&input, &baseline_two_path, &[]));
    assert_success(&bfd_bin(&input, &baseline_four_path, &["--factor", "4"]));
    let (_, _, baseline_two) = linear_samples(&baseline_two_path);
    let (_, _, baseline_four) = linear_samples(&baseline_four_path);

    let cases: [(&str, BinFactor, bool, &[&str]); 4] = [
        ("bin", BinFactor::Two, false, &["--bin"]),
        ("bin-4", BinFactor::Four, false, &["--bin", "4"]),
        ("bin-equals-4", BinFactor::Four, false, &["--bin=4"]),
        ("bin-before-input", BinFactor::Two, true, &[]),
    ];
    for (name, factor, before_input, extra) in cases {
        let output = dir.path().join(format!("denoised-{name}.dng"));
        let result = if before_input {
            Command::new(env!("CARGO_BIN_EXE_bfd"))
                .arg("denoise")
                .arg("--bin")
                .arg("-i")
                .arg(&input)
                .arg("-o")
                .arg(&output)
                .output()
                .expect("bfd should run")
        } else {
            denoise(&[input.as_path()], &output, extra)
        };

        assert_success(&result);
        let (width, height, samples) = linear_samples(&output);
        assert_eq!(
            (width, height),
            (
                mosaic.width() / factor.side(),
                mosaic.height() / factor.side()
            ),
            "wrong output size for {name}"
        );
        let (clean_image, baseline) = if factor == BinFactor::Two {
            (&clean_two, baseline_two.as_slice())
        } else {
            (&clean_four, baseline_four.as_slice())
        };
        let baseline_mse = rgb_mse(baseline, clean_image);
        let denoised_mse = rgb_mse(&samples, clean_image);
        assert!(
            denoised_mse * 4.0 <= baseline_mse,
            "{name}: denoised MSE {denoised_mse:.6e} should be at least 4 times lower than plain binning MSE {baseline_mse:.6e}"
        );
    }
}

#[test]
fn denoise_bin_with_zero_strengths_matches_bin() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let (_, scene_mosaic, _) = common::synthetic_scene();
    let small_format =
        MosaicFormat::new(CfaPattern::Rggb, [2047; 4], 16_383, 14).expect("valid small format");
    let small_mosaic =
        Mosaic::new(64, 48, vec![8192; 64 * 48], small_format).expect("valid small mosaic");

    for (name, mosaic) in [("small", &small_mosaic), ("scene", &scene_mosaic)] {
        let input = common::write_input(dir.path(), mosaic, &format!("{name}.dng"));
        let bin_output = dir.path().join(format!("{name}-bin.dng"));
        let denoise_output = dir.path().join(format!("{name}-denoise.dng"));
        assert_success(&bfd_bin(&input, &bin_output, &[]));
        let result = denoise(
            &[input.as_path()],
            &denoise_output,
            &["--luma", "0", "--chroma", "0", "--bin"],
        );
        assert_success(&result);

        let (bin_width, bin_height, bin_samples) = linear_samples(&bin_output);
        let (denoise_width, denoise_height, denoise_samples) = linear_samples(&denoise_output);
        assert_eq!(
            (bin_width, bin_height),
            (denoise_width, denoise_height),
            "size differs for {name}"
        );
        assert_eq!(bin_samples, denoise_samples, "samples differ for {name}");
    }
}

#[test]
fn rejects_invalid_bin_factor_with_exit_code_two() {
    let dir = tempfile::tempdir().expect("create temp dir");
    let (_, mosaic, _) = common::synthetic_scene();
    let input = common::write_input(dir.path(), &mosaic, "noisy.dng");
    let output = dir.path().join("out.dng");

    for args in [&["--bin", "3"][..], &["--bin=3"][..]] {
        let result = denoise(&[input.as_path()], &output, args);

        assert_eq!(
            result.status.code(),
            Some(2),
            "{args:?} should be a usage error: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(
            stderr.contains("expected 2 or 4"),
            "error for {args:?} should explain the valid values, got {stderr:?}"
        );
        assert!(!output.exists(), "no output should be written for {args:?}");
    }
}

#[test]
fn help_lists_denoise_first_and_shows_defaults() {
    let result = Command::new(env!("CARGO_BIN_EXE_bfd"))
        .arg("--help")
        .output()
        .expect("bfd should run");
    assert!(result.status.success(), "bfd --help should succeed");
    let stdout = String::from_utf8_lossy(&result.stdout);
    let denoise_position = stdout
        .find("\n  denoise")
        .unwrap_or_else(|| panic!("help should list denoise: {stdout:?}"));
    let convert_position = stdout
        .find("\n  convert")
        .unwrap_or_else(|| panic!("help should list convert: {stdout:?}"));
    let noise_position = stdout
        .find("\n  noise")
        .unwrap_or_else(|| panic!("help should list noise: {stdout:?}"));
    assert!(
        denoise_position < convert_position && denoise_position < noise_position,
        "denoise should be listed first: {stdout:?}"
    );

    let result = Command::new(env!("CARGO_BIN_EXE_bfd"))
        .args(["denoise", "--help"])
        .output()
        .expect("bfd should run");
    assert!(result.status.success(), "denoise --help should succeed");
    let stdout = String::from_utf8_lossy(&result.stdout);
    let collapsed = stdout.split_whitespace().collect::<Vec<_>>().join(" ");
    for expected in [
        "--input",
        "--output",
        "--luma",
        "--chroma",
        "--algo",
        "--bin",
        "bin the denoised photo: each n-by-n block of photosites becomes one rgb pixel, written as a linear dng [2 when given alone]",
        "[default: 35 with wavelet, 85 with nlbayes]",
        "[default: 50 with wavelet, 100 with nlbayes]",
        "[default: wavelet]",
        "fast: à trous wavelets, a few seconds per photo",
        "slower and stronger: nl-bayes, keeps fine textures better",
    ] {
        assert!(
            collapsed.to_ascii_lowercase().contains(expected),
            "denoise help should contain {expected:?}: {stdout:?}"
        );
    }
    assert!(
        !stdout.contains("provisional"),
        "denoise help should not say provisional: {stdout:?}"
    );
}
