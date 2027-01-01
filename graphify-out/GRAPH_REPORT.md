# Graph Report - bf-denoiser  (2026-12-31)

## Corpus Check
- 39 files · ~27,267 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 6 file(s) not represented in the graph (top: .toml 4, (none) 2)

## Summary
- 579 nodes · 1365 edges · 22 communities (18 shown, 4 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 58 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `2bb5e51e`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- ci.yml
- Channel
- dng.rs
- AGENTS.md
- MosaicFormat
- dng_synthetic.rs
- decode
- estimate.rs
- tests/noise.rs
- Changelog
- extends
- Plane
- decode.rs
- bfd-io
- anscombe.rs
- round_trip.rs
- compare_libraw.py
- Metadata
- CfaPattern
- prepare_frame

## God Nodes (most connected - your core abstractions)
1. `Plane` - 41 edges
2. `MosaicError` - 38 edges
3. `MosaicFormat` - 37 edges
4. `Mosaic` - 35 edges
5. `decode()` - 34 edges
6. `CfaPattern` - 33 edges
7. `Channel` - 31 edges
8. `write_dng()` - 28 edges
9. `Planes` - 27 edges
10. `estimate_noise()` - 23 edges

## Surprising Connections (you probably didn't know these)
- `missing_file_is_a_decode_error_naming_the_path()` --calls--> `decode()`  [INFERRED]
  crates/bfd-io/tests/decode_errors.rs → crates/bfd-io/src/decode.rs
- `text_file_is_an_error_without_panicking()` --calls--> `decode()`  [INFERRED]
  crates/bfd-io/tests/decode_errors.rs → crates/bfd-io/src/decode.rs
- `convert()` --calls--> `decode()`  [INFERRED]
  crates/bfd-cli/src/main.rs → crates/bfd-io/src/decode.rs
- `noise()` --calls--> `estimate_noise()`  [INFERRED]
  crates/bfd-cli/src/main.rs → crates/bfd-core/src/estimate.rs
- `noise()` --calls--> `decode()`  [INFERRED]
  crates/bfd-cli/src/main.rs → crates/bfd-io/src/decode.rs

## Import Cycles
- 1-file cycle: `crates/bfd-core/src/planes.rs -> crates/bfd-core/src/planes.rs`
- 2-file cycle: `crates/bfd-core/src/burst.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/burst.rs`
- 2-file cycle: `crates/bfd-core/src/estimate.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/estimate.rs`
- 2-file cycle: `crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/planes.rs -> crates/bfd-core/src/mosaic.rs`
- 2-file cycle: `crates/bfd-io/src/decode.rs -> crates/bfd-io/src/lib.rs -> crates/bfd-io/src/decode.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/model.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/noise.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/quality.rs -> crates/bfd-core/src/lib.rs`
- 3-file cycle: `crates/bfd-core/src/estimate.rs -> crates/bfd-core/src/model.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/estimate.rs`
- 3-file cycle: `crates/bfd-core/src/estimate.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/estimate.rs`
- 3-file cycle: `crates/bfd-core/src/estimate.rs -> crates/bfd-core/src/noise.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/estimate.rs`
- 3-file cycle: `crates/bfd-core/src/burst.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/burst.rs`
- 3-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/model.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs`
- 3-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/noise.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs`
- 3-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/planes.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs`
- 3-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/quality.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs`
- 3-file cycle: `crates/bfd-io/src/decode.rs -> crates/bfd-io/src/lib.rs -> crates/bfd-io/src/dng.rs -> crates/bfd-io/src/decode.rs`
- 4-file cycle: `crates/bfd-core/src/estimate.rs -> crates/bfd-core/src/model.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/estimate.rs`
- 4-file cycle: `crates/bfd-core/src/estimate.rs -> crates/bfd-core/src/noise.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/estimate.rs`

## Communities (22 total, 4 thin omitted)

### Community 0 - "ci.yml"
Cohesion: 0.06
Nodes (38): name, runs-on, steps, name, permissions, runs-on, steps, concurrency (+30 more)

### Community 1 - "Channel"
Cohesion: 0.09
Nodes (28): Channel, .ALL, channel_at_matches_all_cfa_tiles(), B, G1, G2, R, BIAS_LIBRAW (+20 more)

### Community 2 - "dng.rs"
Cohesion: 0.08
Nodes (8): MAX_BIT_DEPTH, MIN_LJPEG_BIT_DEPTH, PREVIEW_JPEG_QUALITY, remove_unsafe_makernotes(), SYNTHETIC_MAKE, SYNTHETIC_MODEL, write_error(), write_stream()

### Community 3 - "AGENTS.md"
Cohesion: 0.07
Nodes (24): Commands, Dataset tests and benchmarks, Design rules, Git, Layout, Skills, Testing (TDD), Commit messages (+16 more)

### Community 4 - "MosaicFormat"
Cohesion: 0.09
Nodes (30): burst_average_finish_without_frames_is_error(), burst_average_means_three_frames_with_different_black_levels(), burst_average_rejects_cfa_mismatch(), burst_average_rejects_size_mismatch(), BurstAverage, BurstShape, format(), mosaic() (+22 more)

### Community 5 - "dng_synthetic.rs"
Cohesion: 0.09
Nodes (39): Cli, Command, Convert, Noise, convert(), main(), noise(), parse_bits() (+31 more)

### Community 6 - "decode"
Cohesion: 0.12
Nodes (29): convert(), convert_bits_16_shifts_losslessly(), convert_no_preview_writes_a_valid_dng(), convert_rejects_other_bit_depths(), convert_writes_an_identical_dng(), missing_input_is_an_error_not_a_panic(), refuses_to_overwrite_its_input(), synthetic_mosaic() (+21 more)

### Community 7 - "estimate.rs"
Cohesion: 0.08
Nodes (48): add_noise(), Block, BLOCK_PIXELS, BLOCKS_PER_LEVEL, camera_round_trip(), CELLS_PER_BLOCK, CELLS_PER_SIDE, ChannelEstimate (+40 more)

### Community 8 - "tests/noise.rs"
Cohesion: 0.06
Nodes (29): assert_noise_fails_without_panicking(), bfd_noise(), clean_planes(), NOISE_MODELS, noise_prints_the_known_noise_of_a_synthetic_file(), noise_reports_errors_without_panicking(), smooth_ramp(), synthetic_noisy_mosaic() (+21 more)

### Community 13 - "Plane"
Cohesion: 0.05
Nodes (58): main(), MOSAIC_HEIGHT, MOSAIC_WIDTH, PLANE_HEIGHT, PLANE_WIDTH, synthetic_mosaic(), synthetic_plane(), usize_to_f64() (+50 more)

### Community 14 - "decode.rs"
Cohesion: 0.16
Nodes (8): bits_for(), black_levels(), extend_cr3_active_area(), masked_black_levels(), mosaic_format(), RawImage, rounded_black_level(), unsupported()

### Community 15 - "bfd-io"
Cohesion: 1.00
Nodes (3): bfd-cli, bfd-core, bfd-io

### Community 16 - "anscombe.rs"
Cohesion: 0.09
Nodes (26): ceil_to_usize(), ChannelNoise, expected_stabilised(), gaussian_expectation(), gaussian_limit_is_linear(), model_strategy(), plane_helpers_apply_stabilisation_and_inverse_in_place(), reference_gat() (+18 more)

### Community 17 - "round_trip.rs"
Cohesion: 0.44
Nodes (7): cfa_pattern(), even_size(), format(), format_and_size(), max_sample_for(), mosaic_case(), MosaicCase

### Community 18 - "compare_libraw.py"
Cohesion: 0.50
Nodes (3): check_equal(), fail(), main()

### Community 19 - "Metadata"
Cohesion: 0.17
Nodes (4): CropArea, ifd_tags(), Metadata, mosaic_area()

### Community 20 - "CfaPattern"
Cohesion: 0.27
Nodes (8): CfaPattern, Bggr, Gbrg, Grbg, Rggb, cfa_pattern(), cfa_pattern_from(), PATTERNS

### Community 21 - "prepare_frame"
Cohesion: 0.32
Nodes (6): cfa_name(), frame_black_levels(), max_sample(), mismatch(), prepare_frame(), validate_frame()

## Knowledge Gaps
- **41 isolated node(s):** `Convert`, `Noise`, `ImageFit`, `DarkPixels`, `InvalidModel` (+36 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 175 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **4 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `CfaPattern` connect `CfaPattern` to `Channel`, `dng.rs`, `MosaicFormat`, `dng_synthetic.rs`, `decode`, `estimate.rs`, `tests/noise.rs`, `Plane`, `decode.rs`, `anscombe.rs`, `round_trip.rs`, `prepare_frame`?**
  _High betweenness centrality (0.097) - this node is a cross-community bridge._
- **Are the 22 inferred relationships involving `decode()` (e.g. with `convert()` and `noise()`) actually correct?**
  _`decode()` has 22 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Convert`, `Noise`, `ImageFit` to the rest of the system?**
  _41 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `ci.yml` be split into smaller, more focused modules?**
  _Cohesion score 0.059379217273954114 - nodes in this community are weakly interconnected._
- **Why does `MosaicFormat` connect `MosaicFormat` to `Channel`, `dng.rs`, `dng_synthetic.rs`, `decode`, `estimate.rs`, `tests/noise.rs`, `Plane`, `decode.rs`, `anscombe.rs`, `round_trip.rs`, `CfaPattern`, `prepare_frame`?**
  _High betweenness centrality (0.087) - this node is a cross-community bridge._
- **Should `Channel` be split into smaller, more focused modules?**
  _Cohesion score 0.0946969696969697 - nodes in this community are weakly interconnected._
- **Why does `MosaicError` connect `Plane` to `Channel`, `MosaicFormat`, `decode.rs`, `round_trip.rs`, `CfaPattern`?**
  _High betweenness centrality (0.086) - this node is a cross-community bridge._