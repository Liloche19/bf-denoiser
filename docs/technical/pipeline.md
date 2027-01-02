# Pipeline

This page follows a photo through `bfd denoise`, from the camera RAW file to the DNG it writes. The command lives in [`crates/bfd-cli/src/denoise.rs`](../../crates/bfd-cli/src/denoise.rs), decoding and DNG writing in [`crates/bfd-io/src/`](../../crates/bfd-io/src/lib.rs), and image planes, noise model and denoiser in [`crates/bfd-core/src/`](../../crates/bfd-core/src/lib.rs).

A sensor records a Bayer mosaic through a color filter array (CFA), a 2x2 repeating pattern of red, green and blue filters, so each pixel holds one number. The sensor converter outputs those integers in ADU (analog-to-digital units). The black level is the ADU value for no light and the white level is the value at saturation; the difference is the usable range.

```mermaid
flowchart TD
    A["CLI<br/>bfd-cli denoise.rs"] --> B["decode<br/>bfd-io decode.rs"]
    B --> C["levels<br/>black and white"]
    C --> D["mosaic<br/>active area"]
    C --> E["masked<br/>optical black"]
    D --> F["split<br/>Mosaic::split"]
    E --> G["split masked<br/>Mosaic::split"]
    F --> H["planes"]
    F --> I["estimate noise<br/>estimate_noise"]
    G --> J["masked planes"]
    J --> I
    H --> K["denoise<br/>Wavelet or NlBayes"]
    I --> K
    K --> L["merge<br/>Mosaic::merge"]
    L --> M["write DNG<br/>write_dng_with_options"]
    B -.->|metadata| M
```

| Step | What goes in and out | Where |
| --- | --- | --- |
| 1. CLI | Input paths or patterns and an output path. It expands patterns, plans one output per input, refuses to overwrite any input, then processes the files one by one; a failed file is reported and the others continue. | `bfd-cli`, [`crates/bfd-cli/src/denoise.rs`](../../crates/bfd-cli/src/denoise.rs), `run`, `plan_jobs`, `denoise_file` |
| 2. Decode | RAW file to `RawImage { mosaic, masked, metadata }`. On an R7 the sensor frame is 7128x4732, the mosaic 6984x4660 starting at (144, 72), and the crop shown by editors 6960x4640. | `bfd-io`, [`crates/bfd-io/src/decode.rs`](../../crates/bfd-io/src/decode.rs), `decode` |
| 3. Levels | Frame samples and metadata to black and white levels. Black comes from the masked border, white from the sensor's real saturation; see [black level](file-handling.md#black-level) and [white level](file-handling.md#white-level). | `bfd-io`, [`crates/bfd-io/src/decode.rs`](../../crates/bfd-io/src/decode.rs), `mosaic_format`, [`white.rs`](../../crates/bfd-io/src/white.rs) |
| 4. Split | Mosaic to four half-size `f32` planes R, G1, G2 and B, rescaled per channel with 0 at black and 1 at white. Merging back is exact when nothing changed, which property tests in [`crates/bfd-core/tests/round_trip.rs`](../../crates/bfd-core/tests/round_trip.rs) check. | `bfd-core`, [`crates/bfd-core/src/mosaic.rs`](../../crates/bfd-core/src/mosaic.rs), `Mosaic::split` |
| 5. Noise estimate | Planes of the photo plus planes of the masked border to a `NoiseModel` with a gain and read noise for each channel. | `bfd-core`, [`crates/bfd-core/src/estimate.rs`](../../crates/bfd-core/src/estimate.rs), `estimate_noise` |
| 6. Denoise | Planes and noise model to denoised planes: stabilise, balance, transform to luminance and color, filter, invert. `--algo` picks the filter: `wavelet` (default) shrinks [à trous wavelet coefficients](wavelet-denoiser.md), `nlbayes` runs the slower [NL-Bayes](nl-bayes.md). Both work on tiles with a 256x256 core, and for both a test compares tile sizes 64, 100 and 1024: the result does not depend on the tile size. Tiles let threads and a GPU reuse the same code later; today one core runs them in order. | `bfd-core`, [`crates/bfd-core/src/wavelet.rs`](../../crates/bfd-core/src/wavelet.rs), [`crates/bfd-core/src/domain.rs`](../../crates/bfd-core/src/domain.rs), [`nl_bayes.rs`](../../crates/bfd-core/src/nl_bayes.rs), `Denoiser::denoise` on `Wavelet` or `NlBayes` |
| 7. Merge | Planes and format back to a mosaic in ADU, rounded and clamped to the range of the bit depth. NaN becomes 0. | `bfd-core`, [`crates/bfd-core/src/mosaic.rs`](../../crates/bfd-core/src/mosaic.rs), `Mosaic::merge` |
| 8. Write | Mosaic and metadata to a DNG file. | `bfd-io`, [`crates/bfd-io/src/dng.rs`](../../crates/bfd-io/src/dng.rs), `write_dng_with_options` |

