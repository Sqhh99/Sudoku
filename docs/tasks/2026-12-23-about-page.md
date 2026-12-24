---
date: 2026-12-23
updated: 2026-12-23
type: task-list
status: active
scope: [sudoku-app]
related:
  - ../README.md
  - ./2026-12-23-github-release-updater.md
---

# Task List: About Page (`Settings → About`)

- **Created:** 2026-12-23 · **Last updated:** 2026-12-23
- **Goal:** Add a dedicated **About** page (`SettingsPage::About`) in the Settings modal and a matching macOS `Sudoku → About Sudoku` menu entry displaying the app's version, license, project links, and acknowledgements.
- **Originating request:**
  > 再添加一个关于页
  > (2026-12-23) 分成两个task
- **Repository context (verified 2026-12-23):**
  - `SettingsPage::ALL` in `crates/sudoku-app/src/ui/app.rs` currently lists 7 tabs (`Appearance`, `Gameplay`, `Board`, `Puzzles`, `Solver`, `Shortcuts`, `General`), rendered in `crates/sudoku-app/src/ui/overlays.rs`.
  - macOS application menus are defined in `crates/sudoku-app/src/menus.rs` with GPUI actions in `crates/sudoku-app/src/actions.rs`.
  - App version (`0.2.0`) and license (`GPL-3.0-or-later`) live in workspace `Cargo.toml` and are available at compile time via `env!("CARGO_PKG_VERSION")` / `env!("CARGO_PKG_LICENSE")`.
  - All user-facing strings require EN/JA/ZH localization in `crates/sudoku-app/src/i18n/{mod,en,ja,zh}.rs`, and Settings tabs are supported by `--features snapshot` in `crates/sudoku-app/src/snapshot.rs`.
- **Scope / Non-goals:**
  - **In scope:** `SettingsPage::About` navigation item and page UI, macOS `About Sudoku` menu entry (`OpenAbout` action), external link opening (GitHub repository, Releases, Issues), HoDoKu & license attribution, EN/JA/ZH strings, and snapshot support (`settings:about`).
  - **Out of scope:** In-app update checking / downloading (tracked separately in [2026-12-23-github-release-updater.md](2026-12-23-github-release-updater.md), which will add an Updates card here once implemented).

## Progress summary

| Phase | Total | Done | In Progress | Todo | Blocked | Deferred | Cancelled |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Phase 1 — About Page, Menu Entry & Localization | 3 | 0 | 0 | 3 | 0 | 0 | 0 |
| Phase 2 — Snapshot & Verification | 2 | 0 | 0 | 2 | 0 | 0 | 0 |
| **Total** | **5** | **0** | **0** | **5** | **0** | **0** | **0** |

## Next up / Handoff notes
- **Current focus:** `P1-01` — add `SettingsPage::About` to the Settings rail and wire the `OpenAbout` action into `menus.rs` and `app.rs`.
- **Integration note:** Keep the About page layout modular (`settings_sections()` + `grouped_card()`) so [2026-12-23-github-release-updater.md](2026-12-23-github-release-updater.md) can drop an Updates card directly into `Settings → About` cleanly.

---

## Phase 1 — About Page, Menu Entry & Localization

- [ ] **P1-01** Add `SettingsPage::About` navigation entry and macOS `About Sudoku` menu item — `todo` · `P0`
  - **Files:** `crates/sudoku-app/src/ui/app.rs`, `crates/sudoku-app/src/ui/overlays.rs`, `crates/sudoku-app/src/actions.rs`, `crates/sudoku-app/src/menus.rs`, `crates/sudoku-app/src/assets.rs`
  - **Details:**
    - Add `SettingsPage::About` after `SettingsPage::General` in `SettingsPage::ALL` and wire its icon and label in `settings_page_text` (reuse an existing icon or add a crisp info icon in `assets/icons/` + `assets.rs`).
    - Add an `OpenAbout` GPUI action and place `About Sudoku` at the top of the macOS `Sudoku` app menu (`menus.rs`) so clicking it opens the Settings overlay directly on `SettingsPage::About`.
  - **Acceptance:** Navigating to `Settings → About` from the sidebar rail or clicking `Sudoku → About Sudoku` opens the About page cleanly with matching active highlight.
- [ ] **P1-02** Build About page content (app header, project links & credits) — `todo` · `P0` · `depends: P1-01`
  - **Files:** `crates/sudoku-app/src/ui/overlays.rs`
  - **Details:**
    - Render an About header card showing the app icon/badge, application name (`Sudoku`), version (`vX.Y.Z` from `env!("CARGO_PKG_VERSION")`), concise description, and license (`GPL-3.0-or-later`).
    - Render a project links card with clickable rows that open in the system browser (`cx.open_url(...)`): GitHub Repository (`https://github.com/Sqhh99/Sudoku`), Releases / Changelog (`https://github.com/Sqhh99/Sudoku/releases`), and Report an Issue (`https://github.com/Sqhh99/Sudoku/issues`).
    - Render a short credits / legal section acknowledging HoDoKu (GPL-3.0) and open-source foundations.
  - **Acceptance:** About page fits cleanly within `SETTINGS_SIZE` with proper wrapping/truncation, matches existing `grouped_card` / Light & Dark / Liquid Glass styling, and all external links open in the default browser.
- [ ] **P1-03** Localize all About page strings in English, Japanese, and Chinese — `todo` · `P0` · `depends: P1-01, P1-02`
  - **Files:** `crates/sudoku-app/src/i18n/{mod,en,ja,zh}.rs`
  - **Details:**
    - Add every user-facing string (tab title, macOS menu item, tagline, version/license labels, link titles/descriptions, credits copy) across `en.rs`, `ja.rs`, and `zh.rs`.
  - **Acceptance:** All three locales compile with zero missing fields and natural copy; no hardcoded English UI text remains on the About page.

---

## Phase 2 — Snapshot & Verification

- [ ] **P2-01** Add `settings:about` snapshot support & verify visual layout — `todo` · `P0` · `depends: P1-02, P1-03`
  - **Files:** `crates/sudoku-app/src/snapshot.rs`
  - **Details:**
    - Support `"about" => SettingsPage::About` in `snapshot.rs`.
    - Capture offscreen screenshots (`cargo build -p sudoku-app --features snapshot`) of `Settings → About` across Light/Dark themes and EN/JA/ZH locales to verify spacing, alignment, and text wrapping.
  - **Acceptance:** Snapshots render cleanly with no clipping, overflow, or contrast issues across themes and locales.
- [ ] **P2-02** Run workspace checks & interactive link verification — `todo` · `P0` · `depends: P2-01`
  - **Details:**
    - Run `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo fmt --all --check`.
    - Verify interactively that `Sudoku → About Sudoku` opens the page and external links open the expected URLs in the system browser.
  - **Acceptance:** All workspace tests, clippy (zero warnings), formatting, and interactive checks pass.
