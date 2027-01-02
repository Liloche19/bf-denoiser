# Graph Report - bf-denoiser  (2027-01-02)

## Corpus Check
- 81 files · ~71,623 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 8 file(s) not represented in the graph (top: (none) 4, .toml 4)

## Summary
- 1203 nodes · 2988 edges · 57 communities (51 shown, 6 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 206 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `60828aa9`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- ci.yml
- decode
- dng.rs
- AGENTS.md
- MosaicFormat
- dng_synthetic.rs
- convert.rs
- estimate.rs
- steps
- Changelog
- extends
- Mosaic
- decode.rs
- bfd-io
- Plane
- wavelet.rs
- src/nl_bayes.rs
- domain.rs
- OutputBits
- Error
- bfd-cli/tests/denoise.rs
- Planes
- jobs.rs
- white.rs
- anscombe.rs
- Strength
- bfd-core/README.md
- bfd-io/README.md
- Wavelet denoiser
- quality_dataset.rs
- NL-Bayes denoiser
- File handling
- Noise model
- bfd-core/tests/bin.rs
- decode
- pipeline.md
- Roadmap
- linear.rs
- Pipeline
- main.rs
- NoiseModel
- bfd-cli/tests/bin.rs
- src/noise.rs
- Mosaic
- f64_to_f32
- compare_libraw.py
- Binning
- nl-bayes.md
- path
- User guide
- Metadata
- format_strategy
- bf-denoiser performance report: Raspberry Pi 5 (Cortex-A76)
- bf-denoiser performance report: Intel(R) Core(TM) Ultra 7 155H
- benches/denoise.rs

## God Nodes (most connected - your core abstractions)
1. `Planes` - 77 edges
2. `Plane` - 50 edges
3. `Mosaic` - 49 edges
4. `decode()` - 47 edges
5. `MosaicFormat` - 44 edges
6. `MosaicError` - 42 edges
7. `Channel` - 40 edges
8. `CfaPattern` - 33 edges
9. `write_dng()` - 31 edges
10. `f64_to_f32()` - 31 edges

## Surprising Connections (you probably didn't know these)
- `main()` --calls--> `bin()`  [INFERRED]
  crates/bfd-core/benches/bin.rs → crates/bfd-core/src/bin.rs
- `missing_file_is_a_decode_error_naming_the_path()` --calls--> `decode()`  [INFERRED]
  crates/bfd-io/tests/decode_errors.rs → crates/bfd-io/src/decode.rs
- `text_file_is_an_error_without_panicking()` --calls--> `decode()`  [INFERRED]
  crates/bfd-io/tests/decode_errors.rs → crates/bfd-io/src/decode.rs
- `bin_file()` --calls--> `decode()`  [INFERRED]
  crates/bfd-cli/src/bin.rs → crates/bfd-io/src/decode.rs
- `write_binned()` --calls--> `write_linear_dng()`  [INFERRED]
  crates/bfd-cli/src/bin.rs → crates/bfd-io/src/linear.rs

## Import Cycles
- 1-file cycle: `crates/bfd-core/src/planes.rs -> crates/bfd-core/src/planes.rs`
- 1-file cycle: `crates/bfd-core/tests/common/mod.rs -> crates/bfd-core/tests/common/mod.rs`
- 2-file cycle: `crates/bfd-io/src/decode.rs -> crates/bfd-io/src/lib.rs -> crates/bfd-io/src/decode.rs`
- 2-file cycle: `crates/bfd-core/src/channel.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/channel.rs`
- 2-file cycle: `crates/bfd-core/src/estimate.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/estimate.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/model.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/nl_bayes.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/noise.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/quality.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/strength.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/wavelet.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/burst.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/burst.rs`
- 2-file cycle: `crates/bfd-io/src/lib.rs -> crates/bfd-io/src/linear.rs -> crates/bfd-io/src/lib.rs`
- 3-file cycle: `crates/bfd-core/src/channel.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/error.rs -> crates/bfd-core/src/channel.rs`
- 3-file cycle: `crates/bfd-core/src/bin.rs -> crates/bfd-core/src/channel.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/bin.rs`
- 3-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/nl_bayes.rs -> crates/bfd-core/src/strength.rs -> crates/bfd-core/src/lib.rs`
- 3-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/wavelet.rs -> crates/bfd-core/src/strength.rs -> crates/bfd-core/src/lib.rs`
- 3-file cycle: `crates/bfd-core/src/burst.rs -> crates/bfd-core/src/channel.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/burst.rs`
- 3-file cycle: `crates/bfd-core/src/burst.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/burst.rs`

## Communities (57 total, 6 thin omitted)

### Community 0 - "ci.yml"
Cohesion: 0.06
Nodes (38): name, runs-on, steps, name, permissions, runs-on, steps, concurrency (+30 more)

### Community 1 - "decode"
Cohesion: 0.14
Nodes (25): dataset(), first_raw(), raws(), BIAS_LIBRAW, bias_read_noise(), bias_read_noise_matches_independent_measurement(), BIN_COUNT, bin_index() (+17 more)

### Community 2 - "dng.rs"
Cohesion: 0.09
Nodes (18): mosaic_area(), cfa_name(), frame_black_levels(), MAX_BIT_DEPTH, max_sample(), Metadata, MIN_LJPEG_BIT_DEPTH, mismatch() (+10 more)

### Community 3 - "AGENTS.md"
Cohesion: 0.13
Nodes (12): Commands, Dataset tests and benchmarks, Design rules, Git, Layout, Skills, Testing (TDD), Commit messages (+4 more)

### Community 4 - "MosaicFormat"
Cohesion: 0.05
Nodes (58): burst_average_finish_without_frames_is_error(), burst_average_means_three_frames_with_different_black_levels(), burst_average_rejects_cfa_mismatch(), burst_average_rejects_size_mismatch(), BurstAverage, BurstShape, format(), mosaic() (+50 more)

### Community 5 - "dng_synthetic.rs"
Cohesion: 0.28
Nodes (17): write_dng(), bit_depths_outside_supported_range_are_unsupported(), deeper_mosaic_than_metadata_is_accepted_and_preserved(), dng_without_source_preview_is_valid(), levels_may_change_between_metadata_and_mosaic(), mismatched_cfa_is_rejected(), mismatched_size_is_rejected(), PATTERNS (+9 more)

### Community 6 - "convert.rs"
Cohesion: 0.33
Nodes (9): convert(), convert_bits_16_shifts_losslessly(), convert_no_preview_writes_a_valid_dng(), convert_rejects_other_bit_depths(), convert_writes_an_identical_dng(), missing_input_is_an_error_not_a_panic(), refuses_to_overwrite_its_input(), synthetic_mosaic() (+1 more)

### Community 7 - "estimate.rs"
Cohesion: 0.05
Nodes (59): estimate_raw_noise(), Channel, .ALL, channel_at_matches_all_cfa_tiles(), B, G1, G2, R (+51 more)

### Community 8 - "steps"
Cohesion: 0.06
Nodes (40): name, runs-on, steps, strategy, env, CARGO_TERM_COLOR, EXT, GH_TOKEN (+32 more)

### Community 9 - "Changelog"
Cohesion: 0.40
Nodes (4): [0.1.0] - 2027-01-01, [0.2.0] - 2027-01-02, Changelog, [Unreleased]

### Community 13 - "Mosaic"
Cohesion: 0.23
Nodes (9): clean_planes(), NOISE_MODELS, smooth_ramp(), synthetic_scene(), write_input(), assert_noise_fails_without_panicking(), bfd_noise(), noise_prints_the_known_noise_of_a_synthetic_file() (+1 more)

### Community 14 - "decode.rs"
Cohesion: 0.16
Nodes (14): bits_for(), black_levels(), cfa_pattern(), cfa_pattern_from(), decode_error(), extend_cr3_active_area(), has_masked_border(), masked_black_levels() (+6 more)

### Community 15 - "bfd-io"
Cohesion: 1.00
Nodes (3): bf-denoiser, bfd-core, bfd-io

### Community 16 - "Plane"
Cohesion: 0.08
Nodes (36): main(), main(), MOSAIC_HEIGHT, MOSAIC_WIDTH, PLANE_HEIGHT, PLANE_WIDTH, synthetic_mosaic(), synthetic_plane() (+28 more)

### Community 17 - "wavelet.rs"
Cohesion: 0.14
Nodes (18): horizontal_window_sums(), Rect, vertical_window_sums(), add_region(), default_wavelet_uses_documented_strengths(), difference(), MARGIN, RECON_INSET (+10 more)

### Community 18 - "src/nl_bayes.rs"
Cohesion: 0.09
Nodes (43): add_patch(), Candidate, cholesky_in_place(), commit_tile(), compare_candidates(), DIM, filter_group(), FilterSpec (+35 more)

### Community 19 - "domain.rs"
Cohesion: 0.15
Nodes (23): apply_hadamard(), ChannelParams, CLIPPED, fill_mirror_maps(), hadamard_exact_small_integers(), hadamard_in_place(), hadamard_into(), INV_VARIANCE_AREA (+15 more)

### Community 20 - "OutputBits"
Cohesion: 0.33
Nodes (4): parse_bits(), OutputBits, Original, Sixteen

### Community 21 - "Error"
Cohesion: 0.29
Nodes (6): Error, Decode, Mismatch, Mosaic, Unsupported, Write

### Community 22 - "bfd-cli/tests/denoise.rs"
Cohesion: 0.17
Nodes (30): assert_failure(), assert_success(), bfd_bin(), decoded_mosaic(), default_strengths_match_explicit_defaults_and_other_strength_differs(), denoise(), denoise_bin_denoises_then_bins_and_beats_plain_binning(), denoise_bin_with_zero_strengths_matches_bin() (+22 more)

### Community 23 - "Planes"
Cohesion: 0.08
Nodes (56): coordinate(), MODELS, MOSAIC_HEIGHT, MOSAIC_WIDTH, noisy_planes(), PLANE_HEIGHT, PLANE_WIDTH, main() (+48 more)

### Community 24 - "jobs.rs"
Cohesion: 0.07
Nodes (47): bin_file(), BinArgs, run(), write_binned(), Algo, NlBayes, Wavelet, denoise_file() (+39 more)

### Community 25 - "white.rs"
Cohesion: 0.13
Nodes (33): add(), add_above(), ceil_three_quarters(), channel_histograms(), channel_histograms_count_the_active_area_per_channel(), channel_spike(), combed_histogram_has_no_saturation_spike(), empty_histograms() (+25 more)

### Community 26 - "anscombe.rs"
Cohesion: 0.14
Nodes (16): ceil_to_usize(), ChannelNoise, expected_stabilised(), gaussian_expectation(), gaussian_limit_is_linear(), model_strategy(), plane_helpers_apply_stabilisation_and_inverse_in_place(), reference_gat() (+8 more)

### Community 27 - "Strength"
Cohesion: 0.12
Nodes (13): blend(), default_nl_bayes_uses_documented_strengths(), divide_accumulators(), NlBayes, .DEFAULT_CHROMA, .DEFAULT_LUMA, result_does_not_depend_on_the_tile_size(), Strength (+5 more)

### Community 30 - "Wavelet denoiser"
Cohesion: 0.13
Nodes (15): Balancing the channels, Clipped pixels, Known weak points, Luminance and color, Overview, Quality, References, Shrinking by neighborhood (+7 more)

### Community 31 - "quality_dataset.rs"
Cohesion: 0.08
Nodes (39): average_frames(), channel_noise(), ChannelPairs, check_series(), CLIP_MASK, COLOR_NAMES, CROP, crop_centred() (+31 more)

### Community 32 - "NL-Bayes denoiser"
Cohesion: 0.15
Nodes (13): Finding similar patches, First pass, Known weak points, NL-Bayes denoiser, Overview, Parameters, Quality, References (+5 more)

### Community 33 - "File handling"
Cohesion: 0.20
Nodes (10): Active area, masked border and crop, Black level, Dropped, File handling, Kept, Linear DNG, Reading the file, What is kept and dropped (+2 more)

### Community 34 - "Noise model"
Cohesion: 0.25
Nodes (8): Estimating from one photo, How good it is, Noise model, Read noise from the masked border, References, The inverse, Two kinds of noise, Variance stabilisation

### Community 35 - "bfd-core/tests/bin.rs"
Cohesion: 0.12
Nodes (22): bin(), bin_four(), bin_two(), blocks_2x2(), mean_four(), mean_green_four(), mean_two(), RgbImage (+14 more)

### Community 36 - "decode"
Cohesion: 0.16
Nodes (27): CropArea, decode(), assert_linear_raw_tags(), assert_metadata_matches_mosaic(), cr2_decodes_with_its_levels(), cr2_to_dng_keeps_pixels_and_levels(), cr3_to_dng_16_bits(), cr3_to_dng_embeds_preview_and_thumbnail() (+19 more)

### Community 37 - "pipeline.md"
Cohesion: 0.17
Nodes (10): Camera support, Expected to work, Help us verify your camera, Not supported yet, Verified, bf-denoiser, Contributing and license, Documentation (+2 more)

### Community 38 - "Roadmap"
Cohesion: 0.20
Nodes (10): After v1.0.0, Later, optional, Roadmap, v0.1.0: first working denoiser, v0.2.0: best quality, v0.3.0: binning, v0.4.x: speed, v0.5.0: graphical application (+2 more)

### Community 39 - "linear.rs"
Cohesion: 0.14
Nodes (8): crops_scale_to_whole_output_pixels(), is_grid_independent_raw_tag(), LINEAR_BPS, LINEAR_CPP, linear_frame(), linear_raw_tags(), linear_raw_tags_keep_only_grid_independent_tags(), scaled_crop()

### Community 40 - "Pipeline"
Cohesion: 0.50
Nodes (4): How the code is organized, Pipeline, Where the time goes, Why denoise before demosaicing

### Community 41 - "main.rs"
Cohesion: 0.21
Nodes (10): convert(), main(), noise(), parse_factor(), same_file(), DngOptions, PreviewMode, Embedded (+2 more)

### Community 42 - "NoiseModel"
Cohesion: 0.18
Nodes (7): Weights, AduNoise, model_to_adu_uses_each_channel_range(), new_accepts_boundary_models(), new_rejects_invalid_parameters(), NoiseModel, to_adu_scales_gain_and_read_noise_by_range()

### Community 43 - "bfd-cli/tests/bin.rs"
Cohesion: 0.30
Nodes (12): assert_failure(), assert_success(), bfd_bin(), bin_writes_expected_samples_for_default_and_factor_four(), binning_a_linear_dng_fails_with_a_readable_error(), linear_samples(), pattern_writes_one_linear_dng_per_input_to_a_new_directory(), refuses_to_overwrite_an_input() (+4 more)

### Community 44 - "src/noise.rs"
Cohesion: 0.38
Nodes (9): constant_plane(), mean_and_variance(), poisson_gaussian_clamps_negative_signal_to_zero(), poisson_gaussian_matches_mean_and_variance_at_nonzero_signal(), poisson_gaussian_matches_mean_and_variance_at_zero_signal(), poisson_gaussian_rejects_invalid_parameters(), poisson_gaussian_same_seed_is_identical_and_other_seed_differs(), PoissonGaussian (+1 more)

### Community 45 - "Mosaic"
Cohesion: 0.35
Nodes (8): Mosaic, write_linear_dng(), decoding_a_linear_dng_is_unsupported(), linear_round_trip_keeps_samples_and_levels_for_both_factors(), mismatched_size_is_rejected_before_creating_a_file(), read_linear(), scaling_literals_match_the_written_samples(), synthetic_mosaic()

### Community 46 - "f64_to_f32"
Cohesion: 0.35
Nodes (9): f64_to_f32(), usize_to_f64(), bright_scene(), mixed_scene(), saturated_scene(), smooth_ramp(), noisy_scene(), starlet_detail_scales_match_unit_white_noise_sigma() (+1 more)

### Community 47 - "compare_libraw.py"
Cohesion: 0.33
Nodes (7): bin_channel(), fail(), linear_samples(), main(), check_equal(), fail(), main()

### Community 48 - "Binning"
Cohesion: 0.18
Nodes (11): Binning, Clipping, Compared with demosaicing and downscaling, File size, Limits, Measured noise, Noise: theory, Speed (+3 more)

### Community 49 - "nl-bayes.md"
Cohesion: 0.18
Nodes (7): bf-denoiser performance report: 11th Gen Intel(R) Core(TM) i5-11600K @ 3.90GHz, Determinism, End-to-end (`bfd denoise`, single thread), Micro-benchmarks (criterion, portable), Notes, Raw data, Utilities (R7 CR3, portable)

### Community 50 - "path"
Cohesion: 0.24
Nodes (4): first_raw(), main(), missing_file_is_a_decode_error_naming_the_path(), text_file_is_an_error_without_panicking()

### Community 51 - "User guide"
Cohesion: 0.22
Nodes (9): Algorithms, Bin photos, Convert without denoising, Denoise photos, Install, Measure the noise, Several files, Strength (+1 more)

### Community 53 - "format_strategy"
Cohesion: 0.48
Nodes (5): format_strategy(), max_sample_for(), pattern_strategy(), synthetic_case(), SyntheticCase

### Community 54 - "bf-denoiser performance report: Raspberry Pi 5 (Cortex-A76)"
Cohesion: 0.29
Nodes (7): bf-denoiser performance report: Raspberry Pi 5 (Cortex-A76), Determinism, End-to-end (`bfd denoise`, single thread), Micro-benchmarks (criterion, portable), Notes, Raw data, Utilities (R7 CR3, portable)

### Community 55 - "bf-denoiser performance report: Intel(R) Core(TM) Ultra 7 155H"
Cohesion: 0.29
Nodes (7): bf-denoiser performance report: Intel(R) Core(TM) Ultra 7 155H, Determinism, End-to-end (`bfd denoise`, single thread), Micro-benchmarks (criterion, portable), Notes, Raw data, Utilities (R7 CR3, portable)

### Community 56 - "benches/denoise.rs"
Cohesion: 0.50
Nodes (4): CROP_HEIGHT, crop_planes(), CROP_WIDTH, main()

## Knowledge Gaps
- **53 isolated node(s):** `Wavelet`, `NlBayes`, `File`, `Pattern`, `Directory` (+48 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 346 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **6 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Planes` connect `Planes` to `decode`, `MosaicFormat`, `estimate.rs`, `Mosaic`, `Plane`, `wavelet.rs`, `src/nl_bayes.rs`, `domain.rs`, `bfd-cli/tests/denoise.rs`, `jobs.rs`, `Strength`, `quality_dataset.rs`, `bfd-core/tests/bin.rs`, `main.rs`, `NoiseModel`, `f64_to_f32`, `benches/denoise.rs`?**
  _High betweenness centrality (0.094) - this node is a cross-community bridge._
- **Are the 30 inferred relationships involving `decode()` (e.g. with `bin_file()` and `denoise_file()`) actually correct?**
  _`decode()` has 30 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Wavelet`, `NlBayes`, `File` to the rest of the system?**
  _53 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `ci.yml` be split into smaller, more focused modules?**
  _Cohesion score 0.059379217273954114 - nodes in this community are weakly interconnected._
- **Why does `Channel` connect `estimate.rs` to `MosaicFormat`, `Plane`, `wavelet.rs`, `src/nl_bayes.rs`, `domain.rs`, `bfd-cli/tests/denoise.rs`, `Planes`, `Strength`, `quality_dataset.rs`, `bfd-core/tests/bin.rs`, `decode`, `main.rs`, `NoiseModel`, `f64_to_f32`, `benches/denoise.rs`?**
  _High betweenness centrality (0.060) - this node is a cross-community bridge._
- **Should `decode` be split into smaller, more focused modules?**
  _Cohesion score 0.13756613756613756 - nodes in this community are weakly interconnected._
- **Why does `MosaicFormat` connect `MosaicFormat` to `dng.rs`, `dng_synthetic.rs`, `convert.rs`, `estimate.rs`, `Mosaic`, `decode.rs`, `Plane`, `bfd-cli/tests/denoise.rs`, `Planes`, `Strength`, `bfd-core/tests/bin.rs`, `NoiseModel`, `Mosaic`, `format_strategy`?**
  _High betweenness centrality (0.058) - this node is a cross-community bridge._