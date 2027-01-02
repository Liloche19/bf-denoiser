//! File input and output for bf-denoiser.
//!
//! Decodes camera RAW files into `bfd-core` images and writes DNG files that
//! keep the original metadata.

mod decode;
mod dng;
mod error;
mod linear;
mod white;

pub use decode::{CropArea, Metadata, RawImage, decode};
pub use dng::{DngOptions, OutputBits, PreviewMode, write_dng, write_dng_with_options};
pub use error::Error;
pub use linear::write_linear_dng;
