---
date: 2026-12-23
type: plan
status: done
branch: feat-solver-profile
scope: [sudoku-solver, sudoku-formats, sudoku-generator, sudoku-app]
related:
  - ../tasks/2026-12-12-hodoku-migration.md
  - ../adr/0002-solver-profile-format.md
  - ../work-logs/2026-12-23-solver-profile.md
---

# Plan: Solver profile, search limits and settings files (P3-02, P3-03, P3-05)

## 1. Context & Goal
Let the player choose which techniques solve, hint and rate, in which order, at which level and
score, and how far the searches go. Settings can be exported and imported, HoDoKu's `.hcfg`
included.

## 2. Non-goals
- Writing `.hcfg` files, and reading HoDoKu's colours or its progress options.
- Several named profiles.

## 3. Approach & Alternatives
- **Solver:** `SolverConfig` becomes the whole profile: ordered rules, level ceilings and limits.
  The solver reads levels and scores from it instead of from `Technique`.
- **Persistence:** `solver.*` lines in `settings.txt`, only for what differs from the defaults
  (ADR 0002).
- **HoDoKu files:** a new crate `sudoku-formats`, so that the command line tools (`P5-05`) can use
  it without the app. It reads the XML of Java's `XMLEncoder` with `roxmltree`, already in the
  dependency tree through GPUI.
- **App:** a Solver page in the settings dialog. Changing the profile drops every rating, analysis
  and pre-generated puzzle; new ones are computed once the changes pause.

## 4. Implementation steps
1. Profile, limits and text format in `sudoku-solver`.
2. `sudoku-formats` with the `.hcfg` reader, tested with a file written by HoDoKu.
3. Generator option; report a generator that gives up.
4. Settings, Solver page, import and export, strings in three locales.

## 5. Risks & Compatibility
- The default profile must rate as before.
- Old `settings.txt` files load unchanged; older versions ignore the new lines.
- With few techniques enabled some puzzles cannot be solved or generated. The app must say so.

## 6. Verification plan
Workspace tests, clippy, `cargo fmt --check`, `VALIDITY_PUZZLES=500`, snapshots of the page in
three languages.
