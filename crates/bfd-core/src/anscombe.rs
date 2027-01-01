//! Generalized Anscombe transform and its closed-form inverse.
//!
//! Variance-stabilising transform for Poisson-Gaussian noise
//! `z = gain * Poisson(y / gain) + N(0, read_variance)` in normalised units.
//! The forward transform is the generalized Anscombe transform (GAT), and the
//! inverse is a closed-form approximation of the exact unbiased inverse:
//!
//! - M. Makitalo and A. Foi, "Optimal inversion of the generalized Anscombe
//!   transformation for Poisson-Gaussian noise", IEEE Transactions on Image
//!   Processing, 22(1), 2013.
//! - M. Makitalo and A. Foi, "A closed-form approximation of the exact
//!   unbiased inverse of the Anscombe variance-stabilizing transformation",
//!   IEEE Transactions on Image Processing, 20(9), 2011.

use crate::f64_to_f32;
use crate::model::ChannelNoise;
use crate::planes::Plane;

impl ChannelNoise {
    /// Applies the generalized Anscombe transform to one sample.
    ///
    /// For `gain > 0` this evaluates
    /// `(2 / alpha) * sqrt(max(alpha * z + (3/8) * alpha^2 + sigma^2, 0))`
    /// with `alpha = gain` and `sigma^2 = read_variance`. The pure Gaussian
    /// limit (`gain == 0`) is `z / sigma`. The stabilised noise has standard
    /// deviation about 1 at every signal level.
    pub fn stabilise(&self, z: f64) -> f64 {
        let gain = self.gain();
        if gain > 0.0 {
            let inside = gain * z + 0.375 * gain * gain + self.read_variance();
            (2.0 / gain) * inside.max(0.0).sqrt()
        } else {
            z / self.read_noise()
        }
    }

    /// Applies the closed-form approximate unbiased inverse to one sample.
    ///
    /// It maps the expected stabilised value back to the expected signal,
    /// unlike the algebraic inverse, which is biased. The closed form is an
    /// approximation: measured on exact expectations, its error stays within
    /// 0.035 photon counts for counts >= 1 and within 0.02 from 5 counts up.
    /// For `gain > 0`, its `1/d`, `1/d^2` and `1/d^3` terms diverge near zero,
    /// while the zero-read-noise closed form is exactly zero at
    /// `d = 2 * sqrt(3/8) = 1.2247`. Inputs at or below that root, and
    /// non-finite inputs, map to 0. The pure Gaussian limit (`gain == 0`) is
    /// `d * sigma`.
    pub fn unstabilise(&self, d: f64) -> f64 {
        let gain = self.gain();
        if gain == 0.0 {
            return d * self.read_noise();
        }
        let c = 1.5_f64.sqrt();
        if !d.is_finite() || d <= c {
            return 0.0;
        }
        let read_noise_per_gain = self.read_noise() / gain;
        let inverse = 1.0 / d;
        let inverse_squared = inverse * inverse;
        let inverse_cubed = inverse_squared * inverse;
        let estimate = d * d / 4.0 + c / 4.0 * inverse - 11.0 / 8.0 * inverse_squared
            + 5.0 * c / 8.0 * inverse_cubed
            - 1.0 / 8.0
            - read_noise_per_gain * read_noise_per_gain;
        gain * estimate.max(0.0)
    }

    /// Applies [`Self::stabilise`] to every sample of `plane` in place.
    pub fn stabilise_plane(&self, plane: &mut Plane) {
        for value in plane.data_mut() {
            *value = f64_to_f32(self.stabilise(f64::from(*value)));
        }
    }

