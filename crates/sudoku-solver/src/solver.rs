//! The solver: finds the next step, solves and rates whole puzzles.

use crate::step::{Collector, Step};
use crate::technique::{Difficulty, Technique};
use crate::techniques;
use sudoku_core::Grid;

/// Which techniques the solver may use.
#[derive(Clone, Debug)]
pub struct SolverConfig {
    /// Techniques for solving and rating, in search order.
    pub techniques: Vec<Technique>,
    /// Techniques that [`Solver::all_steps`] lists, in this order.
    pub listed: Vec<Technique>,
}

impl Default for SolverConfig {
    fn default() -> Self {
        let enabled = |t: &Technique| t.enabled_by_default();
        Self {
            techniques: Technique::ALL.iter().copied().filter(enabled).collect(),
            // HoDoKu lists Death Blossoms, but does not solve with them.
            listed: Technique::ALL
                .iter()
                .copied()
                .filter(|t| enabled(t) || *t == Technique::DeathBlossom)
                .collect(),
        }
    }
}

impl SolverConfig {
    /// The given techniques, both for solving and for listing.
    pub fn only(techniques: Vec<Technique>) -> Self {
        Self {
            listed: techniques.clone(),
            techniques,
        }
    }

    /// Only the default techniques up to (and including) `difficulty`, plus nothing
    /// else: used when a puzzle must be solvable by simpler means.
    pub fn up_to(difficulty: Difficulty) -> Self {
        let mut techniques = Self::default().techniques;
        techniques.retain(|t| t.difficulty() <= difficulty);
        Self::only(techniques)
    }

    pub fn singles_only() -> Self {
        Self::only(vec![
            Technique::FullHouse,
            Technique::NakedSingle,
            Technique::HiddenSingle,
        ])
    }
}

/// The outcome of solving a puzzle with logic.
#[derive(Clone, Debug)]
pub struct SolveResult {
    pub steps: Vec<Step>,
    pub score: u32,
    pub difficulty: Difficulty,
    /// Whether the grid was completely solved.
    pub solved: bool,
    /// The grid after the last step.
    pub grid: Grid,
}

impl SolveResult {
    /// How often each technique was used, in first-use order.
    pub fn technique_counts(&self) -> Vec<(Technique, usize)> {
        let mut out: Vec<(Technique, usize)> = Vec::new();
        for s in &self.steps {
            match out.iter_mut().find(|(t, _)| *t == s.technique) {
                Some((_, n)) => *n += 1,
                None => out.push((s.technique, 1)),
            }
        }
        out.sort_by_key(|(t, _)| Technique::ALL.iter().position(|x| x == t));
        out
    }

    /// The step that defines the rating: the hardest technique used.
    pub fn hardest(&self) -> Option<&Step> {
        self.steps
            .iter()
            .max_by_key(|s| (s.technique.difficulty(), s.technique.score()))
    }
}

/// Logical solver driven by a [`SolverConfig`].
#[derive(Clone, Debug, Default)]
pub struct Solver {
    config: SolverConfig,
}

impl Solver {
    pub fn new(config: SolverConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> &SolverConfig {
        &self.config
    }

    /// The simplest step available, if any.
    pub fn next_step(&self, grid: &Grid) -> Option<Step> {
        if grid.unsolved_count() == 0 {
            return None;
        }
        self.config.techniques.iter().find_map(|&t| find_first(t, grid))
    }

    /// Every step available for each listed technique.
    pub fn all_steps(&self, grid: &Grid) -> Vec<Step> {
        let mut steps = Vec::new();
        for &t in &self.config.listed {
            if t == Technique::BruteForce {
                continue;
            }
            let mut out = Collector::all();
            let _ = techniques::find(t, grid, &mut out);
            steps.extend(out.into_steps());
        }
        steps
    }

    /// Solves `grid` step by step and rates the result.
    pub fn solve(&self, grid: &Grid) -> SolveResult {
        self.solve_with_limit(grid, None).unwrap_or_else(|| unreachable!())
    }

    /// Like [`Solver::solve`], but gives up (returning `None`) as soon as the
    /// rating exceeds `limit`. Used by the generator to reject puzzles early.
    pub fn solve_with_limit(&self, grid: &Grid, limit: Option<Difficulty>) -> Option<SolveResult> {
        let mut g = grid.clone();
        let mut steps = Vec::new();
        let mut score = 0u32;
        let mut level = Difficulty::Easy;
        while g.unsolved_count() > 0 {
            let Some(step) = self.next_step(&g) else { break };
            score += step.technique.score();
            level = level.max(step.technique.difficulty());
            if let Some(max) = limit
                && (level > max || score > max.max_score())
            {
                return None;
            }
            step.apply(&mut g);
            steps.push(step);
            if !g.dead_cells().is_empty() || g.first_conflict().is_some() {
                break; // the grid was inconsistent to begin with
            }
        }
        while score > level.max_score() {
            match level.next() {
                Some(next) => level = next,
                None => break,
            }
        }
        let solved = g.is_solved();
        if !solved {
            level = Difficulty::Extreme;
        }
        Some(SolveResult {
            steps,
            score,
            difficulty: level,
            solved,
            grid: g,
        })
    }
}

fn find_first(technique: Technique, grid: &Grid) -> Option<Step> {
    let mut out = Collector::first();
    let _ = techniques::find(technique, grid, &mut out);
    out.into_first()
}
