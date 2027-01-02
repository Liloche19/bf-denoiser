//! Error shared by the mosaic, plane, burst, noise and quality code.

use crate::channel::{CfaPattern, Channel};

/// Errors returned when building or converting mosaic data.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum MosaicError {
    /// Bit depth is outside `1..=16`.
    #[error("bit depth {bit_depth} is outside 1..=16")]
    InvalidBitDepth {
        /// The rejected bit depth.
        bit_depth: u8,
    },
    /// Target bit depth is lower than the mosaic's or outside `1..=16`.
    #[error("cannot convert from {from} bits to {to} bits")]
    InvalidTargetBitDepth {
        /// The mosaic's current bit depth.
        from: u8,
        /// The rejected target bit depth.
        to: u8,
    },
    /// White level exceeds the largest sample the bit depth can hold.
    #[error("white level {white_level} exceeds maximum sample {max_sample} for {bit_depth} bits")]
    WhiteLevelTooHigh {
        /// The rejected white level.
        white_level: u16,
        /// Largest sample for the bit depth.
        max_sample: u16,
        /// The format's bit depth.
        bit_depth: u8,
    },
    /// A channel's black level is not below the white level.
    #[error("black level {black_level} for {channel:?} must be below white level {white_level}")]
    BlackLevelTooHigh {
        /// The channel whose black level failed.
        channel: Channel,
        /// The rejected black level.
        black_level: u16,
        /// The format's white level.
        white_level: u16,
    },
    /// A mosaic or plane dimension is zero.
    #[error("dimensions {width}x{height} must not be zero")]
    ZeroDimension {
        /// Requested width.
        width: usize,
        /// Requested height.
        height: usize,
    },
    /// A mosaic dimension is odd.
    #[error("dimensions {width}x{height} must be even")]
    OddDimension {
        /// Requested width.
        width: usize,
        /// Requested height.
        height: usize,
    },
    /// Width times height overflows `usize`.
    #[error("dimensions {width}x{height} overflow")]
    DimensionsOverflow {
        /// Requested width.
        width: usize,
        /// Requested height.
        height: usize,
    },
    /// The data length does not match the dimensions.
    #[error("expected {expected} samples for {width}x{height}, got {actual}")]
    LengthMismatch {
        /// Width whose area was expected.
        width: usize,
        /// Height whose area was expected.
        height: usize,
        /// Expected number of samples.
        expected: usize,
        /// Actual number of samples.
        actual: usize,
    },
    /// A sample exceeds the format's maximum.
    #[error(
        "sample {sample} at index {index} exceeds {max_sample}, the maximum for {bit_depth} bits"
    )]
    SampleTooHigh {
        /// The offending sample value.
        sample: u16,
        /// Index of the first offending sample.
        index: usize,
        /// Largest sample allowed by the format.
        max_sample: u16,
        /// The format's bit depth.
        bit_depth: u8,
    },
    /// Planes do not all have the same dimensions.
    #[error("plane {channel:?} is {width}x{height}, expected {expected_width}x{expected_height}")]
    PlaneSizeMismatch {
        /// The plane whose size differs.
        channel: Channel,
        /// Actual plane width.
        width: usize,
        /// Actual plane height.
        height: usize,
        /// Expected plane width.
        expected_width: usize,
        /// Expected plane height.
        expected_height: usize,
    },
    /// Two images do not have the same dimensions.
    #[error("dimensions {width}x{height} do not match expected {expected_width}x{expected_height}")]
    DimensionsMismatch {
        /// Actual width.
        width: usize,
        /// Actual height.
        height: usize,
        /// Expected width.
        expected_width: usize,
        /// Expected height.
        expected_height: usize,
    },
    /// A mosaic's CFA pattern differs from the expected pattern.
    #[error("CFA pattern {cfa:?} does not match expected {expected:?}")]
    CfaMismatch {
        /// Actual CFA pattern.
        cfa: CfaPattern,
        /// Expected CFA pattern.
        expected: CfaPattern,
    },
    /// A plane is too small for the requested operation.
    #[error("plane {width}x{height} is smaller than {minimum_width}x{minimum_height}")]
    PlaneTooSmall {
        /// Actual width.
        width: usize,
        /// Actual height.
        height: usize,
        /// Minimum required width.
        minimum_width: usize,
        /// Minimum required height.
        minimum_height: usize,
    },
    /// A noise model parameter is invalid.
    #[error("invalid noise model: {reason}")]
    InvalidNoiseModel {
        /// Why the parameters were rejected.
        reason: &'static str,
    },
    /// The burst has no frames to average.
    #[error("cannot finish an empty burst")]
    EmptyBurst,
}
