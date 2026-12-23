---
date: 2026-12-23
type: plan
status: done
branch: feat-expert-techniques
scope: [sudoku-solver, sudoku-generator, sudoku-app]
related:
  - ../tasks/2026-12-12-hodoku-migration.md
  - ../work-logs/2026-12-23-expert-techniques.md
  - ../benchmarks/2026-12-23-expert-techniques.md
---

# Plan: Expert techniques, off by default (P1-08, P4-01 to P4-05)

## 1. Context & Goal
Add the techniques HoDoKu has but leaves off: the dual kite and rectangle, fish of size 5 to 7,
larger Franken fish, mutant fish, Kraken fish, Death Blossom and templates. Ratings must not change.

## 2. Non-goals
- A user interface to switch them on (`P3-02`) and adjustable search limits (`P3-03`).
- Siamese fish.

## 3. Approach & Alternatives
- **Off by default:** `off` in the `techniques!` table, read through `enabled_by_default()`.
  `SolverConfig` gets a second list, `listed`, for the list of all steps, because HoDoKu lists
  Death Blossoms but does not solve with them.
- **Fish:** one search for Franken, mutant and Kraken fish (`for_each_fish`). It takes the shape,
  the size, the limits on fins, and what a fin rules out: its peers, or for Kraken fish whatever
  its chains reach. A cap on the work bounds the largest sizes.
- **Kraken fish:** reuse the consequence tables of the forcing chains.
- **Death Blossom:** combine one ALS per candidate of the stem cell, dropping combinations as soon
  as no elimination is left.
- **Templates:** build the few templates that fit the grid row by row, instead of filtering a
  table of all 46,656 as HoDoKu does.

## 4. Implementation steps
1. Catalogue, `SolverConfig`, finders, routing.
2. Strings in three locales. 3. Fixtures and a brute-force comparison for fish.
4. Soundness test over all techniques, benchmark, records.

## 5. Risks & Compatibility
- Default solving, ratings and generation must stay the same.
- Large mutant fish are slow; they stay off.

## 6. Verification plan
Workspace tests, clippy, `cargo fmt --check`, `VALIDITY_PUZZLES=500` with every technique, cost per
technique, a snapshot of a Death Blossom.
