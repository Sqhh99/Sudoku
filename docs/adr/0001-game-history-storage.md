---
date: 2026-12-14
type: adr
status: accepted
branch: ui-polish
scope: [sudoku-app]
related:
  - ../work-logs/2026-12-14-pause-menu-and-game-history.md
---

# ADR-0001: Store the game history as one file per game

- **Date:** 2026-12-14
- **Status:** Accepted

## Context
The pause menu gains a *Game history* page listing past games (in progress and
solved) with progress, difficulty, time and last-played date, any of which can
be continued. Until now only two games were persisted next to `settings.txt`:
`current-game.txt` and `previous-game.txt`, both in the `key=value` format of
`Game::to_save` / `Game::from_save`. Games had no identity, so the same game
could not be recognised when saved twice.

## Decision
- Every `Game` gets an `id` (creation time in microseconds, made unique within
  the process) and `last_played` (Unix seconds). Both are written as `id=` and
  `played=` lines in the existing save format; files without them still load
  (a fresh id and the load time are used).
- Past games live in `<config dir>/sudoku/history/<id>.txt`, one file per game,
  using the same save format. `current-game.txt` keeps holding the game being
  played.
- A game enters the history when it is replaced (new game, import, or a
  history entry is continued) if it was played (an undoable move, or at least
  10 s on the clock), and immediately when it is solved. Re-recording a game
  replaces its older copy (same id).
- At most 40 games are kept (`persistence::HISTORY_LIMIT`); the least recently
  played are deleted first.
- Migration: an existing `previous-game.txt` is loaded into the history, saved
  as a history file and deleted. Scripted snapshot runs (persistence off) read
  it without migrating.

## Alternatives considered
- **One `history.txt` with all games:** every change would rewrite every game,
  and one corrupt entry could lose the whole history.
- **SQLite / serde JSON:** a new dependency and a second save format for no
  gain at this size; the `key=value` format is already tested and readable.
- **Keep the single previous game:** does not meet the request for a history.

## Consequences
- Writes are cheap: a history file is written only when a game is recorded and
  deleted when it is continued or dropped; the current game is written as before.
- Loading parses up to 40 files at start-up; each load runs the brute-force
  uniqueness check of `Game::new` (milliseconds per puzzle).
- `Game::progress` now measures the share of *empty* cells the player has
  filled (givens excluded), so a fresh puzzle shows 0 %. This is a display
  change only; nothing persisted depends on it.
- Downgrading to an older build ignores the `history/` folder and the new keys
  (unknown keys are skipped), but the migrated `previous-game.txt` is gone.
