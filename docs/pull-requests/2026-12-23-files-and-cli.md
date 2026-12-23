---
date: 2026-12-23
type: pull-request
status: ready
branch: feat-files-and-cli
scope: [sudoku-solver, sudoku-formats, sudoku-cli, sudoku-generator, sudoku-app]
related:
  - ../plans/2026-12-23-files-and-cli.md
  - ../work-logs/2026-12-23-files-and-cli.md
---

# PR: feat: open and share puzzle files, find backdoors, and add a command line tool

- **Date:** 2026-12-23
- **Branch:** `feat-files-and-cli` → `main`
- **Related records:** [plan](../plans/2026-12-23-files-and-cli.md), [work log](../work-logs/2026-12-23-files-and-cli.md)

## Related
Completes `P4-06`, `P5-01`, `P5-02` and `P5-05` in the [HoDoKu task list](../tasks/2026-12-12-hodoku-migration.md).
Contains the commits of #32 and #33 until those are merged; merge them first.

## What changed
- **Share & export** in the game menu copies the position in six text formats and saves it as HoDoKu `.hsol`, SimpleSudoku `.ss` or text.
- **Open file (`⌘O`)** and **paste** read all of these formats and keep placed digits and eliminated candidates.
- **Backdoors** in the Stats tab: up to three digits or eliminations after which singles solve the rest. A click selects the cells.
- **`sudoku-cli`:** generate, solve, filter, sort and convert puzzles and whole collections, and check the solver against HoDoKu's step libraries.
- **Fix:** Unique and Hidden Rectangles are also found when one of their candidates is already eliminated, as in HoDoKu.

## Type of change
- [x] Bug fix
- [x] New feature
- [ ] Performance or refactoring (no behavior change intended)
- [ ] Docs, CI, or build only

## Risks & Compatibility
- Some ratings change because more Unique Rectangles are found. On 1,000 random puzzles, 966 now have the same level as in HoDoKu (962 before).
- The example `sudoku_cli` is gone; `sudoku-cli` replaces it.
- New dependencies: `zip` (for `.hsol`) and `clap` with its derive macros (command line tool only).

## How it was tested
- [x] `cargo test --workspace` — pass
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass
- [x] `cargo fmt --all --check` — pass
- [x] `VALIDITY_PUZZLES=200` `solver_validity` (release) — pass
- [x] Files written by HoDoKu are read, our text formats equal its output, and HoDoKu's classes read our `.hsol` file
- [x] 420 of 425 steps found by HoDoKu are found; the other five are listed in the work log
- [x] Offscreen snapshots of the share page, an opened file and the backdoor search
- [ ] The system's open and save dialogs — not tested, the snapshot tool cannot operate them

## Checklist
- [x] Verified scope boundaries and open items are documented
- [x] New user-facing strings (including technique names/explanations) are added to all three locales: `crates/sudoku-app/src/i18n/{en,ja,zh}.rs` (Japanese and Chinese not checked by a native speaker)
- [x] Solver/core changes pass `VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity`
- [x] UI changes are verified visually (interactive run or `--features snapshot` before/after screenshots)
- [x] Changes to `settings.txt` or saved game / history formats preserve backward compatibility (or document the migration explicitly) — formats unchanged
- [x] Matching task list in `docs/tasks/` and `README.md` are updated
- [x] AI disclosure: Yes — the code, tests, translations and records were written with AI assistance and verified with the checks above.
