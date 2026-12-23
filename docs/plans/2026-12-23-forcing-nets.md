---
date: 2026-12-23
type: plan
status: done
branch: feat-forcing-nets
scope: [sudoku-solver, sudoku-generator, sudoku-app]
related:
  - ../tasks/2026-12-12-hodoku-migration.md
  - ../work-logs/2026-12-23-forcing-nets.md
  - ../benchmarks/2026-12-23-forcing-nets.md
---

# Plan: Split Forcing Chain and Forcing Net (P1-07)

## 1. Context & Goal
One `ForcingChain` technique (500) currently covers everything from a simple chain to a net that
uses pairs and locked candidates, and shows only the assumption, not the reasoning. HoDoKu has
Forcing Chain (Extreme, 500, index 8500) and Forcing Net (Extreme, 700, index 8600). Do the same,
and show how each conclusion follows.

## 2. Non-goals
- ALS nodes (off by default in HoDoKu when solving); Kraken fish (`P4-04`).
- Separate techniques for contradiction and verity: HoDoKu rates both the same.

## 3. Approach & Alternatives
**Implications.** Statements are "node is on" and "node is off", for candidates and the groups of
`P1-06`. On turns off whatever the node sees. Off turns on the last remaining candidate, or group,
of a cell or unit.
- *Chain:* every conclusion has a single cause, i.e. the links of the chain techniques.
- *Net:* a conclusion may need several causes, e.g. three candidates off in a cell of four.

**Proofs.** For each candidate assumed on and assumed off, a table lists all consequences with
their causes. Then, as in HoDoKu:
- *contradiction:* an assumption makes a node both on and off, or empties a cell or unit;
- *verity:* all candidates of a cell or unit, or a candidate on and off, lead to the same result.

One step is reported per conclusion, with the shortest proof. A net is reported only for
conclusions that no chain proves.

**Display.** `Step::links` already allows branches, since links need not form a line. The notation
gives the assumption, then each branch: every statement for chains, only the placements for nets.

Alternative rejected: keeping the grid-copying propagation and labelling its results. It does not
know the causes, so it can neither tell chains from nets nor draw them.

## 4. Implementation steps
1. `techniques/forcing.rs`: rules, tables, proofs, steps; `technique.rs`, `techniques/mod.rs`.
2. `i18n/` in three locales; check the board and the step list with long nets.
3. Fixtures, and a test that replays each step from its links alone.
4. Benchmark, `README.md`, task list, work log.

## 5. Risks & Compatibility
- Nets lose the pairs used so far (HoDoKu does not have them), so very hard puzzles may need
  Brute Force more often. Compare before and after.
- Scores of Extreme puzzles rise where a net was rated as a chain. The level stays Extreme.
- Cost: two tables per candidate, on every listing of all steps.

## 6. Verification plan
Workspace tests, clippy (default and `snapshot`), `cargo fmt --check`, `VALIDITY_PUZZLES=500`
soundness run, use of last-resort techniques before and after, `technique_impact`, snapshots.
