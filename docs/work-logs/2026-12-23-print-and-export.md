---
date: 2026-12-23
type: work-log
status: done
branch: feat-print-export
scope: [sudoku-print, sudoku-cli, sudoku-app]
related:
  - ../plans/2026-12-23-print-and-export.md
  - ../pull-requests/2026-12-23-print-and-export.md
  - ../tasks/2026-12-12-hodoku-migration.md
---

# Work log: Pictures, printing and booklets (P5-03, P5-04)

- **Date:** 2026-12-23
- **Branch:** `feat-print-export`
- **Commits:** see the commit that adds this file
- **Related:** [PR record](../pull-requests/2026-12-23-print-and-export.md), [plan](../plans/2026-12-23-print-and-export.md), [task list](../tasks/2026-12-12-hodoku-migration.md)

## 1. Request
> I have merged all the PRs. Please go ahead and complete the remaining tasks—you can submit the
> changes in multiple batches if a single submission would be too large. From now on, there's no
> need to check with me again after finishing each part.

This is the sixth and last batch.

## 2. Plan
As in the [plan](../plans/2026-12-23-print-and-export.md).

## 3. Files changed
| File | Change & Rationale |
| --- | --- |
| `crates/sudoku-print` | New crate: boards and pages as SVG (`board.rs`, `drawing.rs`, `document.rs`), PNG and PDF (`output.rs`) |
| `crates/sudoku-cli/src/print.rs`, `main.rs`, `tests/cli.rs` | Commands `picture` and `print` |
| `crates/sudoku-app/src/ui/print.rs` | New: *Print & pictures* page, and generating a booklet in the background |
| `crates/sudoku-app/src/ui/{app,mod,overlays,training}.rs`, `assets.rs`, `snapshot.rs`, `i18n/*` | Wiring, icon, snapshot commands, strings |

## 4. Verification
- [x] `cargo test --workspace` — pass
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass
- [x] `cargo fmt --all --check` — pass
- [x] PDF files opened with macOS's PDFKit and looked at: booklets with four puzzles per page and
  folded with two, solution paths in English and Japanese, one with chain arrows
- [x] PNG files written by the app: dark theme with colours and a hint, and colours instead of digits
- [x] Offscreen snapshots of the page in English and Japanese

Not verified: the system's save dialog, that the PDF opens in the viewer afterwards (scripted runs
do not open it), a real print and fold, PDF viewers other than PDFKit, and Japanese and Chinese texts
by a native speaker.

## 5. Decisions
- Outlines are written relative to their first point. The same digit is then the same text
  everywhere and compresses well: 120 kB instead of 336 kB for a booklet of nine puzzles.
- Pictures have the colours of the board on screen, documents those for paper.
- The app opens a finished PDF in the system's viewer, which prints it.
- The number of puzzles is set with buttons, since the app has no text field.

## 6. Open items
- Text in the PDF files cannot be selected or searched.
- The choices of the page are not remembered after the app closes.
