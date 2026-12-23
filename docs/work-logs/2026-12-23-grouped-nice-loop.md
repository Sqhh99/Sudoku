---
date: 2026-12-23
type: work-log
status: done
branch: feat-grouped-chains
scope: [sudoku-solver, sudoku-app]
related:
  - ../plans/2026-12-23-grouped-nice-loop.md
  - ../pull-requests/2026-12-23-grouped-nice-loop.md
  - ../benchmarks/2026-12-23-grouped-nice-loop.md
  - ../tasks/2026-12-12-hodoku-migration.md
---

# Work log: Grouped Nice Loop / Grouped AIC (P1-06)

- **Date:** 2026-12-23
- **Branch:** `feat-grouped-chains` (base: `1ae7692`, stacked on PR #28)
- **Commits:** see the commit that adds this file
- **Related:** [PR record](../pull-requests/2026-12-23-grouped-nice-loop.md), [plan](../plans/2026-12-23-grouped-nice-loop.md), [benchmark](../benchmarks/2026-12-23-grouped-nice-loop.md), [task list](../tasks/2026-12-12-hodoku-migration.md)

## 1. Request
> You can continue development on a new branch. @docs/tasks/2026-12-12-hodoku-migration.md

> pr

No task was named, so the first recommended pick in the handoff notes was taken: `P1-06`.

## 2. Plan
As in the [plan](../plans/2026-12-23-grouped-nice-loop.md), with one addition. The search used to
drop a chain with repeated nodes only once it was complete, which hid other chains to the same end.
It now avoids repeats while searching. Without this, HoDoKu's own example was missed. X-Chain,
XY-Chain and Nice Loop / AIC share the search and find slightly more steps as well.

## 3. Files changed
| File | Change & Rationale |
| --- | --- |
| `crates/sudoku-solver/src/step.rs`, `lib.rs` | `Node`: a digit and one or more cells. `Link` connects nodes instead of candidates. |
| `crates/sudoku-solver/src/techniques/chains.rs` | Group nodes, `grouped_nice_loop`, and repeats avoided during the search. |
| `crates/sudoku-solver/src/techniques/{single_digit,wings}.rs` | Adapted to `Node`. |
| `crates/sudoku-solver/src/technique.rs`, `techniques/mod.rs` | The technique, with HoDoKu's level, score and search position. |
| `crates/sudoku-app/src/ui/board.rs` | A capsule around each group in the colour of its role; arrows run between the closest candidates. |
| `crates/sudoku-app/src/i18n/{en,ja,zh}.rs` | Name and explanation. |
| `crates/sudoku-solver/tests/techniques.rs` | Fixtures (HoDoKu's example, two mined chains, two loops) and `chain_links_follow_from_the_grid`, which checks every link of every chain technique against the grid. |
| `README.md`, `docs/tasks/2026-12-12-hodoku-migration.md` | Technique list and progress. |

Notation: `(6)r2c9 = (6)r2c56 - (6)r13c4 = (6)r6c4`; `r2c56` and `r13c4` are groups.

## 4. Verification
- [x] `cargo test --workspace` — pass
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass (also `-p sudoku-app --features snapshot`)
- [x] `cargo fmt --all --check` — pass
- [x] `VALIDITY_PUZZLES=500` `solver_validity` (release) — pass, run on the final solver
- [x] All steps of the existing techniques on 12 puzzles were identical after the move to `Node`,
  before the search itself was changed
- [x] Offscreen snapshots — a loop and an AIC with groups in a row and a column; dark and light;
  side panel in English, Japanese and Chinese

In the side panel, the English and Japanese names end in an ellipsis while the "Previewing" badge
is shown.

Not verified: HoDoKu itself was not run. The Japanese and Chinese texts have not been checked by a
native speaker.

## 5. Open items
- HoDoKu's other grouped regression example (`:0709:`) needs ALS nodes inside the chain, which
  HoDoKu leaves off by default when solving. They are not implemented.
- Ends of a chain may be groups here, while HoDoKu reports such steps as discontinuous loops, so
  the notation can differ.
