---
date: 2026-12-14
type: pull-request
status: ready
branch: editor-closes-menu
scope: [sudoku-app]
related:
  - ../work-logs/2026-12-14-editor-closes-menu.md
---

# PR: fix(app): close the game menu when "Enter your own" opens the editor

- **Date:** 2026-12-14
- **Branch:** `editor-closes-menu` → `main` (base: `6a8ee40`)
- **Related records:** [work log](../work-logs/2026-12-14-editor-closes-menu.md)

## Related
After choosing **Enter your own** on the game menu's New game page, the puzzle
editor opened but the menu stayed on top of it, so the player had to dismiss it
before entering digits.

## What changed
- `SudokuApp::start_editor` clears `paused`, so the game menu closes when the
  editor opens, as it already does for new and pasted games. The clock stays
  stopped until the puzzle is finished or the editor is cancelled.
- Snapshot command `editor`.

## Type of change
- [x] Bug fix
- [ ] New feature
- [ ] Performance or refactoring (no behavior change intended)
- [ ] Docs, CI, or build only

## Risks & Compatibility
- None expected: the menu cannot reopen while the editor is active
  (`open_menu` returns early), and cancelling the editor resumes the previous game.

## How it was tested
- [x] `cargo test --workspace` — pass (app 33, core 10, generator 7 + validity 2, solver 4 + 7 + 13)
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass (also with `-p sudoku-app --features snapshot`)
- [x] `cargo fmt --all --check` — pass
- [x] Snapshots: New game page → editor with no menu → a digit entered.

## Checklist
- [ ] New user-facing strings (including technique names/explanations) are added to all three locales: `crates/sudoku-app/src/i18n/{en,ja,zh}.rs` — N/A (no new strings)
- [ ] Solver/core changes pass `VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity` — N/A (no solver/core changes)
- [x] UI changes are verified visually (`--features snapshot` screenshots)
- [ ] Changes to `settings.txt` or saved game / history formats preserve backward compatibility — N/A (no persistence changes)
- [ ] Matching task list in `docs/tasks/` and `README.md` are updated — N/A (not a tracked feature)
- [x] AI disclosure: Yes — the fix and records were written with AI assistance; verified with the tests, clippy, rustfmt and the snapshots listed above.
