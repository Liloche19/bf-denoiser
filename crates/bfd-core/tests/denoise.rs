//! Public behavior tests for the wavelet denoiser.

use std::sync::OnceLock;

use bfd_core::{
    Channel, ChannelNoise, Denoiser, NoiseModel, Plane, Planes, PoissonGaussian, Strength, Wavelet,
    psnr, ssim,
};
use proptest::collection::vec as vec_strategy;
use proptest::{prop_assert, proptest};

const MODELS: [(f64, f64); 4] = [
    (0.004, 0.004),
    (0.0045, 0.0035),
    (0.0045, 0.0035),
    (0.004, 0.004),
];

fn small_f32(value: usize) -> f32 {
    f32::from(u16::try_from(value).expect("test coordinate fits in u16"))
}

fn count_f64(count: usize) -> f64 {
    f64::from(u32::try_from(count).expect("test count fits in u32"))
}

fn model() -> NoiseModel {
    NoiseModel::new(std::array::from_fn(|index| {
        let (gain, sigma) = MODELS[index];
        ChannelNoise::new(gain, sigma * sigma).expect("valid test channel noise")
    }))
}

fn add_noise(planes: &mut Planes, seed_base: u64) {
    for (index, channel) in Channel::ALL.into_iter().enumerate() {
        let (gain, sigma) = MODELS[index];
        let noise = PoissonGaussian::new(gain, sigma).expect("valid test noise");
        let seed = seed_base + u64::try_from(index).expect("channel index fits in u64");
        noise
            .apply(planes.get_mut(channel), seed)
            .expect("test signal is in the Poisson range");
    }
}

fn scene_planes(width: usize, height: usize) -> Planes {
    let planes = std::array::from_fn(|channel_index| {
        let mut data = Vec::with_capacity(width * height);
        for y in 0..height {
            let yf = small_f32(y);
            for x in 0..width {
                let xf = small_f32(x);
                let base = match channel_index {
                    0 => 0.18 + 0.10 * (xf / 40.0).sin() * (yf / 55.0).cos(),
                    1 | 2 => 0.30 + 0.15 * (xf / 40.0).sin() * (yf / 55.0).cos(),
                    _ => 0.15 + 0.08 * (xf / 35.0).cos(),
                };
                let checker = if ((x / 64) + (y / 64)) % 2 == 1 {
                    0.15
                } else {
                    0.0
                };
                let texture = if x > 300 && y > 300 {
                    0.03 * (1.1 * xf).sin()
                } else {
                    0.0
                };
                data.push(base + checker + texture);
            }
        }
        Plane::new(width, height, data).expect("valid test plane")
    });
    Planes::new(planes).expect("matching test planes")
}

fn constant_planes(width: usize, height: usize, level: f32) -> Planes {
    let planes = std::array::from_fn(|_| {
        Plane::new(width, height, vec![level; width * height]).expect("valid flat plane")
    });
    Planes::new(planes).expect("matching test planes")
}

fn max_abs_difference(first: &Planes, second: &Planes) -> f32 {
    let mut max_difference = 0.0_f32;
    for channel in Channel::ALL {
        for (&left, &right) in first
            .get(channel)
            .data()
            .iter()
            .zip(second.get(channel).data())
        {
            max_difference = max_difference.max((left - right).abs());
        }
    }
    max_difference
}

fn rms_error(planes: &Planes, level: f32) -> f64 {
    let mut sum = 0.0_f64;
    let mut count = 0usize;
    for channel in Channel::ALL {
        for &value in planes.get(channel).data() {
            let difference = f64::from(value) - f64::from(level);
            sum += difference * difference;
            count += 1;
        }
    }
    (sum / count_f64(count)).sqrt()
}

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
        mean_gain >= 10.0,
        "mean PSNR gain {mean_gain} dB is below 10 dB"
    );
    assert!(mean_ssim >= 0.95, "mean SSIM {mean_ssim} is below 0.95");
}

