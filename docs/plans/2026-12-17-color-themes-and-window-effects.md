---
date: 2026-12-17
type: plan
status: completed
branch: Sqhh99/feat-themes-visual-effects
scope: [sudoku-app]
related:
  - ../pull-requests/2026-12-17-color-themes-and-window-effects.md
  - ../work-logs/2026-12-17-color-themes-and-window-effects.md
  - ../tasks/2026-12-12-hodoku-migration.md
---

# Plan: Colour themes and window effects

## 1. Context & Goal
The app has one indigo palette in light and dark. Add a choice of colour themes, and
window materials (frosted glass, acrylic) that let a blurred desktop show through.

## 2. Non-goals
- User-defined colours and board fonts (the rest of `P3-06`).
- Blur *inside* the window (e.g. the board blurred behind a dialog): GPUI 0.3 has no
  element-level backdrop filter, so dialogs, pop-ups and the board stay opaque.
- Windows 11 Mica: it needs an OS version check GPUI does not expose, and cannot be
  tested on the development machine.

## 3. Approach & Alternatives
- `ColorTheme` is independent of `Appearance`: every theme has a light and a dark
  palette, so "System" keeps working. A flat list of themes, each fixed to light or dark,
  was rejected because it breaks following the system.
- Palettes hold only the colours that differ; step-highlighting colours are shared so
  hints look the same in every theme.
- `VisualEffect` is `Solid` (default), `Frosted` or `Acrylic`. Both glass effects use
  `WindowBackgroundAppearance::Blurred` (`NSVisualEffectView` on macOS, the acrylic accent
  policy on Windows) and differ in tint: frosted is neutral and more transparent, acrylic
  is denser and tinted with the accent.
- `Theme` gains separate tokens for the window, side panel and tooltip, so floating
  surfaces that reuse the other tokens cannot become see-through by accident.

## 4. Implementation steps
1. `theme.rs`: palettes, `ColorTheme`, `VisualEffect`, new tokens, contrast tests.
2. `settings.rs`: `color_theme` and `visual_effect` keys.
3. `main.rs`, `ui/app.rs`: apply both at start-up and at run time, including reset.
4. `ui/overlays.rs`: theme swatches and effect control; `i18n/`: strings in three locales.
5. `snapshot.rs`: commands; `README.md`, task list, work log.

## 5. Risks & Compatibility
- `settings.txt` gains two optional keys. Missing or unknown values fall back to the
  current look; older versions ignore the new keys.
- Text over glass depends on the desktop behind it. Tints are dense enough for
  a black or white backdrop, enforced by a test.

## 6. Verification plan
Workspace tests, clippy (default and `snapshot`), `cargo fmt --check`, snapshots of every
theme in both appearances, and an on-screen check of the blur on macOS.