During split each channel sample $s$ becomes $x = (s - b_c) / (w - b_c)$, where $b_c$ is that channel's black level and $w$ is the white level. Nothing is clamped: samples below black stay negative, otherwise the average of dark areas would drift bright.

With `--luma 0 --chroma 0` the command skips steps 4 to 7 and writes the raw samples as they were, without running the noise estimate.

## Why denoise before demosaicing

Demosaicing turns the one-value-per-pixel mosaic into full color pixels, and RAW editors do it when they open the file. On the mosaic each sample's noise is independent of its neighbors and follows the simple law described in [the noise model](noise-model.md). Demosaicing mixes neighbors and makes the noise correlated, which makes it harder to tell apart from detail. Denoising before demosaicing also keeps the output a normal RAW file: the DNG stays undemosaiced, linear and free of white balance or lens corrections, so the user edits it in a RAW editor as usual.

## How the code is organized

The workspace has three crates. `bfd-core` holds image planes, the noise model and denoisers, with no I/O and no printing. `bfd-io` decodes RAW files with rawler and writes DNG files with their metadata. `bfd-cli` builds the `bfd` binary (crate `bf-denoiser`) and stays thin: it parses arguments, expands inputs, plans outputs and calls the other two crates.

Inside `bfd-core` the dependencies point one way. [`channel.rs`](../../crates/bfd-core/src/channel.rs) defines `Channel` and `CfaPattern`; [`error.rs`](../../crates/bfd-core/src/error.rs) defines `MosaicError` using `channel`; [`planes.rs`](../../crates/bfd-core/src/planes.rs) uses both; [`mosaic.rs`](../../crates/bfd-core/src/mosaic.rs) uses `channel`, `error` and `planes`. [`model.rs`](../../crates/bfd-core/src/model.rs) uses `channel` and `mosaic`. [`estimate.rs`](../../crates/bfd-core/src/estimate.rs) and [`anscombe.rs`](../../crates/bfd-core/src/anscombe.rs) build on `model` and `planes`, with numeric casts from [`cast.rs`](../../crates/bfd-core/src/cast.rs). [`denoise.rs`](../../crates/bfd-core/src/denoise.rs) defines the `Denoiser` trait using `model` and `planes`; [`strength.rs`](../../crates/bfd-core/src/strength.rs) defines `Strength`; [`domain.rs`](../../crates/bfd-core/src/domain.rs) holds the stabilisation, channel balance, Hadamard transform and locally unbiased inverse shared by the denoisers; and [`wavelet.rs`](../../crates/bfd-core/src/wavelet.rs) and [`nl_bayes.rs`](../../crates/bfd-core/src/nl_bayes.rs) implement the trait on top of `domain` and `strength`, without using each other.

Adding an algorithm means one new type that implements `Denoiser` and one extra value of `Algo` in [`crates/bfd-cli/src/denoise.rs`](../../crates/bfd-cli/src/denoise.rs). Three other modules are measuring tools outside the pipeline: [`quality.rs`](../../crates/bfd-core/src/quality.rs) computes PSNR (peak signal-to-noise ratio) and SSIM (structural similarity index), [`noise.rs`](../../crates/bfd-core/src/noise.rs) generates synthetic Poisson-Gaussian noise, and [`burst.rs`](../../crates/bfd-core/src/burst.rs) averages a burst of frames into a reference.

## Where the time goes

These timings were measured on a Raspberry Pi 5 with one core, on Canon EOS R7 files unless stated. Decode takes 401 ms, split 66 ms, merge 162 ms and DNG writing 466 ms: criterion medians measured on the 6982x4654 mosaic of that time ([PR #3](https://github.com/Liloche19/bf-denoiser/pull/3)). The noise estimate takes 106 ms on a 6960x4640 mosaic ([PR #5](https://github.com/Liloche19/bf-denoiser/pull/5)). The wavelet denoiser takes 2.41 s on a 32 MP mosaic; NL-Bayes takes about 70 s on the same size ([details](nl-bayes.md#speed)). With the wavelets, the whole command takes 4.0 s with a peak of 560 MB on an R7 CR3 and 2.8 s on a 70D CR2 ([PR #9](https://github.com/Liloche19/bf-denoiser/pull/9)). Those measurements were made separately, on different files and commits, so they do not add up exactly to 4.0 s. The target in [ROADMAP.md](../../ROADMAP.md) is 32 MP in under a second with multithreading.
