//! Public behavior tests for binning Bayer planes into RGB pixels.

#![expect(
    clippy::float_cmp,
    reason = "binning tests check exact dyadic averages, highlight clipping and constant signals"
)]

use bfd_core::{
    BinFactor, CfaPattern, Channel, Mosaic, MosaicError, MosaicFormat, Plane, Planes,
    PoissonGaussian, RgbImage, bin,
};
use proptest::prelude::*;

const PATTERNS: [CfaPattern; 4] = [
    CfaPattern::Rggb,
    CfaPattern::Bggr,
    CfaPattern::Grbg,
    CfaPattern::Gbrg,
];

fn test_format(cfa: CfaPattern) -> MosaicFormat {
    MosaicFormat::new(cfa, [100, 612, 868, 996], 1124, 12).expect("valid test format")
}

fn mosaic_from_channel_samples<const PW: usize, const PH: usize>(
    cfa: CfaPattern,
    format: MosaicFormat,
    channel_samples: [[[u16; PW]; PH]; 4],
) -> Mosaic {
    let width = PW * 2;
    let height = PH * 2;
    let mut samples = Vec::with_capacity(width * height);
    for y in 0..height {
        for x in 0..width {
            let channel = cfa.channel_at(x, y);
            samples.push(channel_samples[channel.index()][y / 2][x / 2]);
        }
    }
    Mosaic::new(width, height, samples, format).expect("channel samples form a valid mosaic")
}

fn constant_planes(width: usize, height: usize, value: f32) -> Planes {
    let planes = std::array::from_fn(|_| {
        Plane::new(width, height, vec![value; width * height]).expect("valid constant plane")
    });
    Planes::new(planes).expect("matching constant planes")
}

fn collect_block(planes: &Planes, channel: Channel, x0: usize, y0: usize, k: usize) -> Vec<f32> {
    let width = planes.width();
    let data = planes.get(channel).data();
    let mut samples = Vec::with_capacity(k * k);
    for dy in 0..k {
        let row = (y0 + dy) * width;
        for dx in 0..k {
            samples.push(data[row + x0 + dx]);
        }
    }
    samples
}

fn mean_and_std(values: impl Iterator<Item = f64>) -> (f64, f64) {
    let values: Vec<f64> = values.collect();
    let count = f64::from(u32::try_from(values.len()).expect("test sample count fits in u32"));
    let mean = values.iter().sum::<f64>() / count;
    let variance = values
        .iter()
        .map(|&value| {
            let difference = value - mean;
            difference * difference
        })
        .sum::<f64>()
        / count;
    (mean, variance.sqrt())
}

#[test]
fn two_by_two_blocks_give_the_exact_values_for_every_cfa() {
    let channel_samples = [
        // R: black 100, range 1024.
        [[100, 356], [612, 1124]],
        // G1: black 612, range 512.
        [[612, 740], [868, 1124]],
        // G2: black 868, range 256.
        [[868, 996], [1004, 1124]],
        // B: black 996, range 128.
        [[996, 1012], [1052, 1084]],
    ];
    let expected = [
        [0.0_f32, 0.0, 0.0],
        [0.25, 0.375, 0.125],
        [0.5, 0.515_625, 0.4375],
        [1.0, 1.0, 0.6875],
    ];

    for cfa in PATTERNS {
        let mosaic = mosaic_from_channel_samples(cfa, test_format(cfa), channel_samples);
        let image = bin(&mosaic.split(), BinFactor::Two).expect("2x2 planes bin without dropping");

        assert_eq!(image.width(), 2, "wrong width for {cfa:?}");
        assert_eq!(image.height(), 2, "wrong height for {cfa:?}");
        assert_eq!(
            image.pixels(),
            expected.as_slice(),
            "wrong pixels for {cfa:?}"
        );
    }
}

