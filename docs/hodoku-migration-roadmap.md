# HoDoKu → Rust/GPUI Migration Status & Roadmap

This document tracks the current migration progress from the original Java [HoDoKu](../HoDoKu) codebase to the Rust + GPUI workspace (`crates/*`), and provides a detailed breakdown of all remaining features not yet ported.

---

## 1. Current Migration Status

The core architecture and gameplay loop are already implemented across four workspace crates:

| Crate | Current Scope | Key Files |
| --- | --- | --- |
| `sudoku-core` | Bit-set grid representation, units/peers, givens vs. placed values, candidates, common puzzle string parsing, fast backtracking solver & uniqueness check | `crates/sudoku-core/src/{grid,sets,units,brute_force}.rs` |
| `sudoku-solver` | **45 human-style techniques** with HoDoKu-aligned scores/difficulties, `Step` highlighting/link metadata, next-step hint, all-steps search, full solve & rating | `crates/sudoku-solver/src/{technique,solver,step}.rs`, `techniques/*.rs` |
| `sudoku-generator` | Random full-grid generation, rotational/asymmetric minimal carving, 5-level difficulty-targeted generation, randomized soundness test (`solver_validity`), basic CLI (`generate`, `rate`, `path`) | `crates/sudoku-generator/src/lib.rs`, `examples/sudoku_cli.rs` |
| `sudoku-app` | GPUI desktop UI, independent player notes with multi-cell drag/⌘/⇧ selection, progressive hints (area → full → apply), collapsible side panel (Hint / Steps / Path / Stats), custom puzzle editor, EN/JA/ZH i18n, system/light/dark themes, settings persistence, auto-save for current & previous games, offscreen visual snapshot runner | `crates/sudoku-app/src/{game,settings,persistence,theme,menus,actions}.rs`, `ui/*.rs` |

> **Doc sync note:** `README.md` currently lists *"saved settings"* under *"Not (yet) ported from HoDoKu"*, though both `crates/sudoku-app/src/settings.rs` and `crates/sudoku-app/src/persistence.rs` are already implemented.

---

## 2. Unported Features Breakdown

### 2.1 Solving Techniques (`sudoku-solver`)

Comparison between `crates/sudoku-solver/src/technique.rs` (45 techniques) and `HoDoKu/src/sudoku/SolutionType.java` + `Options.java` (`DEFAULT_STEPS`).

#### A. Enabled by Default in HoDoKu (Affects Rating Parity)

These techniques are active in HoDoKu's default solver configuration; implementing them is required to match HoDoKu's puzzle difficulty ratings and solution paths closely.

| Technique | HoDoKu Category | Difficulty | Default Score | HoDoKu Index | HoDoKu Source | Rust Target / Notes |
| --- | --- | --- | ---: | ---: | --- | --- |
| **Unique Rectangle Type 3** | Uniqueness | Hard | 100 | 3700 | `solver/UniquenessSolver.java` | `techniques/uniqueness.rs` — requires naked/locked subset check with extra candidates in the two roof cells |
| **Unique Rectangle Type 6** | Uniqueness | Hard | 100 | 4000 | `solver/UniquenessSolver.java` | `techniques/uniqueness.rs` — X-Wing-like strong-link restriction on one UR digit |
| **Avoidable Rectangle Type 1** | Uniqueness | Hard | 100 | 4020 | `solver/UniquenessSolver.java` | `techniques/uniqueness.rs` — relies on `Grid::is_given` (already tracked in `sudoku-core`) |
| **Avoidable Rectangle Type 2** | Uniqueness | Hard | 100 | 4030 | `solver/UniquenessSolver.java` | `techniques/uniqueness.rs` — relies on `Grid::is_given` |
| **Sue de Coq** | Miscellaneous | Unfair | 250 | 5300 | `solver/MiscellaneousSolver.java` | New `techniques/misc.rs` — box-line intersection with 2-to-3 cells + disjoint row/col & box ALS |
| **Grouped Nice Loop / Grouped AIC** | Chains and Loops | Unfair | 300 | 5650 | `solver/TablingSolver.java`, `solver/GroupNode.java` | Extend `techniques/chains.rs` (or new tabling module) + add grouped-node representation in `step.rs` and `ui/board.rs` |
| **ALS-XY-Chain** | Almost Locked Sets | Unfair | 340 | 5900 | `solver/AlsSolver.java`, `solver/RestrictedCommon.java` | Extend `techniques/als.rs` (already has ALS enumeration, ALS-XZ, and ALS-XY-Wing) |
| **Franken X-Wing** | Franken Fish | Unfair | 300 | 6100 | `solver/FishSolver.java` | Extend `techniques/fish.rs` to allow boxes in base/cover sets |
| **Franken Swordfish** | Franken Fish | Unfair | 350 | 6200 | `solver/FishSolver.java` | Same generalized fish finder as Franken X-Wing |
| **Finned Franken X-Wing** | Finned Franken Fish | Unfair | 390 | 6700 | `solver/FishSolver.java` | Generalized fish finder with endo-fins and cannibalistic eliminations |
| **Finned Franken Swordfish** | Finned Franken Fish | Unfair | 410 | 6800 | `solver/FishSolver.java` | Generalized fish finder with endo-fins |
| **Forcing Net (Contradiction & Verity)** | Last Resort | Extreme | 700 | 8600 | `solver/TablingSolver.java` | Split `techniques/forcing.rs` (currently mixes singles + 4 net techniques under a single `ForcingChain` variant at score 500) into distinct `ForcingChain` (500) and `ForcingNet` (700), with separate Contradiction / Verity reporting and implication chains |

