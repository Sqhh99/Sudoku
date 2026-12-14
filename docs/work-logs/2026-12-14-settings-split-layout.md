---
date: 2026-12-14
type: work-log
status: done
branch: settings-split-layout
scope: [sudoku-app]
related:
  - ../tasks/2026-12-14-settings-split-layout.md
---

# Work log: Settings split-pane layout

- **Date:** 2026-12-14
- **Branch:** `settings-split-layout` (base: `3716942`, `main`)
- **Commits:** see the commit that adds this file
- **Related:** [Task list](../tasks/2026-12-14-settings-split-layout.md) (P1-01 … P3-02)

## 1. Request
> start @docs/tasks/2026-12-14-settings-split-layout.md

The task list's goal: turn the narrow two-tab Settings modal into a fixed-height
left/right split pane with `Appearance`, `Gameplay`, `Shortcuts` and `General`
sections, so later configuration pages (solver profiles, generator, `.hcfg`
presets, palette and fonts) have room.

**Decisions made while implementing:**
- The third shortcut group is called **Game & view** instead of *Window & view*:
  it also holds New game (`⌘N`) and Pause (`P`), which are not window commands.
- **Reset to defaults** keeps whether the side panel is open. That is window
  layout toggled with `⌘B`, not a preference shown in the dialog, and resetting
  it would make the panel jump open behind the modal. The language goes back to
  the detected system language and the theme to *System*.
- No HTML mockup was in the repository; the layout follows the task list's
  numbers (700 × 540, 184 px rail, fixed header, scrolling body).

## 2. Plan
1. `SettingsPage` gets four sections (`ALL` in rail order); the session keeps
   the last section, starting at Appearance.
2. The dialog gets a fixed size, `min(viewport − 48, 700) × min(viewport − 80, 540)`,
   with no padding and a clipped body: a navigation rail and a content pane
   with a fixed header (title, subtitle, close) over a scrolling body.
3. Rail: brand header (gear tile and title), *Preferences* caption, icon and
   label items (accent tint and semibold when active, hover tint otherwise),
   footer cue with the `⌘,` keycap.
4. Sections built from shared pieces: caption-titled groups, bordered cards
   with hairline dividers, title/description rows with a trailing control.
5. Shortcuts grouped through `SHORTCUT_GROUPS` (indices into `SHORTCUT_KEYS`),
   so neither the keys nor the three locale arrays had to be reordered; a test
   checks that every shortcut appears in exactly one group.
6. Reset to defaults through `Settings::reset` (unit tested) and
   `SudokuApp::reset_settings`, which applies theme, language (menus and
   window title), reduced motion and minimalist mode, saves and shows a toast.

## 3. Files changed
| File | Change & Rationale |
| --- | --- |
| `crates/sudoku-app/src/ui/overlays.rs` | Split-pane settings dialog (`render_settings`, `render_appearance_settings`, `render_gameplay_settings`, `render_general_settings`, grouped `render_shortcuts`) and helpers `settings_page_text`, `settings_nav_item`, `settings_sections`, `settings_group`, `grouped_card`, `hairline`, `settings_row`, `toggle_row`. `render_overlay` sizes the settings dialog from the viewport. The rail rounds its left corners because the dialog's clip is rectangular. |
| `crates/sudoku-app/src/ui/app.rs` | `SettingsPage { Appearance, Gameplay, Shortcuts, General }` with `ALL`; default Appearance; `reset_settings`. |
| `crates/sudoku-app/src/settings.rs` | `Settings::reset` (defaults, panel state kept) and its test. File format unchanged. |
| `crates/sudoku-app/src/actions.rs` | `SHORTCUT_GROUPS` and the test that it covers every shortcut once. |
| `crates/sudoku-app/src/i18n/{mod,en,ja,zh}.rs` | Rail caption and footer cue, section names and subtitles, card captions, shortcut group headings, reset row, button and toast. `tab_general` / `tab_keyboard` replaced by `section_general` / `section_shortcuts`. |
| `crates/sudoku-app/src/assets.rs`, `assets/icons/{grid-3x3,keyboard,sliders-horizontal}.svg` | Lucide icons from allsvgicons.com for the Gameplay, Shortcuts and General rail items (Appearance uses the existing palette icon). |
| `crates/sudoku-app/src/snapshot.rs` | `settingspage:appearance|gameplay|shortcuts|general` (replaces `keyspage`) and `resetsettings`. |
| `README.md` | Settings dialog description. |

## 4. Verification
- [x] `cargo test --workspace` — pass (app 22, core 10, generator 3 + validity 2, solver 4)
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass (also
  `-p sudoku-app --features snapshot --all-targets`)
- [x] `cargo fmt --all --check` — pass
- [ ] `VALIDITY_PUZZLES=200 … solver_validity` — not run; not applicable (no change to
  `sudoku-core` or `sudoku-solver`).
- [x] `settings.txt` compatibility: keys, values and parsing are unchanged; the
  existing roundtrip and garbage tests pass.
- [x] Offscreen snapshots (`--features snapshot`), inspected:
  - All four sections in Light and Dark.
  - EN, JA and ZH: no truncated rail labels; long descriptions wrap beside their controls.
  - The minimum window (640 × 640): the dialog shrinks to 592 × 540 and the Shortcuts body scrolls under the fixed header.
  - Reset to defaults from a non-default state: minimalist mode turns off, the theme and language follow the system again, and the toast appears.

Not verified on screen: real mouse hover and clicks on rail items (snapshots
cannot hover). A rail click only sets `settings_page`, which the
`settingspage` command sets directly; the reset button calls the same
`reset_settings` as `resetsettings`.

## 5. Open items
- Reset to defaults acts at once, without a confirmation step; every preference
  can be set back by hand, and games are never touched.
