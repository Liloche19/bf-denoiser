# bfd-io

Part of [bf-denoiser](https://github.com/Liloche19/bf-denoiser), a fast RAW denoiser written in Rust that works on the Bayer mosaic, before demosaicing.

File input and output: decodes Canon CR3 and CR2 files with [rawler](https://crates.io/crates/rawler), finds the real black and white levels, and writes mosaic DNG files that stay editable RAW files. Most users want the `bfd` command instead: `cargo install bf-denoiser`.
