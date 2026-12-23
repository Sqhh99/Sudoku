---
date: 2026-12-23
type: work-log
status: done
branch: feat-board-display
scope: [sudoku-app]
related:
  - ../plans/2026-12-23-board-display.md
  - ../pull-requests/2026-12-23-board-display.md
  - ../tasks/2026-12-12-hodoku-migration.md
---

# Work log: Board colours, font, ColorKu and cell tab (P3-06, P4-07, P4-08)

- **Date:** 2026-12-23
- **Branch:** `feat-board-display`
- **Commits:** see the commit that adds this file
- **Related:** [PR record](../pull-requests/2026-12-23-board-display.md), [plan](../plans/2026-12-23-board-display.md), [task list](../tasks/2026-12-12-hodoku-migration.md)

## 1. Request
> I have merged all the PRs. Please go ahead and complete the remaining tasks—you can submit the
> changes in multiple batches if a single submission would be too large. From now on, there's no
> need to check with me again after finishing each part.

This is the fifth batch.

## 2. Plan
As in the [plan](../plans/2026-12-23-board-display.md).

## 3. Files changed
| File | Change & Rationale |
| --- | --- |
| `crates/sudoku-app/src/board_style.rs` | New: colour overrides, digit colours, font, and the palette to choose from |
| `crates/sudoku-app/src/theme.rs` | `with_board_style` puts the player's changes on top of the colour theme |
| `crates/sudoku-app/src/settings.rs` | Five new keys; one test fixture instead of two copies |
| `crates/sudoku-app/src/ui/board_settings.rs` | New: *Settings › Board* with a sample, palette and font list |
| `crates/sudoku-app/src/ui/cell_tab.rs` | New: *Cell* tab with digits, notes and colours |
| `crates/sudoku-app/src/ui/{board,components,layout}.rs` | Colours instead of digits on the board, keypad and pop-up; board font |
| `crates/sudoku-app/src/{assets,main,snapshot}.rs`, `ui/{app,mod,overlays,panel}.rs`, `i18n/*` | Wiring, icons, snapshot commands, strings |

## 4. Verification
- [x] `cargo test --workspace` — pass
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass
- [x] `cargo fmt --all --check` — pass
- [x] Offscreen snapshots: Board page (English), changed cell colour, Georgia as font in the light
  appearance, colour mode with notes and with a hint in both appearances, Cell tab for one cell, a
  given and several cells

Not verified: the font list scrolled by hand, and Japanese and Chinese texts by a native speaker.

## 5. Decisions
- Overrides are kept per appearance, not per colour theme: a light cell colour is useless in the
  dark appearance, but a font colour usually suits every theme.
- Givens have a ring in colour mode, as they have no other mark there.
- The keypad writes the digit into each colour, so that notations like `r3c7<>8` can be followed.

## 6. Open items
- Colours come from a palette of 96; there is no field for a hexadecimal value. The settings file
  accepts any.
- Thumbnails in the history do not use the overrides for cells.
