---
date: 2026-12-23
type: work-log
status: done
branch: feat-files-and-cli
scope: [sudoku-solver, sudoku-formats, sudoku-cli, sudoku-generator, sudoku-app]
related:
  - ../plans/2026-12-23-files-and-cli.md
  - ../pull-requests/2026-12-23-files-and-cli.md
  - ../tasks/2026-12-12-hodoku-migration.md
---

# Work log: Puzzle files, clipboard formats, backdoors and a command line tool (P5-01, P5-02, P4-06, P5-05)

- **Date:** 2026-12-23
- **Branch:** `feat-files-and-cli`
- **Commits:** see the commit that adds this file
- **Related:** [PR record](../pull-requests/2026-12-23-files-and-cli.md), [plan](../plans/2026-12-23-files-and-cli.md), [task list](../tasks/2026-12-12-hodoku-migration.md)

## 1. Request
> I have merged all the PRs. Please go ahead and complete the remaining tasks—you can submit the
> changes in multiple batches if a single submission would be too large. From now on, there's no
> need to check with me again after finishing each part.

This is the third batch.

## 2. Plan
As in the [plan](../plans/2026-12-23-files-and-cli.md).

## 3. Files changed
| File | Change & Rationale |
| --- | --- |
| `crates/sudoku-formats/src/text.rs` | New: six text formats, and one reader for all of them. |
| `crates/sudoku-formats/src/library.rs` | New: HoDoKu's library lines with the codes of its techniques. |
| `crates/sudoku-formats/src/puzzle_file.rs` | New: `.hsol`, `.ss` and text files. |
| `crates/sudoku-formats/tests/data/` | One position in every format and 425 steps, all written by HoDoKu. |
| `crates/sudoku-solver/src/backdoor.rs` | New: search for backdoors with a small bit-mask solver. |
| `crates/sudoku-solver/src/techniques/uniqueness.rs` | Unique and Hidden Rectangles may miss candidates that are already eliminated; subsets of any size in Type 3. As in HoDoKu; found with the 425 steps. |
| `crates/sudoku-cli/` | New: the command line tool. Replaces the example `sudoku_cli`. |
| `crates/sudoku-app/src/ui/files.rs` | New: open, save and copy, and the page *Share & export*. |
| `crates/sudoku-app/src/ui/{app,panel}.rs` | Backdoors in the Stats tab. |
| `crates/sudoku-app/src/game.rs` | `Game::from_position` keeps placed digits and eliminated candidates. |
| `crates/sudoku-app/src/i18n/`, `assets/icons/` | Strings in three languages; three icons. |

## 4. Verification
- [x] `cargo test --workspace` — pass
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass
- [x] `cargo fmt --all --check` — pass
- [x] `VALIDITY_PUZZLES=200` `solver_validity` (release) — pass
- [x] Our output equals HoDoKu's byte for byte for the library, candidate, SimpleSudoku and `.ss`
  formats; HoDoKu's own classes decode our `.hsol` file to the same position
- [x] 420 of the 425 steps are found. The others: a pair that is a Locked Pair here, chains that
  return to their first candidate (2), a chain of overlapping ALS, a rare form of Sue de Coq
- [x] Ratings of 1,000 random puzzles: the same level as HoDoKu for 966 (962 before)
- [x] Offscreen snapshots: the share page (English, Japanese), an opened `.hsol` file, backdoors
  (English, Chinese)

Not verified: the system's open and save dialogs, which the snapshot tool cannot operate, and the
Japanese and Chinese texts by a native speaker.

## 5. Decisions
- A `.hsol` file is the XML of a Java object. Ours calls the object's `setSudoku` with a library
  line instead of writing out its internal fields.
- A wrong digit has no backdoors. The search then names the digit and counts as a hint, like the
  other solving aids, so that it cannot be used to test digits for free.

## 6. Open items
- Backdoors that mix digits and eliminations are not searched for.
- Text files with candidates do not tell givens from other digits, so all digits become givens.

## 7. Follow-up: Windows CI
Two tests of `sudoku-formats` failed on Windows only, because Git changed the line endings of the
test data on checkout. `.gitattributes` now excludes that data from the conversion. The code did
not change.
