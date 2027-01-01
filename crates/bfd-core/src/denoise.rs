//! Trait implemented by every denoiser.

use crate::model::NoiseModel;
use crate::planes::Planes;

/// A denoiser working on the four normalised channel planes of a mosaic.
pub trait Denoiser {
    /// Returns the denoised planes, same size as `planes`.
    fn denoise(&self, planes: &Planes, noise: &NoiseModel) -> Planes;
}
