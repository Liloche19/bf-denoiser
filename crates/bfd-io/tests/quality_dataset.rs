//! Dataset quality tests against burst-mean references.

#![expect(
    clippy::print_stdout,
    reason = "the quality tests print their PSNR and SSIM table"
)]

mod common;

use std::path::{Path, PathBuf};

use bfd_core::{
    BinFactor, BurstAverage, Channel, Denoiser, Mosaic, NlBayes, NoiseModel, Plane, Planes,
    RgbImage, Strength, Wavelet, bin, estimate_noise, psnr, ssim,
};
use bfd_io::decode;

const CROP: usize = 512;

// The EOS 70D shifted by 0.7 to 3 pixels partway through these bursts, so
// later frames no longer align with the first.
const EOS70D_ISO1600_FRAMES: usize = 17;
const EOS70D_ISO6400_FRAMES: usize = 14;

/// Mean PSNR and SSIM over the four CFA channel planes.
#[derive(Debug, Clone, Copy)]
struct Score {
    psnr: f64,
    ssim: f64,
}

struct LoadedSeries {
    noisy: Planes,
    reference: Planes,
    noise_model: NoiseModel,
    frames: usize,
}

fn strength(percent: u8) -> Strength {
    Strength::new(percent).expect("test strength is in 0..=100")
}

fn score(candidate: &Planes, reference: &Planes) -> Score {
    let mut psnr_total = 0.0_f64;
    let mut ssim_total = 0.0_f64;
    for channel in Channel::ALL {
        let candidate_plane = candidate.get(channel);
        let reference_plane = reference.get(channel);
        psnr_total += psnr(reference_plane, candidate_plane, 1.0).expect("planes have equal size");
        ssim_total += ssim(reference_plane, candidate_plane, 1.0)
            .expect("planes have equal size and are at least 8x8");
    }
    let count = f64::from(u32::try_from(Channel::ALL.len()).expect("channel count fits in u32"));
    Score {
        psnr: psnr_total / count,
        ssim: ssim_total / count,
    }
}

fn average_frames(paths: &[PathBuf]) -> Planes {
    let mut burst = BurstAverage::new();
    for path in paths {
        let raw = decode(path)
            .unwrap_or_else(|error| panic!("cannot decode {}: {error}", path.display()));
        burst
            .add(&raw.mosaic)
            .unwrap_or_else(|error| panic!("cannot average {}: {error}", path.display()));
    }
    burst
        .finish()
        .expect("reference burst has at least one frame")
}

fn load_series(dataset: &Path, series: &str, limit: Option<usize>) -> LoadedSeries {
    let noisy_path = common::first_raw(dataset, series);
    let files = common::raws(dataset, series);
    let frame_count = limit.unwrap_or(files.len());
    let selected = &files[..frame_count];
    assert!(
        selected.first() == Some(&noisy_path),
        "first frame of {series} should match first_raw"
    );
    let reference = average_frames(&selected[1..]);

    let raw = decode(&noisy_path)
        .unwrap_or_else(|error| panic!("cannot decode {}: {error}", noisy_path.display()));
    let noisy = raw.mosaic.split();
    let dark = raw.masked.as_ref().map(Mosaic::split);
    let estimate = estimate_noise(&noisy, dark.as_ref()).unwrap_or_else(|error| {
        panic!("cannot estimate noise of {}: {error}", noisy_path.display())
    });
    LoadedSeries {
        noisy,
        reference,
        noise_model: *estimate.model(),
        frames: selected.len(),
    }
}

fn crop_centred(planes: &Planes, size: usize) -> Planes {
    let width = planes.width();
    let height = planes.height();
    assert!(
        width >= size && height >= size,
        "planes {width}x{height} are smaller than the {size}x{size} crop"
    );
    let x0 = (width - size) / 2;
    let y0 = (height - size) / 2;
    let cropped = std::array::from_fn(|index| {
        let source = planes.get(Channel::ALL[index]);
        let mut data = Vec::with_capacity(size * size);
        for row in source.data().chunks_exact(width).skip(y0).take(size) {
            data.extend_from_slice(&row[x0..x0 + size]);
        }
        Plane::new(size, size, data).expect("cropped plane matches its dimensions")
    });
    Planes::new(cropped).expect("cropped planes have equal sizes")
}

fn print_table_header() {
    println!("{:<26} {:>10} {:>8}", "setting", "PSNR (dB)", "SSIM");
}

