---
date: 2026-12-17
type: pull-request
status: ready
branch: Sqhh99/feat-sidebar-hint-redesign
scope: [sudoku-app]
related:
  - ../work-logs/2026-12-17-remove-sidebar-hint-tab.md
---

# PR: feat(app): remove sidebar Hint tab and move Restart & Copy to pause menu

- **Date:** 2026-12-17
- **Branch:** `Sqhh99/feat-sidebar-hint-redesign` → `main` (base: `cf014e5`)
- **Related records:** [work log](../work-logs/2026-12-17-remove-sidebar-hint-tab.md)

## Related
The sidebar's Hint tab and quick-tools section duplicated hint triggers and cluttered the side panel, while Restart and Copy puzzle fit more naturally alongside Continue on the pause menu.

## What changed
- **Removed the sidebar Hint tab and quick tools:** The side panel now displays three evenly spaced tabs (`Steps`, `Path`, `Stats`) and defaults to `Steps`, while preserving the custom puzzle editor placeholder when entering a puzzle.
- **Kept hints available in every layout:** When the keypad sits beside the board, hints display in the compact card above the keypad; when the keypad sits below the board (e.g., with the side panel open) or in minimalist mode, hints display in the slim banner above the board without overflowing vertically.
- **Pause menu action row:** Placed **Continue**, **Restart**, and **Copy puzzle** on a single 44px row in the pause menu with **Continue** and **Restart** side by side. Clicking **Restart** on an unmodified board now closes the pause menu cleanly instead of doing nothing.
- **Cleaned up unused assets and localization strings:** Removed `Icon::Highlighter`, `Icon::ListChecks`, and i18n strings/`category` helpers that were only referenced by the removed Hint tab across `en`, `ja`, and `zh`.

## Type of change
- [ ] Bug fix
- [x] New feature
- [ ] Performance or refactoring (no behavior change intended)
- [ ] Docs, CI, or build only

## Risks & Compatibility
- **Solving helpers:** `Set all singles` and `Fill candidates` were previously also reachable from the removed quick-tools grid; both remain available via the menu bar and keyboard shortcuts (`S`, `⇧R`).
- **Persistence / settings:** No changes to `settings.txt`, saved games, or history formats.

## How it was tested
- [x] `cargo test --workspace` — pass (app 33, core 10, generator 7 + validity 2, solver 4 + 7 + 13)
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass (also `-p sudoku-app --features snapshot --all-targets`)
- [x] `cargo fmt --all --check` — pass
- [x] Offscreen snapshots (`wait,lang:zh,hint|hint|menu|lang:en|lang:ja,theme|continue,sidepanel,hint,hint`): verified 3-tab sidebar, hint banner with side panel open, and single-row Continue / Restart / Copy buttons on the pause menu across Chinese (light), English (light), and Japanese (dark) with no clipping.

## Checklist
- [ ] New user-facing strings (including technique names/explanations) are added to all three locales: `crates/sudoku-app/src/i18n/{en,ja,zh}.rs` — N/A (only unused Hint-tab strings removed symmetrically from all three locales)
- [ ] Solver/core changes pass `VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity` — N/A (no solver/core changes)
- [x] UI changes are verified visually (`--features snapshot` screenshots)
- [ ] Changes to `settings.txt` or saved game / history formats preserve backward compatibility — N/A (no persistence changes)
- [ ] Matching task list in `docs/tasks/` and `README.md` are updated — N/A (not a tracked HoDoKu feature)
- [x] AI disclosure: Yes — the UI changes, cleanup, and records were written with AI assistance and verified with workspace tests, clippy, rustfmt, and offscreen visual snapshots.
