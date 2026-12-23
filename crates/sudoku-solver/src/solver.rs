//! The solver: finds the next step, solves and rates whole puzzles.

use crate::config::SolverConfig;
use crate::step::{Collector, Step};
use crate::technique::{Difficulty, Technique};
use crate::techniques;
use sudoku_core::Grid;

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
    /// Index of the hardest step.
    hardest: Option<usize>,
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
        self.hardest.map(|i| &self.steps[i])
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
        let techniques = self.config.rules.iter().filter(|r| r.solve);
        techniques.into_iter().find_map(|r| {
            let mut out = Collector::first();
            let _ = techniques::find(r.technique, grid, &self.config.limits, &mut out);
            out.into_first()
        })
    }

    /// Every step available for each listed technique.
    pub fn all_steps(&self, grid: &Grid) -> Vec<Step> {
        let mut steps = Vec::new();
        for t in self.config.listed() {
            if t == Technique::BruteForce {
                continue;
            }
            let mut out = Collector::all();
            let _ = techniques::find(t, grid, &self.config.limits, &mut out);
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
        let mut hardest = None;
        while g.unsolved_count() > 0 {
            let Some(step) = self.next_step(&g) else { break };
            let rule = self.config.rule(step.technique);
            score = score.saturating_add(rule.score);
            level = level.max(rule.difficulty);
            if let Some(max) = limit
                && (level > max || score > self.config.max_score(max))
            {
                return None;
            }
            let rank = (rule.difficulty, rule.score);
            if hardest.is_none_or(|(_, highest)| rank >= highest) {
                hardest = Some((steps.len(), rank));
            }
            step.apply(&mut g);
            steps.push(step);
            if !g.dead_cells().is_empty() || g.first_conflict().is_some() {
                break; // the grid was inconsistent to begin with
            }
        }
        while score > self.config.max_score(level) {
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
            hardest: hardest.map(|(i, _)| i),
        })
    }
}
