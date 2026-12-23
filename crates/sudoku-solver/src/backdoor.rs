//! Backdoors: a few digits of the solution (or a few eliminated candidates)
//! after which singles alone solve the puzzle.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use sudoku_core::{Candidate, CellSet, Grid, Unit, brute_force, peers};

/// What a backdoor consists of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackdoorKind {
    /// Digits of the solution to place.
    Cells,
    /// Wrong candidates to eliminate.
    Candidates,
}

/// Largest backdoors that are searched for.
pub const MAX_BACKDOOR_SIZE: usize = 3;

/// All backdoors of the smallest size there is, up to `max_size`. If singles
/// are enough already, that is one empty backdoor. Returns `None` if the grid
/// does not lead to a unique solution or if `cancel` was set.
pub fn find_backdoors(
    grid: &Grid,
    kind: BackdoorKind,
    max_size: usize,
    cancel: &AtomicBool,
) -> Option<Vec<Vec<Candidate>>> {
    let solutions = brute_force::count_solutions(grid.values());
    let solution = solutions.solution().filter(|_| solutions.is_unique())?;
    let mut start = Position::new(grid);
    if !start.contains_solution(solution) {
        return None;
    }
    start.apply_singles();
    if start.open.is_empty() {
        return Some(vec![Vec::new()]);
    }
    let options: Vec<Candidate> = (0..729)
        .map(Candidate::from_index)
        .filter(|c| start.has(*c))
        .filter(|c| (solution[c.cell as usize] == c.digit) == (kind == BackdoorKind::Cells))
        .collect();
    for size in 1..=max_size {
        let mut search = Search {
            kind,
            size,
            cancel,
            chosen: Vec::new(),
            found: Vec::new(),
        };
        search.extend(&start, &options)?;
        if !search.found.is_empty() {
            return Some(search.found);
        }
    }
    Some(Vec::new())
}

struct Search<'a> {
    kind: BackdoorKind,
    size: usize,
    cancel: &'a AtomicBool,
    chosen: Vec<Candidate>,
    found: Vec<Vec<Candidate>>,
}

impl Search<'_> {
    /// Adds each of the `options` to the chosen ones. `None` if cancelled.
    fn extend(&mut self, position: &Position, options: &[Candidate]) -> Option<()> {
        for (i, &option) in options.iter().enumerate() {
            if self.cancel.load(Ordering::Relaxed) {
                return None;
            }
            // Without effect after the options chosen so far: no backdoor of
            // the smallest size contains it.
            let is_new = match self.kind {
                BackdoorKind::Cells => position.open.contains(option.cell),
                BackdoorKind::Candidates => position.has(option),
            };
            if !is_new {
                continue;
            }
            let mut next = position.clone();
            match self.kind {
                BackdoorKind::Cells => next.place(option.cell, option.digit as usize - 1),
                BackdoorKind::Candidates => next.places[option.digit as usize - 1].remove(option.cell),
            }
            next.apply_singles();
            self.chosen.push(option);
            if self.chosen.len() < self.size {
                self.extend(&next, &options[i + 1..])?;
            } else if next.open.is_empty() {
                self.found.push(self.chosen.clone());
            }
            self.chosen.pop();
        }
        Some(())
    }
}

/// Candidates as one set of cells per digit, for speed.
#[derive(Clone)]
struct Position {
    /// Where each digit can go, by digit - 1. Only cells in `open` count.
    places: [CellSet; 9],
    open: CellSet,
}

impl Position {
    fn new(grid: &Grid) -> Self {
        Self {
            places: std::array::from_fn(|d| grid.positions(d as u8 + 1)),
            open: grid.empty_cells(),
        }
    }

    fn has(&self, c: Candidate) -> bool {
        self.places[c.digit as usize - 1].contains(c.cell)
    }

    fn contains_solution(&self, solution: &[u8; 81]) -> bool {
        self.open
            .iter()
            .all(|c| self.has(Candidate::new(c, solution[c as usize])))
    }

    fn place(&mut self, cell: u8, digit: usize) {
        for places in &mut self.places {
            places.remove(cell);
        }
        self.places[digit] = self.places[digit] - peers(cell);
        self.open.remove(cell);
    }

