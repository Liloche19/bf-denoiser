# Binning

Binning turns blocks of photosites into RGB pixels. The averaging code is in [`crates/bfd-core/src/bin.rs`](../../crates/bfd-core/src/bin.rs), the linear DNG writer in [`crates/bfd-io/src/linear.rs`](../../crates/bfd-io/src/linear.rs), and the two commands in [`crates/bfd-cli/src/bin.rs`](../../crates/bfd-cli/src/bin.rs) and [`crates/bfd-cli/src/denoise.rs`](../../crates/bfd-cli/src/denoise.rs).

## What it does

Each NxN block of photosites becomes one RGB pixel, for N = 2 or 4. With N=2, a superpixel, the block holds one red and one blue photosite and two green ones: the pixel gets that red, that blue and the mean of the two greens. With N=4 it gets the mean of 4 red, 8 green and 4 blue photosites. The 32 MP Canon EOS R7 photo becomes 8 MP at N=2 (3480x2320 after the crop) and 2 MP at N=4 (1740x1160).

`bin` works on the four half-size planes from `Mosaic::split` (R, G1, G2 and B), so the four CFA patterns need no special case. It takes a `Planes` and a `BinFactor` (`Two` or `Four`) and returns an `RgbImage` with one `[R, G, B]` value per output pixel. `bfd denoise --bin` denoises first and bins the denoised planes before any rounding to integers. Rows and columns at the right and bottom that do not fill a block are dropped; at N=4 the 70D mosaic drops 2 rows of its 3670.

## Why superpixels

Every value is the mean of real measurements. Demosaicing never runs, so its artifacts (false color, zipper, maze) cannot appear.

## Noise: theory

Independent photosites with noise standard deviation $\sigma$ have a mean with standard deviation $\sigma / \sqrt{n}$ when $n$ of them are averaged. The noise of a binned channel is therefore:

| Block | Red | Green | Blue |
| --- | --- | --- | --- |
| N=2 | 1 | 1/√2 = 0.707 | 1 |
| N=4 | 0.5 | 0.354 | 0.5 |

The table gives the ratio to one unbinned photosite. With N=2 the noise of a red or blue pixel does not change; green drops by $\sqrt{2}$. With N=4 red and blue halve and green drops by $\sqrt{8}$.

## Measured noise

The ratio is the standard deviation of the first frame minus the mean of the rest of its burst, binned divided by unbinned, with samples at or above 0.9 left out. The tests `*_binning_noise` in [`crates/bfd-io/tests/quality_dataset.rs`](../../crates/bfd-io/tests/quality_dataset.rs) print these values and check them against the theory:

| Camera and ISO | Factor | R | G | B |
| --- | --- | --- | --- | --- |
| R7 ISO 3200 | N=2 | 1.000 | 0.709 | 1.000 |
| R7 ISO 3200 | N=4 | 0.509 | 0.361 | 0.510 |
| R7 ISO 12800 | N=2 | 1.000 | 0.709 | 1.000 |
| R7 ISO 12800 | N=4 | 0.547 | 0.364 | 0.550 |
| 70D ISO 6400 | N=2 | 1.000 | 0.710 | 1.000 |
| 70D ISO 6400 | N=4 | 0.510 | 0.362 | 0.512 |

At N=4 the R7 files at ISO 12800 fall a little less than theory predicts. Neighboring photosites of the same color are not independent there. Measured on the difference of two frames, red has correlation 0.063 horizontally, 0.069 vertically and 0.053 diagonally (blue 0.067, 0.073 and 0.058), and 0.003 or less two photosites away. At ISO 3200 the correlations are 0.006, 0.012 and 0.003. With these values the expected ratio is $\sqrt{1 + 0.063 + 0.069 + 0.053}/2 = 0.544$, close to the measured 0.547. A likely cause is processing in the camera before the RAW file is written; we have not proved it.

With denoising first (wavelet defaults), the remaining noise relative to the original unbinned noise is:

| Camera and ISO | N=2 | N=4 |
| --- | --- | --- |
| R7 ISO 3200 | 0.338 / 0.318 / 0.345 | 0.202 / 0.197 / 0.209 |
| R7 ISO 12800 | 0.351 / 0.300 / 0.364 | 0.221 / 0.184 / 0.234 |
| 70D ISO 6400 | 0.397 / 0.342 / 0.396 | 0.226 / 0.202 / 0.224 |

Each cell is R / G / B. After denoising, what is left is correlated between neighbors, so N=4 divides it by about 1.6 to 2.2 instead of 2 to 2.8.

## Compared with demosaicing and downscaling

On the R7 ISO 12800 burst, the first frame and the burst mean were developed the same way in RawTherapee 5.11 with the neutral profile, midtones and linear light. Noise in 1e-4 of full scale:

| Output size | Method | R | G | B |
| --- | --- | --- | --- | --- |
| 8 MP | AMaZE then Lanczos | 248 | 174 | 212 |
| 8 MP | `bin` N=2 | 432 | 283 | 364 |
| 2 MP | AMaZE then Lanczos | 185 | 115 | 157 |
| 2 MP | `bin` N=4 | 236 | 147 | 200 |

At equal size, binning shows more noise than demosaicing and downscaling. Demosaicing and Lanczos spread each pixel over more photosites than one block, which averages more noise; a superpixel uses only its own block. Binning gives pixels made only of measurements, without demosaicing artifacts. If noise is the concern, denoise first with `denoise --bin`.

