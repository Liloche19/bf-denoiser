# Graph Report - bf-denoiser  (2027-01-01)

## Corpus Check
- 50 files · ~40,848 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 6 file(s) not represented in the graph (top: .toml 4, (none) 2)

## Summary
- 796 nodes · 2005 edges · 26 communities (20 shown, 6 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 98 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `f78337f4`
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
- Error
- Changelog
- extends
- Plane
- decode.rs
- bfd-io
- NoiseModel
- wavelet.rs
- compare_libraw.py
- Metadata
- cfa_pattern
- write_dng_with_options
- bfd-cli/tests/denoise.rs
- Planes
- bfd-cli/src/denoise.rs
- white.rs

## God Nodes (most connected - your core abstractions)
1. `Planes` - 50 edges
2. `Mosaic` - 44 edges
3. `decode()` - 43 edges
4. `Plane` - 43 edges
5. `MosaicFormat` - 39 edges
6. `Channel` - 38 edges
7. `MosaicError` - 38 edges
8. `CfaPattern` - 37 edges
9. `write_dng()` - 29 edges
10. `estimate_noise()` - 25 edges

## Surprising Connections (you probably didn't know these)
- `Command` --references--> `DenoiseArgs`  [INFERRED]
  crates/bfd-cli/src/main.rs → crates/bfd-cli/src/denoise.rs
- `denoise_file()` --calls--> `decode()`  [INFERRED]
  crates/bfd-cli/src/denoise.rs → crates/bfd-io/src/decode.rs
- `denoise_file()` --calls--> `write_dng_with_options()`  [INFERRED]
  crates/bfd-cli/src/denoise.rs → crates/bfd-io/src/dng.rs
- `convert()` --calls--> `decode()`  [INFERRED]
  crates/bfd-cli/src/main.rs → crates/bfd-io/src/decode.rs
- `convert()` --calls--> `write_dng_with_options()`  [INFERRED]
  crates/bfd-cli/src/main.rs → crates/bfd-io/src/dng.rs

## Import Cycles
- 1-file cycle: `crates/bfd-core/src/planes.rs -> crates/bfd-core/src/planes.rs`
- 2-file cycle: `crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/planes.rs -> crates/bfd-core/src/mosaic.rs`
- 2-file cycle: `crates/bfd-io/src/decode.rs -> crates/bfd-io/src/lib.rs -> crates/bfd-io/src/decode.rs`
- 2-file cycle: `crates/bfd-core/src/estimate.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/estimate.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/model.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/noise.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/quality.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/wavelet.rs -> crates/bfd-core/src/lib.rs`
- 2-file cycle: `crates/bfd-core/src/burst.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/burst.rs`
- 3-file cycle: `crates/bfd-core/src/denoise.rs -> crates/bfd-core/src/model.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/denoise.rs`
- 3-file cycle: `crates/bfd-core/src/estimate.rs -> crates/bfd-core/src/model.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/estimate.rs`
- 3-file cycle: `crates/bfd-core/src/estimate.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/estimate.rs`
- 3-file cycle: `crates/bfd-core/src/estimate.rs -> crates/bfd-core/src/noise.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/estimate.rs`
- 3-file cycle: `crates/bfd-core/src/burst.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs -> crates/bfd-core/src/burst.rs`
- 3-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/model.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs`
- 3-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/noise.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs`
- 3-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/planes.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs`
- 3-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/quality.rs -> crates/bfd-core/src/mosaic.rs -> crates/bfd-core/src/lib.rs`
- 3-file cycle: `crates/bfd-core/src/lib.rs -> crates/bfd-core/src/wavelet.rs -> crates/bfd-core/src/model.rs -> crates/bfd-core/src/lib.rs`

## Communities (26 total, 6 thin omitted)

### Community 0 - "ci.yml"
Cohesion: 0.06
Nodes (38): name, runs-on, steps, name, permissions, runs-on, steps, concurrency (+30 more)

### Community 1 - "decode"
Cohesion: 0.07
Nodes (59): decode(), dataset(), first_raw(), raws(), accumulate_g1(), burst_average_reduces_temporal_noise(), cr2_decodes_with_its_levels(), cr2_to_dng_keeps_pixels_and_levels() (+51 more)

### Community 2 - "dng.rs"
Cohesion: 0.09
Nodes (6): MAX_BIT_DEPTH, MIN_LJPEG_BIT_DEPTH, PREVIEW_JPEG_QUALITY, remove_unsafe_makernotes(), SYNTHETIC_MAKE, SYNTHETIC_MODEL

### Community 3 - "AGENTS.md"
Cohesion: 0.06
Nodes (30): Commands, Dataset tests and benchmarks, Design rules, Git, Layout, Skills, Testing (TDD), Commit messages (+22 more)

### Community 4 - "MosaicFormat"
Cohesion: 0.05
Nodes (60): burst_average_finish_without_frames_is_error(), burst_average_means_three_frames_with_different_black_levels(), burst_average_rejects_cfa_mismatch(), burst_average_rejects_size_mismatch(), BurstAverage, BurstShape, format(), mosaic() (+52 more)

### Community 5 - "dng_synthetic.rs"
Cohesion: 0.13
Nodes (29): parse_bits(), DngOptions, OutputBits, Original, Sixteen, PreviewMode, Embedded, None (+21 more)

### Community 6 - "convert.rs"
Cohesion: 0.33
Nodes (9): convert(), convert_bits_16_shifts_losslessly(), convert_no_preview_writes_a_valid_dng(), convert_rejects_other_bit_depths(), convert_writes_an_identical_dng(), missing_input_is_an_error_not_a_panic(), refuses_to_overwrite_its_input(), synthetic_mosaic() (+1 more)

### Community 7 - "estimate.rs"
Cohesion: 0.05
Nodes (66): Cli, Command, Convert, Denoise, Noise, convert(), estimate_raw_noise(), main() (+58 more)

### Community 8 - "Error"
Cohesion: 0.25
Nodes (6): Error, Decode, Mismatch, Mosaic, Unsupported, Write

### Community 13 - "Plane"
Cohesion: 0.06
Nodes (54): main(), MOSAIC_HEIGHT, MOSAIC_WIDTH, PLANE_HEIGHT, PLANE_WIDTH, synthetic_mosaic(), synthetic_plane(), ceil_to_usize() (+46 more)

### Community 14 - "decode.rs"
Cohesion: 0.15
Nodes (12): bits_for(), black_levels(), decode_error(), extend_cr3_active_area(), has_masked_border(), masked_black_levels(), masked_mosaic(), mosaic_format() (+4 more)

### Community 15 - "bfd-io"
Cohesion: 1.00
Nodes (3): bfd-cli, bfd-core, bfd-io

### Community 16 - "NoiseModel"
Cohesion: 0.09
Nodes (20): coordinate(), MODELS, MOSAIC_HEIGHT, MOSAIC_WIDTH, noisy_planes(), PLANE_HEIGHT, PLANE_WIDTH, main() (+12 more)

### Community 17 - "wavelet.rs"
Cohesion: 0.06
Nodes (42): add_region(), apply_hadamard(), ChannelParams, CLIPPED, default_wavelet_uses_documented_strengths(), difference(), Engine, hadamard_exact_small_integers() (+34 more)

### Community 18 - "compare_libraw.py"
Cohesion: 0.50
Nodes (3): check_equal(), fail(), main()

### Community 21 - "write_dng_with_options"
Cohesion: 0.16
Nodes (13): CropArea, mosaic_area(), cfa_name(), frame_black_levels(), max_sample(), Metadata, mismatch(), prepare_frame() (+5 more)

### Community 22 - "bfd-cli/tests/denoise.rs"
Cohesion: 0.16
Nodes (29): clean_planes(), NOISE_MODELS, smooth_ramp(), synthetic_scene(), write_input(), assert_failure(), assert_success(), decoded_mosaic() (+21 more)

### Community 23 - "Planes"
Cohesion: 0.11
Nodes (26): mean_squared_error(), plane(), plane_data_mut_allows_editing(), Planes, planes_new_exposes_planes_and_common_size(), planes_new_rejects_mismatched_sizes(), add_noise(), clipped_pixels_pass_through() (+18 more)

### Community 24 - "bfd-cli/src/denoise.rs"
Cohesion: 0.11
Nodes (31): Algo, Wavelet, denoise_file(), DenoiseArgs, directory_outputs_replace_extensions(), dng_file_name(), dng_file_name_handles_missing_extensions_and_brackets(), duplicate_output_names_are_rejected_naming_both_inputs() (+23 more)

### Community 25 - "white.rs"
Cohesion: 0.13
Nodes (33): add(), add_above(), ceil_three_quarters(), channel_histograms(), channel_histograms_count_the_active_area_per_channel(), channel_spike(), combed_histogram_has_no_saturation_spike(), empty_histograms() (+25 more)

## Knowledge Gaps
- **49 isolated node(s):** `Wavelet`, `File`, `Pattern`, `Directory`, `NotDirectory` (+44 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 209 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **6 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Mosaic` connect `MosaicFormat` to `decode`, `dng.rs`, `dng_synthetic.rs`, `convert.rs`, `estimate.rs`, `Plane`, `decode.rs`, `NoiseModel`, `write_dng_with_options`, `bfd-cli/tests/denoise.rs`, `bfd-cli/src/denoise.rs`?**
  _High betweenness centrality (0.098) - this node is a cross-community bridge._
- **Are the 26 inferred relationships involving `decode()` (e.g. with `denoise_file()` and `convert()`) actually correct?**
  _`decode()` has 26 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Wavelet`, `File`, `Pattern` to the rest of the system?**
  _49 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `ci.yml` be split into smaller, more focused modules?**
  _Cohesion score 0.059379217273954114 - nodes in this community are weakly interconnected._
- **Why does `Channel` connect `estimate.rs` to `decode`, `MosaicFormat`, `Plane`, `NoiseModel`, `wavelet.rs`, `bfd-cli/tests/denoise.rs`, `Planes`, `white.rs`?**
  _High betweenness centrality (0.092) - this node is a cross-community bridge._
- **Should `decode` be split into smaller, more focused modules?**
  _Cohesion score 0.07191316146540028 - nodes in this community are weakly interconnected._
- **Why does `CfaPattern` connect `MosaicFormat` to `decode`, `dng.rs`, `dng_synthetic.rs`, `convert.rs`, `estimate.rs`, `Plane`, `decode.rs`, `NoiseModel`, `cfa_pattern`, `write_dng_with_options`, `bfd-cli/tests/denoise.rs`, `white.rs`?**
  _High betweenness centrality (0.085) - this node is a cross-community bridge._