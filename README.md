# bf-denoiser

A blazingly fast denoiser for camera RAW files, written in Rust, with no AI.

bf-denoiser removes noise from your photos before they are demosaiced, where the noise is easiest to tell apart from detail. It writes a DNG that is still a RAW file, so you keep editing it in darktable, RawTherapee or Lightroom as usual, with your white balance, lens corrections and colors intact.

> **Status:** early development. `bfd denoise` works on Canon CR3 and CR2 files, on a single CPU core for now. See [docs/cameras.md](docs/cameras.md) for the cameras we checked and [ROADMAP.md](ROADMAP.md) for what is coming.

## Stack

Rust (stable, edition 2024, 1.89 or newer), as a Cargo workspace. [rawler](https://crates.io/crates/rawler) reads the RAW files and writes the DNG; the CLI uses clap. Later: rayon for multithreading, WebGPU for the GPU.

## Install

Download the archive for your system from the [Releases](https://github.com/Liloche19/bf-denoiser/releases) page, unpack it and run `bfd --help`. On Windows, run `bfd` from a terminal for now; a GUI and an installer come before 1.0.

With Rust 1.89 or newer, `cargo install bf-denoiser` builds and installs the same `bfd` command from crates.io.

To build from source instead, follow the [Usage](#usage) commands below.

## Usage

```sh
cargo build --release
./target/release/bfd denoise -i photo.CR3 -o photo.dng
./target/release/bfd denoise -i photo.CR3 -o photo.dng --luma 30 --chroma 75
./target/release/bfd denoise -i "photos/*.CR3" -o denoised/
./target/release/bfd denoise -i photo.CR3 -o photo.dng --algo nlbayes
```

Open the DNG in your RAW editor like any other photo, and turn its own noise reduction off.

`--luma` and `--chroma` go from 0 (off) to 100 (strongest). Each algorithm has its own defaults, which leave a little natural grain; lower `--luma` if you want more of it, raise it for a smoother picture. `--luma 0 --chroma 0` keeps the raw pixels as they are.

`--algo` picks the algorithm:

- `wavelet` (default) takes a few seconds per photo. Its defaults are `--luma 35 --chroma 50`.
- `nlbayes` keeps fine textures such as small print, fabric or foliage better, and takes a little over a minute for a 32 MP photo on a Raspberry Pi 5. Multithreading comes in v0.4.0. Its defaults are `--luma 70 --chroma 100`.

The two strength scales differ: with `wavelet`, 50 already removes the noise the model predicts, and with `nlbayes`, 100 does.

With several inputs or a pattern, `-o` is a directory (created if needed) and each photo keeps its name with a `.dng` extension. If one photo fails, the others are still processed and the command ends with an error. bfd refuses to overwrite any of its inputs, but it does replace an older output with the same name.

The denoiser measures the noise in the photo itself. There is nothing to calibrate and no camera profile to install.

Two more commands help to check files:

```sh
./target/release/bfd convert photo.CR3 -o photo.dng   # same raw pixels, no denoising
./target/release/bfd noise photo.CR3                  # the noise measured in the photo
```

`bfd convert` writes a DNG with the same raw pixels as the input, at the file's own bit depth (14 bits on a Canon EOS R7) or, with `--bits 16`, shifted losslessly to 16 bits. The DNG of `denoise` and `convert` keeps the camera, lens and exposure metadata, the color matrices, the white balance as shot and the crop, with a thumbnail and a preview taken from the source file. `convert --no-preview` leaves the last two out. The preview inside a denoised DNG is still the camera's own JPEG, so judge the result in the editor.

`bfd noise` prints, for each channel, the read noise and the shot-noise gain in ADU, and the signal range and number of signal levels behind the estimate. On Canon CR3 and CR2 the read noise comes from the sensor's masked border.

## Documentation

Technical pages explain how each part works and why it is built that way.

- [Pipeline](docs/technical/pipeline.md): the path of a photo through `bfd denoise`.
- [File handling](docs/technical/file-handling.md): RAW decoding, black and white levels, and DNG output.
- [Noise model](docs/technical/noise-model.md): estimating noise from one photo and variance stabilisation.
- [Wavelet denoiser](docs/technical/wavelet-denoiser.md): balancing, wavelets, shrinkage and quality.
- [NL-Bayes denoiser](docs/technical/nl-bayes.md): similar patches, the two passes, parameters, quality and speed.
- [Supported cameras](docs/cameras.md): what we checked and how to help verify a camera.

## Layout

- `crates/bfd-core`: the denoising core (no file access)
- `crates/bfd-io`: reading RAW files and writing DNG
- `crates/bfd-cli`: the `bfd` command (package `bf-denoiser` on crates.io)

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

LGPL-3.0-or-later. See [COPYING.LESSER](COPYING.LESSER) and [COPYING](COPYING).