fn print_score(label: &str, value: Score) {
    println!("{:<26} {:>10.2} {:>8.4}", label, value.psnr, value.ssim);
}

fn check_series(dataset: &Path, series: &str, limit: Option<usize>) {
    let LoadedSeries {
        noisy,
        reference,
        noise_model,
        frames,
    } = load_series(dataset, series, limit);

    let noisy_score = score(&noisy, &reference);
    println!(
        "series {series} ({frames} frames, {} reference frames)",
        frames - 1
    );
    print_table_header();
    print_score("noisy", noisy_score);

    let default_score = {
        let denoised = Wavelet::default().denoise(&noisy, &noise_model);
        let value = score(&denoised, &reference);
        print_score("luma 35 chroma 50", value);
        value
    };
    for (luma, chroma) in [(25_u8, 50_u8), (75, 90), (100, 100)] {
        let wavelet = Wavelet::new(strength(luma), strength(chroma));
        let denoised = wavelet.denoise(&noisy, &noise_model);
        let value = score(&denoised, &reference);
        print_score(&format!("luma {luma} chroma {chroma}"), value);
    }

    let gain = default_score.psnr - noisy_score.psnr;
    assert!(
        gain >= 6.0,
        "{series}: default gains {gain:.2} dB of PSNR, expected at least 6 dB"
    );
    assert!(
        default_score.ssim > noisy_score.ssim,
        "{series}: default SSIM {:.4} should improve on noisy SSIM {:.4}",
        default_score.ssim,
        noisy_score.ssim
    );

    // The crop keeps the suite reasonably fast; the noise model still comes
    // from the whole frame.
    let noisy_crop = crop_centred(&noisy, CROP);
    let reference_crop = crop_centred(&reference, CROP);
    let noisy_crop_score = score(&noisy_crop, &reference_crop);
    let wavelet_default = Wavelet::default().denoise(&noisy_crop, &noise_model);
    let wavelet_crop_score = score(&wavelet_default, &reference_crop);
    let nl_bayes_default = NlBayes::default().denoise(&noisy_crop, &noise_model);
    let nl_bayes_crop_score = score(&nl_bayes_default, &reference_crop);

    println!();
    println!("{CROP}x{CROP} crop");
    print_table_header();
    print_score("noisy", noisy_crop_score);
    print_score("wavelet default", wavelet_crop_score);
    print_score("nlbayes default", nl_bayes_crop_score);

    let gain = nl_bayes_crop_score.psnr - wavelet_crop_score.psnr;
    assert!(
        gain >= 0.5,
        "{series}: NL-Bayes gains {gain:.2} dB of PSNR over wavelet, expected at least 0.5 dB"
    );
    assert!(
        nl_bayes_crop_score.ssim > wavelet_crop_score.ssim,
        "{series}: NL-Bayes SSIM {:.4} should exceed wavelet SSIM {:.4}",
        nl_bayes_crop_score.ssim,
        wavelet_crop_score.ssim
    );
}

fn run_quality(series: &str, limit: Option<usize>) {
    let Some(dataset) = common::dataset() else {
        println!("skipped: BFD_DATASET is not set");
        return;
    };
    check_series(&dataset, series, limit);
}

fn run_nl_bayes_full_frame(series: &str, limit: Option<usize>) {
    let Some(dataset) = common::dataset() else {
        println!("skipped: BFD_DATASET is not set");
        return;
    };
    let LoadedSeries {
        noisy,
        reference,
        noise_model,
        frames,
    } = load_series(&dataset, series, limit);
    println!(
        "series {series} full frame ({frames} frames, {} reference frames)",
        frames - 1
    );
    print_table_header();
    print_score("noisy", score(&noisy, &reference));
    for (luma, chroma) in [(35_u8, 50_u8), (75, 90)] {
        let wavelet = Wavelet::new(strength(luma), strength(chroma));
        let denoised = wavelet.denoise(&noisy, &noise_model);
        print_score(
            &format!("wavelet {luma}/{chroma}"),
            score(&denoised, &reference),
        );
    }
    for (luma, chroma) in [(40_u8, 100_u8), (70, 100), (85, 100), (100, 100)] {
        let nl_bayes = NlBayes::new(strength(luma), strength(chroma));
        let denoised = nl_bayes.denoise(&noisy, &noise_model);
        let label = if luma == NlBayes::DEFAULT_LUMA.percent()
            && chroma == NlBayes::DEFAULT_CHROMA.percent()
        {
            format!("nlbayes {luma}/{chroma} (default)")
        } else {
            format!("nlbayes {luma}/{chroma}")
        };
        print_score(&label, score(&denoised, &reference));
    }
}

