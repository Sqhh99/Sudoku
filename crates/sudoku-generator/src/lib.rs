//! Random puzzle generation.
//!
//! Every generated puzzle has a unique solution. Puzzles are rated with the
//! logical [`Solver`] and only accepted when they match the requested
//! [`Difficulty`].
//!
//! * Easy and Medium puzzles are carved out of a full grid clue by clue,
//!   keeping each removal only while the puzzle stays unique and no harder
//!   than the target.
//! * Harder puzzles start as random minimal puzzles, which are rated once and
//!   discarded when they miss the target.

use rand::Rng;
use rand::seq::SliceRandom;
use std::sync::atomic::{AtomicBool, Ordering};
use sudoku_core::{Grid, brute_force};
use sudoku_solver::{Difficulty, SolveResult, Solver, SolverConfig};

/// Clue layout of generated puzzles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Symmetry {
    None,
    /// Clue pattern looks the same after a half turn (the classic layout).
    #[default]
    Rotational,
}

#[derive(Clone, Debug)]
pub struct GeneratorOptions {
    pub difficulty: Difficulty,
    pub symmetry: Symmetry,
    /// Upper bound on candidate puzzles tried before giving up.
    pub max_attempts: usize,
    /// The profile that rates the puzzles.
    pub solver: SolverConfig,
}

impl GeneratorOptions {
    pub fn new(difficulty: Difficulty) -> Self {
        Self {
            difficulty,
            symmetry: Symmetry::Rotational,
            max_attempts: 5_000,
            solver: SolverConfig::default(),
        }
    }
}

/// A generated puzzle together with its logical solution path.
#[derive(Clone, Debug)]
pub struct Generated {
    pub puzzle: Grid,
    pub solution: [u8; 81],
    pub rating: SolveResult,
}

/// A random complete, valid grid.
pub fn full_grid(rng: &mut impl Rng) -> [u8; 81] {
    let mut shuffle = |digits: &mut [u8]| digits.shuffle(rng);
    brute_force::solve_with_order(&[0; 81], &mut shuffle).unwrap_or([0; 81])
}

/// Cells removed together under the given symmetry.
fn orbit(cell: u8, symmetry: Symmetry) -> Vec<u8> {
    match symmetry {
        Symmetry::None => vec![cell],
        Symmetry::Rotational if cell == 80 - cell => vec![cell],
        Symmetry::Rotational => vec![cell, 80 - cell],
    }
}

/// Removes clues from `solution` in random order. A removal is kept when the
/// puzzle remains unique and `accept` approves the result.
fn carve(
    solution: &[u8; 81],
    symmetry: Symmetry,
    rng: &mut impl Rng,
    accept: &mut dyn FnMut(&[u8; 81]) -> bool,
) -> [u8; 81] {
    let mut values = *solution;
    let mut order: Vec<u8> = (0..81).collect();
    order.shuffle(rng);
    for cell in order {
        if values[cell as usize] == 0 {
            continue;
        }
        let cells = orbit(cell, symmetry);
        let saved: Vec<u8> = cells.iter().map(|&c| values[c as usize]).collect();
        for &c in &cells {
            values[c as usize] = 0;
        }
        if !brute_force::count_solutions(&values).is_unique() || !accept(&values) {
            for (&c, &v) in cells.iter().zip(&saved) {
                values[c as usize] = v;
            }
        }
    }
    values
}

/// A random puzzle with a unique solution from which no clue (orbit) can be
/// removed.
pub fn minimal_puzzle(symmetry: Symmetry, rng: &mut impl Rng) -> ([u8; 81], [u8; 81]) {
    let solution = full_grid(rng);
    let puzzle = carve(&solution, symmetry, rng, &mut |_| true);
    (puzzle, solution)
}

