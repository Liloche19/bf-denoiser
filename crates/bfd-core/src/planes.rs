use crate::channel::Channel;
use crate::error::MosaicError;

/// A single channel plane of `f32` samples in row-major order.
#[derive(Debug, Clone, PartialEq)]
pub struct Plane {
    width: usize,
    height: usize,
    data: Vec<f32>,
}

impl Plane {
    /// Creates a plane whose data length matches `width * height`.
    ///
    /// # Errors
    ///
    /// Returns an error if the dimensions overflow or the data length does not
    /// match `width * height`.
    pub fn new(width: usize, height: usize, data: Vec<f32>) -> Result<Self, MosaicError> {
        let Some(expected) = width.checked_mul(height) else {
            return Err(MosaicError::DimensionsOverflow { width, height });
        };
        if data.len() != expected {
            return Err(MosaicError::LengthMismatch {
                width,
                height,
                expected,
                actual: data.len(),
            });
        }
        Ok(Self::from_parts(width, height, data))
    }

    pub(crate) fn from_parts(width: usize, height: usize, data: Vec<f32>) -> Self {
        Self {
            width,
            height,
            data,
        }
    }

    /// Returns the plane width.
    pub fn width(&self) -> usize {
        self.width
    }

    /// Returns the plane height.
    pub fn height(&self) -> usize {
        self.height
    }

    /// Returns the plane samples.
    pub fn data(&self) -> &[f32] {
        &self.data
    }

    /// Returns the plane samples mutably.
    pub fn data_mut(&mut self) -> &mut [f32] {
        &mut self.data
    }
}

/// The four channel planes of a mosaic, indexed by [`Channel`].
#[derive(Debug, Clone, PartialEq)]
pub struct Planes {
    planes: [Plane; 4],
}

impl Planes {
    /// Creates a plane set from four equally sized planes.
    ///
    /// # Errors
    ///
    /// Returns an error if the planes do not all have the same dimensions.
    pub fn new(planes: [Plane; 4]) -> Result<Self, MosaicError> {
        let reference = &planes[Channel::R.index()];
        let expected_width = reference.width();
        let expected_height = reference.height();
        for channel in Channel::ALL {
            let plane = &planes[channel.index()];
            if plane.width() != expected_width || plane.height() != expected_height {
                return Err(MosaicError::PlaneSizeMismatch {
                    channel,
                    width: plane.width(),
                    height: plane.height(),
                    expected_width,
                    expected_height,
                });
            }
        }
        Ok(Self::from_array(planes))
    }

    pub(crate) fn from_array(planes: [Plane; 4]) -> Self {
        Self { planes }
    }

    /// Returns the plane for `channel`.
    pub fn get(&self, channel: Channel) -> &Plane {
        &self.planes[channel.index()]
    }

    /// Returns the plane for `channel` mutably.
    pub fn get_mut(&mut self, channel: Channel) -> &mut Plane {
        &mut self.planes[channel.index()]
    }

    /// Returns the common plane width.
    pub fn width(&self) -> usize {
        self.planes[Channel::R.index()].width()
    }

    /// Returns the common plane height.
    pub fn height(&self) -> usize {
        self.planes[Channel::R.index()].height()
    }
}

#[cfg(test)]
mod tests {
    use super::{Plane, Planes};
    use crate::channel::Channel;
    use crate::error::MosaicError;

    fn plane(width: usize, height: usize, value: f32) -> Plane {
        Plane::new(width, height, vec![value; width * height]).expect("valid plane")
    }

    #[test]
    fn plane_new_validates_length_and_overflow() {
        let plane = Plane::new(2, 2, vec![1.5, 2.5, 3.5, 4.5]).expect("valid plane");
        assert_eq!(plane.width(), 2);
        assert_eq!(plane.height(), 2);
        assert_eq!(plane.data(), &[1.5, 2.5, 3.5, 4.5]);

        let error = Plane::new(2, 2, vec![0.0; 3]).expect_err("short data should fail");
        assert_eq!(error.to_string(), "expected 4 samples for 2x2, got 3");

        let overflow = Plane::new(usize::MAX - 1, 2, Vec::new())
            .expect_err("overflowing dimensions should fail");
        assert_eq!(
            overflow,
            MosaicError::DimensionsOverflow {
                width: usize::MAX - 1,
                height: 2,
            }
        );
    }

    #[test]
    fn plane_data_mut_allows_editing() {
        let mut plane = Plane::new(2, 1, vec![0.0, 1.0]).expect("valid plane");
        plane.data_mut()[1] = 2.5;
        assert_eq!(plane.data(), &[0.0, 2.5]);
    }

    #[test]
    fn planes_new_rejects_mismatched_sizes() {
        let planes = [
            plane(2, 1, 1.0),
            plane(1, 2, 2.0),
            plane(2, 1, 3.0),
            plane(2, 1, 4.0),
        ];
        let error = Planes::new(planes).expect_err("mismatched plane should fail");
        assert_eq!(
            error,
            MosaicError::PlaneSizeMismatch {
                channel: Channel::G1,
                width: 1,
                height: 2,
                expected_width: 2,
                expected_height: 1,
            }
        );
    }

    #[test]
    fn planes_new_exposes_planes_and_common_size() {
        let planes = [
            plane(2, 1, 1.0),
            plane(2, 1, 2.0),
            plane(2, 1, 3.0),
            plane(2, 1, 4.0),
        ];
        let mut planes = Planes::new(planes).expect("matching planes are valid");
        assert_eq!(planes.width(), 2);
        assert_eq!(planes.height(), 1);
        assert_eq!(planes.get(Channel::R).data(), &[1.0, 1.0]);
        assert_eq!(planes.get(Channel::G1).data(), &[2.0, 2.0]);
        assert_eq!(planes.get(Channel::G2).data(), &[3.0, 3.0]);
        assert_eq!(planes.get(Channel::B).data(), &[4.0, 4.0]);

        planes.get_mut(Channel::B).data_mut()[0] = 9.0;
        assert_eq!(planes.get(Channel::B).data(), &[9.0, 4.0]);
    }
}
