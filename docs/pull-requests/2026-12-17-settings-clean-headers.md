---
date: 2026-12-17
type: pull-request
status: ready
branch: settings-clean-headers
scope: [sudoku-app]
related:
  - ../work-logs/2026-12-17-settings-clean-headers.md
---

# PR: style(app): remove redundant subtitles and nav group caption from Settings

- **Date:** 2026-12-17
- **Branch:** `settings-clean-headers` → `main` (base: `cf014e5`)
- **Related records:** [work log](../work-logs/2026-12-17-settings-clean-headers.md)

## Related
Simplifies the Settings modal chrome by removing redundant descriptive subtitles under each section header (`Appearance`, `Gameplay`, `Shortcuts`, `General`) and the `Preferences` group label under the Settings title in the left navigation rail.

## What changed
- **Settings navigation rail:** removed the `settings_nav_group` caption above the section list and tuned the title bottom spacing (`pb_4`) to keep rhythm clean.
- **Settings page header:** removed the subtitle line below the section title on all four pages (`Appearance`, `Gameplay`, `Shortcuts`, `General`), simplified `settings_page_text`, and vertically centered the single-line title with the close button (`items_center` + `py_4`).
- **i18n cleanup:** removed the five now-unused fields (`settings_nav_group`, `appearance_subtitle`, `gameplay_subtitle`, `shortcuts_subtitle`, `general_subtitle`) from `crates/sudoku-app/src/i18n/{mod,en,ja,zh}.rs`.

## Type of change
- [ ] Bug fix
- [ ] New feature
- [x] Performance or refactoring (no behavior change intended)
- [ ] Docs, CI, or build only

## Risks & Compatibility
- None. Pure UI presentation and unused i18n string cleanup; no changes to `settings.txt`, saved games, or solver logic.

## How it was tested
- [x] `cargo test --workspace` — pass (app 33, core 10, generator 7 + validity 2, solver 4 + 7 + 13)
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass (also `-p sudoku-app --features snapshot --all-targets`)
- [x] `cargo fmt --all --check` — pass
- [x] Offscreen visual snapshots (`--features snapshot`) inspected across all four Settings pages (`Appearance`, `Gameplay`, `Shortcuts`, `General`) in light and dark themes.

## Checklist
- [x] Verified scope boundaries and open items are documented
- [ ] New user-facing strings (including technique names/explanations) are added to all three locales: `crates/sudoku-app/src/i18n/{en,ja,zh}.rs` — N/A (no new strings added; removed five unused strings from all three locales)
- [ ] Solver/core changes pass `VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity` — N/A (no `sudoku-core` or `sudoku-solver` changes)
- [x] UI changes are verified visually (`--features snapshot` screenshots inspected for all four Settings pages in light and dark themes)
- [ ] Changes to `settings.txt` or saved game / history formats preserve backward compatibility (or document the migration explicitly) — N/A (no persistence changes)
- [ ] Matching task list in `docs/tasks/` (e.g., `docs/tasks/2026-12-12-hodoku-migration.md`) and `README.md` are updated if a tracked HoDoKu feature or technique was added — N/A (visual polish only)
- [x] AI disclosure: Yes — the Settings layout cleanup, i18n removal, and records were written with AI assistance; verified with `cargo test --workspace`, `cargo clippy`, `cargo fmt --all --check`, and inspected offscreen snapshots.
