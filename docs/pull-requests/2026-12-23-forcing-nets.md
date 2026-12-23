---
date: 2026-12-23
type: pull-request
status: ready
branch: feat-forcing-nets
scope: [sudoku-solver, sudoku-generator, sudoku-app]
related:
  - ../plans/2026-12-23-forcing-nets.md
  - ../work-logs/2026-12-23-forcing-nets.md
  - ../benchmarks/2026-12-23-forcing-nets.md
---

# PR: feat(solver): split Forcing Chain and Forcing Net and show their reasoning

- **Date:** 2026-12-23
- **Branch:** `feat-forcing-nets` → `feat-grouped-chains` (base: `62cb2e0`)
- **Related records:** [plan](../plans/2026-12-23-forcing-nets.md), [work log](../work-logs/2026-12-23-forcing-nets.md), [benchmark](../benchmarks/2026-12-23-forcing-nets.md)

## Related
Completes `P1-07` in the [HoDoKu task list](../tasks/2026-12-12-hodoku-migration.md). Stacked on PR #29, which is stacked on PR #28; merge those first.

## What changed
- **Two techniques instead of one:** Forcing Chain (Extreme, 500) and Forcing Net (Extreme, 700), as in HoDoKu. In a chain every conclusion has a single cause. A net is reported only for results that no chain proves.
- **The reasoning is shown:** a forcing step used to show only its assumption. It now draws every link on the board and lists its branches in the side panel.
- **Shortest proof first:** each result is listed once per technique, with the shortest proof found. Plain singles are left out.
- **Nets no longer use naked and hidden pairs**, as in HoDoKu.
- **Tests:** a new test replays every forcing step on the fixtures from its links alone, and checks that chains need only single causes and nets do not.

## Type of change
- [ ] Bug fix
- [x] New feature
- [ ] Performance or refactoring (no behavior change intended)
- [ ] Docs, CI, or build only

## Risks & Compatibility
- **Scores rise for the hardest puzzles**, for example from 23,026 to 36,012. The number of puzzles per level is unchanged over 3,000 random puzzles; one of them needed a net.
- Six very hard puzzles need Brute Force 26 times instead of 25.
- Listing every step takes slightly less time (11.7 → 10.5 s for 1,000 puzzles). Solving takes slightly more (2.62 → 2.84 s for 3,000), and the slowest solve went from 47 to 71 ms.
- Long nets are dense on the board.
- No change to settings or saved games.

## How it was tested
- [x] `cargo test --workspace` — pass
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass (also `-p sudoku-app --features snapshot --all-targets`)
- [x] `cargo fmt --all --check` — pass
- [x] `VALIDITY_PUZZLES=500` `solver_validity` (release) — pass
- [x] Offscreen snapshots of a branching chain and a net with 43 links on the board, and of nets in the step list in English, Japanese and Chinese
- [ ] Comparison with HoDoKu's own output — not done: its sources contain no forcing examples, and HoDoKu was not run

## Checklist
- [x] Verified scope boundaries and open items are documented
- [x] New user-facing strings (including technique names/explanations) are added to all three locales: `crates/sudoku-app/src/i18n/{en,ja,zh}.rs` (Japanese and Chinese not checked by a native speaker)
- [x] Solver/core changes pass `VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity` (run with 500)
- [x] UI changes are verified visually (interactive run or `--features snapshot` before/after screenshots)
- [ ] Changes to `settings.txt` or saved game / history formats preserve backward compatibility (or document the migration explicitly) — N/A, no format changes
- [x] Matching task list in `docs/tasks/` and `README.md` are updated
- [x] AI disclosure: Yes — the code, tests, translations and records were written with AI assistance and verified with the checks above.
