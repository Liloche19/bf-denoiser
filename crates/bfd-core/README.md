# bfd-core

Part of [bf-denoiser](https://github.com/Liloche19/bf-denoiser), a fast RAW denoiser written in Rust that works on the Bayer mosaic, before demosaicing.

The core crate: Bayer mosaic and planes, the Poisson-Gaussian noise model and its estimation from one photo, the generalised Anscombe transform, the à trous wavelet denoiser and the NL-Bayes denoiser. It does no I/O. Most users want the `bfd` command instead: `cargo install bf-denoiser`.
