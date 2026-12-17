---
date: 2026-12-17
type: work-log
status: done
branch: Sqhh99/feat-themes-visual-effects
scope: [sudoku-app]
related:
  - ../pull-requests/2026-12-17-color-themes-and-window-effects.md
  - ../plans/2026-12-17-color-themes-and-window-effects.md
  - ../tasks/2026-12-12-hodoku-migration.md
---

# Work log: Colour themes and window effects

- **Date:** 2026-12-17
- **Branch:** `Sqhh99/feat-themes-visual-effects` (base: `e6d2e51`)
- **Commits:** see the commit that adds this file
- **Related:** [plan](../plans/2026-12-17-color-themes-and-window-effects.md), task `P3-06`

## 1. Request
> Could you please add more color themes, as well as options for visual effects—such as acrylic materials or a frosted glass (blur) effect?

## 2. Plan
Followed the [plan](../plans/2026-12-17-color-themes-and-window-effects.md). One addition:
faint text is darker (lighter in dark mode) with a glass effect, because the keypad's
digit counts washed out in the first snapshots.

## 3. Files changed
| File | Change & Rationale |
| --- | --- |
| `crates/sudoku-app/src/theme.rs` | `ColorTheme` (eight light/dark palettes) and `VisualEffect`; `window`, `panel` and `tooltip` tokens so only surfaces lying on the window turn translucent; contrast, hue and opacity tests. |
| `crates/sudoku-app/src/settings.rs` | Optional `color_theme` and `visual_effect` keys; missing or unknown values keep the previous look. |
| `crates/sudoku-app/src/main.rs`, `ui/app.rs` | Apply both at start-up, on change, on system appearance change and on reset, through one `apply_theme`. |
| `crates/sudoku-app/src/ui/overlays.rs` | Theme tiles and the window effect control on the Appearance page. |
| `crates/sudoku-app/src/ui/panel.rs`, `ui/components.rs` | Translucent side panel without its shadow (it would show through); opaque tooltips. |
| `crates/sudoku-app/src/i18n/{mod,en,ja,zh}.rs` | Names and captions in all three locales. |
| `crates/sudoku-app/src/snapshot.rs` | `colortheme:` and `effect:` commands. |
| `README.md`, `docs/tasks/2026-12-12-hodoku-migration.md` | Feature description; `P3-06` in progress. |

## 4. Verification
- [x] `cargo test --workspace` — pass (app 39, six of them new)
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass (also `-p sudoku-app --features snapshot`)
- [x] `cargo fmt --all --check` — pass
- [x] Offscreen snapshots — all eight themes in light and dark, the Appearance page in Chinese (light, dark) and Japanese (640x700 window), reset to defaults
- [x] On-screen check on macOS 27 — desktop is blurred behind the window for both effects, switched at run time, with the settings dialog and game menu open
- [ ] `VALIDITY_PUZZLES=200 ... solver_validity` — not run (no `sudoku-core` or `sudoku-solver` changes)
- [ ] Windows — not built, not tested; needs a check of the acrylic effect and of moving or resizing the window with it on
- [x] Starting with a theme and glass effect already in `settings.txt` (throwaway home directory) — both load and the window is translucent; the blur itself was not looked at on screen in this case

## 5. Open items
- Blur inside the window (behind dialogs) is not possible with GPUI 0.3.
- Windows 11 Mica, user-defined colours and board fonts are left out (see the plan).
