---
date: 2026-12-23
type: pull-request
status: ready
branch: Sqhh99/feat-hodoku-migration
scope: [sudoku-solver, sudoku-generator, sudoku-app]
related:
  - ../plans/2026-12-23-franken-fish.md
  - ../work-logs/2026-12-23-franken-fish.md
  - ../benchmarks/2026-12-23-franken-fish.md
---

# PR: feat(solver): add Franken and finned Franken fish

- **Date:** 2026-12-23
- **Branch:** `Sqhh99/feat-hodoku-migration` → `main` (base: `20b42f0`)
- **Related records:** [plan](../plans/2026-12-23-franken-fish.md), [work log](../work-logs/2026-12-23-franken-fish.md), [benchmark](../benchmarks/2026-12-23-franken-fish.md)

## Related
Completes `P1-05` in the [HoDoKu task list](../tasks/2026-12-12-hodoku-migration.md): four techniques HoDoKu enables by default that the solver lacked.

## What changed
- **New techniques:** Franken X-Wing (300), Franken Swordfish (350) and their finned forms (390, 410), all Unfair. They are fish whose sets may be boxes as well as lines. Scores, levels and search position follow HoDoKu.
- **Board:** endo fins (candidates in two base sets) are purple; other fins stay blue. The notation lists them as `ef(...)`.
- **Difference from HoDoKu:** its finless search skips base sets with more candidates than the fish has sets, which misses valid fish that use boxes. This one finds them.
- **Tests:** the soundness test spreads its seeds over half of the cores, with the same checks (default run 22 s → 7 s). The fixture miner separates endo-fin and cannibalistic cases.
- **Tooling:** the `technique_impact` example measures the time, use and rating changes of chosen techniques.

## Type of change
- [ ] Bug fix
- [x] New feature
- [ ] Performance or refactoring (no behavior change intended)
- [ ] Docs, CI, or build only

## Risks & Compatibility
- **Small effect on ratings:** 5 of 2,500 random puzzles used one of the techniques and none changed level, because chains and ALS come first in HoDoKu's order. The gain is mostly in the Steps tab.
- Listing every step takes about 5 ms longer per puzzle (6.5 → 11.3 ms on average); total solving time is unchanged.
- Franken Jellyfish is left out: HoDoKu disables it by default, which needs `P3-02` first.
- No change to settings or saved games.

## How it was tested
- [x] `cargo test --workspace` — pass
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — pass (also `-p sudoku-app --features snapshot --all-targets`)
- [x] `cargo fmt --all --check` — pass
- [x] `VALIDITY_PUZZLES=500` `solver_validity` (release) — pass
- [x] The finder matches a brute-force reading of the definition on the test grids, and finds HoDoKu's own Franken Swordfish example
- [x] Offscreen snapshots of fish with endo fins and cannibalistic eliminations on the board, dark and light
- [ ] New names in the side panel — not seen on screen. The longest Japanese name probably ends in an ellipsis there.

## Checklist
- [x] Verified scope boundaries and open items are documented
- [x] New user-facing strings (including technique names/explanations) are added to all three locales: `crates/sudoku-app/src/i18n/{en,ja,zh}.rs` (Japanese and Chinese not checked by a native speaker)
- [x] Solver/core changes pass `VALIDITY_PUZZLES=200 cargo test --release -p sudoku-generator --test solver_validity` (run with 500)
- [x] UI changes are verified visually (interactive run or `--features snapshot` before/after screenshots) — board only, see above
- [ ] Changes to `settings.txt` or saved game / history formats preserve backward compatibility (or document the migration explicitly) — N/A, no format changes
- [x] Matching task list in `docs/tasks/` and `README.md` are updated
- [x] AI disclosure: Yes — the code, tests, translations and records were written with AI assistance and verified with the checks above.
