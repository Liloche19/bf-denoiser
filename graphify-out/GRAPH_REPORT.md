# Graph Report - bf-denoiser  (2027-01-01)

## Corpus Check
- 60 files · ~48,309 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 7 file(s) not represented in the graph (top: .toml 4, (none) 3)

## Summary
- 896 nodes · 2101 edges · 42 communities (35 shown, 7 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 121 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `9235dddf`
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
- Planes
- decode.rs
- bfd-io
- bfd-core/src/lib.rs
- wavelet.rs
- compare_libraw.py
- main.rs
- OutputBits
- Error
- bfd-cli/tests/denoise.rs
- Planes
- bfd-cli/src/denoise.rs
- white.rs
- anscombe.rs
- format_strategy
- bfd-core/README.md
- bfd-io/README.md
- Wavelet denoiser
- .denoise_tiled
- src/noise.rs
- File handling
- Noise model
- bf-denoiser
- Contributing
- Roadmap
- Camera support
- Pipeline
- .from_planes

## God Nodes (most connected - your core abstractions)
1. `Planes` - 50 edges
2. `Plane` - 43 edges
3. `Mosaic` - 43 edges
4. `decode()` - 43 edges
5. `MosaicError` - 37 edges
6. `MosaicFormat` - 37 edges
7. `write_dng()` - 28 edges
8. `Channel` - 26 edges
9. `estimate_noise()` - 25 edges
10. `usize_to_f64()` - 24 edges

## Surprising Connections (you probably didn't know these)
- `Command` --references--> `DenoiseArgs`  [INFERRED]
  crates/bfd-cli/src/main.rs → crates/bfd-cli/src/denoise.rs
- `decoded_mosaic()` --calls--> `decode()`  [INFERRED]
  crates/bfd-cli/tests/denoise.rs → crates/bfd-io/src/decode.rs
- `round_trip()` --calls--> `decode()`  [INFERRED]
  crates/bfd-io/tests/dng_synthetic.rs → crates/bfd-io/src/decode.rs
- `average_frames()` --calls--> `decode()`  [INFERRED]
  crates/bfd-io/tests/quality_dataset.rs → crates/bfd-io/src/decode.rs
- `score()` --calls--> `psnr()`  [INFERRED]
  crates/bfd-io/tests/quality_dataset.rs → crates/bfd-core/src/quality.rs

## Import Cycles
- 1-file cycle: `crates/bfd-core/src/planes.rs -> crates/bfd-core/src/planes.rs`
- 2-file cycle: `crates/bfd-core/src/estimate.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/estimate.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/noise.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/wavelet.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/model.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/quality.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/burst.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/burst.rs`
- 2-file cycle: `crates/bfd-io/src/decode.rs -> crates/bfd-io/src/lib.rs -> crates/bfd-io/src/decode.rs`
- 2-file cycle: `crates/bfd-core/src/channel.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/channel.rs`
- 3-file cycle: `crates/bfd-core/src/channel.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/error.rs -> crates/bfd-core/src/channel.rs`
- 3-file cycle: `crates/bfd-core/src/channel.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/planes.rs -> crates/bfd-core/src/channel.rs`
- 3-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/wavelet.rs -> crates/bfd-core/src/noise.rs -> crates/bfd-core/src/lib.rs`
- 3-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/wavelet.rs -> crates/bfd-core/src/model.rs -> crates/bfd-core/src/lib.rs`
- 3-file cycle: `crates/bfd-core/src/channel.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/wavelet.rs -> crates/bfd-core/src/channel.rs`
- 3-file cycle: `crates/bfd-core/src/denoise.rs -> crates/bfd-core/src/model.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/denoise.rs`
- 3-file cycle: `crates/bfd-core/src/channel.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/model.rs -> crates/bfd-core/src/channel.rs`
- 3-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/model.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs`
- 3-file cycle: `crates/bfd-core/src/burst.rs -> crates/bfd-core/src/channel.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/burst.rs`
- 3-file cycle: `crates/bfd-core/src/burst.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/burst.rs`

## Communities (42 total, 7 thin omitted)

### Community 0 - "ci.yml"
Cohesion: 0.06
Nodes (38): name, runs-on, steps, name, permissions, runs-on, steps, concurrency (+30 more)

### Community 1 - "decode"
Cohesion: 0.08
Nodes (51): first_raw(), main(), decode(), dataset(), first_raw(), raws(), accumulate_g1(), burst_average_reduces_temporal_noise() (+43 more)

### Community 2 - "dng.rs"
Cohesion: 0.08
Nodes (17): cfa_name(), frame_black_levels(), MAX_BIT_DEPTH, max_sample(), Metadata, MIN_LJPEG_BIT_DEPTH, mismatch(), prepare_frame() (+9 more)

### Community 3 - "AGENTS.md"
Cohesion: 0.25
Nodes (7): Commands, Dataset tests and benchmarks, Design rules, Git, Layout, Skills, Testing (TDD)

### Community 4 - "MosaicFormat"
Cohesion: 0.05
Nodes (57): burst_average_finish_without_frames_is_error(), burst_average_means_three_frames_with_different_black_levels(), burst_average_rejects_cfa_mismatch(), burst_average_rejects_size_mismatch(), BurstAverage, BurstShape, format(), mosaic() (+49 more)

### Community 5 - "dng_synthetic.rs"
Cohesion: 0.28
Nodes (17): write_dng(), bit_depths_outside_supported_range_are_unsupported(), deeper_mosaic_than_metadata_is_accepted_and_preserved(), dng_without_source_preview_is_valid(), levels_may_change_between_metadata_and_mosaic(), mismatched_cfa_is_rejected(), mismatched_size_is_rejected(), PATTERNS (+9 more)

### Community 6 - "convert.rs"
Cohesion: 0.14
Nodes (14): write_input(), convert(), convert_bits_16_shifts_losslessly(), convert_no_preview_writes_a_valid_dng(), convert_rejects_other_bit_depths(), convert_writes_an_identical_dng(), missing_input_is_an_error_not_a_panic(), refuses_to_overwrite_its_input() (+6 more)

### Community 7 - "estimate.rs"
Cohesion: 0.05
Nodes (65): gaussian_limit_is_linear(), unstabilise_returns_zero_for_non_positive_or_non_finite_inputs(), unstabilise_returns_zero_up_to_the_closed_form_root(), Channel, .ALL, channel_at_matches_all_cfa_tiles(), B, G1 (+57 more)

### Community 8 - "steps"
Cohesion: 0.06
Nodes (40): name, runs-on, steps, strategy, env, CARGO_TERM_COLOR, EXT, GH_TOKEN (+32 more)

### Community 9 - "Changelog"
Cohesion: 0.50
Nodes (3): [0.1.0] - 2027-01-01, Changelog, [Unreleased]

### Community 13 - "Planes"
Cohesion: 0.15
Nodes (15): clean_planes(), NOISE_MODELS, smooth_ramp(), synthetic_scene(), blocks_are_clipped_at_ninety_eight_percent_of_white(), blocks_below_the_clip_fraction_are_kept(), collect_blocks(), Plane (+7 more)

### Community 14 - "decode.rs"
Cohesion: 0.09
Nodes (18): bits_for(), black_levels(), cfa_pattern(), cfa_pattern_from(), CropArea, decode_error(), extend_cr3_active_area(), has_masked_border() (+10 more)

### Community 15 - "bfd-io"
Cohesion: 1.00
Nodes (3): bf-denoiser, bfd-core, bfd-io

### Community 16 - "bfd-core/src/lib.rs"
Cohesion: 0.08
Nodes (35): coordinate(), MODELS, MOSAIC_HEIGHT, MOSAIC_WIDTH, noisy_planes(), PLANE_HEIGHT, PLANE_WIDTH, main() (+27 more)

### Community 17 - "wavelet.rs"
Cohesion: 0.09
Nodes (29): add_region(), apply_hadamard(), CLIPPED, difference(), hadamard_exact_small_integers(), hadamard_in_place(), horizontal_window_sums(), INV_VARIANCE_AREA (+21 more)

### Community 18 - "compare_libraw.py"
Cohesion: 0.50
Nodes (3): check_equal(), fail(), main()

### Community 19 - "main.rs"
Cohesion: 0.18
Nodes (10): Cli, Command, Convert, Denoise, Noise, convert(), estimate_raw_noise(), main() (+2 more)

### Community 20 - "OutputBits"
Cohesion: 0.25
Nodes (8): parse_bits(), DngOptions, OutputBits, Original, Sixteen, PreviewMode, Embedded, None

### Community 21 - "Error"
Cohesion: 0.25
Nodes (6): Error, Decode, Mismatch, Mosaic, Unsupported, Write

### Community 22 - "bfd-cli/tests/denoise.rs"
Cohesion: 0.22
Nodes (21): assert_failure(), assert_success(), decoded_mosaic(), default_strengths_match_explicit_defaults_and_other_strength_differs(), denoise(), exact_file_name_with_brackets_is_not_treated_as_a_pattern(), glob_input_writes_to_a_new_directory(), mean_squared_error() (+13 more)

### Community 23 - "Planes"
Cohesion: 0.10
Nodes (31): Denoiser, add_noise(), clipped_pixels_pass_through(), constant_planes(), count_f64(), default_fixture(), DefaultFixture, faint_stars_survive() (+23 more)

### Community 24 - "bfd-cli/src/denoise.rs"
Cohesion: 0.08
Nodes (36): Algo, Wavelet, denoise_file(), DenoiseArgs, directory_outputs_replace_extensions(), dng_file_name(), dng_file_name_handles_missing_extensions_and_brackets(), duplicate_output_names_are_rejected_naming_both_inputs() (+28 more)

### Community 25 - "white.rs"
Cohesion: 0.13
Nodes (33): add(), add_above(), ceil_three_quarters(), channel_histograms(), channel_histograms_count_the_active_area_per_channel(), channel_spike(), combed_histogram_has_no_saturation_spike(), empty_histograms() (+25 more)

### Community 26 - "anscombe.rs"
Cohesion: 0.14
Nodes (17): ceil_to_usize(), ChannelNoise, expected_stabilised(), gaussian_expectation(), model_strategy(), plane_helpers_apply_stabilisation_and_inverse_in_place(), reference_gat(), round_trip_on_expected_value_is_unbiased() (+9 more)

### Community 27 - "format_strategy"
Cohesion: 0.48
Nodes (5): format_strategy(), max_sample_for(), pattern_strategy(), synthetic_case(), SyntheticCase

### Community 30 - "Wavelet denoiser"
Cohesion: 0.13
Nodes (15): Balancing the channels, Clipped pixels, Known weak points, Luminance and color, Overview, Quality, References, Shrinking by neighborhood (+7 more)

### Community 31 - ".denoise_tiled"
Cohesion: 0.19
Nodes (7): ChannelParams, Engine, hadamard_into(), result_does_not_depend_on_the_tile_size(), slices_mut_4(), stabilise_row(), Workspace

### Community 32 - "src/noise.rs"
Cohesion: 0.38
Nodes (9): constant_plane(), mean_and_variance(), poisson_gaussian_clamps_negative_signal_to_zero(), poisson_gaussian_matches_mean_and_variance_at_nonzero_signal(), poisson_gaussian_matches_mean_and_variance_at_zero_signal(), poisson_gaussian_rejects_invalid_parameters(), poisson_gaussian_same_seed_is_identical_and_other_seed_differs(), PoissonGaussian (+1 more)

### Community 33 - "File handling"
Cohesion: 0.22
Nodes (9): Active area, masked border and crop, Black level, Dropped, File handling, Kept, Reading the file, What is kept and dropped, White level (+1 more)

### Community 34 - "Noise model"
Cohesion: 0.25
Nodes (8): Estimating from one photo, How good it is, Noise model, Read noise from the masked border, References, The inverse, Two kinds of noise, Variance stabilisation

### Community 35 - "bf-denoiser"
Cohesion: 0.25
Nodes (8): bf-denoiser, Contributing, Documentation, Install, Layout, License, Stack, Usage

### Community 36 - "Contributing"
Cohesion: 0.29
Nodes (5): Commit messages, Contributing, License, Test data, Workflow

### Community 38 - "Roadmap"
Cohesion: 0.29
Nodes (7): After v1.0.0, Later, optional, Roadmap, Towards v1.0.0: usable by everyone, v0.1.0: first working denoiser, v0.2.0: best quality, v0.3.0: speed

### Community 39 - "Camera support"
Cohesion: 0.40
Nodes (5): Camera support, Expected to work, Help us verify your camera, Not supported yet, Verified

### Community 40 - "Pipeline"
Cohesion: 0.50
Nodes (4): How the code is organized, Pipeline, Where the time goes, Why denoise before demosaicing

## Knowledge Gaps
- **49 isolated node(s):** `@commitlint/config-conventional`, `Convert`, `Denoise`, `Noise`, `Original` (+44 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 271 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **7 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Mosaic` connect `MosaicFormat` to `decode`, `dng.rs`, `dng_synthetic.rs`, `convert.rs`, `estimate.rs`, `Planes`, `decode.rs`, `bfd-core/src/lib.rs`, `main.rs`, `bfd-cli/tests/denoise.rs`, `bfd-cli/src/denoise.rs`?**
  _High betweenness centrality (0.104) - this node is a cross-community bridge._
- **Are the 29 inferred relationships involving `decode()` (e.g. with `denoise_file()` and `convert()`) actually correct?**
  _`decode()` has 29 INFERRED edges - model-reasoned connections that need verification._
- **What connects `@commitlint/config-conventional`, `Convert`, `Denoise` to the rest of the system?**
  _49 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `ci.yml` be split into smaller, more focused modules?**
  _Cohesion score 0.059379217273954114 - nodes in this community are weakly interconnected._
- **Why does `Planes` connect `Planes` to `decode`, `MosaicFormat`, `estimate.rs`, `bfd-core/src/lib.rs`, `wavelet.rs`, `main.rs`, `bfd-cli/tests/denoise.rs`, `Planes`, `.denoise_tiled`, `.from_planes`?**
  _High betweenness centrality (0.080) - this node is a cross-community bridge._
- **Should `decode` be split into smaller, more focused modules?**
  _Cohesion score 0.08022598870056497 - nodes in this community are weakly interconnected._
- **Why does `MosaicFormat` connect `MosaicFormat` to `dng.rs`, `dng_synthetic.rs`, `convert.rs`, `estimate.rs`, `Planes`, `decode.rs`, `bfd-core/src/lib.rs`, `format_strategy`?**
  _High betweenness centrality (0.066) - this node is a cross-community bridge._