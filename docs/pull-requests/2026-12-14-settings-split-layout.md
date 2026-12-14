---
date: 2026-12-14
type: pull-request
status: ready
branch: settings-split-layout
scope: [sudoku-app]
related:
  - ../work-logs/2026-12-14-settings-split-layout.md
  - ../tasks/2026-12-14-settings-split-layout.md
---

# PR: feat(app): split the settings dialog into Appearance, Gameplay, Shortcuts and General sections

- **Date:** 2026-12-14
- **Branch:** `settings-split-layout` → `main` (base: `3716942`)
- **Related records:** [work log](../work-logs/2026-12-14-settings-split-layout.md),
  [task list: settings split-pane layout](../tasks/2026-12-14-settings-split-layout.md) (P1-01 … P3-02, all done)

## Related
Completes the settings split-pane task list. The narrow two-tab dialog becomes a
fixed-size dialog with a section rail, leaving room for the planned Solver,
Generator and preset pages. Independent of #11 (test coverage follow-up); the two
touch different parts of `settings.rs` and merge cleanly in either order.

## What changed
- **Dialog shell:**
  - Fixed size: 700 × 540, shrinking with the window (`viewport − 48` wide, `viewport − 80` tall), so switching sections never makes it jump.
  - A 184 px navigation rail: gear tile and title, a *Preferences* caption, icon and label items with a clear active state, and a `⌘,` cue at the bottom.
  - A content pane with a fixed header (section title, subtitle, close) over a body that scrolls on its own.
  - The dialog remembers the last section during the session and starts at Appearance.
- **Sections:**
  - **Appearance:** the System / Light / Dark switcher, then minimalist mode and animations in a grouped card.
  - **Gameplay:** show all candidates and highlight conflicts in a grouped card.
  - **Shortcuts:** three cards (Board & input, Solving & aids, Game & view) with monospace keycaps. Groups are index lists into `SHORTCUT_KEYS`, and a test checks that every shortcut appears exactly once.
  - **General:** the language switcher and a new **Reset to defaults** row.
- **Reset to defaults:**
  - Restores every preference: the theme and language follow the system again, and menus, the window title and reduced motion update at once.
  - Saves `settings.txt` and shows a toast.
  - Keeps whether the side panel is open (window layout, not a dialog preference) and never touches saved games or history.
- **Supporting changes:**
  - `Settings::reset` with a unit test.
  - New en/ja/zh strings; `tab_general` / `tab_keyboard` replaced.
  - Lucide icons `grid-3x3`, `keyboard` and `sliders-horizontal`.
  - Snapshot commands `settingspage:<section>` (replaces `keyspage`) and `resetsettings`.
  - README updated.

## Type of change
- [ ] Bug fix
- [x] New feature
- [ ] Performance or refactoring (no behavior change intended)
- [ ] Docs, CI, or build only

## Risks & Compatibility
- `settings.txt` keys, values and parsing are unchanged.
- Reset to defaults acts without a confirmation step. Every preference can be set
  back by hand, and games are not affected.
- Scripts using the `keyspage` snapshot command need `settingspage:shortcuts`.

## How it was tested
- [x] `cargo test --workspace` — pass (app 22, core 10, generator 3 + validity 2, solver 4)
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass (also with `-p sudoku-app --features snapshot`)
- [x] `cargo fmt --all --check` — pass
- [x] Offscreen snapshots, inspected:
  - all four sections in light and dark themes;
  - en / ja / zh: no truncated rail labels, long descriptions wrap;
  - the minimum window (640 × 640): the dialog shrinks to 592 × 540 and Shortcuts scrolls under the fixed header;
  - Reset to defaults from a non-default state, with its toast.

## Checklist
- [x] New user-facing strings (including technique names/explanations) are added to all three locales: `crates/sudoku-app/src/i18n/{en,ja,zh}.rs`
- [ ] Solver/core changes pass `VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity` — N/A (no solver/core changes)
- [x] UI changes are verified visually (`--features snapshot` screenshots)
- [x] Changes to `settings.txt` or saved game / history formats preserve backward compatibility — format unchanged; existing roundtrip and garbage tests pass
- [x] Matching task list in `docs/tasks/` (`docs/tasks/2026-12-14-settings-split-layout.md`) and `README.md` are updated
- [x] AI disclosure: Yes — the dialog, reset action, strings and records were written with AI assistance; verified with the tests, clippy, rustfmt and the inspected offscreen snapshots listed above.
