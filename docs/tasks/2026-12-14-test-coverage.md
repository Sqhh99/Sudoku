---
date: 2026-12-14
updated: 2026-12-14
type: task-list
status: active
scope: [sudoku-solver, sudoku-app, sudoku-generator, ci]
related:
  - ./2026-12-12-hodoku-migration.md
  - ../README.md
  - ../work-logs/2026-12-14-technique-test-harness.md
---

# Task List: High-ROI Test Coverage & Solver Regression Suite

- **Created:** 2026-12-14 · **Last updated:** 2026-12-14
- **Goal:** Close the highest-risk testing gaps in the workspace — direct regression tests
  for all solving techniques in `sudoku-solver`, backward-compatible persistence tests in
  `sudoku-app`, and lightweight generator/CI guardrails — so future refactors and HoDoKu
  technique ports cannot silently break existing logic.
- **Scope / Non-goals:**
  - **In scope:** Deterministic technique finder tests (positive + negative cases), `Solver`
    pipeline & rating tests, save/history/settings backward compatibility, and fast CI
    guardrails.
  - **Out of scope:** Fine-grained GPUI widget/rendering unit tests (`ui/app.rs`,
    `ui/board.rs`, `ui/panel.rs`, `ui/overlays.rs`); UI visuals remain verified via
    pure-Rust state/geometry tests (`game.rs`, `selection_outline.rs`, `motion.rs`) and
    offscreen `--features snapshot` captures.
- **Baseline (2026-12-14):** 38 existing `#[test]` cases across the workspace (`sudoku-core`:
  10, `sudoku-generator`: 5 including `solver_validity.rs`, `sudoku-app`: 19,
  `sudoku-solver`: 4 — with 0 direct tests in `crates/sudoku-solver/src/techniques/` and 0
  tests in `crates/sudoku-app/src/persistence.rs`).

## Progress summary

| Phase | Total | Done | In Progress | Todo | Blocked | Deferred | Cancelled |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Phase 1 — Solver Technique & Pipeline Tests | 7 | 2 | 0 | 5 | 0 | 0 | 0 |
| Phase 2 — Persistence & State Compatibility | 3 | 0 | 0 | 3 | 0 | 0 | 0 |
| Phase 3 — Generator & CI Guardrails | 2 | 0 | 0 | 2 | 0 | 0 | 0 |
| **Total** | **12** | **2** | **0** | **10** | **0** | **0** | **0** |

## Next up / Handoff notes
- **Current focus:** `T1-03` … `T1-06`. Mine fixtures with
  `MINE=<Technique,...> MINE_PUZZLES=100 cargo test --release -p sudoku-generator --test fixture_miner -- --ignored --nocapture`,
  paste the `fixture(...)` lines into `crates/sudoku-solver/tests/techniques.rs`, and remove
  the techniques from `PENDING`.
- **Resume context:** branch `test-coverage`. A 100-puzzle survey (2026-12-14) found 36 of 37 remaining
  techniques.
  - **Missing:** `UniqueRectangle5`. Mine more puzzles or hand-craft a fixture.
  - **No breaker:** `UniqueRectangle4/6` and `AvoidableRectangle1/2`. These need hand-written negatives.
  - **Never mined:** `ForcingChain`, which the miner skips by default because it is slow.

---

## Phase 1 — Solver Technique & Pipeline Tests (`crates/sudoku-solver`)

- [x] **T1-01** Build technique regression test harness (`crates/sudoku-solver/tests/techniques.rs`) — `done` (2026-12-14, [work log](../work-logs/2026-12-14-technique-test-harness.md))
  - Harness uses the public `Solver`/`SolverConfig` API; fixtures come from the ignored miner `crates/sudoku-generator/tests/fixture_miner.rs`; `PENDING` + guard test track uncovered techniques.
  - **Acceptance:** Provide compact helpers to construct a `Grid` from an 81-char string or
    explicit candidate-elimination setup, run `techniques::find(technique, &grid, &mut out)`,
    assert the expected `Technique` and target placements/eliminations, and verify every
    reported step is sound against the unique brute-force solution.
- [x] **T1-02** Regression fixtures for Singles, Intersections & Subsets — `done` (2026-12-14, [work log](../work-logs/2026-12-14-technique-test-harness.md))
  - 32 fixtures (row/col/box variants), all with breaker negatives except Full House (hand-written negative test).
  - Cover `singles.rs` (`FullHouse`, `NakedSingle`, `HiddenSingle`), `intersections.rs`
    (`LockedCandidatesPointing`, `LockedCandidatesClaiming`), and `subsets.rs`
    (`LockedPair`, `LockedTriple`, `NakedPair/Triple/Quadruple`, `HiddenPair/Triple/Quadruple`).
  - **Acceptance:** At least one positive case per finder path plus negative cases proving
    no false eliminations when the pattern is absent.
