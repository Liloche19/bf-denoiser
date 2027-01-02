# Wavelet denoiser

This page describes the à trous wavelet denoiser behind `Wavelet`, the default algorithm of `bfd denoise`. The slower alternative is [NL-Bayes](nl-bayes.md). The code is in [`crates/bfd-core/src/wavelet.rs`](../../crates/bfd-core/src/wavelet.rs), with channel balancing, the Hadamard transform and the locally unbiased inverse shared in [`crates/bfd-core/src/domain.rs`](../../crates/bfd-core/src/domain.rs), strengths in [`crates/bfd-core/src/strength.rs`](../../crates/bfd-core/src/strength.rs), variance stabilisation in [`crates/bfd-core/src/anscombe.rs`](../../crates/bfd-core/src/anscombe.rs) and noise inputs from [`crates/bfd-core/src/model.rs`](../../crates/bfd-core/src/model.rs). It takes the four normalised Bayer channel planes R, G1, G2 and B of the color filter array (CFA), 0 at black and 1 at white, and returns four denoised planes.

## Overview

The balance weights of step 1 are computed once, on the whole image. The other steps run tile by tile:

1. Compute balance weights from unclipped channel means and the noise model.
2. Stabilise with the generalized Anscombe transform and apply the weights.
3. Apply an orthonormal Hadamard transform to split luminance from color.
4. Decompose each plane into five à trous scales.
5. Shrink each detail coefficient from neighborhood energy and scale noise.
6. Reconstruct from shrunk details and the final smooth version.
7. Apply the inverse Hadamard transform.
8. Apply the locally unbiased inverse, keep clipped samples, clamp to 0..1.

Strength 0 skips steps 4 to 6 for that plane; both 0 return the input unchanged.

## Balancing the channels

A neutral gray in a raw file has R and B below G, because the sensor responds most to green and no white balance has been applied yet. Without balancing, a thin neutral line has energy in the color planes, color shrinkage removes it and the line turns pink.

`Weights::from_planes` takes the mean of unclipped samples (below 99.9% of white) divided by gain as $m_c$, or the square of the mean divided by the read noise when the gain is zero. Let $\bar m_G$ be the average of $m_{G1}$ and $m_{G2}$. Green weights are 1; red and blue weights are

```math
w_c = \sqrt{\frac{\bar m_G}{m_c}}, \qquad c \in \{R, B\},
```

clamped to $[1/3, 3]$. If a channel has no unclipped sample or a non-positive mean, all weights are 1. After the orthonormal transform, white noise with weights $w_R, 1, 1, w_B$ has variance

```math
\nu = \frac{w_R^2 + 2 + w_B^2}{4}
```

in every transformed plane.

## Luminance and color

The Hadamard transform mixes the balanced channels into luminance and three color planes:

```math
L = \frac{R + G_1 + G_2 + B}{2}, \quad C_1 = \frac{R + G_1 - G_2 - B}{2},
```

```math
C_2 = \frac{R - G_1 + G_2 - B}{2}, \quad C_3 = \frac{R - G_1 - G_2 + B}{2}.
```

The transform is orthonormal, so white noise keeps its variance, and is its own inverse. $L$ gets `--luma`; $C_1$, $C_2$ and $C_3$ get `--chroma`. The eye forgives lost color detail more than lost luminance detail, hence separate strengths.

## À trous wavelets

"À trous" means "with holes". Following Starck, Fadili and Murtagh (2007), smooth with the B3-spline kernel $[1, 4, 6, 4, 1] / 16$ in both directions with gaps of $2^j$ pixels at scale $j = 0..4$, and take detail $d_j = c_j - c_{j+1}$ at five scales. The plane is the sum of the details plus the last smooth version, so removing nothing returns the plane.

There is no decimation, so every scale has the plane's size and there are no blocking or shift artifacts. For unit white noise, independent Gaussian noise with standard deviation 1, the five scales have standard deviations 0.8908, 0.2007, 0.0856, 0.0413 and 0.0205 (`SIGMA` in [`crates/bfd-core/src/wavelet.rs`](../../crates/bfd-core/src/wavelet.rs); a test measures each).

## Shrinking by neighborhood

Each detail coefficient $d$ at scale $j$ becomes

