//! Dataset ground-truth tests for the single-image noise estimator.

mod common;

use std::path::{Path, PathBuf};

use bfd_core::{Channel, Mosaic, Planes, ReadNoiseSource, estimate_noise};
use bfd_io::decode;

/// Normalised sample level at or above which a pixel is dropped as clipped.
const CLIP_LEVEL: f64 = 0.98;
/// Equal-width signal bins used by the pair regression.
const BIN_COUNT: usize = 12;
/// Bins with fewer pixels are ignored by the pair regression.
const MIN_BIN_PIXELS: usize = 10_000;

/// `LibRaw` read noise measured per channel in ADU above black, for comparison.
const BIAS_LIBRAW: [(u32, [f64; 4]); 3] = [
    (800, [8.40, 7.39, 7.33, 8.27]),
    (3200, [23.78, 21.24, 21.07, 23.34]),
    (12800, [78.3, 70.92, 70.77, 77.17]),
];

/// `LibRaw` shot-noise gain prototypes per channel, in ADU per ADU above black.
const BURST_LIBRAW_GAIN: [(&str, [f64; 4]); 3] = [
    ("rafales/iso100", [0.594, 0.543, 0.542, 0.598]),
    ("rafales/iso3200", [17.72, 17.10, 17.02, 17.53]),
    ("rafales/iso12800", [45.23, 62.66, 62.53, 45.65]),
];

/// Read noise measured with `LibRaw` on the masked optical-black border, per
/// channel in ADU above black: the ISO 100 burst frames.
///
/// ISO 100, 200 and 6400 come from the same masked border the estimator reads,
/// so these check our reading of that border rather than an independent
/// series; ISO 800, 3200 and 12800 use the bias series in `BIAS_LIBRAW`.
const ISO100_BORDER_READ_NOISE: [f64; 4] = [2.35, 2.05, 2.04, 2.34];
/// Read noise measured with `LibRaw` on the masked optical-black border of the
/// ISO 200 sous-expo frame, per channel in ADU above black.
const ISO200_BORDER_READ_NOISE: [f64; 4] = [4.20, 3.66, 3.64, 4.14];
/// Read noise measured with `LibRaw` on the masked optical-black border of the
/// ISO 6400 sous-expo frame, per channel in ADU above black.
const ISO6400_BORDER_READ_NOISE: [f64; 4] = [43.95, 39.68, 37.20, 41.15];

#[expect(
    clippy::as_conversions,
    clippy::cast_precision_loss,
    reason = "pixel counts fit in f64 with enough precision for image statistics"
)]
fn usize_to_f64(value: usize) -> f64 {
    value as f64
}

#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "bin position is non-negative and clamped to the last bin before conversion"
)]
fn bin_index(position: f64) -> usize {
    position as usize
}

fn decode_frame(path: &Path) -> (Planes, [f64; 4]) {
    let raw =
        decode(path).unwrap_or_else(|error| panic!("cannot decode {}: {error}", path.display()));
    let format = raw.mosaic.format();
    let ranges =
        Channel::ALL.map(|channel| f64::from(format.white_level() - format.black_level(channel)));
    let planes = raw.mosaic.split();
    (planes, ranges)
}

fn first_two(dataset: &Path, series: &str) -> (PathBuf, PathBuf) {
    let first = common::first_raw(dataset, series);
    let second = common::raws(dataset, series)
        .into_iter()
        .find(|path| path != &first)
        .unwrap_or_else(|| panic!("need two RAW files in {}", dataset.join(series).display()));
    (first, second)
}

