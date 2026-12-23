//! Randomized soundness check of every solving technique.
//!
//! For many random puzzles, every step any technique reports at every stage
//! of the solution must agree with the brute-force solution: placements must
//! match it and eliminations must never remove a solution digit.

use rand::SeedableRng;
use rand::rngs::StdRng;
use std::collections::BTreeMap;
use sudoku_core::Grid;
use sudoku_generator::{Symmetry, minimal_puzzle};
use sudoku_solver::{Limit, Solver, SolverConfig, Step, Technique};

fn check_step(step: &Step, solution: &[u8; 81], grid: &Grid) {
    for p in &step.placements {
        assert_eq!(
            solution[p.cell as usize],
            p.digit,
            "wrong placement by {step}\n{}",
            grid.to_pencilmark_string()
        );
    }
    for e in &step.eliminations {
        assert_ne!(
            solution[e.cell as usize],
            e.digit,
            "eliminated the solution by {step}\n{}",
            grid.to_pencilmark_string()
        );
        assert!(
            grid.has_candidate(e.cell, e.digit),
            "eliminates a missing candidate: {step}"
        );
    }
}

/// The techniques that are off by default are slow, so they only see one state
/// in this many.
const EXPERT_INTERVAL: u64 = 4;

/// And one state in this many is searched without the usual limits.
const WIDE_INTERVAL: u64 = 16;

/// The techniques whose search has limits, with all limits at their highest.
fn widest() -> SolverConfig {
    let mut config = SolverConfig::only(vec![
        Technique::XChain,
        Technique::XyChain,
        Technique::NiceLoop,
        Technique::GroupedNiceLoop,
        Technique::AlsXz,
        Technique::AlsXyWing,
        Technique::AlsXyChain,
        Technique::DeathBlossom,
        Technique::FinnedFrankenSwordfish,
        Technique::FinnedMutantSwordfish,
        Technique::KrakenFish1,
        Technique::KrakenFish2,
    ]);
    for limit in Limit::ALL {
        limit.set(&mut config.limits, u8::MAX);
    }
    config.limits.als_overlap = true;
    config
}

/// Checks every step on the way through each seed's puzzle; returns how many
/// steps each technique reported.
fn check_seeds(seeds: impl Iterator<Item = u64>) -> BTreeMap<Technique, usize> {
    let solver = Solver::default();
    let everything = Solver::new(SolverConfig::default().listing_all());
    let widest = Solver::new(widest());
    let mut usage = BTreeMap::new();
    for seed in seeds {
        let mut rng = StdRng::seed_from_u64(seed);
        let symmetry = if seed % 2 == 0 {
            Symmetry::Rotational
        } else {
            Symmetry::None
        };
        let (puzzle, solution) = minimal_puzzle(symmetry, &mut rng);
        let mut grid = Grid::from_values(&puzzle);
        for state in seed.. {
            if grid.unsolved_count() == 0 {
                break;
            }
            let lister = if state % WIDE_INTERVAL == 1 {
                &widest
            } else if state % EXPERT_INTERVAL == 0 {
                &everything
            } else {
                &solver
            };
            for step in lister.all_steps(&grid) {
                check_step(&step, &solution, &grid);
                *usage.entry(step.technique).or_default() += 1;
            }
            let step = solver.next_step(&grid).expect("solver always finds a step");
            check_step(&step, &solution, &grid);
            step.apply(&mut grid);
        }
        assert_eq!(grid.values(), &solution, "seed {seed}");
    }
    usage
}

#[test]
fn every_step_agrees_with_the_solution() {
    let count: u64 = std::env::var("VALIDITY_PUZZLES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(40);
    // Seeds are independent, so spread them over half of the cores.
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get().div_ceil(2) as u64);
    let mut usage: BTreeMap<Technique, usize> = BTreeMap::new();
    std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|t| scope.spawn(move || check_seeds((t..count).step_by(threads as usize))))
            .collect();
        for worker in workers {
            for (technique, n) in worker.join().expect("a step was unsound (see above)") {
                *usage.entry(technique).or_default() += n;
            }
        }
    });
    eprintln!("technique coverage:");
    for (t, n) in &usage {
        eprintln!("  {:32} {n}", t.name());
    }
}

#[test]
fn famous_puzzles_are_solved_and_rated() {
    let solver = Solver::default();
    let cases = [
        "53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79",
        "8..........36......7..9.2...5...7.......457.....1...3...1....68..85...1..9....4..",
        ".......39.....1..5..3.5.8....8.9...6.7...2...1..4.......9.8..5..2....6..4..7.....",
        "1.......2.9.4...5...6...7...5.9.3.......7.......85..4.7.....6...3...9.8...2.....1",
        "4.....8.5.3..........7......2.....6.....8.4......1.......6.3.7.5..2.....1.4......",
    ];
    for text in cases {
        let grid = Grid::parse(text).unwrap();
        let solution = *sudoku_core::brute_force::count_solutions(grid.values())
            .solution()
            .unwrap();
        let result = solver.solve(&grid);
        assert!(result.solved, "not solved: {text}");
        let mut g = grid.clone();
        for step in &result.steps {
            check_step(step, &solution, &g);
            step.apply(&mut g);
        }
        eprintln!(
            "{text}: {} ({} steps, score {})",
            result.difficulty,
            result.steps.len(),
            result.score
        );
    }
}
