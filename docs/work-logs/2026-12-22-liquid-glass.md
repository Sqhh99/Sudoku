---
date: 2026-12-22
type: work-log
status: done
branch: feat-liquid-glass
scope: [sudoku-app]
related:
  - ../pull-requests/2026-12-22-liquid-glass.md
  - ./2026-12-17-color-themes-and-window-effects.md
  - ../plans/2026-12-17-color-themes-and-window-effects.md
  - ../tasks/2026-12-12-hodoku-migration.md
---

# Work log: Liquid glass window effect

- **Date:** 2026-12-22
- **Branch:** `feat-liquid-glass` (base: `a2e6087`)
- **Commits:** see the commit that adds this file
- **Related:** [colour themes and window effects](2026-12-17-color-themes-and-window-effects.md), task `P3-06`

## 1. Request
> Could you help me add a "liquid glass" visual effect to the interface?

Added as a fourth choice under Settings > Appearance > Window effect. The default stays Solid.

## 2. Plan
1. GPUI 0.3 cannot blur or bend what is behind an element, but on macOS it can show a native
   view beneath its content. With the effect on, one `NSGlassEffectView` (macOS 26 and later)
   fills the window. Elsewhere the window keeps the blur of the other glass effects.
2. The window is clearer than with the other effects, too clear for small text. The title bar
   groups, keypad, banners and side panel therefore lie on slabs drawn by GPUI: a translucent
   fill with a lit edge, larger radii and capsule-shaped controls.

One native view per slab was rejected: GPUI cuts a rectangular opening for each, which shows
at rounded corners, and native views trail a frame or two behind animated elements.

## 3. Files changed
| File | Change & Rationale |
| --- | --- |
| `crates/sudoku-app/src/window_glass.rs` | New. Creates the system glass if the class exists, and keeps it in step with the app's light or dark appearance and with full screen (square corners). |
| `crates/sudoku-app/src/theme.rs` | `VisualEffect::Liquid`, the `Glass` lighting colours, `on_window` for tinted slabs, corner radii; contrast tests. |
| `crates/sudoku-app/src/ui/components.rs` | `glass` and `glass_edge` helpers; they do nothing with the other effects. |
| `crates/sudoku-app/src/ui/app.rs` | Creates and drops the system glass with the setting; the content occludes the mouse so that clicks do not go to the native view. |
| `crates/sudoku-app/src/ui/{layout,panel,overlays}.rs` | Slabs and radii. Digits shrink to fit their slab in narrow windows. |
| `crates/sudoku-app/src/i18n/{mod,en,ja,zh}.rs` | Name in all three locales. |
| `crates/sudoku-app/Cargo.toml`, `Cargo.lock` | `objc2` as a direct dependency (already in the tree) and more `objc2-app-kit` features; a second exemption from the `unsafe_code` lint, for `NativeView::new`. |
| `crates/sudoku-app/src/{main,settings,snapshot}.rs`, `README.md`, `docs/tasks/2026-12-12-hodoku-migration.md` | Module declaration, comments and documentation. |

## 4. Verification
- [x] `cargo test --workspace` - pass (app 41, two of them new: text contrast on slabs over a black and a white desktop for every theme, and slabs only with this effect)
- [x] `cargo clippy --workspace --all-targets -- -D warnings` - pass (also `-p sudoku-app --features snapshot`)
- [x] `cargo fmt --all --check` - pass
- [x] Offscreen snapshots before and after with a fixed puzzle - solid, frosted and acrylic are pixel-identical apart from the new button in the settings
- [x] On screen on macOS 27.3, captured over a test pattern - light and dark, settings, game menu, hint, colour mode, puzzle editor, step preview, hidden side panel, minimalist mode, 640x640 and 1000x700 windows, full screen, all three languages, switching effects at run time, starting with the effect saved
- [x] Mouse and keyboard input with the system glass in place - synthetic clicks and key presses reach the app
- [x] Without `NSGlassEffectView` (class lookup made to fail) - falls back to the blurred window
- [x] Code path for other platforms - passes clippy with the `cfg` flipped on macOS
- [ ] Windows, and a real macOS version before 26 - not built, not tested
- [ ] `VALIDITY_PUZZLES=200 ... solver_validity` - not run (no `sudoku-core` or `sudoku-solver` changes)

