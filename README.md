# bf-denoiser

A blazingly fast denoiser for camera RAW files, written in Rust, with no AI.

bf-denoiser removes noise from your photos before they are demosaiced, where the noise is easiest to tell apart from detail. It writes a DNG that is still a RAW file, so you keep editing it in darktable, RawTherapee or Lightroom as usual, with your white balance, lens corrections and colors intact.

> **Status:** early development. Step 2 adds the noise model and `bfd noise`. No denoising yet: `bfd convert` turns a Canon CR3 into a DNG with the same raw pixels, to check the file handling. See [ROADMAP.md](ROADMAP.md) for what is coming.

## Stack

Rust (stable, edition 2024, 1.89 or newer), as a Cargo workspace. [rawler](https://crates.io/crates/rawler) reads the RAW files and writes the DNG; the CLI uses clap. Later: rayon for multithreading, WebGPU for the GPU.

## Usage

```sh
cargo build --release
./target/release/bfd convert photo.CR3 -o photo.dng
./target/release/bfd convert photo.CR3 -o photo.dng --bits 16
./target/release/bfd convert photo.CR3 -o photo.dng --no-preview
./target/release/bfd noise photo.CR3
```

`bfd convert` is provisional: it does not denoise. It writes a mosaic DNG with the same raw pixels as the input, at the file's own bit depth (14 bits on a Canon EOS R7) or, with `--bits 16`, shifted losslessly to 16 bits. The camera, lens and exposure metadata, color matrices, white balance as shot, black and white levels and crop are copied over. By default the DNG also carries a thumbnail in IFD0 and a JPEG preview taken from the source file's embedded preview; `--no-preview` leaves both out. The real command arrives with the first denoiser.

`bfd noise` prints, for each channel, the read noise in ADU, the shot-noise gain in ADU per ADU, and the signal range and number of signal levels used for the estimate. It works from the single photo by measuring smooth areas of the image; on Canon CR3 the read noise comes from the sensor's masked border. The command is provisional and will be replaced by the real CLI at roadmap step 3.

## Layout

- `crates/bfd-core`: the denoising core (no file access)
- `crates/bfd-io`: reading RAW files and writing DNG
- `crates/bfd-cli`: the `bfd` command

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

LGPL-3.0-or-later. See [COPYING.LESSER](COPYING.LESSER) and [COPYING](COPYING).
