//! Property tests for mosaic split and merge.

#![expect(
    clippy::float_cmp,
    reason = "split must map black and white levels to exact 0.0 and 1.0"
)]

use bfd_core::{CfaPattern, Channel, Mosaic, MosaicError, MosaicFormat};
use proptest::prelude::*;

#[derive(Debug, Clone)]
struct MosaicCase {
    width: usize,
    height: usize,
    format: MosaicFormat,
    samples: Vec<u16>,
}

fn max_sample_for(bit_depth: u8) -> u16 {
    let max = (1u32 << u32::from(bit_depth)) - 1;
    u16::try_from(max).expect("bit depth is at most 16")
}

fn cfa_pattern() -> impl Strategy<Value = CfaPattern> {
    prop_oneof![
        Just(CfaPattern::Rggb),
        Just(CfaPattern::Bggr),
        Just(CfaPattern::Grbg),
        Just(CfaPattern::Gbrg),
    ]
}

fn format() -> impl Strategy<Value = MosaicFormat> {
    (cfa_pattern(), 1u8..=16).prop_flat_map(|(cfa, bit_depth)| {
        let max_sample = max_sample_for(bit_depth);
        (
            0u16..max_sample,
            0u16..max_sample,
            0u16..max_sample,
            0u16..max_sample,
        )
            .prop_map(|(r, g1, g2, b)| [r, g1, g2, b])
            .prop_flat_map(move |black_levels| {
                let max_black = *black_levels
                    .iter()
                    .max()
                    .expect("there are four black levels");
                (max_black + 1..=max_sample).prop_map(move |white_level| {
                    MosaicFormat::new(cfa, black_levels, white_level, bit_depth)
                        .expect("generated format is valid")
                })
            })
    })
}

fn even_size() -> impl Strategy<Value = usize> {
    (1usize..=32).prop_map(|half| half * 2)
}

fn format_and_size() -> impl Strategy<Value = (MosaicFormat, usize, usize)> {
    (format(), even_size(), even_size())
}

fn mosaic_case() -> impl Strategy<Value = MosaicCase> {
    format_and_size().prop_flat_map(|(format, width, height)| {
        let samples = prop::collection::vec(0u16..=format.max_sample(), width * height);
        samples.prop_map(move |samples| MosaicCase {
            width,
            height,
            format,
            samples,
        })
    })
}

proptest! {
    #[test]
    fn round_trip_is_identity_and_split_has_half_dimensions(case in mosaic_case()) {
        let MosaicCase {
            width,
            height,
            format,
            samples,
        } = case;
        let mosaic = Mosaic::new(width, height, samples, format)
            .expect("generated mosaic is valid");
        let planes = mosaic.split();

        prop_assert_eq!(planes.width(), width / 2);
        prop_assert_eq!(planes.height(), height / 2);
        for channel in Channel::ALL {
            prop_assert_eq!(planes.get(channel).width(), width / 2);
            prop_assert_eq!(planes.get(channel).height(), height / 2);
        }

        let merged: Result<Mosaic, MosaicError> = Mosaic::merge(&planes, format);
        prop_assert_eq!(merged, Ok(mosaic));
    }

    #[test]
    fn to_bit_depth_preserves_normalised_split_and_shifts_samples(
        (case, target) in mosaic_case().prop_flat_map(|case| {
            let depth = case.format.bit_depth();
            (Just(case), depth..=16)
        })
    ) {
        let MosaicCase {
            width,
            height,
            format,
            samples,
        } = case;
        let shift = target - format.bit_depth();
        let expected_samples: Vec<u16> = samples.iter().map(|&sample| sample << shift).collect();
        let expected_black = format.black_levels().map(|level| level << shift);
        let expected_white = format.white_level() << shift;
        let mosaic = Mosaic::new(width, height, samples, format)
            .expect("generated mosaic is valid");

        let scaled = mosaic.to_bit_depth(target).expect("target depth is valid");

        prop_assert_eq!(scaled.split(), mosaic.split());
        prop_assert_eq!(scaled.samples(), expected_samples.as_slice());
        prop_assert_eq!(scaled.format().black_levels(), expected_black);
        prop_assert_eq!(scaled.format().white_level(), expected_white);
        prop_assert_eq!(scaled.format().bit_depth(), target);
        prop_assert_eq!(scaled.format().cfa(), format.cfa());
    }

    #[test]
    fn black_maps_to_zero_and_white_maps_to_one((format, width, height) in format_and_size()) {
        let samples_at_black: Vec<u16> = (0..width * height)
            .map(|index| {
                let x = index % width;
                let y = index / width;
                format.black_level(format.cfa().channel_at(x, y))
            })
            .collect();
        let black_mosaic = Mosaic::new(width, height, samples_at_black, format)
            .expect("black-level mosaic is valid");
        let black_planes = black_mosaic.split();
        for channel in Channel::ALL {
            for &value in black_planes.get(channel).data() {
                prop_assert_eq!(value, 0.0);
            }
        }

        let samples_at_white = vec![format.white_level(); width * height];
        let white_mosaic = Mosaic::new(width, height, samples_at_white, format)
            .expect("white-level mosaic is valid");
        let white_planes = white_mosaic.split();
        for channel in Channel::ALL {
            for &value in white_planes.get(channel).data() {
                prop_assert_eq!(value, 1.0);
            }
        }
    }
}
