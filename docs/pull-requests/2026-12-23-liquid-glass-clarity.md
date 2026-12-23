---
date: 2026-12-23
type: pull-request
status: ready
branch: fix-liquid-glass-clarity
scope: [sudoku-app]
related:
  - ../work-logs/2026-12-22-liquid-glass.md
---

# PR: fix(app): make liquid glass clear in light themes and calm clicks on digits

- **Date:** 2026-12-23
- **Branch:** `fix-liquid-glass-clarity` → `main` (base: `42bcb38`)
- **Related records:** [work log](../work-logs/2026-12-22-liquid-glass.md) (follow-up of 2026-12-23)

## Related
Refines the liquid glass effect of #24. Part of `P3-06` in the [HoDoKu task list](../tasks/2026-12-12-hodoku-migration.md).

## What changed
- **Light themes:** white slabs lay on an almost white window. The window now has a soft grey tint, slabs have a crisper outline and most cast a soft shadow, and the drop at the pointer no longer tints the text below it.
- **Clicks on digits:** digit keys, cells and the digit pop-up no longer react to a press, and a placed digit bounces only briefly. The rings of a click are gone everywhere, because those of the tool buttons ran over the digits as well.
- **Material:** slabs are clear at the rim and dense in the middle, with a reflection along the rim that depends on the direction of the light.
- The contrast test also covers small print half way into the clear rim.
- The snapshot tool can move and press the pointer (`move`, `mousedown`, `mouseup`, `sleep`).

## Type of change
- [x] Bug fix
- [ ] New feature
- [ ] Performance or refactoring (no behavior change intended)
- [ ] Docs, CI, or build only

## Risks & Compatibility
- Only the liquid glass effect changes, which is off by default.
- **Not looked at on Windows, or on a macOS version before 26.**
- With the effect on, moving the pointer without pause takes about 60 % of one CPU core (51 % before, same script).

## How it was tested
- [x] `cargo test --workspace` (run per package) — pass (app 46, core 10, generator 7 + validity 2, solver 4 + 7 + 13)
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass (also `-p sudoku-app --features snapshot --all-targets`)
- [x] `cargo fmt --all --check` — pass
- [x] Offscreen comparison with the previous build, eight screens — solid, frosted and acrylic are pixel-identical apart from the clock
- [x] A pressed digit key is pixel-identical to a hovered one; the previous build shows the rings
- [x] On screen on macOS 27.3 — light and dark, over white, black and coloured desktops
- [ ] Windows — not run locally (no Windows machine)

## Checklist
- [x] Verified scope boundaries and open items are documented
- [ ] New user-facing strings (including technique names/explanations) are added to all three locales: `crates/sudoku-app/src/i18n/{en,ja,zh}.rs` — N/A (no new strings)
- [ ] Solver/core changes pass `VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity` — N/A (no `sudoku-core` or `sudoku-solver` changes)
- [x] UI changes are verified visually (interactive run or `--features snapshot` before/after screenshots)
- [ ] Changes to `settings.txt` or saved game / history formats preserve backward compatibility (or document the migration explicitly) — N/A (no format changes)
- [ ] Matching task list in `docs/tasks/` and `README.md` are updated if a tracked HoDoKu feature or technique was added — N/A (refines a feature already listed)
- [x] AI disclosure: Yes — the code, tests and records were AI-generated; verified with the commands and visual checks above.