- [ ] **T1-03** Regression fixtures for Fish (`fish.rs`) — `todo` · `P0` · `depends: T1-01`
  - Cover Basic, Finned, and Sashimi X-Wing, Swordfish, and Jellyfish.
  - **Acceptance:** Each `FishKind` × size combination (or representative cases covering every
    branch in `fish.rs`) verifies exact eliminations and fin visibility rules.
- [ ] **T1-04** Regression fixtures for Single-Digit & Wings (`single_digit.rs`, `wings.rs`) — `todo` · `P0` · `depends: T1-01`
  - Cover `Skyscraper`, `TwoStringKite`, `TurbotFish`, `EmptyRectangle`, `WWing`, `XyWing`,
    and `XyzWing`.
  - **Acceptance:** Each technique triggers on a known fixture, eliminates only valid
    candidates, and passes `VALIDITY_PUZZLES=200 ... solver_validity`.
- [ ] **T1-05** Regression fixtures for Uniqueness & Misc (`uniqueness.rs`, `misc.rs`) — `todo` · `P0` · `depends: T1-01`
  - Cover `BugPlusOne`, `UniqueRectangle1`–`6`, `HiddenRectangle`, `AvoidableRectangle1`–`2`,
    and `SueDeCoq`.
  - **Acceptance:** Includes at least one negative test verifying `AvoidableRectangle` never
    triggers on givens and `UniqueRectangle` requires the proper 2-box geometry.
- [ ] **T1-06** Regression fixtures for Coloring, Chains, ALS & Forcing — `todo` · `P0` · `depends: T1-01`
  - Cover `coloring.rs` (`SimpleColors`, `MultiColors`), `chains.rs` (`RemotePair`,
    `XChain`, `XyChain`, `NiceLoop`), `als.rs` (`AlsXz`, `AlsXyWing`, `AlsXyChain`), and
    `forcing.rs` (`ForcingChain`, `BruteForce`).
  - **Acceptance:** Every finder has at least one deterministic fixture asserting both
    technique match and sound eliminations/placements.
- [ ] **T1-07** End-to-end `Solver` & `SolverConfig` tests (`solver.rs`) — `todo` · `P1` · `depends: T1-01`
  - **Acceptance:** Verify search-order preference (easier technique chosen before harder),
    `SolverConfig::up_to`, `SolverConfig::singles_only`, `SolveResult::technique_counts`,
    `SolveResult::hardest`, score/difficulty calculation, and already-solved / unsolvable
    grid handling.

---

## Phase 2 — Persistence & State Compatibility (`crates/sudoku-app`)

- [ ] **T2-01** Directory-isolated persistence tests (`crates/sudoku-app/src/persistence.rs`) — `todo` · `P1`
  - Extract internal path-parameterized helpers so tests operate on a temporary directory
    without touching the user's real OS config directory.
  - **Acceptance:** Tests cover `save_current` / `load_current` (including `None` removal),
    `save_history_entry`, `remove_history_entry`, and sorting by `last_played` descending.
- [ ] **T2-02** Backward compatibility & legacy migration tests (`persistence.rs`, `game.rs`) — `todo` · `P1` · `depends: T2-01`
  - **Acceptance:** Verify legacy `previous-game.txt` migration with both `migrate = true`
    (moves into `history/` and deletes old file) and `migrate = false` (reads without
    modifying disk), plus graceful `None`/skip behavior on corrupted or truncated files.
- [ ] **T2-03** Settings & game state round-trip edge cases (`settings.rs`, `game.rs`) — `todo` · `P2`
  - **Acceptance:** Verify unknown keys in `settings.txt` are ignored safely for forward
    compatibility, and game save/load preserves player notes, manual cell/candidate colors,
    timer, and undo-safe state.

---

## Phase 3 — Generator & CI Guardrails (`crates/sudoku-generator`, `.github/`)

- [ ] **T3-01** Deterministic generator invariants (`crates/sudoku-generator`) — `todo` · `P2`
  - **Acceptance:** Fast debug-mode unit tests verify unique-solution guarantees, given
    validity, and requested difficulty/rating expectations without slowing down
    `cargo test --workspace`.
- [ ] **T3-02** Run release script unit tests in CI (`.github/workflows/ci.yml`) — `todo` · `P2`
  - **Acceptance:** Add a fast `python3 -m unittest discover -s .github/scripts -v` step to
    PR CI so changes to `.github/scripts/release.py` are validated automatically on every
    pull request.

---

## Ongoing rule (applies alongside this task list)
- Every new solving technique ported from [2026-12-12-hodoku-migration.md](./2026-12-12-hodoku-migration.md)
  should land with at least one deterministic fixture in `crates/sudoku-solver/tests/techniques.rs`.
- Every solver soundness or persistence bug fix should add a minimal regression test before
  closing the fix.
