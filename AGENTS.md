# AGENTS.md

bf-denoiser is a blazingly fast, non-AI denoiser for camera RAW files, written in Rust. It denoises the Bayer mosaic before demosaicing and writes a DNG that stays a real, editable RAW file. Licensed LGPL-3.0-or-later.

This file holds what every task needs. Task-specific procedures live in skills under `.agents/skills/` (listed at the end); load the one that matches your task.

## Commands

Requires Rust stable (see `rust-toolchain.toml`; MSRV in `Cargo.toml`). In a non-interactive shell, run `. ~/.cargo/env` first if `cargo` is not found.

```sh
cargo build --workspace
cargo run -p bfd-cli -- --help          # the `bfd` command
cargo fmt --all                          # format
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Before committing, run `cargo fmt --all`, then clippy with `-D warnings` and `cargo test --workspace`; all must pass. CI (`.github/workflows/ci.yml`) runs the same on every push and pull request to `dev` and `main`, and adds `cargo deny check`, rustdoc with `-D warnings` and an MSRV build on pull requests to `main`.

## Layout

```
crates/
  bfd-core/   Denoising core: image planes, noise model, denoisers. No I/O, no printing.
  bfd-io/     File I/O: RAW decoding, DNG writing, metadata passthrough.
  bfd-cli/    The `bfd` binary, a thin layer over the two crates above.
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
- Never commit RAW files or personal photos. Test datasets live outside the repo (default `~/datasets/bf-denoiser/`).

## Testing (TDD)

- Code with an exact answer is written test-first (red, green, refactor): CFA split and merge, variance stabilisation and its inverse, binning, RAW to DNG round trips, metadata copying, noise estimation on synthetic images with a known noise. Add property tests for invariants.
- Denoisers are written against quality thresholds set before the code (PSNR/SSIM gains on synthetic noise, clean images left untouched, faint stars kept). The thresholds then guard every later change.
- Speed is measured with benchmarks, not tests, and run locally.

## Git

- Two long-lived branches: `main` holds the last release (stable), `dev` the next one (not yet tested by hand). Work happens on branches from `dev` named after the commit type (`feat/…`, `fix/…`, `perf/…`, `refactor/…`, `docs/…`, `chore/…`, `test/…`) and comes back through pull requests to `dev`.
- Commit messages follow Conventional Commits, `type(scope): message`, in English. CI lints them; `git config core.hooksPath .githooks` checks them locally.
- Never push to `main`. Releases are squash-merged from `dev` with a conventional title (`chore(release): …`), then tagged `vX.Y.Z`.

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
