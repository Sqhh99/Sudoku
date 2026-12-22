---
date: 2026-12-22
type: pull-request
status: ready
branch: feat-liquid-glass
scope: [sudoku-app]
related:
  - ../work-logs/2026-12-22-liquid-glass.md
---

# PR: feat(app): add liquid glass window effect with liquid hover and motion

- **Date:** 2026-12-22
- **Branch:** `feat-liquid-glass` → `main` (base: `a2e6087`)
- **Related records:** [work log](../work-logs/2026-12-22-liquid-glass.md)

## Related
A fourth window effect next to solid, frosted glass and acrylic. Part of `P3-06` in the [HoDoKu task list](../tasks/2026-12-12-hodoku-migration.md).

## What changed
- **Liquid glass** (Settings › Appearance › Window effect): a clear window with the controls on shiny slabs. On macOS 26 and later the window is the system's own Liquid Glass; elsewhere it keeps the blur of the other glass effects. The default stays Solid.
- **Hover:** a drop of glass flows to the control or cell under the pointer, stretches on the way, flattens when pressed and sends out ripples on a click. Edges near the pointer light up.
- **Motion:** selection markers flow to the new choice; dialogs, menus, pop-ups, the side panel, hints, toasts and placed digits swing into place. This is all part of the effect: the others keep their hover colours and animations.
- Contrast tests cover text on the slabs, under the drop and in the pointer's light, for every theme over a black and a white desktop.
- `objc2` becomes a direct macOS dependency (it was in the tree already), with one more exemption from the `unsafe_code` lint, for `NativeView::new`.

## Type of change
- [ ] Bug fix
- [x] New feature
- [ ] Performance or refactoring (no behavior change intended)
- [ ] Docs, CI, or build only

## Risks & Compatibility
- `settings.txt` can now hold `visual_effect=liquid`. Older versions do not know it and fall back to solid.
- **Not looked at on Windows, or on a real macOS version before 26.** The fallback without the system glass was checked on macOS 27 by making the class lookup fail.
- With the effect on, moving the pointer without pause takes 28-40 % of one CPU core (solid effect: 7 %). Idle is about the same as before.

## How it was tested
- [x] `cargo test --workspace` (run per package, in parallel) — pass (app 46, core 10, generator 7 + validity 2, solver 4 + 7 + 13)
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass (also `-p sudoku-app --features snapshot --all-targets`)
- [x] `cargo fmt --all --check` — pass
- [x] Offscreen comparison with the previous build, ten screens — solid, frosted and acrylic are pixel-identical apart from the extra settings button and the running clock
- [x] On screen on macOS 27.3, recorded frame by frame — hover drop, markers, dialogs, menu, pop-up, side panel, toast and switch; light and dark; black and white desktops; animations off
- [ ] Windows — not run locally (no Windows machine)

## Checklist
- [x] Verified scope boundaries and open items are documented
- [x] New user-facing strings (including technique names/explanations) are added to all three locales: `crates/sudoku-app/src/i18n/{en,ja,zh}.rs`
- [ ] Solver/core changes pass `VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity` — N/A (no `sudoku-core` or `sudoku-solver` changes)
- [x] UI changes are verified visually (interactive run or `--features snapshot` before/after screenshots)
- [x] Changes to `settings.txt` or saved game / history formats preserve backward compatibility (or document the migration explicitly)
- [x] Matching task list in `docs/tasks/` (e.g., `docs/tasks/2026-12-12-hodoku-migration.md`) and `README.md` are updated if a tracked HoDoKu feature or technique was added
- [x] AI disclosure: Yes — the code, translations, tests and records were AI-generated; verified with the commands and visual checks above.
