---
date: 2026-12-14
updated: 2026-12-14
type: task-list
status: completed
scope: [sudoku-app]
related:
  - ./2026-12-12-hodoku-migration.md
  - ../work-logs/2026-12-14-sidebar-redesign.md
---

# Task List: Sidebar Four-Tab Redesign

- **Created:** 2026-12-14 · **Last updated:** 2026-12-14
- **Goal:** Redesign all four sidebar tabs (`Hint`, `Steps`, `Path`, `Stats`) in `crates/sudoku-app` for clearer visual hierarchy, higher scanability, and a cleaner set of in-game quick tools (removing redundant and spoiler actions).
- **Originating request:**
  > Redesign the sidebar across all four tabs (Hint, Steps, Path, and Stats). Improve the Hint tab layout and remove unnecessary or duplicate bottom actions—such as Paste Puzzle and Enter Puzzle, the "Reveal Solution" button (too cheaty), and "Solve to Next Technique" (redundant). Refine the layout of all four tabs, starting from an HTML preview.
  > The two-layer pause card is already implemented; organize the sidebar four-tab redesign into a task list.
- **Scope / Non-goals:**
  - **In scope:** `crates/sudoku-app/src/ui/panel.rs`, supporting UI state in `crates/sudoku-app/src/ui/app.rs`, shared helpers in `crates/sudoku-app/src/ui/components.rs` (if needed), EN/JA/ZH localization in `crates/sudoku-app/src/i18n/`, and optional menu/shortcut cleanup in `menus.rs` / `actions.rs`.
  - **Out of scope:** Solver algorithms (`sudoku-solver`), generator (`sudoku-generator`), and the two-layer pause card (already implemented separately).

## Progress summary

| Phase | Total | Done | In Progress | Todo | Blocked | Deferred | Cancelled |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Phase 1 — Shared Chrome & Filter State | 2 | 2 | 0 | 0 | 0 | 0 | 0 |
| Phase 2 — Hint Tab Overhaul & Action Pruning | 3 | 3 | 0 | 0 | 0 | 0 | 0 |
| Phase 3 — Steps, Path & Stats Tabs Redesign | 3 | 3 | 0 | 0 | 0 | 0 | 0 |
| Phase 4 — Localization & Verification | 2 | 2 | 0 | 0 | 0 | 0 | 0 |
| **Total** | **10** | **10** | **0** | **0** | **0** | **0** | **0** |

## Next up / Handoff notes
- **Current focus:** none — all tasks done on branch `sidebar-redesign` ([work log](../work-logs/2026-12-14-sidebar-redesign.md)).
- **Decision (2026-12-14):** `RevealSolution` and `SolveToNextTechnique` were removed from the **sidebar only**; they remain in the macOS menu bar (`menus.rs`) and keyboard shortcuts (`actions.rs`). Revisit if full removal is wanted.
- **Follow-ups (not tracked here):** Path rows truncate long technique names next to the effect column; real mouse interaction was not exercised (snapshots only).

---

## Phase 1 — Shared Chrome & Filter State

- [x] **P1-01** Equal-width 4-tab header bar & shared panel styling — `done` (2026-12-14, [work log](../work-logs/2026-12-14-sidebar-redesign.md))
  - **Files:** `crates/sudoku-app/src/ui/panel.rs`, `crates/sudoku-app/src/ui/components.rs`
  - **Details:** Make the 4 tab buttons (`Hint`, `Steps`, `Path`, `Stats`) evenly share the full width of the segmented header (fix left-clustered tabs), and introduce consistent card section wrappers, hairline dividers, and monospace effect chips that remain legible in both Light and Dark themes.
  - **Acceptance:** All 4 tabs fill the 348 px header evenly with balanced spacing in EN, JA, and ZH; light and dark contrast verified visually.
- [x] **P1-02** Add sidebar filter state for Steps and Path tabs — `done` (2026-12-14, [work log](../work-logs/2026-12-14-sidebar-redesign.md))
  - **Files:** `crates/sudoku-app/src/ui/app.rs`
  - **Details:** Add lightweight UI state fields on `SudokuApp` for the Steps filter (`All` / `Advanced` / `Singles`) and Path filter (`key_techniques_only: bool`). Keep state local to the session (no `settings.txt` migration required).
  - **Acceptance:** Toggling filters updates the visible list immediately without recomputing solver analysis.

---

## Phase 2 — Hint Tab Overhaul & Action Pruning

- [x] **P2-01** Prune Hint tab bottom actions from 8 buttons to 4 — `done` (2026-12-14, [work log](../work-logs/2026-12-14-sidebar-redesign.md))
  - **Files:** `crates/sudoku-app/src/ui/panel.rs` (and `menus.rs` / `actions.rs` if full removal is confirmed)
  - **Details:** Remove `RevealSolution`, `SolveToNextTechnique`, `PastePuzzle`, and `EnterPuzzle` from `render_hint_tab`. Keep only the 4 non-redundant in-game utilities in a compact 2×2 grid: `Set All Singles`, `Fill Candidates`, `Copy Puzzle`, and `Restart`.
  - **Acceptance:** Only the 4 retained buttons render in the Hint tab footer; no broken handlers or dead-code clippy warnings.
