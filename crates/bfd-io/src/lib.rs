//! File input and output for bf-denoiser.
//!
//! Decodes camera RAW files into `bfd-core` images and writes DNG files that
//! keep the original metadata.

mod decode;
mod dng;
mod error;

pub use decode::{CropArea, Metadata, RawImage, decode};
pub use dng::{OutputBits, write_dng};
pub use error::Error;
