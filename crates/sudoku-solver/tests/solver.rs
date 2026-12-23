//! End-to-end tests of [`Solver`], [`SolverConfig`] and [`SolveResult`].

use sudoku_core::Grid;
use sudoku_solver::{Difficulty, SolveResult, Solver, SolverConfig, Technique};

/// Solved by singles alone.
const EASY: &str = "53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79";
/// Needs more than singles.
const HARD: &str = "8..........36......7..9.2...5...7.......457.....1...3...1....68..85...1..9....4..";

fn grid(text: &str) -> Grid {
    Grid::parse(text).unwrap()
}

/// At every state of a solve, the solver's step comes from the first
/// technique in search order that has any step at all.
#[test]
fn next_step_prefers_the_earliest_technique() {
    let solver = Solver::default();
    let mut g = grid(HARD);
    let mut states = 0;
    while let Some(step) = solver.next_step(&g) {
        let first = solver
            .config()
            .techniques()
            .iter()
            .copied()
            .find(|&t| t == step.technique || !Solver::new(SolverConfig::only(vec![t])).all_steps(&g).is_empty())
            .unwrap();
        assert_eq!(step.technique, first, "state {states}: {step}");
        step.apply(&mut g);
        states += 1;
    }
    assert!(g.is_solved());
    assert!(states > 0);
}

#[test]
fn configs_select_techniques() {
    let default = SolverConfig::default();
    let enabled = |t: &Technique| t.enabled_by_default();
    assert!(default.techniques().iter().all(enabled));
    assert_eq!(
        default.techniques().len(),
        Technique::ALL.iter().filter(|t| enabled(t)).count()
    );
    let extra: Vec<_> = default.listed().into_iter().filter(|t| !enabled(t)).collect();
    assert_eq!(extra, [Technique::DeathBlossom]);
    assert_eq!(
        SolverConfig::up_to(Difficulty::Extreme).techniques(),
        default.techniques()
    );
    let easy = SolverConfig::up_to(Difficulty::Easy).techniques();
    assert!(!easy.is_empty());
    assert!(easy.iter().all(|t| t.difficulty() == Difficulty::Easy));
    // Order follows the global search order.
    let positions: Vec<usize> = easy
        .iter()
        .map(|t| Technique::ALL.iter().position(|x| x == t).unwrap())
        .collect();
    assert!(positions.windows(2).all(|w| w[0] < w[1]));
    assert_eq!(
        SolverConfig::singles_only().techniques(),
        vec![Technique::FullHouse, Technique::NakedSingle, Technique::HiddenSingle]
    );
}

fn check_result(result: &SolveResult) {
    let total: usize = result.technique_counts().iter().map(|(_, n)| n).sum();
    assert_eq!(total, result.steps.len());
    let score: u32 = result.steps.iter().map(|s| s.technique.score()).sum();
    assert_eq!(result.score, score);
    // Counts follow the search order and list each technique once.
    let order: Vec<usize> = result
        .technique_counts()
        .iter()
        .map(|(t, _)| Technique::ALL.iter().position(|x| x == t).unwrap())
        .collect();
    assert!(order.windows(2).all(|w| w[0] < w[1]));
    // The hardest step has the highest (difficulty, score).
    if let Some(hardest) = result.hardest() {
        let key = |t: Technique| (t.difficulty(), t.score());
        assert!(result.steps.iter().all(|s| key(s.technique) <= key(hardest.technique)));
        assert!(result.difficulty >= hardest.technique.difficulty());
    }
    if result.solved {
        assert!(result.grid.is_solved());
        assert!(result.score <= result.difficulty.max_score() || result.difficulty == Difficulty::Extreme);
    } else {
        assert_eq!(result.difficulty, Difficulty::Extreme);
    }
}

#[test]
fn easy_puzzle_is_rated_easy() {
    let result = Solver::default().solve(&grid(EASY));
    check_result(&result);
    assert!(result.solved);
    assert_eq!(result.difficulty, Difficulty::Easy);
    assert!(
        result
            .steps
            .iter()
            .all(|s| s.technique.difficulty() == Difficulty::Easy)
    );
    // Singles are enough.
    assert!(Solver::new(SolverConfig::singles_only()).solve(&grid(EASY)).solved);
}

#[test]
fn hard_puzzle_needs_more_than_singles() {
    let full = Solver::default().solve(&grid(HARD));
    check_result(&full);
    assert!(full.solved);
    assert!(full.difficulty > Difficulty::Easy);

    let singles = Solver::new(SolverConfig::singles_only()).solve(&grid(HARD));
    check_result(&singles);
    assert!(!singles.solved, "singles alone should get stuck");
    assert_eq!(singles.difficulty, Difficulty::Extreme);
}

#[test]
fn solve_with_limit_rejects_harder_puzzles() {
    let solver = Solver::default();
    let rating = solver.solve(&grid(HARD)).difficulty;
    assert!(solver.solve_with_limit(&grid(HARD), Some(Difficulty::Easy)).is_none());
    let limited = solver.solve_with_limit(&grid(HARD), Some(rating)).unwrap();
    assert_eq!(limited.difficulty, rating);
    assert!(solver.solve_with_limit(&grid(EASY), Some(Difficulty::Easy)).is_some());
}

#[test]
fn solved_grid_needs_no_steps() {
    let solution = Solver::default().solve(&grid(EASY)).grid;
    assert!(solution.is_solved());
    let solver = Solver::default();
    assert!(solver.next_step(&solution).is_none());
    assert!(solver.all_steps(&solution).is_empty());
    let result = solver.solve(&solution);
    check_result(&result);
    assert!(result.solved);
    assert!(result.steps.is_empty());
    assert_eq!(result.score, 0);
    assert_eq!(result.difficulty, Difficulty::Easy);
}

/// A grid without conflicts but without a solution (r1c9 has no candidate)
/// ends unsolved instead of looping, and is rated Extreme.
#[test]
fn unsolvable_grid_terminates() {
    let text = format!("12345678.{}9{}", ".".repeat(8), ".".repeat(63));
    let g = grid(&text);
    assert!(g.candidates(8).is_empty());
    let result = Solver::default().solve(&g);
    check_result(&result);
    assert!(!result.solved);
    assert_eq!(result.difficulty, Difficulty::Extreme);
}
