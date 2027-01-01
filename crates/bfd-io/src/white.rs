//! Real sensor saturation white level of Canon CR2 and CR3 files.
//!
//! Canon's metadata white level is a linearity limit or specular white, not
//! the sensor saturation: rawler reports 12735 for the R7 (from its linearity
//! upper margin) while the sensor clips at 16383, and the 70D reports 12277 at
//! ISO 100 while it clips at 13583. To keep the output DNG calibrated, the
//! white level has to be the real saturation level:
//!
//! 1. Look for a saturation spike in the active-area histograms, per CFA
//!    channel. From the highest code down to `ceil(0.75 * metadata_white)`,
//!    the first code with at least 100 pixels, at least four times the largest
//!    count in the 32 codes below (a maximum so combed high-ISO histograms do
//!    not pass), and more pixels than the whole histogram above it (hot pixels
//!    exceed saturation) is the channel's spike. Take the lowest channel
//!    spike; spikes within 0.1% of the code range above it belong to the same
//!    saturation and the highest of that group wins. That keeps the R7's
//!    greens at 16383 when its blue clips at 16372 or 16376.
//! 2. If no channel has a spike, use the measured table from our
//!    burnt-highlight test files.
//! 3. Otherwise keep the metadata white level (CR3 code range, CR2 rawler
//!    level).
//!
//! DNG input is not resolved here: its `WhiteLevel` tag is kept untouched so
//! our own DNG files round trip.

use bfd_core::CfaPattern;
use rawler::exif::Exif;

/// Minimum number of pixels at a code for it to be a saturation spike.
const MIN_SPIKE_COUNT: u64 = 100;
/// A spike must hold at least this many times the largest count in the 32
/// codes below it.
const SPIKE_RATIO: u64 = 4;
/// Number of codes below a candidate compared with its count.
const SPIKE_WINDOW: usize = 32;
/// Spikes within one thousandth of the code range above the lowest belong to
/// the same saturation (16 codes at 14 bits).
const SPIKE_GROUP_DIVISOR: u16 = 1000;
/// Saturation levels measured from our burnt-highlight test files, keyed by
/// rawler's clean model name and an inclusive ISO range (`None` is unbounded).
const MEASURED_LEVELS: &[(&str, Option<u32>, Option<u32>, u16)] = &[
    ("EOS R7", None, None, 16_383),
    ("EOS 70D", Some(100), Some(100), 13_583),
    ("EOS 70D", Some(200), Some(6400), 15_303),
    ("EOS 70D", Some(12_800), None, 16_383),
];

/// Counts raw codes per CFA channel over the active area.
pub(crate) fn channel_histograms(
    samples: &[u16],
    frame_width: usize,
    area: (usize, usize, usize, usize),
    pattern: CfaPattern,
    max_code: u16,
) -> [Vec<u64>; 4] {
    let size = usize::from(max_code) + 1;
    let mut histograms = std::array::from_fn(|_| vec![0_u64; size]);
    let (origin_x, origin_y, width, height) = area;
    for y in 0..height {
        let start = (origin_y + y) * frame_width + origin_x;
        for (x, &sample) in samples[start..start + width].iter().enumerate() {
            let channel = pattern.channel_at(x, y).index();
            if let Some(count) = histograms[channel].get_mut(usize::from(sample)) {
                *count += 1;
            }
        }
    }
    histograms
}

/// Returns the EXIF ISO value: speed ratings, then ISO speed, then
/// recommended exposure index.
pub(crate) fn exif_iso(exif: &Exif) -> Option<u32> {
    exif.iso_speed_ratings
        .map(u32::from)
        .or(exif.iso_speed)
        .or(exif.recommended_exposure_index)
}

/// Chooses the real saturation white level for a CR2 or CR3 image.
pub(crate) fn resolve_white_level(
    histograms: &[Vec<u64>; 4],
    metadata_white: u16,
    model: &str,
    iso: Option<u32>,
    max_code: u16,
) -> u16 {
    let metadata_white = metadata_white.min(max_code);
    if let Some(level) = saturation_level(histograms, metadata_white, max_code) {
        return level.min(max_code);
    }
    if let Some(level) = measured_level(model, iso) {
        return level.min(max_code);
    }
    metadata_white
}

