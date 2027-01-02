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

## Bin photos

```sh
bfd denoise -i photo.CR3 -o photo.dng --bin     # denoise, then 2x2
bfd denoise -i photo.CR3 -o photo.dng --bin 4   # denoise, then 4x4
bfd bin -i photo.CR3 -o photo.dng               # 2x2 without denoising
bfd bin -i photo.CR3 -o photo.dng --factor 4    # 4x4 without denoising
bfd bin -i "photos/*.CR3" -o binned/            # a whole folder
```

Binning turns each block of N x N photosites into one RGB pixel. `--bin` in `bfd denoise` uses 2 when given alone; `bfd bin` defaults to `--factor 2`. Both accept 2 or 4.

With 2, a 32 MP photo becomes 8 MP: red and blue keep their noise and green's noise drops by √2. With 4 it becomes 2 MP, every channel's noise drops by about half, and the DNG gets much smaller; 2 barely changes the file size. `bfd denoise --bin` writes the denoised pixels and is the choice for noisy photos, while `bfd bin` leaves the pixels raw and is quicker.

The result is a linear DNG. It is already in color, so editors no longer demosaic it and the photo has no demosaicing artifacts (false color, zipper), but it is still a raw file: white balance and exposure stay editable. `bfd` cannot denoise a linear DNG afterwards, so denoise first if you need it. At the same output size, a photo demosaiced in the editor and then downscaled looks less noisy than a binned one, since a binned pixel uses only its own block of photosites. See [binning](technical/binning.md) for the numbers, clipping and color offsets.

## Measure the noise

```sh
bfd noise photo.CR3
```

Prints, for each color channel, the read noise and the shot-noise gain in ADU (raw sensor units), the signal range and the number of signal levels behind the estimate. On Canon CR3 and CR2 files the read noise comes from the sensor's masked border. The [noise model page](technical/noise-model.md) explains what these numbers mean.
