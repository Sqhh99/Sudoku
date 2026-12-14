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

## Follow-up (2026-12-14): rest of the task list (T1-03 … T3-02)

> continue the @2026-12-14-test-coverage.md

### Plan
1. Mine fixtures for every remaining technique. The 100-puzzle survey was extended:
   - 1000 puzzles for the rare uniqueness types, which gave breakers for UR4/UR6 and found UR5;
   - 15 puzzles for `ForcingChain`.
2. Hand-written checks where the task acceptance asks for more than fixtures:
   fish fin visibility, rectangle geometry, and "avoidable rectangles never use givens".
3. End-to-end `Solver` / `SolverConfig` / `SolveResult` tests.
4. Make persistence testable in a temporary directory, then cover round trips, the
   legacy migration and corrupted files; settings and game state edge cases.
5. Generator invariants; release script tests in CI.

### Files changed
| File | Change & Rationale |
| --- | --- |
| `crates/sudoku-solver/tests/techniques.rs` | New fixture groups:<br>• fish: 18, every size × basic / finned / sashimi, row and column based;<br>• single-digit patterns and wings: 10;<br>• uniqueness and misc: 17;<br>• colouring, chains, ALS, forcing chain and brute force: 17.<br>That makes 94 fixtures in total; `PENDING` is now empty.<br>New tests:<br>• `fish_geometry_and_fin_visibility`: base/cover sizes, eliminations in cover minus base, fins only on finned/sashimi fish, all in one box and seen by every elimination;<br>• `rectangles_span_two_boxes`: every reported UR/HR/AR spans 2 rows, 2 columns and 2 boxes;<br>• `avoidable_rectangles_ignore_givens`: the AR fixtures with their placements turned into givens report nothing.<br>Also: `=` operations must target an empty cell. |
| `crates/sudoku-generator/tests/fixture_miner.rs` | Fixed: placements were written into the grid string as well as the operations, so avoidable-rectangle fixtures turned them into givens. |
| `crates/sudoku-solver/tests/solver.rs` | New tests:<br>• search order (each step comes from the first technique with any step);<br>• `SolverConfig` presets;<br>• `technique_counts` / `hardest` / score / difficulty;<br>• singles-only gets stuck on a hard puzzle and is rated Extreme;<br>• `solve_with_limit`;<br>• an already solved grid;<br>• an unsolvable grid that terminates. |
| `crates/sudoku-app/src/persistence.rs` | File access moved into a private `Store { root }`; public functions unchanged (they use the platform directory). Tests in temporary directories:<br>• current game save/load/remove;<br>• history order, replacement and removal;<br>• legacy `previous-game.txt` with and without migration;<br>• garbage, empty, truncated and non-UTF-8 files;<br>• a truncated candidate list. |
| `crates/sudoku-app/src/game.rs` | Tests: full player state survives a save (values, eliminations, notes, colours, timer, counters); a restored game is undo-safe; legacy saves without `id=` load; unknown keys are ignored. |
| `crates/sudoku-app/src/settings.rs` | Tests: unknown keys, spacing and odd values are tolerated; empty file gives defaults. |
| `crates/sudoku-generator/src/lib.rs` | Tests:<br>• shared invariant check for generated puzzles: unique solution matching the reported one, valid givens consistent with it, symmetry, a solved rating at the requested level that reproduces;<br>• no-symmetry generation;<br>• seed determinism;<br>• cancel flag and attempt limit;<br>• minimality of minimal puzzles. |
| `.github/workflows/build.yml` | New `release-scripts` job on Ubuntu: `python3 -m unittest discover -s .github/scripts -v`. |

### Verification
- [x] `cargo test --workspace` — pass. The workspace now has 74 tests (baseline 38):
  - app 31; core 10;
  - generator 7 + validity 2, plus the ignored miner;
  - solver 4 unit, 7 in `solver.rs` and 13 in `techniques.rs`.
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass
- [x] `cargo fmt --all --check` — pass
- [x] `python3 -m unittest discover -s .github/scripts -v` — pass (6 tests) locally; the
  CI job itself runs only once pushed.
- [x] Harness negative checks: the avoidable-rectangle givens test and the miner bug fix were
  confirmed by the two AR fixtures failing before the fix and passing after it.
- [x] `VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity -- --nocapture`
  — pass (93.6 s). Not required by AGENTS.md (no core/solver source change) but asked by
  T1-04's acceptance.

### Notes
- Fixtures without a breaker: Full House (it has a hand-written negative),
  Avoidable Rectangle 1/2 (they have the "givens" negative), and Forcing Chain (positive only).
- Fixtures pin current finder output; an intended change to a finder means re-mining
  its fixtures.

## Follow-up: release-scripts CI failure (PR #11)

### Request
> https://github.com/Sqhh99/Sudoku/pull/11 — it looks like there’s an error in this PR that needs to be fixed.

### Cause
The new `Release scripts` job failed in `test_preflight_cli_stable_and_preview_validation`:
`'tag=v0.1.1-preview.' not found in '...tag=v0.1.0-preview.20261214.42...'`. The test ran
`release.py preflight` in the real repository, so it depended on the `v0.1.0` tag and on
`Cargo.toml` being at 0.1.0. `actions/checkout` fetches no tags by default, so in CI the
preview was not bumped past `v0.1.0`. Locally the tag exists, which is why it passed here.
The test would also have broken at the next version bump.

### Fix
| File | Change & Rationale |
| --- | --- |
| `.github/scripts/test_release.py` | `make_repo` builds a throwaway git repository with its own `Cargo.toml` (0.1.0) and `v0.1.0` tag; the preflight test runs there. No change to `release.py` or the workflow. |

### Verification
- [x] `python3 -m unittest discover -s .github/scripts -v` — pass (6 tests).
- [x] In a `--no-tags --depth 1` clone (what CI sees): the old test fails with the CI error,
  the new one passes.
