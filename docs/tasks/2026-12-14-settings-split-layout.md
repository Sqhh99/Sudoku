---
date: 2026-12-14
updated: 2026-12-14
type: task-list
status: completed
scope: [sudoku-app]
related:
  - ./2026-12-12-hodoku-migration.md
  - ./2026-12-14-sidebar-redesign.md
  - ../work-logs/2026-12-14-settings-split-layout.md
---

# Task List: Settings Split-Pane Layout Redesign

- **Created:** 2026-12-14 · **Last updated:** 2026-12-14
- **Goal:** Refactor the Settings modal in `crates/sudoku-app` from a narrow top-segmented two-tab dialog into a fixed-height left-right split-pane layout (`Appearance`, `Gameplay`, `Shortcuts`, `General`) that scales cleanly for upcoming Phase 2/3 configuration pages (`Solver`, `Generator`, theme/font customization, and `.hcfg` presets).
- **Originating request:**
  > As feature requirements continue to grow, evaluate whether the Settings dialog should adopt a left-right split-pane layout, preview the layout in an interactive HTML mockup, and organize the work into a tracked task list.
- **Scope / Non-goals:**
  - **In scope:** `crates/sudoku-app/src/ui/overlays.rs`, `crates/sudoku-app/src/ui/app.rs`, `crates/sudoku-app/src/actions.rs`, `crates/sudoku-app/src/settings.rs`, and `crates/sudoku-app/src/i18n/{mod,en,ja,zh}.rs`.
  - **Out of scope:** Implementing the Phase 3 `Solver` profile editor (`P3-02`/`P3-03`), generator pattern editor (`P3-04`), `.hcfg` import/export (`P3-05`), or palette/font pickers (`P3-06`) themselves — tracked separately in [2026-12-12-hodoku-migration.md](./2026-12-12-hodoku-migration.md).

## Progress summary

| Phase | Total | Done | In Progress | Todo | Blocked | Deferred | Cancelled |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Phase 1 — Split-Pane Modal Shell & Navigation | 2 | 2 | 0 | 0 | 0 | 0 | 0 |
| Phase 2 — Reorganized Preference Sections | 4 | 4 | 0 | 0 | 0 | 0 | 0 |
| Phase 3 — Localization & Verification | 2 | 2 | 0 | 0 | 0 | 0 | 0 |
| **Total** | **8** | **8** | **0** | **0** | **0** | **0** | **0** |

## Next up / Handoff notes
- **Current focus:** none — all tasks done on branch `settings-split-layout` ([work log](../work-logs/2026-12-14-settings-split-layout.md)).
- **Decisions (2026-12-14):** the third shortcut group is *Game & view* (it holds New game and Pause, not only window commands); *Reset to defaults* keeps whether the side panel is open (window layout, not a dialog preference).
- **Follow-ups (not tracked here):** Reset acts without a confirmation step; rail hover was not exercised with a real mouse (snapshots only). New Phase 3 pages (`Solver`, `Generator`, presets) add a `SettingsPage` variant, a `settings_page_text` entry and a render function in `overlays.rs`.

---

## Phase 1 — Split-Pane Modal Shell & Navigation

- [x] **P1-01** Expand `SettingsPage` enum & refactor modal shell to fixed-height split pane — `done` (2026-12-14, [work log](../work-logs/2026-12-14-settings-split-layout.md)) · `P0`
  - **Files:** `crates/sudoku-app/src/ui/app.rs`, `crates/sudoku-app/src/ui/overlays.rs`
  - **Details:**
    - Replace the 2-variant `SettingsPage` (`General`, `Keyboard`) with `Appearance`, `Gameplay`, `Shortcuts`, `General` (defaulting to `Appearance` or preserving last selected page during the session).
    - Resize the Settings modal in `render_overlay` from `500 px` to a responsive split-pane container (`width = (viewport.width - 48).min(700)`, `height = (viewport.height - 80).min(540)`).
    - Split the dialog into a fixed-width left navigation pane (`~184 px`) and a right content pane with a fixed header (title, subtitle, close button) plus an independently scrollable body.
  - **Acceptance:** Switching between all four sections never causes the dialog height to jump; dialog stays inside viewport bounds when resizing the window.
- [x] **P1-02** Left-rail navigation styling & visual hierarchy — `done` (2026-12-14, [work log](../work-logs/2026-12-14-settings-split-layout.md)) · `P1` · `depends: P1-01`
  - **Files:** `crates/sudoku-app/src/ui/overlays.rs`
  - **Details:** Render brand header (gear icon + Settings title), grouped nav section label (`Preferences`), icon + label nav buttons with clear Light/Dark active state, and subtle footer shortcut cue (`⌘,`).
  - **Acceptance:** Active, hover, and idle nav states are clearly legible in both Light and Dark themes across EN, JA, and ZH without label truncation.

