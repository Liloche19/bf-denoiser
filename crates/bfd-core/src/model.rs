//! Noise model parameters in normalised plane units and ADU.

use crate::channel::Channel;
use crate::mosaic::MosaicFormat;

/// Errors returned when building a noise model.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum NoiseError {
    /// A model parameter is invalid.
    #[error("invalid noise model: {reason}")]
    InvalidModel {
        /// Why the parameters were rejected.
        reason: &'static str,
    },
    /// Too few usable blocks to form the minimum three noise level sets.
    #[error(
        "not enough smooth, unclipped 16x16 blocks to estimate the noise of channel {channel:?}: {usable} usable, 150 needed"
    )]
    TooFewBlocks {
        /// Channel whose estimation failed.
        channel: Channel,
        /// Number of smooth, unclipped 16x16 blocks found.
        usable: usize,
    },
    /// Too few complete 2x2 Haar cells in a dark plane to measure read noise.
    #[error(
        "not enough dark 2x2 cells to estimate the read noise of channel {channel:?}: {cells} cells, 256 needed"
    )]
    TooFewDarkPixels {
        /// Channel whose dark plane is too small.
        channel: Channel,
        /// Number of complete 2x2 cells found.
        cells: usize,
    },
    /// The channel has no measurable noise.
    #[error("no measurable noise in channel {channel:?}")]
    NoNoise {
        /// Channel with no measurable noise.
        channel: Channel,
    },
}

/// Poisson-Gaussian noise model of one CFA channel in normalised units.
///
/// For a normalised signal `x` (0 = black level, 1 = white level), the noise
/// variance is `gain * x + read_variance`. Both parameters are in the
/// normalised units of the split planes; [`Self::to_adu`] converts them to ADU
/// using the channel range `white - black`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChannelNoise {
    gain: f64,
    read_variance: f64,
}

impl ChannelNoise {
    /// Creates a channel noise model from its gain and read variance.
    ///
    /// # Errors
    ///
    /// Returns [`NoiseError::InvalidModel`] if either parameter is not finite
    /// and non-negative, or if both are zero.
    pub fn new(gain: f64, read_variance: f64) -> Result<Self, NoiseError> {
        if !gain.is_finite() || gain < 0.0 {
            return Err(NoiseError::InvalidModel {
                reason: "gain must be finite and non-negative",
            });
        }
        if !read_variance.is_finite() || read_variance < 0.0 {
            return Err(NoiseError::InvalidModel {
                reason: "read variance must be finite and non-negative",
            });
        }
        if gain == 0.0 && read_variance == 0.0 {
            return Err(NoiseError::InvalidModel {
                reason: "gain and read variance must not both be zero",
            });
        }
        Ok(Self {
            gain,
            read_variance,
        })
    }

    /// Returns the Poisson gain in normalised units.
    pub fn gain(&self) -> f64 {
        self.gain
    }

    /// Returns the Gaussian read variance in normalised units squared.
    pub fn read_variance(&self) -> f64 {
        self.read_variance
    }

    /// Returns the Gaussian read noise standard deviation in normalised units.
    pub fn read_noise(&self) -> f64 {
        self.read_variance.sqrt()
    }

    /// Returns the noise variance `gain * signal + read_variance`.
    ///
    /// The formula is linear in `signal` and meaningful for `signal >= 0`.
    pub fn variance(&self, signal: f64) -> f64 {
        self.gain * signal + self.read_variance
    }

    /// Converts the model to ADU for a channel range `white - black`.
    ///
    /// A normalised value `x` corresponds to `x * range` ADU, so the gain
    /// becomes `gain * range` and the read noise standard deviation becomes
    /// `read_noise * range`.
    pub fn to_adu(&self, range: f64) -> AduNoise {
        AduNoise {
            gain: self.gain * range,
            read_noise: self.read_noise() * range,
        }
    }
}

/// Poisson-Gaussian noise model in ADU.
///
/// `gain` is the variance per unit of signal above black, in ADU per ADU of
/// signal (ADU per electron for a pure shot-noise sensor), and `read_noise` is
/// the Gaussian read noise standard deviation in ADU.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AduNoise {
    /// Shot noise gain in ADU per ADU of signal above black.
    pub gain: f64,
    /// Gaussian read noise standard deviation in ADU.
    pub read_noise: f64,
}

