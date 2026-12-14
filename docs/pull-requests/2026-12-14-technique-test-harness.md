---
date: 2026-12-14
type: pull-request
status: ready
branch: test-coverage
scope: [sudoku-solver, sudoku-generator]
related:
  - ../work-logs/2026-12-14-technique-test-harness.md
  - ../tasks/2026-12-14-test-coverage.md
---

# PR: test(solver): technique regression harness, fixture miner and first fixtures

- **Date:** 2026-12-14
- **Branch:** `test-coverage` → `main` (base: `2040a2d`)
- **Related records:** [work log](../work-logs/2026-12-14-technique-test-harness.md),
  [task list: test coverage](../tasks/2026-12-14-test-coverage.md) (T1-01, T1-02 done)

## Related
First step of the test-coverage task list: direct regression tests for the technique
finders, which previously had none.

## What changed
- **Harness (`crates/sudoku-solver/tests/techniques.rs`):**
  - **How it runs finders:** one technique at a time, through the public `Solver` / `SolverConfig` API. No solver API changes.
  - **Fixture format:** a grid, placement and elimination operations, an expected effect, and an optional "breaker" candidate. Restoring the breaker must make the effect disappear (the negative case).
  - **Checks on every fixture:**
    - the puzzle has a unique solution;
    - the fixture's candidates allow that solution;
    - every reported step has the right technique and is sound;
    - the expected effect is present, and gone once the breaker is applied.
  - **Coverage guard:** every technique must either have a fixture or be listed in `PENDING`.
- **Fixtures (T1-02):** 32 fixtures.
  - Singles, intersections and every locked, naked and hidden subset size, with row, column and box variants.
  - All have breakers except Full House, which gets a hand-written negative test instead.
- **Fixture miner (`crates/sudoku-generator/tests/fixture_miner.rs`, `#[ignore]`):**
  - Walks random minimal puzzles and prints ready-to-paste `fixture(...)` lines.
  - For each technique and unit kind, keeps the earliest state it finds, together with a breaker.
  - A 100-puzzle run found 36 of the 37 techniques still pending. The work log has the details.
- **Records:** work log and task list update (2 of 12 done, handoff for T1-03 … T1-06).

## Type of change
- [ ] Bug fix
- [ ] New feature
- [ ] Performance or refactoring (no behavior change intended)
- [x] Tests (plus docs)

## Risks & Compatibility
- Tests only; no production code changed.
- The miner is ignored, so it only compiles during `cargo test --workspace`.
- Fixtures pin each finder's current output. A deliberate change to a finder's output means re-mining or updating its fixture.

## How it was tested
- [x] `cargo test --workspace` — pass (6 new solver integration tests)
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass
- [x] `cargo fmt --all --check` — pass
- [x] Mutation check: a wrong expected effect and an invalid breaker both fail the harness.

## Checklist
- [ ] New user-facing strings are added to all three locales — N/A (no UI strings)
- [ ] Solver/core changes pass `VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity` — N/A (tests only; solver/core sources unchanged)
- [ ] UI changes are verified visually — N/A (no UI changes)
- [ ] Changes to `settings.txt` or saved game / history formats preserve backward compatibility — N/A
- [x] Matching task list in `docs/tasks/` (`docs/tasks/2026-12-14-test-coverage.md`) is updated; `README.md` unaffected
- [x] AI disclosure: Yes — harness, miner, fixtures and records were written with AI assistance; fixtures were mined from the solver and cross-checked against brute-force solutions, and the harness was mutation-checked.
