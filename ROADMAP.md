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

## v0.3.0: speed

5. **Multithreading** over tiles. Target: a 32 MP photo in under a second.
6. **GPU (WebGPU)**, right after multithreading if it misses the target; otherwise near the end. CUDA only if it beats WebGPU.

## Towards v1.0.0: usable by everyone

7. **2×2 binning** into superpixels: a quarter of the resolution, half the noise, written as a linear DNG.
8. **More formats:** DNG, TIFF and FITS input; Nikon and Sony RAW.
9. **C library** with a stable API.
10. **GUI**, a classic denoising tool with a before and after view.
11. **Windows installer** (`.msi` or `.exe`) that installs the CLI and the GUI (v1.0.0).
   *Done when* someone who has never used a terminal can install bf-denoiser on Windows and denoise a RAW file from the GUI.
12. **Package managers:** winget with the Windows installer, a Homebrew tap and an AUR package updated by the release CI, Flathub with the GUI. Linux packages are named `bf-denoiser`, because `bfd` is also the name of GNU binutils' library. crates.io is already done, since v0.1.0.

## After v1.0.0

13. **Calibration library:** optional bias series per camera and ISO, read from the EXIF, to remove fixed-pattern noise and use the measured read noise.
14. **Siril lights:** denoise calibrated FITS frames, color or mono.
15. **Plugins**, starting with Siril.

## Later, optional

- AI denoising, if the classic methods fall short.
- GPU or CUDA, if not done at step 6.
