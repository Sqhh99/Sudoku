---
date: 2026-12-14
type: work-log
status: done
branch: ui-polish
scope: [sudoku-app]
related:
  - ../adr/0001-game-history-storage.md
  - ../pull-requests/2026-12-14-ui-polish.md
---

# Work log: Two-level pause menu, game history and difficulty labels

- **Date:** 2026-12-14
- **Branch:** `ui-polish` (base: `ee9169b`)
- **Commits:** see the commit that adds this file
- **Related:** [ADR-0001](../adr/0001-game-history-storage.md), [PR record](../pull-requests/2026-12-14-ui-polish.md)

## 1. Request
> For the "pause" card, I need a two-layered view. By default, when paused, it should only display "Paused," the elapsed time/progress, a "Resume" option, and an entry point for "New Game / Import Puzzle ›." Selecting that entry point should then expand to show the difficulty list, as well as options for pasting a puzzle or entering one manually.
> New feature: Please add a "Game History" section—also integrated into the pause card—using a two-layered layout. This section should display a list of past games, showing details like progress, difficulty, time elapsed, and so on. With this in place, a dedicated "Resume Previous Game" button will no longer be necessary. I’ve attached an image for reference, though I’d like the final design to be slightly more compact vertically.
> Additionally, the difficulty labels—both those above the difficulty options for a new game and the one at the very top of the interface—need some refinement.

The reference image showed a history card with a dotted board thumbnail, an
"in progress" status, a tinted difficulty tag, a large percentage with a bar,
time · relative day, and a play button. Assumption: "difficulty labels" means
the labels on the new-game difficulty rows and the difficulty in the title bar.

## 2. Plan
1. Give `Game` an id and last-played time; store past games one file each (ADR-0001).
2. Replace the app's single `previous` game with a `history` list; record games
   when replaced or solved; continue a history entry by swapping it with the current game.
3. Split the game menu into `MenuPage::{Main, NewGame, History}` with back
   navigation (button and Esc) and a short slide between pages.
4. History cards: canvas thumbnail, status, difficulty tag, progress, timer and
   relative day (`chrono` for local dates).
5. Difficulty: a five-bar level meter component used in the title bar, the menu
   header and the difficulty rows; tinted tag with readable text for cards.
6. Strings in en/ja/zh; snapshot command for menu pages; README.

## 3. Files changed
| File | Change & Rationale |
| --- | --- |
| `crates/sudoku-app/src/game.rs` | `id`, `last_played`, `touch`, `worth_keeping`; `id=`/`played=` save keys; progress excludes givens; tests for ids, progress and roundtrip. |
| `crates/sudoku-app/src/persistence.rs` | Current game plus `history/<id>.txt` files, 40-game limit, migration of `previous-game.txt`. |
| `crates/sudoku-app/src/ui/app.rs` | `history` and `menu_page` state, `record_history`, `resume_history`, `open_new_game_menu`; Esc returns to the main page first; ⌘N opens the difficulty list. |
| `crates/sudoku-app/src/ui/overlays.rs` | Menu split into main / new game / history pages; history card, thumbnail canvas and relative day; solved dialog's "New game" opens the difficulty list. |
| `crates/sudoku-app/src/ui/components.rs` | `difficulty_meter`, `difficulty_label`, `difficulty_tag`. |
| `crates/sudoku-app/src/ui/layout.rs` | Title bar uses `difficulty_label`. |
| `crates/sudoku-app/src/theme.rs` | `difficulty_text` (darker in light mode for tags) and `success`. |
| `crates/sudoku-app/src/i18n/{mod,en,ja,zh}.rs` | New strings; `resume_previous` removed. |
| `crates/sudoku-app/src/assets.rs`, `assets/icons/{chevron-left,history,timer}.svg` | Lucide icons from allsvgicons.com. |
| `crates/sudoku-app/src/snapshot.rs` | `menupage:new|history|main` command. |
| `Cargo.toml`, `crates/sudoku-app/Cargo.toml`, `Cargo.lock` | `chrono` (clock, std) for local calendar days. |
| `README.md` | Game menu description. |

## 4. Verification
- [x] `cargo test --workspace` — pass (app 19, core 10, generator 3 + validity 2, solver 4)
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass
- [ ] `cargo fmt --all --check` — fails, **pre-existing**: the code base has never been
  formatted with default rustfmt settings (352 diff hunks across 41 files, including
  files this change does not touch). Not reformatted here to keep the diff reviewable.
- [ ] `VALIDITY_PUZZLES=200 … solver_validity` — not run; not applicable (no change to
  `sudoku-core` or `sudoku-solver`).
- [x] Offscreen snapshots (`--features snapshot`): main page, new-game page, empty
  history, history with an in-progress and a solved game, light and dark.

Not verified on screen: the "Yesterday" / "N days ago" / date labels (only same-day
games could be produced), the 40-game limit and the `previous-game.txt` migration
(snapshot runs do not migrate); real mouse interaction with the cards.

## 5. Open items
- ~~Decide on rustfmt~~ — done, see the follow-up below.
- History entries cannot be deleted from the UI yet.
- Earlier commits on this branch (menu redesign, minimalist mode, animations) predate
  the records rules and have no work logs of their own; the PR record summarises them.

## Follow-up (2026-12-14): rustfmt

> add rustfmt.toml with max_width 120 and format

Added `rustfmt.toml` (`max_width = 120`, matching the width the code was written
to) and ran `cargo fmt --all` over the workspace. Formatting only; no code
changes. 41 files changed, across all four crates.

- [x] `cargo fmt --all --check` — pass
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass (also with
  `-p sudoku-app --features snapshot`)
- [x] `cargo test --workspace` — pass
- [x] `VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity -- --nocapture`
  — pass (required because `sudoku-core` and `sudoku-solver` files were reformatted)
