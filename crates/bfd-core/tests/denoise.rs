//! Public behavior tests for the wavelet denoiser.

mod common;

use std::sync::OnceLock;

use bfd_core::{Channel, ChannelNoise, Denoiser, NoiseModel, Planes, Wavelet, psnr, ssim};
use proptest::collection::vec as vec_strategy;
use proptest::proptest;

use common::{
    add_noise, check_clipped_pixels_pass_through, check_flat_noiseless_image_is_unchanged,
    check_signal_level_is_unbiased, check_stronger_settings_remove_more_noise,
    check_thin_neutral_lines_keep_their_colour, check_tiny_planes,
    check_zero_luma_only_changes_colour, check_zero_strength_identity, constant_planes, model,
    scene_planes, star_mean_peak_height, strength,
};

struct DefaultFixture {
    clean: Planes,
    noisy: Planes,
    denoised: Planes,
}

fn default_fixture() -> &'static DefaultFixture {
    static FIXTURE: OnceLock<DefaultFixture> = OnceLock::new();
    FIXTURE.get_or_init(|| {
        let clean = scene_planes(512, 512);
        let mut noisy = clean.clone();
        add_noise(&mut noisy, 1);
        let denoised = Wavelet::default().denoise(&noisy, &model());
        DefaultFixture {
            clean,
            noisy,
            denoised,
        }
    })
}

#[test]
fn default_strengths_improve_psnr_and_ssim() {
    let fixture = default_fixture();
    let mut noisy_psnr_sum = 0.0_f64;
    let mut denoised_psnr_sum = 0.0_f64;
    let mut ssim_sum = 0.0_f64;
    for channel in Channel::ALL {
        let clean = fixture.clean.get(channel);
        let noisy = fixture.noisy.get(channel);
        let denoised = fixture.denoised.get(channel);
        noisy_psnr_sum += psnr(clean, noisy, 1.0).expect("matching noisy plane");
        denoised_psnr_sum += psnr(clean, denoised, 1.0).expect("matching denoised plane");
        ssim_sum += ssim(clean, denoised, 1.0).expect("matching denoised plane");
    }
    let mean_gain = (denoised_psnr_sum - noisy_psnr_sum) / 4.0;
    let mean_ssim = ssim_sum / 4.0;
    assert!(
        mean_gain >= 8.0,
        "mean PSNR gain {mean_gain} dB is below 8 dB"
    );
    assert!(mean_ssim >= 0.9, "mean SSIM {mean_ssim} is below 0.9");
}

#[test]
fn stronger_settings_remove_more_noise() {
    check_stronger_settings_remove_more_noise(Wavelet::new, &[25, 50, 75, 100], 0.35..=0.75, None);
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
        let wavelet = Wavelet::new(zero, zero);
        check_zero_strength_identity(&wavelet, [r, g1, g2, b]);
    }

    #[test]
    fn tiny_planes_do_not_panic(
        width in 1usize..=9,
        height in 1usize..=9,
        r in vec_strategy(0.0_f32..1.0, 81),
        g1 in vec_strategy(0.0_f32..1.0, 81),
        g2 in vec_strategy(0.0_f32..1.0, 81),
        b in vec_strategy(0.0_f32..1.0, 81),
    ) {
        check_tiny_planes(&Wavelet::default(), width, height, [r, g1, g2, b]);
    }
}

#[test]
fn zero_luma_only_changes_colour() {
    let luma_zero = Wavelet::new(strength(0), strength(75));
    check_zero_luma_only_changes_colour(&luma_zero);
}

#[test]
fn flat_noiseless_image_is_unchanged() {
    check_flat_noiseless_image_is_unchanged(Wavelet::new);
}

#[test]
fn signal_level_is_unbiased() {
    check_signal_level_is_unbiased(Wavelet::new, &[[25, 50], [50, 75], [100, 100]]);
}

#[test]
fn clipped_pixels_pass_through() {
    check_clipped_pixels_pass_through(&Wavelet::default());
}

#[test]
fn thin_neutral_lines_keep_their_colour() {
    let wavelet = Wavelet::new(strength(50), strength(100));
    check_thin_neutral_lines_keep_their_colour(&wavelet);
}

#[test]
fn weights_fall_back_to_one() {
    let models = [
        model(),
        NoiseModel::new([ChannelNoise::new(0.0, 0.002 * 0.002).expect("valid read noise"); 4]),
    ];
    let cases = [constant_planes(32, 32, 0.0), constant_planes(32, 32, 1.0)];
    for noise_model in models {
        for planes in &cases {
            let out = Wavelet::default().denoise(planes, &noise_model);
            for channel in Channel::ALL {
                for &value in out.get(channel).data() {
                    assert!(
                        value.is_finite() && (0.0..=1.0).contains(&value),
                        "channel {channel:?} produced {value}"
                    );
                }
            }
        }
    }
}

#[test]
fn faint_stars_survive() {
    let mean_height = star_mean_peak_height(&Wavelet::default());
    let true_height = 0.05_f64;
    assert!(
        mean_height >= 0.65 * true_height,
        "mean star peak height was {mean_height}, expected at least {}",
        0.65 * true_height
    );
}
