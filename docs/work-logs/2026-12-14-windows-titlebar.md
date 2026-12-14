---
date: 2026-12-14
type: work-log
status: in-progress
branch: windows-titlebar
scope: [sudoku-app]
related:
  - ../tasks/2026-12-14-windows-titlebar.md
---

# Work log: Windows title bar and window controls

- **Date:** 2026-12-14
- **Branch:** `windows-titlebar` (base: `6a8ee40`, `main`)
- **Commits:** see the commit that adds this file
- **Related:** [Task list](../tasks/2026-12-14-windows-titlebar.md) (P1-01 … P3-01 done, P3-02 waiting on a Windows check)

## 1. Request
> start @docs/tasks/2026-12-14-windows-titlebar.md

Follow-up during the work:
> Moving the sidebar buttons to the right might be more intuitive.

On Windows the window could not be moved, minimized, maximized or closed: the
title bar is hidden (`appears_transparent: true`) and nothing replaced it.

**Decisions:**
- **Side-panel toggle on the right** (follow-up request): on Windows, Undo, Redo
  and Settings sit on the left; the side-panel toggle sits on the right, on the
  panel's side, just before the caption buttons. Read as "the button for the
  side panel"; moving every app button to the right would be a small change in
  `render_title_bar`.
- **Runtime flag instead of `#[cfg]` blocks:** `SudokuApp::windows_chrome` is
  `cfg!(target_os = "windows")`. The Windows code is therefore compiled, linted
  and testable on macOS (no platform-only dead code), and the snapshot tool can
  draw the Windows layout with `chrome:windows`.
- **Caption buttons above dialogs:** the settings and solved dialogs cover the
  whole window and occlude what is under them, which would have blocked the
  caption buttons. They are drawn as the root's last layer instead, as native
  caption buttons would be.
- **Close tooltip** reuses the existing `close` string rather than a new
  `close_tip`.
- **Glyphs:** Lucide `minus`, `square` and `x`; Restore is Lucide `copy`
  mirrored (`copy-mirrored.svg`) so the front square sits bottom-left, as in
  Windows.

## 2. What `gpui_platform_windows 0.3.0` does (P1-02)
Read from the crate source (`events.rs`):
- `WM_NCHITTEST` asks GPUI for the `WindowControlArea` under the mouse: `Drag` →
  `HTCAPTION` (move, double-click maximize, Aero Snap, system menu on right
  click), `Min` / `Max` / `Close` → `HTMINBUTTON` / `HTMAXBUTTON` / `HTCLOSE`.
- The platform performs minimize, maximize / restore and close itself on
  `WM_NCLBUTTONUP` over the same area it was pressed on. A GPUI click handler on
  those buttons would run the action twice, so the caption buttons have none.
- GPUI gets the non-client mouse events first; a handler that stops propagation
  would swallow the drag or the click. The title bar's handlers do not.
- The hit test returns the **first registered** control area under the mouse,
  and parents register before children, so a `Drag` area must not wrap buttons.
  Only the empty title bar stretches are `Drag`.
- `start_window_move` and `titlebar_double_click` are no-ops on Windows, so the
  macOS mouse handlers stay without double-triggering.
- `traffic_light_position` is ignored on Windows; `main.rs` needs no change.

## 3. Files changed
| File | Change & Rationale |
| --- | --- |
| `crates/sudoku-app/src/ui/layout.rs` | Drag stretches get `WindowControlArea::Drag`. `render_title_bar` builds the buttons once and lays them out per platform: Windows (left: undo, redo, settings; centre: status; right: panel toggle and 138 px for the caption buttons) or macOS (unchanged). New `render_caption_buttons` and `caption_button`: 46 px buttons, maximize / restore from `window.is_maximized()`, translucent hover and press, Windows red (`#c42b1c`) with a white glyph on close hover, dimmed glyphs when the window is inactive. |
| `crates/sudoku-app/src/ui/app.rs` | `windows_chrome` flag; caption buttons rendered after overlays and toasts. |
| `crates/sudoku-app/src/assets.rs`, `assets/icons/{minus,square,copy-mirrored}.svg` | Caption glyphs (Lucide, from allsvgicons.com; `copy-mirrored` derived from `copy`). |
| `crates/sudoku-app/src/i18n/{mod,en,ja,zh}.rs` | `minimize_tip`, `maximize_tip`, `restore_tip`. |
| `crates/sudoku-app/src/snapshot.rs` | `chrome:windows|mac`. |
| `README.md` | Windows title bar note. |

## 4. Verification
- [x] `cargo test --workspace` — pass (app 33, core 10, generator 7 + validity 2, solver 4 + 7 + 13)
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass (also
  `-p sudoku-app --features snapshot --all-targets`). The Windows code paths are
  compiled on macOS through the runtime flag.
- [x] `cargo fmt --all --check` — pass
- [ ] `VALIDITY_PUZZLES=200 … solver_validity` — not applicable (no core/solver change).
- [x] macOS parity: the title bar outside the clock is pixel-identical to a
  capture taken before the change (same settings).
- [x] Windows layout drawn on macOS (`chrome:windows`), inspected: light and
  dark, EN / JA / ZH, 1180 × 860 and 640 × 640, normal and minimalist mode
  (toggle hidden), caption buttons undimmed above the settings dialog.
- [ ] **Windows build** — CI's `Windows x86_64` job (build and tests) runs on the PR.
- [ ] **Interactive Windows check** — not possible here: drag, double-click,
  Snap, Snap Layouts flyout on Maximize, minimize, maximize / restore toggle,
  close and its red hover, inactive dimming, light / dark, 640 px width.

## 5. Open items
- The interactive Windows check above (P3-02).
- Hover and press colours of the caption buttons were not seen on screen
  (snapshots cannot hover).