```math
d' = d \cdot \max\left(0,\ 1 - \frac{\lambda\,\nu\,\sigma_j^2}{\bar e}\right)
```

where $d'$ is the shrunk coefficient, $\lambda$ the strength factor, $\nu$ the noise variance after Hadamard, $\sigma_j$ the standard deviation that unit white noise has at scale $j$, and $\bar e$ the mean of $d^2$ in a window around it: 5x5 on the finest scale, 7x7 on others. Where local energy is about noise alone, $\nu \sigma_j^2$, the coefficient shrinks; near an edge, star or texture energy is much higher and the detail stays. The idea comes from Chen, Bui and Krzyzak (2005). The code multiplies the threshold by window area, which gives the same quotient.

## Strengths

A percentage $s$ maps to $\lambda = 2s / 100$. At $\lambda \le 1$ (up to 50), pure-noise areas keep about $1 - \lambda$ of their noise amplitude, the natural grain. Defaults are luma 35 ($\lambda = 0.7$) and chroma 50 ($\lambda = 1.0$). The first draft used luma 50 and chroma 75; the project owner compared four rendered strengths on real R7 photos and chose 35 and 50 to keep a little natural grain. Strength 0 leaves that part untouched; `Strength` rejects values above 100.

## The inverse

The closed-form inverse from the noise model assumes all noise is gone, while partial strengths leave grain. The locally unbiased inverse adds the removed variance back:

```math
\hat{x} = \frac{g}{4}\left(\max(\hat D, 0)^2 + v\right) - \frac{3}{8}g - \frac{\sigma_r^2}{g}
```

where $\hat{x}$ is the output signal, $\hat D$ the reconstructed stabilised sample, $g$ gain, $\sigma_r$ read noise, and $v$ the mean of $(D - \hat D)^2$ in a 7x7 window with $D$ the stabilised input, so $v$ is the variance really removed. The identity

```math
\frac{g}{4} E[D^2] = E[z] + \frac{3}{8}g + \frac{\sigma_r^2}{g}
```

with expectation $E$ and noisy normalised sample $z$ gives the correction. With all noise removed $v \approx 1$ and this is the usual unbiased inverse; with nothing removed $v = 0$ and it is the exact algebraic inverse. Any strength keeps brightness (tested with bias below 0.1 gain); output is clamped to 0..1. The implementation folds the balance weight into the stabilisation and inverse scales. For $g = 0$, the inverse is $\hat{x} = \hat D \sigma_r$.

## Clipped pixels

