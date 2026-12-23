---
date: 2026-12-23
type: pull-request
status: ready
branch: feat-grouped-chains
scope: [sudoku-solver, sudoku-app]
related:
  - ../plans/2026-12-23-grouped-nice-loop.md
  - ../work-logs/2026-12-23-grouped-nice-loop.md
  - ../benchmarks/2026-12-23-grouped-nice-loop.md
---

# PR: feat(solver): add Grouped Nice Loop / AIC

- **Date:** 2026-12-23
- **Branch:** `feat-grouped-chains` → `Sqhh99/feat-hodoku-migration` (base: `1ae7692`)
- **Related records:** [plan](../plans/2026-12-23-grouped-nice-loop.md), [work log](../work-logs/2026-12-23-grouped-nice-loop.md), [benchmark](../benchmarks/2026-12-23-grouped-nice-loop.md)

## Related
Completes `P1-06` in the [HoDoKu task list](../tasks/2026-12-12-hodoku-migration.md). Stacked on PR #28; merge that one first.

## What changed
- **New technique:** Grouped Nice Loop / AIC (Unfair, 300). Its chains can pass through groups: two or three candidates of one digit where a box and a line cross. Score, level and search position follow HoDoKu.
- **Board:** each group has an outline in the colour of its role, and arrows run between the closest candidates.
- **Existing chains:** the shared search missed valid chains when its first path to an end repeated a candidate. It now avoids repeats while searching, so X-Chain, XY-Chain and Nice Loop / AIC find slightly more steps.
- **API:** `Link` connects `Node`s (a digit and one or more cells) instead of single candidates.
- **Tests:** a new test checks every link of every chain technique against the grid.

## Type of change
- [ ] Bug fix
- [x] New feature
- [ ] Performance or refactoring (no behavior change intended)
- [ ] Docs, CI, or build only

## Risks & Compatibility
- **Ratings:** 31 of 1,000 random puzzles used the technique and none changed level.
- Listing every step takes about 2 % longer; solving time shows no measurable change.
- ALS nodes inside chains are left out: HoDoKu has them off by default when solving. One of its two grouped regression examples needs them.
- No change to settings or saved games.

## How it was tested
- [x] `cargo test --workspace` — pass
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass (also `-p sudoku-app --features snapshot --all-targets`)
- [x] `cargo fmt --all --check` — pass
- [x] `VALIDITY_PUZZLES=500` `solver_validity` (release) — pass
- [x] HoDoKu's other grouped example gives exactly the same eliminations
- [x] Offscreen snapshots of a grouped loop and a grouped AIC, dark and light, and of the side panel in English, Japanese and Chinese

## Checklist
- [x] Verified scope boundaries and open items are documented
- [x] New user-facing strings (including technique names/explanations) are added to all three locales: `crates/sudoku-app/src/i18n/{en,ja,zh}.rs` (Japanese and Chinese not checked by a native speaker)
- [x] Solver/core changes pass `VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity` (run with 500)
- [x] UI changes are verified visually (interactive run or `--features snapshot` before/after screenshots)
- [ ] Changes to `settings.txt` or saved game / history formats preserve backward compatibility (or document the migration explicitly) — N/A, no format changes
- [x] Matching task list in `docs/tasks/` and `README.md` are updated
- [x] AI disclosure: Yes — the code, tests, translations and records were written with AI assistance and verified with the checks above.
