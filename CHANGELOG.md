# Changelog

All notable changes to bf-denoiser. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

- `bfd bin -i photo.CR3 -o photo.dng [--factor 2|4]` and `bfd denoise --bin [2|4]`: binning turns each 2x2 or 4x4 block of photosites into one RGB pixel and writes a linear DNG. With 2x2, red and blue keep their noise and green drops by √2; with 4x4 every channel's noise drops by about half. The result is already in color, keeps the camera metadata and white balance as shot, and cannot be denoised afterwards.
- `bfd-core`: `bin`, `BinFactor` and `RgbImage` average the normalised planes into RGB pixels and set a channel to white when any of its photosites is at white.
- `bfd-io`: `write_linear_dng` writes a binned image as a linear DNG with the same metadata, preview and atomic rename as the mosaic DNG. `scripts/check_linear_dng.py` compares LibRaw's binned pixels with the file.
- A shorter README with a quick start; every command and option is now described in the [user guide](docs/user-guide.md).

## [0.2.0] - 2027-01-02

- `bfd denoise --algo nlbayes`, a second denoiser based on NL-Bayes. It keeps fine textures better than the wavelets and is much slower: about 75 seconds for a 32 MP photo on one core of a Raspberry Pi 5, 33 to 41 seconds on recent x86 PCs. `wavelet` stays the default.
- `--luma` and `--chroma` now default to values that depend on the algorithm: 35 and 50 for `wavelet`, as before, 85 and 100 for `nlbayes`.
- Published on crates.io: `cargo install bf-denoiser` installs `bfd`; the libraries are `bfd-core` and `bfd-io`. The command line crate is now named `bf-denoiser`.
- The Windows release archives are real zip files (in 0.1.0 they were tar files named `.zip` and were replaced by hand).
- Technical documentation in `docs/technical/`: the pipeline, file handling, the noise model, both denoisers, and performance reports for a Raspberry Pi 5, an Intel i5-11600K and an Intel Core Ultra 7 155H.
- `bfd-core`: `Channel` and `CfaPattern` live in their own module and `MosaicError` in `error`, so modules depend on each other in one direction. The public API is unchanged.

## [0.1.0] - 2027-01-01

- `bfd denoise -i photo.CR3 -o photo.dng [--luma 0..100] [--chroma 0..100] [--algo wavelet]`, the first denoiser: à trous wavelets on the Bayer mosaic, with separate strengths for luminance and color noise. It takes one file, several files or a quoted pattern, and never overwrites an input.
- `bfd convert photo.CR3 -o photo.dng [--bits 16] [--no-preview]`, a command that converts a RAW file to a mosaic DNG without denoising. The DNG keeps the raw pixels exactly (checked with rawler and LibRaw), the black and white levels of each file, the CFA pattern, the crop, the color matrices and the camera, lens and exposure metadata. It embeds a thumbnail in IFD0 and a JPEG preview taken from the source file's embedded preview, unless `--no-preview` is given or the source has no preview.
- `bfd noise photo.CR3`, a command that prints the estimated read noise and shot-noise gain of each channel, the signal range and the levels used.
- A list of supported cameras in `docs/cameras.md`.
- The white level of Canon CR2 and CR3 files is now the level where the sensor really saturates, found in the photo or taken from our measurements. On the EOS 70D it was too low (12277 instead of 13583 at ISO 100), which clipped highlights. The EOS R7 keeps 16383.
- Canon CR2 files take their black level and read noise from the masked sensor border, as CR3 files do. The black levels now match LibRaw's.
- Poisson-Gaussian noise model per channel, estimated from a single photo, with the generalised Anscombe transform and the closed-form approximation of its exact unbiased inverse.
- Canon CR3 decoding with rawler, into a Bayer mosaic that splits into four half-size planes (R, G1, G2, B) and merges back exactly.
- Quality and speed tools for the denoisers to come: PSNR, SSIM, a seeded Poisson-Gaussian noise generator, a reference image averaged from a burst, and criterion benchmarks.
- A criterion benchmark for single-photo noise estimation.
- Project setup: Cargo workspace, CI, agent instructions and skills.
- The minimum supported Rust version is now 1.89, as rawler requires.

[Unreleased]: https://github.com/Liloche19/bf-denoiser/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/Liloche19/bf-denoiser/releases/tag/v0.2.0
[0.1.0]: https://github.com/Liloche19/bf-denoiser/releases/tag/v0.1.0
