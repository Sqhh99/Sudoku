# Sudoku

A Sudoku player, trainer and analyzer written in Rust with [GPUI](https://gpui.rs).
It is a reimplementation of [HoDoKu](https://sourceforge.net/projects/hodoku/)'s
core ideas (human-style solver, difficulty rating, hints, solution path) with a
new, modern interface. Icons are from [Lucide](https://lucide.dev) (ISC licence),
downloaded via [allsvgicons.com](https://allsvgicons.com/pack/lucide/).

## Running

```sh
cargo run --release -p sudoku-app
```

The toolchain is pinned in `rust-toolchain.toml` (GPUI tracks the latest stable
Rust). Metal shaders are compiled at runtime (`runtime-shaders` feature, on by
default), so only the Xcode Command Line Tools are required. With full Xcode
installed you can build with `--no-default-features` to precompile them.

## Features

* Random puzzles in five levels (Easy, Medium, Hard, Unfair, Extreme), each with
  a unique solution and rated by the logical solver. One puzzle per level is
  pre-generated in the background, so "New game" is usually instant.
* Pencil marks are the player's own and start empty. "Fill candidates" (`⌘R`)
  fills them in, and *Show all candidates* (Settings) displays the logical
  candidates instead. Hints work either way: they always draw the
  candidates they use.
* Drag across cells (or ⌘/⇧-click) to select several; digits then toggle a
  pencil mark in all of them at once. Clicking outside the board deselects.
  Any note may be written; notes that a placed digit rules out show in red.
* Pausing blurs the board and shows the game menu: the game's time and
  progress, Continue, and two entries that open a second page: *New game /
  Import puzzle* (difficulties, paste, enter your own) and *Game history*
  (past games with a board thumbnail, status, difficulty, progress, time and
  date; unfinished ones can be continued). The current game and up to 40
  past games are saved automatically.
* Minimalist mode (Settings or `M`): only the board is shown. Left-click a
  cell for a pop-up of digits 1–9 and clear; right-click to write notes in
  every selected cell.
* Motion: the selection glides between cells, placed digits land with a
  small bounce (and shake if they break a rule), completing a row, column
  or box sends a wave across it, and dialogs, the side panel, pop-ups and
  toasts slide and fade. Settings › Animations turns it all off.
* Manual colouring: paint cells or individual notes with six swatches
  (three complementary pairs) to work through colouring and chains by hand.
* Pairs filter: highlight every cell with exactly two notes.
* Digit filter (`F`): the selected digit marks itself, the cells where it can go
  (green) or the cells where it cannot (red).
* Training: pick techniques in the game menu and get puzzles whose
  solution uses one of them (there may be another way). *Learn* starts right before the technique, *Practise* at the givens;
  `⇧⌘N` starts the next exercise.
* Savepoints (`⌘D`, list with `⇧⌘D`): positions of a game to return to.
* Set All Singles (`S`) and Solve to Next Technique (`⇧S`): skip the
  routine singles; each use counts as a hint.
* Digit highlighting, undo/redo, pause, timer. Digits that repeat in a row,
  column or box are shown in red (optional). Entries are never checked
  against the solution on screen, so digits cannot be tested for free; a
  hint points out a wrong digit if there is one.
* Progressive hints: first the area to look at, then the full pattern with
  coloured candidates, chain arrows and eliminations, then apply.
* **Hint** tab: the progressive hint card, plus quick tools (set all singles,
  fill candidates, copy puzzle, restart).
* **Steps** tab: every step currently available, grouped into collapsible
  technique cards (collapsed by default) and filterable (all / advanced /
  singles), with board previews.
* **Path** tab: the logical solution from the current position as a timeline,
  with a difficulty breakdown and a "key techniques only" filter.
* **Stats** tab: difficulty, score, the techniques the puzzle requires and the
  current game's progress, time, mistakes and hints. It also searches for backdoors: up to
  three digits or eliminations after which singles solve the rest. *Remaining difficulty*
  (Settings › Gameplay) rates what is left after every move.
* **Cell** tab: the selected cell with large buttons for its digit, notes and colours.
* Paste / copy puzzles (`⌘V` / `⌘C`, any common one-line or block format) and
  enter your own puzzles.
* Exchange puzzles with other programs: *Share & export* in the game menu copies the
  position as text (with candidates, with the next step, in HoDoKu's library format or
  for SimpleSudoku), and `⌘O` / `⌘S` open and save HoDoKu's `.hsol`, SimpleSudoku's
  `.ss` and text files.
* Print & pictures in the game menu: save the board as a PNG picture, and make PDF files
  of the puzzle, its solution path or a booklet of new puzzles with solutions, whose
  pages can be arranged for folding.
* English, Japanese (日本語) and Simplified Chinese (简体中文), including
  technique names and explanations. The system language is used by default;
  switch with the language button or `L`.
* Collapsible side panel (`⌘B`): the board grows, the keypad moves beside it
  when that leaves more room, and hints appear as a compact bar above the board.
* On Windows the title bar draws its own minimize, maximize / restore and close
  buttons, with undo, redo and settings on the left and the side-panel toggle on
  the right; dragging, double-click to maximize and Snap work as usual.
* Eight colour themes (Indigo, Ocean, Forest, Plum, Sepia, Nord, Solarized,
  Graphite), each in light and dark, and four window effects: solid, frosted
  glass, acrylic and liquid glass. The glass effects blur the desktop behind the
  window; the board and dialogs stay opaque so they are easy to read. Liquid
  glass puts the controls on shiny slabs, and uses the system's own Liquid Glass
  for the window on macOS 26 and later. A drop of glass flows to whatever the
  pointer is on, and selections, dialogs and panels move like a liquid too.
* A settings dialog (gear icon, `⌘,`) with a section rail: Appearance (system /
  light / dark, colour theme, window effect, minimalist mode, animations), Board, Gameplay (candidates, conflicts, digit filter),
  New puzzles, Solver, Shortcuts (grouped keyboard commands) and General (language, settings files,
  reset to defaults).
* Solver profile (Settings › Solver): choose which techniques solve and which are listed,
  drag them into another order, change their level and score, the highest score per level
  and the search limits. Ratings, hints and new puzzles follow the profile.
* Board (Settings): your own colours and font for the digits, or colours instead of
  digits, as in HoDoKu's ColorKu.
* New puzzles (Settings): eight arrangements of the givens, or your own pattern.
* Settings can be exported to a file and imported again. HoDoKu's `.hcfg` files work too;
  their solver options are used.
* Settings and games are remembered between launches
  (`~/Library/Application Support/sudoku/settings.txt` on macOS).

## Workspace layout

| Crate | Purpose |
| --- | --- |
| `crates/sudoku-core` | Grid model: bit sets, units/peers, `Grid` (values, givens, candidates), parsing and a fast brute-force solver. |
| `crates/sudoku-solver` | Human-style techniques, `Step` (deduction + highlighting data), `Solver` (hint, all steps, solve and rate). |
| `crates/sudoku-formats` | Puzzles as text and files (HoDoKu, SimpleSudoku), HoDoKu's settings files. |
| `crates/sudoku-generator` | Random grids, minimal puzzles and generation for a target difficulty. |
| `crates/sudoku-print` | Pictures (PNG) and documents (PDF) of puzzles, solutions and booklets. |
| `crates/sudoku-cli` | Command line tool for puzzles and puzzle collections. |
| `crates/sudoku-app` | The GPUI desktop app. |

Inside the app:

* `game.rs` – UI-independent game state: the logical grid the solver uses,
  the player's notes kept separately, history, clock, mistakes; unit tested.
* `theme.rs` – colour themes (light and dark palettes) and window effects; views
  never hard-code colours. To add a theme, add its two palettes, a `ColorTheme`
  variant and its name in `i18n/`; tests check its contrast.
* `board_style.rs` – the player's changes to the board's colours and font.
* `i18n/` – one `Strings` table per language (`en.rs`, `ja.rs`, `zh.rs`); views
  never hard-code text. To add a language, copy `en.rs`, translate it and add a
  `Language` variant. Step notation from the solver (`r1c2<>5`, chains) is
  language-neutral; names and explanations come from these tables.
* `settings.rs` – persisted preferences.
* `persistence.rs` – saving the current and previous game.
* `menus.rs` – the menu bar, rebuilt when the language changes.
* `actions.rs` – actions and key bindings.
* `assets.rs` – embedded icons.
* `ui/app.rs` – root view: state, input handling, background generation and analysis.
* `ui/board.rs` – the board, candidate highlighting and chain arrows.
* `ui/layout.rs`, `ui/panel.rs`, `ui/overlays.rs`, `ui/files.rs`, `ui/solver_settings.rs`,
  `ui/puzzle_settings.rs`, `ui/training.rs`, `ui/savepoints.rs`,
  `ui/board_settings.rs`, `ui/cell_tab.rs`, `ui/print.rs`, `ui/components.rs` – the rest of the UI.

### Command line

`cargo run --release -p sudoku-cli -- <command>` works on single puzzles and on files with one
puzzle per line, using all cores:

```sh
sudoku-cli generate hard -n 10 --with x-wing     # whose solution uses an X-Wing
sudoku-cli generate --train skyscraper -n 5      # nothing harder than the technique
sudoku-cli solve --stats -f puzzles.txt          # rate a collection
sudoku-cli print -o booklet.pdf -f puzzles.txt   # puzzles and solutions to print
sudoku-cli solve --path <puzzle>                 # every step of the solution
sudoku-cli filter --level unfair --with xy-chain=2.. -f puzzles.txt
```

There are also `sort`, `steps`, `backdoors`, `picture`, `convert`, `techniques` and `test`, which checks the
solver against a library of steps in HoDoKu's format. `--config` takes a solver profile: exported
settings or a `.hcfg` file. See `--help`.

### Techniques

Full House, Naked/Hidden Single, Locked Candidates (pointing/claiming), Locked
Pair/Triple, Naked/Hidden Pair/Triple/Quadruple, X-Wing, Swordfish, Jellyfish
(basic, finned and sashimi), Franken X-Wing/Swordfish (basic and finned),
Skyscraper, 2-String Kite, Turbot Fish, Empty Rectangle, W-Wing, XY-Wing,
XYZ-Wing, Unique Rectangle types 1–6, Hidden Rectangle, Avoidable Rectangle
types 1/2, BUG+1, Simple Colors, Multi Colors, Sue de Coq, Remote Pair,
X-Chain, XY-Chain, Nice Loop / AIC (plain and grouped, including continuous
loops), ALS-XZ (incl. doubly linked), ALS-XY-Wing, ALS-XY-Chain, Forcing
Chains/Nets (contradiction and verity) and Brute Force.
Scores and levels follow HoDoKu's defaults.

Off by default, as in HoDoKu: Dual 2-String Kite, Dual Empty Rectangle,
Squirmbag/Whale/Leviathan (basic, finned and sashimi), Franken fish of size
4–7, mutant fish of size 2–7, Kraken Fish types 1/2, Template Set/Delete and
Death Blossom (which the list of all steps does include). Switch them on in
Settings › Solver.

Adding a technique: add a row to the `techniques!` table in
`sudoku-solver/src/technique.rs`, write a finder in `src/techniques/`, and route
it in `techniques/mod.rs`. The randomized soundness test picks it up
automatically.

## Testing

```sh
cargo test --workspace
VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity -- --nocapture
```

`solver_validity` uses half of the CPU cores. It solves random puzzles and
checks **every** step every technique reports at every stage against the
brute-force solution.

### Visual snapshots

The `snapshot` feature renders the window offscreen to PNGs from a script,
which is handy for reviewing UI changes:

```sh
cargo build -p sudoku-app --features snapshot
SUDOKU_SNAPSHOT="/tmp/shots;wait|select:20,hint|hint|panel:path,preview:3|lang:ja,sidepanel|theme" \
  ./target/debug/sudoku
```

See `crates/sudoku-app/src/snapshot.rs` for the commands. Snapshot runs never
write settings or saved games.

## Compared with HoDoKu

Everything in `docs/tasks/2026-12-12-hodoku-migration.md`, the list of HoDoKu features
to port, is done. The work logs name the small differences that remain.
