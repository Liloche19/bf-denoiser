//! Public behavior tests for the NL-Bayes denoiser.

mod common;

use std::sync::OnceLock;

use bfd_core::{Channel, Denoiser, NlBayes, Plane, Planes, Wavelet, psnr, ssim};
use proptest::collection::vec as vec_strategy;
use proptest::proptest;

use common::{
    add_noise, check_clipped_pixels_pass_through, check_flat_noiseless_image_is_unchanged,
    check_signal_level_is_unbiased, check_stronger_settings_remove_more_noise,
    check_thin_neutral_lines_keep_their_colour, check_tiny_planes,
    check_zero_luma_only_changes_colour, check_zero_strength_identity, model, scene_planes,
    star_mean_peak_height, strength,
};

struct SceneFixture {
    clean: Planes,
    nl_bayes_default: Planes,
    wavelet_default: Planes,
    nl_bayes_full: Planes,
    wavelet_full: Planes,
}

fn scene_fixture() -> &'static SceneFixture {
    static FIXTURE: OnceLock<SceneFixture> = OnceLock::new();
    FIXTURE.get_or_init(|| {
        let clean = scene_planes(512, 512);
        let mut noisy = clean.clone();
        add_noise(&mut noisy, 1);
        let model = model();
        let nl_bayes_default = NlBayes::default().denoise(&noisy, &model);
        let wavelet_default = Wavelet::default().denoise(&noisy, &model);
        let nl_bayes_full = NlBayes::new(strength(100), strength(100)).denoise(&noisy, &model);
        let wavelet_full = Wavelet::new(strength(75), strength(90)).denoise(&noisy, &model);
        SceneFixture {
            clean,
            nl_bayes_default,
            wavelet_default,
            nl_bayes_full,
            wavelet_full,
        }
    })
}

fn mean_quality(clean: &Planes, test: &Planes) -> (f64, f64) {
    let mut psnr_sum = 0.0_f64;
    let mut ssim_sum = 0.0_f64;
    for channel in Channel::ALL {
        let reference = clean.get(channel);
        let candidate = test.get(channel);
        psnr_sum += psnr(reference, candidate, 1.0).expect("matching denoised plane");
        ssim_sum += ssim(reference, candidate, 1.0).expect("matching denoised plane");
    }
    (psnr_sum / 4.0, ssim_sum / 4.0)
}

fn cropped_plane(plane: &Plane, x0: usize, y0: usize) -> Plane {
    let width = plane.width();
    let height = plane.height();
    let crop_width = width - x0;
    let crop_height = height - y0;
    let mut data = Vec::with_capacity(crop_width * crop_height);
    for y in y0..height {
        let row = &plane.data()[y * width + x0..y * width + width];
        data.extend_from_slice(row);
    }
    Plane::new(crop_width, crop_height, data).expect("valid cropped plane")
}

fn mean_crop_psnr(clean: &Planes, test: &Planes, x0: usize, y0: usize) -> f64 {
    let mut sum = 0.0_f64;
    for channel in Channel::ALL {
        let reference = cropped_plane(clean.get(channel), x0, y0);
        let candidate = cropped_plane(test.get(channel), x0, y0);
        sum += psnr(&reference, &candidate, 1.0).expect("matching cropped plane");
    }
    sum / 4.0
}

proptest! {
    #[test]
    fn zero_strength_is_the_identity(
        r in vec_strategy(-2.0_f32..=2.0, 30),
        g1 in vec_strategy(-2.0_f32..=2.0, 30),
        g2 in vec_strategy(-2.0_f32..=2.0, 30),
        b in vec_strategy(-2.0_f32..=2.0, 30),
    ) {
        let zero = strength(0);
        let nl_bayes = NlBayes::new(zero, zero);
        check_zero_strength_identity(&nl_bayes, [r, g1, g2, b]);
    }

    #[test]
    fn tiny_planes_do_not_panic(
        width in 1usize..=12,
        height in 1usize..=12,
        r in vec_strategy(0.0_f32..1.0, 144),
        g1 in vec_strategy(0.0_f32..1.0, 144),
        g2 in vec_strategy(0.0_f32..1.0, 144),
        b in vec_strategy(0.0_f32..1.0, 144),
    ) {
        check_tiny_planes(&NlBayes::default(), width, height, [r, g1, g2, b]);
    }
}

