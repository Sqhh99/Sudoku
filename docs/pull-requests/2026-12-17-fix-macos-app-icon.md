---
date: 2026-12-17
type: pull-request
status: ready
branch: fix-macos-app-icon
scope: [sudoku-app]
related:
  - ../work-logs/2026-12-14-app-icon.md
  - ../pull-requests/2026-12-14-macos-runtime-icon.md
---

# PR: fix(app): set NSApplication icon image so macOS switchers show the app icon

- **Date:** 2026-12-17
- **Branch:** `fix-macos-app-icon` → `main` (base: `cf014e5`)
- **Related records:** [app icon work log](../work-logs/2026-12-14-app-icon.md),
  [previous runtime Dock icon PR](../pull-requests/2026-12-14-macos-runtime-icon.md)

## Related
Fixes the missing macOS app icon in Stage Manager window thumbnails, Cmd+Tab, Mission Control, and minimized-window badges when running the bare executable via Cargo.

## What changed
- **Use `NSApplication::setApplicationIconImage` instead of `NSDockTile::setContentView`:**
  - Previously, `install_dock_icon()` painted an `NSImageView` directly into `dockTile().contentView`, which only updated the Dock slot and left `NSApplication.applicationIconImage` at macOS's generic blank-document fallback.
  - Renamed to `install_app_icon()` in `crates/sudoku-app/src/main.rs` and switched to `NSApplication::sharedApplication(mtm).setApplicationIconImage(Some(&icon))` so macOS propagates the icon across the Dock, Stage Manager thumbnails, Cmd+Tab switcher, Mission Control, and minimized-window badges.
  - Packaged `.app` bundles with `CFBundleIconFile` still return early and keep their multi-size `AppIcon.icns`.
- **Minimal lint & feature adjustments (`crates/sudoku-app/Cargo.toml`):**
  - Trimmed `objc2-app-kit` features from 8 down to 3 (`std`, `NSApplication`, `NSImage`).
  - Changed `sudoku-app` to `unsafe_code = "deny"` (keeping root `Cargo.toml` and `sudoku-core` / `sudoku-solver` / `sudoku-generator` at `forbid`) and scoped `#[allow(unsafe_code)]` solely to the single main-thread `setApplicationIconImage(Some(&icon))` call with a `// SAFETY:` justification.

## Type of change
- [x] Bug fix
- [ ] New feature
- [ ] Performance or refactoring (no behavior change intended)
- [ ] Docs, CI, or build only

## Risks & Compatibility
- macOS-only runtime behavior for bare executables without `CFBundleIconFile`. Packaged macOS `.app` bundles and Windows builds are unaffected.
- `Cargo.lock` is unchanged (`cargo check --locked --workspace` passes).
- `setApplicationIconImage:` is marked `unsafe` by `objc2-app-kit` only because Apple's Objective-C header omits `_Nullable` for the `None` case; passing a valid `Some(&icon)` on the main thread (`MainThreadMarker`) is sound.

## How it was tested
- [x] `cargo check --locked --workspace` — pass
- [x] `cargo test --workspace` — pass (app 33, core 10, generator 7 + validity 2, solver 4 + 7 + 13)
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass (also `-p sudoku-app --features snapshot --all-targets`)
- [x] `cargo fmt --all --check` — pass
- [x] Startup smoke check with `cargo build -p sudoku-app --features snapshot` and `SUDOKU_SNAPSHOT="…;wait" ./target/debug/sudoku` — pass
- [ ] Intel macOS / Windows CI targets — not run locally; covered by PR CI workflows.

## Checklist
- [x] Verified scope boundaries and open items are documented
- [ ] New user-facing strings (including technique names/explanations) are added to all three locales: `crates/sudoku-app/src/i18n/{en,ja,zh}.rs` — N/A (no text changes)
- [ ] Solver/core changes pass `VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity` — N/A (no `sudoku-core` or `sudoku-solver` changes)
- [x] UI changes are verified visually (AppKit icon assignment verified; snapshot startup smoke check passed)
- [ ] Changes to `settings.txt` or saved game / history formats preserve backward compatibility (or document the migration explicitly) — N/A (no persistence changes)
- [ ] Matching task list in `docs/tasks/` (e.g., `docs/tasks/2026-12-12-hodoku-migration.md`) and `README.md` are updated if a tracked HoDoKu feature or technique was added — N/A (macOS runtime icon bug fix)
- [x] AI disclosure: Yes — the AppKit icon fix, Cargo lint/feature update, and records were written with AI assistance; verified with `cargo check --locked`, `cargo test --workspace`, `cargo clippy`, `cargo fmt --all --check`, and a snapshot startup run.
