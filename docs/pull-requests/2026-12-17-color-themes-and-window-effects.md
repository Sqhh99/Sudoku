---
date: 2026-12-17
type: pull-request
status: ready
branch: Sqhh99/feat-themes-visual-effects
scope: [sudoku-app]
related:
  - ../plans/2026-12-17-color-themes-and-window-effects.md
  - ../work-logs/2026-12-17-color-themes-and-window-effects.md
---

# PR: feat(app): add color themes and frosted glass / acrylic window effects

- **Date:** 2026-12-17
- **Branch:** `Sqhh99/feat-themes-visual-effects` → `main` (base: `e6d2e51`)
- **Related records:** [plan](../plans/2026-12-17-color-themes-and-window-effects.md), [work log](../work-logs/2026-12-17-color-themes-and-window-effects.md)

## Related
The app had a single indigo palette and an opaque window. This covers the built-in themes part of `P3-06` in the [HoDoKu task list](../tasks/2026-12-12-hodoku-migration.md).

## What changed
- **Color themes** (Settings › Appearance): Indigo (the existing look, still the default), Ocean, Forest, Plum, Sepia, Nord, Solarized and Graphite. Each has a light and a dark palette, so System / Light / Dark keeps working.
- **Window effects:** Solid (default), Frosted glass (neutral, clearer) and Acrylic (denser, tinted with the accent). Both glass effects blur the desktop behind the window. The board, dialogs and pop-ups stay opaque, since GPUI 0.3 cannot blur the window's own content.
- Tests check the contrast of every theme, text over glass on a black or white desktop, and that accents do not look like the red of a wrong digit.
- `colortheme:` and `effect:` snapshot commands.

## Type of change
- [ ] Bug fix
- [x] New feature
- [ ] Performance or refactoring (no behavior change intended)
- [ ] Docs, CI, or build only

## Risks & Compatibility
- `settings.txt` gains two optional keys, `color_theme` and `visual_effect`. Missing or unknown values keep the current look; older versions ignore the keys.
- **Not built or tested on Windows.** Before a release, someone needs to check the acrylic effect there, including moving and resizing the window.

## How it was tested
- [x] `cargo test --workspace` — pass
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass (also `-p sudoku-app --features snapshot --all-targets`)
- [x] `cargo fmt --all --check` — pass
- [x] Offscreen snapshots of all eight themes in light and dark, and of the Appearance page in Chinese and Japanese
- [x] On-screen check on macOS 27: the desktop is blurred for both effects when switched at run time
- [x] Starting with a theme and glass effect already saved: both load (checked offscreen)
- [ ] Windows — not run (no Windows machine)

## Checklist
- [x] Verified scope boundaries and open items are documented
- [x] New user-facing strings (including technique names/explanations) are added to all three locales: `crates/sudoku-app/src/i18n/{en,ja,zh}.rs`
- [ ] Solver/core changes pass `VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity` — N/A (no `sudoku-core` or `sudoku-solver` changes)
- [x] UI changes are verified visually (interactive run or `--features snapshot` before/after screenshots)
- [x] Changes to `settings.txt` or saved game / history formats preserve backward compatibility (or document the migration explicitly)
- [x] Matching task list in `docs/tasks/` (e.g., `docs/tasks/2026-12-12-hodoku-migration.md`) and `README.md` are updated if a tracked HoDoKu feature or technique was added
- [x] AI disclosure: Yes — the code, palettes, translations, tests and records were AI-generated; verified with the commands and visual checks above.