#[test]
fn stronger_settings_remove_more_noise() {
    let width = 160;
    let height = 160;
    let level = 0.2_f32;
    let mut planes = constant_planes(width, height, level);
    add_noise(&mut planes, 0x100);
    let model = model();
    let input_noise = rms_error(&planes, level);
    let mut residuals = Vec::new();
    for percent in [25_u8, 50, 75, 100] {
        let strength = Strength::new(percent).expect("strength is in 0..=100");
        let wavelet = Wavelet::new(strength, strength);
        let out = wavelet.denoise(&planes, &model);
        residuals.push((percent, rms_error(&out, level)));
    }
    for pair in residuals.windows(2) {
        assert!(
            pair[1].1 < pair[0].1,
            "residual std did not decrease from strength {} ({}) to {} ({})",
            pair[0].0,
            pair[0].1,
            pair[1].0,
            pair[1].1
        );
    }
    let ratio = residuals[0].1 / input_noise;
    assert!(
        (0.35..=0.75).contains(&ratio),
        "strength 25 residual std ratio was {ratio}, input noise {input_noise}"
    );
}

proptest! {
    #[test]
    fn zero_strength_is_the_identity(
        r in vec_strategy(-2.0_f32..=2.0, 30),
        g1 in vec_strategy(-2.0_f32..=2.0, 30),
        g2 in vec_strategy(-2.0_f32..=2.0, 30),
        b in vec_strategy(-2.0_f32..=2.0, 30),
    ) {
        let planes = Planes::new([
            Plane::new(6, 5, r).expect("valid R plane"),
            Plane::new(6, 5, g1).expect("valid G1 plane"),
            Plane::new(6, 5, g2).expect("valid G2 plane"),
            Plane::new(6, 5, b).expect("valid B plane"),
        ]).expect("matching planes");
        let zero = Strength::new(0).expect("zero is valid");
        let wavelet = Wavelet::new(zero, zero);
        let out = wavelet.denoise(&planes, &model());
        for channel in Channel::ALL {
            let same = planes
                .get(channel)
                .data()
                .iter()
                .zip(out.get(channel).data())
                .all(|(before, after)| before.to_bits() == after.to_bits());
            prop_assert!(same, "output differs from input for {channel:?}");
        }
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
        let len = width * height;
        let make_plane = |mut data: Vec<f32>| {
            data.truncate(len);
            Plane::new(width, height, data).expect("valid tiny plane")
        };
        let planes = Planes::new([
            make_plane(r),
            make_plane(g1),
            make_plane(g2),
            make_plane(b),
        ]).expect("matching tiny planes");
        let out = Wavelet::default().denoise(&planes, &model());
        for channel in Channel::ALL {
            for (index, &value) in out.get(channel).data().iter().enumerate() {
                prop_assert!(
                    value.is_finite(),
                    "{width}x{height} channel {channel:?} index {index} is {value}"
                );
                prop_assert!(
                    (0.0..=1.0).contains(&value),
                    "{width}x{height} channel {channel:?} index {index} is {value}"
                );
            }
        }
    }
}

#[test]
fn zero_luma_only_changes_colour() {
    let width = 128;
    let height = 128;
    // Identical channels turn the checkerboard and fine sinusoid into pure
    // luminance while chroma stays exactly zero, even with a uniform model.
    let data: Vec<f32> = (0..width * height)
        .map(|index| {
            let x = index % width;
            let y = index / width;
            let xf = small_f32(x);
            let checker = if ((x / 64) + (y / 64)) % 2 == 1 {
                0.15
            } else {
                0.0
            };
            0.20 + checker + 0.03 * (1.1 * xf).sin()
        })
        .collect();
    let planes =
        std::array::from_fn(|_| Plane::new(width, height, data.clone()).expect("valid test plane"));
    let planes = Planes::new(planes).expect("matching test planes");
    let channel_noise = ChannelNoise::new(0.004, 0.004 * 0.004).expect("valid uniform noise");
    let model = NoiseModel::new([channel_noise; 4]);
    let luma_zero = Wavelet::new(
        Strength::new(0).expect("zero is valid"),
        Strength::new(75).expect("75 is valid"),
    );
    let denoised = luma_zero.denoise(&planes, &model);
    let stabilised_luma = |planes: &Planes| -> Vec<f64> {
        let channels: [Vec<f64>; 4] = std::array::from_fn(|index| {
            let channel = Channel::ALL[index];
            let noise = model.get(channel);
            planes
                .get(channel)
                .data()
                .iter()
                .map(|&value| noise.stabilise(f64::from(value)))
                .collect()
        });
        channels[0]
            .iter()
            .zip(&channels[1])
            .zip(&channels[2])
            .zip(&channels[3])
            .map(|(((&r, &g1), &g2), &b)| 0.5 * (r + g1 + g2 + b))
            .collect()
    };
    let input_luma = stabilised_luma(&planes);
    let output_luma = stabilised_luma(&denoised);
    let mut max_difference = 0.0_f64;
    let mut compared = 0usize;
    for index in 0..width * height {
        let away_from_clamping = Channel::ALL.iter().all(|&channel| {
            let value = denoised.get(channel).data()[index];
            (1e-3..=0.999).contains(&value)
        });
        if away_from_clamping {
            max_difference = max_difference.max((input_luma[index] - output_luma[index]).abs());
            compared += 1;
        }
    }
    assert!(compared > 0, "no unclamped pixels were compared");
    assert!(
        max_difference <= 1e-2,
        "luminance changed by {max_difference} over {compared} pixels"
    );
}

