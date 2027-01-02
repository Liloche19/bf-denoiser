# AGENTS.md

bf-denoiser is a blazingly fast, non-AI denoiser for camera RAW files, written in Rust. It denoises the Bayer mosaic before demosaicing and writes a DNG that stays a real, editable RAW file. Licensed LGPL-3.0-or-later.

This file holds what every task needs. Task-specific procedures live in skills under `.agents/skills/` (listed at the end); load the one that matches your task.

## Commands

Requires Rust stable (see `rust-toolchain.toml`). The MSRV is 1.89 (`rust-version` in `Cargo.toml`), the minimum rawler 0.8 needs. In a non-interactive shell, run `. ~/.cargo/env` first if `cargo` is not found.

```sh
cargo build --workspace
cargo run -p bf-denoiser -- --help          # the `bfd` command
cargo fmt --all                          # format
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run --release -p bf-denoiser -- denoise -i in.CR3 -o out.dng   # --algo wavelet|nlbayes, --luma, --chroma, --bin [2|4]; -i also takes a pattern
cargo run --release -p bf-denoiser -- bin -i in.CR3 -o out.dng   # --factor 2|4, linear DNG
cargo run -p bf-denoiser -- convert in.CR3 -o out.dng   # no denoising
cargo run -p bf-denoiser -- noise in.CR3          # noise report
```

Before committing, run `cargo fmt --all`, then clippy with `-D warnings` and `cargo test --workspace`; all must pass. CI (`.github/workflows/ci.yml`) runs the same on every push and pull request to `dev` and `main`, and adds `cargo deny check`, rustdoc with `-D warnings` and an MSRV build on pull requests to `main`.

### Dataset tests and benchmarks

