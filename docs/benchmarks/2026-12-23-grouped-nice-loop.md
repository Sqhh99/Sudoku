---
date: 2026-12-23
type: benchmark
status: recorded
branch: feat-grouped-chains
scope: [sudoku-solver]
related:
  - ../plans/2026-12-23-grouped-nice-loop.md
  - ../work-logs/2026-12-23-grouped-nice-loop.md
---

# Benchmark: Grouped Nice Loop / AIC — cost, use and soundness

- **Date:** 2026-12-23
- **Commit:** the commit that adds this file, on base `1ae7692`
- **Environment:** macOS (Darwin 27.3.0), Apple M6, rustc 1.100.1, `--release`

## 1. Goal & Methodology
What the technique costs and changes, comparing the default solver with the same solver without it:

```sh
cargo run --release -p sudoku-generator --example technique_impact -- GroupedNiceLoop 1000
VALIDITY_PUZZLES=500 cargo test --release -p sudoku-generator --test solver_validity -- --nocapture
```

1,000 random minimal puzzles without symmetry, one thread, one run. "List all steps" is one
`Solver::all_steps` call on each unsolved puzzle.

The search shared by all chain techniques also changed (repeated nodes are avoided while
searching). Its effect was measured with a temporary program that listed all steps of one
technique at every state on the solution paths of 40 puzzles.

## 2. Results
| Metric | Without | With |
| --- | ---: | ---: |
| Solve, 1,000 puzzles | 0.97 s | 0.92 s |
| Slowest solve | 26.8 ms | 26.7 ms |
| List all steps, 1,000 puzzles | 11.45 s | 11.66 s |
| List all steps, slowest | 38.7 ms | 39.9 ms |

- **Use:** 31 of 1,000 puzzles, 69 steps.
- **Ratings:** no puzzle changed level.
- **Soundness (500 puzzles):** every step agreed with the solution, including 570,382 grouped
  chains.

Effect of the search change:

| Technique | Distinct eliminations before | After | Time before | After |
| --- | ---: | ---: | ---: | ---: |
| X-Chain | 5,397 | 5,399 | 68 ms | 48 ms |
| XY-Chain | 12,684 | 12,761 | 83 ms | 88 ms |
| Nice Loop / AIC | 35,466 | 36,388 | 302 ms | 323 ms |
| Grouped Nice Loop / AIC | 32,258 | 34,837 | 487 ms | 529 ms |

## 3. Analysis & Takeaways
- The cost is small: about 2 % more for listing all steps. The solve times differ by less than
  single runs can resolve.
- The technique is used far more often than Franken fish (3 % of puzzles against 0.2 %), but it
  replaces other Unfair or harder steps without changing a level.