/// Poisson-Gaussian noise model for the four CFA channels.
///
/// Channels are indexed by [`Channel::index`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoiseModel {
    channels: [ChannelNoise; 4],
}

impl NoiseModel {
    /// Creates a model from channel parameters indexed by [`Channel::index`].
    pub fn new(channels: [ChannelNoise; 4]) -> Self {
        Self { channels }
    }

    /// Returns the noise parameters of `channel`.
    pub fn get(&self, channel: Channel) -> ChannelNoise {
        self.channels[channel.index()]
    }

    /// Converts every channel to ADU using its own range `white - black`.
    pub fn to_adu(&self, format: &MosaicFormat) -> [AduNoise; 4] {
        Channel::ALL.map(|channel| {
            let range = f64::from(format.white_level() - format.black_level(channel));
            self.channels[channel.index()].to_adu(range)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::channel::CfaPattern;

    #[test]
    fn new_rejects_invalid_parameters() {
        let invalid = [
            (-0.1, 0.1),
            (f64::NAN, 0.1),
            (f64::INFINITY, 0.1),
            (f64::NEG_INFINITY, 0.1),
            (0.1, -0.01),
            (0.1, f64::NAN),
            (0.1, f64::INFINITY),
            (0.1, f64::NEG_INFINITY),
            (0.0, 0.0),
        ];
        for (gain, read_variance) in invalid {
            let result = ChannelNoise::new(gain, read_variance);
            assert!(
                matches!(result, Err(NoiseError::InvalidModel { .. })),
                "gain {gain}, read_variance {read_variance} should be rejected"
            );
        }
    }

    #[test]
    fn new_accepts_boundary_models() {
        let pure_read = ChannelNoise::new(0.0, 1e-4).expect("pure read noise is valid");
        assert_eq!(pure_read.gain(), 0.0);
        assert_eq!(pure_read.read_variance(), 1e-4);
        assert!((pure_read.read_noise() - 0.01).abs() < 1e-12);

        let pure_shot = ChannelNoise::new(1e-3, 0.0).expect("pure shot noise is valid");
        assert_eq!(pure_shot.gain(), 1e-3);
        assert_eq!(pure_shot.read_variance(), 0.0);
        assert_eq!(pure_shot.read_noise(), 0.0);
    }

    #[test]
    fn variance_is_linear_in_signal() {
        let noise = ChannelNoise::new(0.002, 1e-4).expect("valid model");
        let got = noise.variance(0.25);
        assert!((got - 0.0006).abs() < 1e-12, "variance was {got}");
    }

    #[test]
    fn to_adu_scales_gain_and_read_noise_by_range() {
        let noise = ChannelNoise::new(0.001, 4e-6).expect("valid model");
        let adu = noise.to_adu(14_336.0);
        assert!(
            (adu.gain - 14.336).abs() <= 1e-9 * 14.336,
            "gain was {}",
            adu.gain
        );
        assert!(
            (adu.read_noise - 28.672).abs() <= 1e-9 * 28.672,
            "read noise was {}",
            adu.read_noise
        );
    }

    #[test]
    fn model_to_adu_uses_each_channel_range() {
        let format = MosaicFormat::new(CfaPattern::Rggb, [500, 510, 520, 530], 16_383, 14)
            .expect("valid format");
        let gains = [0.001, 0.002, 0.003, 0.004];
        let channels = Channel::ALL
            .map(|channel| ChannelNoise::new(gains[channel.index()], 4e-6).expect("valid model"));
        let model = NoiseModel::new(channels);
        assert_eq!(model.get(Channel::G2), channels[Channel::G2.index()]);

        let adu = model.to_adu(&format);
        let ranges = [15_883.0, 15_873.0, 15_863.0, 15_853.0];
        for (index, &range) in ranges.iter().enumerate() {
            let expected_gain = gains[index] * range;
            let expected_read_noise = 0.002 * range;
            assert!(
                (adu[index].gain - expected_gain).abs() <= 1e-9 * expected_gain,
                "channel {index} gain was {}",
                adu[index].gain
            );
            assert!(
                (adu[index].read_noise - expected_read_noise).abs() <= 1e-9 * expected_read_noise,
                "channel {index} read noise was {}",
                adu[index].read_noise
            );
        }
    }
}