#[test]
fn flat_noiseless_image_is_unchanged() {
    let model = model();
    let cases = [
        (0.0_f32, [50_u8, 75]),
        (0.01, [50, 75]),
        (0.2, [50, 75]),
        (0.2, [25, 25]),
        (0.2, [100, 100]),
        (0.9, [50, 75]),
    ];
    for (level, [luma, chroma]) in cases {
        let planes = constant_planes(32, 32, level);
        let wavelet = Wavelet::new(
            Strength::new(luma).expect("valid luma"),
            Strength::new(chroma).expect("valid chroma"),
        );
        let out = wavelet.denoise(&planes, &model);
        let max_error = max_abs_difference(&out, &planes);
        assert!(
            max_error < 1e-4,
            "level {level} strengths ({luma}, {chroma}) changed by {max_error}"
        );
    }
}

#[test]
fn signal_level_is_unbiased() {
    let width = 256;
    let height = 256;
    let model = model();
    let cases = [(0.02_f32, 0x300_u64), (0.1, 0x400), (0.5, 0x500)];
    for (level, seed) in cases {
        let mut planes = constant_planes(width, height, level);
        add_noise(&mut planes, seed);
        for [luma, chroma] in [[25_u8, 50], [50, 75], [100, 100]] {
            let wavelet = Wavelet::new(
                Strength::new(luma).expect("valid luma"),
                Strength::new(chroma).expect("valid chroma"),
            );
            let out = wavelet.denoise(&planes, &model);
            for channel in Channel::ALL {
                let mean = out
                    .get(channel)
                    .data()
                    .iter()
                    .map(|&value| f64::from(value))
                    .sum::<f64>()
                    / count_f64(out.get(channel).data().len());
                let tolerance = 0.1 * model.get(channel).gain();
                let error = (mean - f64::from(level)).abs();
                assert!(
                    error < tolerance,
                    "level {level} strengths ({luma}, {chroma}) channel {channel:?}: \
                     mean {mean}, error {error}, tolerance {tolerance}"
                );
            }
        }
    }
}

#[test]
fn clipped_pixels_pass_through() {
    let width = 96;
    let height = 96;
    let background = std::array::from_fn(|_| {
        let mut data = Vec::with_capacity(width * height);
        for y in 0..height {
            let yf = small_f32(y);
            for x in 0..width {
                let xf = small_f32(x);
                data.push(0.25 + 0.05 * (xf / 10.0).sin() + 0.01 * (yf / 10.0).cos());
            }
        }
        Plane::new(width, height, data).expect("valid background plane")
    });
    let mut planes = Planes::new(background).expect("matching background planes");
    add_noise(&mut planes, 0x600);
    let saturated = [1.0_f32, 0.9995, 1.2];
    for (channel_index, channel) in Channel::ALL.into_iter().enumerate() {
        let data = planes.get_mut(channel).data_mut();
        for y in 0..height {
            let yf = small_f32(y);
            for x in 0..width {
                let xf = small_f32(x);
                let dx = xf - 48.0;
                let dy = yf - 48.0;
                if dx * dx + dy * dy <= 20.0 * 20.0 {
                    data[y * width + x] = saturated[(x + 2 * y + channel_index) % 3];
                }
            }
        }
    }
    let model = model();
    let out = Wavelet::default().denoise(&planes, &model);
    for channel in Channel::ALL {
        for (&before, &after) in planes
            .get(channel)
            .data()
            .iter()
            .zip(out.get(channel).data())
        {
            if before >= 0.999 {
                assert_eq!(
                    before.to_bits(),
                    after.to_bits(),
                    "clipped sample {before} changed to {after}"
                );
            } else {
                assert!(
                    after.is_finite() && (0.0..=1.0).contains(&after),
                    "unclipped sample {before} produced {after}"
                );
            }
        }
    }
}