Also note two sub-pattern variants emitted by HoDoKu's `SingleDigitPatternSolver`:
- **Dual 2-String Kite** (`DUAL_TWO_STRING_KITE`)
- **Dual Empty Rectangle** (`DUAL_EMPTY_RECTANGLE`)

#### B. Disabled by Default in HoDoKu (Optional / Find-All-Steps / Extreme)

These are disabled in HoDoKu's default solver profile (or enabled only for "Find All Steps"), useful for power users, custom solver profiles, and extreme puzzle analysis.

| Technique Family | Variants | HoDoKu Difficulty | Default Score | HoDoKu Source | Notes |
| --- | --- | --- | ---: | --- | --- |
| **Large Basic / Finned / Sashimi Fish** | Size 5 (Squirmbag), Size 6 (Whale), Size 7 (Leviathan) | Unfair | 470 | `solver/FishSolver.java` | Technically dual to size 2–4 fish, mostly relevant for "All Steps" completeness |
| **Death Blossom** | Stem cell + ALS petals per candidate | Unfair | 360 | `solver/AlsSolver.java` | Enabled in HoDoKu's `allStepsEnabled` by default; builds on `techniques/als.rs` |
| **Larger Franken Fish** | Franken / Finned Franken Jellyfish (370 / 430), Squirmbag, Whale, Leviathan (470) | Unfair / Extreme | 370–470 | `solver/FishSolver.java` | Covered automatically if fish solver is parameterized by max size & shape |
| **Mutant & Finned Mutant Fish** | Size 2–4 (450 / 470), Size 5–7 (470) | Extreme | 450–470 | `solver/FishSolver.java` | Arbitrary mixes of rows, columns, and boxes in both base and cover sets; requires careful pruning for performance |
| **Kraken Fish** | Kraken Fish Type 1 & Type 2 | Extreme | 500 | `solver/FishSolver.java` + `solver/TablingSolver.java` | Combines finned/generalized fish with forcing chains from each fin; depends on tabling solver |
| **Templates** | Template Set (`TEMPLATE_SET`), Template Delete (`TEMPLATE_DEL`) | Extreme | 10000 | `solver/TemplateSolver.java`, `templates.dat` | Precomputed 46,656 valid single-digit placement templates (bitmask intersections) |

#### C. Solver Data Model Enhancements Needed for Advanced Techniques
- **`Step` / UI Rendering (`crates/sudoku-solver/src/step.rs`, `crates/sudoku-app/src/ui/board.rs`)**:
  - Support **grouped nodes** (multi-cell boxes/segments linked by a single strong/weak arrow) for Grouped Nice Loops / Grouped AICs.
  - Support **ALS group visualization** (distinct color roles per ALS set and restricted commons for ALS-XY-Chain and Death Blossom).
  - Support **branching chain trees** for Forcing Chains / Forcing Nets and Kraken Fish so the UI can highlight individual branches or full nets cleanly.
  - Support **endo-fins & cannibalistic eliminations** in fish step metadata.

---

### 2.2 Training Modes & Analytical Tools

| Feature | HoDoKu Reference | Description & Implementation Notes |
| --- | --- | --- |
| **Learning Mode** | `GameMode.LEARNING`, `ConfigTrainigPanel.java`, `ConfigTrainingDialog.java` | User selects one or more target techniques; the generator produces puzzles guaranteed to require them, and the app automatically solves up to the first occurrence of a target technique so the player practices spotting it immediately. |
| **Practising Mode** | `GameMode.PRACTISING`, `BackgroundGeneratorThread.java` | Generates puzzles containing the selected target techniques, but starts from the beginning (initial givens) instead of skipping ahead. |
| **Solve Up To** | `MainFrame.solveUpToButton`, `ConfigProgressPanel.java` | Advances the current puzzle automatically using all techniques marked as "progress steps" (or up to a selected difficulty/technique) until a harder step is reached. |
| **Set All Singles** | `MainFrame.alleHiddenSinglesSetzenMenuItem` | One-click action to fill all currently available Full Houses, Naked Singles, and Hidden Singles in sequence (recording a single undoable transaction). |
| **Backdoor Search** | `BackdoorSearchDialog.java` | Searches for minimal sets of 1, 2, or 3 placements/eliminations ("backdoors") after which the puzzle collapses using only Singles (or Singles + basic techniques). |
| **Live Progress / Remaining Difficulty** | `ProgressChecker.java`, `MainFrame.progressLabel` | Background recalculation showing the difficulty and percentage of score remaining from the player's current board state. |

