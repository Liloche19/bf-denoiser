# NL-Bayes denoiser

This page describes the non-local Bayes denoiser behind `NlBayes`, which `bfd denoise --algo nlbayes` runs. It is slower than the [wavelet denoiser](wavelet-denoiser.md) and keeps fine textures better. The code is in [`crates/bfd-core/src/nl_bayes.rs`](../../crates/bfd-core/src/nl_bayes.rs). Like the wavelet denoiser, it takes the four normalised Bayer planes R, G1, G2 and B and a noise model, and returns four denoised planes.

## The idea

A photo repeats itself: a piece of wall, a letter stroke or a fir branch has lookalikes close by. NL-Bayes cuts the image into small patches, finds the patches that look like a given one, and studies how the group varies. Variation that the noise model explains is removed; variation beyond it is detail and stays. Lebrun, Buades and Morel published the method in 2013, and the implementation here follows their two papers with the changes listed below.

The wavelet denoiser decides from the energy around one pixel, so a texture fainter than the noise looks like noise to it. NL-Bayes gathers 60 examples of that texture before deciding, which is why it can keep it.

## Overview

1. Stabilise the noise, balance the channels and split luminance from color, with the code of [`domain.rs`](../../crates/bfd-core/src/domain.rs) that both denoisers share. See [balancing](wavelet-denoiser.md#balancing-the-channels) and [luminance and color](wavelet-denoiser.md#luminance-and-color). Each of the four planes $L, C_1, C_2, C_3$ then carries white noise of known variance $\nu$.
2. First pass: group similar patches of the noisy image, filter each group, and average all the results into a basic estimate.
3. Second pass: group again, this time by similarity in the basic estimate, and filter the noisy patches with statistics taken from the basic estimate.
4. Put back the share of grain that the strengths ask for.
5. Go back to the Bayer planes with the shared [locally unbiased inverse](wavelet-denoiser.md#the-inverse). Clipped samples pass through unchanged and the output is clamped to 0..1.

## Finding similar patches

A patch is 5x5 pixels of a half-size plane, so it spans 10x10 pixels of the photo. Reference patches sit on a grid of step 4, plus the last row and column, so that every pixel belongs to at least one. For each reference, the candidates are all patches whose corner is within 17 pixels in both directions (a 35x35 window, cut at the image edges). The distance is the sum of squared differences over the 25 pixels of the luminance plane, which has the best signal-to-noise ratio. The first pass keeps the 60 closest candidates and the second pass the 40 closest. Ties are broken by position, so the output is deterministic.

The four planes use the same group: one search, four filters.

## First pass

For one plane, let $p_1 \dots p_n$ be the patches of a group written as vectors of 25 values, $\bar p$ their mean and $C$ their covariance,

```math
C = \frac{1}{n-1}\sum_i (p_i - \bar p)(p_i - \bar p)^T.
```

If the clean patches follow a Gaussian law with covariance $C_u$, then $C \approx C_u + \nu I$, and the most likely clean patch given a noisy one is

```math
\hat p_i = \bar p + (C - \nu I)\,C^{-1}(p_i - \bar p) = \bar p + \left(I - \nu\,C^{-1}\right)(p_i - \bar p).
```

Directions in which the group varies as much as noise alone are flattened to the mean. Directions with more variation are kept nearly as they are.

The code inverts $C + 0.05\,\nu I$, because a group with few or nearly equal patches has a singular covariance. The small added diagonal costs less than 0.01 dB and makes the Cholesky factorisation always possible.

Before all this comes a test for flat areas. If the variance of all the $25n$ values of the group is below $1.05\,\nu$, the group holds nothing but noise and every patch becomes the group's mean. Without it, the noise left in flat synthetic areas is 1.5 to 1.7 times higher.

Every filtered patch goes back to its place, whether it is the reference or one of its neighbors, and each pixel ends up as the plain average of all the patches that cover it. This is the basic estimate. Keeping only the reference patch of each group loses 0.2 dB.

## Second pass

The basic estimate is clean enough to tell which patches really look alike and how they vary. The second pass searches on its luminance, then takes the mean $\bar b$ and the covariance $C_b$ from the patches of the basic estimate and filters the patches of the noisy image:

```math
\hat p_i = \bar b + C_b\,(C_b + \nu I)^{-1}(p_i - \bar b).
```

This is a Wiener filter that learned its shape from the group. The results are averaged the same way. Measured on the bursts below, the second pass adds 0.4 to 0.7 dB.

## Strengths

`--luma` applies to $L$ and `--chroma` to the three color planes. A strength $s$ sets the share $\beta = s/100$ of the noise variance that is removed:

```math
\text{out} = t + \beta\,(\hat t - t)
```

where $t$ is the noisy plane and $\hat t$ the final estimate. Averaging is linear, so blending at the end gives the same result as putting $\beta\,\nu$ in the numerator of the Bayesian formula, $\bar p + (C - \beta\,\nu I)\,C^{-1}(p_i - \bar p)$. Strength 0 is the exact identity, 100 removes all the noise the model predicts, and 70 leaves 30% of the grain amplitude.

The scale differs from the wavelet denoiser's, where 50 already removes the predicted noise. We tried that scale first: from 50 to 100 the picture and the PSNR (peak signal-to-noise ratio) did not change, so half of the range did nothing.

The defaults are luma 85 and chroma 100, which keep 15% of the luminance grain amplitude. The project owner chose 85 from four renderings of an R7 ISO 6400 photo at luma 40, 70, 85 and 100 (chroma 100). The first draft used 70, which keeps the same 30% of grain as the wavelet defaults (35 and 50).

## Parameters

The starting point was the table of the IPOL article. Its noise levels are on a 0 to 255 scale; here the stabilised noise is about 1 for a luminance range of 60 at ISO 12800, which corresponds to its low-noise rows. The article advises 5x5 patches there for single-channel images, and each plane is one. The values were then checked with a prototype on three 288x288 areas (one very textured, one average, one smooth) of each of the four bursts described under [Quality](#quality). The differences are means over the twelve areas, at full strength.

| Parameter | Value | What else was measured |
| --- | --- | --- |
| Patch size | 5x5 in both passes | 3x3 with groups of 30: 0.17 dB lower. 7x7 in the first pass: same quality, slower |
| Grid step | 4 | 2: 0.03 dB higher for about 4 times the work. 3: 0.015 dB higher |
| Window | 35x35 | 45x45: 0.04 dB higher. 25x25: 0.05 dB lower |
| Group size | 60, then 40 | 60 and 60: 0.02 dB lower. 90 and 90: 0.08 dB lower. 120 and 120: 0.14 dB lower |
| Flat threshold | 1.05 | 1.2: 0.05 dB lower |
| Noise factor in the second pass | 1 | 0.8: 0.02 dB lower. 2: 0.04 dB lower |

Around these values the quality barely moves, so there is no camera or ISO to tune for.

Three choices differ from the papers or needed a decision:

- Each plane is filtered on its own in both passes. The papers treat the color channels separately in the first pass and compare patches on all of them in the second. Filtering the four planes jointly, as vectors of 36 values (3x3 patches), scored 0.02 to 0.35 dB lower when used in both passes and within 0.1 dB, on either side, when used in the second only. Separate planes are simpler and let luma and chroma strengths act independently.
- Negative eigenvalues of $C - \nu I$ are not clamped to zero. Clamping needs an eigendecomposition, which is slower than a Cholesky inverse, and lowered the PSNR by 0.08 dB on average.
- The papers skip a reference patch when an earlier group already filtered it. That depends on the order of processing, which would make the result depend on the tiles. The fixed grid is about as fast and avoids that.

## Tiles and memory

Tiles of 256x256 pixels own the reference patches whose corner falls in them. A tile reads the whole planes, writes into its own buffers (its area plus a halo of 17 pixels before and 21 after), and these buffers are then added to the whole image. Nothing is computed twice, and the output does not depend on the tile size; a test compares 64, 100 and 1024 pixels. Today one core runs the tiles in order. Multithreading comes in v0.4.0.

The passes need whole-image planes for the stabilised input, the basic estimate and the final estimate, which explains the higher memory peak.

## Quality

The protocol is the one of the [wavelet page](wavelet-denoiser.md#quality): the first frame of a burst is denoised and compared with the mean of the other frames, on the four raw planes. The 70D moved during its bursts, so only the first 17 frames at ISO 1600 and 14 at ISO 6400 are used. PSNR in dB and SSIM (structural similarity index), whole frame:

| Camera and ISO | Noisy | Wavelet 35/50 (default) | Wavelet 75/90 | NL-Bayes 40/100 | NL-Bayes 70/100 | NL-Bayes 85/100 (default) | NL-Bayes 100/100 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| R7 ISO 3200 | 40.44 / 0.917 | 49.14 / 0.989 | 50.56 / 0.993 | 48.65 / 0.986 | 50.98 / 0.992 | 51.75 / 0.994 | 51.93 / 0.994 |
| R7 ISO 12800 | 34.90 / 0.764 | 43.63 / 0.960 | 45.96 / 0.979 | 43.10 / 0.952 | 45.54 / 0.974 | 46.44 / 0.979 | 46.77 / 0.981 |
| 70D ISO 1600 | 44.88 / 0.967 | 52.37 / 0.994 | 53.30 / 0.996 | 52.18 / 0.994 | 53.88 / 0.996 | 54.39 / 0.996 | 54.51 / 0.997 |
| 70D ISO 6400 | 38.05 / 0.865 | 45.69 / 0.974 | 46.88 / 0.981 | 45.24 / 0.969 | 46.98 / 0.980 | 47.53 / 0.983 | 47.69 / 0.983 |

At the defaults (85/100 against 35/50), NL-Bayes scores 1.8 to 2.8 dB above the wavelet denoiser.

PSNR counts the grain left on purpose as an error, so the score grows with the strength. 75/90 is the best-scoring setting of the wavelet denoiser.

The second table compares developed images with [RawTherapee](wavelet-denoiser.md#quality) noise reduction: RawTherapee 5.11, neutral profile, sRGB, against the developed burst mean, with its "ISO High" noise reduction settings (luminance 50, detail 60, automatic chrominance, median on). Both denoisers run at their defaults.

| Camera and ISO | No noise reduction | RawTherapee noise reduction | Wavelet 35/50 | NL-Bayes 70/100 | NL-Bayes 100/100 |
| --- | --- | --- | --- | --- | --- |
| R7 ISO 3200 | 31.29 / 0.727 | 40.30 / 0.963 | 39.88 / 0.951 | 41.90 / 0.966 | 42.60 / 0.974 |
| R7 ISO 12800 | 25.20 / 0.418 | 33.50 / 0.836 | 33.44 / 0.829 | 35.66 / 0.881 | 36.54 / 0.910 |
| 70D ISO 1600 | 33.82 / 0.850 | 41.01 / 0.975 | 40.96 / 0.968 | 42.60 / 0.976 | 42.99 / 0.980 |
| 70D ISO 6400 | 27.62 / 0.599 | 35.32 / 0.900 | 34.69 / 0.881 | 36.12 / 0.907 | 36.53 / 0.920 |

On a synthetic textured scene, NL-Bayes at its defaults (85/100) scores 43.8 dB against 38.2 dB for the wavelet defaults (41.9 dB at the first-draft 70/100). Tests guard these results: [`crates/bfd-core/tests/nl_bayes.rs`](../../crates/bfd-core/tests/nl_bayes.rs) requires 2.5 dB more than the wavelet denoiser on that scene, and [`crates/bfd-io/tests/quality_dataset.rs`](../../crates/bfd-io/tests/quality_dataset.rs) requires at least 0.5 dB more and a higher SSIM on a 512x512 crop of each burst. The crop keeps the suite fast. The whole-frame table comes from the ignored tests of the same file:

```sh
BFD_DATASET=~/datasets/bf-denoiser \
  cargo test --release -p bfd-io --test quality_dataset -- --ignored --nocapture
```

## Speed

Single thread, whole command from the RAW file to the DNG. NL-Bayes is single-threaded for now; multithreading comes in v0.4.0.

| File | Machine | Wavelet | NL-Bayes |
| --- | --- | --- | --- |
| R7 CR3, 32 MP | Raspberry Pi 5 (one core) | 4.0 s, 589 MB peak | 74.0 s, 812 MB peak |
| R7 CR3, 32 MP | Intel i5-11600K, portable build | 1.35 s, 590 MB peak | 41.0 s, 814 MB peak |
| R7 CR3, 32 MP | Intel Core Ultra 7 155H (laptop), portable build | 1.26 s, 589 MB peak | 32.9 s, 817 MB peak |
| 70D CR2, 20 MP | Raspberry Pi 5 (one core) | 2.7 s, 375 MB peak | 42.1 s, 512 MB peak |
| 70D CR2, 20 MP | Intel i5-11600K, portable build | 0.88 s, 377 MB peak | 23.0 s, 515 MB peak |
| 70D CR2, 20 MP | Intel Core Ultra 7 155H (laptop), portable build | 0.86 s, 376 MB peak | 18.9 s, 513 MB peak |

All machines ran the same files, `024A0273.CR3` (ISO 6400) and `IMG_6827.CR2` (ISO 1600), with the same protocol. The full reports are in [performance/](performance/): [Raspberry Pi 5](performance/2027-01-02-arm64-raspberry-pi-5.md), and the x86 ones: [i5-11600K](performance/2027-01-02-x86-i5-11600K.md) and [Core Ultra 7 155H](performance/2027-01-02-x86-ultra7-155H.md) (the laptop throttled during the runs, so its numbers are slightly pessimistic).

The `nl_bayes_2mp` benchmark takes 3.9 s on the Pi and 2.15 s on the i5 on a sixteenth of a synthetic 32 MP image. Real photos take longer because fewer groups pass the flat test, which skips the matrix work. The time does not depend on the strengths.

Most of the time goes to the group covariances, the filtering of the patches and the distance search. The code is plain Rust that the compiler vectorises. It uses fused multiply-add where the target has the instruction: always on 64-bit ARM, and on x86-64 only when built for a CPU that has it (`RUSTFLAGS="-C target-cpu=native"`).

Two open findings from the x86 reports, tracked for v0.4.1:

- `-C target-cpu=native` helps or hurts depending on the CPU. On the Core Ultra 7 155H (AVX2 and FMA, no AVX-512) NL-Bayes gets 23 % faster (25.4 s against 32.9 s on the R7 file). On the i5-11600K, whose `native` target enables AVX-512, it gets about 2.7 times slower (112 s against 41 s). Both native builds produce the same output, so they do the same arithmetic: the slowdown comes from the AVX-512 code or clock, not from extra work. The wavelet denoiser gets 12 to 14 % faster on both.
- NL-Bayes output differs between the portable and native builds (the wavelet output is identical). Fused multiply-add rounds differently, so the result depends on the CPU features the binary was built for. For a given build it is reproducible: both PCs, with different compiler versions, gave the same output for the same build, and the Raspberry Pi (which always has FMA) gives the same NL-Bayes output as the x86 native builds.

## Known weak points

These come from 100% crops of the bursts and from synthetic stars.

- Print much fainter than the noise turns into streaks. On the red book cover at 70D ISO 6400, the columns of text stay visible but the letters inside them merge, and their contrast is lower than in the burst mean. The detail left there correlates with the burst mean as well as RawTherapee's does (0.49 for both, 0.39 for the wavelets).
- A fine dot mesh on a black box at R7 ISO 12800 becomes horizontal lines.
- At 100, smooth areas look like plastic and the streaks show more. The grain left by lower strengths hides them.
- Stars barely above the noise fade more than with the wavelets, because their patches have no lookalikes. On a synthetic sky at the first-draft strengths (70/100), a star 4 times as high as the noise kept 63% of its height against 75% with the wavelets, and at 7 times the noise 88% against 85%. On the star field of the test suite, at the current defaults (85/100 against 35/50), both keep 85% of the mean peak height on average; the test requires at least 75%.
- It is slow: a folder of 100 photos takes two hours on a Raspberry Pi 5.

## References

- M. Lebrun, A. Buades, J.-M. Morel, "A Nonlocal Bayesian Image Denoising Algorithm", SIAM Journal on Imaging Sciences 6(3), 1665-1688, 2013. https://doi.org/10.1137/120874989
- M. Lebrun, A. Buades, J.-M. Morel, "Implementation of the Non-Local Bayes (NL-Bayes) Image Denoising Algorithm", Image Processing On Line 3, 1-42, 2013. https://doi.org/10.5201/ipol.2013.16
- The Anscombe papers: see [noise model references](noise-model.md#references).