#[test]
fn four_by_four_blocks_give_the_exact_values_for_every_cfa() {
    let channel_samples = [
        // R: black 100, range 1024.
        [[100, 356, 612, 868], [228, 484, 740, 996]],
        // G1: black 612, range 512.
        [[612, 676, 740, 868], [644, 708, 804, 932]],
        // G2: black 868, range 256.
        [[884, 916, 980, 1044], [876, 908, 956, 1020]],
        // B: black 996, range 128.
        [[996, 1012, 1028, 1060], [1004, 1020, 1044, 1084]],
    ];
    let expected = [
        [0.1875_f32, 0.101_562_5, 0.09375],
        [0.6875, 0.476_562_5, 0.453_125],
    ];

    for cfa in PATTERNS {
        let mosaic = mosaic_from_channel_samples(cfa, test_format(cfa), channel_samples);
        let image = bin(&mosaic.split(), BinFactor::Four).expect("8x4 mosaic bins to 2x1");

        assert_eq!(image.width(), 2, "wrong width for {cfa:?}");
        assert_eq!(image.height(), 1, "wrong height for {cfa:?}");
        assert_eq!(
            image.pixels(),
            expected.as_slice(),
            "wrong pixels for {cfa:?}"
        );
    }
}

fn image_with_one_g2_sample(factor: BinFactor, g2_sample: u16) -> RgbImage {
    let format = MosaicFormat::new(CfaPattern::Rggb, [0; 4], 2048, 12)
        .expect("valid test format with room above white");
    let width = 4;
    let height = 4;
    let mut samples = vec![1024_u16; width * height];
    for y in 0..2 {
        for x in 0..2 {
            if format.cfa().channel_at(x, y) == Channel::G2 {
                samples[y * width + x] = g2_sample;
            }
        }
    }
    let mosaic = Mosaic::new(width, height, samples, format).expect("valid test mosaic");
    bin(&mosaic.split(), factor).expect("4x4 mosaic bins to a non-empty image")
}

#[test]
fn a_clipped_photosite_makes_only_its_channel_white() {
    for factor in [BinFactor::Two, BinFactor::Four] {
        let side = factor.side() / 2;
        let out_width = 2 / side;
        let out_height = 2 / side;
        for clipped_sample in [2048_u16, 3000_u16] {
            let image = image_with_one_g2_sample(factor, clipped_sample);
            assert_eq!(image.width(), out_width, "wrong width for {factor:?}");
            assert_eq!(image.height(), out_height, "wrong height for {factor:?}");
            for (index, &pixel) in image.pixels().iter().enumerate() {
                let expected_green = if index == 0 { 1.0 } else { 0.5 };
                assert_eq!(
                    pixel,
                    [0.5, expected_green, 0.5],
                    "wrong pixel {index} for {factor:?} sample {clipped_sample}"
                );
            }
        }

        let image = image_with_one_g2_sample(factor, 2047);
        let expected_green: f32 = if factor.side() == 2 {
            3071.0 / 4096.0
        } else {
            9215.0 / 16384.0
        };
        for (index, &pixel) in image.pixels().iter().enumerate() {
            let expected_green = if index == 0 { expected_green } else { 0.5 };
            assert_eq!(
                pixel,
                [0.5, expected_green, 0.5],
                "one ADU below white must not clip at pixel {index} for {factor:?}"
            );
        }
    }
}

#[test]
fn samples_below_black_stay_negative() {
    let expected = [-0.097_656_25_f32, -2.292_968_8, -7.781_25];
    for cfa in PATTERNS {
        let mosaic = Mosaic::new(4, 4, vec![0; 16], test_format(cfa))
            .expect("zero samples are valid below black");
        let planes = mosaic.split();
        for factor in [BinFactor::Two, BinFactor::Four] {
            let image = bin(&planes, factor).expect("4x4 mosaic bins to a non-empty image");
            for (index, &pixel) in image.pixels().iter().enumerate() {
                assert_eq!(
                    pixel, expected,
                    "below-black average was clamped at pixel {index} for {factor:?} {cfa:?}"
                );
            }
        }
    }
}