#[test]
fn zero_luma_only_changes_colour() {
    let luma_zero = NlBayes::new(strength(0), strength(75));
    check_zero_luma_only_changes_colour(&luma_zero);
}

#[test]
fn flat_noiseless_image_is_unchanged() {
    check_flat_noiseless_image_is_unchanged(NlBayes::new);
}

#[test]
fn beats_the_wavelet_denoiser_on_a_textured_scene() {
    let fixture = scene_fixture();
    let (nl_default_psnr, nl_default_ssim) =
        mean_quality(&fixture.clean, &fixture.nl_bayes_default);
    let (wavelet_default_psnr, wavelet_default_ssim) =
        mean_quality(&fixture.clean, &fixture.wavelet_default);
    assert!(
        nl_default_psnr - wavelet_default_psnr >= 2.5,
        "default NL-Bayes PSNR {nl_default_psnr} dB vs wavelet {wavelet_default_psnr} dB"
    );
    assert!(
        nl_default_ssim - wavelet_default_ssim >= 0.02,
        "default NL-Bayes SSIM {nl_default_ssim} vs wavelet {wavelet_default_ssim}"
    );

    let (nl_full_psnr, nl_full_ssim) = mean_quality(&fixture.clean, &fixture.nl_bayes_full);
    let (wavelet_full_psnr, wavelet_full_ssim) =
        mean_quality(&fixture.clean, &fixture.wavelet_full);
    assert!(
        nl_full_psnr - wavelet_full_psnr >= 2.5,
        "full NL-Bayes PSNR {nl_full_psnr} dB vs wavelet {wavelet_full_psnr} dB"
    );
    assert!(
        nl_full_ssim > wavelet_full_ssim,
        "full NL-Bayes SSIM {nl_full_ssim} vs wavelet {wavelet_full_ssim}"
    );
}

#[test]
fn fine_texture_survives() {
    let fixture = scene_fixture();
    let nl_psnr = mean_crop_psnr(&fixture.clean, &fixture.nl_bayes_full, 301, 301);
    let wavelet_psnr = mean_crop_psnr(&fixture.clean, &fixture.wavelet_full, 301, 301);
    assert!(
        nl_psnr - wavelet_psnr >= 3.0,
        "textured square NL-Bayes PSNR {nl_psnr} dB vs wavelet {wavelet_psnr} dB"
    );
}

#[test]
fn signal_level_is_unbiased() {
    check_signal_level_is_unbiased(NlBayes::new, &[[40, 100], [70, 100], [100, 100]]);
}

#[test]
fn clipped_pixels_pass_through() {
    check_clipped_pixels_pass_through(&NlBayes::default());
}

#[test]
fn faint_stars_survive() {
    let mean_height = star_mean_peak_height(&NlBayes::default());
    let true_height = 0.05_f64;
    assert!(
        mean_height >= 0.75 * true_height,
        "mean star peak height was {mean_height}, expected at least {}",
        0.75 * true_height
    );
}

#[test]
fn thin_neutral_lines_keep_their_colour() {
    let nl_bayes = NlBayes::new(strength(100), strength(100));
    check_thin_neutral_lines_keep_their_colour(&nl_bayes);
}

#[test]
fn stronger_settings_remove_more_noise() {
    check_stronger_settings_remove_more_noise(
        NlBayes::new,
        &[25, 50, 75, 100],
        0.65..=0.85,
        Some(0.15),
    );
}

#[test]
fn output_is_deterministic() {
    let mut planes = scene_planes(128, 128);
    add_noise(&mut planes, 0x900);
    let model = model();
    let denoiser = NlBayes::default();
    let first = denoiser.denoise(&planes, &model);
    let second = denoiser.denoise(&planes, &model);
    for channel in Channel::ALL {
        let left = first.get(channel).data();
        let right = second.get(channel).data();
        assert!(
            left.iter()
                .zip(right)
                .all(|(a, b)| a.to_bits() == b.to_bits()),
            "two runs differ for channel {channel:?}"
        );
    }
}
