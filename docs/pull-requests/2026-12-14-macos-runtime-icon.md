---
date: 2026-12-14
type: pull-request
status: ready
branch: macos-runtime-icon
scope: [sudoku-app]
related:
  - ../work-logs/2026-12-14-app-icon.md
---

# Show the Sudoku Dock icon for macOS Cargo runs

## Related

Follow-up to #5 on `macos-runtime-icon` from `main` at `2354495`.
See the [icon work log](../work-logs/2026-12-14-app-icon.md).

## What changed

Both debug and release Cargo runs now show the porcelain icon in the macOS
Dock. The launch callback displays the embedded PNG with `NSDockTile` when
the main bundle has no `CFBundleIconFile`. Packaged builds keep their ICNS.
The macOS dependencies reuse two versions already locked for GPUI.

## Type of change

- [x] Bug fix
- [ ] New feature
- [ ] Performance or refactoring
- [ ] Docs, CI, or build only

## Risks & Compatibility

The PNG adds about 150 KiB of image data to macOS executables. The fallback
affects only the running Dock tile. If image initialization fails, startup
continues with the default icon. Finder and other platforms are unchanged.

## How it was tested

- [x] `cargo test --workspace` passed all 38 tests.
- [x] `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --all --check` passed.
- [x] `cargo check --locked --workspace` and `cargo build --locked --release -p sudoku-app` passed.
- [x] Inspected debug and release Dock views through LLDB on Apple Silicon. Both rendered at 128×128 and their source pixels matched the embedded PNG.
- [x] Confirmed a locally signed arm64 bundle used `AppIcon` with no custom Dock view.
- [x] Built with `--features snapshot` and inspected both paused and active game snapshots.
- [ ] Intel macOS and Windows builds were not run locally. The PR workflow covers both targets.

## Checklist

- [x] Scope and verification limits are documented.
- [ ] New strings in `crates/sudoku-app/src/i18n/{en,ja,zh}.rs` are unnecessary because no text changed.
- [ ] `VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity` does not apply because solver and core are unchanged.
- [x] Visually verified the running Dock views and GPUI snapshots.
- [ ] Compatibility checks for `settings.txt`, saved games and history do not apply because their formats are unchanged.
- [ ] Updates to `docs/hodoku-migration-roadmap.md` and `README.md` do not apply because no HoDoKu feature or technique was added.
- [x] AI assistance was used for the implementation and records. Verification included workspace checks, AppKit inspection and visual checks.