const CLIP_MASK: f32 = 0.9;
const DARK_MASK: f32 = 0.002;
const MIN_DARK_PIXELS: usize = 1000;
const NOISE_UNIT: f64 = 1e4;
const COLOR_NAMES: [&str; 3] = ["R", "G", "B"];
// The theory assumes independent photosites. In the R7's ISO 12800 files each
// red or blue photosite is correlated with its three nearest same-color
// neighbors (0.05 to 0.07 each), so N=4 gives sqrt(1 + 0.19) / 2 = 0.545, not 0.5.
const N4_TOLERANCE: f64 = 0.12;

trait ChannelPairs {
    fn pairs<'a>(
        &'a self,
        other: &'a Self,
        channel: usize,
    ) -> impl Iterator<Item = (f32, f32)> + 'a;
}

impl ChannelPairs for Planes {
    fn pairs<'a>(
        &'a self,
        other: &'a Self,
        channel: usize,
    ) -> impl Iterator<Item = (f32, f32)> + 'a {
        let channel = Channel::ALL[channel];
        self.get(channel)
            .data()
            .iter()
            .zip(other.get(channel).data())
            .map(|(&candidate, &reference)| (candidate, reference))
    }
}

impl ChannelPairs for RgbImage {
    fn pairs<'a>(
        &'a self,
        other: &'a Self,
        channel: usize,
    ) -> impl Iterator<Item = (f32, f32)> + 'a {
        self.pixels()
            .iter()
            .zip(other.pixels())
            .map(move |(candidate, reference)| (candidate[channel], reference[channel]))
    }
}

/// Standard deviation of candidate minus reference per channel, in f64,
/// over samples below the clipping mask in both images.
fn channel_noise<const C: usize, I: ChannelPairs>(candidate: &I, reference: &I) -> [f64; C] {
    std::array::from_fn(|channel| {
        let mut count = 0_usize;
        let mut sum = 0.0_f64;
        let mut sum_sq = 0.0_f64;
        for (candidate, reference) in candidate.pairs(reference, channel) {
            if candidate < CLIP_MASK && reference < CLIP_MASK {
                let difference = f64::from(candidate) - f64::from(reference);
                count += 1;
                sum += difference;
                sum_sq += difference * difference;
            }
        }
        let count = f64::from(u32::try_from(count).expect("masked pixel count fits in u32"));
        let mean = sum / count;
        (sum_sq / count - mean * mean).max(0.0).sqrt()
    })
}

struct FactorNoise {
    factor: BinFactor,
    noise: [f64; 3],
    denoised_noise: [f64; 3],
    dark_count: [usize; 3],
    dark_before: [Option<f64>; 3],
    dark_after: [Option<f64>; 3],
}

struct SeriesNoise {
    unbinned: [f64; 4],
    denoised_unbinned: [f64; 4],
    factors: [FactorNoise; 2],
}

