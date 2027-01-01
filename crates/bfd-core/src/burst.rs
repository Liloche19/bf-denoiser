//! Streaming reference image built from a burst of mosaics.

use crate::cast::{f64_to_f32, usize_to_f64};
use crate::channel::{CfaPattern, Channel};
use crate::error::MosaicError;
use crate::mosaic::Mosaic;
use crate::planes::{Plane, Planes};

/// Shape and CFA pattern shared by the frames of one burst.
#[derive(Debug, Clone, Copy)]
struct BurstShape {
    width: usize,
    height: usize,
    cfa: CfaPattern,
}

/// Averages a burst of mosaics into one set of channel planes.
///
/// Frames are accumulated in `f64` sums as they are added, so a long burst
/// (for example 40 frames of a 32 MP sensor) never has to be held in memory
/// at once.
#[derive(Debug)]
pub struct BurstAverage {
    shape: Option<BurstShape>,
    sums: [Vec<f64>; 4],
    count: usize,
}

impl Default for BurstAverage {
    fn default() -> Self {
        Self {
            shape: None,
            sums: std::array::from_fn(|_| Vec::new()),
            count: 0,
        }
    }
}

impl BurstAverage {
    /// Creates an empty accumulator.
    pub fn new() -> Self {
        Self::default()
    }

    /// Normalises and adds one mosaic to the burst average.
    ///
    /// Each mosaic is normalised with its own black and white levels, so
    /// frames with different black levels can be mixed.
    ///
    /// # Errors
    ///
    /// Returns [`MosaicError::DimensionsMismatch`] or
    /// [`MosaicError::CfaMismatch`] if the mosaic differs from the first
    /// frame's size or CFA pattern.
    pub fn add(&mut self, mosaic: &Mosaic) -> Result<(), MosaicError> {
        let shape = BurstShape {
            width: mosaic.width(),
            height: mosaic.height(),
            cfa: mosaic.format().cfa(),
        };
        if let Some(expected) = self.shape {
            if shape.width != expected.width || shape.height != expected.height {
                return Err(MosaicError::DimensionsMismatch {
                    width: shape.width,
                    height: shape.height,
                    expected_width: expected.width,
                    expected_height: expected.height,
                });
            }
            if shape.cfa != expected.cfa {
                return Err(MosaicError::CfaMismatch {
                    cfa: shape.cfa,
                    expected: expected.cfa,
                });
            }
        }
        let planes = mosaic.split();
        if self.shape.is_none() {
            let plane_len = planes.get(Channel::R).data().len();
            self.sums = std::array::from_fn(|_| vec![0.0; plane_len]);
            self.shape = Some(shape);
        }
        for channel in Channel::ALL {
            let sum = &mut self.sums[channel.index()];
            for (accumulator, &value) in sum.iter_mut().zip(planes.get(channel).data()) {
                *accumulator += f64::from(value);
            }
        }
        self.count += 1;
        Ok(())
    }

    /// Returns the number of frames added so far.
    pub fn count(&self) -> usize {
        self.count
    }

    /// Returns the mean planes as `f32`.
    ///
    /// # Errors
    ///
    /// Returns [`MosaicError::EmptyBurst`] if no frame was added.
    pub fn finish(self) -> Result<Planes, MosaicError> {
        let Some(shape) = self.shape else {
            return Err(MosaicError::EmptyBurst);
        };
        let count = usize_to_f64(self.count);
        let plane_width = shape.width / 2;
        let plane_height = shape.height / 2;
        let planes = self.sums.map(|sums| {
            let data = sums
                .into_iter()
                .map(|sum| f64_to_f32(sum / count))
                .collect();
            Plane::from_parts(plane_width, plane_height, data)
        });
        Ok(Planes::from_array(planes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::channel::{CfaPattern, Channel};
    use crate::mosaic::MosaicFormat;

    fn mosaic(format: MosaicFormat, samples: [u16; 4]) -> Mosaic {
        Mosaic::new(2, 2, samples.to_vec(), format).expect("valid test mosaic")
    }

    fn format(black: u16, white: u16) -> MosaicFormat {
        MosaicFormat::new(CfaPattern::Rggb, [black; 4], white, 8).expect("valid test format")
    }

    #[test]
    fn burst_average_means_three_frames_with_different_black_levels() {
        let mut burst = BurstAverage::new();
        assert_eq!(burst.count(), 0, "new burst must be empty");

        burst
            .add(&mosaic(format(0, 64), [0, 32, 64, 0]))
            .expect("first frame is accepted");
        assert_eq!(burst.count(), 1, "one frame added");
        burst
            .add(&mosaic(format(64, 192), [192, 128, 192, 192]))
            .expect("second frame with other levels is accepted");
        assert_eq!(burst.count(), 2, "two frames added");
        burst
            .add(&mosaic(format(32, 160), [96, 96, 160, 96]))
            .expect("third frame with other levels is accepted");
        assert_eq!(burst.count(), 3, "three frames added");

        let planes = burst.finish().expect("burst with frames has a mean");
        assert_eq!(planes.width(), 1, "mean plane width");
        assert_eq!(planes.height(), 1, "mean plane height");
        assert_eq!(planes.get(Channel::R).data(), &[0.5], "mean R");
        assert_eq!(planes.get(Channel::G1).data(), &[0.5], "mean G1");
        assert_eq!(planes.get(Channel::G2).data(), &[1.0], "mean G2");
        assert_eq!(planes.get(Channel::B).data(), &[0.5], "mean B");
    }

    #[test]
    fn burst_average_rejects_size_mismatch() {
        let mut burst = BurstAverage::new();
        burst
            .add(&mosaic(format(0, 64), [0, 32, 64, 0]))
            .expect("first frame is accepted");
        let larger = Mosaic::new(4, 2, vec![0; 8], format(0, 64)).expect("valid larger mosaic");

        let error = burst.add(&larger).expect_err("larger frame must fail");
        assert_eq!(
            error,
            MosaicError::DimensionsMismatch {
                width: 4,
                height: 2,
                expected_width: 2,
                expected_height: 2,
            }
        );
    }

    #[test]
    fn burst_average_rejects_cfa_mismatch() {
        let mut burst = BurstAverage::new();
        burst
            .add(&mosaic(format(0, 64), [0, 32, 64, 0]))
            .expect("first frame is accepted");
        let other_cfa = MosaicFormat::new(CfaPattern::Bggr, [0; 4], 64, 8).expect("valid format");

        let error = burst
            .add(&mosaic(other_cfa, [0, 32, 64, 0]))
            .expect_err("different CFA must fail");
        assert_eq!(
            error,
            MosaicError::CfaMismatch {
                cfa: CfaPattern::Bggr,
                expected: CfaPattern::Rggb,
            }
        );
    }

    #[test]
    fn burst_average_finish_without_frames_is_error() {
        assert_eq!(BurstAverage::default().count(), 0, "default is empty");
        let error = BurstAverage::new()
            .finish()
            .expect_err("empty burst must fail");
        assert_eq!(error, MosaicError::EmptyBurst);
    }
}
