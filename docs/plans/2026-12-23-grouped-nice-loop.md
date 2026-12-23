---
date: 2026-12-23
type: plan
status: done
branch: feat-grouped-chains
scope: [sudoku-solver, sudoku-generator, sudoku-app]
related:
  - ../tasks/2026-12-12-hodoku-migration.md
  - ../work-logs/2026-12-23-grouped-nice-loop.md
  - ../benchmarks/2026-12-23-grouped-nice-loop.md
---

# Plan: Grouped Nice Loop / Grouped AIC (P1-06)

## 1. Context & Goal
HoDoKu enables Grouped Nice Loop / AIC by default (Unfair, 300, index 5650: after Nice Loop /
AIC, before ALS-XZ). Add it, and draw its groups clearly on the board.

## 2. Non-goals
- ALS nodes in chains: HoDoKu has them off by default when solving.
- Groups in forcing chains and nets (`P1-07`).
- Separate names for loops and AICs; the plain technique has one name for both too.

## 3. Approach & Alternatives
**Group node.** Two or three candidates of one digit in the intersection of a line and a box.
As in HoDoKu, a group holds *all* candidates of the digit in that intersection. "On" means one of
its cells holds the digit, "off" means none does.

**Links.** Same digit, no shared cell:
- *weak* if every cell of one node sees every cell of the other;
- *strong* if the two nodes are all the places of the digit in some unit.

**Eliminations.** One of the two ends is true, so a candidate goes if it cannot be true with
either: the same digit where it sees every cell of both ends, or an end's digit in the other end's
cell, if that end is a single cell seeing all of the first. In a loop this holds for both ends of
every weak link. Ends may be groups: HoDoKu finds the same steps as discontinuous loops through
the eliminated candidate.

**Model.** `Link` connects two `Node`s (a digit and its cells) instead of two candidates.
Alternative rejected: a separate list of groups in `Step`, which arrows would have to be matched
against.

**Search.** The chain engine works on node ids; groups are extra nodes that only the new technique
adds. Chains without a group are dropped, since Nice Loop / AIC reports them. A chain whose nodes
share a candidate is confusing, so the search does not extend a path onto a candidate it already
holds. (Changed during the work: dropping such chains once complete, as before, hid valid ones.)

## 4. Implementation steps
1. `step.rs`: `Node`, `Link`; adapt the other link users.
2. `techniques/chains.rs`: node graph and groups; `technique.rs`, `techniques/mod.rs`.
3. `ui/board.rs`: outline each group, arrows to its nearest cell; `i18n/` in three locales.
4. Fixtures (HoDoKu's own examples and mined ones), a test checking every link by definition.
5. Benchmark, `README.md`, task list, work log.

## 5. Risks & Compatibility
- The move to `Node` must not change existing chains: compare every step before and after. The
  search change does add a few, and is measured separately.
- Search cost: more nodes and links than the plain search.

## 6. Verification plan
Workspace tests, clippy (default and `snapshot`), `cargo fmt --check`, `VALIDITY_PUZZLES=500`
soundness run, cost and rating comparison with `technique_impact`, snapshots.
