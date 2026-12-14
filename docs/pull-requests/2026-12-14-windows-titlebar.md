---
date: 2026-12-14
type: pull-request
status: ready
branch: windows-titlebar
scope: [sudoku-app]
related:
  - ../work-logs/2026-12-14-windows-titlebar.md
  - ../tasks/2026-12-14-windows-titlebar.md
---

# PR: fix(app): restore moving, minimizing, maximizing and closing the window on Windows

- **Date:** 2026-12-14
- **Branch:** `windows-titlebar` → `main` (base: `6a8ee40`)
- **Related records:** [work log](../work-logs/2026-12-14-windows-titlebar.md),
  [task list: Windows title bar](../tasks/2026-12-14-windows-titlebar.md) (P1-01 … P3-01 done; P3-02 needs a Windows check)

## Related
On Windows the window could not be moved, minimized, maximized or closed. The
native title bar is hidden (`appears_transparent: true`), nothing replaced its
controls, and the title bar's drag handlers are no-ops on Windows.

## What changed
- **Windows title bar (Layout 1):**
  - Left: Undo, Redo and Settings.
  - Centre: difficulty, clock, pause and progress, as before.
  - Right: the side-panel toggle (on the panel's side; hidden in minimalist mode), then the caption buttons.
- **Window management:**
  - The empty title bar stretches are `WindowControlArea::Drag`. That gives drag-to-move, double-click to maximize, Snap and the right-click system menu.
  - Drag areas never wrap buttons, so the buttons keep their clicks.
- **Caption buttons:**
  - Minimize, Maximize / Restore and Close, 46 px each, flush with the top-right corner.
  - The platform performs the action from the button's hit-test area, so the buttons have no click handlers (one would run the action twice).
  - Hover and press tints; Windows red (`#c42b1c`) with a white glyph on Close hover.
  - Glyphs dim while the window is inactive.
  - Drawn as the window's last layer, so dialogs cannot cover them.
- **macOS:** unchanged (the title bar is pixel-identical to before, apart from the clock).
- **Supporting changes:**
  - `SudokuApp::windows_chrome` (`cfg!(target_os = "windows")`), so the Windows code is compiled and linted on every platform.
  - Snapshot command `chrome:windows|mac`.
  - Lucide icons `minus` and `square`, plus `copy-mirrored` (Lucide `copy` mirrored, for Restore).
  - en/ja/zh tooltips for Minimize, Maximize and Restore; Close reuses the existing string.
  - README note.
- **Also included:** the task list `docs/tasks/2026-12-14-windows-titlebar.md` and its `docs/README.md` index entry.

## Type of change
- [x] Bug fix
- [x] New feature
- [ ] Performance or refactoring (no behavior change intended)
- [ ] Docs, CI, or build only

## Risks & Compatibility
- Not yet run on Windows. Hit-test and click behaviour follow `gpui_platform_windows 0.3.0`'s source (details in the work log).
- No change to `settings.txt`, saved games or history.

## How it was tested
- [x] `cargo test --workspace` — pass (app 33, core 10, generator 7 + validity 2, solver 4 + 7 + 13)
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass (also with `-p sudoku-app --features snapshot`); covers the Windows code paths on macOS
- [x] `cargo fmt --all --check` — pass
- [x] macOS title bar pixel-compared with a capture from before the change.
- [x] Windows layout drawn on macOS (`chrome:windows`), inspected:
  - light and dark, EN / JA / ZH;
  - 1180 × 860 and 640 × 640;
  - normal and minimalist mode;
  - with the settings dialog open.
- [ ] `Windows x86_64` CI build and tests — runs on this PR.
- [ ] Interactive Windows check:
  - drag, double-click to maximize, Snap and the Snap Layouts flyout;
  - minimize, the maximize / restore toggle, close and its red hover;
  - inactive dimming, light / dark themes, 640 px width.

## Checklist
- [x] New user-facing strings (including technique names/explanations) are added to all three locales: `crates/sudoku-app/src/i18n/{en,ja,zh}.rs`
- [ ] Solver/core changes pass `VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity` — N/A (no solver/core changes)
- [x] UI changes are verified visually (`--features snapshot` screenshots; interactive Windows check still pending)
- [ ] Changes to `settings.txt` or saved game / history formats preserve backward compatibility — N/A (no persistence changes)
- [x] Matching task list in `docs/tasks/` (`docs/tasks/2026-12-14-windows-titlebar.md`) and `README.md` are updated
- [x] AI disclosure: Yes — the title bar, caption buttons, strings and records were written with AI assistance; verified with the tests, clippy, rustfmt, the macOS pixel comparison and inspected offscreen snapshots listed above.