Samples at or above 99.9% of white pass through unchanged, including the R7 blue channel that saturates a few codes below the greens (see [white level](file-handling.md#white-level)). The noise model does not hold at saturation.

## Tiles

Tiles have a 256x256 core and a 68 pixel margin: 62 for the five smoothings, whose reach is $2 \cdot (1 + 2 + 4 + 8 + 16)$, plus 3 for the energy window and 3 for the variance window. Edges mirror without repeating the edge sample. The output does not depend on tile size; a test compares 64, 100 and 1024 pixels. Tiles prepare for threads and a GPU; today one core loops.

## What else we tried

Before the Rust version, a prototype compared several options against the mean of a burst:

- One soft threshold per scale scored lower PSNR.
- BayesShrink, one threshold per scale and plane from estimated signal variance, also scored lower PSNR.
- A 7x7 window on the finest scale gave the same PSNR but dimmed faint stars more.
- A 3x3 window kept faint stars better with less PSNR.
- Classic color differences (R - B, G - (R + B) / 2, G1 - G2) instead of Hadamard gave about the same quality with a more complicated transform.
- The closed-form unbiased inverse brightened the image a little when grain was left on purpose and changed a flat noiseless image.

## Quality

PSNR, peak signal-to-noise ratio, is ten times the base-10 logarithm of squared peak over mean squared error in decibels; it is infinite for identical planes. SSIM, structural similarity index, compares local means, variances and covariance over 8x8 windows and is 1 for identical planes. Both are in [`quality.rs`](../../crates/bfd-core/src/quality.rs).

The first table uses defaults luma 35 and chroma 50 and averages PSNR and SSIM over the four raw planes. The reference is the burst mean: the first frame is denoised and compared with the mean of the other frames. The 70D moved during its bursts, so only the first 17 frames at ISO 1600 and 14 at ISO 6400 are used. Numbers come from [PR #9](https://github.com/Liloche19/bf-denoiser/pull/9).

| Camera and ISO | Noisy PSNR / SSIM | Denoised PSNR / SSIM |
| --- | --- | --- |
| R7 ISO 3200 | 40.44 dB / 0.917 | 49.14 dB / 0.989 |
| R7 ISO 12800 | 34.90 dB / 0.764 | 43.63 dB / 0.960 |
| 70D ISO 1600 | 44.88 dB / 0.967 | 52.37 dB / 0.994 |
| 70D ISO 6400 | 38.05 dB / 0.865 | 45.69 dB / 0.974 |

Stronger settings score higher. The same test also runs other strengths:

| Camera and ISO | luma 25, chroma 50 | luma 35, chroma 50 (default) | luma 75, chroma 90 | luma 100, chroma 100 |
| --- | --- | --- | --- | --- |
| R7 ISO 3200 | 48.24 dB / 0.986 | 49.14 dB / 0.989 | 50.56 dB / 0.993 | 50.36 dB / 0.993 |
| R7 ISO 12800 | 42.64 dB / 0.949 | 43.63 dB / 0.960 | 45.96 dB / 0.979 | 45.94 dB / 0.979 |
| 70D ISO 1600 | 51.71 dB / 0.993 | 52.37 dB / 0.994 | 53.30 dB / 0.996 | 53.12 dB / 0.996 |
| 70D ISO 6400 | 44.97 dB / 0.969 | 45.69 dB / 0.974 | 46.88 dB / 0.981 | 46.77 dB / 0.981 |

PSNR counts the remaining grain as an error, so the defaults give up part of the score to keep it.

The RawTherapee comparison was measured with the first-draft strengths, luma 50 and chroma 75. Images were developed in RawTherapee 5.11 with the neutral profile in sRGB against the developed burst mean; RawTherapee noise reduction used its "ISO High" settings: luminance 50, detail 60, automatic chrominance and median on.

| Camera and ISO | No noise reduction | RawTherapee noise reduction | bf-denoiser |
| --- | --- | --- | --- |
| R7 ISO 3200 | 31.29 dB / 0.727 | 40.30 dB / 0.963 | 41.09 dB / 0.967 |
| R7 ISO 12800 | 25.20 dB / 0.418 | 33.50 dB / 0.836 | 35.39 dB / 0.889 |
| 70D ISO 1600 | 33.82 dB / 0.850 | 41.01 dB / 0.975 | 41.68 dB / 0.975 |
| 70D ISO 6400 | 27.62 dB / 0.599 | 35.32 dB / 0.900 | 35.70 dB / 0.908 |

Tests guard these results: [`crates/bfd-io/tests/quality_dataset.rs`](../../crates/bfd-io/tests/quality_dataset.rs) requires at least 6 dB PSNR gain at defaults; [`crates/bfd-core/tests/denoise.rs`](../../crates/bfd-core/tests/denoise.rs) requires at least 8 dB and SSIM 0.90, faint stars keeping at least 65% of their height, and R and G responding within 2% on thin neutral lines.

## Speed

On one core of a Raspberry Pi 5, the denoiser takes 2.41 s on a 32 MP mosaic. The whole command takes 4.0 s with a 560 MB peak on an R7 CR3 and 2.8 s on a 70D CR2 ([PR #9](https://github.com/Liloche19/bf-denoiser/pull/9)). Tile size 256 came from benchmarks.

## Known weak points

Seen on crops during the comparison with RawTherapee ([PR #9](https://github.com/Liloche19/bf-denoiser/pull/9)):

- RawTherapee keeps a little more of the faintest texture, such as fine print on a red cover at 70D ISO 6400.
- Thin colored lines lose some color.
- A few isolated dark dots remain in deep shadows at the default strength.

## References

- J.-L. Starck, J. Fadili, F. Murtagh, "The undecimated wavelet decomposition and its reconstruction", IEEE Transactions on Image Processing 16(2), 297-309, 2007. https://doi.org/10.1109/TIP.2006.887733
- G. Y. Chen, T. D. Bui, A. Krzyzak, "Image denoising with neighbour dependency and customized wavelet and threshold", Pattern Recognition 38(1), 115-124, 2005.
- The two Mäkitalo and Foi papers: see [noise model references](noise-model.md#references).