fn print_binning_noise(series: &str, frames: usize, result: &SeriesNoise) {
    let green = |p: &[f64; 4]| f64::midpoint(p[1] * p[1], p[2] * p[2]).sqrt();
    let original = [
        result.unbinned[0],
        green(&result.unbinned),
        result.unbinned[3],
    ];
    let denoised = [
        result.denoised_unbinned[0],
        green(&result.denoised_unbinned),
        result.denoised_unbinned[3],
    ];
    println!(
        "series {series} ({frames} frames, {} reference frames)",
        frames - 1
    );
    println!(
        "{:<28} {:>10} {:>10} {:>10} {:>10} {:>10}",
        "noise / bias (1e-4 FS)", "R", "G1", "G2", "G", "B"
    );
    let row = |label: &str, cells: [String; 5]| {
        println!(
            "{label:<28} {:>10} {:>10} {:>10} {:>10} {:>10}",
            cells[0], cells[1], cells[2], cells[3], cells[4]
        );
    };
    let row_planes = |label: &str, planes: &[f64; 4]| {
        let cells = [planes[0], planes[1], planes[2], green(planes), planes[3]]
            .map(|v| format!("{:.2}", v * NOISE_UNIT));
        row(label, cells);
    };
    let row_rgb = |label: &str, cells: [String; 3]| {
        let [r, g, b] = cells;
        row(label, [r, "-".to_owned(), "-".to_owned(), g, b]);
    };
    let noise_row = |label: &str, noise: &[f64; 3]| {
        row_rgb(label, noise.map(|v| format!("{:.2}", v * NOISE_UNIT)));
    };
    let ratio_row = |label: &str, noise: &[f64; 3], divisor: &[f64; 3]| {
        row_rgb(
            label,
            std::array::from_fn(|c| format!("{:.4}", noise[c] / divisor[c])),
        );
    };
    row_planes("unbinned", &result.unbinned);
    for factor in &result.factors {
        let side = factor.factor.side();
        noise_row(&format!("bin N={side}"), &factor.noise);
        ratio_row(
            &format!("  ratio N={side} / unbinned"),
            &factor.noise,
            &original,
        );
    }
    row_planes("denoised unbinned", &result.denoised_unbinned);
    for factor in &result.factors {
        let side = factor.factor.side();
        noise_row(&format!("denoise+bin N={side}"), &factor.denoised_noise);
        ratio_row(
            &format!("  ratio N={side} / original"),
            &factor.denoised_noise,
            &original,
        );
        ratio_row(
            &format!("  ratio N={side} / denoised"),
            &factor.denoised_noise,
            &denoised,
        );
    }
    let count_row = |label: &str, counts: [usize; 3]| {
        row_rgb(
            label,
            counts.map(|count| {
                if count >= MIN_DARK_PIXELS {
                    count.to_string()
                } else {
                    "n/a".to_owned()
                }
            }),
        );
    };
    let bias_row = |label: &str, values: [Option<f64>; 3]| {
        row_rgb(
            label,
            values.map(|value| {
                value.map_or_else(|| "n/a".to_owned(), |v| format!("{:.2}", v * NOISE_UNIT))
            }),
        );
    };
    for factor in &result.factors {
        let side = factor.factor.side();
        count_row(&format!("dark n N={side}"), factor.dark_count);
        bias_row(&format!("bias before N={side}"), factor.dark_before);
        bias_row(
            &format!("bias after 16-bit max(0) N={side}"),
            factor.dark_after,
        );
    }
}

