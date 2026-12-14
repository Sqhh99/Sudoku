---
date: 2026-12-14
updated: 2026-12-14
type: task-list
status: active
scope: [sudoku-app]
related:
  - ./2026-12-12-hodoku-migration.md
  - ../README.md
  - ../work-logs/2026-12-14-windows-titlebar.md
---

# Task List: Windows Custom Title Bar & Window Controls (Layout 1)

- **Created:** 2026-12-14 · **Last updated:** 2026-12-14
- **Goal:** Restore full window management on Windows (dragging, double-click maximize/restore, Aero Snap / Snap Layouts, minimize, maximize/restore, and close) using a **Windows-only** symmetric title bar (**Layout 1**: app action buttons on the left, status cluster centered, Windows caption controls flush on the right), while keeping macOS completely unchanged.
- **Originating request:**
  > On Windows, the application window cannot be moved, closed, maximized, or minimized; these controls currently appear to work only on macOS. Please check whether that is the case.
  > After comparing Windows title bar layout options, adopt Layout 1 (symmetric: app buttons on the left, system caption buttons on the right) and organize the work into a task list. This layout must apply to Windows only.
  > (2026-12-14, during implementation) Moving the sidebar buttons to the right might be more intuitive.
- **Root cause summary (verified 2026-12-14):**
  - `crates/sudoku-app/src/main.rs` sets `appears_transparent: true` on all platforms, hiding the native Win32 title bar and caption buttons without drawing custom Windows controls in `crates/sudoku-app/src/ui/layout.rs`.
  - `drag_region` in `layout.rs` only calls `window.start_window_move()` and `window.titlebar_double_click()`, which are no-ops on Windows in `gpui 0.3.0`; Windows relies on `WindowControlArea` (`Drag`, `Min`, `Max`, `Close`) hit-testing (`WM_NCHITTEST`).
  - `render_title_bar` hardcodes `.pl(px(84.))` for macOS traffic lights, leaving unused space on Windows.
- **Scope / Non-goals:**
  - **In scope:** `crates/sudoku-app/src/ui/layout.rs`, `crates/sudoku-app/src/main.rs` (if `TitlebarOptions` needs platform-specific adjustments), Windows caption SVG icons in `assets/icons/` + `crates/sudoku-app/src/assets.rs`, and EN/JA/ZH tooltip strings in `crates/sudoku-app/src/i18n/`.
  - **Out of scope:** Changing the macOS title bar layout or traffic-light positioning; Linux CSD support (can be tracked separately if needed); solver/generator/persistence changes.

## Progress summary

| Phase | Total | Done | In Progress | Todo | Blocked | Deferred | Cancelled |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Phase 1 — Caption Assets & Hit-Test Foundation | 2 | 2 | 0 | 0 | 0 | 0 | 0 |
| Phase 2 — Windows-Only Symmetric Title Bar (Layout 1) | 3 | 3 | 0 | 0 | 0 | 0 | 0 |
| Phase 3 — Verification & Documentation | 2 | 1 | 1 | 0 | 0 | 0 | 0 |
| **Total** | **7** | **6** | **1** | **0** | **0** | **0** | **0** |

