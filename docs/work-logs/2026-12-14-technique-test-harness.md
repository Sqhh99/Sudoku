---
date: 2026-12-14
type: work-log
status: done
branch: test-coverage
scope: [sudoku-solver, sudoku-generator]
related:
  - ../tasks/2026-12-14-test-coverage.md
---

# Work log: Technique regression harness and first fixtures (T1-01, T1-02)

- **Date:** 2026-12-14
- **Branch:** `test-coverage` (base: `2040a2d`, `main`)
- **Commits:** see the commit that adds this file
- **Related:** [Task list: test coverage](../tasks/2026-12-14-test-coverage.md) (T1-01, T1-02)

## 1. Request
> start the test coverage task list

Started from the task list's "Current focus": `T1-01` (harness), then `T1-02`
(Singles, Intersections, Subsets fixtures).

## 2. Plan
1. Drive finders through the public API: `Solver::new(SolverConfig { techniques: vec![t] })`
   with `all_steps` (`next_step` for `BruteForce`), exactly what the app's step lists use.
   `techniques::find` stays private; no solver API change.
2. Fixture notation that can hold any solving state: an 81-char values grid plus
   operations (`r1c2=5` placement, `r1c2-37` candidate removal), the expected effect
   string, and an optional "breaker" (`r1c2+3`) whose return must hide that effect.
3. Mine fixtures instead of hand-crafting them: an ignored test in `sudoku-generator`
   walks random minimal puzzles, records per (technique, base unit kind) the earliest
   state where the technique fires, and searches for a breaker.
4. Checks per fixture: unique brute-force solution and candidates consistent with it;
   every reported step has the right technique, sound placements and eliminations of
   present candidates; the expected effect is reported; with the breaker, it is not.
5. A guard test that every technique either has fixtures or is listed as pending.

## 3. Files changed
| File | Change & Rationale |
| --- | --- |
| `crates/sudoku-solver/tests/techniques.rs` | New harness and fixtures:<br>• Singles: 7 fixtures, including row/column/box hidden singles.<br>• Intersections: 3 fixtures (pointing, claiming in a row and in a column).<br>• Subsets: 22 fixtures (locked, naked and hidden subsets of every size, per unit kind).<br>• Every fixture has a breaker except Full House, which can't be broken by restoring a candidate; it gets a hand-written negative test (`full_house_needs_a_single_gap`) instead.<br>• Also: a `PENDING` list with a coverage guard test, and a test of the notation parser. |
| `crates/sudoku-generator/tests/fixture_miner.rs` | `#[ignore]` miner: `MINE=<Technique,...> MINE_PUZZLES=N cargo test --release -p sudoku-generator --test fixture_miner -- --ignored --nocapture` prints ready-to-paste `fixture(...)` lines. |

## 4. Verification
- [x] `cargo test --workspace` — pass (solver techniques 6 new; app 20, core 10, generator 3 + validity 2, solver 4; miner ignored)
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass
- [x] `cargo fmt --all --check` — pass
- [x] Harness mutation check: a wrong expected effect (`r46c3<>9`) and an invalid breaker
  were both reported as failures; restored afterwards.
- [ ] `VALIDITY_PUZZLES=200 … solver_validity` — not run; not applicable (tests only, no
  change to `sudoku-core` or `sudoku-solver` sources).

**Miner survey for the remaining Phase 1 techniques** (100 puzzles, about 38 seconds in release):
- **Found with a breaker (32):** every other technique not listed below.
- **Found without a breaker (4):** `UniqueRectangle4`, `UniqueRectangle6`, `AvoidableRectangle1` and `AvoidableRectangle2`. These need hand-written negatives.
- **Not found (1):** `UniqueRectangle5`. Try more puzzles or a hand-made fixture.
- **Never mined:** `ForcingChain`, which is excluded from the miner because it is slow.

## 5. Open items
- T1-03 … T1-06: paste mined fixtures, remove the techniques from `PENDING`, and add the
  hand-written negatives each task's acceptance asks for (fin visibility, AR never on
  givens, UR 2-box geometry).
- T1-07 (`Solver` / `SolverConfig` pipeline tests) not started.
