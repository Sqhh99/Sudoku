---
date: 2026-12-23
type: pull-request
status: ready
branch: feat-expert-techniques
scope: [sudoku-solver, sudoku-generator, sudoku-app]
related:
  - ../plans/2026-12-23-expert-techniques.md
  - ../work-logs/2026-12-23-expert-techniques.md
  - ../benchmarks/2026-12-23-expert-techniques.md
---

# PR: feat(solver): add HoDoKu's expert techniques, off by default

- **Date:** 2026-12-23
- **Branch:** `feat-expert-techniques` → `main` (base: `fc30069`)
- **Related records:** [plan](../plans/2026-12-23-expert-techniques.md), [work log](../work-logs/2026-12-23-expert-techniques.md), [benchmark](../benchmarks/2026-12-23-expert-techniques.md)

## Related
Completes `P1-08` and `P4-01` to `P4-05` in the [HoDoKu task list](../tasks/2026-12-12-hodoku-migration.md).

## What changed
- **36 new techniques, off by default as in HoDoKu:** Dual 2-String Kite, Dual Empty Rectangle, basic/finned/sashimi fish of size 5–7, Franken fish of size 4–7, mutant fish of size 2–7, Kraken Fish types 1 and 2, Death Blossom, Template Set and Template Delete.
- **Death Blossom appears in the Steps tab**, but is not used for solving, as in HoDoKu.
- **`SolverConfig` has two lists:** techniques for solving and rating, and techniques to list.
- **Tests:** 87 fixtures; Franken and mutant fish of size 2 and 3 are compared with their definition; the soundness test also covers techniques that are off.

## Type of change
- [ ] Bug fix
- [x] New feature
- [ ] Performance or refactoring (no behavior change intended)
- [ ] Docs, CI, or build only

## Risks & Compatibility
- Ratings, solving and generation do not change: the default list is the same as before.
- There is no switch for these techniques in the app yet; that is `P3-02`.
- Finned mutant fish of size 4–7 take 20–30 ms per state on average and up to 166 ms. Their search is capped and may then miss some fish.
- No change to settings or saved games.

## How it was tested
- [x] `cargo test --workspace` — pass
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass
- [x] `cargo fmt --all --check` — pass
- [x] `VALIDITY_PUZZLES=500` `solver_validity` (release) — pass; every new technique occurred. Run again with 200 after the last change to Kraken fish
- [x] Offscreen snapshot of a Death Blossom on the board
- [x] Comparison with a copy of HoDoKu built from source: the catalogue matches; 962 of 1,000 puzzles get the same level; Franken fish of size 2–4 and mutant fish of size 2–3 find exactly the same eliminations; Kraken fish find everything HoDoKu finds, and a little more. Fish of size 5–7 and the duals were not compared

## Checklist
- [x] Verified scope boundaries and open items are documented
- [x] New user-facing strings (including technique names/explanations) are added to all three locales: `crates/sudoku-app/src/i18n/{en,ja,zh}.rs` (Japanese and Chinese not checked by a native speaker)
- [x] Solver/core changes pass `VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity` (run with 500)
- [x] UI changes are verified visually (interactive run or `--features snapshot` before/after screenshots)
- [ ] Changes to `settings.txt` or saved game / history formats preserve backward compatibility (or document the migration explicitly) — N/A, no format changes
- [x] Matching task list in `docs/tasks/` and `README.md` are updated
- [x] AI disclosure: Yes — the code, tests, translations and records were written with AI assistance and verified with the checks above.