fn run_binning_noise(series: &str, limit: Option<usize>) {
    let Some(dataset) = common::dataset() else {
        println!("skipped: BFD_DATASET is not set");
        return;
    };
    let LoadedSeries {
        noisy,
        reference,
        noise_model,
        frames,
    } = load_series(&dataset, series, limit);
    let unbinned: [f64; 4] = channel_noise(&noisy, &reference);
    let denoised = Wavelet::default().denoise(&noisy, &noise_model);
    let denoised_unbinned: [f64; 4] = channel_noise(&denoised, &reference);
    let dng_scaled = |value: f32| -> f64 {
        let max = f32::from(u16::MAX);
        let value = if value.is_nan() { 0.0 } else { value };
        f64::from((value * max).round().clamp(0.0, max)) / f64::from(u16::MAX)
    };
    let factors = [BinFactor::Two, BinFactor::Four].map(|factor| {
        let side = factor.side();
        let binned = bin(&noisy, factor)
            .unwrap_or_else(|error| panic!("cannot bin {series} at N={side}: {error}"));
        let binned_reference = bin(&reference, factor).unwrap_or_else(|error| {
            panic!("cannot bin reference of {series} at N={side}: {error}")
        });
        let noise: [f64; 3] = channel_noise(&binned, &binned_reference);
        let denoised_binned = bin(&denoised, factor)
            .unwrap_or_else(|error| panic!("cannot bin denoised {series} at N={side}: {error}"));
        let denoised_noise: [f64; 3] = channel_noise(&denoised_binned, &binned_reference);
        let dark: [(usize, Option<f64>, Option<f64>); 3] = std::array::from_fn(|channel| {
            let mut count = 0_usize;
            let mut sum_before = 0.0_f64;
            let mut sum_after = 0.0_f64;
            for (candidate, reference) in binned.pairs(&binned_reference, channel) {
                if reference < DARK_MASK {
                    let reference = f64::from(reference);
                    count += 1;
                    sum_before += f64::from(candidate) - reference;
                    sum_after += dng_scaled(candidate) - reference;
                }
            }
            if count >= MIN_DARK_PIXELS {
                let count_f =
                    f64::from(u32::try_from(count).expect("dark pixel count fits in u32"));
                (count, Some(sum_before / count_f), Some(sum_after / count_f))
            } else {
                (count, None, None)
            }
        });
        FactorNoise {
            factor,
            noise,
            denoised_noise,
            dark_count: dark.map(|entry| entry.0),
            dark_before: dark.map(|entry| entry.1),
            dark_after: dark.map(|entry| entry.2),
        }
    });
    let result = SeriesNoise {
        unbinned,
        denoised_unbinned,
        factors,
    };
    print_binning_noise(series, frames, &result);

    let green =
        |planes: &[f64; 4]| f64::midpoint(planes[1] * planes[1], planes[2] * planes[2]).sqrt();
    let original = [unbinned[0], green(&unbinned), unbinned[3]];
    for factor in &result.factors {
        let side = factor.factor.side();
        let theory = if side == 2 {
            [1.0_f64, 1.0 / 2.0_f64.sqrt(), 1.0]
        } else {
            [0.5_f64, 0.5 / 2.0_f64.sqrt(), 0.5]
        };
        for (channel, name) in COLOR_NAMES.iter().enumerate() {
            let ratio = factor.noise[channel] / original[channel];
            let expected = theory[channel];
            let tolerance = if side == 2 && *name != "G" {
                1e-6
            } else if side == 2 {
                0.05 * expected
            } else {
                N4_TOLERANCE * expected
            };
            assert!(
                (ratio - expected).abs() <= tolerance,
                "{series} {name} N={side}: noise ratio {ratio:.8}, theory {expected:.8}"
            );
        }
        for (name, (&denoised_noise, &plain_noise)) in COLOR_NAMES
            .iter()
            .zip(factor.denoised_noise.iter().zip(&factor.noise))
        {
            assert!(
                denoised_noise < plain_noise,
                "{series} {name} N={side}: denoise+bin noise {denoised_noise:.8} \
                 should be less than bin alone {plain_noise:.8}"
            );
        }
    }
}

#[test]
fn rafales_iso3200_binning_noise() {
    run_binning_noise("rafales/iso3200", None);
}

#[test]
fn rafales_iso12800_binning_noise() {
    run_binning_noise("rafales/iso12800", None);
}

#[test]
fn eos70d_iso6400_binning_noise() {
    run_binning_noise("eos70d/rafales/iso6400", Some(EOS70D_ISO6400_FRAMES));
}

#[test]
fn rafales_iso3200_quality_against_the_burst_mean() {
    run_quality("rafales/iso3200", None);
}

#[test]
fn rafales_iso12800_quality_against_the_burst_mean() {
    run_quality("rafales/iso12800", None);
}

#[test]
fn eos70d_iso1600_quality_against_the_burst_mean() {
    run_quality("eos70d/rafales/iso1600", Some(EOS70D_ISO1600_FRAMES));
}

#[test]
fn eos70d_iso6400_quality_against_the_burst_mean() {
    run_quality("eos70d/rafales/iso6400", Some(EOS70D_ISO6400_FRAMES));
}

#[test]
#[ignore = "prints the full-frame NL-Bayes strength table; run with --ignored in release"]
fn rafales_iso3200_full_frame_nl_bayes_strengths() {
    run_nl_bayes_full_frame("rafales/iso3200", None);
}

#[test]
#[ignore = "prints the full-frame NL-Bayes strength table; run with --ignored in release"]
fn rafales_iso12800_full_frame_nl_bayes_strengths() {
    run_nl_bayes_full_frame("rafales/iso12800", None);
}

#[test]
#[ignore = "prints the full-frame NL-Bayes strength table; run with --ignored in release"]
fn eos70d_iso1600_full_frame_nl_bayes_strengths() {
    run_nl_bayes_full_frame("eos70d/rafales/iso1600", Some(EOS70D_ISO1600_FRAMES));
}

#[test]
#[ignore = "prints the full-frame NL-Bayes strength table; run with --ignored in release"]
fn eos70d_iso6400_full_frame_nl_bayes_strengths() {
    run_nl_bayes_full_frame("eos70d/rafales/iso6400", Some(EOS70D_ISO6400_FRAMES));
}
