# Roadmap

What is planned, in order. Each milestone ends when its "done when" holds.

## v0.1.0: first working denoiser

1. **Read and write.** Decode Canon CR3 (Bayer mosaic, black and white levels, CFA pattern, EXIF). Write a mosaic DNG at the original bit depth or 16 bits, copying the important metadata (camera, lens, aperture, shutter speed, ISO, focal length, date, color matrices). Quality and speed benchmarks.
   *Done when* a CR3 converted to DNG without processing looks identical in RawTherapee and keeps its metadata.
2. **Noise model.** Estimate shot and read noise per channel; variance stabilisation and its exact inverse. The CLI reports the estimated noise before and after denoising.
   *Done when* the estimate matches the measured noise of the test images.
3. **Fast denoiser and CLI, single thread.** À trous wavelets, with separate luminance and color strength.
   *Done when* results are close to RawTherapee's on real photos and the baseline speed is measured.

## v0.2.0: best quality

4. **Second denoiser**, slower and stronger, chosen with `--algo`.

## v0.3.0: binning

5. **Binning**, 2×2 or 4×4, into RGB superpixels: a quarter (or a sixteenth) of the resolution. With 2×2, red and blue keep their noise and green drops by √2; with 4×4 every channel's noise is about halved (green a little more). Written as a linear DNG, after denoising (`bfd denoise --bin`) or without it (`bfd bin`).

## v0.4.x: speed

6. **Multithreading** over tiles (v0.4.0). Target: a 32 MP photo in under a second.
7. **SIMD and optimisations** (v0.4.1): vectorised inner loops (NEON on ARM, SSE/AVX on x86), fewer copies and allocations, profiling-driven fixes.
8. **GPU (WebGPU)**, only if the CPU misses the target: then it ships as v0.5.0 and every later 0.x release moves up by one. Otherwise it comes after v1.0.0, probably in v1.1.0. CUDA only if it beats WebGPU.

## v0.5.0: graphical application

9. **GUI**, a classic denoising tool with a before and after view, built with [iced](https://iced.rs).

## v0.6.0 and after: more cameras and formats

10. **More formats, one family at a time:** DNG, TIFF and FITS input, then Nikon, Sony and other RAW formats. Each addition that reaches the "verified" tier of `docs/cameras.md` ships as the next minor version (v0.6.0, v0.7.0…).

## v1.0.0: usable by everyone

11. **C library** with a stable API.
12. **Windows installer** (`.msi` or `.exe`) that installs the CLI and the GUI.
   *Done when* someone who has never used a terminal can install bf-denoiser on Windows and denoise a RAW file from the GUI.
13. **Package managers:** winget with the Windows installer, a Homebrew tap and an AUR package updated by the release CI, Flathub with the GUI. Linux packages are named `bf-denoiser`, because `bfd` is also the name of GNU binutils' library. crates.io is already done, since v0.1.0.

## After v1.0.0

14. **Calibration library:** optional bias series per camera and ISO, read from the EXIF, to remove fixed-pattern noise and use the measured read noise.
15. **Siril lights:** denoise calibrated FITS frames, color or mono.
16. **Plugins**, starting with Siril.

## Later, optional

- AI denoising, if the classic methods fall short.
- GPU (WebGPU, then CUDA if it beats it), if not needed before v1.0.0: probably v1.1.0.
