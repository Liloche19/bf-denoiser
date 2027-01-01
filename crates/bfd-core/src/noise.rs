//! Synthetic Poisson-Gaussian sensor noise for normalised planes.

use rand::SeedableRng;
use rand::rngs::StdRng;
use rand_distr::{Distribution, Normal, Poisson};

use crate::cast::f64_to_f32;
use crate::error::MosaicError;
use crate::planes::Plane;

/// Poisson-Gaussian synthetic noise model for normalised planes.
///
/// For each normalised sample `x` (black = 0, white = 1), the noisy value is
/// `y = gain * Poisson(x / gain) + Normal(0, sigma^2)`, with the Poisson mean
/// clamped at 0. For non-negative `x`, the mean of `y` is `x` and its
/// variance is `gain * x + sigma^2`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PoissonGaussian {
    gain: f64,
    sigma: f64,
}

impl PoissonGaussian {
    /// Creates a noise model with the given Poisson gain and Gaussian sigma.
    ///
    /// # Errors
    ///
    /// Returns [`MosaicError::InvalidNoiseModel`] if `gain` is not finite and
    /// positive, or if `sigma` is not finite and non-negative.
    pub fn new(gain: f64, sigma: f64) -> Result<Self, MosaicError> {
        if !gain.is_finite() || gain <= 0.0 {
            return Err(MosaicError::InvalidNoiseModel {
                reason: "gain must be finite and positive",
            });
        }
        if !sigma.is_finite() || sigma < 0.0 {
            return Err(MosaicError::InvalidNoiseModel {
                reason: "sigma must be finite and non-negative",
            });
        }
        Ok(Self { gain, sigma })
    }

