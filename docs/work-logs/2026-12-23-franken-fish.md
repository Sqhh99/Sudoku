---
date: 2026-12-23
type: work-log
status: done
branch: Sqhh99/feat-hodoku-migration
scope: [sudoku-solver, sudoku-generator, sudoku-app]
related:
  - ../plans/2026-12-23-franken-fish.md
  - ../pull-requests/2026-12-23-franken-fish.md
  - ../benchmarks/2026-12-23-franken-fish.md
  - ../tasks/2026-12-12-hodoku-migration.md
---

# Work log: Franken and Finned Franken Fish (P1-05)

- **Date:** 2026-12-23
- **Branch:** `Sqhh99/feat-hodoku-migration` (base: `20b42f0`)
- **Commits:** see the commit that adds this file
- **Related:** [PR record](../pull-requests/2026-12-23-franken-fish.md), [plan](../plans/2026-12-23-franken-fish.md), [benchmark](../benchmarks/2026-12-23-franken-fish.md), [task list](../tasks/2026-12-12-hodoku-migration.md)

## 1. Request
> continue @docs/tasks/2026-12-12-hodoku-migration.md

No task was named, so the first recommended pick in the handoff notes was taken: `P1-05`.

## 2. Plan
As in the [plan](../plans/2026-12-23-franken-fish.md). Two additions: the soundness test runs in
parallel, and a small example measures the effect of any technique.

## 3. Files changed
| File | Change & Rationale |
| --- | --- |
| `crates/sudoku-solver/src/technique.rs`, `techniques/mod.rs` | Four techniques with HoDoKu's levels, scores and search position; two categories. |
| `crates/sudoku-solver/src/techniques/fish.rs` | `find_franken`, and a test comparing it with a brute-force reading of the definition. The existing finder is unchanged. |
| `crates/sudoku-solver/src/step.rs` | `Role::EndoFin`, so that endo fins can be drawn differently from other fins. |
| `crates/sudoku-app/src/theme.rs` | Purple for endo fins. |
| `crates/sudoku-app/src/i18n/{en,ja,zh}.rs` | Names and explanations. |
| `crates/sudoku-solver/tests/techniques.rs` | Fixtures (HoDoKu's own Franken Swordfish example, the rest mined) and `franken_geometry_and_roles`. |
| `crates/sudoku-generator/tests/fixture_miner.rs` | Keeps separate fixtures for endo fins and cannibalistic eliminations. |
| `crates/sudoku-generator/tests/solver_validity.rs` | Spreads the seeds over half of the cores; the checks are the same. |
| `crates/sudoku-generator/examples/technique_impact.rs` | Time, use and rating changes for chosen techniques. |
| `README.md`, `docs/tasks/2026-12-12-hodoku-migration.md` | Technique list and progress. |

Notation: `4 r1r9b1 c1c9b3 (r1c5) ef(r1c1)` is digit, base sets, cover sets, fins, endo fins.

## 4. Verification
- [x] `cargo test --workspace` — pass
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass (also `-p sudoku-app --features snapshot`)
- [x] `cargo fmt --all --check` — pass
- [x] `VALIDITY_PUZZLES=500` `solver_validity` (release) — pass, run on the final finder
- [x] Offscreen snapshots — a cannibalistic Franken Swordfish and a Finned Franken Swordfish with an
  endo fin, on the board in dark and light

Not checked on screen: the new names in the side panel. The Steps list could not be scrolled to
them in a snapshot. The longest Japanese name (18 characters) probably ends in an ellipsis there.

Not verified: HoDoKu itself was not run, so agreement with it rests on its source and one
example. The Japanese and Chinese names have not been checked by a native speaker.

## 5. Open items
- Franken Jellyfish waits for techniques that are off by default (`P3-02`).
- Franken fish rarely affect ratings (5 of 2,500 puzzles used one, no level changed).
