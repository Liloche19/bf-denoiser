# Graph Report - bf-denoiser  (2027-01-02)

## Corpus Check
- 67 files · ~57,215 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 8 file(s) not represented in the graph (top: (none) 4, .toml 4)

## Summary
- 1031 nodes · 2535 edges · 53 communities (45 shown, 8 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 179 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `9812d3dc`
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
- bfd-cli/src/denoise.rs
- white.rs
- f64_to_f32
- Strength
- bfd-core/README.md
- bfd-io/README.md
- Wavelet denoiser
- filter_group
- NL-Bayes denoiser
- File handling
- Noise model
- bf-denoiser
- .new
- Roadmap
- Camera support
- Pipeline
- main.rs
- model.rs
- Channel
- NoiseEstimate
- estimate_noise
- GroupScratch
- compare_libraw.py
- run
- Input
- NoiseError
- strength.rs
- Weights

## God Nodes (most connected - your core abstractions)
1. `Planes` - 67 edges
2. `Plane` - 49 edges
3. `Mosaic` - 44 edges
4. `decode()` - 43 edges
5. `MosaicFormat` - 39 edges
6. `MosaicError` - 37 edges
7. `Channel` - 35 edges
8. `f64_to_f32()` - 31 edges
9. `write_dng()` - 28 edges
10. `Strength` - 27 edges

## Surprising Connections (you probably didn't know these)
- `missing_file_is_a_decode_error_naming_the_path()` --calls--> `decode()`  [INFERRED]
  crates/bfd-io/tests/decode_errors.rs → crates/bfd-io/src/decode.rs
- `text_file_is_an_error_without_panicking()` --calls--> `decode()`  [INFERRED]
  crates/bfd-io/tests/decode_errors.rs → crates/bfd-io/src/decode.rs
- `commit_tile()` --calls--> `f64_to_f32()`  [INFERRED]
  crates/bfd-core/src/nl_bayes.rs → crates/bfd-core/src/cast.rs
- `divide_accumulators()` --calls--> `f64_to_f32()`  [INFERRED]
  crates/bfd-core/src/nl_bayes.rs → crates/bfd-core/src/cast.rs
- `filter_group()` --calls--> `f64_to_f32()`  [INFERRED]
  crates/bfd-core/src/nl_bayes.rs → crates/bfd-core/src/cast.rs

## Import Cycles
- 1-file cycle: `crates/bfd-core/src/planes.rs -> crates/bfd-core/src/planes.rs`
- 1-file cycle: `crates/bfd-core/tests/common/mod.rs -> crates/bfd-core/tests/common/mod.rs`
- 2-file cycle: `crates/bfd-core/src/channel.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/channel.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/noise.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/strength.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/wavelet.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/model.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/quality.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/burst.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/burst.rs`
- 2-file cycle: `crates/bfd-core/src/estimate.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/estimate.rs`
- 2-file cycle: `crates/bfd-io/src/decode.rs -> crates/bfd-io/src/lib.rs -> crates/bfd-io/src/decode.rs`
- 3-file cycle: `crates/bfd-core/src/channel.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/error.rs -> crates/bfd-core/src/channel.rs`
- 3-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/nl_bayes.rs -> crates/bfd-core/src/strength.rs -> crates/bfd-core/src/lib.rs`
- 3-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/wavelet.rs -> crates/bfd-core/src/strength.rs -> crates/bfd-core/src/lib.rs`
- 3-file cycle: `crates/bfd-core/src/channel.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/nl_bayes.rs -> crates/bfd-core/src/channel.rs`
- 3-file cycle: `crates/bfd-core/src/domain.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/nl_bayes.rs -> crates/bfd-core/src/domain.rs`
- 3-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/nl_bayes.rs -> crates/bfd-core/src/model.rs -> crates/bfd-core/src/lib.rs`
- 3-file cycle: `crates/bfd-core/src/channel.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/channel.rs`
- 3-file cycle: `crates/bfd-core/src/channel.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/planes.rs -> crates/bfd-core/src/channel.rs`

## Communities (53 total, 8 thin omitted)

### Community 0 - "ci.yml"
Cohesion: 0.06
Nodes (38): name, runs-on, steps, name, permissions, runs-on, steps, concurrency (+30 more)

### Community 1 - "decode"
Cohesion: 0.10
Nodes (47): decode(), dataset(), first_raw(), raws(), accumulate_g1(), burst_average_reduces_temporal_noise(), cr2_decodes_with_its_levels(), cr2_to_dng_keeps_pixels_and_levels() (+39 more)

### Community 2 - "dng.rs"
Cohesion: 0.08
Nodes (17): cfa_name(), frame_black_levels(), MAX_BIT_DEPTH, max_sample(), Metadata, MIN_LJPEG_BIT_DEPTH, mismatch(), prepare_frame() (+9 more)

### Community 3 - "AGENTS.md"
Cohesion: 0.13
Nodes (12): Commands, Dataset tests and benchmarks, Design rules, Git, Layout, Skills, Testing (TDD), Commit messages (+4 more)

### Community 4 - "MosaicFormat"
Cohesion: 0.05
Nodes (56): burst_average_finish_without_frames_is_error(), burst_average_means_three_frames_with_different_black_levels(), burst_average_rejects_cfa_mismatch(), burst_average_rejects_size_mismatch(), BurstAverage, BurstShape, format(), mosaic() (+48 more)

### Community 5 - "dng_synthetic.rs"
Cohesion: 0.19
Nodes (22): write_dng(), bit_depths_outside_supported_range_are_unsupported(), deeper_mosaic_than_metadata_is_accepted_and_preserved(), dng_without_source_preview_is_valid(), format_strategy(), levels_may_change_between_metadata_and_mosaic(), max_sample_for(), mismatched_cfa_is_rejected() (+14 more)

### Community 6 - "convert.rs"
Cohesion: 0.20
Nodes (10): convert(), convert_bits_16_shifts_losslessly(), convert_no_preview_writes_a_valid_dng(), convert_rejects_other_bit_depths(), convert_writes_an_identical_dng(), missing_input_is_an_error_not_a_panic(), refuses_to_overwrite_its_input(), synthetic_mosaic() (+2 more)

### Community 7 - "estimate.rs"
Cohesion: 0.11
Nodes (22): Block, BLOCK_PIXELS, BLOCKS_PER_LEVEL, CELLS_PER_BLOCK, CELLS_PER_SIDE, ChannelEstimate, CLIP_FRACTION, dark_cell_hh() (+14 more)

### Community 8 - "steps"
Cohesion: 0.06
Nodes (40): name, runs-on, steps, strategy, env, CARGO_TERM_COLOR, EXT, GH_TOKEN (+32 more)

### Community 9 - "Changelog"
Cohesion: 0.50
Nodes (3): [0.1.0] - 2027-01-01, Changelog, [Unreleased]

### Community 13 - "Mosaic"
Cohesion: 0.23
Nodes (9): clean_planes(), NOISE_MODELS, smooth_ramp(), synthetic_scene(), write_input(), assert_noise_fails_without_panicking(), bfd_noise(), noise_prints_the_known_noise_of_a_synthetic_file() (+1 more)

### Community 14 - "decode.rs"
Cohesion: 0.10
Nodes (18): bits_for(), black_levels(), cfa_pattern(), cfa_pattern_from(), CropArea, decode_error(), extend_cr3_active_area(), has_masked_border() (+10 more)

### Community 15 - "bfd-io"
Cohesion: 1.00
Nodes (3): bf-denoiser, bfd-core, bfd-io

### Community 16 - "Plane"
Cohesion: 0.08
Nodes (49): main(), MOSAIC_HEIGHT, MOSAIC_WIDTH, PLANE_HEIGHT, PLANE_WIDTH, synthetic_mosaic(), synthetic_plane(), Plane (+41 more)

### Community 17 - "wavelet.rs"
Cohesion: 0.15
Nodes (18): Rect, vertical_window_sums(), add_region(), difference(), Engine, MARGIN, RECON_INSET, SCALES (+10 more)

### Community 18 - "src/nl_bayes.rs"
Cohesion: 0.11
Nodes (26): blend(), commit_tile(), DIM, divide_accumulators(), FLAT, GRID, grid_positions(), local_region() (+18 more)

### Community 19 - "domain.rs"
Cohesion: 0.14
Nodes (23): apply_hadamard(), ChannelParams, CLIPPED, fill_mirror_maps(), hadamard_exact_small_integers(), hadamard_in_place(), hadamard_into(), horizontal_window_sums() (+15 more)

### Community 20 - "OutputBits"
Cohesion: 0.29
Nodes (7): DngOptions, OutputBits, Original, Sixteen, PreviewMode, Embedded, None

### Community 21 - "Error"
Cohesion: 0.29
Nodes (6): Error, Decode, Mismatch, Mosaic, Unsupported, Write

### Community 22 - "bfd-cli/tests/denoise.rs"
Cohesion: 0.13
Nodes (28): assert_failure(), assert_success(), decoded_mosaic(), default_strengths_match_explicit_defaults_and_other_strength_differs(), denoise(), exact_file_name_with_brackets_is_not_treated_as_a_pattern(), glob_input_writes_to_a_new_directory(), mean_squared_error() (+20 more)

### Community 23 - "Planes"
Cohesion: 0.07
Nodes (62): coordinate(), MODELS, MOSAIC_HEIGHT, MOSAIC_WIDTH, noisy_planes(), PLANE_HEIGHT, PLANE_WIDTH, CROP_HEIGHT (+54 more)

### Community 24 - "bfd-cli/src/denoise.rs"
Cohesion: 0.12
Nodes (21): denoise_file(), directory_outputs_replace_extensions(), dng_file_name(), dng_file_name_handles_missing_extensions_and_brackets(), duplicate_output_names_are_rejected_naming_both_inputs(), ensure_outputs_do_not_overwrite_inputs(), ExistingOutput, Directory (+13 more)

### Community 25 - "white.rs"
Cohesion: 0.13
Nodes (33): add(), add_above(), ceil_three_quarters(), channel_histograms(), channel_histograms_count_the_active_area_per_channel(), channel_spike(), combed_histogram_has_no_saturation_spike(), empty_histograms() (+25 more)

### Community 26 - "f64_to_f32"
Cohesion: 0.07
Nodes (35): ceil_to_usize(), ChannelNoise, expected_stabilised(), gaussian_expectation(), gaussian_limit_is_linear(), model_strategy(), plane_helpers_apply_stabilisation_and_inverse_in_place(), reference_gat() (+27 more)

### Community 27 - "Strength"
Cohesion: 0.15
Nodes (10): default_nl_bayes_uses_documented_strengths(), NlBayes, .DEFAULT_CHROMA, .DEFAULT_LUMA, Strength, default_wavelet_uses_documented_strengths(), result_does_not_depend_on_the_tile_size(), Wavelet (+2 more)

### Community 30 - "Wavelet denoiser"
Cohesion: 0.13
Nodes (15): Balancing the channels, Clipped pixels, Known weak points, Luminance and color, Overview, Quality, References, Shrinking by neighborhood (+7 more)

### Community 31 - "filter_group"
Cohesion: 0.36
Nodes (10): cholesky_in_place(), filter_group(), FilterSpec, flat_group_filter_is_shift_invariant(), inverse_from_lower(), invert_lower_in_place(), invert_spd(), Matrix (+2 more)

### Community 32 - "NL-Bayes denoiser"
Cohesion: 0.15
Nodes (13): Finding similar patches, First pass, Known weak points, NL-Bayes denoiser, Overview, Parameters, Quality, References (+5 more)

### Community 33 - "File handling"
Cohesion: 0.22
Nodes (9): Active area, masked border and crop, Black level, Dropped, File handling, Kept, Reading the file, What is kept and dropped, White level (+1 more)

### Community 34 - "Noise model"
Cohesion: 0.25
Nodes (8): Estimating from one photo, How good it is, Noise model, Read noise from the masked border, References, The inverse, Two kinds of noise, Variance stabilisation

### Community 35 - "bf-denoiser"
Cohesion: 0.25
Nodes (8): bf-denoiser, Contributing, Documentation, Install, Layout, License, Stack, Usage

### Community 36 - ".new"
Cohesion: 0.15
Nodes (10): blocks_are_clipped_at_ninety_eight_percent_of_white(), blocks_below_the_clip_fraction_are_kept(), clean_planes(), collect_blocks(), tiny_plane_is_too_few_blocks(), plane(), plane_data_mut_allows_editing(), plane_new_validates_length_and_overflow() (+2 more)

### Community 38 - "Roadmap"
Cohesion: 0.29
Nodes (7): After v1.0.0, Later, optional, Roadmap, Towards v1.0.0: usable by everyone, v0.1.0: first working denoiser, v0.2.0: best quality, v0.3.0: speed

### Community 39 - "Camera support"
Cohesion: 0.40
Nodes (5): Camera support, Expected to work, Help us verify your camera, Not supported yet, Verified

### Community 40 - "Pipeline"
Cohesion: 0.50
Nodes (4): How the code is organized, Pipeline, Where the time goes, Why denoise before demosaicing

### Community 41 - "main.rs"
Cohesion: 0.17
Nodes (10): Cli, Command, Convert, Denoise, Noise, convert(), main(), noise() (+2 more)

### Community 42 - "model.rs"
Cohesion: 0.47
Nodes (3): AduNoise, model_to_adu_uses_each_channel_range(), to_adu_scales_gain_and_read_noise_by_range()

### Community 43 - "Channel"
Cohesion: 0.17
Nodes (7): Channel, .ALL, channel_at_matches_all_cfa_tiles(), B, G1, G2, R

### Community 44 - "NoiseEstimate"
Cohesion: 0.35
Nodes (8): flat_saturation_at_white_is_rejected_as_clipped(), mixed_scene_estimates_known_noise(), NoiseEstimate, ReadNoiseSource, DarkPixels, ImageFit, report(), smooth_ramp_estimates_known_noise()

### Community 45 - "estimate_noise"
Cohesion: 0.36
Nodes (10): add_noise(), camera_round_trip(), constant_planes(), dark_pixels_give_the_read_noise_of_a_bright_scene(), estimate_noise(), estimation_is_deterministic(), fully_saturated_image_is_too_few_blocks(), noiseless_constant_image_is_not_estimable() (+2 more)

### Community 46 - "GroupScratch"
Cohesion: 0.31
Nodes (9): add_patch(), Candidate, compare_candidates(), gather_patch(), GroupScratch, increment_patch(), Patch, select_candidates() (+1 more)

### Community 47 - "compare_libraw.py"
Cohesion: 0.50
Nodes (3): check_equal(), fail(), main()

### Community 48 - "run"
Cohesion: 0.38
Nodes (5): Algo, NlBayes, Wavelet, DenoiseArgs, run()

### Community 49 - "Input"
Cohesion: 0.38
Nodes (6): Input, Origin, File, Pattern, push_input(), resolve_inputs()

### Community 50 - "NoiseError"
Cohesion: 0.33
Nodes (6): estimate_raw_noise(), NoiseError, InvalidModel, NoNoise, TooFewBlocks, TooFewDarkPixels

## Knowledge Gaps
- **50 isolated node(s):** `@commitlint/config-conventional`, `Original`, `Sixteen`, `Embedded`, `None` (+45 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 303 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **8 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Planes` connect `Planes` to `decode`, `MosaicFormat`, `estimate.rs`, `Mosaic`, `Plane`, `wavelet.rs`, `src/nl_bayes.rs`, `domain.rs`, `bfd-cli/tests/denoise.rs`, `f64_to_f32`, `.new`, `main.rs`, `Channel`, `estimate_noise`, `NoiseError`?**
  _High betweenness centrality (0.101) - this node is a cross-community bridge._
- **Are the 29 inferred relationships involving `decode()` (e.g. with `denoise_file()` and `convert()`) actually correct?**
  _`decode()` has 29 INFERRED edges - model-reasoned connections that need verification._
- **What connects `@commitlint/config-conventional`, `Original`, `Sixteen` to the rest of the system?**
  _50 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `ci.yml` be split into smaller, more focused modules?**
  _Cohesion score 0.059379217273954114 - nodes in this community are weakly interconnected._
- **Why does `Plane` connect `Plane` to `decode`, `MosaicFormat`, `estimate.rs`, `Mosaic`, `wavelet.rs`, `src/nl_bayes.rs`, `Planes`, `f64_to_f32`, `.new`, `Channel`?**
  _High betweenness centrality (0.076) - this node is a cross-community bridge._
- **Should `decode` be split into smaller, more focused modules?**
  _Cohesion score 0.09948979591836735 - nodes in this community are weakly interconnected._
- **Why does `Mosaic` connect `convert.rs` to `decode`, `dng.rs`, `MosaicFormat`, `dng_synthetic.rs`, `estimate.rs`, `Mosaic`, `decode.rs`, `Plane`, `bfd-cli/tests/denoise.rs`, `Planes`, `bfd-cli/src/denoise.rs`, `main.rs`, `NoiseError`?**
  _High betweenness centrality (0.075) - this node is a cross-community bridge._