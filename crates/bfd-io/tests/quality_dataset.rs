//! Dataset quality tests against burst-mean references.

#![expect(
    clippy::print_stdout,
    reason = "the quality tests print their PSNR and SSIM table"
)]

mod common;

use std::path::{Path, PathBuf};

use bfd_core::{
    BurstAverage, Channel, Denoiser, Mosaic, NlBayes, NoiseModel, Plane, Planes, Strength, Wavelet,
    estimate_noise, psnr, ssim,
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
