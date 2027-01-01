use crate::channel::{CfaPattern, Channel};
use crate::error::MosaicError;
use crate::planes::{Plane, Planes};

/// Layout and sample range of a Bayer mosaic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MosaicFormat {
    cfa: CfaPattern,
    black_levels: [u16; 4],
    white_level: u16,
    bit_depth: u8,
}

impl MosaicFormat {
    /// Creates a validated mosaic format.
    ///
    /// # Errors
    ///
    /// Returns an error if the bit depth is outside `1..=16`, if the white
    /// level exceeds the maximum sample, or if any black level is not below
    /// the white level.
    pub fn new(
        cfa: CfaPattern,
        black_levels: [u16; 4],
        white_level: u16,
        bit_depth: u8,
    ) -> Result<Self, MosaicError> {
        let Some(max_sample) = max_sample_for(bit_depth) else {
            return Err(MosaicError::InvalidBitDepth { bit_depth });
        };
        if white_level > max_sample {
            return Err(MosaicError::WhiteLevelTooHigh {
                white_level,
                max_sample,
                bit_depth,
            });
        }
        for channel in Channel::ALL {
            let black_level = black_levels[channel.index()];
            if black_level >= white_level {
                return Err(MosaicError::BlackLevelTooHigh {
                    channel,
                    black_level,
                    white_level,
                });
            }
        }
        Ok(Self {
            cfa,
            black_levels,
            white_level,
            bit_depth,
        })
    }

    /// Returns the color filter array pattern.
    pub fn cfa(&self) -> CfaPattern {
        self.cfa
    }

    /// Returns the black levels indexed by [`Channel::index`].
    pub fn black_levels(&self) -> [u16; 4] {
        self.black_levels
    }

    /// Returns the black level of one channel.
    pub fn black_level(&self, channel: Channel) -> u16 {
        self.black_levels[channel.index()]
    }

    /// Returns the white level.
    pub fn white_level(&self) -> u16 {
        self.white_level
    }

    /// Returns the bit depth.
    pub fn bit_depth(&self) -> u8 {
        self.bit_depth
    }

    /// Returns the largest sample value allowed by the bit depth.
    pub fn max_sample(&self) -> u16 {
        match self.bit_depth {
            16 => u16::MAX,
            depth => (1u16 << depth) - 1,
        }
    }
}

fn max_sample_for(bit_depth: u8) -> Option<u16> {
    match bit_depth {
        1..=15 => Some((1u16 << bit_depth) - 1),
        16 => Some(u16::MAX),
        _ => None,
    }
}

#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the value is rounded and clamped to 0..=u16::MAX before the cast"
)]
fn sample_from_value(value: f32, black: f32, range: f32, max_sample: u16) -> u16 {
    let scaled = value * range + black;
    if scaled.is_nan() {
        return 0;
    }
    let clamped = scaled.round().clamp(0.0, f32::from(max_sample));
    clamped as u16
}

/// A Bayer mosaic with row-major samples.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mosaic {
    width: usize,
    height: usize,
    samples: Vec<u16>,
    format: MosaicFormat,
}

impl Mosaic {
    /// Creates a validated mosaic.
    ///
    /// # Errors
    ///
    /// Returns an error if a dimension is zero or odd, if the dimensions
    /// overflow or do not match the sample count, or if a sample exceeds the
    /// format's maximum.
    pub fn new(
        width: usize,
        height: usize,
        samples: Vec<u16>,
        format: MosaicFormat,
    ) -> Result<Self, MosaicError> {
        if width == 0 || height == 0 {
            return Err(MosaicError::ZeroDimension { width, height });
        }
        if width % 2 != 0 || height % 2 != 0 {
            return Err(MosaicError::OddDimension { width, height });
        }
        let Some(expected) = width.checked_mul(height) else {
            return Err(MosaicError::DimensionsOverflow { width, height });
        };
        if samples.len() != expected {
            return Err(MosaicError::LengthMismatch {
                width,
                height,
                expected,
                actual: samples.len(),
            });
        }
        let max_sample = format.max_sample();
        for (index, &sample) in samples.iter().enumerate() {
            if sample > max_sample {
                return Err(MosaicError::SampleTooHigh {
                    sample,
                    index,
                    max_sample,
                    bit_depth: format.bit_depth(),
                });
            }
        }
        Ok(Self {
            width,
            height,
            samples,
            format,
        })
    }

