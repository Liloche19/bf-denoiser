<!-- Measured by Hermes on the Raspberry Pi itself, 2027-01-02, commit c162288 (same code as f3aefc3, docs only). Same protocol as the x86 reports, timed by a small Python runner (wall clock around each process, os.wait4 resource usage) instead of hyperfine. -->

# bf-denoiser performance report: Raspberry Pi 5 (Cortex-A76)

- Date: 2027-01-02
- Commit: c162288 (feat/nl-bayes)
- OS: Debian GNU/Linux 13 (trixie), kernel 6.18.65+rpt-rpi-2712
- CPU: Broadcom BCM2712, 4 × Cortex-A76, 4 threads, 1.5-2.4 GHz (`lscpu`)
- Machine: Raspberry Pi 5 Model B Rev 1.0
- RAM: 7.9Gi (as reported by `free -h`)
- Rust: rustc 1.101.0 (4fe83d837 2026-12-22)
- Power settings: not changed (governor `ondemand`)
- Test files: R7 024A0273.CR3 (6960×4640), 70D IMG_6827.CR2 (5472×3648)

## End-to-end (`bfd denoise`, single thread)

| File | Algorithm | Build | Median (s) | Min (s) | Max (s) | Runs | Peak memory (MB) |
|---|---|---|---|---|---|---|---|
| R7 CR3 | wavelet | portable | 3.996 | 3.964 | 4.039 | 5 | 589 |
| R7 CR3 | wavelet | native | 4.041 | 4.039 | 4.403 | 5 | 589 |
| R7 CR3 | nlbayes | portable | 74.027 | 74.003 | 74.169 | 3 | 812 |
| R7 CR3 | nlbayes | native | 74.817 | 74.803 | 74.971 | 3 | 812 |
| 70D CR2 | wavelet | portable | 2.652 | 2.616 | 2.715 | 5 | 375 |
| 70D CR2 | wavelet | native | 2.657 | 2.641 | 2.667 | 5 | 375 |
| 70D CR2 | nlbayes | portable | 42.142 | 42.101 | 42.189 | 3 | 512 |
| 70D CR2 | nlbayes | native | 42.635 | 42.632 | 42.725 | 3 | 512 |

## Utilities (R7 CR3, portable)

| Command | Time (s) |
|---|---|
| convert | 1.334 |
| noise | 1.014 |

## Micro-benchmarks (criterion, portable)

| Benchmark | Time (middle estimate) |
|---|---|
| denoise/wavelet_32mp | 2.3872 s |
| denoise/nl_bayes_2mp | 3.9316 s |
| noise/estimate_noise | 116.13 ms |
| split_merge/split | 66.504 ms |
| split_merge/merge | 150.83 ms |
| quality/psnr | 10.972 ms |
| quality/ssim | 105.60 ms |
| decode | 755.39 ms |
| write_dng | 467.14 ms |

## Determinism

- R7 CR3, wavelet: identical (`8435903ad215`)
- R7 CR3, nlbayes: identical (`ec7d4198226e`)
- 70D CR2, wavelet: identical (`66e4c46e864a`)
- 70D CR2, nlbayes: identical (`f80ec7edd1ac`)

The NL-Bayes hashes (`ec7d4198226e` for the R7 file, `f80ec7edd1ac` for the 70D file) are the same as the x86 **native** builds on the i5-11600K and the Core Ultra 7 155H: 64-bit ARM always has fused multiply-add, so both Pi builds take the FMA path.

## Notes