## Next up / Handoff notes
- **Current focus:** `P3-02` — confirm the `Windows x86_64` CI build on the PR, then check window management interactively on a Windows machine (list in P3-02). Everything else is done on branch `windows-titlebar` ([work log](../work-logs/2026-12-14-windows-titlebar.md)).
- **Decision (2026-12-14, follow-up request):** Layout 1 changed so the side-panel toggle sits on the **right**, just before the caption buttons (the panel's side); Undo, Redo and Settings stay on the left. In minimalist mode the toggle is hidden.
- **Decision:** Windows chrome is a runtime flag (`SudokuApp::windows_chrome = cfg!(target_os = "windows")`), not `#[cfg]` blocks, so the code is linted on macOS and the snapshot tool can draw it (`chrome:windows`). Caption buttons are the root's last layer so dialogs cannot cover them. They carry no click handlers: `gpui_platform_windows` performs Min / Max / Close itself.
- **Not verified on screen:** caption hover / press colours (snapshots cannot hover) and anything Windows-only (see P3-02).

---

## Phase 1 — Caption Assets & Hit-Test Foundation

- [x] **P1-01** Add Windows caption glyph icons and localized tooltips — `done` (2026-12-14, [work log](../work-logs/2026-12-14-windows-titlebar.md))
  - **Files:** `assets/icons/`, `crates/sudoku-app/src/assets.rs`, `crates/sudoku-app/src/i18n/{mod,en,ja,zh}.rs`
  - **Details:**
    - Add crisp Windows 11-style thin-stroke SVG icons for Minimize (`─`), Maximize (`□`), Restore (overlapping squares), and Close (`✕`), or render clean dedicated caption glyphs; register any new SVGs in `assets.rs` without triggering unused-variant warnings on non-Windows targets.
    - Add `minimize_tip`, `maximize_tip`, `restore_tip`, and `close_tip` to `Strings` across `en.rs`, `ja.rs`, and `zh.rs`.
  - **Acceptance:** All three locales compile with zero missing fields or dead-code warnings under `cargo clippy --workspace --all-targets -- -D warnings` on both macOS and Windows.
- [x] **P1-02** Wire `WindowControlArea::Drag` & verify `gpui_platform_windows` hit-test semantics — `done` (2026-12-14, [work log](../work-logs/2026-12-14-windows-titlebar.md))
  - **Files:** `crates/sudoku-app/src/ui/layout.rs`, `crates/sudoku-app/src/main.rs`
  - **Details:**
    - Attach `.window_control_area(WindowControlArea::Drag)` to the title bar drag regions so Win32 `WM_NCHITTEST` returns `HTCAPTION` (restoring drag-to-move, double-click maximize/restore, and Aero Snap) while preserving macOS mouse handlers.
    - Check `TitlebarOptions` in `main.rs` (`traffic_light_position` only needed on macOS; verify `appears_transparent: true` behavior with `gpui_platform_windows 0.3.0`) and verify how `gpui_platform_windows` handles `WindowControlArea::Min` / `Max` / `Close` mouse events and maximize bounds.
  - **Acceptance:** `WindowControlArea` usage matches `gpui_platform_windows 0.3.0` behavior with no duplicate click handling or broken macOS title bar drag/double-click.

---

## Phase 2 — Windows-Only Symmetric Title Bar (Layout 1)

- [x] **P2-01** Build Windows caption controls group (`Min` / `Max`–`Restore` / `Close`) — `done` (2026-12-14, [work log](../work-logs/2026-12-14-windows-titlebar.md)) · `depends: P1-01, P1-02`
  - **Files:** `crates/sudoku-app/src/ui/layout.rs`
  - **Details:**
    - Render a `#[cfg(target_os = "windows")]` flush-right caption button cluster: three `46 px × 56 px` (`h_full()`) buttons totaling `138 px`, marked with `WindowControlArea::Min`, `WindowControlArea::Max`, and `WindowControlArea::Close`.
    - Dynamically switch the middle button's icon and tooltip between Maximize and Restore using `window.is_maximized()`.
    - Match Windows 11 hover states in both Light and Dark themes: subtle translucent highlight on Minimize/Maximize, and Windows system red (`#c42b1c` background, `#ffffff` foreground) on Close hover.
  - **Acceptance:** All three buttons render flush to the top-right window edge with zero gap, switch Maximize/Restore state accurately, and show proper Light/Dark hover contrast.
- [x] **P2-02** Refactor `render_title_bar` to use symmetric Layout 1 on Windows only — `done` (2026-12-14, [work log](../work-logs/2026-12-14-windows-titlebar.md)) · `depends: P2-01`
  - **Files:** `crates/sudoku-app/src/ui/layout.rs`
  - **Details:**
    - Under `#[cfg(target_os = "windows")]`:
      - Remove the `84 px` macOS left clearance and right `16 px` padding (`pl(px(12.))`, `pr(px(0.))`).
      - Place the 4 app action buttons (`Undo`, `Redo`, `Toggle Panel` when not in minimal mode, `Settings`, ~`144 px`) on the **left**, followed by a flexible `Drag` region.
      - Keep the **centre** status cluster (difficulty/validity badge, clock, pause/resume button, `160 px` spring progress bar) centered between balanced flex sides.
      - Place a flexible `Drag` region on the **right**, followed by the `138 px` Windows caption controls (`flex_none`).
    - Under `#[cfg(not(target_os = "windows"))]` (macOS): keep the existing layout (`pl(px(84.))`, `pr_4()`, left drag region, centre status cluster, right-aligned app action buttons) verbatim.
  - **Acceptance:** On Windows, left (`~144 px`) and right (`138 px`) clusters visually balance around the centered status block with ample drag space on both sides; on macOS, the rendered title bar is unchanged.
- [x] **P2-03** Guard narrow-window (`640 px`) and minimal-mode title bar behavior on Windows — `done` (2026-12-14, [work log](../work-logs/2026-12-14-windows-titlebar.md)) · `depends: P2-02`
  - **Files:** `crates/sudoku-app/src/ui/layout.rs`
  - **Details:**
    - Ensure the centre status cluster, left action group, and right caption controls use `flex_none()` / `min_w_0()` appropriately so shrinking to `window_min_size` (`640 × 640`) never clips or pushes the `Close` button off-screen, and retains usable drag space.
    - Verify both normal mode (4 left action buttons) and minimal mode (3 left action buttons with `Toggle Panel` hidden) keep the centre cluster aligned without overflow.
  - **Acceptance:** At `640 px` width in both normal and minimal modes (and across EN/JA/ZH difficulty badges), all left buttons, centre status, and right `Min`/`Max`/`Close` buttons remain fully visible and clickable.

---

## Phase 3 — Verification & Documentation

- [x] **P3-01** Verify macOS workspace checks, clippy cleanliness & snapshot parity — `done` (2026-12-14, [work log](../work-logs/2026-12-14-windows-titlebar.md)) · `depends: P2-03`
  - **Details:**
    - Run `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo fmt --all --check`.
    - Run offscreen snapshot capture on macOS (`cargo build -p sudoku-app --features snapshot` + `SUDOKU_SNAPSHOT`) and visually verify the macOS title bar is unchanged in Light and Dark themes.
  - **Acceptance:** All workspace tests, clippy (zero dead-code/unused warnings), formatting, and macOS visual parity checks pass.
- [ ] **P3-02** Verify Windows build, interactive window management & write work log — `in-progress` (macOS-side checks and work log done; Windows CI build and interactive check pending) · `depends: P3-01`
  - **Details:**
    - Verify clean Windows compilation (`cargo clippy --workspace --all-targets -- -D warnings` on `windows-latest` CI or Windows machine).
    - Verify interactively on Windows: drag title bar to move window, double-click title bar to maximize/restore, Aero Snap to screen edges, hover Maximize for Windows 11 Snap Layouts (if supported by OS/GPUI), Minimize, Maximize/Restore icon toggle, Close button (including red hover), Light & Dark themes, and `640 px` minimum width.
    - Record a work log under `docs/work-logs/` and update this task list's statuses and `docs/README.md`.
  - **Acceptance:** Windows build and interactive window controls verified end-to-end; work log created and task list closed as `completed`.
