# Changelog

All notable changes to bf-denoiser. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

- Project setup: Cargo workspace, CI, agent instructions and skills.
- `bfd convert photo.CR3 -o photo.dng [--bits 16] [--no-preview]`, a provisional command that converts a RAW file to a mosaic DNG without denoising. The DNG keeps the raw pixels exactly (checked with rawler and LibRaw), the black and white levels of each file, the CFA pattern, the crop, the color matrices and the camera, lens and exposure metadata. It embeds a thumbnail in IFD0 and a JPEG preview taken from the source file's embedded preview, unless `--no-preview` is given or the source has no preview.
- `bfd noise photo.CR3`, a provisional command that prints the estimated read noise and shot-noise gain of each channel, the signal range and the levels used.
- Poisson-Gaussian noise model per channel, estimated from a single photo, with the generalised Anscombe transform and the closed-form approximation of its exact unbiased inverse.
- A criterion benchmark for single-photo noise estimation.
- Canon CR3 decoding with rawler, into a Bayer mosaic that splits into four half-size planes (R, G1, G2, B) and merges back exactly.
- Quality and speed tools for the denoisers to come: PSNR, SSIM, a seeded Poisson-Gaussian noise generator, a reference image averaged from a burst, and criterion benchmarks.
- The minimum supported Rust version is now 1.89, as rawler requires.
