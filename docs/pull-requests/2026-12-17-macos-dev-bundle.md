---
date: 2026-12-17
type: pull-request
status: ready
branch: macos-dev-bundle
scope: [sudoku-app, build]
related:
  - ../work-logs/2026-12-14-app-icon.md
  - ../pull-requests/2026-12-17-fix-macos-app-icon.md
---

# PR: fix(app): launch macOS cargo runs inside a .app bundle for Stage Manager icon

- **Date:** 2026-12-17
- **Branch:** `macos-dev-bundle` → `main` (base: `6ed2cd2`)
- **Related records:** [app icon work log](../work-logs/2026-12-14-app-icon.md),
  [PR #19 record](../pull-requests/2026-12-17-fix-macos-app-icon.md)

## Related
Follow-up to #19. Calling `NSApplication::setApplicationIconImage` updates the Dock
and Cmd+Tab switcher for bare binaries, but macOS Stage Manager (`WindowManager.app`)
and `NSRunningApplication.icon` ignore in-memory `applicationIconImage` and query
LaunchServices / IconServices for a `.app` bundle's `Info.plist` and `AppIcon.icns`.
As a result, running `cargo run -p sudoku-app` (or `--release`) still showed a blank
document icon in Stage Manager thumbnails.

## What changed
- **macOS Cargo runner (`.cargo/config.toml`):**
  - Configured `[target.'cfg(target_os = "macos")'] runner = "scripts/macos-run.sh"`.
  - Windows and Linux builds/runs are completely unaffected.
- **Dev `.app` bundle launcher (`scripts/macos-run.sh`):**
  - Any binary whose basename is not `sudoku` (such as `cargo test` binaries
    `sudoku-<hash>` or CLI examples) passes straight through via `exec "$bin" "$@"`.
  - For the `sudoku` GUI binary, assembles `target/<profile>/Sudoku.app` with
    `Info.plist` (`CFBundleIdentifier = io.github.sqhh99.sudoku`,
    `CFBundleIconFile = AppIcon`, `CFBundlePackageType = APPL`),
    `Resources/AppIcon.icns`, and an APFS copy-on-write clone (`cp -c`, with `cp -f`
    fallback) of the compiled binary.
  - Ad-hoc signs the bundle (`codesign --force --sign -`), registers it with
    `lsregister -f` when `Info.plist` or `AppIcon.icns` changes, and runs
    `exec "$app/Contents/MacOS/sudoku" "$@"` so terminal stdio, Ctrl+C, exit status,
    and environment variables behave identically to a normal `cargo run`.
  - The generated bundle lives inside git-ignored `target/`.

## Type of change
- [x] Bug fix
- [ ] New feature
- [ ] Performance or refactoring (no behavior change intended)
- [ ] Docs, CI, or build only

## Risks & Compatibility
- Scoped strictly to `[target.'cfg(target_os = "macos")']`; Windows and Linux CI/local workflows do not invoke the runner.
- `cargo test` binaries have hashed filenames (`sudoku-<hash>`) and bypass bundling immediately.
- `main.rs`'s `install_app_icon()` remains in place as a fallback if someone runs `./target/<profile>/sudoku` directly without `cargo run`.

## How it was tested
- [x] `(cd crates/sudoku-app && cargo test)` — pass (33 passed; verified subdirectory invocation and test passthrough)
- [x] `SUDOKU_SNAPSHOT="/tmp/bundle-shot;wait" cargo run -p sudoku-app --features snapshot` — pass (bundled and ran `target/debug/Sudoku.app/Contents/MacOS/sudoku`)
- [x] `plutil -lint target/debug/Sudoku.app/Contents/Info.plist` — OK
- [x] `codesign --verify --verbose target/debug/Sudoku.app` — valid on disk, satisfies Designated Requirement
- [x] Inspected `NSWorkspace.shared.icon(forFile: ".../target/debug/Sudoku.app")` — renders the porcelain Sudoku icon cleanly across all 32 representations
- [x] `cargo test --workspace` — pass (app 33, core 10, generator 7 + validity 2, solver 4 + 7 + 13)
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass
- [x] `cargo fmt --all --check` — pass
- [ ] Windows / Intel macOS CI jobs — covered by PR CI workflows.

## Checklist
- [x] Verified scope boundaries and open items are documented
- [ ] New user-facing strings (including technique names/explanations) are added to all three locales: `crates/sudoku-app/src/i18n/{en,ja,zh}.rs` — N/A (no text changes)
- [ ] Solver/core changes pass `VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity` — N/A (no `sudoku-core` or `sudoku-solver` changes)
- [x] UI changes are verified visually (inspected resolved `Sudoku.app` icon via `NSWorkspace` and verified bundled snapshot launch)
- [ ] Changes to `settings.txt` or saved game / history formats preserve backward compatibility (or document the migration explicitly) — N/A (no persistence changes)
- [ ] Matching task list in `docs/tasks/` (e.g., `docs/tasks/2026-12-12-hodoku-migration.md`) and `README.md` are updated if a tracked HoDoKu feature or technique was added — N/A (dev launch packaging fix)
- [x] AI disclosure: Yes — the macOS Cargo runner, `.app` bundle script, and records were written with AI assistance; verified with `cargo test --workspace`, `cargo clippy`, `cargo fmt --all --check`, `plutil -lint`, `codesign --verify`, `NSWorkspace` icon inspection, and a bundled snapshot run.