## 5. Open items
- Only the window is real glass. The slabs are drawn, so they do not bend what is behind them, and the board, dialogs and pop-ups stay opaque.
- Offscreen snapshots cannot show the system glass; it has to be checked on screen.
- `settings.txt` can now hold `visual_effect=liquid`; older versions do not know it and fall back to solid.

## Follow-up (2026-12-22)
### Request
> Could this be further optimized? The current effect isn't very noticeable. The interface should feature a "liquid" interactive effect when the mouse hovers over it, and the interface animations should also incorporate this liquid-like quality.

### What changed
- **Clearer window.** The window's tint went from 58 % to 20 %, so the system glass shows its colours. The slabs got denser in return (56 % to 82 %), and everything readable now lies on one, including "Clear colors" and the Windows caption buttons. Rims are brighter and have cool and warm colour seams, like light split by a thick edge.
- **Hover.** One drop of glass covers the control or cell under the pointer. It flows from one to the next, flattens when pressed and sends out ripples on a click. Rims of slabs near the pointer light up.
- **Motion.** The selected cell, tabs, segmented options and settings pages have a marker that flows to the new choice. Dialogs, the game menu and the digit pop-up spread from a smaller surface and wobble into shape. The side panel, banners, hint card, toasts and placed digits swing into place, and switch knobs stretch on their way.

GPUI has no element transforms or shaders, so the liquid look comes from geometry: each edge of a shape hangs on its own spring. The edge in front is stiffer and runs ahead, the shape gets thinner while it is stretched, and it settles with a small overshoot. The marker of a choice stops at the end of its track.

All of this belongs to the liquid glass effect; the other effects keep their hover colours and animations. With "Animations" off, the drop and the markers jump to their place without motion, ripples or pointer light.

### Files changed
| File | Change & Rationale |
| --- | --- |
| `crates/sudoku-app/src/ui/liquid.rs` | New. The spring shape (`Blob`), the hover drop, choice markers, pointer light and entrances, each with the plain fallback for the other effects. |
| `crates/sudoku-app/src/ui/motion.rs` | `wobble` curve and `SWING` duration. |
| `crates/sudoku-app/src/theme.rs` | New tints and light colours; `Glass::edge` moved here from the components. The contrast test now covers text under the drop and in the pointer's light instead of icons on the bare window. |
| `crates/sudoku-app/src/ui/{components,layout,panel,overlays,board,app}.rs`, `main.rs` | Use the above for hover, selection and entrances. |
| `README.md`, `docs/tasks/2026-12-12-hodoku-migration.md` | Description. |

### Verification
- [x] `cargo test --workspace` (run per package, in parallel) - pass (app 46, five of them new: the shape stretches and comes to rest, turns round without a jump, stays on its track, follows scrolling; the wobble curve)
- [x] `cargo clippy --workspace --all-targets -- -D warnings` - pass (also `-p sudoku-app --features snapshot`)
- [x] `cargo fmt --all --check` - pass
- [x] Offscreen comparison with the original build, ten screens - solid, frosted and acrylic are pixel-identical apart from the extra settings button and a clock that had ticked on
- [x] On screen on macOS 27.3, recorded frame by frame with synthetic pointer moves and clicks - drop across the keypad, board and panel; tab, settings page and cell markers; settings, game menu, digit pop-up, side panel, toast and switch; light and dark; black and white desktops; animations off
- [x] CPU over about five seconds - idle 6 % of one core (solid effect 5 %); 28-40 % while the pointer moves without pause (solid 7 %). A profile showed ordinary layout and painting, no hot spot in the new code.
- [ ] Windows, and a real macOS version before 26 - not built, not tested
- [ ] `VALIDITY_PUZZLES=200 ... solver_validity` - not run (no `sudoku-core` or `sudoku-solver` changes)