fn bias_read_noise(dataset: &Path, series: &str) -> [(f64, f64); 4] {
    let files = common::raws(dataset, series);
    assert!(
        files.len() >= 2,
        "need two bias frames in {series}, got {}",
        files.len()
    );
    let (first_planes, first_ranges) = decode_frame(&files[0]);
    let (second_planes, second_ranges) = decode_frame(&files[1]);

    Channel::ALL.map(|channel| {
        let index = channel.index();
        let first_plane = first_planes.get(channel).data();
        let second_plane = second_planes.get(channel).data();
        assert_eq!(
            first_plane.len(),
            second_plane.len(),
            "bias frames differ in size for {series} {channel:?}"
        );
        let first_scale = first_ranges[index];
        let second_scale = second_ranges[index];

        let mut sum_first = 0.0_f64;
        let mut sum_first_sq = 0.0_f64;
        let mut sum_second = 0.0_f64;
        let mut sum_second_sq = 0.0_f64;
        let mut sum_diff = 0.0_f64;
        let mut sum_diff_sq = 0.0_f64;
        for (&raw_first, &raw_second) in first_plane.iter().zip(second_plane) {
            let a = f64::from(raw_first) * first_scale;
            let b = f64::from(raw_second) * second_scale;
            let d = a - b;
            sum_first += a;
            sum_first_sq += a * a;
            sum_second += b;
            sum_second_sq += b * b;
            sum_diff += d;
            sum_diff_sq += d * d;
        }

        let count = usize_to_f64(first_plane.len());
        let mean_first = sum_first / count;
        let mean_second = sum_second / count;
        let mean_diff = sum_diff / count;
        let first_std = (sum_first_sq / count - mean_first * mean_first)
            .max(0.0)
            .sqrt();
        let second_std = (sum_second_sq / count - mean_second * mean_second)
            .max(0.0)
            .sqrt();
        let difference_std = (sum_diff_sq / count - mean_diff * mean_diff)
            .max(0.0)
            .sqrt()
            / std::f64::consts::SQRT_2;
        (first_std.midpoint(second_std), difference_std)
    })
}

fn pair_gain(first: &Path, second: &Path) -> [(f64, f64); 4] {
    let (first_planes, first_ranges) = decode_frame(first);
    let (second_planes, second_ranges) = decode_frame(second);

    Channel::ALL.map(|channel| {
        let index = channel.index();
        let first_plane = first_planes.get(channel).data();
        let second_plane = second_planes.get(channel).data();
        assert_eq!(
            first_plane.len(),
            second_plane.len(),
            "pair frames differ in size for {channel:?}"
        );
        pair_channel(
            first_plane,
            second_plane,
            first_ranges[index],
            second_ranges[index],
            channel,
        )
    })
}

fn midpoint_quantiles(
    first_plane: &[f32],
    second_plane: &[f32],
    first_scale: f64,
    second_scale: f64,
    channel: Channel,
) -> (f64, f64) {
    // Copy the unclipped midpoints for quantile selection without touching the
    // planes, then reuse the planes for the binned pass.
    let mut midpoints = Vec::new();
    for (&raw_first, &raw_second) in first_plane.iter().zip(second_plane) {
        let first_norm = f64::from(raw_first);
        let second_norm = f64::from(raw_second);
        if first_norm >= CLIP_LEVEL || second_norm >= CLIP_LEVEL {
            continue;
        }
        let a = first_norm * first_scale;
        let b = second_norm * second_scale;
        midpoints.push(a.midpoint(b));
    }
    let count = midpoints.len();
    assert!(
        count >= 2,
        "pair {channel:?} has too few unclipped pixels: {count}"
    );
    let low_index = count / 100;
    let high_index = (count * 99 / 100).min(count - 1);
    let high = *midpoints
        .select_nth_unstable_by(high_index, f64::total_cmp)
        .1;
    let low = *midpoints
        .select_nth_unstable_by(low_index, f64::total_cmp)
        .1;
    assert!(
        high > low,
        "pair {channel:?} has an empty 1..99% range: {low}..{high}"
    );
    (low, high)
}

