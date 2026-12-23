---
date: 2026-12-12
updated: 2026-12-23
type: task-list
status: completed
scope: [sudoku-core, sudoku-solver, sudoku-formats, sudoku-generator, sudoku-app]
related:
  - ../pull-requests/2026-12-14-ui-polish.md
  - ../pull-requests/2026-12-14-app-icon.md
  - ../pull-requests/2026-12-14-macos-runtime-icon.md
  - ../adr/0001-game-history-storage.md
  - ../adr/0002-solver-profile-format.md
---

# Task List: HoDoKu → Rust/GPUI Migration

- **Created:** 2026-12-12 · **Last updated:** 2026-12-23 (`P5-03` and `P5-04` on branch `feat-print-export`)
- **Goal:** Track remaining feature parity with the original Java [HoDoKu](../../HoDoKu)
  solver, trainer, and desktop app, alongside Rust/GPUI desktop polish.
- **Current baseline:** 93 solving techniques (57 on by default) implemented in `sudoku-solver`
  (`crates/sudoku-solver/src/technique.rs`), 5-level background puzzle generator, GPUI
  desktop app with independent notes, multi-cell selection, manual coloring, pairs
  filter, Set All Singles / Solve to Next Technique, progressive hints, Steps/Path/Stats
  panels, minimalist mode, animations, 40-game history, EN/JA/ZH i18n, and macOS/Windows
  app icons.

## Progress summary

| Phase | Total | Done | In Progress | Todo | Blocked | Deferred | Cancelled |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Phase 1 — Solver Rating Parity | 8 | 8 | 0 | 0 | 0 | 0 | 0 |
| Phase 2 — Trainer & Power-User Aids | 7 | 7 | 0 | 0 | 0 | 0 | 0 |
| Phase 3 — Solver & Generator Config | 6 | 6 | 0 | 0 | 0 | 0 | 0 |
| Phase 4 — Expert Techniques & Diagnostics | 8 | 8 | 0 | 0 | 0 | 0 | 0 |
| Phase 5 — Ecosystem, Export & CLI | 5 | 5 | 0 | 0 | 0 | 0 | 0 |
| Modernization — Desktop UX & Packaging | 3 | 3 | 0 | 0 | 0 | 0 | 0 |
| **Total** | **37** | **37** | **0** | **0** | **0** | **0** | **0** |

## Next up / Handoff notes
- **Rating parity is complete.** Measure the effect of a technique with `cargo run --release -p sudoku-generator --example technique_impact -- <Technique,...> 1000`, its cost with the example `technique_cost`.
- **All items are done.** Limits that remain are under *Open items* in the work logs, for example one clue pattern instead of several named ones, and no writing of `.hcfg` files.
- **Compare with HoDoKu:** `cargo run --release -p sudoku-cli -- test crates/sudoku-formats/tests/data/steps.txt` checks 425 steps that HoDoKu found; five are known to be missing.
- **File formats of HoDoKu** go into `crates/sudoku-formats`; the test data there was written by HoDoKu itself.
- **Resume context:** Migrated from `docs/hodoku-migration-roadmap.md` into the
  `project-task` hybrid format and verified all completed items against `origin/main`
  (`PR #3`, `PR #4`, `PR #5`, `PR #6`).

---

## Phase 1 — Solver Rating Parity (HoDoKu Default-Enabled)

Techniques enabled by default in HoDoKu (`Options.java: DEFAULT_STEPS`); implementing
these aligns puzzle ratings and solution paths closely with HoDoKu.