    /// Returns the mosaic width in pixels.
    pub fn width(&self) -> usize {
        self.width
    }

    /// Returns the mosaic height in pixels.
    pub fn height(&self) -> usize {
        self.height
    }

    /// Returns the row-major samples.
    pub fn samples(&self) -> &[u16] {
        &self.samples
    }

    /// Returns the mosaic format.
    pub fn format(&self) -> &MosaicFormat {
        &self.format
    }

    /// Consumes the mosaic and returns its row-major samples.
    pub fn into_samples(self) -> Vec<u16> {
        self.samples
    }

    /// Rescales the mosaic to a deeper bit depth by an exact left shift.
    ///
    /// Every sample, black level and the white level are multiplied by
    /// `2^(bit_depth - current)`. Returning the same depth clones the mosaic.
    ///
    /// # Errors
    ///
    /// Returns [`MosaicError::InvalidTargetBitDepth`] if the target depth is
    /// lower than the current depth or outside `1..=16`.
    pub fn to_bit_depth(&self, bit_depth: u8) -> Result<Mosaic, MosaicError> {
        let current = self.format.bit_depth();
        if !(1..=16).contains(&bit_depth) || bit_depth < current {
            return Err(MosaicError::InvalidTargetBitDepth {
                from: current,
                to: bit_depth,
            });
        }
        if bit_depth == current {
            return Ok(self.clone());
        }
        let shift = bit_depth - current;
        let samples = self.samples.iter().map(|&sample| sample << shift).collect();
        let format = self.format;
        let black_levels = format.black_levels().map(|level| level << shift);
        let format = MosaicFormat::new(
            format.cfa(),
            black_levels,
            format.white_level() << shift,
            bit_depth,
        )?;
        Mosaic::new(self.width, self.height, samples, format)
    }

    /// Splits the mosaic into four half-size channel planes.
    pub fn split(&self) -> Planes {
        let half_width = self.width / 2;
        let half_height = self.height / 2;
        let capacity = half_width * half_height;
        let mut red = Vec::with_capacity(capacity);
        let mut green_red = Vec::with_capacity(capacity);
        let mut green_blue = Vec::with_capacity(capacity);
        let mut blue = Vec::with_capacity(capacity);

        let black_levels = self.format.black_levels();
        let white_level = self.format.white_level();
        let [black_r, black_g1, black_g2, black_b] = black_levels.map(f32::from);
        let [range_r, range_g1, range_g2, range_b] =
            black_levels.map(|level| f32::from(white_level - level));
        let convert =
            |sample: u16, black: f32, range: f32| -> f32 { (f32::from(sample) - black) / range };
        let cfa = self.format.cfa();

        for rows in self.samples.chunks_exact(self.width * 2) {
            let (top, bottom) = rows.split_at(self.width);
            // Widths are even, so the chunk remainders are empty.
            let (top_pairs, _) = top.as_chunks::<2>();
            let (bottom_pairs, _) = bottom.as_chunks::<2>();
            for ([top_left, top_right], [bottom_left, bottom_right]) in
                top_pairs.iter().zip(bottom_pairs)
            {
                match cfa {
                    CfaPattern::Rggb => {
                        red.push(convert(*top_left, black_r, range_r));
                        green_red.push(convert(*top_right, black_g1, range_g1));
                        green_blue.push(convert(*bottom_left, black_g2, range_g2));
                        blue.push(convert(*bottom_right, black_b, range_b));
                    }
                    CfaPattern::Bggr => {
                        blue.push(convert(*top_left, black_b, range_b));
                        green_blue.push(convert(*top_right, black_g2, range_g2));
                        green_red.push(convert(*bottom_left, black_g1, range_g1));
                        red.push(convert(*bottom_right, black_r, range_r));
                    }
                    CfaPattern::Grbg => {
                        green_red.push(convert(*top_left, black_g1, range_g1));
                        red.push(convert(*top_right, black_r, range_r));
                        blue.push(convert(*bottom_left, black_b, range_b));
                        green_blue.push(convert(*bottom_right, black_g2, range_g2));
                    }
                    CfaPattern::Gbrg => {
                        green_blue.push(convert(*top_left, black_g2, range_g2));
                        blue.push(convert(*top_right, black_b, range_b));
                        red.push(convert(*bottom_left, black_r, range_r));
                        green_red.push(convert(*bottom_right, black_g1, range_g1));
                    }
                }
            }
        }

        Planes::from_array([
            Plane::from_parts(half_width, half_height, red),
            Plane::from_parts(half_width, half_height, green_red),
            Plane::from_parts(half_width, half_height, green_blue),
            Plane::from_parts(half_width, half_height, blue),
        ])
    }