#[test]
fn blocks_that_do_not_fit_are_dropped() {
    let format = MosaicFormat::new(CfaPattern::Rggb, [0; 4], 1024, 12).expect("valid test format");
    let width = 6;
    let height = 6;
    let mut samples = vec![1024_u16; width * height];
    for y in 0..4 {
        for x in 0..4 {
            samples[y * width + x] = 256;
        }
    }
    let mosaic = Mosaic::new(width, height, samples, format).expect("valid 6x6 mosaic");

    let image = bin(&mosaic.split(), BinFactor::Four).expect("top-left 4x4 block fits");
    assert_eq!(image.width(), 1, "wrong width");
    assert_eq!(image.height(), 1, "wrong height");
    assert_eq!(
        image.pixels(),
        [[0.25_f32, 0.25, 0.25]].as_slice(),
        "dropped rows or columns leaked into the block"
    );

    let small = Mosaic::new(2, 2, vec![0; 4], format).expect("valid 2x2 mosaic");
    let error = bin(&small.split(), BinFactor::Four)
        .expect_err("1x1 planes cannot fill a 2x2 sample block");
    assert_eq!(
        error,
        MosaicError::ZeroDimension {
            width: 0,
            height: 0
        },
        "wrong zero-dimension error"
    );
}

fn random_planes() -> impl Strategy<Value = (usize, usize, Planes)> {
    (1usize..=16, 1usize..=16).prop_flat_map(|(width, height)| {
        let len = width * height;
        (
            prop::collection::vec(-0.5_f32..=1.5, len),
            prop::collection::vec(-0.5_f32..=1.5, len),
            prop::collection::vec(-0.5_f32..=1.5, len),
            prop::collection::vec(-0.5_f32..=1.5, len),
        )
            .prop_map(move |(red, green_red, green_blue, blue)| {
                let planes = Planes::new([
                    Plane::new(width, height, red).expect("valid generated R plane"),
                    Plane::new(width, height, green_red).expect("valid generated G1 plane"),
                    Plane::new(width, height, green_blue).expect("valid generated G2 plane"),
                    Plane::new(width, height, blue).expect("valid generated B plane"),
                ])
                .expect("matching generated planes");
                (width, height, planes)
            })
    })
}

