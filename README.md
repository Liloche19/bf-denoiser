# bf-denoiser

A fast denoiser for camera RAW files, written in Rust, with no AI. It cleans the photo before demosaicing and writes a DNG that is still a RAW file, so you keep editing it in darktable, RawTherapee or Lightroom as usual.

> **Status:** early development. Canon CR3 and CR2 files, one CPU core for now. [Supported cameras](docs/cameras.md) · [Roadmap](ROADMAP.md)

## Quick start

Download `bfd` for your system from the [Releases](https://github.com/Liloche19/bf-denoiser/releases) page (or `cargo install bf-denoiser`), then:

```sh
bfd denoise -i photo.CR3 -o photo.dng                  # fast, default settings
bfd denoise -i photo.CR3 -o photo.dng --algo nlbayes   # slower, keeps fine textures
bfd denoise -i "photos/*.CR3" -o denoised/             # a whole folder
```

Open the DNG in your RAW editor and turn its own noise reduction off.

## Documentation

- [User guide](docs/user-guide.md): all commands and options, algorithms, building from source.
- [Supported cameras](docs/cameras.md)
- [Technical documentation](docs/technical/pipeline.md): how it works and why.

## Stack and layout

Rust (1.89 or newer), [rawler](https://crates.io/crates/rawler) for RAW files and DNG, clap for the CLI.

- `crates/bfd-core`: the denoising core, no file access
- `crates/bfd-io`: reading RAW files and writing DNG
- `crates/bfd-cli`: the `bfd` command (`bf-denoiser` on crates.io)

## Contributing and license

See [CONTRIBUTING.md](CONTRIBUTING.md). LGPL-3.0-or-later: [COPYING.LESSER](COPYING.LESSER), [COPYING](COPYING).
