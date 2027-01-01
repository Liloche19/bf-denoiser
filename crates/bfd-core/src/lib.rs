//! Denoising core of bf-denoiser.
//!
//! Image planes, the noise model and the denoisers live here. This crate does
//! no I/O: files are read and written by `bfd-io`.

mod anscombe;
mod burst;
mod cast;
mod channel;
mod denoise;
mod error;
mod estimate;
mod model;
mod mosaic;
mod noise;
mod planes;
mod quality;
mod wavelet;

pub use burst::BurstAverage;
pub use channel::{CfaPattern, Channel};
pub use denoise::Denoiser;
pub use error::MosaicError;
pub use estimate::{NoiseEstimate, ReadNoiseSource, estimate_noise};
pub use model::{AduNoise, ChannelNoise, NoiseError, NoiseModel};
pub use mosaic::{Mosaic, MosaicFormat};
pub use noise::PoissonGaussian;
pub use planes::{Plane, Planes};
pub use quality::{psnr, ssim};
pub use wavelet::{Strength, StrengthError, Wavelet};