proptest! {
    #[test]
    fn a_constant_signal_stays_exactly_constant(
        width in 1usize..=16,
        height in 1usize..=16,
        value in 0.0_f32..=1.0,
    ) {
        let planes = constant_planes(width, height, value);
        for factor in [BinFactor::Two, BinFactor::Four] {
            let k = factor.side() / 2;
            let out_width = width / k;
            let out_height = height / k;
            let image = match bin(&planes, factor) {
                Ok(image) => {
                    prop_assert!(
                        out_width > 0 && out_height > 0,
                        "unexpected success for empty {factor:?} output"
                    );
                    image
                }
                Err(error) => {
                    prop_assert!(
                        out_width == 0 || out_height == 0,
                        "unexpected error for non-empty {factor:?} output"
                    );
                    prop_assert_eq!(
                        error,
                        MosaicError::ZeroDimension {
                            width: out_width,
                            height: out_height,
                        }
                    );
                    continue;
                }
            };
            prop_assert_eq!(image.width(), out_width);
            prop_assert_eq!(image.height(), out_height);
            prop_assert!(
                image.pixels().iter().all(|&pixel| pixel == [value; 3]),
                "{width}x{height} constant {value} changed by {factor:?}"
            );
        }
    }

    #[test]
    fn every_output_channel_stays_within_its_source_range(
        (width, height, planes) in random_planes()
    ) {
        for factor in [BinFactor::Two, BinFactor::Four] {
            let k = factor.side() / 2;
            let out_width = width / k;
            let out_height = height / k;
            let image = match bin(&planes, factor) {
                Ok(image) => {
                    prop_assert!(
                        out_width > 0 && out_height > 0,
                        "unexpected success for empty {factor:?} output"
                    );
                    image
                }
                Err(error) => {
                    prop_assert!(
                        out_width == 0 || out_height == 0,
                        "unexpected error for non-empty {factor:?} output"
                    );
                    prop_assert_eq!(
                        error,
                        MosaicError::ZeroDimension {
                            width: out_width,
                            height: out_height,
                        }
                    );
                    continue;
                }
            };
            for (index, &pixel) in image.pixels().iter().enumerate() {
                let x0 = (index % out_width) * k;
                let y0 = (index / out_width) * k;
                for (channel, value) in pixel.iter().enumerate() {
                    let source = match channel {
                        0 => collect_block(&planes, Channel::R, x0, y0, k),
                        1 => {
                            let mut samples = collect_block(&planes, Channel::G1, x0, y0, k);
                            samples.extend(collect_block(&planes, Channel::G2, x0, y0, k));
                            samples
                        }
                        _ => collect_block(&planes, Channel::B, x0, y0, k),
                    };
                    if source.iter().any(|&sample| sample >= 1.0) {
                        prop_assert!(
                            *value == 1.0,
                            "clipped channel {channel} is {value} at pixel {index} for {factor:?}"
                        );
                    } else {
                        let min = source.iter().copied().fold(f32::INFINITY, f32::min);
                        let max = source.iter().copied().fold(f32::NEG_INFINITY, f32::max);
                        prop_assert!(
                            *value >= min - 1e-6 && *value <= max + 1e-6,
                            "channel {channel} value {value} outside {min}..={max} \
                             at pixel {index} for {factor:?}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn noise_falls_as_the_theory_says() {
    let width = 1024;
    let height = 1024;
    let signal = 0.2_f32;
    let mut planes = constant_planes(width, height, signal);
    let noise = PoissonGaussian::new(0.0015, 0.003).expect("valid test noise");
    for (index, channel) in Channel::ALL.into_iter().enumerate() {
        let seed = u64::try_from(index + 1).expect("channel index fits in u64");
        noise
            .apply(planes.get_mut(channel), seed)
            .expect("test signal is in the Poisson range");
    }
    let (input_mean, input_std) = mean_and_std(
        planes
            .get(Channel::R)
            .data()
            .iter()
            .map(|&value| f64::from(value)),
    );
    let cases = [
        (BinFactor::Two, [1.0_f64, 1.0 / 2.0_f64.sqrt(), 1.0]),
        (BinFactor::Four, [0.5, 0.5 / 2.0_f64.sqrt(), 0.5]),
    ];
    for (factor, expected_ratios) in cases {
        let image = bin(&planes, factor).expect("planes bin without clipping");
        let stats: [(f64, f64); 3] = std::array::from_fn(|channel| {
            mean_and_std(image.pixels().iter().map(|pixel| f64::from(pixel[channel])))
        });
        for (channel, expected_ratio) in expected_ratios.into_iter().enumerate() {
            let (mean, std) = stats[channel];
            let ratio = std / input_std;
            let relative_error = (ratio - expected_ratio).abs() / expected_ratio;
            assert!(
                relative_error <= 0.02,
                "{factor:?} channel {channel}: std ratio {ratio}, expected {expected_ratio}"
            );
            assert!(
                (mean - f64::from(signal)).abs() < 1e-4,
                "{factor:?} channel {channel}: mean moved to {mean}"
            );
            assert!(
                (mean - input_mean).abs() < 1e-4,
                "{factor:?} channel {channel}: mean moved from {input_mean} to {mean}"
            );
        }
    }
}

#[test]
fn rgb_image_new_rejects_wrong_length_and_zero_dimensions() {
    let wrong_length =
        RgbImage::new(2, 2, vec![[0.0_f32; 3]; 3]).expect_err("3 pixels cannot fill a 2x2 image");
    assert_eq!(
        wrong_length,
        MosaicError::LengthMismatch {
            width: 2,
            height: 2,
            expected: 4,
            actual: 3,
        },
        "wrong length error"
    );

    let zero_width = RgbImage::new(0, 2, Vec::new()).expect_err("zero width must fail");
    assert_eq!(
        zero_width,
        MosaicError::ZeroDimension {
            width: 0,
            height: 2,
        },
        "wrong zero-width error"
    );

    let zero_height = RgbImage::new(2, 0, Vec::new()).expect_err("zero height must fail");
    assert_eq!(
        zero_height,
        MosaicError::ZeroDimension {
            width: 2,
            height: 0,
        },
        "wrong zero-height error"
    );
}