---

## Phase 2 — Reorganized Preference Sections

- [x] **P2-01** Appearance section (`Theme`, `Minimalist mode`, `Animations`) — `done` (2026-12-14, [work log](../work-logs/2026-12-14-settings-split-layout.md)) · `P0` · `depends: P1-01`
  - **Files:** `crates/sudoku-app/src/ui/overlays.rs`
  - **Details:** Place the `System` / `Light` / `Dark` segmented control under a `Theme` group, and place `Minimalist mode` (and `Animations` when present) inside a bordered grouped card with hairline dividers.
  - **Acceptance:** All controls update appearance and settings persistence identically to the current dialog.
- [x] **P2-02** Gameplay section (`Show all candidates`, `Highlight conflicts`) — `done` (2026-12-14, [work log](../work-logs/2026-12-14-settings-split-layout.md)) · `P0` · `depends: P1-01`
  - **Files:** `crates/sudoku-app/src/ui/overlays.rs`
  - **Details:** Place `Show all candidates` and `Highlight conflicts` inside a bordered grouped card under `Gameplay`, leaving clean vertical rhythm for future generator/training preferences (`P2-05`, `P3-04`).
  - **Acceptance:** Toggling either switch immediately reflects on the board and persists to `settings.txt`.
- [x] **P2-03** Grouped Shortcuts section — `done` (2026-12-14, [work log](../work-logs/2026-12-14-settings-split-layout.md)) · `P1` · `depends: P1-01`
  - **Files:** `crates/sudoku-app/src/ui/overlays.rs`, `crates/sudoku-app/src/actions.rs`
  - **Details:** Organize `SHORTCUT_KEYS` into 3 clear card groups (`Board & Input`, `Solving & Aids`, `Window & View`) with aligned descriptions and monospace keycaps. Keep `SHORTCUT_KEYS` and `i18n::Strings::shortcuts` indexing/lengths strictly in sync.
  - **Acceptance:** All active keyboard shortcuts are listed accurately under their respective groups with zero index mismatches or clipping.
- [x] **P2-04** General section (`Language` & `Reset to defaults`) — `done` (2026-12-14, [work log](../work-logs/2026-12-14-settings-split-layout.md)) · `P1` · `depends: P1-01`
  - **Files:** `crates/sudoku-app/src/ui/overlays.rs`, `crates/sudoku-app/src/ui/app.rs`, `crates/sudoku-app/src/settings.rs`
  - **Details:** Place the `English` / `日本語` / `简体中文` segmented selector in `General`, and add a `Reset to defaults` row that resets `self.settings` to `Settings::default()`, saves `settings.txt`, updates theme/language/menus, shows a confirmation toast, and preserves saved game history.
  - **Acceptance:** Language switches rebuild menus and labels immediately; resetting defaults restores all preference values cleanly without wiping saved games.

---

## Phase 3 — Localization & Verification

- [x] **P3-01** Update EN / JA / ZH strings for split-pane Settings — `done` (2026-12-14, [work log](../work-logs/2026-12-14-settings-split-layout.md)) · `P0` · `depends: P2-01, P2-02, P2-03, P2-04`
  - **Files:** `crates/sudoku-app/src/i18n/{mod,en,ja,zh}.rs`
  - **Details:** Add section titles, section subtitles, left-nav group labels, card captions, shortcut category headings, and `Reset to defaults` button/toast copy across English, Japanese, and Simplified Chinese; remove unused legacy strings if superseded.
  - **Acceptance:** Workspace compiles cleanly across all three locales with concise, natural phrasing and no layout overflow.
- [x] **P3-02** Automated checks, persistence tests & visual snapshot verification — `done` (2026-12-14, [work log](../work-logs/2026-12-14-settings-split-layout.md)) · `P0` · `depends: P3-01`
  - **Details:**
    - Run `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo fmt --all --check`.
    - Confirm `settings.txt` parsing/serialization preserves backward compatibility.
    - Capture and inspect Light & Dark offscreen screenshots of the split-pane Settings modal using `cargo build -p sudoku-app --features snapshot` and `SUDOKU_SNAPSHOT`.
    - Record a work log under `docs/work-logs/` and update this task list upon completion.
  - **Acceptance:** All checks green, Light & Dark screenshots verified across sections, work log recorded.
