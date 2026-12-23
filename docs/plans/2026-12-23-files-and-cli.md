---
date: 2026-12-23
type: plan
status: in-progress
branch: feat-files-and-cli
scope: [sudoku-solver, sudoku-formats, sudoku-cli, sudoku-app]
related:
  - ../tasks/2026-12-12-hodoku-migration.md
---

# Plan: Puzzle files, clipboard formats, backdoors and a command line tool (P5-01, P5-02, P4-06, P5-05)

## 1. Context & Goal
Exchange puzzles with HoDoKu and SimpleSudoku, find the backdoors of a puzzle, and work on whole
puzzle collections from the command line.

## 2. Non-goals
- Solution steps, tabs and savepoints of `.hsol` files.
- HoDoKu's own command line syntax.

## 3. Approach & Alternatives
- **Text formats** (`sudoku-formats::text`): one reader for everything HoDoKu reads as text, and a
  writer per format.
- **`.hsol`:** a zip with the XML of a Java object. Reading takes values, givens and candidates
  from the object's properties. For writing, the XML creates the object and calls its
  `setSudoku` method with the library format, instead of writing out every internal field.
- **Backdoors** (`sudoku-solver::backdoor`): add one to three solution digits, or remove one to
  three wrong candidates, and see whether singles finish the puzzle. A small bit-mask solver for
  singles makes this fast enough to try every combination.
- **`sudoku-cli`:** a new crate replacing the example `sudoku_cli`, with `clap`, already in the
  dependency tree. Collections are processed on all cores.
- **App:** a *Share* page in the game menu, *Open file…* next to *Paste puzzle*, and the backdoor
  search in the Stats tab.

## 4. Implementation steps
1. Text formats and files, tested against HoDoKu. 2. Backdoor search. 3. Command line tool.
4. App, strings, records.

## 5. Risks & Compatibility
- Files are untrusted input: limit their size and never panic.
- Pasting must keep accepting everything it accepts now.

## 6. Verification plan
Round trips for each format, files read by HoDoKu and files written by it, workspace tests,
snapshots.
