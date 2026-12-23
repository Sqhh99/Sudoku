---
date: 2026-12-23
type: plan
status: in-progress
branch: feat-print-export
scope: [sudoku-print, sudoku-cli, sudoku-app]
related:
  - ../tasks/2026-12-12-hodoku-migration.md
---

# Plan: Pictures, printing and booklets (P5-03, P5-04)

## 1. Context & Goal
Save the board as a picture, and make PDF files of the puzzle, its solution and booklets of new
puzzles. The player prints them with any PDF viewer.

## 2. Non-goals
- Printing directly: every system's viewer does that, with its own dialog.
- Text in the PDF that can be selected or searched.

## 3. Approach & Alternatives
- **New crate `sudoku-print`:** draws boards and pages as SVG, without GPUI, so that the command
  line tool can use it and tests can look at the output.
- **PNG:** `resvg`, which GPUI already brings along.
- **PDF:** the parsed SVG is written with `pdf-writer`; text becomes outlines. Rejected:
  `krilla-svg` and `svg2pdf` need other versions of the SVG libraries, which would then be in the
  app twice.
- **Fonts:** those of the system, found by `resvg`, which also covers Japanese and Chinese.
- **Booklets:** puzzles per level and for the trained techniques, one to six per page, solutions
  at the end, and pages arranged on sheets to fold.

## 4. Implementation steps
1. Drawing, PNG and PDF. 2. Booklet and solution documents. 3. Command line. 4. App. 5. Records.

## 5. Risks & Compatibility
Two new direct dependencies. No format or setting changes.

## 6. Verification
Unit tests for page order and layout; PDF files converted to pictures with the system's tools.