- [x] **P2-02** Redesign Hint tab idle, Area (1/2), and Full (2/2) cards — `done` (2026-12-14, [work log](../work-logs/2026-12-14-sidebar-redesign.md))
  - **Files:** `crates/sudoku-app/src/ui/panel.rs`
  - **Details:**
    - **Idle state:** Compact hero card ("Stuck?") with `Get Hint` primary CTA and `H` keycap cue.
    - **Progressive hint card (`render_hint_card`):** Add a 2-step indicator (`1/2 Observe area` → `2/2 Full pattern`), prominent technique heading with difficulty + category pills, readable summary copy, accent-bordered monospace formula box (`description` + highlighted `effect()`), framed legend strip, and clear `Dismiss` / `Apply (↩)` actions.
  - **Acceptance:** Idle, Area, and Full hint states transition smoothly with no text clipping across EN/JA/ZH and both themes.
- [x] **P2-03** Anchor the 2×2 quick-tools footer cleanly below hint content — `done` (2026-12-14, [work log](../work-logs/2026-12-14-sidebar-redesign.md))
  - **Files:** `crates/sudoku-app/src/ui/panel.rs`
  - **Details:** Keep the 2×2 quick-tools block visually separated at the bottom of the Hint tab so it stays subordinate to the hint card while remaining reachable on shorter windows (with scrolling as fallback).
  - **Acceptance:** Clean visual balance in both default and resized window heights; no overlap with hint card buttons.

---

## Phase 3 — Steps, Path & Stats Tabs Redesign

- [x] **P3-01** Redesign Steps tab with filter pills, grouped cards & colored effect chips — `done` (2026-12-14, [work log](../work-logs/2026-12-14-sidebar-redesign.md))
  - **Files:** `crates/sudoku-app/src/ui/panel.rs`
  - **Details:**
    - Top bar showing filtered step count alongside `All` / `Advanced` / `Singles` filter pills.
    - Group each technique inside a rounded card (difficulty dot + technique name + count badge) with thin dividers between items.
    - Render placements (`=`) and eliminations (`<>`) in distinct monospace chips; mark the active previewed item with a left accent stripe and a `Previewing` badge.
  - **Acceptance:** Clicking any step previews it on the board as before; switching filter pills accurately filters Singles vs. Advanced techniques without crashing when a filter yields zero items (show a clean empty state).
- [x] **P3-02** Redesign Path tab with summary card, difficulty bar & timeline list — `done` (2026-12-14, [work log](../work-logs/2026-12-14-sidebar-redesign.md))
  - **Files:** `crates/sudoku-app/src/ui/panel.rs`
  - **Details:**
    - Replace the flat top text line with a 3-metric summary card (`Steps left`, `Score`, `Hardest`), a proportional difficulty composition bar, and a `Key techniques only` toggle pill.
    - Render the solving sequence as a numbered vertical timeline with difficulty-colored nodes; expand the selected row in place to show the full step description and effect without harsh truncation.
  - **Acceptance:** Selecting any path step previews the exact board state at that step (preserving original step indices even when `Key techniques only` is active).
- [x] **P3-03** Redesign Stats tab with Rating Hero card, aligned bars & progress dashboard — `done` (2026-12-14, [work log](../work-logs/2026-12-14-sidebar-redesign.md))
  - **Files:** `crates/sudoku-app/src/ui/panel.rs`
  - **Details:**
    - **Rating Hero card:** Prominent difficulty + logic score header, with `Hardest technique` and `Logical steps` in a 2-column sub-row.
    - **Techniques needed card:** Compact aligned rows (difficulty dot, technique name, proportional bar, `×N` count).
    - **This game card:** Progress bar (`filled / total empty · givens · %`) above a 3-tile KPI row (`Time`, `Mistakes`, `Hints used`).
    - Preserve `Invalid` / `Multiple` / `Analysing` fallback states cleanly.
  - **Acceptance:** All rating and game metrics match existing calculations; invalid/multiple/loading puzzles render cleanly.

---

## Phase 4 — Localization & Verification

- [x] **P4-01** Update EN / JA / ZH strings for all sidebar changes — `done` (2026-12-14, [work log](../work-logs/2026-12-14-sidebar-redesign.md))
  - **Files:** `crates/sudoku-app/src/i18n/{mod,en,ja,zh}.rs`
  - **Details:** Add all new labels (quick tools heading, hint step indicators, Steps filter pills, `Previewing` badge, Path summary labels & `Key techniques only`, Stats progress labels) across all three locales, and clean up any orphaned strings.
  - **Acceptance:** All three locales compile with zero missing fields, no truncated/wrapped tab titles, and natural phrasing in EN, JA, and ZH.
- [x] **P4-02** Run checks, capture visual snapshots & write work log — `done` (2026-12-14, [work log](../work-logs/2026-12-14-sidebar-redesign.md))
  - **Details:**
    - Run `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo fmt --all --check`.
    - Capture and visually inspect Light & Dark offscreen snapshots across all 4 tabs (`Hint`, `Steps`, `Path`, `Stats`) using `cargo build -p sudoku-app --features snapshot` and `SUDOKU_SNAPSHOT`.
    - Create a work log under `docs/work-logs/` and update this task list's statuses and progress table.
  - **Acceptance:** All checks green, light/dark snapshots verified across all 4 tabs, work log recorded.