## Clipping

`bin` sets a channel to white when any photosite in that channel's block is at or above white. Averaging a clipped photosite with unclipped ones would give a value below white that looks valid, and the editor would no longer recognize the highlight as blown and would turn it magenta after white balance. The other channels of the pixel are unaffected. Negative samples are not clamped, so averages of dark samples stay unbiased; the linear DNG clamps them to 0 later, see [Limits](#limits).

The cost is that just below saturation noise can push one photosite of a block over the limit, so the channel goes to white a little early. On an R7 ISO 6400 sky at N=4, the green of pixels between 0.9 and 0.99 averages 0.99 where demosaicing and downscaling gives 0.96 (0.865 against 0.853 between 0.8 and 0.9), which shows as a slightly more cyan band around blown areas. At N=2: 0.983 against 0.970.

## The linear DNG

A linear DNG stores `PhotometricInterpretation` = `LinearRaw`, 3 samples per pixel, 16 bits each, compressed with lossless JPEG. Each normalised sample $x = (s - b_c) / (w - b_c)$, with $s$ the ADU value, $b_c$ the channel black level and $w$ the white level, becomes `round(x * 65535)` clamped to `0..=65535`; NaN goes to 0. One 14-bit ADU is about 4.6 steps at black 2047 and 4.1 at black 511, so rounding loses nothing. `BlackLevel` is 0 and `WhiteLevel` is 65535.

rawler's `DngWriter` supports three samples per pixel, so the same writer, metadata code, preview and atomic rename are used. The masked border is not written, `ActiveArea` covers the whole binned image, and the default crop scales inward to whole output pixels: on the R7, 6960x4640 at (12, 12) becomes 3480x2320 at (6, 6) at N=2 and 1740x1160 at (3, 3) at N=4.

Raw tags of a DNG input that describe the mosaic grid or its per-CFA noise are dropped, among them OpcodeList1, OpcodeList2, OpcodeList3, NoiseProfile, BayerGreenSplit, ChromaBlurRadius and AntiAliasStrength. Only CameraCalibration1 to 3, ForwardMatrix1 to 3, NoiseReductionApplied and ProfileGainTableMap survive. Lens corrections stored in OpcodeList3 are lost.

Checks:

- LibRaw reads back the binned means computed independently with numpy from the original RAW within 1 step of 65535 ([`scripts/check_linear_dng.py`](../../scripts/check_linear_dng.py), R7 and 70D, both factors).
- exiftool finds the same camera, lens, exposure and color metadata as in the mosaic DNG.
- RawTherapee 5.11 opens the linear DNG with the as-shot white balance and the same colors as the mosaic DNG; on the R7 ISO 12800 burst average, the mean agrees within 0.3 % per channel, and medium tones from 1 % to 80 % of full scale agree within 1.3 %. RawTherapee ignores the crop tags and shows the full 3492x2330 image.
- darktable and Lightroom were not tested.

## Speed

On a Raspberry Pi 5, criterion on a 6960x4640 mosaic gives 46 ms to bin the planes at N=2 and 28 ms at N=4; splitting the mosaic and binning at N=2 takes 105 ms. These steps use one core. Whole commands on a 46 MB R7 CR3, measured with hyperfine (5 runs after one warm-up): `bfd convert` 1.38 s, `bfd bin` 1.41 s, `bfd bin --factor 4` 1.20 s, `bfd denoise` 4.04 s, `bfd denoise --bin` 3.87 s, `bfd denoise --bin 4` 3.66 s; `bfd bin` on a 70D CR2 takes 1.04 s. Nearly all the time of `bfd bin` goes into decoding and writing, where rawler uses several cores.

## File size

On an R7 ISO 6400 photo the mosaic DNG is 39.7 MB, the linear DNG is 37.3 MB at N=2 and 9.0 MB at N=4. N=2 has a quarter of the pixels but three 16-bit samples each instead of one 14-bit sample, so the file shrinks very little; N=2 is not a way to save space.

## Limits

- Resolution: half at N=2 and a quarter at N=4, in each direction.
- Color offset: in a 2x2 block red, green and blue are not measured at the same place. Red and blue sit one photosite apart horizontally and vertically, half an output pixel in each direction. The two greens average to the block center, and red and blue are a quarter of an output pixel from it in x and in y. At N=4 the offsets are half as large in output pixels. Fine high-contrast edges can show a slight color fringe. We do not correct it, since that takes interpolation.
- Values below black clip to 0 in the DNG, since its samples are integers with `BlackLevel` 0, so the darkest areas get slightly brighter. Where the burst mean is under 0.2 % of full scale, the mean error of a frame goes from +0.10 % to +0.28 % of full scale in red at R7 ISO 12800 with N=2, from +0.04 % to +0.10 % with N=4, and from +0.02 % to +0.05 % at ISO 3200 with N=2. The error before clipping is not zero because pixels are selected on a noisy reference. RawTherapee also brightens those shadows when it develops the mosaic DNG. On a noisy photo that was not denoised, this gives the deepest shadows a slight reddish tint; denoising first mostly removes it. We tried a `BlackLevel` of 4096 to keep the negative values: RawTherapee 5.11 clips them anyway and develops the photo 7 % brighter, so the level stays at 0.
- The output cannot be denoised afterwards: `bfd` refuses linear DNGs, so denoise first with `denoise --bin`.
- DNG only for now; TIFF comes with the formats milestone.
