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

mod layout;

pub use layout::{MIN_GIVENS, Symmetry, is_possible_pattern};

use rand::Rng;
use rand::seq::SliceRandom;
use std::sync::atomic::{AtomicBool, Ordering};
use sudoku_core::{CellSet, Grid, brute_force};
use sudoku_solver::{Difficulty, Rule, SolveResult, Solver, SolverConfig, Technique};

/// Attempts with a clue pattern are cheap, but most do not lead to a unique
/// puzzle.
const ATTEMPTS_PER_PATTERN: usize = 2_000;

#[derive(Clone, Debug)]
pub struct GeneratorOptions {
    pub difficulty: Difficulty,
    pub symmetry: Symmetry,
    /// Put the givens into exactly these cells instead of following
    /// `symmetry`.
    pub pattern: Option<CellSet>,
    /// Upper bound on candidate puzzles tried before giving up.
    pub max_attempts: usize,
    /// The profile that rates the puzzles.
    pub solver: SolverConfig,
}

impl GeneratorOptions {
    pub fn new(difficulty: Difficulty) -> Self {
        Self {
            difficulty,
            symmetry: Symmetry::default(),
            pattern: None,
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
        let cells: Vec<u8> = symmetry.orbit(cell).iter().collect();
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

/// A random puzzle with a unique solution and givens in exactly the cells of
/// `pattern`. Returns `None` after too many attempts or if `cancel` is set.
fn patterned_puzzle(
    pattern: CellSet,
    attempts: usize,
    rng: &mut impl Rng,
    cancel: &AtomicBool,
) -> Option<([u8; 81], [u8; 81])> {
    for _ in 0..attempts {
        if cancel.load(Ordering::Relaxed) {
            return None;
        }
        let solution = full_grid(rng);
        let puzzle = std::array::from_fn(|c| if pattern.contains(c as u8) { solution[c] } else { 0 });
        if brute_force::count_solutions(&puzzle).is_unique() {
            return Some((puzzle, solution));
        }
    }
    None
}

/// Generates a puzzle of the requested difficulty. Returns `None` when
/// `cancel` is set or `max_attempts` is exhausted.
pub fn generate(options: &GeneratorOptions, rng: &mut impl Rng, cancel: &AtomicBool) -> Option<Generated> {
    if options.pattern.is_some_and(|p| !is_possible_pattern(p)) {
        return None;
    }
    let solver = Solver::new(options.solver.clone());
    let target = options.difficulty;
    for _ in 0..options.max_attempts {
        if cancel.load(Ordering::Relaxed) {
            return None;
        }
        let (puzzle, solution) = if let Some(pattern) = options.pattern {
            match patterned_puzzle(pattern, ATTEMPTS_PER_PATTERN, rng, cancel) {
                Some(found) => found,
                None => continue,
            }
        } else if target <= Difficulty::Medium {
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

/// The profile for training `techniques`: they are used to solve, whatever
/// `solver` says, and come before all others of their level. Otherwise those
/// would leave little room for the rarer ones.
pub fn training_profile(solver: &SolverConfig, techniques: &[Technique]) -> SolverConfig {
    let mut profile = solver.clone();
    let (chosen, mut others): (Vec<Rule>, Vec<Rule>) = profile
        .rules
        .iter()
        .partition(|rule| techniques.contains(&rule.technique));
    for rule in chosen.into_iter().rev() {
        let place = others.iter().position(|r| r.difficulty >= rule.difficulty);
        others.insert(
            place.unwrap_or(others.len()),
            Rule {
                solve: true,
                list: true,
                ..rule
            },
        );
    }
    profile.rules = others;
    profile
}

/// Generates a puzzle whose solution uses one of `techniques`, but nothing
/// of a harder level and no guessing. The level in `options` is ignored.
pub fn generate_training(
    options: &GeneratorOptions,
    techniques: &[Technique],
    rng: &mut impl Rng,
    cancel: &AtomicBool,
) -> Option<Generated> {
    let profile = training_profile(&options.solver, techniques);
    let hardest = techniques.iter().map(|&t| profile.difficulty(t)).max()?;
    let solver = Solver::new(profile);
    for _ in 0..options.max_attempts {
        if cancel.load(Ordering::Relaxed) {
            return None;
        }
        let (puzzle, solution) = match options.pattern.filter(|p| is_possible_pattern(*p)) {
            Some(pattern) => match patterned_puzzle(pattern, ATTEMPTS_PER_PATTERN, rng, cancel) {
                Some(found) => found,
                None => continue,
            },
            None => minimal_puzzle(options.symmetry, rng),
        };
        let grid = Grid::from_values(&puzzle);
        let Some(rating) = solver.solve_with_limit(&grid, Some(hardest)) else {
            continue;
        };
        let uses = |technique| rating.steps.iter().any(|s| s.technique == technique);
        if rating.solved && techniques.iter().any(|&t| uses(t)) && !uses(Technique::BruteForce) {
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
    fn layouts_are_followed() {
        let mut rng = StdRng::seed_from_u64(21);
        for symmetry in Symmetry::ALL {
            let (puzzle, _) = minimal_puzzle(symmetry, &mut rng);
            let given = |c: u8| puzzle[c as usize] != 0;
            for c in 0..81 {
                assert!(symmetry.orbit(c).iter().all(|o| given(o) == given(c)), "{symmetry:?}");
            }
        }
    }

    #[test]
    fn patterns_are_followed() {
        let mut rng = StdRng::seed_from_u64(4);
        // A checkerboard with a few cells less.
        let pattern: CellSet = (0..81).filter(|c| c % 2 == 0 && c % 7 != 0).collect();
        let options = GeneratorOptions {
            pattern: Some(pattern),
            ..GeneratorOptions::new(Difficulty::Easy)
        };
        let g = generate(&options, &mut rng, &AtomicBool::new(false)).expect("puzzle");
        assert_eq!(g.puzzle.givens(), pattern);
        check_generated(&g, Difficulty::Easy, Symmetry::None);
        // Refused without a search.
        let impossible = GeneratorOptions {
            pattern: Some((0..30).collect()),
            max_attempts: usize::MAX,
            ..options
        };
        assert!(generate(&impossible, &mut rng, &AtomicBool::new(false)).is_none());
    }

    #[test]
    fn trained_techniques_come_first_in_their_level() {
        let trained = [Technique::Swordfish, Technique::WWing, Technique::DeathBlossom];
        let profile = training_profile(&SolverConfig::default(), &trained);
        assert_eq!(profile.rules.len(), SolverConfig::default().rules.len());
        let place = |t| profile.rules.iter().position(|r| r.technique == t).unwrap();
        // Their own order stays.
        assert_eq!(place(Technique::Swordfish) + 1, place(Technique::WWing));
        for t in trained {
            assert!(profile.rule(t).solve);
            let earlier = &profile.rules[..place(t)];
            let easier = |r: &&Rule| r.difficulty < profile.difficulty(t) || trained.contains(&r.technique);
            assert_eq!(earlier.iter().filter(easier).count(), earlier.len());
        }
    }

    #[test]
    fn training_puzzles_use_the_technique() {
        let mut rng = StdRng::seed_from_u64(8);
        let options = GeneratorOptions {
            max_attempts: 20_000,
            ..GeneratorOptions::new(Difficulty::Easy)
        };
        // The second one is off by default.
        for technique in [Technique::XWing, Technique::DualTwoStringKite] {
            let g = generate_training(&options, &[technique], &mut rng, &AtomicBool::new(false)).expect("puzzle");
            let path: Vec<Technique> = g.rating.steps.iter().map(|s| s.technique).collect();
            assert!(path.contains(&technique) && !path.contains(&Technique::BruteForce));
            let level = SolverConfig::default().difficulty(technique);
            assert!(g.rating.solved && g.rating.difficulty <= level);
        }
        assert!(generate_training(&options, &[], &mut rng, &AtomicBool::new(false)).is_none());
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
