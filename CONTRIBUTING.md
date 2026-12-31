# Contributing

Thanks for helping. A few rules keep the project easy to work on, for people and for coding agents alike (agents read [AGENTS.md](AGENTS.md)).

## Workflow

1. Branch from `dev`, named after the change type: `feat/…`, `fix/…`, `perf/…`, `refactor/…`, `docs/…`, `chore/…`, `test/…`.
2. Write the test first when the behaviour has an exact answer; for a denoiser, write the quality threshold first (see AGENTS.md, Testing).
3. Before you push: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
4. Open a pull request to `dev`. CI must be green.

`main` only receives releases from `dev`.

## Commit messages

[Conventional Commits](https://www.conventionalcommits.org/): `type(scope): message`, in English, for example `feat(core): split the CFA mosaic into four planes`. Types: `feat`, `fix`, `perf`, `refactor`, `docs`, `test`, `chore`, `ci`, `build`, `style`, `revert`.

To check them locally, enable the hook once:

```sh
git config core.hooksPath .githooks
```

## Test data

Never commit RAW files or personal photos. Keep datasets outside the repository; tests that need one read its path from `BFD_DATASET` and skip without it (see AGENTS.md).

## License

By contributing, you agree that your contributions are licensed under LGPL-3.0-or-later.
