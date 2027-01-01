//! Denoising core of bf-denoiser.
//!
//! Image planes, the noise model and the denoisers live here. This crate does
//! no I/O: files are read and written by `bfd-io`.

mod anscombe;
mod burst;
mod denoise;
mod estimate;
mod model;
mod mosaic;
mod noise;
mod planes;
mod quality;
mod wavelet;

pub use burst::BurstAverage;
pub use denoise::Denoiser;
pub use estimate::{NoiseEstimate, ReadNoiseSource, estimate_noise};
pub use model::{AduNoise, ChannelNoise, NoiseError, NoiseModel};
pub use mosaic::{CfaPattern, Channel, Mosaic, MosaicError, MosaicFormat};
pub use noise::PoissonGaussian;
pub use planes::{Plane, Planes};
pub use quality::{psnr, ssim};
pub use wavelet::{Strength, StrengthError, Wavelet};

#[expect(
    clippy::as_conversions,
    clippy::cast_precision_loss,
    reason = "pixel counts fit in f64 with enough precision for image statistics"
)]
pub(crate) fn usize_to_f64(value: usize) -> f64 {
    value as f64
}

#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    reason = "computed image samples are stored as f32"
)]
pub(crate) fn f64_to_f32(value: f64) -> f32 {
    value as f32
}