---

### 2.3 Board Interaction, Visual Aids & Session Management

| Feature | HoDoKu Reference | Description & Implementation Notes |
| --- | --- | --- |
| **Manual Coloring (Cells & Candidates)** | `SudokuPanel.java`, `StatusColorPanel.java` | 5 pairs of user-controlled highlight colors (10 swatches) that can be painted onto either whole cells or individual candidates, plus quick clear/reset. Essential for manually working through Simple/Multi Colors, X-Chains, and AICs. Should be persisted in undo/save state or kept as a separate overlay layer. |
| **Advanced Candidate Filters** | `MainFrame.fxyToggleButton`, `MainFrame.redGreenToggleButton` | Currently `sudoku-app` supports highlighting a single digit (`1–9`). Missing: (1) **XY / Bivalue filter** highlighting all cells with exactly 2 candidates; (2) **Inverted (Red/Green) filter mode** showing cells where a digit is *excluded* vs. *possible*. |
| **ColorKu Mode** | `ColorKuImage.java`, `ConfigColorkuPanel.java` | Replaces digits `1–9` with 9 distinct colored circles (both in placed cells and candidate slots). |
| **Active Cell Zoom Panel** | `CellZoomPanel.java` | Dedicated side-panel view showing an enlarged version of the selected cell with clickable candidate toggles, value buttons, and color buttons. |
| **Named Savepoints** | `RestoreSavePointDialog.java`, `GuiState.java` | Manually bookmark named checkpoints (`Create Savepoint` / `Restore Savepoint`) within a solving session to test hypotheses without losing progress. |
| **Puzzle History Browser** | `HistoryDialog.java` | Persistent list of previously generated/played puzzles with date, difficulty, score, and completion status, allowing the user to reopen any past game. *(Currently only `current-game.txt` and `previous-game.txt` are stored via `persistence.rs`.)* |

---

### 2.4 Solver, Generator & Appearance Configuration

| Feature | HoDoKu Reference | Description & Implementation Notes |
| --- | --- | --- |
| **Solver Profile Editor UI** | `ConfigSolverPanel.java`, `ConfigLevelFontPanel.java` | `SolverConfig` in `sudoku-solver` already accepts an ordered `Vec<Technique>`, but it is currently hardcoded to `Technique::ALL`. Add UI controls to toggle individual techniques on/off, drag-reorder search priority, customize per-technique scores, and edit the score ceilings for the 5 difficulty levels. |
| **Per-Technique Search Parameters** | `ConfigStepPanel.java`, `ConfigFindAllStepsPanel.java` | Configurable limits such as: max fish size / max fins / max endo-fins, max chain length, allow/disallow uniqueness techniques (for players who avoid uniqueness assumptions), ALS overlap rules, and separate "Find All Steps" filter checkboxes. |
| **Configuration File Import / Export** | `Options.java` (`*.hcfg`) | Export/import full solver and UI profiles for sharing or switching between rating presets (e.g. "No Uniqueness", "Fish-Only", "SE-like"). |
| **Custom Generator Patterns** | `GeneratorPattern.java`, `GeneratorPatternPanel.java`, `ConfigGeneratorPanel.java` | Visual 9×9 pattern editor allowing users to specify exact clue positions (or additional symmetries beyond `None` and `Rotational`: horizontal, vertical, diagonal, 4-way/8-way) when generating puzzles. |
| **Theme Palette & Font Customization** | `ConfigColorPanel.java`, `MyFontChooser.java` | Allow overriding theme colors (givens, values, candidates, step highlight roles, chain links, manual color swatches) and board fonts beyond the built-in Light/Dark presets in `theme.rs`. |

---

### 2.5 Import / Export, Printing & Batch CLI