fn saturation_level(histograms: &[Vec<u64>; 4], metadata_white: u16, max_code: u16) -> Option<u16> {
    let spikes: [Option<u16>; 4] =
        std::array::from_fn(|index| channel_spike(&histograms[index], metadata_white));
    let lowest = spikes.into_iter().flatten().min()?;
    let tolerance = max_code / SPIKE_GROUP_DIVISOR;
    spikes
        .into_iter()
        .flatten()
        .filter(|&spike| spike - lowest <= tolerance)
        .max()
}

fn channel_spike(histogram: &[u64], metadata_white: u16) -> Option<u16> {
    let highest = histogram.len().checked_sub(1)?;
    let lowest = usize::from(ceil_three_quarters(metadata_white));
    if lowest > highest {
        return None;
    }
    let mut above = 0_u64;
    for code in (lowest..=highest).rev() {
        let count = histogram[code];
        let window_start = code.saturating_sub(SPIKE_WINDOW);
        let below_max = histogram[window_start..code]
            .iter()
            .copied()
            .fold(0_u64, u64::max);
        if count >= MIN_SPIKE_COUNT && count >= SPIKE_RATIO * below_max && count > above {
            return u16::try_from(code).ok();
        }
        above += count;
    }
    None
}

fn ceil_three_quarters(value: u16) -> u16 {
    let scaled = 3 * u32::from(value);
    u16::try_from(scaled.div_ceil(4)).unwrap_or(u16::MAX)
}

