---
date: 2026-12-14
type: pull-request
status: ready
branch: test-coverage
scope: [sudoku-solver, sudoku-generator, sudoku-app, ci]
related:
  - ../work-logs/2026-12-14-technique-test-harness.md
  - ../tasks/2026-12-14-test-coverage.md
---

# PR: test: technique regression suite, solver, persistence and generator tests

- **Date:** 2026-12-14
- **Branch:** `test-coverage` → `main` (base: `2040a2d`)
- **Related records:** [work log](../work-logs/2026-12-14-technique-test-harness.md),
  [task list: test coverage](../tasks/2026-12-14-test-coverage.md) (all 12 tasks done)

## Related
Completes the test-coverage task list. The technique finders, the solver pipeline,
persistence and the generator had few or no direct tests; the workspace goes from 38 to
74 tests.

## What changed
- **Technique regression harness (`crates/sudoku-solver/tests/techniques.rs`):**
  - **How it runs finders:** one technique at a time, through the public `Solver` / `SolverConfig` API. No solver API changes.
  - **Fixtures:** 94, covering every technique (`PENDING` is empty). Each one is a grid, operations, an expected effect, and usually a "breaker" candidate whose return must hide the effect.
  - **Checks on every fixture:** a unique solution, sound steps, the expected effect present, and gone with the breaker.
  - **Hand-written negatives:**
    - fish geometry and fin visibility;
    - unique, hidden and avoidable rectangles span two boxes;
    - avoidable rectangles ignore givens;
    - a full house needs a single gap.
  - **Coverage guard:** every technique must have fixtures, so a new technique can't land without them.
- **Fixture miner (`crates/sudoku-generator/tests/fixture_miner.rs`, `#[ignore]`):** prints ready-to-paste fixtures for any technique.
- **Solver pipeline (`crates/sudoku-solver/tests/solver.rs`):**
  - search order;
  - config presets;
  - counts, hardest step, score and difficulty;
  - `solve_with_limit`;
  - solved and unsolvable grids.
- **Persistence (`crates/sudoku-app/src/persistence.rs`):**
  - File access moved into a private `Store { root }`; the public API is unchanged.
  - Tests run in temporary directories: save/load/remove, history order, legacy `previous-game.txt` migration (with and without), and corrupted files.
- **Game & settings:**
  - full player state survives a save;
  - a restored game is undo-safe;
  - legacy saves and unknown keys load;
  - settings tolerate unknown keys and odd values.
- **Generator:**
  - invariants of generated puzzles;
  - no-symmetry generation;
  - seed determinism;
  - cancel flag and attempt limit;
  - minimality of minimal puzzles.
- **CI (`.github/workflows/build.yml`):** new `release-scripts` job that runs `python3 -m unittest discover -s .github/scripts -v`.
- **Records:** task list (completed), work log, PR record.

## Type of change
- [ ] Bug fix
- [ ] New feature
- [ ] Performance or refactoring (no behavior change intended)
- [x] Tests (plus a small persistence refactor, CI and docs)

## Risks & Compatibility
- Production change limited to the persistence refactor (`Store`), which keeps the same
  paths, file names and public functions; covered by the new tests.
- The miner is ignored, so it only compiles during `cargo test --workspace`.
- The new CI job is a separate small `ubuntu-latest` job (Python only, no Rust build).
- Fixtures pin each finder's current output. A deliberate change to a finder's output means re-mining or updating its fixture.

## How it was tested
- [x] `cargo test --workspace` — pass (74 tests)
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass
- [x] `cargo fmt --all --check` — pass
- [x] `VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity -- --nocapture` — pass (93.6 s)
- [x] `python3 -m unittest discover -s .github/scripts -v` — pass (6 tests)
- [x] Mutation check: a wrong expected effect and an invalid breaker both fail the harness;
  the two avoidable-rectangle fixtures failed until a miner encoding bug was fixed.

## Checklist
- [ ] New user-facing strings are added to all three locales — N/A (no UI strings)
- [x] Solver/core changes pass `VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity` (no solver/core source changes; run anyway for T1-04)
- [ ] UI changes are verified visually — N/A (no UI changes)
- [x] Changes to `settings.txt` or saved game / history formats preserve backward compatibility — formats unchanged; new tests cover legacy saves and the `previous-game.txt` migration
- [x] Matching task list in `docs/tasks/` (`docs/tasks/2026-12-14-test-coverage.md`) is updated; `README.md` unaffected
- [x] AI disclosure: Yes — harness, miner, fixtures and records were written with AI assistance; fixtures were mined from the solver and cross-checked against brute-force solutions, the harness was mutation-checked, and all checks above were run.