fn pair_channel(
    first_plane: &[f32],
    second_plane: &[f32],
    first_scale: f64,
    second_scale: f64,
    channel: Channel,
) -> (f64, f64) {
    let (low, high) = midpoint_quantiles(
        first_plane,
        second_plane,
        first_scale,
        second_scale,
        channel,
    );
    let bin_width = (high - low) / usize_to_f64(BIN_COUNT);
    let last_bin = usize_to_f64(BIN_COUNT - 1);
    let mut counts = [0_usize; BIN_COUNT];
    let mut sum_signals = [0.0_f64; BIN_COUNT];
    let mut sum_diffs = [0.0_f64; BIN_COUNT];
    let mut sum_diff_sq = [0.0_f64; BIN_COUNT];
    for (&raw_first, &raw_second) in first_plane.iter().zip(second_plane) {
        let first_norm = f64::from(raw_first);
        let second_norm = f64::from(raw_second);
        if first_norm >= CLIP_LEVEL || second_norm >= CLIP_LEVEL {
            continue;
        }
        let a = first_norm * first_scale;
        let b = second_norm * second_scale;
        let signal = a.midpoint(b);
        if signal < low || signal > high {
            continue;
        }
        let position = (signal - low) / bin_width;
        let bin = if position >= last_bin {
            BIN_COUNT - 1
        } else {
            bin_index(position)
        };
        let difference = a - b;
        counts[bin] += 1;
        sum_signals[bin] += signal;
        sum_diffs[bin] += difference;
        sum_diff_sq[bin] += difference * difference;
    }

    let mut points = Vec::with_capacity(BIN_COUNT);
    for (((&bin_count, &sum_signal), &sum_diff), &sum_diff_sq) in counts
        .iter()
        .zip(&sum_signals)
        .zip(&sum_diffs)
        .zip(&sum_diff_sq)
    {
        if bin_count < MIN_BIN_PIXELS {
            continue;
        }
        let bin_count_f = usize_to_f64(bin_count);
        let mean_signal = sum_signal / bin_count_f;
        let mean_diff = sum_diff / bin_count_f;
        let diff_variance = (sum_diff_sq / bin_count_f - mean_diff * mean_diff).max(0.0);
        points.push((mean_signal, diff_variance / 2.0));
    }
    assert!(
        points.len() >= 2,
        "pair {channel:?} has only {} usable bins",
        points.len()
    );
    let point_count = usize_to_f64(points.len());
    let mean_signal = points.iter().map(|(x, _)| *x).sum::<f64>() / point_count;
    let mean_variance = points.iter().map(|(_, y)| *y).sum::<f64>() / point_count;
    let sxx = points
        .iter()
        .map(|(x, _)| {
            let deviation = x - mean_signal;
            deviation * deviation
        })
        .sum::<f64>();
    let sxy = points
        .iter()
        .map(|(x, y)| (x - mean_signal) * (y - mean_variance))
        .sum::<f64>();
    assert!(sxx > 0.0, "pair {channel:?} bin signals have no spread");
    let gain = sxy / sxx;
    let read_variance = mean_variance - gain * mean_signal;
    (gain, read_variance.max(0.0).sqrt())
}

#[test]
fn bias_read_noise_matches_independent_measurement() {
    let Some(dataset) = common::dataset() else {
        println!("skipped: BFD_DATASET is not set");
        return;
    };
    for (iso, expected) in BIAS_LIBRAW {
        let series = format!("bias/iso{iso}");
        let measured = bias_read_noise(&dataset, &series);
        for channel in Channel::ALL {
            let index = channel.index();
            let (frame_std, difference_std) = measured[index];
            let target = expected[index];
            let relative = (difference_std - target).abs() / target;
            println!(
                "bias iso{iso} {channel:?}: frame_std={frame_std:.3} difference_std={difference_std:.3} (LibRaw {target:.3}, error {relative:.4})"
            );
            assert!(
                relative <= 0.05,
                "bias iso{iso} {channel:?} difference std {difference_std:.3} differs from LibRaw {target:.3} by {relative:.4}"
            );
            assert!(
                frame_std >= difference_std * 0.95,
                "bias iso{iso} {channel:?} frame std {frame_std:.3} is below difference std {difference_std:.3} * 0.95"
            );
        }
    }
}

