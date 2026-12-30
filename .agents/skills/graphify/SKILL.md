---
name: graphify
description: >
  Use for any codebase question when graphify-out/graph.json exists, before
  grep or reading source files; for relationships between crates and modules;
  and after modifying code or changing AGENTS.md, README.md or a skill.
---

# graphify

This project keeps a knowledge graph of its code at `graphify-out/` (built with [graphify](https://github.com/safishamsi/graphify)): crates, modules, types, how they depend on each other, and the concepts from `AGENTS.md`, `README.md` and `ROADMAP.md`.

Install the CLI once with `uv tool install graphifyy` (or `pip install graphifyy` in a virtualenv). No API key is needed for queries or code updates.

Rules:

- When `graphify-out/graph.json` exists, run `graphify query "<question>"` before your first grep or source read for a codebase question, and put this rule in every subagent prompt that explores code. Use `graphify path "<A>" "<B>"` for relationships and `graphify explain "<concept>"` for one concept.
- Read `graphify-out/GRAPH_REPORT.md` only for a broad architecture review.
- After modifying code, run `graphify update .` (AST only, no API cost) and commit the changed `graphify-out/` files with the code.
- After changing `AGENTS.md`, `README.md`, `ROADMAP.md` or a skill, re-run the documentation extraction (`/graphify . --update` in an agent that has the graphify skill installed).
- Only `graph.json`, `GRAPH_REPORT.md` and `.graphify_labels.json` are committed. `graph.json` is rewritten whole on every build: a large diff is expected, not churn.