- [x] **P1-01** Unique Rectangle Type 3 & Type 6 — `done` (2026-12-13, PR #3 / `85db5cb`)
  - Implemented in `crates/sudoku-solver/src/techniques/uniqueness.rs` (Hard, score 100, HoDoKu indices 3700 / 4000) with EN/JA/ZH translations.
- [x] **P1-02** Avoidable Rectangle Type 1 & Type 2 — `done` (2026-12-13, PR #3 / `85db5cb`)
  - Implemented in `crates/sudoku-solver/src/techniques/uniqueness.rs` using `Grid::is_given` (Hard, score 100, HoDoKu indices 4020 / 4030).
- [x] **P1-03** Sue de Coq — `done` (2026-12-13, PR #3 / `85db5cb`)
  - Implemented in `crates/sudoku-solver/src/techniques/misc.rs` under new `Miscellaneous` category (Unfair, score 250, HoDoKu index 5300).
- [x] **P1-04** ALS-XY-Chain — `done` (2026-12-13, PR #3 / `85db5cb`)
  - Implemented in `crates/sudoku-solver/src/techniques/als.rs` with bounded 4–6 ALS search (Unfair, score 340, HoDoKu index 5900).
- [x] **P1-05** Franken & Finned Franken Fish (X-Wing / Swordfish) — `done` (2026-12-23, [work log](../work-logs/2026-12-23-franken-fish.md))
  - **HoDoKu ref:** `solver/FishSolver.java` — Franken X-Wing (Unfair, 300, #6100), Franken Swordfish (Unfair, 350, #6200), Finned Franken X-Wing (Unfair, 390, #6700), Finned Franken Swordfish (Unfair, 410, #6800).
  - Implemented in `crates/sudoku-solver/src/techniques/fish.rs` (`find_franken`) with endo fins (`Role::EndoFin`) and cannibalistic eliminations; passes the 500-puzzle soundness run ([plan](../plans/2026-12-23-franken-fish.md), [benchmark](../benchmarks/2026-12-23-franken-fish.md)).
- [x] **P1-06** Grouped Nice Loop / Grouped AIC — `done` (2026-12-23, [work log](../work-logs/2026-12-23-grouped-nice-loop.md))
  - **HoDoKu ref:** `solver/TablingSolver.java`, `solver/GroupNode.java` (Unfair, 300, #5650).
  - Implemented in `crates/sudoku-solver/src/techniques/chains.rs` with group nodes (`Node` in `step.rs`), outlined on the board; passes the 500-puzzle soundness run ([plan](../plans/2026-12-23-grouped-nice-loop.md), [benchmark](../benchmarks/2026-12-23-grouped-nice-loop.md)).
  - ALS nodes in chains (off by default in HoDoKu when solving) are not included.
- [x] **P1-07** Split Forcing Chain vs. Forcing Net — `done` (2026-12-23, [work log](../work-logs/2026-12-23-forcing-nets.md))
  - **HoDoKu ref:** `solver/TablingSolver.java` — `FORCING_CHAIN` (Extreme, 500, #8500) vs. `FORCING_NET` (Extreme, 700, #8600), both by contradiction or verity.
  - Implemented in `crates/sudoku-solver/src/techniques/forcing.rs` with one table of consequences per assumption; every step carries the links that prove it, drawn as branching chains. Passes the 500-puzzle soundness run ([plan](../plans/2026-12-23-forcing-nets.md), [benchmark](../benchmarks/2026-12-23-forcing-nets.md)).
- [x] **P1-08** Single-Digit Pattern Sub-Variants (Dual 2-String Kite & Dual Empty Rectangle) — `done` (2026-12-23, [work log](../work-logs/2026-12-23-expert-techniques.md))
  - **HoDoKu ref:** `solver/SingleDigitPatternSolver.java` (`DUAL_TWO_STRING_KITE`, `DUAL_EMPTY_RECTANGLE`).
  - Implemented in `techniques/single_digit.rs`; off by default, as in HoDoKu (`allowDualsAndSiamese`).

---

## Phase 2 — Trainer & Power-User Solving Aids

- [x] **P2-01** Manual Coloring (Cells & Candidates) — `done` (2026-12-13, PR #3 / `85db5cb`)
  - 6 swatches (3 complementary pairs) via Color tool (`O`), integrated with undo and autosave.
- [x] **P2-02** Pairs / Bivalue (`XY`) Filter — `done` (2026-12-13, PR #3 / `85db5cb`)
  - Pairs filter (`B`) highlights every cell with exactly two notes.
- [x] **P2-03** Inverted (Red/Green) Candidate Filter — `done` (2026-12-23, [work log](../work-logs/2026-12-23-training.md))
  - **HoDoKu ref:** `MainFrame.redGreenToggleButton` — toggle highlighting cells where a filtered digit is *excluded* vs. *possible*.
  - *Settings › Gameplay* or `F`: the selected digit marks only itself, the possible cells (green) or the excluded cells (red).
- [x] **P2-04** Set All Singles & Solve to Next Technique — `done` (2026-12-13, PR #3 / `85db5cb`)
  - Implemented as `S` (Set All Singles) and `⇧S` (Solve to Next Technique), counted as hints and guarded by wrong-entry checks.
- [x] **P2-05** Learning & Practising Training Modes — `done` (2026-12-23, [work log](../work-logs/2026-12-23-training.md))
  - **HoDoKu ref:** `GameMode.LEARNING` / `GameMode.PRACTISING`, `ConfigTrainigPanel.java`, `BackgroundGeneratorThread.java`.
  - **Scope:** Select one or more target techniques, generate puzzles guaranteed to require them, and either start from givens (Practising) or auto-advance to the first target-technique step (Learning).
  - **Acceptance:** Background generation cancellable, UI integrated into game menu/settings, EN/JA/ZH strings added.
  - *Training* in the game menu (`ui/training.rs`, `generate_training` in `sudoku-generator`). The path uses a chosen technique and nothing of a harder level; other ways to solve the puzzle are not excluded.
- [x] **P2-06** Live Remaining Difficulty / Progress Meter — `done` (2026-12-23, [work log](../work-logs/2026-12-23-training.md))
  - **HoDoKu ref:** `ProgressChecker.java`, `MainFrame.progressLabel` — background recalculation showing remaining difficulty level & score percentage from current board state *(distinct from filled-cell % already shown in the pause menu)*.
  - Level, score and share of the whole score in the Stats tab; off by default because it gives wrong digits away.
- [x] **P2-07** Named Savepoints — `done` (2026-12-23, [work log](../work-logs/2026-12-23-training.md))
  - **HoDoKu ref:** `RestoreSavePointDialog.java`, `GuiState.java` — manual bookmarking (`Create` / `Restore Savepoint`) within a session to test hypotheses without losing progress.
  - `⌘D` and *Savepoints* in the game menu (`ui/savepoints.rs`), saved with the game. Names are made from time and progress; they cannot be typed.

---

## Phase 3 — Solver, Generator & Appearance Configurability

- [x] **P3-01** Puzzle History Browser — `done` (2026-12-14, PR #4 / `2669ae2`)
  - Up to 40 past games stored individually ([ADR-0001](../adr/0001-game-history-storage.md), [PR #4](../pull-requests/2026-12-14-ui-polish.md)) with board thumbnails, status, difficulty, progress, time, relative date, and resume support.
- [x] **P3-02** Solver Profile Editor UI — `done` (2026-12-23, [work log](../work-logs/2026-12-23-solver-profile.md))
  - **HoDoKu ref:** `ConfigSolverPanel.java`, `ConfigLevelFontPanel.java`.
  - **Scope:** Expose `SolverConfig` in Settings: toggle techniques on/off, toggle Uniqueness rules, reorder search priority, customize per-technique scores & difficulty score ceilings, persist to `settings.txt` (backward compatible).
  - Implemented as *Settings › Solver* (`ui/solver_settings.rs`) on top of `sudoku-solver/src/config.rs` ([ADR-0002](../adr/0002-solver-profile-format.md)). The profile also rates and generates puzzles.
- [x] **P3-03** Per-Technique Search Parameters — `done` (2026-12-23, [work log](../work-logs/2026-12-23-solver-profile.md))
  - **HoDoKu ref:** `ConfigStepPanel.java`, `ConfigFindAllStepsPanel.java` — max fish size/fins/endo-fins, max chain length, ALS overlap rules, separate "Find All Steps" filters.
  - Implemented as search limits (fins, endo fins, Kraken fish, chain length, ALS chain length and overlap) and a *List* check box per technique. The largest fish is chosen by switching techniques on or off.
- [x] **P3-04** Custom Generator Patterns & Extra Symmetries — `done` (2026-12-23, [work log](../work-logs/2026-12-23-training.md))
  - **HoDoKu ref:** `GeneratorPattern.java`, `GeneratorPatternPanel.java`, `ConfigGeneratorPanel.java`.
  - **Scope:** Extend `Symmetry` in `crates/sudoku-generator/src/lib.rs` (beyond `None` / `Rotational`: horizontal, vertical, diagonal, 4-way, 8-way) and add a 9×9 clue-layout pattern editor.
  - `crates/sudoku-generator/src/layout.rs` and *Settings › New puzzles* (`ui/puzzle_settings.rs`). One pattern, not several named ones.
- [x] **P3-05** Configuration File Import / Export (`.hcfg`) — `done` (2026-12-23, [work log](../work-logs/2026-12-23-solver-profile.md))
  - **HoDoKu ref:** `Options.java` (`*.hcfg`) — export/import full solver & UI presets.
  - Implemented in *Settings › General*: exports and imports its own text format, and reads the solver part of `.hcfg` files (`crates/sudoku-formats`). Writing `.hcfg` files is not included.
- [x] **P3-06** Theme Palette & Font Customization — `done` (2026-12-23, [work log](../work-logs/2026-12-23-board-display.md))
  - **HoDoKu ref:** `ConfigColorPanel.java`, `MyFontChooser.java` — user-configurable overrides for `theme.rs` colors and board fonts.
  - **Done (2026-12-17, [work log](../work-logs/2026-12-17-color-themes-and-window-effects.md)):** eight built-in colour themes and window effects (frosted glass, acrylic).
  - **Done (2026-12-22, [work log](../work-logs/2026-12-22-liquid-glass.md)):** liquid glass window effect, with liquid hover and motion.
  - **Done (2026-12-23):** colour overrides for seven parts of the board and any installed font, in *Settings › Board* (`ui/board_settings.rs`).

---

## Phase 4 — Expert / Extreme Techniques & Diagnostics

Disabled by default in HoDoKu (or optional diagnostic/display modes), useful for extreme
puzzles and power users.

- [x] **P4-01** Large Basic / Finned / Sashimi Fish (Size 5–7) — `done` (2026-12-23, [work log](../work-logs/2026-12-23-expert-techniques.md))
  - **HoDoKu ref:** `solver/FishSolver.java` — Squirmbag (5), Whale (6), Leviathan (7) (Unfair, score 470, off by default).
  - Implemented in `techniques/fish.rs`; off by default. Franken Jellyfish to Leviathan, plain and finned, were added with them.
- [x] **P4-02** Death Blossom — `done` (2026-12-23, [work log](../work-logs/2026-12-23-expert-techniques.md))
  - **HoDoKu ref:** `solver/AlsSolver.java` (Unfair, score 360, `allStepsEnabled` by default). Builds on `techniques/als.rs` and needs multi-ALS role visualization in `step.rs` / `board.rs`.
  - Implemented in `techniques/als.rs`, one colour per petal. Listed in the Steps tab, not used for solving, as in HoDoKu.
- [x] **P4-03** Mutant & Finned Mutant Fish — `done` (2026-12-23, [work log](../work-logs/2026-12-23-expert-techniques.md))
  - **HoDoKu ref:** `solver/FishSolver.java` (Extreme, score 450–470, off by default) — arbitrary mixes of rows, columns, and boxes in base and cover sets; requires careful search pruning.
  - Implemented in `techniques/fish.rs` (`for_each_fish`), sizes 2–7; off by default. The search is capped ([benchmark](../benchmarks/2026-12-23-expert-techniques.md)).
- [x] **P4-04** Kraken Fish (Type 1 & Type 2) — `done` (2026-12-23, [work log](../work-logs/2026-12-23-expert-techniques.md))
  - **HoDoKu ref:** `solver/FishSolver.java` + `solver/TablingSolver.java` (Extreme, score 500, off by default).
  - Implemented in `techniques/forcing.rs` (`kraken_fish`) with HoDoKu's default limits; off by default.
- [x] **P4-05** Templates (`TEMPLATE_SET` & `TEMPLATE_DEL`) — `done` (2026-12-23, [work log](../work-logs/2026-12-23-expert-techniques.md))
  - **HoDoKu ref:** `solver/TemplateSolver.java`, `templates.dat` (Extreme, score 10000, off by default) — 46,656 valid single-digit placement bitmasks.
  - Implemented in `techniques/templates.rs`; the templates that fit are built from the grid, so no data file is needed. Off by default.
- [x] **P4-06** Backdoor Search — `done` (2026-12-23, [work log](../work-logs/2026-12-23-files-and-cli.md))
  - **HoDoKu ref:** `BackdoorSearchDialog.java` — find minimal 1–3 cell/candidate backdoors that collapse the puzzle to singles-only.
  - Implemented in `crates/sudoku-solver/src/backdoor.rs`, in the Stats tab and as `sudoku-cli backdoors`. Sets that mix digits and eliminations are not searched for.
- [x] **P4-07** Active Cell Zoom Panel — `done` (2026-12-23, [work log](../work-logs/2026-12-23-board-display.md))
  - **HoDoKu ref:** `CellZoomPanel.java` — enlarged view of the focused cell with direct candidate, value, and color buttons.
  - *Cell* tab of the side panel (`ui/cell_tab.rs`).
- [x] **P4-08** ColorKu Display Mode — `done` (2026-12-23, [work log](../work-logs/2026-12-23-board-display.md))
  - **HoDoKu ref:** `ColorKuImage.java`, `ConfigColorkuPanel.java` — replace digits 1–9 with 9 distinct colored circles.
  - *Settings › Board › Shown as* (`board_style.rs`, `symbol` in `ui/components.rs`).

---

## Phase 5 — Ecosystem, Export & Batch Tooling

- [x] **P5-01** Extended Clipboard Export Modes — `done` (2026-12-23, [work log](../work-logs/2026-12-23-files-and-cli.md))
  - **HoDoKu ref:** `ClipboardMode.java` — Copy Givens, Placed Values, PM Grid (ASCII), PM Grid + Active Step, HoDoKu Library Format, and SimpleSudoku format.
  - Implemented in `crates/sudoku-formats/src/{text,library}.rs`; pasting reads all of them. In the app under *Share & export* in the game menu.
- [x] **P5-02** Rich Puzzle File Import / Export (`.hsol`, `.ss`) — `done` (2026-12-23, [work log](../work-logs/2026-12-23-files-and-cli.md))
  - **HoDoKu ref:** `MainFrame.java`, `SudokuUtil.java` — open/save HoDoKu `.hsol` files and SimpleSudoku `.ss` files.
  - Implemented in `crates/sudoku-formats/src/puzzle_file.rs` (`⌘O`, `⌘S`). Solution steps, tabs and savepoints of `.hsol` files are neither read nor written.
- [x] **P5-03** Export Board as PNG — `done` (2026-12-23, [work log](../work-logs/2026-12-23-print-and-export.md))
  - **HoDoKu ref:** `WriteAsPNGDialog.java` — render the board (with optional active step overlay) to PNG at configurable resolution.
  - *Print & pictures* in the game menu and `sudoku-cli picture` (`crates/sudoku-print`), 500 to 2000 pixels; any size with the command line tool.
- [x] **P5-04** Printing & Booklet Printing (PDF) — `done` (2026-12-23, [work log](../work-logs/2026-12-23-print-and-export.md))
  - **HoDoKu ref:** `PrintSolutionDialog.java`, `ExtendedPrintDialog.java` — cross-platform vector PDF export for single puzzles, solution paths, and multi-puzzle booklets.
  - PDF files of a puzzle, a solution path or a booklet (`crates/sudoku-print/src/document.rs`, `sudoku-cli print`); the system's viewer prints them.
- [x] **P5-05** Batch CLI & Research Tools (`sudoku-cli`) — `done` (2026-12-23, [work log](../work-logs/2026-12-23-files-and-cli.md))
  - **HoDoKu ref:** `Main.java` (`BatchSolveThread`, `SearchForTypeThread`, `sortPuzzleFile`), `RegressionTester.java`.
  - **Scope:** Expand `crates/sudoku-generator/examples/sudoku_cli.rs` (or add a dedicated `sudoku-cli` crate) for batch solving/timing/stats, continuous technique hunting, collection filtering, and regression runs.
  - Implemented as the crate `crates/sudoku-cli`, which replaces the example.

---

## Modernization — Desktop UX & Packaging (Beyond HoDoKu Baseline)

- [x] **M-01** Minimalist Mode with Digit & Note Pop-up — `done` (2026-12-14, PR #4 / `bb85cd3`)
  - Board-only mode (`M` / Settings) with left-click digit pop-up and right-click multi-cell note entry.
- [x] **M-02** Interface Animations & Reduce-Motion Option — `done` (2026-12-14, PR #4 / `95fe636`)
  - Gliding selection, bounce/shake digit feedback, unit/board completion ripples, animated panel/dialogs/toasts, and *Settings › Animations* toggle.
- [x] **M-03** Cross-Platform App Icon (macOS `.icns` + Runtime Dock Icon, Windows `.ico`) — `done` (2026-12-14, PR #5 / `2354495`, PR #6 / `aae30a8`)
  - Swiss Minimalist Porcelain vector master (`assets/app-icon.svg`), packaged macOS `.icns` & Windows `.ico` ([PR #5](../pull-requests/2026-12-14-app-icon.md)), plus AppKit `NSDockTile` runtime icon for unbundled macOS `cargo run` ([PR #6](../pull-requests/2026-12-14-macos-runtime-icon.md)).

---

## Design Notes (Intentional UX Differences from HoDoKu)
- **Modern Settings & Overlays:** Map HoDoKu's nested Swing `ConfigDialog` tabs cleanly onto the GPUI modal Settings (`ui/overlays.rs`) and collapsible side panel (`ui/panel.rs`) rather than 1:1 Swing clones.
- **Player Notes vs. Logical Grid:** Keeping player notes separate from the solver's logical candidates (with optional *Show all candidates*) improves on HoDoKu's single-layer candidate editing UX.
- **Cross-Platform Printing:** Generating clean vector PDFs is preferred over Java AWT `Printable` dialogs for macOS/Windows booklet printing.
