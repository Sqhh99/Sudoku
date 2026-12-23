---
date: 2026-12-23
type: pull-request
status: ready
branch: feat-board-display
scope: [sudoku-app]
related:
  - ../plans/2026-12-23-board-display.md
  - ../work-logs/2026-12-23-board-display.md
---

# PR: feat(app): customize board colors and font, play with colors, and enlarge a cell

- **Date:** 2026-12-23
- **Branch:** `feat-board-display` → `main`
- **Related records:** [plan](../plans/2026-12-23-board-display.md), [work log](../work-logs/2026-12-23-board-display.md)

## Related
Completes `P3-06`, `P4-07` and `P4-08` in the [HoDoKu task list](../tasks/2026-12-12-hodoku-migration.md).
Contains the commits of #32 to #35 until those are merged; merge them first.

## What changed
- **Settings › Board:** change the colours of givens, digits, notes, cells and lines, separately for light and dark, and choose any installed font for the digits.
- **Colours instead of digits** (HoDoKu's ColorKu) on the board, keypad and pop-up. The nine colours can be changed.
- **Cell tab** in the side panel: large buttons for the digits, notes and colours of the selected cell.

## Type of change
- [ ] Bug fix
- [x] New feature
- [ ] Performance or refactoring (no behavior change intended)
- [ ] Docs, CI, or build only

## Risks & Compatibility
- New keys in `settings.txt`. Older versions ignore them, and files without them load as before.
- Players can choose colours that are hard to read; *Restore* brings the theme's back.

## How it was tested
- [x] `cargo test --workspace` — pass
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass
- [x] `cargo fmt --all --check` — pass
- [x] Offscreen snapshots of the new page, colour mode and the Cell tab

## Checklist
- [x] Verified scope boundaries and open items are documented
- [x] New user-facing strings (including technique names/explanations) are added to all three locales: `crates/sudoku-app/src/i18n/{en,ja,zh}.rs` (Japanese and Chinese not checked by a native speaker)
- [ ] Solver/core changes pass `VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity` — not applicable, neither is touched
- [x] UI changes are verified visually (interactive run or `--features snapshot` before/after screenshots)
- [x] Changes to `settings.txt` or saved game / history formats preserve backward compatibility (or document the migration explicitly)
- [x] Matching task list in `docs/tasks/` and `README.md` are updated
- [x] AI disclosure: Yes — the code, tests, translations and records were written with AI assistance and verified with the checks above.
