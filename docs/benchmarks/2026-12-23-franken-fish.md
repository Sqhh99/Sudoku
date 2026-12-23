---
date: 2026-12-23
type: benchmark
status: recorded
branch: Sqhh99/feat-hodoku-migration
scope: [sudoku-solver, sudoku-generator]
related:
  - ../plans/2026-12-23-franken-fish.md
  - ../work-logs/2026-12-23-franken-fish.md
---

# Benchmark: Franken fish — cost, use and soundness

- **Date:** 2026-12-23
- **Commit:** the commit that adds this file, measured on base `42bcb38` (`Sqhh99/feat-hodoku-migration`)
- **Environment:** macOS (Darwin 27.3.0), Apple M6, rustc 1.100.1, `--release`

## 1. Goal & Methodology
What the four Franken techniques cost and change, comparing the default solver with the same
solver without them:

```sh
cargo run --release -p sudoku-generator --example technique_impact -- \
  FrankenXWing,FrankenSwordfish,FinnedFrankenXWing,FinnedFrankenSwordfish 2500
VALIDITY_PUZZLES=500 cargo test --release -p sudoku-generator --test solver_validity -- --nocapture
```

2,500 random minimal puzzles without symmetry (seeds 0–2499), one thread, one run. "List all
steps" is one `Solver::all_steps` call on each unsolved puzzle, as the Steps tab does.

## 2. Results
| Metric | Without | With | Delta |
| --- | ---: | ---: | ---: |
| Solve, 2,500 puzzles | 2.24 s | 2.24 s | none measurable |
| Slowest solve | 29.9 ms | 44.7 ms | +14.8 ms |
| List all steps, mean | 6.5 ms | 11.3 ms | +4.8 ms |
| List all steps, slowest | 37.5 ms | 45.6 ms | +8.1 ms |

- **Use:** 5 of 2,500 puzzles, each with one Finned Franken Swordfish.
- **Ratings:** no puzzle changed level.
- **Soundness (500 puzzles):** every step agreed with the solution, including 141,188 Franken
  X-Wing, 150,816 Franken Swordfish, 226,176 Finned Franken X-Wing and 285,369 Finned Franken
  Swordfish steps.

The soundness test now spreads its seeds over half of the cores: the default 40 puzzles took
21.8 s before the change and 6.7 s after it, with the Franken techniques included.

## 3. Analysis & Takeaways
- The cost is acceptable: solving is unaffected, and step lists are built in the background.
- The patterns are common, but in HoDoKu's search order the chain and ALS techniques come first
  and nearly always find something. The gain is mostly the steps shown in the Steps tab, not
  ratings. Generated puzzles were not measured separately.
