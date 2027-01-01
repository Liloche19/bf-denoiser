# Graph Report - bf-denoiser  (2027-01-01)

## Corpus Check
- 56 files · ~41,620 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 7 file(s) not represented in the graph (top: .toml 4, (none) 3)

## Summary
- 855 nodes · 2026 edges · 30 communities (25 shown, 5 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 121 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `a35b95c0`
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
- usize_to_f64
- format_strategy
- bfd-core/README.md
- bfd-io/README.md

## God Nodes (most connected - your core abstractions)
1. `Planes` - 50 edges
2. `Mosaic` - 43 edges
3. `Plane` - 43 edges
4. `decode()` - 43 edges
5. `MosaicError` - 37 edges
6. `MosaicFormat` - 37 edges
7. `write_dng()` - 28 edges
8. `Channel` - 26 edges
9. `estimate_noise()` - 25 edges
10. `usize_to_f64()` - 24 edges

## Surprising Connections (you probably didn't know these)
- `collect_blocks()` --calls--> `usize_to_f64()`  [INFERRED]
  crates/bfd-core/src/estimate.rs → crates/bfd-core/src/cast.rs
- `dark_read_variance()` --calls--> `usize_to_f64()`  [INFERRED]
  crates/bfd-core/src/estimate.rs → crates/bfd-core/src/cast.rs
- `estimate_channel()` --calls--> `usize_to_f64()`  [INFERRED]
  crates/bfd-core/src/estimate.rs → crates/bfd-core/src/cast.rs
- `fit_levels()` --calls--> `usize_to_f64()`  [INFERRED]
  crates/bfd-core/src/estimate.rs → crates/bfd-core/src/cast.rs
- `mean_and_variance()` --calls--> `usize_to_f64()`  [INFERRED]
  crates/bfd-core/src/noise.rs → crates/bfd-core/src/cast.rs

## Import Cycles
- 1-file cycle: `crates/bfd-core/src/planes.rs -> crates/bfd-core/src/planes.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/model.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/noise.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/quality.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/wavelet.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/burst.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/burst.rs`
- 2-file cycle: `crates/bfd-core/src/channel.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/channel.rs`
- 2-file cycle: `crates/bfd-core/src/estimate.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/estimate.rs`
- 2-file cycle: `crates/bfd-io/src/decode.rs -> crates/bfd-io/src/lib.rs -> crates/bfd-io/src/decode.rs`
- 3-file cycle: `crates/bfd-core/src/channel.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/error.rs -> crates/bfd-core/src/channel.rs`
- 3-file cycle: `crates/bfd-core/src/burst.rs -> crates/bfd-core/src/channel.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/burst.rs`
- 3-file cycle: `crates/bfd-core/src/burst.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/burst.rs`
- 3-file cycle: `crates/bfd-core/src/channel.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/estimate.rs -> crates/bfd-core/src/channel.rs`
- 3-file cycle: `crates/bfd-core/src/estimate.rs -> crates/bfd-core/src/model.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/estimate.rs`
- 3-file cycle: `crates/bfd-core/src/estimate.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/estimate.rs`
- 3-file cycle: `crates/bfd-core/src/estimate.rs -> crates/bfd-core/src/noise.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/estimate.rs`
- 3-file cycle: `crates/bfd-core/src/denoise.rs -> crates/bfd-core/src/model.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/denoise.rs`
- 3-file cycle: `crates/bfd-core/src/channel.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/model.rs -> crates/bfd-core/src/channel.rs`
- 3-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/model.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs`

## Communities (30 total, 5 thin omitted)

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
Cohesion: 0.06
Nodes (31): Commands, Dataset tests and benchmarks, Design rules, Git, Layout, Skills, Testing (TDD), Commit messages (+23 more)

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
Cohesion: 0.06
Nodes (57): estimate_raw_noise(), Channel, .ALL, channel_at_matches_all_cfa_tiles(), B, G1, G2, R (+49 more)

### Community 8 - "steps"
Cohesion: 0.06
Nodes (40): name, runs-on, steps, strategy, env, CARGO_TERM_COLOR, EXT, GH_TOKEN (+32 more)

### Community 9 - "Changelog"
Cohesion: 0.50
Nodes (3): [0.1.0] - 2027-01-01, Changelog, [Unreleased]

### Community 13 - "Planes"
Cohesion: 0.09
Nodes (30): clean_planes(), NOISE_MODELS, smooth_ramp(), synthetic_scene(), coordinate(), MODELS, MOSAIC_HEIGHT, MOSAIC_WIDTH (+22 more)

### Community 14 - "decode.rs"
Cohesion: 0.09
Nodes (18): bits_for(), black_levels(), cfa_pattern(), cfa_pattern_from(), CropArea, decode_error(), extend_cr3_active_area(), has_masked_border() (+10 more)

### Community 15 - "bfd-io"
Cohesion: 1.00
Nodes (3): bf-denoiser, bfd-core, bfd-io

### Community 16 - "bfd-core/src/lib.rs"
Cohesion: 0.14
Nodes (26): main(), MOSAIC_HEIGHT, MOSAIC_WIDTH, PLANE_HEIGHT, PLANE_WIDTH, synthetic_mosaic(), synthetic_plane(), check_same_size() (+18 more)

### Community 17 - "wavelet.rs"
Cohesion: 0.06
Nodes (41): add_region(), apply_hadamard(), ChannelParams, CLIPPED, default_wavelet_uses_documented_strengths(), difference(), Engine, hadamard_exact_small_integers() (+33 more)

### Community 18 - "compare_libraw.py"
Cohesion: 0.50
Nodes (3): check_equal(), fail(), main()

### Community 19 - "main.rs"
Cohesion: 0.17
Nodes (10): Cli, Command, Convert, Denoise, Noise, convert(), main(), noise() (+2 more)

### Community 20 - "OutputBits"
Cohesion: 0.27
Nodes (7): DngOptions, OutputBits, Original, Sixteen, PreviewMode, Embedded, None

### Community 21 - "Error"
Cohesion: 0.29
Nodes (6): Error, Decode, Mismatch, Mosaic, Unsupported, Write

### Community 22 - "bfd-cli/tests/denoise.rs"
Cohesion: 0.22
Nodes (21): assert_failure(), assert_success(), decoded_mosaic(), default_strengths_match_explicit_defaults_and_other_strength_differs(), denoise(), exact_file_name_with_brackets_is_not_treated_as_a_pattern(), glob_input_writes_to_a_new_directory(), mean_squared_error() (+13 more)

### Community 23 - "Planes"
Cohesion: 0.10
Nodes (30): add_noise(), clipped_pixels_pass_through(), constant_planes(), count_f64(), default_fixture(), DefaultFixture, faint_stars_survive(), flat_noiseless_image_is_unchanged() (+22 more)

### Community 24 - "bfd-cli/src/denoise.rs"
Cohesion: 0.11
Nodes (31): Algo, Wavelet, denoise_file(), DenoiseArgs, directory_outputs_replace_extensions(), dng_file_name(), dng_file_name_handles_missing_extensions_and_brackets(), duplicate_output_names_are_rejected_naming_both_inputs() (+23 more)

### Community 25 - "white.rs"
Cohesion: 0.12
Nodes (33): add(), add_above(), ceil_three_quarters(), channel_histograms(), channel_histograms_count_the_active_area_per_channel(), channel_spike(), combed_histogram_has_no_saturation_spike(), empty_histograms() (+25 more)

### Community 26 - "usize_to_f64"
Cohesion: 0.07
Nodes (31): ceil_to_usize(), ChannelNoise, expected_stabilised(), gaussian_expectation(), gaussian_limit_is_linear(), model_strategy(), plane_helpers_apply_stabilisation_and_inverse_in_place(), reference_gat() (+23 more)

### Community 27 - "format_strategy"
Cohesion: 0.48
Nodes (5): format_strategy(), max_sample_for(), pattern_strategy(), synthetic_case(), SyntheticCase

## Knowledge Gaps
- **49 isolated node(s):** `R`, `G1`, `G2`, `B`, `Rggb` (+44 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 239 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **5 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Mosaic` connect `MosaicFormat` to `decode`, `dng.rs`, `dng_synthetic.rs`, `convert.rs`, `estimate.rs`, `Planes`, `decode.rs`, `bfd-core/src/lib.rs`, `main.rs`, `bfd-cli/tests/denoise.rs`, `bfd-cli/src/denoise.rs`?**
  _High betweenness centrality (0.126) - this node is a cross-community bridge._
- **Are the 29 inferred relationships involving `decode()` (e.g. with `denoise_file()` and `convert()`) actually correct?**
  _`decode()` has 29 INFERRED edges - model-reasoned connections that need verification._
- **What connects `R`, `G1`, `G2` to the rest of the system?**
  _49 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `ci.yml` be split into smaller, more focused modules?**
  _Cohesion score 0.059379217273954114 - nodes in this community are weakly interconnected._
- **Why does `MosaicFormat` connect `MosaicFormat` to `dng.rs`, `dng_synthetic.rs`, `convert.rs`, `estimate.rs`, `Planes`, `decode.rs`, `bfd-core/src/lib.rs`, `usize_to_f64`, `format_strategy`?**
  _High betweenness centrality (0.090) - this node is a cross-community bridge._
- **Should `decode` be split into smaller, more focused modules?**
  _Cohesion score 0.07814207650273224 - nodes in this community are weakly interconnected._
- **Why does `Planes` connect `Planes` to `decode`, `MosaicFormat`, `estimate.rs`, `bfd-core/src/lib.rs`, `wavelet.rs`, `main.rs`, `bfd-cli/tests/denoise.rs`, `Planes`, `usize_to_f64`?**
  _High betweenness centrality (0.089) - this node is a cross-community bridge._