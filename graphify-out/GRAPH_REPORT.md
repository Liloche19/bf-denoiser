# Graph Report - bf-denoiser  (2026-12-30)

## Corpus Check
- 16 files · ~2,321 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 6 file(s) not represented in the graph (top: .toml 4, (none) 2)

## Summary
- 83 nodes · 76 edges · 18 communities (8 shown, 10 thin omitted)
- Extraction: 100% EXTRACTED · 0% INFERRED · 0% AMBIGUOUS
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `0dc6d1da`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- release-gate
- steps
- ci.yml
- bf-denoiser
- Contributing
- AGENTS.md
- on
- Roadmap
- main.rs
- Changelog
- extends
- bfd-cli
- bfd-core
- bfd-io

## God Nodes (most connected - your core abstractions)
1. `steps` - 5 edges
2. `release-gate` - 5 edges
3. `steps` - 5 edges
4. `on` - 4 edges
5. `jobs` - 4 edges
6. `check` - 4 edges
7. `with` - 4 edges
8. `commits` - 4 edges
9. `concurrency` - 3 edges
10. `uses` - 3 edges

## Surprising Connections (you probably didn't know these)
- None detected - all connections are within the same source files.

## Import Cycles
- None detected.

## Communities (18 total, 10 thin omitted)

### Community 0 - "release-gate"
Cohesion: 0.18
Nodes (11): name, runs-on, name, runs-on, jobs, check, commits, release-gate (+3 more)

### Community 1 - "steps"
Cohesion: 0.24
Nodes (11): steps, steps, RUSTDOCFLAGS, steps, env, name, run, uses (+3 more)

### Community 2 - "ci.yml"
Cohesion: 0.22
Nodes (8): concurrency, cancel-in-progress, group, env, CARGO_TERM_COLOR, name, permissions, contents

### Community 3 - "bf-denoiser"
Cohesion: 0.25
Nodes (6): bf-denoiser, Contributing, Layout, License, Stack, Usage

### Community 4 - "Contributing"
Cohesion: 0.29
Nodes (5): Commit messages, Contributing, License, Test data, Workflow

### Community 5 - "AGENTS.md"
Cohesion: 0.29
Nodes (6): Commands, Design rules, Git, Layout, Skills, Testing (TDD)

### Community 6 - "on"
Cohesion: 0.33
Nodes (6): on, pull_request, push, workflow_dispatch, branches, branches

### Community 7 - "Roadmap"
Cohesion: 0.33
Nodes (6): Later, optional, Next releases, Roadmap, v0.1.0: first working denoiser, v0.2.0: best quality, v0.3.0: speed

## Knowledge Gaps
- **4 isolated node(s):** `@commitlint/config-conventional`, `bfd-cli`, `bfd-core`, `bfd-io`
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 53 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **10 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `jobs` connect `release-gate` to `ci.yml`?**
  _High betweenness centrality (0.110) - this node is a cross-community bridge._
- **What connects `@commitlint/config-conventional`, `bfd-cli`, `bfd-core` to the rest of the system?**
  _4 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Why does `release-gate` connect `release-gate` to `steps`?**
  _High betweenness centrality (0.054) - this node is a cross-community bridge._
- **Why does `on` connect `on` to `ci.yml`?**
  _High betweenness centrality (0.049) - this node is a cross-community bridge._