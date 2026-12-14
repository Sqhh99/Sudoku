---
date: 2026-12-14
type: work-log
status: done
branch: sidebar-redesign
scope: [sudoku-app]
related:
  - ../tasks/2026-12-14-sidebar-redesign.md
---

# Work log: Sidebar four-tab redesign

- **Date:** 2026-12-14
- **Branch:** `sidebar-redesign` (base: `c614918`, `main`)
- **Commits:** see the commit that adds this file
- **Related:** [Task list](../tasks/2026-12-14-sidebar-redesign.md) (P1-01 … P4-02)

## 1. Request
> @docs/tasks/2026-12-14-sidebar-redesign.md , Could you help me complete this task?

The task list quotes the original request:
> Redesign the sidebar across all four tabs (Hint, Steps, Path, and Stats). Improve the Hint tab layout and remove unnecessary or duplicate bottom actions—such as Paste Puzzle and Enter Puzzle, the "Reveal Solution" button (too cheaty), and "Solve to Next Technique" (redundant). Refine the layout of all four tabs, starting from an HTML preview.

**Open decision, resolved by default:** Reveal Solution and Solve to Next Technique
are removed from the **sidebar only**. They stay in the menu bar (`menus.rs`) and keep
their shortcuts (`actions.rs`, `⇧S` for Solve to Next). Removing those too would
change documented shortcuts, and that is easy to do later if wanted. Paste and Enter
Puzzle remain in the game menu (New Game / Import Puzzle page) and in the menu bar.

## 2. Plan
1. Tab bar: four equal-width tabs (custom `tab_button`, `flex_1` + truncating label).
2. Session-only filter state: `StepFilter { All, Advanced, Singles }` and `path_key_only`.
3. Hint tab: hero idle card with an `H` keycap cue; hint card with a 1/2 → 2/2 stage
   indicator, difficulty and category pills, accent formula box with effect chips,
   framed legend, equal Dismiss / Apply buttons.
4. Quick tools: 2×2 grid (Set all singles, Fill candidates, Copy puzzle, Restart),
   pinned to the bottom of the tab via a `min_h_full` column. On short windows the
   tools go below the hint and are reached by scrolling.
5. Steps: count and filter pills, one card per technique, placement and elimination
   chips, selected row with accent stripe and "Previewing" badge, empty state when
   a filter yields nothing.
6. Path: summary card (Steps left, Score, Hardest), difficulty composition bar and
   legend, "Key techniques only" toggle, numbered timeline that expands the
   selected row. Hidden singles fold into "+N singles" rows; numbers stay the
   original path indices.
7. Stats: rating hero (meter, difficulty, score, hardest technique, logical steps),
   aligned technique bars with `×N`, "This game" card with a progress bar and
   Time / Mistakes / Hints tiles; Invalid / Multiple / Analysing kept as cards.
8. Strings in en/ja/zh, orphaned strings removed, snapshot commands, README.

## 3. Files changed
| File | Change & Rationale |
| --- | --- |
| `crates/sudoku-app/src/ui/panel.rs` | Rewritten as planned above. New building blocks: `tab_button`, `pill`, `filter_toggle`, `section`, `hairline`, `effect_chips`, `pattern_note`, `formula`, `step_row`, `path_row`, `skipped_row`, `metric`, `kpi`. |
| `crates/sudoku-app/src/ui/app.rs` | `StepFilter` (with `accepts`), `step_filter` and `path_key_only` fields, `set_step_filter` and `toggle_path_key_only`. Each drops a preview its filter hides. Unit test for the filter split. |
| `crates/sudoku-app/src/ui/components.rs` | `Button` labels truncate with an ellipsis instead of overflowing. |
| `crates/sudoku-app/src/theme.rs` | `Theme::ink`: readable text on a tint of a colour (generalises `difficulty_text`), used by effect chips. |
| `crates/sudoku-app/src/i18n/{mod,en,ja,zh}.rs` | Strings added for quick tools, shortcut, hint stages, filters, Previewing badge, steps count/hint, filter empty state, Path summary and toggle, folded singles, Stats progress. Removed `game_caption`, `enter_puzzle`, `next_step`, `steps_available`, `path_summary`, `givens`, `empty_cells`. Japanese "Set all singles" shortened to 全シングル配置 so it fits the 2×2 grid. Placeholder test updated. |
| `crates/sudoku-app/src/snapshot.rs` | `previewstep:<i>`, `stepfilter:all|advanced|singles`, `pathkey` commands. |
| `crates/sudoku-app/src/game.rs`, `crates/sudoku-app/src/assets.rs`, `assets/icons/{fast-forward,wand-sparkles}.svg` | Removed `Game::solution` and the two icons, left unused by the removed sidebar buttons. |
| `README.md` | Side panel tab descriptions. |

## 4. Verification
- [x] `cargo test --workspace` — pass (app 20, core 10, generator 3 + validity 2, solver 4)
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass (also
  `-p sudoku-app --features snapshot --all-targets`)
- [x] `cargo fmt --all --check` — pass
- [ ] `VALIDITY_PUZZLES=200 … solver_validity` — not run; not applicable (no change to
  `sudoku-core` or `sudoku-solver`).
- [x] Offscreen snapshots (`--features snapshot`), inspected:
  - **Hint tab** in en/ja/zh: idle hero, Area (1/2), Full (2/2) and quick tools.
  - **Steps tab**: the All / Advanced / Singles filters, a previewed row, singles with an inline unit, and advanced steps with their pattern line.
  - **Path tab**: summary and composition bar, the key-techniques timeline with folded singles, an expanded selected row, and the empty state when only singles remain.
  - **Stats tab**: the rating hero, technique bars and "This game" tiles.
  - **Themes and sizes**: dark theme for every tab, and a short window (1100×560) where the quick tools move below the hint.

Not verified on screen: real mouse hover/click on the new rows and pills (snapshot
commands call the same handlers); the Invalid / Multiple stats cards (layout unchanged
apart from the card wrapper).

## 5. Open items
- Whether to also drop Reveal Solution / Solve to Next Technique from the menu bar and
  shortcuts (see the decision above).
- Path rows truncate long technique names when the effect column is present (the
  selected row shows everything).
