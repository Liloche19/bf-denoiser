# Noise model

This page describes how bf-denoiser models sensor noise, estimates it from one photo and the masked sensor border, and makes it uniform with the generalized Anscombe transform. The model is in [`crates/bfd-core/src/model.rs`](../../crates/bfd-core/src/model.rs), the estimator in [`crates/bfd-core/src/estimate.rs`](../../crates/bfd-core/src/estimate.rs), the transform in [`crates/bfd-core/src/anscombe.rs`](../../crates/bfd-core/src/anscombe.rs), and synthetic test noise in [`crates/bfd-core/src/noise.rs`](../../crates/bfd-core/src/noise.rs).

Each plane is a channel of the color filter array (CFA): R, G1, G2 and B. Samples are normalised with 0 at the channel's black level and 1 at white; the black level is the ADU (analog-to-digital unit) value with no light. Estimation runs on these planes and converts to ADU for reporting.

## Two kinds of noise

Light arrives as photons at random times, so even a constant exposure has shot noise. Photon counts follow a Poisson distribution, whose variance equals its mean, so shot noise variance grows with signal. The electronics add read noise, a Gaussian fluctuation with constant standard deviation, visible in a bias frame, a dark exposure with the lens cap on.

In normalised units, for a sample $z$ with expected signal $x$, the noise variance is

```math
\mathrm{Var}(z) = g\,x + \sigma_r^2
```

where $g$ is the shot-noise gain and $\sigma_r$ the read noise standard deviation. Each CFA channel has its own pair $(g, \sigma_r)$, since the channels can differ in gain, read noise and black level. `ChannelNoise` stores gain and read variance; `NoiseModel` holds one per channel. `to_adu` multiplies $g$ and $\sigma_r$ by the channel range $w - b_c$, where $b_c$ is that channel's black level and $w$ the white level, giving gain in ADU per ADU and read noise in ADU.

## Estimating from one photo

`estimate_noise` is inspired by the single-image method of Foi et al. (2008). It estimates each channel independently from the photo planes and, optionally, the masked border planes.

Each plane is covered by non-overlapping 2x2 Haar cells. For a cell with pixels

```text
a b
c d
```

the transform gives

```math
hh = \frac{a - b - c + d}{2}, \quad hl = \frac{a + b - c - d}{2}, \quad lh = \frac{a - b + c - d}{2}, \quad \mathrm{mean} = \frac{a + b + c + d}{4}.
```

Because the transform is orthonormal, each detail has exactly the variance of one pixel's noise; $hh$ also cancels row and column offsets and linear gradients.

Cells form 16x16-pixel blocks of 64 cells from the top-left; incomplete blocks at the right and bottom are dropped. A block is discarded if any pixel is at or above 98% of white. For each kept block the estimator accumulates the mean signal and detail energy: the sum of $hh^2$ plus the centered sums of $hl^2$ and $lh^2$. Centering removes smooth gradients the way $hh$ does; it computes $\sum (hl - \bar{hl})^2 = \sum hl^2 - (\sum hl)^2 / 64$, and likewise for $lh$. The energy has $64 + 63 + 63 = 190$ degrees of freedom and estimates variance without bias even for Poisson-skewed low-signal blocks.

Kept blocks are sorted by mean signal and split into $K = \min(16, \lfloor n / 50 \rfloor)$ groups of consecutive blocks with sizes as equal as possible, where $n$ is the block count. Each group gives one level: mean signal $m$ and variance $v$, the mean block energy divided by 190. The fit is a weighted least-squares line $v = g m + \sigma_r^2$ with weights $1 / v^2$, solved from 2x2 normal equations. Fewer than 150 blocks is an error; a level with non-positive or non-finite variance is skipped.

The fit runs three passes. The first uses every kept block. The second and third keep blocks whose variance is below 1.3 times the previous model's $g m + \sigma_r^2$, floored at the previous pass's smallest positive level variance, rejecting edges and texture. A pass with fewer than three usable levels keeps the previous fit. The fitted gain and intercept are clamped at least zero; a negative intercept, which happens when the darkest smooth areas are far above black and no dark border is given, becomes zero. If both are zero, the channel has no measurable noise and estimation returns an error.

The estimator averages block energies rather than taking a median of absolute coefficients (MAD), which was biased low at low signal; robustness comes from rejecting blocks whose energy exceeds the model.

