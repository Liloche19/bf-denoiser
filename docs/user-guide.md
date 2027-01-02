# User guide

How to install `bfd` and use each of its commands. For how the algorithms work, see the [technical documentation](technical/pipeline.md).

## Install

- **Binaries:** download the archive for your system from the [Releases](https://github.com/Liloche19/bf-denoiser/releases) page (Windows x64 and ARM64, Linux x64 and ARM64, macOS Apple Silicon), unpack it and run `bfd --help`. On Windows, run `bfd` from a terminal for now; a GUI and an installer come before 1.0.
- **From crates.io**, with Rust 1.89 or newer: `cargo install bf-denoiser`.
- **From source:**

  ```sh
  git clone https://github.com/Liloche19/bf-denoiser.git
  cd bf-denoiser
  cargo build --release
  ./target/release/bfd --help
  ```

## Denoise photos

```sh
bfd denoise -i photo.CR3 -o photo.dng
bfd denoise -i photo.CR3 -o photo.dng --luma 30 --chroma 75
bfd denoise -i "photos/*.CR3" -o denoised/
bfd denoise -i photo.CR3 -o photo.dng --algo nlbayes
```

Open the DNG in your RAW editor like any other photo, and turn its own noise reduction off. The preview embedded in the DNG is still the camera's own JPEG, so judge the result in the editor.

The denoiser measures the noise in the photo itself. There is nothing to calibrate and no camera profile to install.

### Strength

`--luma` (grain) and `--chroma` (color blotches) go from 0 (off) to 100 (strongest). Each algorithm has its own defaults, which leave a little natural grain: lower `--luma` if you want more of it, raise it for a smoother picture. `--luma 0 --chroma 0` keeps the raw pixels as they are.

### Algorithms

`--algo` picks the algorithm:

- `wavelet` (default) takes a few seconds per photo. Defaults: `--luma 35 --chroma 50`.
- `nlbayes` keeps fine textures such as small print, fabric or foliage better, and is much slower: about 75 s for a 32 MP photo on a Raspberry Pi 5, 33 to 41 s on a recent PC. Multithreading comes in v0.4.0. Defaults: `--luma 85 --chroma 100`.

The two strength scales differ: with `wavelet`, 50 already removes the noise the model predicts; with `nlbayes`, 100 does.

### Several files

With several inputs or a quoted pattern, `-o` is a directory (created if needed) and each photo keeps its name with a `.dng` extension. If one photo fails, the others are still processed and the command ends with an error. `bfd` refuses to overwrite any of its inputs, but it does replace an older output with the same name.

## Convert without denoising

```sh
bfd convert photo.CR3 -o photo.dng
bfd convert photo.CR3 -o photo.dng --bits 16 --no-preview
```

Writes a DNG with the same raw pixels as the input, at the file's own bit depth (14 bits on a Canon EOS R7), or with `--bits 16`, shifted losslessly to 16 bits. The DNG of `denoise` and `convert` keeps the camera, lens and exposure metadata, the color matrices, the white balance as shot and the crop, with a thumbnail and a preview taken from the source file. `--no-preview` leaves the last two out.

## Measure the noise

```sh
bfd noise photo.CR3
```

Prints, for each color channel, the read noise and the shot-noise gain in ADU (raw sensor units), the signal range and the number of signal levels behind the estimate. On Canon CR3 and CR2 files the read noise comes from the sensor's masked border. The [noise model page](technical/noise-model.md) explains what these numbers mean.