#[test]
fn burst_pairs_give_the_shot_noise_gain() {
    let Some(dataset) = common::dataset() else {
        println!("skipped: BFD_DATASET is not set");
        return;
    };
    for (series, expected) in BURST_LIBRAW_GAIN {
        let (first, second) = first_two(&dataset, series);
        let measured = pair_gain(&first, &second);
        for channel in Channel::ALL {
            let index = channel.index();
            let (gain, read_noise) = measured[index];
            let target = expected[index];
            let relative = (gain - target).abs() / target;
            println!(
                "pair {series} {channel:?}: gain={gain:.4} (LibRaw {target:.4}, error {relative:.4}), read_noise={read_noise:.3}"
            );
            assert!(
                relative <= 0.10,
                "{series} {channel:?} gain {gain:.4} differs from LibRaw {target:.4} by {relative:.4}"
            );
        }
    }
}

struct Case {
    path: PathBuf,
    iso: u32,
    gains: [f64; 4],
    reads: [f64; 4],
}

fn noise_cases(dataset: &Path) -> Vec<Case> {
    let (first_100, second_100) = first_two(dataset, "rafales/iso100");
    let quiet_gain = pair_gain(&first_100, &second_100).map(|(gain, _)| gain);
    let (first_3200, second_3200) = first_two(dataset, "rafales/iso3200");
    let midrange_gain = pair_gain(&first_3200, &second_3200).map(|(gain, _)| gain);
    let (first_12800, second_12800) = first_two(dataset, "rafales/iso12800");
    let toprange_gain = pair_gain(&first_12800, &second_12800).map(|(gain, _)| gain);

    let low_800 = dataset.join("sous-expo/024A0178.CR3");
    let low_800_b = dataset.join("sous-expo/024A0179.CR3");
    let low_6400 = dataset.join("sous-expo/024A0180.CR3");
    let low_200 = dataset.join("sous-expo/024A0181.CR3");
    let shadow_gain = pair_gain(&low_800, &low_800_b).map(|(gain, _)| gain);

    // Gain scales with ISO, so the unmeasured ISO 200 and 6400 gains are twice
    // the ISO 100 and 3200 burst gains.
    let doubled_quiet = quiet_gain.map(|gain| 2.0 * gain);
    let doubled_midrange = midrange_gain.map(|gain| 2.0 * gain);

    let bias800 = bias_read_noise(dataset, "bias/iso800").map(|(_, difference)| difference);
    let bias3200 = bias_read_noise(dataset, "bias/iso3200").map(|(_, difference)| difference);
    let bias12800 = bias_read_noise(dataset, "bias/iso12800").map(|(_, difference)| difference);

    vec![
        Case {
            path: first_100,
            iso: 100,
            gains: quiet_gain,
            reads: ISO100_BORDER_READ_NOISE,
        },
        Case {
            path: first_3200,
            iso: 3200,
            gains: midrange_gain,
            reads: bias3200,
        },
        Case {
            path: first_12800,
            iso: 12800,
            gains: toprange_gain,
            reads: bias12800,
        },
        Case {
            path: low_800,
            iso: 800,
            gains: shadow_gain,
            reads: bias800,
        },
        Case {
            path: low_800_b,
            iso: 800,
            gains: shadow_gain,
            reads: bias800,
        },
        Case {
            path: low_6400,
            iso: 6400,
            gains: doubled_midrange,
            reads: ISO6400_BORDER_READ_NOISE,
        },
        Case {
            path: low_200,
            iso: 200,
            gains: doubled_quiet,
            reads: ISO200_BORDER_READ_NOISE,
        },
    ]
}

