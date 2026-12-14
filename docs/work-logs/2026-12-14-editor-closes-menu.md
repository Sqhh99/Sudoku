---
date: 2026-12-14
type: work-log
status: done
branch: editor-closes-menu
scope: [sudoku-app]
related: []
---

# Work log: "Enter your own" closes the game menu

- **Date:** 2026-12-14
- **Branch:** `editor-closes-menu` (base: `6a8ee40`, `main`)
- **Commits:** see the commit that adds this file

## 1. Request
> There's one more small detail that needs addressing: after I click the "Enter User Information" button, the Sudoku board enters the custom editing interface. It would be better if the settings window were to be hidden (exited) after clicking this button. I'd also like to submit a pull request for this feature.

The button is **Enter your own** (`enter_your_own`) on the game menu's New game
page; the "settings window" is the game menu card.

## 2. Cause and fix
The game menu shows while `paused` is set (`menu_visible`). New games and
pasted puzzles go through `start_game`, which clears it, but
`SudokuApp::start_editor` did not. The editor opened under the menu, and the
player had to dismiss the menu to reach the board. `start_editor` now clears
`paused`. The clock stays stopped (as before) until the puzzle is finished or
the editor is cancelled, which resumes it.

## 3. Files changed
| File | Change & Rationale |
| --- | --- |
| `crates/sudoku-app/src/ui/app.rs` | `start_editor` clears `paused`, closing the game menu. |
| `crates/sudoku-app/src/snapshot.rs` | `editor` command (calls `start_editor`). |

## 4. Verification
- [x] `cargo test --workspace` — pass (app 33, core 10, generator 7 + validity 2, solver 4 + 7 + 13)
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass (also `-p sudoku-app --features snapshot --all-targets`)
- [x] `cargo fmt --all --check` — pass
- [ ] `VALIDITY_PUZZLES=200 … solver_validity` — not applicable (no core/solver change).
- [x] Snapshots (`menu,menupage:new|editor|digit:5`): the New game page, then the
  editor banner and an empty board with no menu, then a digit entered in the editor;
  the clock stays stopped.