## Read noise from the masked border

On Canon CR2 and CR3 files, the masked optical-black columns left of the active area give a dark reference. `dark_read_variance` averages $hh^2$ over every complete 2x2 cell of the border plane, then recomputes it keeping only cells with $|hh|$ within 5 standard deviations of that first mean, so hot pixels do not bias it. The border needs at least 256 cells. The gain is then fitted from the image levels with read variance fixed:

```math
g = \frac{\sum_i w_i (v_i - \sigma_r^2) m_i}{\sum_i w_i m_i^2}, \qquad w_i = \frac{1}{v_i^2}
```

where $m_i$ and $v_i$ are the level means and variances.

This matters on bright, low-ISO photos, where nothing is dark enough to see read noise. On the ISO 100 test scene no area is darker than 70 ADU above black, where shot noise swamps a read noise of about 2 ADU, and an image-only fit gave 0 for R and B. Files without a masked border, including DNG input, fit both parameters from the image. `NoiseEstimate::read_noise_source` records the path used.

## How good it is

These tables compare the single-photo estimate with references on R7 files, per channel R, G1, G2 and B, in ADU above black, from [PR #5](https://github.com/Liloche19/bf-denoiser/pull/5). The read noise reference is the standard deviation of the difference of two bias frames divided by $\sqrt{2}$; the gain reference comes from burst frame pairs, regressing difference variance against signal. ISO 100, 200 and 6400 have no bias series, so their read noise reference is the masked border read with LibRaw, which checks our reading rather than being independent. The ISO 200 and 6400 gains are twice the ISO 100 and 3200 gains.

Read noise:

| ISO | Source frame | R estimate / reference | G1 estimate / reference | G2 estimate / reference | B estimate / reference |
| --- | --- | --- | --- | --- | --- |
| 100 | burst frame | 2.23 / 2.35 | 1.84 / 2.05 | 1.84 / 2.04 | 2.21 / 2.34 |
| 200 | under-exposed | 4.05 / 4.20 | 3.43 / 3.66 | 3.40 / 3.64 | 3.98 / 4.14 |
| 800 | under-exposed | 8.48 / 8.41 | 7.42 / 7.39 | 7.19 / 7.33 | 8.14 / 8.27 |
| 3200 | burst frame | 25.2 / 23.8 | 22.3 / 21.2 | 21.2 / 21.1 | 23.7 / 23.3 |
| 6400 | under-exposed | 43.3 / 44.0 | 38.8 / 39.7 | 36.5 / 37.2 | 40.0 / 41.2 |
| 12800 | burst frame | 82.8 / 78.3 | 75.4 / 70.9 | 71.7 / 70.8 | 78.2 / 77.2 |

Gain:

| ISO | Source frame | R estimate / reference | G1 estimate / reference | G2 estimate / reference | B estimate / reference |
| --- | --- | --- | --- | --- | --- |
| 100 | burst frame | 0.83 / 0.59 | 0.81 / 0.55 | 0.81 / 0.55 | 0.77 / 0.60 |
| 200 | under-exposed | 1.22 / 1.19 | 1.14 / 1.10 | 1.14 / 1.10 | 1.22 / 1.20 |
| 800 | under-exposed | 4.78 / 4.68 | 4.34 / 4.21 | 4.35 / 4.20 | 4.77 / 4.69 |
| 3200 | burst frame | 19.0 / 17.0 | 17.7 / 17.1 | 17.7 / 17.0 | 18.8 / 16.9 |
| 6400 | under-exposed | 35.9 / 34.1 | 33.5 / 34.2 | 33.5 / 34.0 | 36.4 / 33.8 |
| 12800 | burst frame | 51.5 / 44.6 | 65.9 / 62.8 | 65.9 / 62.6 | 50.6 / 45.4 |

The ISO 100 gain is 1.3 to 1.5 times too high: pixels do not all respond equally, and leftover texture adds energy. Everything else is within 0.9 to 1.16 of the reference.

The 70D has a bias series at each ISO of its bursts, so both references are independent of the photo. The values are printed by the dataset test, which also takes the read noise from the masked border:

| ISO | Value | R estimate / reference | G1 estimate / reference | G2 estimate / reference | B estimate / reference |
| --- | --- | --- | --- | --- | --- |
| 100 | read noise | 6.5 / 6.5 | 6.5 / 6.5 | 6.5 / 6.5 | 6.4 / 6.4 |
| 100 | gain | 0.54 / 0.42 | 0.55 / 0.43 | 0.55 / 0.43 | 0.48 / 0.42 |
| 1600 | read noise | 17.5 / 18.3 | 17.4 / 18.3 | 17.4 / 18.2 | 17.5 / 17.9 |
| 1600 | gain | 7.00 / 6.64 | 7.02 / 6.83 | 7.02 / 6.77 | 6.85 / 6.63 |
| 6400 | read noise | 47.9 / 49.8 | 48.8 / 51.1 | 48.4 / 51.7 | 48.9 / 49.5 |
| 6400 | gain | 26.6 / 22.8 | 27.3 / 25.8 | 27.5 / 25.8 | 25.9 / 21.9 |

[`noise_dataset.rs`](../../crates/bfd-io/tests/noise_dataset.rs) fails if an estimate is more than 3 times above or below its reference, or if the 70D read noise is more than 25% off. On synthetic images with known noise, the estimate is within 0.5% for gain and 3 to 7% for read noise ([PR #5](https://github.com/Liloche19/bf-denoiser/pull/5)).

`bfd noise photo.CR3` prints the model per channel, the signal range, the number of levels and the read noise source. Estimation alone takes 106 ms on a 32 MP mosaic; the command takes 0.82 s end to end on a Raspberry Pi 5 ([PR #5](https://github.com/Liloche19/bf-denoiser/pull/5)).

## Variance stabilisation

Because noise variance depends on signal, one threshold would over-smooth shadows or under-smooth highlights. `ChannelNoise::stabilise` applies the generalized Anscombe transform,

```math
D = \frac{2}{g}\sqrt{\max\left(g z + \frac{3}{8} g^2 + \sigma_r^2,\ 0\right)}
```

where $D$ is the stabilised value, $z$ the noisy sample, $g$ the gain and $\sigma_r$ the read noise. After it the noise has standard deviation about 1 at every brightness, so one threshold works for the whole photo. At $g = 0$ the transform is $D = z / \sigma_r$. `stabilise_plane` applies it to a plane; the measured variance is 1 ± 0.03 from 10 photons up.

## The inverse

Simply inverting the square root is biased, because by Jensen's inequality the mean of a square root is below the square root of the mean. Mäkitalo and Foi give a closed-form approximation of the exact unbiased inverse:

```math
\hat{x} = g\left(\frac{D^2}{4} + \frac{1}{4}\sqrt{\frac{3}{2}}\,D^{-1} - \frac{11}{8}D^{-2} + \frac{5}{8}\sqrt{\frac{3}{2}}\,D^{-3} - \frac{1}{8} - \frac{\sigma_r^2}{g^2}\right)
```

where $\hat{x}$ is the estimated signal. The result is clamped at 0; values $D \le 2\sqrt{3/8}$ map to 0 because the negative powers diverge near zero, and the Gaussian limit ($g = 0$) is $\hat{x} = D \sigma_r$. On exact expectations the error stays within 0.035 photon of the true mean from 1 photon up and within 0.02 from 5 photons up.

`ChannelNoise::unstabilise` is public API, but the wavelet denoiser does not use it because the inverse assumes all noise is gone while the denoiser can leave grain on purpose. The denoiser uses its own correction; see [the inverse section of the wavelet denoiser page](wavelet-denoiser.md#the-inverse).

## References

- A. Foi, M. Trimeche, V. Katkovnik, K. Egiazarian, "Practical Poissonian-Gaussian noise modeling and fitting for single-image raw-data", IEEE Transactions on Image Processing 17(10), 1737-1754, 2008. https://doi.org/10.1109/TIP.2008.2001399
- M. Mäkitalo, A. Foi, "A closed-form approximation of the exact unbiased inverse of the Anscombe variance-stabilizing transformation", IEEE Transactions on Image Processing 20(9), 2697-2698, 2011. https://doi.org/10.1109/TIP.2011.2121085
- M. Mäkitalo, A. Foi, "Optimal inversion of the generalized Anscombe transformation for Poisson-Gaussian noise", IEEE Transactions on Image Processing 22(1), 91-103, 2013. https://doi.org/10.1109/TIP.2012.2202675
