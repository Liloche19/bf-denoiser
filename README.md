# bf-denoiser

A blazingly fast denoiser for camera RAW files, written in Rust, with no AI.

bf-denoiser removes noise from your photos before they are demosaiced, where the noise is easiest to tell apart from detail. It writes a DNG that is still a RAW file, so you keep editing it in darktable, RawTherapee or Lightroom as usual, with your white balance, lens corrections and colors intact.

> **Status:** early development. Nothing to use yet; see [ROADMAP.md](ROADMAP.md) for what is coming.

## Stack

Rust (stable, edition 2024), as a Cargo workspace. The CLI uses clap. Later: rayon for multithreading, WebGPU for the GPU.

## Usage

```sh
cargo run -p bfd-cli -- --help
```

The `bfd` command does not denoise yet. Its commands arrive with the first denoiser.

## Layout

- `crates/bfd-core`: the denoising core (no file access)
- `crates/bfd-io`: reading RAW files and writing DNG
- `crates/bfd-cli`: the `bfd` command

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

LGPL-3.0-or-later. See [COPYING.LESSER](COPYING.LESSER) and [COPYING](COPYING).
