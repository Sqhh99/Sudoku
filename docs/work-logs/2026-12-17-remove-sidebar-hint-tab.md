---
date: 2026-12-17
type: work-log
status: done
branch: Sqhh99/feat-sidebar-hint-redesign
scope: [sudoku-app]
related: [docs/work-logs/2026-12-14-sidebar-redesign.md, docs/work-logs/2026-12-14-pause-menu-and-game-history.md]
---

# Work log: Remove sidebar Hint tab and move Restart & Copy to pause menu

- **Date:** 2026-12-17
- **Branch:** `Sqhh99/feat-sidebar-hint-redesign`

## 1. Request
> 算了，帮我将侧边栏的提示页面去除吧，重新开始按钮和复制按钮做在暂停页面，这两个按钮可以和继续按钮做在一行，继续按钮和重新开启按钮挨在一起

## 2. Changes
- **Sidebar (`panel.rs`, `app.rs`, `snapshot.rs`):** Removed `Panel::Hint`, the Hint tab, the hint card, and the quick-tools footer. The side panel now has three tabs (`Steps`, `Path`, `Stats`) and defaults to `Panel::Steps`, while keeping the custom-editor empty state when entering a puzzle.
- **Hint display routing (`layout.rs`):** Hints now render in the compact card above the keypad whenever the keypad is beside the board, and in the slim banner above the board when the keypad is below the board or in minimalist mode. This ensures hints remain visible and never overflow vertically with the side panel open.
- **Pause menu (`overlays.rs`, `app.rs`):** Placed **Continue** (`menu-continue`), **Restart** (`menu-restart`), and **Copy puzzle** (`menu-copy`) on a single 44px action row in `render_menu_main`, with **Continue** and **Restart** adjacent. `SudokuApp::restart` also closes the pause menu if the board is already at its initial state.
- **Cleanup (`assets.rs`, `i18n/{mod,en,ja,zh}.rs`):** Removed icon variants (`Highlighter`, `ListChecks`) and localization strings (`tab_hint`, `quick_tools`, hint legend labels, `category`, etc.) that were only used by the removed sidebar Hint tab.

## 3. Files changed
| File | Change & Rationale |
| --- | --- |
| `crates/sudoku-app/src/ui/panel.rs` | Remove Hint tab, hint card, formula/legend helpers, and quick-tools footer; keep editor empty state. |
| `crates/sudoku-app/src/ui/app.rs` | Remove `Panel::Hint`, default panel to `Panel::Steps`, stop switching to `Panel::Hint` on `hint()`, close pause menu on no-op `restart()`. |
| `crates/sudoku-app/src/ui/layout.rs` | Route hints to the slim board banner when keypad is below the board or in minimalist mode, and to the compact card when keypad is beside the board. |
| `crates/sudoku-app/src/ui/overlays.rs` | Put Continue, Restart, and Copy puzzle on one row in `render_menu_main` (Continue next to Restart). |
| `crates/sudoku-app/src/snapshot.rs` | Update `panel:` command default from `Panel::Hint` to `Panel::Steps`. |
| `crates/sudoku-app/src/assets.rs` | Remove unused `Highlighter` and `ListChecks` icon variants. |
| `crates/sudoku-app/src/i18n/{mod,en,ja,zh}.rs` | Remove strings and `category` helper that were only referenced by the removed Hint tab. |

## 4. Verification
- [x] `cargo test --workspace` — pass (app 33, core 10, generator 7 + validity 2, solver 4 + 7 + 13)
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass (also `-p sudoku-app --features snapshot --all-targets`)
- [x] `cargo fmt --all --check` — pass
- [ ] `VALIDITY_PUZZLES=200 … solver_validity` — not applicable (no `sudoku-core` or `sudoku-solver` change)
- [x] Offscreen snapshots (`wait,lang:zh,hint|hint|menu|lang:en|lang:ja,theme|continue,sidepanel,hint,hint`): visually verified 3-tab sidebar, top hint bar with side panel open, and single-row Continue / Restart / Copy buttons on the pause menu in Chinese (light), English (light), and Japanese (dark) with no text clipping.