/// Generates a puzzle of the requested difficulty. Returns `None` when
/// `cancel` is set or `max_attempts` is exhausted.
pub fn generate(options: &GeneratorOptions, rng: &mut impl Rng, cancel: &AtomicBool) -> Option<Generated> {
    let solver = Solver::new(options.solver.clone());
    let target = options.difficulty;
    for _ in 0..options.max_attempts {
        if cancel.load(Ordering::Relaxed) {
            return None;
        }
        let (puzzle, solution) = if target <= Difficulty::Medium {
            let solution = full_grid(rng);
            let mut accept = |values: &[u8; 81]| {
                solver
                    .solve_with_limit(&Grid::from_values(values), Some(target))
                    .is_some_and(|r| r.solved)
            };
            (carve(&solution, options.symmetry, rng, &mut accept), solution)
        } else {
            minimal_puzzle(options.symmetry, rng)
        };
        let grid = Grid::from_values(&puzzle);
        let Some(rating) = solver.solve_with_limit(&grid, Some(target)) else {
            continue;
        };
        if rating.solved && rating.difficulty == target {
            return Some(Generated {
                puzzle: grid,
                solution,
                rating,
            });
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand::rngs::StdRng;
    use sudoku_solver::Technique;

    #[test]
    fn full_grid_is_valid() {
        let mut rng = StdRng::seed_from_u64(7);
        let g = full_grid(&mut rng);
        let grid = Grid::from_values(&g);
        assert!(grid.is_solved());
    }

    #[test]
    fn minimal_puzzles_are_unique_and_symmetric() {
        let mut rng = StdRng::seed_from_u64(11);
        let (puzzle, solution) = minimal_puzzle(Symmetry::Rotational, &mut rng);
        assert_eq!(
            brute_force::count_solutions(&puzzle),
            brute_force::Solutions::Unique(solution)
        );
        for c in 0..81 {
            assert_eq!(puzzle[c] == 0, puzzle[80 - c] == 0);
        }
    }

    /// Invariants every generated puzzle must meet.
    fn check_generated(g: &Generated, level: Difficulty, symmetry: Symmetry) {
        // Unique, and the reported solution is that solution.
        assert_eq!(
            brute_force::count_solutions(g.puzzle.values()),
            brute_force::Solutions::Unique(g.solution)
        );
        // Givens are valid, consistent with the solution, and marked as givens.
        assert!(g.puzzle.first_conflict().is_none());
        for c in 0..81u8 {
            let v = g.puzzle.value(c);
            assert_eq!(v != 0, g.puzzle.is_given(c));
            assert!(v == 0 || v == g.solution[c as usize]);
        }
        assert!(Grid::from_values(&g.solution).is_solved());
        if symmetry == Symmetry::Rotational {
            for c in 0..81u8 {
                assert_eq!(g.puzzle.value(c) == 0, g.puzzle.value(80 - c) == 0);
            }
        }
        // The rating is solved, at the requested level, and reproducible.
        assert!(g.rating.solved);
        assert_eq!(g.rating.difficulty, level);
        assert!(g.rating.score <= level.max_score());
        assert_eq!(g.rating.grid.values(), &g.solution);
        let again = Solver::default().solve(&g.puzzle);
        assert_eq!((again.difficulty, again.score), (g.rating.difficulty, g.rating.score));
    }

    #[test]
    fn generates_requested_levels() {
        let mut rng = StdRng::seed_from_u64(3);
        let cancel = AtomicBool::new(false);
        for level in [Difficulty::Easy, Difficulty::Medium, Difficulty::Hard] {
            let options = GeneratorOptions::new(level);
            let g = generate(&options, &mut rng, &cancel).expect("puzzle");
            check_generated(&g, level, options.symmetry);
        }
    }

    #[test]
    fn generates_without_symmetry() {
        let mut rng = StdRng::seed_from_u64(5);
        let options = GeneratorOptions {
            symmetry: Symmetry::None,
            ..GeneratorOptions::new(Difficulty::Easy)
        };
        let g = generate(&options, &mut rng, &AtomicBool::new(false)).expect("puzzle");
        check_generated(&g, Difficulty::Easy, Symmetry::None);
    }

    #[test]
    fn same_seed_same_puzzle() {
        let make = |seed| {
            let mut rng = StdRng::seed_from_u64(seed);
            generate(
                &GeneratorOptions::new(Difficulty::Easy),
                &mut rng,
                &AtomicBool::new(false),
            )
            .expect("puzzle")
            .puzzle
            .to_puzzle_string()
        };
        assert_eq!(make(9), make(9));
        assert_ne!(make(9), make(10));
    }

    /// The level is the one of the profile, not the default one.
    #[test]
    fn rates_with_the_given_profile() {
        let mut solver = SolverConfig::singles_only();
        solver.rule_mut(Technique::HiddenSingle).unwrap().difficulty = Difficulty::Hard;
        let options = GeneratorOptions {
            solver: solver.clone(),
            ..GeneratorOptions::new(Difficulty::Hard)
        };
        let g = generate(&options, &mut StdRng::seed_from_u64(2), &AtomicBool::new(false)).expect("puzzle");
        assert!(
            g.rating
                .steps
                .iter()
                .all(|s| solver.techniques().contains(&s.technique))
        );
        assert_eq!(g.rating.difficulty, Difficulty::Hard);
        assert!(Solver::default().solve(&g.puzzle).difficulty < Difficulty::Hard);
    }

    #[test]
    fn cancel_and_attempt_limit_stop_generation() {
        let mut rng = StdRng::seed_from_u64(1);
        let cancelled = AtomicBool::new(true);
        assert!(generate(&GeneratorOptions::new(Difficulty::Easy), &mut rng, &cancelled).is_none());
        let none = GeneratorOptions {
            max_attempts: 0,
            ..GeneratorOptions::new(Difficulty::Easy)
        };
        assert!(generate(&none, &mut rng, &AtomicBool::new(false)).is_none());
    }

    /// No clue of a minimal puzzle can be removed without losing uniqueness.
    #[test]
    fn minimal_puzzles_are_minimal() {
        let mut rng = StdRng::seed_from_u64(21);
        let (puzzle, _) = minimal_puzzle(Symmetry::None, &mut rng);
        for c in (0..81).filter(|&c| puzzle[c] != 0) {
            let mut fewer = puzzle;
            fewer[c] = 0;
            assert!(
                !brute_force::count_solutions(&fewer).is_unique(),
                "clue at {c} is redundant"
            );
        }
    }
}