    /// Applies [`Self::unstabilise`] to every sample of `plane` in place.
    pub fn unstabilise_plane(&self, plane: &mut Plane) {
        for value in plane.data_mut() {
            *value = f64_to_f32(self.unstabilise(f64::from(*value)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::f64_to_f32;
    use crate::planes::Plane;
    use crate::usize_to_f64;
    use proptest::strategy::Strategy;
    use proptest::{prop_assert, proptest};

    use crate::noise::PoissonGaussian;

    fn sample_variance(plane: &Plane) -> f64 {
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
        squared_deviations / (count - 1.0)
    }

    #[test]
    fn stabilised_variance_is_about_one() {
        const SEED: u64 = 0x5EED;
        let pairs = [(0.001, 0.0), (0.001, 0.001), (0.001, 0.005), (0.01, 0.02)];
        let counts = [10.0, 20.0, 50.0, 100.0, 1000.0];
        for (gain, sigma) in pairs {
            let generator = PoissonGaussian::new(gain, sigma).expect("valid noise generator");
            let model = ChannelNoise::new(gain, sigma * sigma).expect("valid noise model");
            for lambda in counts {
                let y = gain * lambda;
                let mut plane =
                    Plane::new(500, 400, vec![f64_to_f32(y); 500 * 400]).expect("valid test plane");
                generator
                    .apply(&mut plane, SEED)
                    .expect("test signal is in Poisson range");
                model.stabilise_plane(&mut plane);
                let variance = sample_variance(&plane);
                assert!(
                    (variance - 1.0).abs() <= 0.03,
                    "gain {gain}, sigma {sigma}, signal {y}: variance was {variance}"
                );
            }
        }
    }

    #[expect(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the ceiling of a small positive count limit fits in usize"
    )]
    fn ceil_to_usize(value: f64) -> usize {
        value.ceil() as usize
    }

    fn reference_gat(gain: f64, read_variance: f64, z: f64) -> f64 {
        if gain > 0.0 {
            let inside = gain * z + 0.375 * gain * gain + read_variance;
            (2.0 / gain) * inside.max(0.0).sqrt()
        } else {
            z / read_variance.sqrt()
        }
    }

    fn gaussian_expectation(gain: f64, read_variance: f64, base: f64, sigma: f64) -> f64 {
        const INTERVALS: usize = 800;
        if sigma == 0.0 {
            return reference_gat(gain, read_variance, base);
        }
        let low = -8.0 * sigma;
        let high = 8.0 * sigma;
        let step = (high - low) / usize_to_f64(INTERVALS);
        let normaliser = 1.0 / (sigma * (2.0 * std::f64::consts::PI).sqrt());
        let mut sum = 0.0;
        for node in 0..=INTERVALS {
            let offset = low + step * usize_to_f64(node);
            let density = normaliser * (-0.5 * (offset / sigma) * (offset / sigma)).exp();
            let weight = if node == 0 || node == INTERVALS {
                1.0
            } else if node % 2 == 1 {
                4.0
            } else {
                2.0
            };
            let value = reference_gat(gain, read_variance, base + offset);
            sum += weight * density * value;
        }
        sum * step / 3.0
    }

    fn expected_stabilised(gain: f64, sigma: f64, lambda: f64) -> f64 {
        let read_variance = sigma * sigma;
        let max_k = ceil_to_usize(lambda + 30.0 * lambda.sqrt() + 60.0);
        let log_lambda = lambda.ln();
        let mut log_factorial = 0.0;
        let mut total = 0.0;
        for k in 0..=max_k {
            if k > 0 {
                log_factorial += usize_to_f64(k).ln();
            }
            let log_p = usize_to_f64(k) * log_lambda - lambda - log_factorial;
            let p = log_p.exp();
            if p == 0.0 {
                continue;
            }
            let conditional =
                gaussian_expectation(gain, read_variance, gain * usize_to_f64(k), sigma);
            total += p * conditional;
        }
        total
    }

    #[test]
    fn round_trip_on_expected_value_is_unbiased() {
        let pairs = [(0.001, 0.0), (0.001, 0.001), (0.001, 0.005), (0.01, 0.02)];
        let counts = [1.0, 2.0, 5.0, 10.0, 50.0, 100.0, 1000.0];
        for (gain, sigma) in pairs {
            let model = ChannelNoise::new(gain, sigma * sigma).expect("valid noise model");
            for lambda in counts {
                let y = gain * lambda;
                let expected = expected_stabilised(gain, sigma, lambda);
                let recovered = model.unstabilise(expected);
                let error = (recovered - y).abs();
                // The closed-form approximation peaks at 0.032 counts for the
                // noisiest low-count case (gain 0.001, sigma 0.001, lambda 1).
                assert!(
                    error <= 0.035 * gain,
                    "gain {gain}, sigma {sigma}, lambda {lambda}: error {} counts",
                    error / gain
                );
            }
        }
    }

    #[test]
    fn stabilise_matches_closed_form_value() {
        let model = ChannelNoise::new(0.01, 4e-4).expect("valid model");
        let expected = 200.0 * 0.000_937_5_f64.sqrt();
        let got = model.stabilise(0.05);
        assert!(
            (got - expected).abs() < 1e-12,
            "got {got}, expected {expected}"
        );
    }

    #[test]
    fn unstabilise_returns_zero_for_non_positive_or_non_finite_inputs() {
        let model = ChannelNoise::new(0.01, 4e-4).expect("valid model");
        for d in [0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(model.unstabilise(d), 0.0, "D={d} should map to 0");
        }
    }

    #[test]
    fn unstabilise_returns_zero_up_to_the_closed_form_root() {
        let threshold = 2.0 * (3.0_f64 / 8.0).sqrt();
        let models = [
            ChannelNoise::new(0.01, 4e-4).expect("valid model"),
            ChannelNoise::new(0.01, 0.0).expect("pure shot model"),
            ChannelNoise::new(0.001, 1e-3).expect("noisy model"),
        ];
        for model in models {
            for d in [0.01, 0.1, 0.5, 1.0, threshold * 0.999, threshold] {
                assert_eq!(
                    model.unstabilise(d),
                    0.0,
                    "gain {}, read variance {}, D={d} should map to 0",
                    model.gain(),
                    model.read_variance()
                );
            }
        }
    }

    #[test]
    fn gaussian_limit_is_linear() {
        let model = ChannelNoise::new(0.0, 0.0004).expect("valid model");
        assert!((model.stabilise(0.1) - 5.0).abs() < 1e-12);
        assert!((model.unstabilise(5.0) - 0.1).abs() < 1e-12);
    }

    #[test]
    fn plane_helpers_apply_stabilisation_and_inverse_in_place() {
        let model = ChannelNoise::new(0.01, 4e-4).expect("valid model");
        let mut plane = Plane::new(2, 2, vec![0.05; 4]).expect("valid plane");
        model.stabilise_plane(&mut plane);
        let expected = f64_to_f32(200.0 * 0.000_937_5_f64.sqrt());
        assert!(
            plane
                .data()
                .iter()
                .all(|&value| (value - expected).abs() <= 1e-4),
            "plane was {:?}",
            plane.data()
        );
        model.unstabilise_plane(&mut plane);
        assert!(
            plane
                .data()
                .iter()
                .all(|&value| (f64::from(value) - 0.052_666_666_666_666_674).abs() < 1e-4),
            "plane was {:?}",
            plane.data()
        );
    }

    fn model_strategy() -> impl Strategy<Value = ChannelNoise> {
        (1e-5_f64..=0.1, 0.0_f64..=1e-2).prop_map(|(gain, read_variance)| {
            ChannelNoise::new(gain, read_variance).expect("valid generated model")
        })
    }

    proptest! {
        #[test]
        fn stabilise_is_finite_non_negative_and_non_decreasing(
            model in model_strategy(),
            z in -1.0_f64..=2.0,
            step in 0.0_f64..=1.0,
        ) {
            let value = model.stabilise(z);
            prop_assert!(value.is_finite(), "stabilise({z}) was {value}");
            prop_assert!(value >= 0.0, "stabilise({z}) was {value}");
            let higher = model.stabilise(z + step);
            prop_assert!(
                higher >= value,
                "stabilise({}) = {higher} < stabilise({z}) = {value}",
                z + step
            );
        }

        #[test]
        fn unstabilise_is_finite_and_non_negative(
            model in model_strategy(),
            d in 0.0_f64..=1e4,
        ) {
            let value = model.unstabilise(d);
            prop_assert!(value.is_finite(), "unstabilise({d}) was {value}");
            prop_assert!(value >= 0.0, "unstabilise({d}) was {value}");
        }

        #[test]
        fn unstabilise_is_non_decreasing(
            model in model_strategy(),
            d in 0.0_f64..=1e4,
            step in 0.0_f64..=10.0,
        ) {
            let value = model.unstabilise(d);
            let higher = model.unstabilise(d + step);
            prop_assert!(
                higher >= value,
                "unstabilise({}) = {higher} < unstabilise({d}) = {value}",
                d + step
            );
        }
    }
}
