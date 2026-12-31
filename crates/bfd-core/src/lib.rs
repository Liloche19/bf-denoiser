//! Denoising core of bf-denoiser.
//!
//! Image planes, the noise model and the denoisers live here. This crate does
//! no I/O: files are read and written by `bfd-io`.

mod mosaic;
mod planes;

pub use mosaic::{CfaPattern, Channel, Mosaic, MosaicError, MosaicFormat};
pub use planes::{Plane, Planes};
