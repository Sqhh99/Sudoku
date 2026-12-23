---
date: 2026-12-23
type: pull-request
status: ready
branch: feat-print-export
scope: [sudoku-print, sudoku-cli, sudoku-app]
related:
  - ../plans/2026-12-23-print-and-export.md
  - ../work-logs/2026-12-23-print-and-export.md
---

# PR: feat: save pictures of the board and print puzzles, solutions and booklets

- **Date:** 2026-12-23
- **Branch:** `feat-print-export` → `main`
- **Related records:** [plan](../plans/2026-12-23-print-and-export.md), [work log](../work-logs/2026-12-23-print-and-export.md)

## Related
Completes `P5-03` and `P5-04`, the last open items of the [HoDoKu task list](../tasks/2026-12-12-hodoku-migration.md).
Contains the commits of #32 to #36 until those are merged; merge them first.

## What changed
- **Print & pictures** in the game menu:
  - a PNG picture of the board as shown, with colours and the current hint, 500 to 2000 pixels wide;
  - a PDF with the puzzle, or with a board for every step of the solution that is not a single;
  - a PDF booklet of new puzzles: how many per level and for the trained techniques, one to six per page, with or without ratings, candidates and solutions, and optionally with the pages arranged for folding.
- **`sudoku-cli picture`** and **`sudoku-cli print`** do the same for any puzzles.
- The new crate `sudoku-print` draws all of this.

## Type of change
- [ ] Bug fix
- [x] New feature
- [ ] Performance or refactoring (no behavior change intended)
- [ ] Docs, CI, or build only

## Risks & Compatibility
- New direct dependencies: `pdf-writer`, and `resvg` and `flate2`, which were already in the build through other crates.
- Documents use the system's fonts, so they look slightly different on Windows.

## How it was tested
- [x] `cargo test --workspace` — pass
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass
- [x] `cargo fmt --all --check` — pass
- [x] PDF and PNG files looked at, with English and Japanese text, chains and folded pages
- [ ] The save dialog, opening the PDF in the viewer, and a real print — not tested

## Checklist
- [x] Verified scope boundaries and open items are documented
- [x] New user-facing strings (including technique names/explanations) are added to all three locales: `crates/sudoku-app/src/i18n/{en,ja,zh}.rs` (Japanese and Chinese not checked by a native speaker)
- [ ] Solver/core changes pass `VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity` — not applicable, neither is touched
- [x] UI changes are verified visually (interactive run or `--features snapshot` before/after screenshots)
- [x] Changes to `settings.txt` or saved game / history formats preserve backward compatibility (or document the migration explicitly) — formats unchanged
- [x] Matching task list in `docs/tasks/` and `README.md` are updated
- [x] AI disclosure: Yes — the code, tests, translations and records were written with AI assistance and verified with the checks above.
