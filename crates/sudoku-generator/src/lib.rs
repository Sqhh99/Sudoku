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
use sudoku_solver::{Difficulty, SolveResult, Solver};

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
}

impl GeneratorOptions {
    pub fn new(difficulty: Difficulty) -> Self {
        Self {
            difficulty,
            symmetry: Symmetry::Rotational,
            max_attempts: 5_000,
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
    let solver = Solver::default();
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

    #[test]
    fn generates_requested_levels() {
        let mut rng = StdRng::seed_from_u64(3);
        let cancel = AtomicBool::new(false);
        for level in [Difficulty::Easy, Difficulty::Medium, Difficulty::Hard] {
            let g = generate(&GeneratorOptions::new(level), &mut rng, &cancel).expect("puzzle");
            assert_eq!(g.rating.difficulty, level);
            assert!(brute_force::count_solutions(g.puzzle.values()).is_unique());
        }
    }
}
