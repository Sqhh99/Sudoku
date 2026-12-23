---
date: 2026-12-23
type: benchmark
status: recorded
branch: feat-expert-techniques
scope: [sudoku-solver]
related:
  - ../plans/2026-12-23-expert-techniques.md
  - ../work-logs/2026-12-23-expert-techniques.md
---

# Benchmark: Expert techniques — cost and soundness

- **Date:** 2026-12-23
- **Commit:** the commit that adds this file
- **Environment:** macOS (Darwin 27.3.0), Apple M6, rustc 1.100.1, `--release`

## 1. Goal & Methodology
Time to list every step of one technique, over the 290 states of five default solves (seeds 0–4).
One thread, one run.

```sh
cargo run --release -p sudoku-generator --example technique_cost -- 5
VALIDITY_PUZZLES=500 cargo test --release -p sudoku-generator --test solver_validity -- --nocapture
```

## 2. Results
Techniques that took more than 2 ms at worst, with ALS-XY-Chain (on by default) to compare:

| Technique | Steps | Mean (ms) | Max (ms) |
| --- | ---: | ---: | ---: |
| ALS-XY-Chain | 6,667 | 4.4 | 23 |
| Finned Franken Swordfish (on by default) | 3,005 | 1.3 | 5 |
| Finned Franken Jellyfish | 3,147 | 3.9 | 14 |
| Finned Franken Squirmbag | 2,698 | 6.7 | 29 |
| Finned Franken Whale | 1,875 | 6.9 | 42 |
| Finned Franken Leviathan | 782 | 4.3 | 36 |
| Mutant Jellyfish | 2,245 | 0.7 | 3 |
| Mutant Squirmbag | 1,801 | 1.1 | 7 |
| Mutant Whale | 1,292 | 1.0 | 8 |
| Mutant Leviathan | 602 | 0.4 | 6 |
| Finned Mutant Swordfish | 4,167 | 4.5 | 18 |
| Finned Mutant Jellyfish | 4,516 | 19.7 | 60 |
| Finned Mutant Squirmbag | 3,985 | 29.1 | 90 |
| Finned Mutant Whale | 3,441 | 29.7 | 126 |
| Finned Mutant Leviathan | 2,710 | 22.9 | 166 |
| Kraken Fish Type 1 | 6,992 | 2.3 | 13 |
| Kraken Fish Type 2 | 9,833 | 4.1 | 23 |

**Soundness (500 puzzles):** every step agreed with the solution. The techniques that are off were
checked in one state of four; the rarest were Dual 2-String Kite (24), Leviathan (37) and Sashimi
Leviathan (42). The chains of Kraken fish were completed afterwards; 200 puzzles passed then.

## 3. Analysis & Takeaways
- Only finned mutant fish of size 4 and more are slow; everything else is cheaper than or close to
  ALS-XY-Chain.
- Kraken Type 2 took 123 ms on average until results found before were skipped early.