fn measured_level(model: &str, iso: Option<u32>) -> Option<u16> {
    MEASURED_LEVELS
        .iter()
        .find_map(|&(camera, min_iso, max_iso, level)| {
            let in_range = min_iso.is_none_or(|min| iso.is_some_and(|iso| iso >= min))
                && max_iso.is_none_or(|max| iso.is_some_and(|iso| iso <= max));
            (camera == model && in_range).then_some(level)
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use bfd_core::Channel;

    const MAX_CODE: u16 = 16_383;

    fn empty_histograms(max_code: u16) -> [Vec<u64>; 4] {
        std::array::from_fn(|_| vec![0_u64; usize::from(max_code) + 1])
    }

    fn set(histogram: &mut [u64], code: u16, count: u64) {
        histogram[usize::from(code)] = count;
    }

    fn add(histogram: &mut [u64], code: u16, count: u64) {
        histogram[usize::from(code)] += count;
    }

    fn set_spike(histograms: &mut [Vec<u64>; 4], channel: Channel, spike: u16, count: u64) {
        set(&mut histograms[channel.index()], spike, count);
    }

    fn add_above(histograms: &mut [Vec<u64>; 4], channel: Channel, spike: u16, count: u64) {
        let histogram = &mut histograms[channel.index()];
        for offset in 1..=count {
            let code = u16::try_from(u32::from(spike) + u32::try_from(offset).expect("fits"))
                .expect("test code fits in 16 bits");
            if usize::from(code) < histogram.len() {
                add(histogram, code, 1);
            }
        }
    }

    fn resolve(
        histograms: &[Vec<u64>; 4],
        metadata_white: u16,
        model: &str,
        iso: Option<u32>,
    ) -> u16 {
        resolve_white_level(histograms, metadata_white, model, iso, MAX_CODE)
    }

    #[test]
    fn seventy_d_iso100_highlights_clip_at_13583() {
        let mut histograms = empty_histograms(MAX_CODE);
        // R has no spike (smooth until 11619).
        for code in 0..=11_619_u16 {
            set(&mut histograms[Channel::R.index()], code, 1_000);
        }
        set_spike(&mut histograms, Channel::G1, 13_583, 1_924_639);
        add_above(&mut histograms, Channel::G1, 13_583, 128);
        set_spike(&mut histograms, Channel::G2, 13_583, 1_922_155);
        add_above(&mut histograms, Channel::G2, 13_583, 120);
        set_spike(&mut histograms, Channel::B, 13_583, 656_161);
        set(&mut histograms[Channel::B.index()], 13_639, 42);
        add_above(&mut histograms, Channel::B, 13_583, 3);
        assert_eq!(resolve(&histograms, 12_277, "EOS 70D", Some(100)), 13_583);
    }

    #[test]
    fn seventy_d_iso1600_highlights_clip_at_15303() {
        let mut histograms = empty_histograms(MAX_CODE);
        for code in 0..=11_619_u16 {
            set(&mut histograms[Channel::R.index()], code, 1_000);
        }
        set_spike(&mut histograms, Channel::G1, 15_303, 1_578_383);
        add_above(&mut histograms, Channel::G1, 15_303, 153);
        set_spike(&mut histograms, Channel::G2, 15_303, 1_587_673);
        add_above(&mut histograms, Channel::G2, 15_303, 157);
        set_spike(&mut histograms, Channel::B, 15_303, 179);
        for code in 15_271..15_303_u16 {
            set(&mut histograms[Channel::B.index()], code, 12);
        }
        assert_eq!(resolve(&histograms, 15_092, "EOS 70D", Some(1600)), 15_303);
    }

    #[test]
    fn seventy_d_iso12800_ignores_spikes_outside_the_group() {
        let mut histograms = empty_histograms(MAX_CODE);
        set_spike(&mut histograms, Channel::R, 15_382, 458);
        set_spike(&mut histograms, Channel::G1, 15_303, 2_350);
        add_above(&mut histograms, Channel::G1, 15_303, 3);
        set_spike(&mut histograms, Channel::G2, 15_303, 2_403);
        add_above(&mut histograms, Channel::G2, 15_303, 2);
        set_spike(&mut histograms, Channel::B, 15_432, 1_038);
        add_above(&mut histograms, Channel::B, 15_432, 2);
        assert_eq!(
            resolve(&histograms, 15_092, "EOS 70D", Some(12_800)),
            15_303
        );
    }

    #[test]
    fn r7_blue_and_greens_share_saturation_at_16383() {
        let mut histograms = empty_histograms(MAX_CODE);
        for code in 0..=11_619_u16 {
            set(&mut histograms[Channel::R.index()], code, 1_000);
        }
        set_spike(&mut histograms, Channel::G1, 16_383, 1_036_000);
        set_spike(&mut histograms, Channel::G2, 16_383, 1_036_000);
        set_spike(&mut histograms, Channel::B, 16_372, 346_990);
        set(&mut histograms[Channel::B.index()], 16_368, 498);
        assert_eq!(resolve(&histograms, 16_383, "EOS R7", Some(100)), 16_383);
    }

    #[test]
    fn r7_hot_pixels_without_burnt_area_use_the_measured_table() {
        for hot in [27_u64, 64] {
            let mut histograms = empty_histograms(MAX_CODE);
            set(&mut histograms[Channel::G1.index()], 16_383, hot);
            assert_eq!(resolve(&histograms, 12_735, "EOS R7", Some(3200)), 16_383);
        }
    }

    #[test]
    fn seventy_d_hot_pixels_without_burnt_area_use_the_measured_table() {
        for hot in [21_u64, 24] {
            let mut histograms = empty_histograms(MAX_CODE);
            set(&mut histograms[Channel::G1.index()], 13_583, hot);
            assert_eq!(resolve(&histograms, 12_277, "EOS 70D", Some(100)), 13_583);
        }
    }

    #[test]
    fn smooth_ramp_has_no_saturation_spike() {
        let mut histograms = empty_histograms(MAX_CODE);
        for channel in Channel::ALL {
            for code in 0..=MAX_CODE {
                set(
                    &mut histograms[channel.index()],
                    code,
                    1_000 + u64::from(code) / 16,
                );
            }
        }
        assert_eq!(resolve(&histograms, 15_092, "Unknown", Some(800)), 15_092);
    }

    #[test]
    fn flat_dark_image_has_no_saturation_spike() {
        let mut histograms = empty_histograms(MAX_CODE);
        for channel in Channel::ALL {
            set(&mut histograms[channel.index()], 2_048, 1_000_000);
        }
        assert_eq!(resolve(&histograms, 15_303, "Unknown", Some(800)), 15_303);
    }

    #[test]
    fn combed_histogram_has_no_saturation_spike() {
        let mut histograms = empty_histograms(MAX_CODE);
        for channel in Channel::ALL {
            for code in (0..=MAX_CODE).step_by(4) {
                set(
                    &mut histograms[channel.index()],
                    code,
                    2_000 - u64::from(code) / 32,
                );
            }
        }
        assert_eq!(resolve(&histograms, 15_092, "Unknown", Some(800)), 15_092);
    }

    #[test]
    fn group_rule_takes_the_highest_spike_within_tolerance() {
        let mut histograms = empty_histograms(MAX_CODE);
        set_spike(&mut histograms, Channel::R, 15_000, 1_000);
        set_spike(&mut histograms, Channel::G1, 15_016, 1_000);
        set_spike(&mut histograms, Channel::G2, 15_017, 1_000);
        assert_eq!(resolve(&histograms, 15_000, "Unknown", Some(800)), 15_016);
    }

    #[test]
    fn measured_table_covers_both_cameras() {
        let histograms = empty_histograms(MAX_CODE);
        for iso in [Some(100), Some(800), Some(32_000), None] {
            assert_eq!(
                resolve(&histograms, 12_735, "EOS R7", iso),
                16_383,
                "R7 at ISO {iso:?}"
            );
        }
        assert_eq!(resolve(&histograms, 15_092, "EOS 70D", Some(100)), 13_583);
        for iso in [
            Some(200),
            Some(400),
            Some(800),
            Some(1600),
            Some(3200),
            Some(6400),
        ] {
            assert_eq!(
                resolve(&histograms, 15_092, "EOS 70D", iso),
                15_303,
                "70D at ISO {iso:?}"
            );
        }
        for iso in [Some(12_800), Some(25_600)] {
            assert_eq!(
                resolve(&histograms, 15_092, "EOS 70D", iso),
                16_383,
                "70D at ISO {iso:?}"
            );
        }
    }

    #[test]
    fn unmeasured_cases_fall_back_to_metadata() {
        let histograms = empty_histograms(MAX_CODE);
        assert_eq!(
            resolve(&histograms, 15_092, "EOS 5D Mark IV", Some(800)),
            15_092
        );
        for iso in [None, Some(101), Some(125), Some(160)] {
            assert_eq!(
                resolve(&histograms, 15_092, "EOS 70D", iso),
                15_092,
                "70D at ISO {iso:?}"
            );
        }
    }

    #[test]
    fn white_level_never_exceeds_the_bit_depth_max() {
        let histograms = empty_histograms(MAX_CODE);
        assert_eq!(
            resolve(&histograms, 20_000, "Unknown", None),
            16_383,
            "metadata is clamped to the bit depth maximum"
        );
        assert_eq!(
            resolve_white_level(&histograms, 12_735, "EOS R7", Some(800), 4_095),
            4_095,
            "the measured table is clamped to the bit depth maximum"
        );
    }

    #[test]
    fn channel_histograms_count_the_active_area_per_channel() {
        let frame_width = 6;
        let frame_height = 4;
        let samples: Vec<u16> = (0..frame_height)
            .flat_map(|row| (0..frame_width).map(move |col| row * 10 + col))
            .map(|sample| u16::try_from(sample).expect("sample fits"))
            .collect();
        let histograms =
            channel_histograms(&samples, frame_width, (1, 1, 4, 2), CfaPattern::Rggb, 40);
        let expected = [
            (Channel::R, [11_u16, 13]),
            (Channel::G1, [12, 14]),
            (Channel::G2, [21, 23]),
            (Channel::B, [22, 24]),
        ];
        for (channel, codes) in expected {
            for code in codes {
                assert_eq!(
                    histograms[channel.index()][usize::from(code)],
                    1,
                    "{channel:?} code {code}"
                );
            }
            let total: u64 = histograms[channel.index()].iter().sum();
            assert_eq!(total, 2, "{channel:?} pixel count");
        }
    }

    #[test]
    fn iso_comes_from_speed_ratings_then_speed_then_rei() {
        let mut exif = Exif::default();
        assert_eq!(exif_iso(&exif), None);
        exif.recommended_exposure_index = Some(6400);
        assert_eq!(exif_iso(&exif), Some(6400));
        exif.iso_speed = Some(3200);
        assert_eq!(exif_iso(&exif), Some(3200));
        exif.iso_speed_ratings = Some(1600);
        assert_eq!(exif_iso(&exif), Some(1600));
    }
}
