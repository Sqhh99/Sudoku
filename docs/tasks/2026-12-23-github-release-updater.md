---
date: 2026-12-23
updated: 2026-12-23
type: task-list
status: active
scope: [sudoku-app, ci-release]
related:
  - ../README.md
  - ./2026-12-23-about-page.md
  - ../../.github/workflows/release.yml
---

# Task List: In-App Updater via GitHub Releases

- **Created:** 2026-12-23 · **Last updated:** 2026-12-23
- **Goal:** Add an in-app update feature to `sudoku-app` backed by GitHub Releases (`Sqhh99/Sudoku`), supporting manual and optional startup update checks, release-notes preview, SHA-256 verified downloads, and safe platform-appropriate installation on macOS and Windows.
- **Originating request:**
  > 我需要添加一个task，用于给软件添加更新功能，更新源是github release
- **Repository context (verified 2026-12-23):**
  - `.github/workflows/release.yml` already publishes Stable GitHub Releases (`vX.Y.Z`) with:
    - `Sudoku-vX.Y.Z-windows-x86_64.zip` (contains `Sudoku-vX.Y.Z-windows-x86_64/Sudoku.exe`, `LICENSE`, `README.md`)
    - `Sudoku-vX.Y.Z-macos-universal.zip` (contains `Sudoku.app`, archived with `ditto -c -k --keepParent`) and `Sudoku-vX.Y.Z-macos-universal.dmg`
    - `SHA256SUMS.txt` (SHA-256 checksums for all release artifacts)
  - Preview releases are created as unpublished drafts (`--draft --prerelease`), so querying `/repos/Sqhh99/Sudoku/releases/latest` naturally targets Stable releases only.
  - `sudoku-app` currently has no HTTP client, JSON parser, ZIP extractor, or SHA-256 dependency; workspace lints enforce `unsafe_code = "forbid"` (`deny` in `sudoku-app`).
  - macOS bundles are ad-hoc signed (`codesign --force --deep --sign -`), not notarized; in-place bundle replacement must handle permissions and dev-run environments cleanly with a safe fallback.
  - Settings are stored as backward-compatible `key=value` lines in `settings.txt` (`crates/sudoku-app/src/settings.rs`), and all UI strings require EN/JA/ZH localization (`crates/sudoku-app/src/i18n/{en,ja,zh}.rs`).
  - A dedicated About page is tracked separately in [2026-12-23-about-page.md](2026-12-23-about-page.md); once available, the Updates card fits naturally inside `Settings → About` (or `Settings → General` if implemented earlier).
- **Scope / Non-goals:**
  - **In scope:** GitHub Releases metadata client, SemVer comparison, `settings.txt` update preferences, Settings Updates card & macOS `Check for Updates…` menu action, Update Available modal with release highlights, SHA-256 verified asset download, and macOS/Windows install-or-fallback flows.
  - **Out of scope:** Dedicated About page UI (tracked separately in [2026-12-23-about-page.md](2026-12-23-about-page.md)); switching to Sparkle/Squirrel/Tauri updater frameworks; adding a preview/beta update channel; macOS Developer ID notarization or Windows Authenticode code signing (tracked separately if certificates are introduced); Linux self-update packages.

## Progress summary

| Phase | Total | Done | In Progress | Todo | Blocked | Deferred | Cancelled |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Phase 1 — Design & Update Checker Core | 3 | 0 | 0 | 3 | 0 | 0 | 0 |
| Phase 2 — Update UI, Notifications & Localization | 3 | 0 | 0 | 3 | 0 | 0 | 0 |
| Phase 3 — Verified Download & In-App Installation | 3 | 0 | 0 | 3 | 0 | 0 | 0 |
| Phase 4 — Verification & Release Integration | 2 | 0 | 0 | 2 | 0 | 0 | 0 |
| **Total** | **11** | **0** | **0** | **11** | **0** | **0** | **0** |

## Next up / Handoff notes
- **Current focus:** `P1-01` — write the implementation plan under `docs/plans/` to lock down crate/dependency choices (pure-Rust HTTP/TLS/JSON/SHA-256/ZIP compatible with `unsafe_code = "forbid"`), GitHub API rate-limit handling, and exact macOS/Windows install + fallback semantics before coding.
- **Suggested PR split:**
  1. PR 1: Phase 1 + Phase 2 (update checker core + settings + UI showing release notes and opening the GitHub Release page — immediately shippable and low risk).
  2. PR 2: Phase 3 + Phase 4 (in-app download, `SHA256SUMS.txt` verification, macOS/Windows install & relaunch helpers, and cross-platform verification).

---

## Phase 1 — Design & Update Checker Core

