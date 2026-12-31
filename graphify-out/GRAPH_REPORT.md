# Graph Report - bf-denoiser  (2026-12-31)

## Corpus Check
- 33 files · ~16,243 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 6 file(s) not represented in the graph (top: .toml 4, (none) 2)

## Summary
- 414 nodes · 916 edges · 19 communities (15 shown, 4 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 38 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `3fa515e3`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- ci.yml
- MosaicError
- dng.rs
- AGENTS.md
- MosaicFormat
- dng_synthetic.rs
- dataset.rs
- burst.rs
- main.rs
- Changelog
- extends
- Plane
- decode.rs
- bfd-io
- convert.rs
- round_trip.rs
- compare_libraw.py

## God Nodes (most connected - your core abstractions)
1. `MosaicError` - 38 edges
2. `MosaicFormat` - 31 edges
3. `Plane` - 30 edges
4. `Mosaic` - 29 edges
5. `write_dng()` - 29 edges
6. `CfaPattern` - 28 edges
7. `decode()` - 25 edges
8. `Channel` - 17 edges
9. `OutputBits` - 15 edges
10. `synthetic_mosaic()` - 15 edges

## Surprising Connections (you probably didn't know these)
- `missing_file_is_a_decode_error_naming_the_path()` --calls--> `decode()`  [INFERRED]
  crates/bfd-io/tests/decode_errors.rs → crates/bfd-io/src/decode.rs
- `text_file_is_an_error_without_panicking()` --calls--> `decode()`  [INFERRED]
  crates/bfd-io/tests/decode_errors.rs → crates/bfd-io/src/decode.rs
- `convert()` --calls--> `decode()`  [INFERRED]
  crates/bfd-cli/src/main.rs → crates/bfd-io/src/decode.rs
- `convert()` --calls--> `write_dng()`  [INFERRED]
  crates/bfd-cli/src/main.rs → crates/bfd-io/src/dng.rs
- `write_input()` --calls--> `write_dng()`  [INFERRED]
  crates/bfd-cli/tests/convert.rs → crates/bfd-io/src/dng.rs

## Import Cycles
- 1-file cycle: `crates/bfd-core/src/planes.rs -> crates/bfd-core/src/planes.rs`
- 2-file cycle: `crates/bfd-io/src/decode.rs -> crates/bfd-io/src/lib.rs -> crates/bfd-io/src/decode.rs`
- 2-file cycle: `crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/planes.rs -> crates/bfd-core/src/mosaic.rs`
- 2-file cycle: `crates/bfd-core/src/burst.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/burst.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/noise.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/quality.rs -> crates/bfd-core/src/lib.rs`
- 3-file cycle: `crates/bfd-core/src/burst.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/burst.rs`
- 3-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/noise.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs`
- 3-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/planes.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs`
- 3-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/quality.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs`
- 3-file cycle: `crates/bfd-io/src/decode.rs -> crates/bfd-io/src/lib.rs -> crates/bfd-io/src/dng.rs -> crates/bfd-io/src/decode.rs`
- 4-file cycle: `crates/bfd-core/src/burst.rs -> crates/bfd-core/src/planes.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/burst.rs`
- 4-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/noise.rs -> crates/bfd-core/src/planes.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs`
- 4-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/quality.rs -> crates/bfd-core/src/planes.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs`

## Communities (19 total, 4 thin omitted)

### Community 0 - "ci.yml"
Cohesion: 0.06
Nodes (38): name, runs-on, steps, name, permissions, runs-on, steps, concurrency (+30 more)

### Community 1 - "MosaicError"
Cohesion: 0.07
Nodes (31): Channel, .ALL, channel_at_matches_all_cfa_tiles(), B, G1, G2, R, merge_converts_planes_rounding_and_clamping() (+23 more)

### Community 2 - "dng.rs"
Cohesion: 0.07
Nodes (15): cfa_name(), frame_black_levels(), MAX_BIT_DEPTH, max_sample(), Metadata, MIN_LJPEG_BIT_DEPTH, mismatch(), prepare_frame() (+7 more)

### Community 3 - "AGENTS.md"
Cohesion: 0.07
Nodes (24): Commands, Dataset tests and benchmarks, Design rules, Git, Layout, Skills, Testing (TDD), Commit messages (+16 more)

### Community 4 - "MosaicFormat"
Cohesion: 0.13
Nodes (19): format_12bit(), max_sample_for(), Mosaic, mosaic_format_error_messages_name_values(), mosaic_format_exposes_its_fields(), mosaic_format_max_sample_covers_edge_bit_depths(), mosaic_format_rejects_bad_bit_depth(), mosaic_format_rejects_white_level_above_max_sample() (+11 more)

### Community 5 - "dng_synthetic.rs"
Cohesion: 0.16
Nodes (26): CfaPattern, Bggr, Gbrg, Grbg, Rggb, write_dng(), bit_depths_outside_supported_range_are_unsupported(), deeper_mosaic_than_metadata_is_accepted_and_preserved() (+18 more)

### Community 6 - "dataset.rs"
Cohesion: 0.23
Nodes (17): dataset(), first_raw(), raws(), accumulate_g1(), burst_average_reduces_temporal_noise(), cr3_to_dng_16_bits(), cr3_to_dng_keeps_pixels_and_levels(), difference_std() (+9 more)

### Community 7 - "burst.rs"
Cohesion: 0.35
Nodes (8): burst_average_finish_without_frames_is_error(), burst_average_means_three_frames_with_different_black_levels(), burst_average_rejects_cfa_mismatch(), burst_average_rejects_size_mismatch(), BurstAverage, BurstShape, format(), mosaic()

### Community 8 - "main.rs"
Cohesion: 0.08
Nodes (19): Cli, Command, Convert, convert(), main(), parse_bits(), first_raw(), main() (+11 more)

### Community 13 - "Plane"
Cohesion: 0.09
Nodes (37): main(), MOSAIC_HEIGHT, MOSAIC_WIDTH, PLANE_HEIGHT, PLANE_WIDTH, synthetic_mosaic(), synthetic_plane(), f64_to_f32() (+29 more)

### Community 14 - "decode.rs"
Cohesion: 0.12
Nodes (14): bits_for(), black_levels(), cfa_pattern(), cfa_pattern_from(), CropArea, decode(), decode_error(), ifd_tags() (+6 more)

### Community 15 - "bfd-io"
Cohesion: 0.67
Nodes (3): bfd-cli, bfd-core, bfd-io

### Community 16 - "convert.rs"
Cohesion: 0.35
Nodes (8): convert(), convert_bits_16_shifts_losslessly(), convert_rejects_other_bit_depths(), convert_writes_an_identical_dng(), missing_input_is_an_error_not_a_panic(), refuses_to_overwrite_its_input(), synthetic_mosaic(), write_input()

### Community 17 - "round_trip.rs"
Cohesion: 0.44
Nodes (7): cfa_pattern(), even_size(), format(), format_and_size(), max_sample_for(), mosaic_case(), MosaicCase

### Community 18 - "compare_libraw.py"
Cohesion: 0.50
Nodes (3): check_equal(), fail(), main()

## Knowledge Gaps
- **34 isolated node(s):** `bfd-cli`, `Convert`, `bfd-core`, `R`, `G1` (+29 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 138 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **4 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `MosaicError` connect `MosaicError` to `MosaicFormat`, `dng_synthetic.rs`, `burst.rs`, `Plane`, `decode.rs`, `round_trip.rs`?**
  _High betweenness centrality (0.133) - this node is a cross-community bridge._
- **Are the 15 inferred relationships involving `write_dng()` (e.g. with `convert()` and `write_input()`) actually correct?**
  _`write_dng()` has 15 INFERRED edges - model-reasoned connections that need verification._
- **What connects `bfd-cli`, `Convert`, `bfd-core` to the rest of the system?**
  _34 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `ci.yml` be split into smaller, more focused modules?**
  _Cohesion score 0.059379217273954114 - nodes in this community are weakly interconnected._
- **Why does `CfaPattern` connect `dng_synthetic.rs` to `MosaicError`, `dng.rs`, `MosaicFormat`, `dataset.rs`, `burst.rs`, `Plane`, `decode.rs`, `convert.rs`, `round_trip.rs`?**
  _High betweenness centrality (0.100) - this node is a cross-community bridge._
- **Should `MosaicError` be split into smaller, more focused modules?**
  _Cohesion score 0.06565656565656566 - nodes in this community are weakly interconnected._
- **Why does `MosaicFormat` connect `MosaicFormat` to `MosaicError`, `dng.rs`, `dng_synthetic.rs`, `burst.rs`, `Plane`, `decode.rs`, `convert.rs`, `round_trip.rs`?**
  _High betweenness centrality (0.080) - this node is a cross-community bridge._