    /// Merges four channel planes into a mosaic, the inverse of [`Self::split`].
    ///
    /// # Errors
    ///
    /// Returns an error if a plane dimension is zero.
    pub fn merge(planes: &Planes, format: MosaicFormat) -> Result<Self, MosaicError> {
        let plane_width = planes.width();
        let plane_height = planes.height();
        if plane_width == 0 || plane_height == 0 {
            return Err(MosaicError::ZeroDimension {
                width: plane_width,
                height: plane_height,
            });
        }

        let cfa = format.cfa();
        let (top_order, bottom_order): ([usize; 2], [usize; 2]) = match cfa {
            CfaPattern::Rggb => ([0, 1], [2, 3]),
            CfaPattern::Bggr => ([3, 2], [1, 0]),
            CfaPattern::Grbg => ([1, 0], [3, 2]),
            CfaPattern::Gbrg => ([2, 3], [0, 1]),
        };
        let black_levels = format.black_levels();
        let white_level = format.white_level();
        let black = black_levels.map(f32::from);
        let range = black_levels.map(|level| f32::from(white_level - level));
        let max_sample = format.max_sample();

        let width = plane_width * 2;
        let height = plane_height * 2;
        let mut samples = Vec::with_capacity(width * height);
        let mut rows =
            Channel::ALL.map(|channel| planes.get(channel).data().chunks_exact(plane_width));

        for _ in 0..plane_height {
            let row_slices: [&[f32]; 4] =
                std::array::from_fn(|index| rows[index].next().unwrap_or(&[]));
            for order in [top_order, bottom_order] {
                let left = order[0];
                let right = order[1];
                let left_row = row_slices[left];
                let right_row = row_slices[right];
                let left_black = black[left];
                let left_range = range[left];
                let right_black = black[right];
                let right_range = range[right];
                for (&left_value, &right_value) in left_row.iter().zip(right_row.iter()) {
                    samples.push(sample_from_value(
                        left_value, left_black, left_range, max_sample,
                    ));
                    samples.push(sample_from_value(
                        right_value,
                        right_black,
                        right_range,
                        max_sample,
                    ));
                }
            }
        }

        Mosaic::new(width, height, samples, format)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn format_12bit() -> MosaicFormat {
        MosaicFormat::new(CfaPattern::Rggb, [100, 200, 300, 400], 1100, 12)
            .expect("valid 12-bit format")
    }

    #[test]
    fn mosaic_format_rejects_bad_bit_depth() {
        for bit_depth in [0, 17, u8::MAX] {
            let result = MosaicFormat::new(CfaPattern::Rggb, [0; 4], 1, bit_depth);
            assert!(result.is_err(), "bit depth {bit_depth} should fail");
        }
    }

    #[test]
    fn mosaic_format_rejects_white_level_above_max_sample() {
        let result = MosaicFormat::new(CfaPattern::Rggb, [0; 4], 4096, 12);
        assert!(result.is_err(), "white level 4096 should fail at 12 bits");
    }

    #[test]
    fn mosaic_format_rejects_black_level_at_or_above_white() {
        assert!(
            MosaicFormat::new(CfaPattern::Rggb, [0, 0, 100, 0], 100, 8).is_err(),
            "black level equal to white should fail"
        );
        assert!(
            MosaicFormat::new(CfaPattern::Rggb, [0, 101, 0, 0], 100, 8).is_err(),
            "black level above white should fail"
        );
    }

    #[test]
    fn mosaic_format_max_sample_covers_edge_bit_depths() {
        for (bit_depth, expected) in [(1, 1), (14, 16_383), (16, 65_535)] {
            let format = MosaicFormat::new(CfaPattern::Bggr, [0; 4], expected, bit_depth)
                .expect("white level equal to max sample is valid");
            assert_eq!(
                format.max_sample(),
                expected,
                "wrong max sample at {bit_depth} bits"
            );
        }
    }

    #[test]
    fn mosaic_format_exposes_its_fields() {
        let black_levels = [10, 20, 30, 40];
        let format =
            MosaicFormat::new(CfaPattern::Grbg, black_levels, 1000, 12).expect("valid format");
        assert_eq!(format.cfa(), CfaPattern::Grbg);
        assert_eq!(format.black_levels(), black_levels);
        assert_eq!(format.black_level(Channel::G2), 30);
        assert_eq!(format.white_level(), 1000);
        assert_eq!(format.bit_depth(), 12);
    }

    #[test]
    fn mosaic_format_error_messages_name_values() {
        let error = MosaicFormat::new(CfaPattern::Rggb, [0; 4], 4096, 12)
            .expect_err("white level above max sample must fail");
        assert_eq!(
            error.to_string(),
            "white level 4096 exceeds maximum sample 4095 for 12 bits"
        );
    }

    #[test]
    fn mosaic_new_rejects_zero_dimensions() {
        let format = format_12bit();
        assert!(
            Mosaic::new(0, 2, Vec::new(), format).is_err(),
            "zero width should fail"
        );
        assert!(
            Mosaic::new(2, 0, Vec::new(), format).is_err(),
            "zero height should fail"
        );
    }

    #[test]
    fn mosaic_new_rejects_odd_dimensions() {
        let format = format_12bit();
        assert!(
            Mosaic::new(3, 2, vec![0; 6], format).is_err(),
            "odd width should fail"
        );
        assert!(
            Mosaic::new(2, 3, vec![0; 6], format).is_err(),
            "odd height should fail"
        );
    }

    #[test]
    fn mosaic_new_rejects_dimension_overflow() {
        let format = format_12bit();
        let error = Mosaic::new(usize::MAX - 1, 2, Vec::new(), format)
            .expect_err("overflowing dimensions should fail");
        assert_eq!(
            error.to_string(),
            format!("dimensions {}x2 overflow", usize::MAX - 1)
        );
    }

    #[test]
    fn mosaic_new_rejects_wrong_sample_count() {
        let format = format_12bit();
        let error = Mosaic::new(4, 2, vec![0; 7], format).expect_err("short data should fail");
        assert_eq!(error.to_string(), "expected 8 samples for 4x2, got 7");
        assert!(
            Mosaic::new(4, 2, vec![0; 9], format).is_err(),
            "long data should fail"
        );
    }

    #[test]
    fn mosaic_new_rejects_sample_above_max_and_reports_first() {
        let format = format_12bit();
        let mut samples = vec![0; 8];
        samples[5] = 4096;
        samples[7] = 5000;
        let error = Mosaic::new(4, 2, samples, format).expect_err("sample above max should fail");
        assert_eq!(
            error.to_string(),
            "sample 4096 at index 5 exceeds 4095, the maximum for 12 bits"
        );
    }

    #[test]
    fn mosaic_new_accepts_valid_samples_and_exposes_fields() {
        let format = format_12bit();
        let samples = vec![4095, 0, 1, 2, 3, 4, 5, 6];
        let mosaic = Mosaic::new(4, 2, samples.clone(), format).expect("valid mosaic");
        assert_eq!(mosaic.width(), 4);
        assert_eq!(mosaic.height(), 2);
        assert_eq!(mosaic.samples(), samples);
        assert_eq!(mosaic.format(), &format);
        assert_eq!(mosaic.into_samples(), samples);
    }

    #[test]
    fn split_converts_samples_to_channel_planes() {
        let format = MosaicFormat::new(CfaPattern::Rggb, [100, 200, 300, 400], 1100, 12)
            .expect("valid format");
        let samples = vec![600, 650, 50, 2000, 700, 750, 100, 50];
        let mosaic = Mosaic::new(4, 2, samples, format).expect("valid mosaic");
        let planes = mosaic.split();

        assert_eq!(planes.width(), 2);
        assert_eq!(planes.height(), 1);
        assert_eq!(planes.get(Channel::R).width(), 2);
        assert_eq!(planes.get(Channel::R).height(), 1);
        assert_eq!(planes.get(Channel::R).data(), &[0.5, -0.05]);
        assert_eq!(planes.get(Channel::G1).data(), &[0.5, 2.0]);
        assert_eq!(planes.get(Channel::G2).data(), &[0.5, -0.25]);
        assert_eq!(planes.get(Channel::B).data(), &[0.5, -0.5]);
    }

    #[test]
    fn merge_converts_planes_rounding_and_clamping() {
        let format = MosaicFormat::new(CfaPattern::Rggb, [0, 1024, 0, 1024], 2048, 12)
            .expect("valid format");
        let planes = Planes::new([
            Plane::new(2, 1, vec![0.500_244_14, 10.0]).expect("valid R plane"),
            Plane::new(2, 1, vec![0.001_464_843_8, -2.0]).expect("valid G1 plane"),
            Plane::new(2, 1, vec![f32::NAN, 1.0]).expect("valid G2 plane"),
            Plane::new(2, 1, vec![0.0, -0.999_511_7]).expect("valid B plane"),
        ])
        .expect("matching planes");

        let mosaic = Mosaic::merge(&planes, format).expect("merge should succeed");

        assert_eq!(mosaic.width(), 4);
        assert_eq!(mosaic.height(), 2);
        assert_eq!(mosaic.samples(), &[1025, 1026, 4095, 0, 0, 1024, 2048, 1]);
        assert_eq!(mosaic.format(), &format);
    }

    #[test]
    fn to_bit_depth_scales_fourteen_to_sixteen_bits_exactly() {
        let format =
            MosaicFormat::new(CfaPattern::Rggb, [511; 4], 16_383, 14).expect("valid 14-bit format");
        let samples = vec![0, 511, 16_383, 8192];
        let mosaic = Mosaic::new(2, 2, samples, format).expect("valid mosaic");

        let scaled = mosaic.to_bit_depth(16).expect("16 bits is deeper");

        assert_eq!(scaled.width(), 2);
        assert_eq!(scaled.height(), 2);
        assert_eq!(scaled.samples(), &[0, 2044, 65_532, 32_768]);
        assert_eq!(scaled.format().black_levels(), [2044; 4]);
        assert_eq!(scaled.format().white_level(), 65_532);
        assert_eq!(scaled.format().bit_depth(), 16);
        assert_eq!(scaled.format().cfa(), CfaPattern::Rggb);
    }

    #[test]
    fn to_bit_depth_rejects_lower_or_invalid_depths_with_both_depths() {
        let format =
            MosaicFormat::new(CfaPattern::Rggb, [511; 4], 16_383, 14).expect("valid 14-bit format");
        let mosaic = Mosaic::new(2, 2, vec![0; 4], format).expect("valid mosaic");

        for target in [13, 1, 0, 17] {
            let error = mosaic
                .to_bit_depth(target)
                .expect_err("lower or invalid target depth must fail");
            assert_eq!(
                error.to_string(),
                format!("cannot convert from 14 bits to {target} bits"),
                "wrong message for target {target}"
            );
        }
        assert_eq!(
            mosaic.to_bit_depth(14).expect("same depth is valid"),
            mosaic,
            "same depth should return a clone"
        );
    }

    #[test]
    fn merge_rejects_zero_plane_dimensions() {
        let format = MosaicFormat::new(CfaPattern::Rggb, [0; 4], 100, 8).expect("valid format");

        let zero_width = Planes::new(std::array::from_fn(|_| {
            Plane::new(0, 1, Vec::new()).expect("valid empty plane")
        }))
        .expect("matching planes");
        let error = Mosaic::merge(&zero_width, format).expect_err("zero width should fail");
        assert_eq!(error.to_string(), "dimensions 0x1 must not be zero");

        let zero_height = Planes::new(std::array::from_fn(|_| {
            Plane::new(2, 0, Vec::new()).expect("valid empty plane")
        }))
        .expect("matching planes");
        let error = Mosaic::merge(&zero_height, format).expect_err("zero height should fail");
        assert_eq!(error.to_string(), "dimensions 2x0 must not be zero");
    }
}