| Feature | HoDoKu Reference | Description & Implementation Notes |
| --- | --- | --- |
| **Rich Puzzle File Formats** | `MainFrame.java`, `SudokuUtil.java`, `ClipboardMode.java` | Open/save HoDoKu `.hsol` files (full game state, notes, colors, history) and SimpleSudoku `.ss` files. |
| **Extended Clipboard Export Modes** | `ClipboardMode.java` | Currently `CopyPuzzle` copies a single 81-char string. Add: Copy Givens only, Copy Placed Values, Copy Candidate/PM Grid (ASCII art), Copy PM Grid with Active Step, Copy HoDoKu Library Format, and Copy for SimpleSudoku. |
| **Export Board as PNG** | `WriteAsPNGDialog.java` | Render the current board (with optional active hint/step overlay and configurable pixel resolution) directly to a PNG file. *(Can reuse parts of the existing offscreen GPUI rendering pipeline in `snapshot.rs`, or an SVG/2D rasterizer.)* |
| **Printing & Booklet Printing** | `PrintSolutionDialog.java`, `ExtendedPrintDialog.java` | Print single puzzle, print full solution path, and **Extended Print** (generate & lay out multi-puzzle sheets/booklets with configurable difficulty mix and layout). |
| **Batch CLI & Research Tools** | `Main.java` (`BatchSolveThread`, `SearchForTypeThread`, `sortPuzzleFile`), `RegressionTester.java` | Expand `crates/sudoku-generator/examples/sudoku_cli.rs` (or promote to a dedicated `sudoku-cli` binary crate) to support: batch solving puzzle lists with timing & technique statistics, continuous generation searching for specific technique combinations, filtering/sorting puzzle collections, and running regression suites against known puzzle libraries. |

---

## 3. Suggested Implementation Roadmap

To maximize player value and solver parity with HoDoKu, the remaining work can be sequenced into five phases:

### Phase 1 — Solver Rating Parity (High Impact, Low UI Risk)
1. Add **UR Type 3**, **UR Type 6**, **Avoidable Rectangle 1 & 2** in `techniques/uniqueness.rs`.
2. Add **Sue de Coq** (`techniques/misc.rs`) and **ALS-XY-Chain** (`techniques/als.rs`).
3. Generalize `techniques/fish.rs` to support **Franken** & **Finned Franken** X-Wing / Swordfish (and optionally Jellyfish).
4. Introduce **Grouped Nodes** and **Grouped Nice Loop / Grouped AIC**, plus split **Forcing Chain** vs. **Forcing Net**.
5. Validate every new technique with `VALIDITY_PUZZLES=500 cargo test --release -p sudoku-generator --test solver_validity`.

### Phase 2 — Trainer & Power-User Solving Aids (High User Value)
1. **Manual Coloring** (cell & candidate color swatches) + **XY (Bivalue) & Inverted Filters**.
2. **Set All Singles** and **Solve Up To** actions.
3. **Learning / Practising Modes** (technique-targeted generation and auto-advance to target step).
4. **Live Progress / Remaining Difficulty** indicator and **Named Savepoints**.

### Phase 3 — Solver & Generator Configurability
1. Expose `SolverConfig` in the Settings dialog (enable/disable techniques, toggle Uniqueness rules, reorder priorities, custom scores/thresholds).
2. Add **Custom Generator Patterns** & additional symmetry modes in `sudoku-generator` + UI editor.
3. Add **Puzzle History** browser and `.hcfg` / profile import-export.

### Phase 4 — Expert / Extreme Techniques & Diagnostics
1. **Death Blossom**, **Mutant / Finned Mutant Fish**, **Kraken Fish**, and **Templates** (optional / off by default).
2. **Backdoor Search** dialog.
3. **Active Cell Zoom** panel and **ColorKu** display mode.

### Phase 5 — Ecosystem, Export & Batch Tooling
1. Extended clipboard formats (PM Grid, PM Grid + Step, Library format, SimpleSudoku `.ss`) and `.hsol` import/export.
2. PNG board export and printable PDF / booklet generator.
3. Full-featured `sudoku-cli` for batch rating, technique hunting, puzzle filtering, and benchmark/regression runs.

---

## 4. Intentional UX Differences (Design Notes)

Not every HoDoKu UI element needs a 1:1 Swing port:
- **Modern Settings & Overlays:** HoDoKu's deeply nested Swing `ConfigDialog` tabs and modal dialogs should map cleanly onto the existing GPUI modal / tabbed Settings architecture (`ui/overlays.rs`) and collapsible side panel (`ui/panel.rs`).
- **Player Notes vs. Logical Grid:** The Rust app already separates player notes from the solver's logical candidates cleanly (with optional *Show all candidates*), improving on HoDoKu's single-layer candidate editing UX.
- **Cross-Platform Printing:** Rather than Java AWT `Printable` dialogs, generating clean vector PDFs (e.g., via `printpdf` or SVG→PDF) is likely a cleaner fit for macOS/Linux/Windows booklet printing.
