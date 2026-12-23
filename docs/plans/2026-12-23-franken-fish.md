---
date: 2026-12-23
type: plan
status: completed
branch: Sqhh99/feat-hodoku-migration
scope: [sudoku-solver, sudoku-generator, sudoku-app]
related:
  - ../work-logs/2026-12-23-franken-fish.md
  - ../benchmarks/2026-12-23-franken-fish.md
  - ../tasks/2026-12-12-hodoku-migration.md
---

# Plan: Franken and Finned Franken Fish (P1-05)

## 1. Context & Goal
HoDoKu enables four Franken fish by default that the solver lacks. Puzzles needing them
fall through to Forcing Chain (Extreme, 500), so they are rated harder than in HoDoKu.
Add them with HoDoKu's levels, scores and position in the search order (after the ALS
techniques, before forcing chains):

| Technique | Level | Score | HoDoKu index |
| --- | --- | ---: | ---: |
| Franken X-Wing | Unfair | 300 | 6100 |
| Franken Swordfish | Unfair | 350 | 6200 |
| Finned Franken X-Wing | Unfair | 390 | 6700 |
| Finned Franken Swordfish | Unfair | 410 | 6800 |

## 2. Non-goals
- Franken Jellyfish and its finned form: HoDoKu disables them by default, and
  `SolverConfig` has no "known but off" state yet (`P3-02`).
- Mutant and Kraken fish (`P4-03`, `P4-04`), larger basic fish (`P4-01`), siamese fish.
- Any change to the existing basic / finned / sashimi finder.

## 3. Approach & Alternatives
**Definition.** Base sets are rows (or columns) plus boxes; cover sets are the crossing
lines plus boxes. Each side has at least one line, and at least one set is a box.
- *Endo fin*: a candidate in two base sets. *Exo fin*: a base candidate in no cover set.
- An elimination is a non-base candidate in a cover set, or any candidate in two cover sets
  (*cannibalistic* if it is a base candidate), that sees every fin.
- HoDoKu's limits apply: at most 5 fins in total, of which at most 2 endo fins.

**Search.** For each base combination, take the first unassigned base candidate and branch:
one branch per cover set containing it, plus one where it is a fin. Each fin narrows the set
of possible eliminations, and an empty set ends the branch. A set rejected in one branch
stays excluded in its siblings, so each fish is visited once.

**Rejected.** Enumerating every cover combination, as HoDoKu does: simpler, but it tests
hundreds of combinations per base for the few that can eliminate anything.

**Deliberate differences from HoDoKu.**
- HoDoKu drops base sets with more than N candidates from the finless search. That is only
  valid for line covers: a box can cover three cells of a line, and two columns can cover six
  cells of a box. The limit is not applied.
- A base set made only of fins is skipped: the elimination is then a plain locked candidate.

**Model.** `Role::EndoFin` separates endo fins from other fins; cannibalistic eliminations
need no new data, because they are candidates that are both highlighted and eliminated.

## 4. Implementation steps
1. `technique.rs`, `techniques/mod.rs`: four techniques, two categories, routing.
2. `techniques/fish.rs`: the finder; `step.rs`: `Role::EndoFin`.
3. `theme.rs`: endo-fin colour; `i18n/`: names and explanations in three locales.
4. Fixtures (mined, plus HoDoKu's own Franken Swordfish example) and a geometry test.
5. Benchmark, `README.md`, task list, work log.

## 5. Risks & Compatibility
- Ratings of some Extreme puzzles may drop to Unfair (none did in the 2,500 puzzles of the
  [benchmark](../benchmarks/2026-12-23-franken-fish.md)). Saved games store no techniques.
- Search cost: finned Franken fish run on every position that reaches this depth.

## 6. Verification plan
Workspace tests, clippy (default and `snapshot`), `cargo fmt --check`,
`VALIDITY_PUZZLES=500` soundness run, before/after solve and generation times, and
snapshots of a Franken hint.
