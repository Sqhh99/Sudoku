//! Finds fixtures for `crates/sudoku-solver/tests/techniques.rs`.
//!
//! Ignored by default. Walks the logical solution of random minimal puzzles
//! and, for every technique (or those named in `MINE`, comma-separated),
//! prints the shortest grid state on which it reports a step, together with
//! a "breaker": one previously eliminated candidate whose return makes that
//! step disappear (the negative case). One fixture is kept per technique and
//! variant: unit kind, and for fish whether it has endo fins or cannibalistic
//! eliminations.
//!
//! ```sh
//! MINE=NakedPair,XWing MINE_PUZZLES=300 \
//!   cargo test --release -p sudoku-generator --test fixture_miner -- --ignored --nocapture
//! ```
//!
//! Output lines are `fixture(...)` calls ready to paste into the table.

use rand::SeedableRng;
use rand::rngs::StdRng;
use std::collections::BTreeMap;
use sudoku_core::{Grid, UnitKind, cell_name};
use sudoku_generator::{Symmetry, minimal_puzzle};
use sudoku_solver::{Role, Solver, SolverConfig, Step, Technique};

struct Found {
    grid: String,
    ops: String,
    effect: String,
    breaker: Option<String>,
    seed: u64,
    /// Size of the state measured from the original puzzle.
    weight: usize,
}

impl Found {
    /// Fixtures with a breaker win, then states closer to the start of the
    /// solve (realistic, candidate-rich patterns over nearly solved grids).
    fn cost(&self) -> (bool, usize) {
        (self.breaker.is_none(), self.weight)
    }
}

fn steps_of(technique: Technique, grid: &Grid) -> Vec<Step> {
    let solver = Solver::new(SolverConfig {
        techniques: vec![technique],
    });
    if technique == Technique::BruteForce {
        solver.next_step(grid).into_iter().collect()
    } else {
        solver.all_steps(grid)
    }
}

/// The state as a values string plus operations. Placements stay separate
/// from the givens only where the technique cares (avoidable rectangles).
fn encode(grid: &Grid, keep_placements: bool) -> (String, String) {
    let mut base = Grid::empty();
    let mut ops = Vec::new();
    for cell in 0..81u8 {
        let v = grid.value(cell);
        if v != 0 && (grid.is_given(cell) || !keep_placements) {
            base.set_given(cell, v);
        }
    }
    let values = base.to_values_string();
    for cell in 0..81u8 {
        let v = grid.value(cell);
        if v != 0 && keep_placements && !grid.is_given(cell) {
            base.set_value(cell, v);
            ops.push(format!("{}={v}", cell_name(cell)));
        }
    }
    for cell in 0..81u8 {
        if grid.value(cell) != 0 {
            continue;
        }
        let missing: String = base
            .candidates(cell)
            .iter()
            .filter(|&d| !grid.has_candidate(cell, d))
            .map(|d| (b'0' + d) as char)
            .collect();
        if !missing.is_empty() {
            ops.push(format!("{}-{missing}", cell_name(cell)));
        }
    }
    (values, ops.join(" "))
}

/// A candidate that was eliminated earlier and whose return hides `effect`.
fn breaker(technique: Technique, grid: &Grid, effect: &str) -> Option<String> {
    for cell in 0..81u8 {
        if grid.value(cell) != 0 {
            continue;
        }
        for d in grid.allowed_digits(cell).iter() {
            if grid.has_candidate(cell, d) {
                continue;
            }
            let mut g = grid.clone();
            g.add_candidate(cell, d);
            if !steps_of(technique, &g).iter().any(|s| s.effect() == effect) {
                return Some(format!("{}+{d}", cell_name(cell)));
            }
        }
    }
    None
}

/// What makes a step worth its own fixture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Variant {
    unit: Option<UnitKind>,
    endo_fins: bool,
    /// Eliminates a candidate of the pattern itself.
    cannibalistic: bool,
}

fn variant(step: &Step) -> Variant {
    Variant {
        unit: step.base_units.first().map(|u| u.kind),
        endo_fins: step.highlights.iter().any(|(_, r)| *r == Role::EndoFin),
        cannibalistic: step.highlights.iter().any(|(c, _)| step.eliminations.contains(c)),
    }
}

#[test]
#[ignore = "fixture generator, run on demand"]
fn mine_fixtures() {
    let wanted: Vec<Technique> = match std::env::var("MINE") {
        Ok(list) => list
            .split(',')
            .map(|name| {
                *Technique::ALL
                    .iter()
                    .find(|t| format!("{t:?}") == name.trim())
                    .unwrap_or_else(|| panic!("unknown technique {name}"))
            })
            .collect(),
        Err(_) => Technique::ALL
            .iter()
            .copied()
            .filter(|t| !matches!(t, Technique::ForcingChain | Technique::ForcingNet))
            .collect(),
    };
    let puzzles: u64 = std::env::var("MINE_PUZZLES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(100);
    let solver = Solver::default();
    let mut best: BTreeMap<(Technique, Variant), Found> = BTreeMap::new();
    for seed in 0..puzzles {
        let mut rng = StdRng::seed_from_u64(seed);
        let (puzzle, _) = minimal_puzzle(Symmetry::None, &mut rng);
        let mut grid = Grid::from_values(&puzzle);
        while grid.unsolved_count() > 0 {
            for &t in &wanted {
                let keep = matches!(t, Technique::AvoidableRectangle1 | Technique::AvoidableRectangle2);
                let (values, ops) = encode(&grid, keep);
                // Every placement since the start counts like an operation.
                let weight = ops.len() + 7 * (81 - grid.unsolved_count() - puzzle.iter().filter(|&&v| v != 0).count());
                let mut by_variant: BTreeMap<Variant, Step> = BTreeMap::new();
                for step in steps_of(t, &grid) {
                    by_variant.entry(variant(&step)).or_insert(step);
                }
                for (variant, step) in by_variant {
                    let key = (t, variant);
                    if best.get(&key).is_some_and(|b| b.cost() <= (false, weight)) {
                        continue;
                    }
                    let effect = step.effect();
                    let found = Found {
                        breaker: breaker(t, &grid, &effect),
                        grid: values.clone(),
                        ops: ops.clone(),
                        effect,
                        seed,
                        weight,
                    };
                    if best.get(&key).is_none_or(|b| found.cost() < b.cost()) {
                        best.insert(key, found);
                    }
                }
            }
            let Some(step) = solver.next_step(&grid) else { break };
            step.apply(&mut grid);
        }
    }
    for t in &wanted {
        if !best.keys().any(|(bt, _)| bt == t) {
            println!("// {t:?}: not found in {puzzles} puzzles");
        }
    }
    for ((t, variant), f) in &best {
        let breaker = f
            .breaker
            .as_ref()
            .map_or("None".to_string(), |b| format!("Some(\"{b}\")"));
        println!("// {t:?} ({variant:?}), seed {}", f.seed);
        println!(
            "fixture({t:?}, \"{}\", \"{}\", \"{}\", {breaker}),",
            f.grid, f.ops, f.effect
        );
    }
}
