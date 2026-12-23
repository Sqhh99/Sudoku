---
date: 2026-12-23
type: work-log
status: done
branch: feat-expert-techniques
scope: [sudoku-solver, sudoku-generator, sudoku-app]
related:
  - ../plans/2026-12-23-expert-techniques.md
  - ../pull-requests/2026-12-23-expert-techniques.md
  - ../benchmarks/2026-12-23-expert-techniques.md
  - ../tasks/2026-12-12-hodoku-migration.md
---

# Work log: Expert techniques, off by default (P1-08, P4-01 to P4-05)

- **Date:** 2026-12-23
- **Branch:** `feat-expert-techniques`
- **Commits:** see the commit that adds this file
- **Related:** [PR record](../pull-requests/2026-12-23-expert-techniques.md), [plan](../plans/2026-12-23-expert-techniques.md), [benchmark](../benchmarks/2026-12-23-expert-techniques.md), [task list](../tasks/2026-12-12-hodoku-migration.md)

## 1. Request
> I have merged all the PRs. Please go ahead and complete the remaining tasks—you can submit the
> changes in multiple batches if a single submission would be too large. From now on, there's no
> need to check with me again after finishing each part.

This is the first batch: the remaining solver techniques.

## 2. Plan
As in the [plan](../plans/2026-12-23-expert-techniques.md).

## 3. Files changed
| File | Change & Rationale |
| --- | --- |
| `crates/sudoku-solver/src/technique.rs` | 36 techniques marked `off`; `enabled_by_default()`; two mutant categories. |
| `crates/sudoku-solver/src/solver.rs` | `SolverConfig::listed` and `SolverConfig::only`. |
| `crates/sudoku-solver/src/techniques/fish.rs` | Basic fish up to size 7; a general search for Franken, mutant and Kraken fish. |
| `crates/sudoku-solver/src/techniques/forcing.rs` | Kraken fish on top of the forcing tables. |
| `crates/sudoku-solver/src/techniques/als.rs` | Death Blossom. |
| `crates/sudoku-solver/src/techniques/templates.rs` | New: Template Set and Template Delete. |
| `crates/sudoku-solver/src/techniques/single_digit.rs` | The two dual patterns. |
| `crates/sudoku-app/src/i18n/{en,ja,zh}.rs` | Names and explanations. |
| `crates/sudoku-solver/tests/` | 87 mined fixtures; Franken and mutant fish compared with their definition. |
| `crates/sudoku-generator/tests/solver_validity.rs` | Also checks the techniques that are off, in one state of four because they are slow. |
| `crates/sudoku-generator/examples/technique_cost.rs` | New: time per technique. |

## 4. Verification
- [x] `cargo test --workspace` — pass
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass
- [x] `cargo fmt --all --check` — pass
- [x] `VALIDITY_PUZZLES=500` `solver_validity` (release) — pass, every new technique occurred
- [x] Offscreen snapshot of a Death Blossom: stem, two petals, links and eliminations

**Comparison with HoDoKu** (a copy built from `HoDoKu/src` with JDK 17 in a temporary directory):
- Catalogue: level, score, search order and default state of all 91 of its techniques match.
- Ratings of 1,000 random minimal puzzles: the same level for 962. Most of the others swap Unfair
  and Extreme; scores differ more often, because equal steps are taken in another order.
- Every elimination per technique: Franken fish of size 2–4 match exactly (37 positions), mutant
  fish of size 2 and 3 too (114 positions).
- Kraken fish first missed half of what HoDoKu finds in Type 1, because chains were not followed
  past a contradiction. Fixed; now nothing HoDoKu finds is missing (1,299 in Type 1, 1,559 in
  Type 2).
- Death Blossom: 294 in common, 7 only in each program. Our almost locked sets have at most five
  cells.

The final code passed the soundness run again with 200 puzzles.

Not verified: fish of size 5–7 and the duals were not compared with HoDoKu. The Japanese and Chinese texts have not been checked by a native speaker.

## 5. Open items
- Until `P3-02`, only Death Blossom is visible in the app (in the Steps tab).
- The largest finned mutant fish may hit the cap on the search and then miss some fish.
- Kraken fish follow HoDoKu's defaults: basic and Franken, up to size 4, two fins, no endo fins.