#[test]
fn cr2_read_noise_comes_from_the_masked_border() {
    let Some(dataset) = common::dataset() else {
        println!("skipped: BFD_DATASET is not set");
        return;
    };
    for iso in [100_u32, 1600, 6400] {
        let series = format!("eos70d/rafales/iso{iso}");
        let (first, second) = first_two(&dataset, &series);
        let gain = pair_gain(&first, &second).map(|(gain, _)| gain);
        let bias_series = format!("eos70d/bias/iso{iso}");
        let bias = bias_read_noise(&dataset, &bias_series).map(|(_, difference)| difference);

        let raw = decode(&first)
            .unwrap_or_else(|error| panic!("cannot decode {}: {error}", first.display()));
        let format = *raw.mosaic.format();
        let dark = raw.masked.as_ref().map(Mosaic::split);
        assert!(
            dark.is_some(),
            "CR2 {} should have dark planes",
            first.display()
        );
        let estimate = estimate_noise(&raw.mosaic.split(), dark.as_ref()).unwrap_or_else(|error| {
            panic!("noise estimate failed for {}: {error}", first.display())
        });
        assert_eq!(
            estimate.read_noise_source(),
            ReadNoiseSource::DarkPixels,
            "CR2 iso{iso} read noise should come from the masked border"
        );
        let model = estimate.model().to_adu(&format);
        for channel in Channel::ALL {
            let index = channel.index();
            let estimated = model[index];
            let gain_ratio = estimated.gain / gain[index];
            let read_ratio = estimated.read_noise / bias[index];
            println!(
                "CR2 iso{iso} {channel:?}: read={:.3} bias_pair={:.3} gain={:.4} pair_gain={:.4}",
                estimated.read_noise, bias[index], estimated.gain, gain[index]
            );
            assert!(
                (1.0 / 3.0..=3.0).contains(&gain_ratio),
                "CR2 iso{iso} {channel:?} gain {:.4} vs pair {:.4} (ratio {gain_ratio:.3})",
                estimated.gain,
                gain[index]
            );
            assert!(
                (0.75..=1.25).contains(&read_ratio),
                "CR2 iso{iso} {channel:?} read noise {:.3} vs bias pair {:.3} (ratio {read_ratio:.3})",
                estimated.read_noise,
                bias[index]
            );
        }
    }
}

#[test]
fn single_photo_estimate_has_the_measured_order_of_magnitude() {
    let Some(dataset) = common::dataset() else {
        println!("skipped: BFD_DATASET is not set");
        return;
    };
    let cases = noise_cases(&dataset);
    let mut failures = Vec::new();
    for case in &cases {
        let raw = decode(&case.path)
            .unwrap_or_else(|error| panic!("cannot decode {}: {error}", case.path.display()));
        let format = *raw.mosaic.format();
        let dark = raw.masked.as_ref().map(Mosaic::split);
        let estimate = estimate_noise(&raw.mosaic.split(), dark.as_ref()).unwrap_or_else(|error| {
            panic!("noise estimate failed for {}: {error}", case.path.display())
        });
        let model = estimate.model().to_adu(&format);
        let file = case
            .path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_else(|| panic!("non-UTF-8 file name {}", case.path.display()));
        for channel in Channel::ALL {
            let index = channel.index();
            let estimated = model[index];
            let true_gain = case.gains[index];
            let true_read = case.reads[index];
            let gain_ratio = estimated.gain / true_gain;
            let read_ratio = estimated.read_noise / true_read;
            let range = f64::from(format.white_level() - format.black_level(channel));
            let (low, high) = estimate.signal_range(channel);
            let signal_low = low * range;
            let signal_high = high * range;
            let levels = estimate.levels(channel);
            println!(
                "file={file} iso={} channel={channel:?} source={:?} est_gain={:.4} true_gain={true_gain:.4} gain_ratio={gain_ratio:.3} est_read={:.3} true_read={true_read:.3} read_ratio={read_ratio:.3} signal_adu=({signal_low:.1}, {signal_high:.1}) levels={levels}",
                case.iso,
                estimate.read_noise_source(),
                estimated.gain,
                estimated.read_noise
            );
            if !(1.0 / 3.0..=3.0).contains(&gain_ratio) {
                failures.push(format!(
                    "{file} iso={} {channel:?}: gain ratio {gain_ratio:.3} (estimated {:.4}, true {true_gain:.4})",
                    case.iso, estimated.gain
                ));
            }
            if !(1.0 / 3.0..=3.0).contains(&read_ratio) {
                failures.push(format!(
                    "{file} iso={} {channel:?}: read ratio {read_ratio:.3} (estimated {:.3}, true {true_read:.3})",
                    case.iso, estimated.read_noise
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "ratios outside [1/3, 3]:\n{}",
        failures.join("\n")
    );
}