- [ ] **P1-01** Author updater architecture & security plan (`docs/plans/`) — `todo` · `P0`
  - **Details:**
    - Decide module boundary (`crates/sudoku-app/src/updater.rs` vs dedicated workspace crate `crates/sudoku-updater`).
    - Select minimal dependencies (HTTPS client, JSON parsing, SHA-256, ZIP extraction) respecting `unsafe_code = "forbid"` and keeping binary size / compile time small.
    - Define security invariants: HTTPS-only GitHub API/download hosts, mandatory `SHA256SUMS.txt` verification before extracting/running anything, safe path-traversal guards on ZIP extraction, and behavior when running from `cargo run` or read-only install directories.
    - Define GitHub API etiquette: explicit `User-Agent: Sudoku/<version>`, request timeout, conditional requests (`ETag` / `If-None-Match`) or startup check cooldown (e.g., at most once per 24 hours), and clean handling of offline / `403` / `429` rate-limit responses.
  - **Acceptance:** Plan saved under `docs/plans/YYYY-MM-DD-github-release-updater.md` and aligned with user expectations before implementation begins.
- [ ] **P1-02** Implement GitHub Releases client, SemVer comparison & platform asset resolver — `todo` · `P0` · `depends: P1-01`
  - **Details:**
    - Query `https://api.github.com/repos/Sqhh99/Sudoku/releases/latest` on a background thread/task so the GPUI UI thread never blocks.
    - Parse `tag_name` (`vX.Y.Z`), `html_url`, `body` (release notes), `draft`/`prerelease` flags, and `assets[]`; resolve the matching platform archive (`Sudoku-<tag>-macos-universal.zip` on macOS, `Sudoku-<tag>-windows-x86_64.zip` on Windows) plus `SHA256SUMS.txt`.
    - Compare parsed release version against `env!("CARGO_PKG_VERSION")` (strict SemVer ordering, handling leading `v`).
    - Return structured outcomes (`UpToDate`, `UpdateAvailable(ReleaseInfo)`, `RateLimited`, `NetworkError`) without panicking on malformed JSON or missing assets.
  - **Acceptance:** Unit tests cover SemVer ordering, tag parsing, draft/prerelease filtering, macOS/Windows asset matching, `SHA256SUMS.txt` parsing, and error/rate-limit cases using offline JSON fixtures.
- [ ] **P1-03** Add update preferences to `settings.txt` with backward compatibility — `todo` · `P1` · `depends: P1-01`
  - **Files:** `crates/sudoku-app/src/settings.rs`
  - **Details:**
    - Add backward-compatible settings keys (e.g., `auto_check_updates` defaulting to `true`, `skipped_update_version`, and `last_update_check` epoch/date).
    - Ensure older `settings.txt` files load cleanly with sensible defaults, and `Reset to Defaults` resets update preferences appropriately.
  - **Acceptance:** Existing `settings.txt` round-trip tests pass and new tests cover reading/writing update keys and legacy files without those keys.

---

## Phase 2 — Update UI, Notifications & Localization

- [ ] **P2-01** Add Updates section in Settings and macOS `Check for Updates…` menu action — `todo` · `P0` · `depends: P1-02, P1-03`
  - **Files:** `crates/sudoku-app/src/ui/overlays.rs`, `crates/sudoku-app/src/ui/app.rs`, `crates/sudoku-app/src/actions.rs`, `crates/sudoku-app/src/menus.rs`
  - **Details:**
    - Add a `CheckForUpdates` GPUI action and wire it into the macOS application menu (`Sudoku → Check for Updates…`) alongside an **Updates** card in `Settings → About` (if [2026-12-23-about-page.md](2026-12-23-about-page.md) has landed; otherwise `Settings → General`).
    - Display current app version (`vX.Y.Z`), an auto-check on startup switch, a "Check for Updates" button, and inline status feedback (checking, up to date, update available with action button, or concise error message).
  - **Acceptance:** Users can trigger a manual update check from both Settings and the macOS app menu, and see clear non-blocking status feedback.
- [ ] **P2-02** Build Update Available modal & throttled startup check — `todo` · `P0` · `depends: P2-01`
  - **Files:** `crates/sudoku-app/src/ui/overlays.rs`, `crates/sudoku-app/src/ui/app.rs`, `crates/sudoku-app/src/snapshot.rs`
  - **Details:**
    - Add an update overlay/dialog displaying current vs. new version, scrollable release highlights (trimmed to curated notes before the folded `<details>` changelog / `## Downloads` table), and action buttons: primary action ("Download & Update" once Phase 3 lands, or "Open Release Page" in PR 1), "View on GitHub", "Remind Me Later", and "Skip This Version".
    - Run an automatic background check after launch when `auto_check_updates` is enabled and cooldown has elapsed, suppressing prompts for `skipped_update_version`.
    - Explicitly disable automatic network checks when running under `--features snapshot` (`SUDOKU_SNAPSHOT`) so visual snapshots remain 100% offline and deterministic.
  - **Acceptance:** Startup check never blocks launch or fires in snapshot mode; skipping a version suppresses repeat prompts until a newer version is published; "View on GitHub" opens the release URL in the system browser.