    /// Places naked and hidden singles until there are none left. Every
    /// placement is right as long as the solution is still among the
    /// candidates.
    fn apply_singles(&mut self) {
        loop {
            let before = self.open;
            let (mut once, mut twice) = (CellSet::EMPTY, CellSet::EMPTY);
            for places in &self.places {
                twice |= once & *places;
                once |= *places;
            }
            for cell in (once - twice).iter() {
                if let Some(digit) = self.places.iter().position(|p| p.contains(cell)) {
                    self.place(cell, digit);
                }
            }
            for digit in 0..9 {
                for unit in unit_cells() {
                    let places = self.places[digit] & *unit;
                    if let (1, Some(cell)) = (places.len(), places.first()) {
                        self.place(cell, digit);
                    }
                }
            }
            if self.open == before {
                return;
            }
        }
    }
}

fn unit_cells() -> &'static [CellSet; 27] {
    static UNITS: OnceLock<[CellSet; 27]> = OnceLock::new();
    UNITS.get_or_init(|| std::array::from_fn(|i| Unit::from_id(i).cells()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Solver, SolverConfig};

    const EASY: &str = "53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79";
    /// A hard puzzle: singles get nowhere.
    const HARD: &str = "4.....8.5.3..........7......2.....6.....8.4......1.......6.3.7.5..2.....1.4......";

    fn find(puzzle: &str, kind: BackdoorKind, max_size: usize) -> Option<Vec<Vec<Candidate>>> {
        find_backdoors(&Grid::parse(puzzle).unwrap(), kind, max_size, &AtomicBool::new(false))
    }

    fn singles_solve(mut grid: Grid, backdoor: &[Candidate], kind: BackdoorKind) -> bool {
        for c in backdoor {
            match kind {
                BackdoorKind::Cells => grid.set_value(c.cell, c.digit),
                BackdoorKind::Candidates => {
                    grid.remove_candidate(c.cell, c.digit);
                }
            }
        }
        Solver::new(SolverConfig::singles_only()).solve(&grid).solved
    }

    #[test]
    fn easy_puzzles_need_none() {
        assert_eq!(find(EASY, BackdoorKind::Cells, 3), Some(vec![vec![]]));
    }

    /// The normal solver confirms every set and that none is missing.
    #[test]
    fn agrees_with_the_solver() {
        let grid = Grid::parse(HARD).unwrap();
        let solution = brute_force::solve(grid.values()).unwrap();
        for kind in [BackdoorKind::Cells, BackdoorKind::Candidates] {
            let found = find(HARD, kind, 2).unwrap();
            assert!(found.iter().all(|b| singles_solve(grid.clone(), b, kind)), "{kind:?}");
            let singles: Vec<Vec<Candidate>> = (0..729)
                .map(Candidate::from_index)
                .filter(|c| grid.has_candidate(c.cell, c.digit))
                .filter(|c| (solution[c.cell as usize] == c.digit) == (kind == BackdoorKind::Cells))
                .map(|c| vec![c])
                .filter(|b| singles_solve(grid.clone(), b, kind))
                .collect();
            if found.first().is_some_and(|b| b.len() == 1) {
                assert_eq!(found, singles);
            } else {
                assert!(singles.is_empty());
            }
        }
    }

    #[test]
    fn positions_without_a_solution_have_none() {
        assert_eq!(find(&".".repeat(81), BackdoorKind::Cells, 1), None);
        let mut grid = Grid::parse(HARD).unwrap();
        let solution = brute_force::solve(grid.values()).unwrap();
        grid.remove_candidate(1, solution[1]);
        let never = AtomicBool::new(false);
        assert_eq!(find_backdoors(&grid, BackdoorKind::Cells, 1, &never), None);
    }

    #[test]
    fn the_search_can_be_cancelled() {
        let grid = Grid::parse(HARD).unwrap();
        let cancelled = AtomicBool::new(true);
        assert_eq!(find_backdoors(&grid, BackdoorKind::Candidates, 3, &cancelled), None);
    }
}
