//! Dataset quality tests against burst-mean references.

#![expect(
    clippy::print_stdout,
    reason = "the quality tests print their PSNR and SSIM table"
)]

mod common;

use std::path::{Path, PathBuf};

use bfd_core::{
    BurstAverage, Channel, Denoiser, Mosaic, Planes, Strength, Wavelet, estimate_noise, psnr, ssim,
};
use bfd_io::decode;

/// Mean PSNR and SSIM over the four CFA channel planes.
#[derive(Debug, Clone, Copy)]
struct Score {
    psnr: f64,
    ssim: f64,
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

fn check_series(dataset: &Path, series: &str, limit: Option<usize>) {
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
    let noise_model = estimate.model();

    let noisy_score = score(&noisy, &reference);
    println!(
        "series {series} ({} frames, {} reference frames)",
        selected.len(),
        selected.len() - 1
    );
    println!("{:<22} {:>10} {:>8}", "setting", "PSNR (dB)", "SSIM");
    println!(
        "{:<22} {:>10.2} {:>8.4}",
        "noisy", noisy_score.psnr, noisy_score.ssim
    );

    let default_score = {
        let denoised = Wavelet::default().denoise(&noisy, noise_model);
        let value = score(&denoised, &reference);
        println!(
            "{:<22} {:>10.2} {:>8.4}",
            "luma 35 chroma 50", value.psnr, value.ssim
        );
        value
    };
    for (luma, chroma) in [(25_u8, 50_u8), (75, 90), (100, 100)] {
        let wavelet = Wavelet::new(strength(luma), strength(chroma));
        let denoised = wavelet.denoise(&noisy, noise_model);
        let value = score(&denoised, &reference);
        println!(
            "{:<22} {:>10.2} {:>8.4}",
            format!("luma {luma} chroma {chroma}"),
            value.psnr,
            value.ssim
        );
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
}

fn run_quality(series: &str, limit: Option<usize>) {
    let Some(dataset) = common::dataset() else {
        println!("skipped: BFD_DATASET is not set");
        return;
    };
    check_series(&dataset, series, limit);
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
    // The EOS 70D shifted by 0.7 to 3 pixels partway through this burst, so
    // later frames no longer align with the first; only the first 17 are used.
    run_quality("eos70d/rafales/iso1600", Some(17));
}

#[test]
fn eos70d_iso6400_quality_against_the_burst_mean() {
    // The EOS 70D shifted by 0.7 to 3 pixels partway through this burst, so
    // later frames no longer align with the first; only the first 14 are used.
    run_quality("eos70d/rafales/iso6400", Some(14));
}
