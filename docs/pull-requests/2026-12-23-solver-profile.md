---
date: 2026-12-23
type: pull-request
status: ready
branch: feat-solver-profile
scope: [sudoku-solver, sudoku-formats, sudoku-generator, sudoku-app]
related:
  - ../plans/2026-12-23-solver-profile.md
  - ../work-logs/2026-12-23-solver-profile.md
  - ../adr/0002-solver-profile-format.md
---

# PR: feat: customize the solver, and import and export settings

- **Date:** 2026-12-23
- **Branch:** `feat-solver-profile` → `main`
- **Related records:** [plan](../plans/2026-12-23-solver-profile.md), [work log](../work-logs/2026-12-23-solver-profile.md), [ADR-0002](../adr/0002-solver-profile-format.md)

## Related
Completes `P3-02`, `P3-03` and `P3-05` in the [HoDoKu task list](../tasks/2026-12-12-hodoku-migration.md).
Contains the commits of #32 until that is merged; merge #32 first.

## What changed
- **Settings › Solver:** choose which techniques solve and which are listed, drag them into another order, change level and score, the highest score per level, and the search limits. One switch turns off all techniques that rely on a unique solution.
- **Everything follows the profile:** ratings, hints, the solution path, the list of steps and new puzzles.
- **Settings › General:** export the settings to a file and import them again. HoDoKu's `.hcfg` files work too; their solver options are used.
- **Fix:** when no puzzle of the requested level can be found, the app says so instead of waiting forever.

## Type of change
- [x] Bug fix
- [x] New feature
- [ ] Performance or refactoring (no behavior change intended)
- [ ] Docs, CI, or build only

## Risks & Compatibility
- The default profile rates, solves and generates as before.
- `settings.txt` gets `solver.*` lines, only for what differs from the defaults. Old files load unchanged; older versions of the app ignore these lines and drop them when they save.
- Switching on slow techniques, such as large mutant fish, makes the list of steps and the generator slower.
- New direct dependency: `roxmltree`, which GPUI already pulls in.

## How it was tested
- [x] `cargo test --workspace` — pass
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass
- [x] `cargo fmt --all --check` — pass
- [x] `VALIDITY_PUZZLES=500` `solver_validity` (release) — pass, now also with all limits at their highest
- [x] A `.hcfg` file written by HoDoKu itself is read correctly
- [x] Offscreen snapshots: the page in three languages, dragging, a check box, importing a `.hcfg` file
- [ ] The system's open and save dialogs — not tested, the snapshot tool cannot operate them

## Checklist
- [x] Verified scope boundaries and open items are documented
- [x] New user-facing strings (including technique names/explanations) are added to all three locales: `crates/sudoku-app/src/i18n/{en,ja,zh}.rs` (Japanese and Chinese not checked by a native speaker)
- [x] Solver/core changes pass `VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity` (run with 500)
- [x] UI changes are verified visually (interactive run or `--features snapshot` before/after screenshots)
- [x] Changes to `settings.txt` or saved game / history formats preserve backward compatibility (or document the migration explicitly)
- [x] Matching task list in `docs/tasks/` and `README.md` are updated
- [x] AI disclosure: Yes — the code, tests, translations and records were written with AI assistance and verified with the checks above.
