---
date: 2026-12-23
type: plan
status: done
branch: feat-board-display
scope: [sudoku-app]
related:
  - ../tasks/2026-12-12-hodoku-migration.md
---

# Plan: Board colours, font, ColorKu and cell tab (P3-06, P4-07, P4-08)

## 1. Context & Goal
Let players change how the board looks, play with colours instead of digits, and edit the selected
cell with large buttons, as in HoDoKu.

## 2. Non-goals
- Free colour values and font sizes. The app has no text field; colours come from a palette, and
  digits scale with the window.
- Colours for step highlighting. They follow the explanations in the hints.

## 3. Approach & Alternatives
- **Colours:** overrides for seven parts of the board on top of the colour theme, one set for the
  light and one for the dark appearance. A theme of the player's own would need all 16 colours.
- **Font:** any installed font for digits and notes; an unknown name falls back to the default.
- **ColorKu:** the board, keypad and pop-up show nine colours, which can be changed. Marks of a
  step become rings; eliminations also get a cross, since the ring's red may equal a colour.
- **Cell tab:** a fourth tab of the side panel instead of a floating window.

## 4. Implementation steps
1. `board_style.rs` and settings keys. 2. Theme, board, keypad. 3. Settings page. 4. Cell tab.
5. Strings, snapshots, records.

## 5. Risks & Compatibility
New keys in `settings.txt`; older versions ignore them. Players can choose unreadable colours; one
button restores the theme's.

## 6. Verification
Unit tests for the settings and the palette; snapshots.
