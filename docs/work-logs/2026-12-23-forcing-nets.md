---
date: 2026-12-23
type: work-log
status: done
branch: feat-forcing-nets
scope: [sudoku-solver, sudoku-generator, sudoku-app]
related:
  - ../plans/2026-12-23-forcing-nets.md
  - ../pull-requests/2026-12-23-forcing-nets.md
  - ../benchmarks/2026-12-23-forcing-nets.md
  - ../tasks/2026-12-12-hodoku-migration.md
---

# Work log: Split Forcing Chain and Forcing Net (P1-07)

- **Date:** 2026-12-23
- **Branch:** `feat-forcing-nets` (stacked on `feat-grouped-chains`, PR #29)
- **Commits:** see the commit that adds this file
- **Related:** [PR record](../pull-requests/2026-12-23-forcing-nets.md), [plan](../plans/2026-12-23-forcing-nets.md), [benchmark](../benchmarks/2026-12-23-forcing-nets.md), [task list](../tasks/2026-12-12-hodoku-migration.md)

## 1. Request
> continue with P1-07 on a new branch

> #29

(The second answers the question whether to open a PR on top of #29.)

## 2. Plan
As in the [plan](../plans/2026-12-23-forcing-nets.md), with one addition: results that are plain
singles are not reported. The first version proved a naked single with a net of 25 links.

## 3. Files changed
| File | Change & Rationale |
| --- | --- |
| `crates/sudoku-solver/src/techniques/forcing.rs` | Rewritten: rules, one table of consequences per assumption, shortest proof per result. Brute Force is unchanged. |
| `crates/sudoku-solver/src/techniques/chains.rs` | The link graph is visible to `forcing.rs`. |
| `crates/sudoku-solver/src/technique.rs`, `techniques/mod.rs` | `ForcingNet` (Extreme, 700) after `ForcingChain` (500). |
| `crates/sudoku-app/src/i18n/{en,ja,zh}.rs` | Name and explanation of the net; explanation of the chain. |
| `crates/sudoku-solver/tests/techniques.rs` | 16 mined fixtures, and `forcing_links_prove_the_result`, which replays every step from its links alone and checks that chains need only single causes and nets do not. |
| `crates/sudoku-generator/tests/fixture_miner.rs` | Leaves out nets, like chains, unless asked for. |
| `README.md`, `docs/tasks/2026-12-12-hodoku-migration.md` | Technique list and progress. |

Notation:
- Contradiction: `r5c7<>6 ⇒ ⊥ (1)r8: …` — without 6 in r5c7, row 8 has no place for 1.
- Verity: `(1)r3: …; …` — wherever the 1 of row 3 goes, the result is the same.
- Chains write out every branch. Nets list only what is turned on, in order; the arrows on the
  board show all of it.

## 4. Verification
- [x] `cargo test --workspace` — pass
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass (also `-p sudoku-app --features snapshot`)
- [x] `cargo fmt --all --check` — pass
- [x] `VALIDITY_PUZZLES=500` `solver_validity` (release) — pass, run on the final solver
- [x] Offscreen snapshots — a chain with two branches and a net with 43 links on the board; the
  step list with nets of up to 73 links in English, Japanese and Chinese

Not verified: HoDoKu itself was not run, and its sources contain no forcing examples to compare
with. The Japanese and Chinese texts have not been checked by a native speaker.

## 5. Open items
- Nets no longer use naked and hidden pairs, as in HoDoKu. Six very hard puzzles needed Brute
  Force 26 times instead of 25.
- Saved games are not affected. Scores of Extreme puzzles that need forcing steps change.
