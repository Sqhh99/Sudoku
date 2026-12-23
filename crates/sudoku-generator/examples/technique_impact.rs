//! Measures what a set of techniques changes: puzzle ratings, solving time and
//! the time to list every step of an unsolved puzzle, with the default solver
//! against the same solver without them.
//!
//! ```sh
//! cargo run --release -p sudoku-generator --example technique_impact -- FrankenXWing,FrankenSwordfish 2000
//! ```
//!
//! Uses random minimal puzzles (seeds `0..count`) on one thread, so that times
//! are comparable.

use rand::SeedableRng;
use rand::rngs::StdRng;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};
use sudoku_core::Grid;
use sudoku_generator::{Symmetry, minimal_puzzle};
use sudoku_solver::{Difficulty, Solver, SolverConfig, Technique};

/// Total and longest duration of repeated calls.
#[derive(Default)]
struct Timer {
    total: Duration,
    slowest: Duration,
}

impl Timer {
    fn run<T>(&mut self, f: impl FnOnce() -> T) -> T {
        let start = Instant::now();
        let result = f();
        let elapsed = start.elapsed();
        self.total += elapsed;
        self.slowest = self.slowest.max(elapsed);
        result
    }
}

impl std::fmt::Display for Timer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:.2?} (slowest {:.2?})", self.total, self.slowest)
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let names = args.next().expect("expected a comma-separated list of techniques");
    let count: u64 = args
        .next()
        .map_or(1000, |n| n.parse().expect("expected a puzzle count"));
    let subjects: Vec<Technique> = names
        .split(',')
        .map(|name| {
            *Technique::ALL
                .iter()
                .find(|t| format!("{t:?}") == name)
                .unwrap_or_else(|| panic!("unknown technique {name}"))
        })
        .collect();
    // The subjects may be off by default, so add them to one side.
    let default = SolverConfig::default().techniques();
    let select = |keep: &dyn Fn(&Technique) -> bool| {
        Solver::new(SolverConfig::only(
            Technique::ALL.iter().copied().filter(|t| keep(t)).collect(),
        ))
    };
    let with = select(&|t| default.contains(t) || subjects.contains(t));
    let without = select(&|t| default.contains(t) && !subjects.contains(t));

    let [mut solve_with, mut solve_without, mut list_with, mut list_without]: [Timer; 4] = Default::default();
    let mut ratings: BTreeMap<(Difficulty, Difficulty), usize> = BTreeMap::new();
    let mut uses: BTreeMap<Technique, usize> = BTreeMap::new();
    let mut changed = 0;
    for seed in 0..count {
        let (puzzle, _) = minimal_puzzle(Symmetry::None, &mut StdRng::seed_from_u64(seed));
        let grid = Grid::from_values(&puzzle);
        let before = solve_without.run(|| without.solve(&grid));
        let after = solve_with.run(|| with.solve(&grid));
        list_without.run(|| without.all_steps(&grid));
        list_with.run(|| with.all_steps(&grid));
        *ratings.entry((before.difficulty, after.difficulty)).or_default() += 1;
        let used = after.steps.iter().filter(|s| subjects.contains(&s.technique));
        let mut any = false;
        for step in used {
            *uses.entry(step.technique).or_default() += 1;
            any = true;
        }
        changed += usize::from(any);
    }

    println!("{count} puzzles, {changed} use the techniques");
    println!("solve:     {solve_without} without, {solve_with} with");
    println!("all steps: {list_without} without, {list_with} with");
    for (technique, n) in uses {
        println!("  {:32} {n} steps", technique.name());
    }
    println!("rating without -> with:");
    for ((before, after), n) in ratings {
        println!("  {before:8} -> {after:8} {n}");
    }
}