- [ ] **P2-03** Localize all update UI strings in English, Japanese, and Chinese — `todo` · `P0` · `depends: P2-01, P2-02`
  - **Files:** `crates/sudoku-app/src/i18n/{mod,en,ja,zh}.rs`
  - **Details:**
    - Add every user-facing label, status message, error state, button, and menu item across `en.rs`, `ja.rs`, and `zh.rs`.
  - **Acceptance:** All three locales compile cleanly with zero missing fields and natural phrasing; no hardcoded English strings in updater UI.

---

## Phase 3 — Verified Download & In-App Installation

- [ ] **P3-01** Implement streaming download with progress, cancellation & SHA-256 verification — `todo` · `P0` · `depends: P1-02, P2-02`
  - **Details:**
    - Download the platform archive and `SHA256SUMS.txt` into a dedicated temporary staging directory under the platform cache/temp dir.
    - Stream download progress (`bytes_downloaded / total_bytes`) back to the GPUI update dialog with a working Cancel button that cleans up partial files.
    - Verify the downloaded archive's SHA-256 digest against the matching entry in `SHA256SUMS.txt`; abort and delete the file on any mismatch or missing digest.
    - Reject non-HTTPS download URLs and validate ZIP entry paths against path traversal (`..` / absolute paths).
  - **Acceptance:** Download progress updates smoothly in the UI, cancellation leaves no stray temp files, and unit/integration tests verify both matching and tampered SHA-256 rejection.
- [ ] **P3-02** Implement macOS bundle swap, relaunch & read-only fallback — `todo` · `P0` · `depends: P3-01`
  - **Details:**
    - Extract `Sudoku-vX.Y.Z-macos-universal.zip` into a staging directory using `ditto -x -k` (preserving macOS bundle metadata, permissions, and ad-hoc signature) and verify `Sudoku.app` exists.
    - Detect whether the running executable lives inside a writable `.app` bundle (excluding `cargo run` dev paths and read-only volumes like a mounted DMG).
    - When writable: spawn a minimal detached helper script/process that waits for the current PID to exit, atomically swaps the old `Sudoku.app` (keeping a temporary backup until move succeeds), removes any quarantine attribute if appropriate or documents expected Gatekeeper behavior for unsigned builds, and relaunches the updated app via `open`.
    - When not writable / dev run: reveal the extracted `Sudoku.app` (or downloaded `.zip`) in Finder and inform the user clearly how to replace it manually.
  - **Acceptance:** Verified end-to-end on macOS: upgrading an installed writable `Sudoku.app` replaces and relaunches cleanly, and running from a read-only/dev path falls back safely without corrupting files.
- [ ] **P3-03** Implement Windows executable swap, relaunch & read-only fallback — `todo` · `P0` · `depends: P3-01`
  - **Details:**
    - Extract `Sudoku-vX.Y.Z-windows-x86_64.zip` into a staging directory and locate `Sudoku.exe` (and bundled `LICENSE` / `README.md`).
    - Detect whether the current `Sudoku.exe` directory is user-writable (excluding read-only locations such as `Program Files` without elevation, or `target/` dev builds).
    - When writable: spawn a detached PowerShell/batch helper that waits for the current PID to exit, swaps `Sudoku.exe` (rolling back if replacement fails), cleans up staging files, and relaunches `Sudoku.exe`.
    - When not writable: open Explorer on the extracted folder (or release page) with a clear message so the user can complete replacement manually.
  - **Acceptance:** Verified end-to-end on Windows: upgrading a user-writable installation replaces `Sudoku.exe` and relaunches cleanly, and read-only directories fall back gracefully without data loss.

---

## Phase 4 — Verification & Release Integration

- [ ] **P4-01** Add automated tests & run full workspace verification gates — `todo` · `P0` · `depends: P3-02, P3-03`
  - **Details:**
    - Cover SemVer parsing/comparison, release notes trimming, asset matching, `SHA256SUMS.txt` parsing/verification, ZIP path-traversal guards, `settings.txt` backward compatibility, and local mock-HTTP download/error tests.
    - Run `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo fmt --all --check`.
  - **Acceptance:** All workspace tests, clippy checks (zero warnings), and formatting checks pass on macOS and Windows CI.
- [ ] **P4-02** Visual snapshot verification & live GitHub Release upgrade smoke test — `todo` · `P1` · `depends: P4-01`
  - **Details:**
    - Capture offscreen snapshots (`cargo build -p sudoku-app --features snapshot`) of the Settings Updates section and Update Available dialog across Light/Dark themes and EN/JA/ZH locales; confirm snapshot runs make zero outbound network requests.
    - Smoke-test upgrading an older packaged build (e.g., `v0.2.0`) against a newer GitHub Release on both macOS and Windows.
  - **Acceptance:** Visual layout verified in Light/Dark & EN/JA/ZH with no clipping/overflow; macOS and Windows end-to-end update smoke tests succeed and results are recorded in the PR record.
