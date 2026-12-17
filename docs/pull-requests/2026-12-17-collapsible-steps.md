---
date: 2026-12-17
type: pull-request
status: ready
branch: collapsible-steps
scope: [sudoku-app]
related:
  - ../work-logs/2026-12-17-collapsible-steps.md
---

# PR: feat(app): make technique groups collapsible in the Steps tab

- **Date:** 2026-12-17
- **Branch:** `collapsible-steps` → `main` (base: `cf014e5`)
- **Related records:** [work log](../work-logs/2026-12-17-collapsible-steps.md)

## Related
When a puzzle has many available logical steps (often dozens or hundreds across 10+ techniques), keeping every technique group expanded in the sidebar **Steps** tab makes it hard to scan which techniques are available. Making each technique card collapsible lets players survey all available techniques at a glance and expand only the ones they want to inspect.

## What changed
- **Collapsible technique cards (Steps tab):**
  - Each technique group card header is now clickable to expand or collapse its steps, with a `ChevronRight` / `ChevronDown` indicator and hover feedback.
  - All groups start **collapsed by default** and reset to collapsed when the grid changes or a new game starts.
  - When a group containing the currently previewed step is collapsed, its header shows a compact **Previewing** badge (with eye icon) and an accent-tinted card border so the active preview remains easy to locate.
- **Cleaner Steps header:**
  - Removed the helper caption line (`steps_hint`) under the step count and filter pills, along with the now-unused `steps_hint` i18n field in `en`, `ja`, and `zh`.
- **Supporting changes:**
  - Added Lucide `assets/icons/chevron-down.svg` and `Icon::ChevronDown`.
  - Added `stepgroup:<i>` command to `snapshot.rs` for scripted offscreen screenshots.
  - Updated `README.md` Steps tab description.

## Type of change
- [ ] Bug fix
- [x] New feature
- [ ] Performance or refactoring (no behavior change intended)
- [ ] Docs, CI, or build only

## Risks & Compatibility
- Group expansion state is session-only (`HashSet<Technique>` in `SudokuApp`); no changes to `settings.txt`, saved games, or solver behavior.

## How it was tested
- [x] `cargo test --workspace` — pass (app 33, core 10, generator 7 + validity 2, solver 4 + 7 + 13)
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass (also `-p sudoku-app --features snapshot --all-targets`)
- [x] `cargo fmt --all --check` — pass
- [x] Offscreen visual snapshots (`--features snapshot`) inspected across light/dark themes, `zh`/`en`/`ja` locales, single-group and 657-step multi-group puzzles (collapsed default, expanded preview, collapsed preview indicator).

## Checklist
- [x] Verified scope boundaries and open items are documented
- [ ] New user-facing strings (including technique names/explanations) are added to all three locales: `crates/sudoku-app/src/i18n/{en,ja,zh}.rs` — N/A (no new strings added; removed unused `steps_hint` from all three locales and reused existing `previewing_badge`)
- [ ] Solver/core changes pass `VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity` — N/A (no `sudoku-core` or `sudoku-solver` changes)
- [x] UI changes are verified visually (`--features snapshot` screenshots inspected across light/dark and en/ja/zh)
- [ ] Changes to `settings.txt` or saved game / history formats preserve backward compatibility (or document the migration explicitly) — N/A (no persistence changes)
- [ ] Matching task list in `docs/tasks/` (e.g., `docs/tasks/2026-12-12-hodoku-migration.md`) and `README.md` are updated if a tracked HoDoKu feature or technique was added — `README.md` updated; no matching open task list item
- [x] AI disclosure: Yes — the collapsible Steps tab state, UI changes, snapshot command, and records were written with AI assistance; verified with `cargo test --workspace`, `cargo clippy`, `cargo fmt --all --check`, and inspected offscreen snapshots.
