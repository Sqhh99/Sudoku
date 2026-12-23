---
date: 2026-12-23
type: benchmark
status: recorded
branch: feat-forcing-nets
scope: [sudoku-solver]
related:
  - ../plans/2026-12-23-forcing-nets.md
  - ../work-logs/2026-12-23-forcing-nets.md
---

# Benchmark: Forcing chains and nets — cost, use and soundness

- **Date:** 2026-12-23
- **Commit:** the commit that adds this file, compared with `feat-grouped-chains`
- **Environment:** macOS (Darwin 27.3.0), Apple M6, rustc 1.100.1, `--release`

## 1. Goal & Methodology
Compare the new forcing chains and nets with the single technique they replace.

```sh
cargo run --release -p sudoku-generator --example technique_impact -- ForcingChain,ForcingNet 1000
VALIDITY_PUZZLES=500 cargo test --release -p sudoku-generator --test solver_validity -- --nocapture
```

Use was counted with a temporary program that solved 3,000 random minimal puzzles (seeds 0–2999)
and six very hard ones before and after the change. One thread, one run each.

## 2. Results
| Metric | Before | After |
| --- | ---: | ---: |
| Solve 3,000 puzzles | 2.62 s | 2.84 s |
| Slowest solve | 47 ms | 71 ms |
| List all steps, 1,000 puzzles | 11.66 s | 10.54 s |
| Forcing steps used (3,000 puzzles) | 35 in 21 puzzles | 63 chains in 21 puzzles, 1 net |
| Puzzles per level | — | unchanged |

Six very hard puzzles (score, forcing steps, uses of Brute Force):

| Puzzle | Before | After |
| --- | --- | --- |
| `8..........36......7..9.2...` | 38,022, 30, 2 | 42,652, 8 chains + 19 nets, 2 |
| `.......39.....1..5..3.5.8...` | 34,322, 21, 2 | 41,524, 5 chains + 6 nets, 3 |
| `1.......2.9.4...5...6...7...` | 23,026, 22, 1 | 36,012, 13 chains + 17 nets, 1 |
| `4.....8.5.3..........7......` | 586, 0, 0 | 586, 0, 0 |
| `..............3.85..1.2......` | 496, 0, 0 | 496, 0, 0 |
| `.....6....59.....82....8....` | 205,476, 2, 20 | 206,076, 1 chain + 2 nets, 20 |

**Soundness (500 puzzles):** every step agreed with the solution, including 1,244,220 forcing
chains and 347,048 forcing nets.

## 3. Analysis & Takeaways
- Finding the causes and the shortest proof costs about as much as the old search.
- More, smaller steps are used than before, because the shortest proof comes first and each step
  has one result.
- Among random puzzles, nets are very rare (1 of 3,000); they matter for the hardest ones.
- Leaving out pairs, as HoDoKu does, hardly weakens the nets.
