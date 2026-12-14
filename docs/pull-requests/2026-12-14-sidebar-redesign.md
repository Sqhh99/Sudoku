---
date: 2026-12-14
type: pull-request
status: ready
branch: sidebar-redesign
scope: [sudoku-app]
related:
  - ../work-logs/2026-12-14-sidebar-redesign.md
  - ../tasks/2026-12-14-sidebar-redesign.md
---

# PR: feat(app): redesign the side panel's Hint, Steps, Path and Stats tabs

- **Date:** 2026-12-14
- **Branch:** `sidebar-redesign` → `main` (base: `c614918`)
- **Related records:** [work log](../work-logs/2026-12-14-sidebar-redesign.md),
  [task list: sidebar redesign](../tasks/2026-12-14-sidebar-redesign.md) (P1-01 … P4-02, all done)

## Related
Completes the sidebar four-tab redesign task list: clearer hierarchy in every tab,
filters for the Steps and Path lists, and a smaller set of in-game quick tools without
spoiler or duplicate actions.

## What changed
- **Tab bar:** the four tabs share the full width evenly.
- **Hint tab:**
  - Idle state: a hero card with Get hint and an `H` shortcut cue.
  - Hint card: a 1/2 → 2/2 stage indicator, difficulty and category pills, an accent formula box with effect chips, a framed legend, and equal Dismiss / Apply buttons.
- **Quick tools:**
  - The bottom actions go from 8 to 4: Set all singles, Fill candidates, Copy puzzle, Restart.
  - The tools sit at the bottom of the Hint tab; on short windows they move below the hint and are reached by scrolling.
  - Reveal Solution, Solve to Next Technique, Paste Puzzle and Enter Puzzle are removed from the **sidebar only**. They remain in the menu bar, keyboard shortcuts and the game menu.
- **Steps tab:**
  - A count and All / Advanced / Singles filter pills, with one card per technique.
  - Green placement chips and red elimination chips.
  - The previewed row gets an accent stripe and a "Previewing" badge.
  - An empty state shows when a filter matches nothing.
- **Path tab:**
  - A summary card (steps left, score, hardest) and a difficulty composition bar.
  - A "Key techniques only" toggle that folds singles into "+N singles" rows, keeping the original step numbers.
  - A timeline whose selected row expands.
- **Stats tab:**
  - A rating hero card and aligned technique bars with `×N` counts.
  - A "This game" card: a progress bar plus Time / Mistakes / Hints tiles.
- **Supporting changes:**
  - Filter state: `StepFilter`, `path_key_only`.
  - `Theme::ink`.
  - `Button` labels truncate with an ellipsis.
  - New en/ja/zh strings; orphaned strings removed.
  - Snapshot commands: `previewstep`, `stepfilter`, `pathkey`.
  - Unused icons and `Game::solution` removed.
  - README updated.
- **Also included (maintainer docs):** the new task list
  `docs/tasks/2026-12-14-test-coverage.md` and its entry in the `docs/README.md` index.

## Type of change
- [ ] Bug fix
- [x] New feature
- [ ] Performance or refactoring (no behavior change intended)
- [ ] Docs, CI, or build only

## Risks & Compatibility
- Filter state is session-only; no change to `settings.txt` or saved games.
- Players who used the sidebar's Reveal Solution / Solve to Next buttons now reach
  them through the menu bar (and `⇧S` for Solve to Next).
- Japanese `set_all_singles` changed to 全シングル配置 (also shown in the menu bar).

## How it was tested
- [x] `cargo test --workspace` — pass (app 20, core 10, generator 3 + validity 2, solver 4)
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass (also with `-p sudoku-app --features snapshot`)
- [x] `cargo fmt --all --check` — pass
- [x] Offscreen snapshots of all four tabs, inspected:
  - in en / ja / zh, and in light and dark themes;
  - on an easy puzzle and on a medium puzzle that needs locked sets and locked candidates;
  - on a short window (1100×560).

## Checklist
- [x] New user-facing strings (including technique names/explanations) are added to all three locales: `crates/sudoku-app/src/i18n/{en,ja,zh}.rs`
- [ ] Solver/core changes pass `VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity` — N/A (no solver/core changes)
- [x] UI changes are verified visually (`--features snapshot` before/after screenshots)
- [ ] Changes to `settings.txt` or saved game / history formats preserve backward compatibility — N/A (no persistence changes)
- [x] Matching task list in `docs/tasks/` (`docs/tasks/2026-12-14-sidebar-redesign.md`) and `README.md` are updated
- [x] AI disclosure: Yes — the panel redesign, state, strings and records were written with AI assistance; verified with the tests, clippy, rustfmt and inspected offscreen snapshots listed above.
