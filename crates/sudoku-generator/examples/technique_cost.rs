//! Time each technique takes to list all of its steps, over the states that
//! default solves of random puzzles go through.
//!
//! ```sh
//! cargo run --release -p sudoku-generator --example technique_cost -- [puzzles] [technique name...]
//! ```

use rand::SeedableRng;
use rand::rngs::StdRng;
use std::time::{Duration, Instant};
use sudoku_core::Grid;
use sudoku_generator::{Symmetry, minimal_puzzle};
use sudoku_solver::{Solver, SolverConfig, Technique};

fn main() {
    let mut args = std::env::args().skip(1);
    let puzzles: u64 = args.next().and_then(|a| a.parse().ok()).unwrap_or(5);
    let names: Vec<String> = args.collect();
    let solver = Solver::default();
    let mut states = Vec::new();
    for seed in 0..puzzles {
        let (puzzle, _) = minimal_puzzle(Symmetry::None, &mut StdRng::seed_from_u64(seed));
        let mut grid = Grid::from_values(&puzzle);
        while let Some(step) = solver.next_step(&grid) {
            states.push(grid.clone());
            step.apply(&mut grid);
        }
    }
    println!("{} states", states.len());
    println!("{:26} {:>7} {:>10} {:>10}", "technique", "steps", "mean ms", "max ms");
    for &technique in Technique::ALL {
        if technique == Technique::BruteForce || !(names.is_empty() || names.iter().any(|n| n == technique.name())) {
            continue;
        }
        let single = Solver::new(SolverConfig::only(vec![technique]));
        let (mut steps, mut total, mut max) = (0, Duration::ZERO, Duration::ZERO);
        for grid in &states {
            let start = Instant::now();
            steps += single.all_steps(grid).len();
            let time = start.elapsed();
            total += time;
            max = max.max(time);
        }
        let ms = |d: Duration| d.as_secs_f64() * 1000.0;
        let mean = ms(total) / states.len() as f64;
        println!("{:26} {steps:7} {mean:10.3} {:10.3}", technique.name(), ms(max));
    }
}