    /// Applies the noise model to a normalised plane in place.
    ///
    /// The random generator is seeded with `seed`, so the same seed gives the
    /// same output.
    ///
    /// # Errors
    ///
    /// Returns [`MosaicError::InvalidNoiseModel`], leaving the plane
    /// untouched, if a sample divided by the gain exceeds the range of the
    /// Poisson sampler (about 1.8e19), which normalised planes and practical
    /// gains stay far below.
    pub fn apply(&self, plane: &mut Plane, seed: u64) -> Result<(), MosaicError> {
        let out_of_range = |_| MosaicError::InvalidNoiseModel {
            reason: "signal / gain exceeds the Poisson sampler's range",
        };
        let brightest = plane
            .data()
            .iter()
            .fold(0.0_f64, |max, &value| max.max(f64::from(value)));
        if brightest > 0.0 {
            Poisson::new(brightest / self.gain).map_err(out_of_range)?;
        }
        let mut rng = StdRng::seed_from_u64(seed);
        let normal = Normal::new(0.0, self.sigma).map_err(|_| MosaicError::InvalidNoiseModel {
            reason: "sigma must be finite and non-negative",
        })?;
        for value in plane.data_mut() {
            let x = f64::from(*value);
            let lambda = (x / self.gain).max(0.0);
            let signal = if lambda > 0.0 {
                let poisson = Poisson::new(lambda).map_err(out_of_range)?;
                self.gain * poisson.sample(&mut rng)
            } else {
                0.0
            };
            let noise = if self.sigma > 0.0 {
                normal.sample(&mut rng)
            } else {
                0.0
            };
            *value = f64_to_f32(signal + noise);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cast::usize_to_f64;

    fn constant_plane(width: usize, height: usize, value: f32) -> Plane {
        Plane::new(width, height, vec![value; width * height]).expect("valid test plane")
    }

    fn mean_and_variance(plane: &Plane) -> (f64, f64) {
        let count = usize_to_f64(plane.data().len());
        let sum: f64 = plane.data().iter().map(|&value| f64::from(value)).sum();
        let mean = sum / count;
        let squared_deviations: f64 = plane
            .data()
            .iter()
            .map(|&value| {
                let deviation = f64::from(value) - mean;
                deviation * deviation
            })
            .sum();
        (mean, squared_deviations / (count - 1.0))
    }

    #[test]
    fn signal_beyond_the_poisson_range_is_an_error_and_leaves_the_plane() {
        let model = PoissonGaussian::new(1e-30, 0.01).expect("valid model");
        let mut plane = constant_plane(4, 4, 1.0);

        let error = model
            .apply(&mut plane, 1)
            .expect_err("1 / 1e-30 is out of range");

        assert!(
            matches!(error, MosaicError::InvalidNoiseModel { .. }),
            "unexpected error {error:?}"
        );
        assert_eq!(plane, constant_plane(4, 4, 1.0), "plane was modified");
    }

    #[test]
    fn poisson_gaussian_matches_mean_and_variance_at_nonzero_signal() {
        let model = PoissonGaussian::new(0.001, 0.01).expect("valid model");
        let mut plane = constant_plane(1000, 1000, 0.25);

        model.apply(&mut plane, 42).expect("signal in range");

        let (mean, variance) = mean_and_variance(&plane);
        assert!((mean - 0.25).abs() < 1e-4, "mean was {mean}");
        let expected_variance = 0.001 * 0.25 + 0.01 * 0.01;
        let relative_error = (variance - expected_variance).abs() / expected_variance;
        assert!(
            relative_error < 0.02,
            "variance was {variance}, expected about {expected_variance}"
        );
    }

    #[test]
    fn poisson_gaussian_matches_mean_and_variance_at_zero_signal() {
        let model = PoissonGaussian::new(0.001, 0.02).expect("valid model");
        let mut plane = constant_plane(1000, 1000, 0.0);

        model.apply(&mut plane, 7).expect("signal in range");

        let (mean, variance) = mean_and_variance(&plane);
        assert!(mean.abs() < 1e-4, "mean was {mean}");
        let expected_variance = 0.02 * 0.02;
        let relative_error = (variance - expected_variance).abs() / expected_variance;
        assert!(
            relative_error < 0.02,
            "variance was {variance}, expected about {expected_variance}"
        );
    }

    #[test]
    fn poisson_gaussian_same_seed_is_identical_and_other_seed_differs() {
        let model = PoissonGaussian::new(0.01, 0.01).expect("valid model");
        let original = constant_plane(32, 32, 0.3);
        let mut first = original.clone();
        let mut second = original.clone();
        let mut different = original;

        model.apply(&mut first, 99).expect("signal in range");
        model.apply(&mut second, 99).expect("signal in range");
        model.apply(&mut different, 100).expect("signal in range");

        assert_eq!(first, second, "same seed must reproduce the plane");
        assert_ne!(first, different, "different seeds must differ");
    }

    #[test]
    fn poisson_gaussian_clamps_negative_signal_to_zero() {
        let model = PoissonGaussian::new(0.01, 0.0).expect("valid zero-sigma model");
        let mut plane = constant_plane(16, 16, -0.5);

        model.apply(&mut plane, 3).expect("signal in range");

        assert!(
            plane.data().iter().all(|&value| value == 0.0),
            "negative signal must clamp the Poisson mean to zero"
        );
    }

    #[test]
    fn poisson_gaussian_rejects_invalid_parameters() {
        let invalid = [
            (0.0, 0.1),
            (-0.1, 0.1),
            (f64::NAN, 0.1),
            (f64::INFINITY, 0.1),
            (0.1, -0.01),
            (0.1, f64::NAN),
            (0.1, f64::INFINITY),
            (0.1, f64::NEG_INFINITY),
        ];
        for (gain, sigma) in invalid {
            let result = PoissonGaussian::new(gain, sigma);
            assert!(
                matches!(result, Err(MosaicError::InvalidNoiseModel { .. })),
                "gain {gain}, sigma {sigma} should be rejected"
            );
        }
        PoissonGaussian::new(0.01, 0.0).expect("zero sigma is valid");
    }
}
