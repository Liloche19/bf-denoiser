# Graph Report - bf-denoiser  (2027-01-01)

## Corpus Check
- 51 files · ~41,357 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 7 file(s) not represented in the graph (top: .toml 4, (none) 3)

## Summary
- 848 nodes · 2028 edges · 31 communities (26 shown, 5 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 107 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `7a9ab031`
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
- Plane
- decode.rs
- bfd-io
- benches/common/mod.rs
- wavelet.rs
- compare_libraw.py
- Metadata
- cfa_pattern
- prepare_frame
- bfd-cli/tests/denoise.rs
- Planes
- bfd-cli/src/denoise.rs
- white.rs
- anscombe.rs
- Strength
- ChannelNoise
- NoiseModel
- usize_to_f64

## God Nodes (most connected - your core abstractions)
1. `Planes` - 50 edges
2. `Plane` - 43 edges
3. `Mosaic` - 43 edges
4. `decode()` - 43 edges
5. `MosaicError` - 38 edges
6. `Channel` - 38 edges
7. `CfaPattern` - 37 edges
8. `MosaicFormat` - 37 edges
9. `write_dng()` - 28 edges
10. `usize_to_f64()` - 24 edges

## Surprising Connections (you probably didn't know these)
- `decoded_mosaic()` --calls--> `decode()`  [INFERRED]
  crates/bfd-cli/tests/denoise.rs → crates/bfd-io/src/decode.rs
- `noisy_scene()` --calls--> `plane()`  [INFERRED]
  crates/bfd-core/src/wavelet.rs → crates/bfd-core/src/planes.rs
- `default_strengths_improve_psnr_and_ssim()` --calls--> `psnr()`  [INFERRED]
  crates/bfd-core/tests/denoise.rs → crates/bfd-core/src/quality.rs
- `default_strengths_improve_psnr_and_ssim()` --calls--> `ssim()`  [INFERRED]
  crates/bfd-core/tests/denoise.rs → crates/bfd-core/src/quality.rs
- `score()` --calls--> `psnr()`  [INFERRED]
  crates/bfd-io/tests/quality_dataset.rs → crates/bfd-core/src/quality.rs

## Import Cycles
- 1-file cycle: `crates/bfd-core/src/planes.rs -> crates/bfd-core/src/planes.rs`
- 2-file cycle: `crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/planes.rs -> crates/bfd-core/src/mosaic.rs`
- 2-file cycle: `crates/bfd-io/src/decode.rs -> crates/bfd-io/src/lib.rs -> crates/bfd-io/src/decode.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/wavelet.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/noise.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/model.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/quality.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/estimate.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/estimate.rs`
- 2-file cycle: `crates/bfd-core/src/burst.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/burst.rs`
- 3-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/wavelet.rs -> crates/bfd-core/src/model.rs -> crates/bfd-core/src/lib.rs`
- 3-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/wavelet.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs`
- 3-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/wavelet.rs -> crates/bfd-core/src/noise.rs -> crates/bfd-core/src/lib.rs`
- 3-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/noise.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs`
- 3-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/planes.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs`
- 3-file cycle: `crates/bfd-core/src/denoise.rs -> crates/bfd-core/src/model.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/denoise.rs`
- 3-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/model.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs`
- 3-file cycle: `crates/bfd-core/src/burst.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/burst.rs`
- 3-file cycle: `crates/bfd-core/src/estimate.rs -> crates/bfd-core/src/noise.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/estimate.rs`
- 3-file cycle: `crates/bfd-core/src/estimate.rs -> crates/bfd-core/src/model.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/estimate.rs`

## Communities (31 total, 5 thin omitted)

### Community 0 - "ci.yml"
Cohesion: 0.06
Nodes (38): name, runs-on, steps, name, permissions, runs-on, steps, concurrency (+30 more)

### Community 1 - "decode"
Cohesion: 0.08
Nodes (51): first_raw(), main(), decode(), dataset(), first_raw(), raws(), accumulate_g1(), burst_average_reduces_temporal_noise() (+43 more)

### Community 2 - "dng.rs"
Cohesion: 0.08
Nodes (8): MAX_BIT_DEPTH, MIN_LJPEG_BIT_DEPTH, PREVIEW_JPEG_QUALITY, remove_unsafe_makernotes(), SYNTHETIC_MAKE, SYNTHETIC_MODEL, write_error(), write_stream()

### Community 3 - "AGENTS.md"
Cohesion: 0.06
Nodes (31): Commands, Dataset tests and benchmarks, Design rules, Git, Layout, Skills, Testing (TDD), Commit messages (+23 more)

### Community 4 - "MosaicFormat"
Cohesion: 0.05
Nodes (52): clean_planes(), NOISE_MODELS, smooth_ramp(), synthetic_scene(), write_input(), assert_noise_fails_without_panicking(), bfd_noise(), noise_prints_the_known_noise_of_a_synthetic_file() (+44 more)

### Community 5 - "dng_synthetic.rs"
Cohesion: 0.07
Nodes (47): Cli, Command, Convert, Denoise, Noise, convert(), estimate_raw_noise(), main() (+39 more)

### Community 6 - "convert.rs"
Cohesion: 0.22
Nodes (9): convert(), convert_bits_16_shifts_losslessly(), convert_no_preview_writes_a_valid_dng(), convert_rejects_other_bit_depths(), convert_writes_an_identical_dng(), missing_input_is_an_error_not_a_panic(), refuses_to_overwrite_its_input(), synthetic_mosaic() (+1 more)

### Community 7 - "estimate.rs"
Cohesion: 0.06
Nodes (56): add_noise(), Block, BLOCK_PIXELS, blocks_are_clipped_at_ninety_eight_percent_of_white(), blocks_below_the_clip_fraction_are_kept(), BLOCKS_PER_LEVEL, camera_round_trip(), CELLS_PER_BLOCK (+48 more)

### Community 8 - "steps"
Cohesion: 0.06
Nodes (40): name, runs-on, steps, strategy, env, CARGO_TERM_COLOR, EXT, GH_TOKEN (+32 more)

### Community 9 - "Changelog"
Cohesion: 0.50
Nodes (3): [0.1.0] - 2027-01-01, Changelog, [Unreleased]

### Community 13 - "Plane"
Cohesion: 0.06
Nodes (58): main(), MOSAIC_HEIGHT, MOSAIC_WIDTH, PLANE_HEIGHT, PLANE_WIDTH, synthetic_mosaic(), synthetic_plane(), merge_converts_planes_rounding_and_clamping() (+50 more)

### Community 14 - "decode.rs"
Cohesion: 0.15
Nodes (12): bits_for(), black_levels(), decode_error(), extend_cr3_active_area(), has_masked_border(), masked_black_levels(), masked_mosaic(), mosaic_format() (+4 more)

### Community 15 - "bfd-io"
Cohesion: 1.00
Nodes (3): bfd-cli, bfd-core, bfd-io

### Community 16 - "benches/common/mod.rs"
Cohesion: 0.18
Nodes (9): coordinate(), MODELS, MOSAIC_HEIGHT, MOSAIC_WIDTH, noisy_planes(), PLANE_HEIGHT, PLANE_WIDTH, main() (+1 more)

### Community 17 - "wavelet.rs"
Cohesion: 0.10
Nodes (25): add_region(), apply_hadamard(), CLIPPED, difference(), hadamard_exact_small_integers(), hadamard_in_place(), horizontal_window_sums(), INV_VARIANCE_AREA (+17 more)

### Community 18 - "compare_libraw.py"
Cohesion: 0.50
Nodes (3): check_equal(), fail(), main()

### Community 21 - "prepare_frame"
Cohesion: 0.31
Nodes (7): CropArea, mosaic_area(), max_sample(), mismatch(), prepare_frame(), validate_frame(), validate_mosaic()

### Community 22 - "bfd-cli/tests/denoise.rs"
Cohesion: 0.22
Nodes (21): assert_failure(), assert_success(), decoded_mosaic(), default_strengths_match_explicit_defaults_and_other_strength_differs(), denoise(), exact_file_name_with_brackets_is_not_treated_as_a_pattern(), glob_input_writes_to_a_new_directory(), mean_squared_error() (+13 more)

### Community 23 - "Planes"
Cohesion: 0.10
Nodes (33): Denoiser, Planes, add_noise(), clipped_pixels_pass_through(), constant_planes(), count_f64(), default_fixture(), default_strengths_improve_psnr_and_ssim() (+25 more)

### Community 24 - "bfd-cli/src/denoise.rs"
Cohesion: 0.11
Nodes (31): Algo, Wavelet, denoise_file(), DenoiseArgs, directory_outputs_replace_extensions(), dng_file_name(), dng_file_name_handles_missing_extensions_and_brackets(), duplicate_output_names_are_rejected_naming_both_inputs() (+23 more)

### Community 25 - "white.rs"
Cohesion: 0.13
Nodes (33): add(), add_above(), ceil_three_quarters(), channel_histograms(), channel_histograms_count_the_active_area_per_channel(), channel_spike(), combed_histogram_has_no_saturation_spike(), empty_histograms() (+25 more)

### Community 26 - "anscombe.rs"
Cohesion: 0.13
Nodes (11): ceil_to_usize(), ChannelNoise, expected_stabilised(), gaussian_expectation(), model_strategy(), plane_helpers_apply_stabilisation_and_inverse_in_place(), reference_gat(), round_trip_on_expected_value_is_unbiased() (+3 more)

### Community 27 - "Strength"
Cohesion: 0.19
Nodes (8): default_wavelet_uses_documented_strengths(), result_does_not_depend_on_the_tile_size(), Strength, strength_rejects_percent_above_100(), StrengthError, Wavelet, .DEFAULT_CHROMA, .DEFAULT_LUMA

### Community 28 - "ChannelNoise"
Cohesion: 0.26
Nodes (7): AduNoise, ChannelNoise, model_to_adu_uses_each_channel_range(), new_accepts_boundary_models(), new_rejects_invalid_parameters(), to_adu_scales_gain_and_read_noise_by_range(), variance_is_linear_in_signal()

### Community 29 - "NoiseModel"
Cohesion: 0.20
Nodes (7): NoiseModel, ChannelParams, Engine, hadamard_into(), slices_mut_4(), stabilise_row(), Workspace

### Community 30 - "usize_to_f64"
Cohesion: 0.30
Nodes (10): bright_scene(), mixed_scene(), saturated_scene(), smooth_ramp(), f64_to_f32(), usize_to_f64(), noisy_scene(), starlet_detail_scales_match_unit_white_noise_sigma() (+2 more)

## Knowledge Gaps
- **49 isolated node(s):** `@commitlint/config-conventional`, `Wavelet`, `Directory`, `NotDirectory`, `File` (+44 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 236 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **5 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Mosaic` connect `MosaicFormat` to `decode`, `dng.rs`, `dng_synthetic.rs`, `convert.rs`, `estimate.rs`, `Plane`, `decode.rs`, `benches/common/mod.rs`, `prepare_frame`, `bfd-cli/tests/denoise.rs`, `bfd-cli/src/denoise.rs`?**
  _High betweenness centrality (0.085) - this node is a cross-community bridge._
- **Are the 29 inferred relationships involving `decode()` (e.g. with `denoise_file()` and `convert()`) actually correct?**
  _`decode()` has 29 INFERRED edges - model-reasoned connections that need verification._
- **What connects `@commitlint/config-conventional`, `Wavelet`, `Directory` to the rest of the system?**
  _49 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `ci.yml` be split into smaller, more focused modules?**
  _Cohesion score 0.059379217273954114 - nodes in this community are weakly interconnected._
- **Why does `Channel` connect `estimate.rs` to `decode`, `MosaicFormat`, `dng_synthetic.rs`, `Plane`, `benches/common/mod.rs`, `wavelet.rs`, `bfd-cli/tests/denoise.rs`, `Planes`, `white.rs`, `ChannelNoise`, `NoiseModel`?**
  _High betweenness centrality (0.084) - this node is a cross-community bridge._
- **Should `decode` be split into smaller, more focused modules?**
  _Cohesion score 0.08022598870056497 - nodes in this community are weakly interconnected._
- **Why does `CfaPattern` connect `MosaicFormat` to `decode`, `dng.rs`, `dng_synthetic.rs`, `convert.rs`, `estimate.rs`, `Plane`, `decode.rs`, `benches/common/mod.rs`, `cfa_pattern`, `bfd-cli/tests/denoise.rs`, `white.rs`, `ChannelNoise`?**
  _High betweenness centrality (0.079) - this node is a cross-community bridge._