### Open items
- The whole window is laid out again for every pointer move. If that ever matters on slower machines, the drop could become a view of its own over a cached one.

## Follow-up (2026-12-23)
Branch `fix-liquid-glass-clarity` (base: `42bcb38`), [PR record](../pull-requests/2026-12-23-liquid-glass-clarity.md).

### Request
> https://moerat.dev/liquid-glass, You can refer to the "liquid glass" effect shown on this webpage to help refine the current liquid glass material. Additionally, please remove the click effect applied to the numbers, as it creates a visual distraction. Also, with the current white-themed design, the interface becomes somewhat unclear once the liquid glass effect is enabled.

**The page could not be read** (the fetch tool refused the domain, and a web search did not find it). The material follows the general technique of such effects instead: a thick, rounded rim that bends light, and a reflection that depends on the direction of the light.

### What changed
- **Material.** A slab is now fairly clear at the rim and dense in the middle, so the colours behind the window gather at its edge while text lies on the dense part. The reflection runs along the rim from the top left, fades, and comes back fainter at the bottom right. The wide cyan and pink glow is down to a thin trace. Slabs cast a soft shadow, except the side panel, whose container would cut it off.
- **Light themes.** White slabs lay on an almost white window. The window now has a grey tint (50 % instead of 20 %), slabs have a darker hairline, and the drop at the pointer is nearly clear instead of tinting the text below it.
- **Clicks.** Digit keys, cells and the digit pop-up no longer react to a press. The rings are gone everywhere, because those of the tool buttons ran over the digits as well. Other controls still get slightly flatter when pressed. A placed digit has the short bounce of the other effects instead of the long swing.

### Files changed
| File | Change & Rationale |
| --- | --- |
| `crates/sudoku-app/src/ui/glass.rs` | New. Paints the dense middle and the rim. |
| `crates/sudoku-app/src/theme.rs` | `Rim`; new values for `Glass`; the window tint of light themes. The contrast test now also covers small print half way into the clear rim. |
| `crates/sudoku-app/src/ui/components.rs` | `glass`, `glass_edge` use the new painting; `glass_tinted` for the active digit. |
| `crates/sudoku-app/src/ui/liquid.rs` | Rings removed, `hover_digit`, the rim of dialogs moves with their surface. |
| `crates/sudoku-app/src/ui/{board,layout,overlays,panel}.rs` | Call sites. |
| `crates/sudoku-app/src/snapshot.rs` | Commands `move`, `mousedown`, `mouseup` and `sleep`, to check hover and press offscreen. |

### Verification
- [x] `cargo test --workspace` (run per package) - pass (app 46, core 10, solver 4 + 7 + 13, generator 7 + validity 2)
- [x] `cargo clippy --workspace --all-targets -- -D warnings` - pass (also `-p sudoku-app --features snapshot`)
- [x] `cargo fmt --all --check` - pass
- [x] Offscreen comparison with the previous build, eight screens - solid, frosted and acrylic are pixel-identical apart from the clock
- [x] A digit key 90 ms and 240 ms after the press - pixel-identical to the hovered key; the previous build shows the rings and the flattened drop
- [x] On screen on macOS 27.3 - light theme over a white, a black and a coloured desktop; settings, game menu, colour mode, digit pop-up, hint with the keypad beside the board; dark theme over a white and a coloured desktop
- [x] CPU while the pointer moves without pause, same script for both builds - about 60 % of one core, 51 % before (two runs each; a third gave far lower values for both and was left out)
- [ ] Presses on board cells and in the digit pop-up - not compared frame by frame; they use the same code as the keys
- [ ] Windows, and a real macOS version before 26 - not built, not tested
- [ ] `VALIDITY_PUZZLES=200 ... solver_validity` - not run (no `sudoku-core` or `sudoku-solver` changes)

### Open items
- Compare with the referenced page once its content is available.