- CPU usage (CPU time / wall time, mean over the timed runs; 1.00 = one core): R7 CR3 wavelet portable 1.33; R7 CR3 wavelet native 1.32; R7 CR3 nlbayes portable 1.02; R7 CR3 nlbayes native 1.02; 70D CR2 wavelet portable 1.14; 70D CR2 wavelet native 1.14; 70D CR2 nlbayes portable 1.01; 70D CR2 nlbayes native 1.01. Values above 1.00 come from the RAW decoder and the DNG writer, which use more than one thread; the denoisers run on one core.
- `native` resolves to `cortex-a76`. It changes nothing measurable here (within 1-2 %): the portable aarch64 build already has NEON and FMA.
- Thermal: `vcgencmd get_throttled` was `0x0` at the start and at the end; SoC temperature 45.2 °C at the start, 51.8 °C at the end, 45-49 °C between denoise series.
- Output DNGs were written to `/dev/shm` (RAM), so the timings do not include SD/SSD writes. Photos were read from the NVMe SSD.
- The `io` bench used the real dataset (`rafales/iso100`), unlike the x86 reports.
- `nl_bayes_2mp` runs on an 870×580-per-plane crop (about 2 MP), not on a full photo.
- Release builds took 176 s (portable) and 174 s (native).
- Hermes was running (idle, waiting for this job) during the measurements.

## Raw data

<details><summary>Machine-readable results</summary>

```json
{
 "date": "2027-01-02",
 "commit": "c162288",
 "cpu": "Cortex-A76 (BCM2712)",
 "cores": 4,
 "threads": 4,
 "ram_gb": 7.9,
 "os": "Debian GNU/Linux 13 (trixie), kernel 6.18.65+rpt-rpi-2712",
 "rustc": "rustc 1.101.0 (4fe83d837 2026-12-22)",
 "end_to_end": [
  {
   "file": "r7_cr3",
   "algo": "wavelet",
   "build": "portable",
   "median_s": 3.996,
   "min_s": 3.964,
   "max_s": 4.039,
   "runs": 5,
   "peak_mb": 589
  },
  {
   "file": "r7_cr3",
   "algo": "wavelet",
   "build": "native",
   "median_s": 4.041,
   "min_s": 4.039,
   "max_s": 4.403,
   "runs": 5,
   "peak_mb": 589
  },
  {
   "file": "r7_cr3",
   "algo": "nlbayes",
   "build": "portable",
   "median_s": 74.027,
   "min_s": 74.003,
   "max_s": 74.169,
   "runs": 3,
   "peak_mb": 812
  },
  {
   "file": "r7_cr3",
   "algo": "nlbayes",
   "build": "native",
   "median_s": 74.817,
   "min_s": 74.803,
   "max_s": 74.971,
   "runs": 3,
   "peak_mb": 812
  },
  {
   "file": "70d_cr2",
   "algo": "wavelet",
   "build": "portable",
   "median_s": 2.652,
   "min_s": 2.616,
   "max_s": 2.715,
   "runs": 5,
   "peak_mb": 375
  },
  {
   "file": "70d_cr2",
   "algo": "wavelet",
   "build": "native",
   "median_s": 2.657,
   "min_s": 2.641,
   "max_s": 2.667,
   "runs": 5,
   "peak_mb": 375
  },
  {
   "file": "70d_cr2",
   "algo": "nlbayes",
   "build": "portable",
   "median_s": 42.142,
   "min_s": 42.101,
   "max_s": 42.189,
   "runs": 3,
   "peak_mb": 512
  },
  {
   "file": "70d_cr2",
   "algo": "nlbayes",
   "build": "native",
   "median_s": 42.635,
   "min_s": 42.632,
   "max_s": 42.725,
   "runs": 3,
   "peak_mb": 512
  }
 ],
 "utilities": {
  "convert_s": 1.334,
  "noise_s": 1.014
 },
 "criterion": {
  "denoise/wavelet_32mp": "2.3872 s",
  "denoise/nl_bayes_2mp": "3.9316 s",
  "noise/estimate_noise": "116.13 ms",
  "split_merge/split": "66.504 ms",
  "split_merge/merge": "150.83 ms",
  "quality/psnr": "10.972 ms",
  "quality/ssim": "105.60 ms",
  "decode": "755.39 ms",
  "write_dng": "467.14 ms"
 },
 "deterministic": {
  "r7_cr3_wavelet": true,
  "r7_cr3_nlbayes": true,
  "70d_cr2_wavelet": true,
  "70d_cr2_nlbayes": true
 }
}
```

</details>
