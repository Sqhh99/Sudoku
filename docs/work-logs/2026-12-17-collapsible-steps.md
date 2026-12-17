---
date: 2026-12-17
type: work-log
status: done
branch: collapsible-steps
scope: [sudoku-app]
related:
  - ../pull-requests/2026-12-17-collapsible-steps.md
---

# Work log: Collapsible technique groups in the Steps tab

- **Date:** 2026-12-17
- **Branch:** `collapsible-steps` (base: `cf014e5`, `main`)
- **Commits:** see the commit that adds this file
- **Related:** [PR record](../pull-requests/2026-12-17-collapsible-steps.md)

## 1. Request
> 你了解一下这个项目，这个侧边栏的步骤页面，是否可以做成可折叠的样式，可以先使用html绘制，我看看效果
>
> 使用方案a吧， 不过那个“点击分组标题折叠，点击步骤预览”的小字可以去除，并且全部展开的功能按钮可以去除，默认就是全部折叠，请帮我完成这个功能，并提交pr

Make the sidebar **Steps** tab collapsible using separate per-technique cards (Option A from the interactive HTML preview), with all groups collapsed by default, no helper caption line underneath the step count, and no "Expand all / Collapse all" button.

## 2. Plan
1. Add the Lucide `chevron-down.svg` icon asset and `Icon::ChevronDown` variant.
2. Add `expanded_step_groups: HashSet<Technique>` session state to `SudokuApp` (empty by default, cleared in `edited()` and `start_game()`), with a `toggle_step_group` handler.
3. Update `render_steps_tab` in `panel.rs`:
   - Remove the `t.steps_hint` caption line.
   - Make each technique group card header clickable with a hover background and `ChevronRight` / `ChevronDown` indicator.
   - Render step rows only when the group is expanded.
   - Show a compact `previewing_badge` pill and accent-tinted card border on collapsed headers that contain the currently previewed step.
4. Remove the now-unused `steps_hint` field from `i18n/{mod,en,ja,zh}.rs`.
5. Add a `stepgroup:<i>` snapshot command to `snapshot.rs` for offscreen visual verification and update `README.md`.
6. Run tests, clippy (default + `snapshot` feature), rustfmt, and offscreen visual snapshots.

## 3. Files changed
| File | Change & Rationale |
| --- | --- |
| `assets/icons/chevron-down.svg` | Embedded Lucide chevron-down icon for expanded technique cards. |
| `crates/sudoku-app/src/assets.rs` | Registered `Icon::ChevronDown`. |
| `crates/sudoku-app/src/ui/app.rs` | Added `expanded_step_groups: HashSet<Technique>` (collapsed by default, reset on board edits and new games) and `toggle_step_group`. |
| `crates/sudoku-app/src/ui/panel.rs` | Made technique cards in `render_steps_tab` collapsible, added collapsed preview indicator (`previewing_badge` + accent border), and removed the `steps_hint` caption. |
| `crates/sudoku-app/src/i18n/{mod,en,ja,zh}.rs` | Removed the unused `steps_hint` string field across all three locales. |
| `crates/sudoku-app/src/snapshot.rs` | Added `stepgroup:<i>` command to toggle the i-th visible technique group during offscreen snapshot runs. |
| `README.md` | Noted that the Steps tab uses collapsible technique cards collapsed by default. |

## 4. Verification
- [x] `cargo test --workspace` — pass (app 33, core 10, generator 7 + validity 2, solver 4 + 7 + 13)
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass
- [x] `cargo clippy -p sudoku-app --features snapshot --all-targets -- -D warnings` — pass
- [x] `cargo fmt --all --check` — pass
- [ ] `VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity -- --nocapture` — not run (N/A: no changes to `sudoku-core` or `sudoku-solver`).
- [x] Offscreen visual snapshots (`--features snapshot`) inspected:
  - Hard puzzle (10 steps, 1 group) in zh/light and en/dark: collapsed default, expanded with preview, and collapsed with preview badge + accent border.
  - Multi-group puzzle (657 steps across 13+ techniques) in zh/light and ja/dark: all groups collapsed cleanly in one screen, single group expanded with preview, and collapsed group showing Japanese `プレビュー中` without overflow.

## 5. Open items
- None. Expand/collapse state is intentionally session-only (not persisted to `settings.txt`) and resets when the grid changes.