fn star_field(width: usize, height: usize) -> Vec<f32> {
    let x_profile: Vec<f32> = (0..width)
        .map(|x| {
            let xf = small_f32(x);
            (24..width)
                .step_by(48)
                .map(|center| {
                    let offset = xf - small_f32(center);
                    (-0.5 * offset * offset).exp()
                })
                .sum()
        })
        .collect();
    let y_profile: Vec<f32> = (0..height)
        .map(|y| {
            let yf = small_f32(y);
            (24..height)
                .step_by(48)
                .map(|center| {
                    let offset = yf - small_f32(center);
                    (-0.5 * offset * offset).exp()
                })
                .sum()
        })
        .collect();
    let mut data = Vec::with_capacity(width * height);
    for &y_value in &y_profile {
        for &x_value in &x_profile {
            data.push(0.01 + 0.05 * x_value * y_value);
        }
    }
    data
}

#[test]
fn thin_neutral_lines_keep_their_colour() {
    const WIDTH: usize = 256;
    const HEIGHT: usize = 256;
    const BACKGROUND: [f32; 4] = [0.05, 0.10, 0.10, 0.0625];
    let mut noisy = Planes::new(std::array::from_fn(|channel_index| {
        let background = BACKGROUND[channel_index];
        let mut data = vec![background; WIDTH * HEIGHT];
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let horizontal = y < HEIGHT / 2 && (y % 32 == 16 || y % 32 == 17);
                let vertical = y >= HEIGHT / 2 && (x % 32 == 16 || x % 32 == 17);
                if horizontal || vertical {
                    data[y * WIDTH + x] = 3.0 * background;
                }
            }
        }
        Plane::new(WIDTH, HEIGHT, data).expect("valid line plane")
    }))
    .expect("matching line planes");

    let gain = 0.0015;
    let sigma = 0.002;
    let channel_noise = ChannelNoise::new(gain, sigma * sigma).expect("valid line noise model");
    let model = NoiseModel::new([channel_noise; 4]);
    let generator = PoissonGaussian::new(gain, sigma).expect("valid line noise generator");
    for (index, channel) in Channel::ALL.into_iter().enumerate() {
        let seed = 0x800 + u64::try_from(index).expect("channel index fits in u64");
        generator
            .apply(noisy.get_mut(channel), seed)
            .expect("line signal is in the Poisson range");
    }

    let wavelet = Wavelet::new(
        Strength::new(50).expect("50 is valid"),
        Strength::new(100).expect("100 is valid"),
    );
    let denoised = wavelet.denoise(&noisy, &model);

    let mut sums = [0.0_f64; 4];
    let mut count = 0usize;
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let horizontal = y < HEIGHT / 2 && (y % 32 == 16 || y % 32 == 17);
            let vertical = y >= HEIGHT / 2 && (x % 32 == 16 || x % 32 == 17);
            if horizontal || vertical {
                for (index, channel) in Channel::ALL.into_iter().enumerate() {
                    sums[index] += f64::from(denoised.get(channel).data()[y * WIDTH + x]);
                }
                count += 1;
            }
        }
    }
    let ratios: [f64; 4] = std::array::from_fn(|index| {
        let clean_line = 3.0 * f64::from(BACKGROUND[index]);
        sums[index] / count_f64(count) / clean_line
    });
    let difference = (ratios[0] / ratios[1] - 1.0).abs();
    assert!(
        difference < 0.02,
        "R/G line response differs by {difference} (R {ratio_r}, G {ratio_g})",
        ratio_r = ratios[0],
        ratio_g = ratios[1],
    );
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
    let width = 384;
    let height = 384;
    let field = star_field(width, height);
    let planes = std::array::from_fn(|_| {
        Plane::new(width, height, field.clone()).expect("valid star plane")
    });
    let mut noisy = Planes::new(planes).expect("matching star planes");
    add_noise(&mut noisy, 0x700);
    let model = model();
    let denoised = Wavelet::default().denoise(&noisy, &model);
    let sky = 0.01_f64;
    let mut sum = 0.0_f64;
    let mut count = 0usize;
    for y in (24..height).step_by(48) {
        for x in (24..width).step_by(48) {
            for channel in Channel::ALL {
                let peak = denoised.get(channel).data()[y * width + x];
                sum += f64::from(peak) - sky;
                count += 1;
            }
        }
    }
    let mean_height = sum / count_f64(count);
    let true_height = 0.05_f64;
    assert!(
        mean_height >= 0.65 * true_height,
        "mean star peak height was {mean_height}, expected at least {}",
        0.65 * true_height
    );
}
