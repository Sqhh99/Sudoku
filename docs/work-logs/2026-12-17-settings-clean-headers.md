---
date: 2026-12-17
type: work-log
status: done
branch: settings-clean-headers
scope: [sudoku-app]
related:
  - ../pull-requests/2026-12-17-settings-clean-headers.md
---

# Work log: Remove subtitles and nav group caption from Settings dialog

- **Date:** 2026-12-17
- **Branch:** `settings-clean-headers` (base: `cf014e5`, `main`)
- **Commits:** see the commit that adds this file
- **Related:** [PR record](../pull-requests/2026-12-17-settings-clean-headers.md)

## 1. Request
> 设置页面里面，每一个设置项页面标题下方都有一排小字，比如“主题布局与动画”、“解题时在棋盘上显示的辅助”......， 想类似这样的小字，还有设置标题下方的那个偏好设置的那个小字，请都帮我去除一下，并提交pr

Remove the per-page subtitle line underneath every Settings page header (`appearance_subtitle`, `gameplay_subtitle`, `shortcuts_subtitle`, `general_subtitle`) and the `settings_nav_group` caption underneath the Settings title in the left navigation rail, then submit a pull request.

## 2. Plan
1. Remove the `settings_nav_group` caption row from the Settings navigation rail in `overlays.rs` and adjust the title bottom padding (`pb_5` → `pb_4`) so spacing to the first navigation item stays balanced.
2. Remove the subtitle line from the Settings page header in `overlays.rs`, simplify `settings_page_text` to return `(Icon, &'static str)`, and switch the header to `items_center()` + `py_4()` so the page title aligns vertically with the close button and across the split pane with the rail title.
3. Remove the five unused strings (`settings_nav_group`, `appearance_subtitle`, `gameplay_subtitle`, `shortcuts_subtitle`, `general_subtitle`) from `i18n/{mod,en,ja,zh}.rs`.
4. Verify with `cargo test --workspace`, `cargo clippy` (default and `--features snapshot`), `cargo fmt --all --check`, and offscreen snapshots of all four Settings pages.

## 3. Files changed
| File | Change & Rationale |
| --- | --- |
| `crates/sudoku-app/src/ui/overlays.rs` | Removed the `settings_nav_group` rail caption and per-page header subtitles; simplified `settings_page_text` and centered the single-line header vertically with the close button. |
| `crates/sudoku-app/src/i18n/{mod,en,ja,zh}.rs` | Removed the unused `settings_nav_group` and `*_subtitle` strings across all three locales. |

## 4. Verification
- [x] `cargo test --workspace` — pass (app 33, core 10, generator 7 + validity 2, solver 4 + 7 + 13)
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass
- [x] `cargo clippy -p sudoku-app --features snapshot --all-targets -- -D warnings` — pass
- [x] `cargo fmt --all --check` — pass
- [ ] `VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity -- --nocapture` — not run (N/A: no changes to `sudoku-core` or `sudoku-solver`).
- [x] Offscreen visual snapshots (`--features snapshot`) inspected for all four Settings pages (`Appearance`, `Gameplay`, `Shortcuts` in light mode; `General` in dark mode) in Simplified Chinese: no rail caption or header subtitles remain, and titles align cleanly across the split pane.

## 5. Open items
- None.