Tests that need real camera files read the dataset directory from `BFD_DATASET` (locally `~/datasets/bf-denoiser`, described by its `NOTES.md` and `index.csv`). Without it they print `skipped: BFD_DATASET is not set` and pass, which is what CI does: every CI test is synthetic. Two optional checks also need `BFD_PYTHON`, a Python with `rawpy` and `numpy` (it runs `scripts/compare_libraw.py` to compare the pixels LibRaw reads from the CR3 and from our DNG, and `scripts/check_linear_dng.py` to compare LibRaw's binned pixels from the RAW with our linear DNG), and `exiftool` on the `PATH`.

The noise dataset test compares the single-photo estimate with ground truth from the bias series and burst pairs. The quality dataset test compares denoised frames with the mean of their burst; run it in release, one series at a time if you want its tables readable. NL-Bayes is compared on a crop there; the ignored tests of the same file score it on whole frames (add `--ignored`, about 10 minutes on a Raspberry Pi 5).

```sh
BFD_DATASET=~/datasets/bf-denoiser BFD_PYTHON=~/.local/venvs/bfd-data/bin/python \
  cargo test -p bfd-io --test dataset -- --nocapture
BFD_DATASET=~/datasets/bf-denoiser \
  cargo test -p bfd-io --test noise_dataset -- --nocapture
BFD_DATASET=~/datasets/bf-denoiser \
  cargo test --release -p bfd-io --test quality_dataset -- --nocapture
cargo bench -p bfd-core                                  # split, merge, PSNR, SSIM, noise estimation, denoiser
BFD_DATASET=~/datasets/bf-denoiser cargo bench -p bfd-io # decode and DNG write
```

The README stays short: what the project is, a quick start of a few commands, links. Every command and option is documented in `docs/user-guide.md`, updated in the same pull request as the CLI. Technical documentation lives in `docs/technical/`, written for humans (load `humanizer`): what each part does, why it was designed that way, the formulas with their references, and the measured numbers. Write or update it in the same pull request as the code it describes, never as a separate catch-up task. A reader who knows Rust but not this project should understand a module from its page without reading the code first.

When a camera, a format or a dataset series is added, or a dataset test starts or stops covering one, update `docs/cameras.md` in the same pull request.

Benchmarks use criterion and run locally only; CI compiles them through clippy but never runs them.

## Layout

```
crates/
  bfd-core/   Denoising core: image planes, noise model, denoisers. No I/O, no printing.
  bfd-io/     File I/O: RAW decoding and DNG writing with rawler (LGPL-2.1), metadata passthrough.
  bfd-cli/    The `bfd` binary, a thin layer over the two crates above.
docs/            User documentation: user-guide.md (commands and options), cameras.md (supported cameras).
docs/technical/  Technical documentation: pipeline.md (start here), file-handling.md, noise-model.md, wavelet-denoiser.md, nl-bayes.md, binning.md.
scripts/         Helper scripts for local checks (compare_libraw.py, check_linear_dng.py).
.agents/skills/  Agent skills (source of truth). .claude/skills links here; OpenCode and Codex read .agents/skills.
ROADMAP.md       What comes next, milestone by milestone.
CHANGELOG.md     User-facing changes per release.
```

Later milestones add crates (`bfd-calib`, `bfd-gpu`, `bfd-capi`, `bfd-gui`); see `ROADMAP.md`.

## Design rules

- The pipeline works on the CFA mosaic split into four half-size `f32` planes (R, G1, G2, B), recombined into luminance and chrominance by default. Every denoiser implements one shared trait, so adding an algorithm never touches the CLI or I/O.
- Images are processed in overlapping tiles from the start, so multithreading and the GPU reuse the same code paths.
- The output DNG must stay a raw file: undemosaiced (unless binned), linear, no white balance, no lens correction. Copy the camera, lens and exposure metadata and the color matrices from the input; never correct vignetting ourselves.
- `unsafe` only where needed (SIMD, FFI), one operation per block, each with a `// SAFETY:` comment.
- Never commit RAW files or personal photos, and never copy them into the repo. Test datasets live outside it (default `~/datasets/bf-denoiser/`, passed to tests through `BFD_DATASET`).

## Testing (TDD)

- Code with an exact answer is written test-first (red, green, refactor): CFA split and merge, variance stabilisation and its inverse, binning, RAW to DNG round trips, metadata copying, noise estimation on synthetic images with a known noise. Add property tests for invariants.
- Denoisers are written against quality thresholds set before the code (PSNR/SSIM gains on synthetic noise, clean images left untouched, faint stars kept). The thresholds then guard every later change.
- Speed is measured with benchmarks, not tests, and run locally.

## Git

- Two long-lived branches: `main` holds the last release (stable), `dev` the next one (not yet tested by hand). Work happens on branches from `dev` named after the commit type (`feat/…`, `fix/…`, `perf/…`, `refactor/…`, `docs/…`, `chore/…`, `test/…`) and comes back through pull requests to `dev`.
- Commit messages follow Conventional Commits, `type(scope): message`, in English. CI lints them; `git config core.hooksPath .githooks` checks them locally.
- Never push to `main`. Releases are squash-merged from `dev` with a conventional title (`chore(release): …`), then tagged `vX.Y.Z` on `main`. Pushing the tag builds the binaries and publishes the GitHub release (`.github/workflows/release.yml`).

## Skills

Load the skill whose description matches the task:

- `tdd` — any new behaviour or bug fix, test-first.
- `rust-best-practices` — writing or refactoring Rust; `rust-review` — reviewing a Rust diff.
- `rust-performance` — hot loops, image kernels, SIMD, `unsafe`, release tuning.
- `ponytail` — every code change (smallest complete change); `ponytail-review`, `ponytail-audit`, `ponytail-debt` on request.
- `graphify` — codebase questions and keeping the code graph current.
- `humanizer` — any text a person reads (README, docs, release notes).
- `archify` — architecture diagrams and docs pages.
- `skill-creator` — creating or splitting skills, for example moving a procedure out of this file.
