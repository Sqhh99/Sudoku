//! Game state independent of the UI: the puzzle, the player's progress,
//! undo history and the clock.

use std::time::{Duration, Instant};
use sudoku_core::{Cell, CellSet, DigitSet, Grid, Solutions, brute_force, peers};
use sudoku_solver::{Difficulty, Step};

/// What the player is entering with the digit keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum InputMode {
    #[default]
    Value,
    Notes,
}

/// Whether the puzzle has a single solution.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Validity {
    Unique,
    Multiple,
    Invalid,
}

/// Stopwatch that only runs while the game is active.
#[derive(Clone, Debug, Default)]
pub struct Clock {
    accumulated: Duration,
    running_since: Option<Instant>,
}

impl Clock {
    /// A stopped clock showing `elapsed`.
    pub fn with_elapsed(elapsed: Duration) -> Self {
        Self { accumulated: elapsed, running_since: None }
    }

    pub fn start(&mut self) {
        if self.running_since.is_none() {
            self.running_since = Some(Instant::now());
        }
    }

    pub fn stop(&mut self) {
        if let Some(since) = self.running_since.take() {
            self.accumulated += since.elapsed();
        }
    }

    pub fn is_running(&self) -> bool {
        self.running_since.is_some()
    }

    pub fn elapsed(&self) -> Duration {
        self.accumulated + self.running_since.map(|s| s.elapsed()).unwrap_or_default()
    }

    pub fn format(&self) -> String {
        let secs = self.elapsed().as_secs();
        let (h, m, s) = (secs / 3600, (secs / 60) % 60, secs % 60);
        if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m:02}:{s:02}") }
    }
}

/// The player's pencil marks, one digit set per cell.
pub type Notes = [DigitSet; 81];

/// Everything an undo step restores.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Snapshot {
    grid: Grid,
    notes: Notes,
}

/// A puzzle being played.
///
/// Two candidate sets are kept apart on purpose:
/// * the grid's candidates are the *logical* state the solver works on
///   (reduced only by placed values and by hints the player applied);
/// * [`Notes`] are the player's own pencil marks, empty at the start.
#[derive(Clone, Debug)]
pub struct Game {
    grid: Grid,
    notes: Notes,
    solution: Option<[u8; 81]>,
    validity: Validity,
    pub difficulty: Option<Difficulty>,
    pub score: Option<u32>,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    pub clock: Clock,
    pub mistakes: u32,
    pub hints_used: u32,
}

impl Game {
    pub fn new(puzzle: Grid) -> Self {
        let (solution, validity) = match brute_force::count_solutions(puzzle.values()) {
            Solutions::Unique(s) => (Some(s), Validity::Unique),
            Solutions::Multiple(_) => (None, Validity::Multiple),
            Solutions::None => (None, Validity::Invalid),
        };
        let mut grid = puzzle.puzzle();
        grid.rebuild_candidates();
        Self {
            grid,
            notes: [DigitSet::EMPTY; 81],
            solution,
            validity,
            difficulty: None,
            score: None,
            undo: Vec::new(),
            redo: Vec::new(),
            clock: Clock::default(),
            mistakes: 0,
            hints_used: 0,
        }
    }

    pub fn grid(&self) -> &Grid {
        &self.grid
    }

    pub fn notes(&self) -> &Notes {
        &self.notes
    }

    pub fn validity(&self) -> Validity {
        self.validity
    }

    pub fn solution(&self) -> Option<&[u8; 81]> {
        self.solution.as_ref()
    }

    pub fn is_complete(&self) -> bool {
        self.grid.is_solved()
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot { grid: self.grid.clone(), notes: self.notes }
    }

    fn restore(&mut self, s: Snapshot) -> Snapshot {
        let current = self.snapshot();
        self.grid = s.grid;
        self.notes = s.notes;
        current
    }

    /// Runs `change`, recording an undo point if it changed anything.
    fn edit(&mut self, change: impl FnOnce(&mut Grid, &mut Notes)) -> bool {
        let before = self.snapshot();
        change(&mut self.grid, &mut self.notes);
        if self.snapshot() == before {
            return false;
        }
        self.undo.push(before);
        self.redo.clear();
        true
    }

    /// Whether the value in `cell` contradicts the known solution. Never
    /// shown on the board (that would let players test digits for free);
    /// only revealed when the player spends a hint.
    pub fn is_wrong(&self, cell: Cell) -> bool {
        let v = self.grid.value(cell);
        v != 0 && self.solution.is_some_and(|s| s[cell as usize] != v)
    }

    /// Places a value; the cell's notes and that digit in the peers' notes
    /// are cleared. A placement that repeats a digit in a row, column or box
    /// counts as a mistake. Returns `false` when nothing changed.
    pub fn set_value(&mut self, cell: Cell, digit: u8) -> bool {
        if self.grid.is_given(cell) || self.grid.value(cell) == digit {
            return false;
        }
        let changed = self.edit(|g, n| {
            g.clear_value(cell);
            g.set_value(cell, digit);
            clear_notes_for_placement(n, cell, digit);
        });
        if changed && self.conflicts().contains(cell) {
            self.mistakes += 1;
        }
        changed
    }

    /// Toggles a pencil mark in every empty cell of `cells`: the digit is
    /// removed if all of them have it, otherwise added to all of them. Notes
    /// that break the rules are allowed; the board shows them in red.
    pub fn toggle_notes(&mut self, cells: CellSet, digit: u8) -> bool {
        let targets: Vec<Cell> = cells.iter().filter(|&c| self.grid.value(c) == 0).collect();
        if targets.is_empty() {
            return false;
        }
        let all_have = targets.iter().all(|&c| self.notes[c as usize].contains(digit));
        self.edit(|_, n| {
            for &c in &targets {
                if all_have {
                    n[c as usize].remove(digit);
                } else {
                    n[c as usize].insert(digit);
                }
            }
        })
    }

    /// Empties the player-filled cells among `cells`.
    pub fn clear_cells(&mut self, cells: CellSet) -> bool {
        self.edit(|g, n| {
            for c in cells.iter() {
                if g.is_given(c) {
                    continue;
                }
                if g.value(c) != 0 {
                    g.clear_value(c);
                } else {
                    n[c as usize] = DigitSet::EMPTY;
                }
            }
        })
    }

    /// Applies a solver step (a hint the player accepted) to the grid and
    /// to the notes.
    pub fn apply_step(&mut self, step: &Step) -> bool {
        self.edit(|g, n| {
            step.apply(g);
            for p in &step.placements {
                clear_notes_for_placement(n, p.cell, p.digit);
            }
            for e in &step.eliminations {
                n[e.cell as usize].remove(e.digit);
            }
        })
    }

    /// Fills every empty cell's notes with its logical candidates.
    pub fn fill_notes(&mut self) -> bool {
        self.edit(|g, n| {
            for c in 0..81u8 {
                n[c as usize] = if g.value(c) == 0 { g.candidates(c) } else { DigitSet::EMPTY };
            }
        })
    }

    /// Fills in the whole solution.
    pub fn reveal_solution(&mut self) -> bool {
        let Some(solution) = self.solution else { return false };
        self.edit(|g, n| {
            for c in 0..81u8 {
                if g.value(c) == 0 {
                    g.set_value(c, solution[c as usize]);
                }
            }
            *n = [DigitSet::EMPTY; 81];
        })
    }

    /// Removes every value and note the player entered.
    pub fn restart(&mut self) -> bool {
        let puzzle = self.grid.puzzle();
        self.edit(|g, n| {
            *g = puzzle;
            *n = [DigitSet::EMPTY; 81];
        })
    }

    pub fn undo(&mut self) -> bool {
        match self.undo.pop() {
            Some(prev) => {
                let current = self.restore(prev);
                self.redo.push(current);
                true
            }
            None => false,
        }
    }

    pub fn redo(&mut self) -> bool {
        match self.redo.pop() {
            Some(next) => {
                let current = self.restore(next);
                self.undo.push(current);
                true
            }
            None => false,
        }
    }

    /// Cells whose value repeats in a row, column or box. Only the rules are
    /// checked, never the solution.
    pub fn conflicts(&self) -> CellSet {
        self.grid.conflicting_cells()
    }

    /// Values entered by the player that differ from the solution.
    pub fn wrong_cells(&self) -> Vec<Cell> {
        (0..81u8).filter(|&c| self.is_wrong(c)).collect()
    }

    /// Fraction of cells filled, `0.0..=1.0`.
    pub fn progress(&self) -> f32 {
        (81 - self.grid.unsolved_count()) as f32 / 81.0
    }

    /// Whether the player has done anything worth coming back to.
    pub fn in_progress(&self) -> bool {
        self.validity == Validity::Unique
            && !self.is_complete()
            && (self.can_undo() || self.clock.elapsed() >= Duration::from_secs(10))
    }

    /// Serialises the game (without undo history) as `key=value` lines.
    pub fn to_save(&self) -> String {
        let digits = |set: DigitSet| set.iter().map(|d| char::from(b'0' + d)).collect::<String>();
        let list = |f: &dyn Fn(Cell) -> String| (0..81u8).map(f).collect::<Vec<_>>().join(",");
        let mut out = String::new();
        out.push_str(&format!("puzzle={}\n", self.grid.to_puzzle_string()));
        out.push_str(&format!("values={}\n", self.grid.to_values_string()));
        out.push_str(&format!("candidates={}\n", list(&|c| digits(self.grid.candidates(c)))));
        out.push_str(&format!("notes={}\n", list(&|c| digits(self.notes[c as usize]))));
        out.push_str(&format!("elapsed={}\n", self.clock.elapsed().as_secs()));
        out.push_str(&format!("mistakes={}\nhints={}\n", self.mistakes, self.hints_used));
        if let Some(d) = self.difficulty {
            out.push_str(&format!("difficulty={}\n", d.name()));
        }
        if let Some(score) = self.score {
            out.push_str(&format!("score={score}\n"));
        }
        out
    }

    /// Restores a game written by [`Game::to_save`].
    pub fn from_save(text: &str) -> Option<Game> {
        let field = |key: &str| {
            text.lines().find_map(|l| l.strip_prefix(key).and_then(|r| r.strip_prefix('=')))
        };
        let parse_sets = |value: Option<&str>| -> Option<Vec<DigitSet>> {
            let sets: Vec<DigitSet> = value?
                .split(',')
                .map(|s| s.chars().filter_map(|ch| ch.to_digit(10)).map(|d| d as u8).filter(|d| (1..=9).contains(d)).collect())
                .collect();
            (sets.len() == 81).then_some(sets)
        };
        let mut game = Game::new(Grid::parse(field("puzzle")?).ok()?);
        let values: Vec<u8> = field("values")?
            .chars()
            .map(|ch| ch.to_digit(10).map(|d| d as u8).unwrap_or(0))
            .collect();
        if values.len() != 81 {
            return None;
        }
        for (c, &v) in values.iter().enumerate() {
            if v != 0 && !game.grid.is_given(c as u8) {
                game.grid.set_value(c as u8, v);
            }
        }
        if let Some(cands) = parse_sets(field("candidates")) {
            for c in 0..81u8 {
                for d in game.grid.candidates(c).difference(cands[c as usize]).iter() {
                    game.grid.remove_candidate(c, d);
                }
            }
        }
        if let Some(notes) = parse_sets(field("notes")) {
            game.notes.copy_from_slice(&notes);
        }
        let number = |key: &str| field(key).and_then(|v| v.parse::<u64>().ok());
        game.clock = Clock::with_elapsed(Duration::from_secs(number("elapsed").unwrap_or(0)));
        game.mistakes = number("mistakes").unwrap_or(0) as u32;
        game.hints_used = number("hints").unwrap_or(0) as u32;
        game.difficulty = field("difficulty").and_then(|n| Difficulty::ALL.into_iter().find(|d| d.name() == n));
        game.score = number("score").map(|s| s as u32);
        Some(game)
    }

    /// How many more times each digit must be placed.
    pub fn remaining(&self, digit: u8) -> usize {
        9usize.saturating_sub(self.grid.digit_count(digit))
    }
}

/// Placing `digit` in `cell` makes the cell's notes and the digit's notes in
/// its peers obsolete.
fn clear_notes_for_placement(notes: &mut Notes, cell: Cell, digit: u8) {
    notes[cell as usize] = DigitSet::EMPTY;
    for p in peers(cell).iter() {
        notes[p as usize].remove(digit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PUZZLE: &str =
        "53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79";

    fn game() -> Game {
        Game::new(Grid::parse(PUZZLE).unwrap())
    }

    #[test]
    fn undo_redo_roundtrip() {
        let mut g = game();
        assert!(g.set_value(2, 4));
        assert!(g.toggle_notes(CellSet::single(3), 2));
        assert!(g.undo());
        assert!(g.undo());
        assert_eq!(g.grid().value(2), 0);
        assert!(g.redo());
        assert_eq!(g.grid().value(2), 4);
        assert!(!g.can_redo() || g.redo());
    }

    #[test]
    fn givens_are_protected_and_mistakes_counted() {
        let mut g = game();
        assert!(!g.set_value(0, 1));
        // Wrong (the solution is 4) but legal: not shown, not a mistake.
        assert!(g.set_value(2, 1));
        assert_eq!(g.mistakes, 0);
        assert!(g.conflicts().is_empty());
        assert_eq!(g.wrong_cells(), vec![2]);
        // A 5 repeats the 5 in r1c1: a visible conflict and a mistake.
        assert!(g.set_value(2, 5));
        assert_eq!(g.mistakes, 1);
        assert_eq!(g.conflicts(), CellSet::from_iter([0u8, 2]));
        assert!(g.clear_cells(CellSet::single(2)));
        assert!(g.conflicts().is_empty() && g.wrong_cells().is_empty());
    }

    #[test]
    fn reveal_completes() {
        let mut g = game();
        assert_eq!(g.validity(), Validity::Unique);
        assert!(g.reveal_solution());
        assert!(g.is_complete());
        assert!(g.restart());
        assert_eq!(g.grid().unsolved_count(), 51);
    }

    #[test]
    fn notes_start_empty_and_follow_placements() {
        let mut g = game();
        assert!(g.notes().iter().all(|n| n.is_empty()));
        // Notes on two cells of row 1 at once (r1c3 and r1c6).
        let cells = CellSet::from_iter([2u8, 5]);
        assert!(g.toggle_notes(cells, 4));
        assert!(g.notes()[2].contains(4) && g.notes()[5].contains(4));
        // Toggling again removes it from both.
        assert!(g.toggle_notes(cells, 4));
        assert!(g.notes()[2].is_empty() && g.notes()[5].is_empty());
        // Notes that break the rules are allowed (column 4 already has a 4).
        assert!(g.toggle_notes(CellSet::single(3), 4));
        assert!(g.toggle_notes(CellSet::single(3), 4));
        // A placement clears the cell's notes and the digit in peers' notes.
        g.toggle_notes(cells, 4);
        g.toggle_notes(cells, 2);
        g.set_value(2, 4);
        assert!(g.notes()[2].is_empty());
        assert!(!g.notes()[5].contains(4) && g.notes()[5].contains(2));
    }

    #[test]
    fn fill_notes_uses_logical_candidates() {
        let mut g = game();
        assert!(g.fill_notes());
        assert_eq!(g.notes()[2], g.grid().candidates(2));
        assert!(g.undo());
        assert!(g.notes()[2].is_empty());
    }

    #[test]
    fn save_roundtrip() {
        let mut g = game();
        g.set_value(2, 4);
        g.toggle_notes(CellSet::from_iter([3u8, 5]), 2);
        g.difficulty = Some(Difficulty::Easy);
        g.mistakes = 2;
        let restored = Game::from_save(&g.to_save()).expect("parses");
        assert_eq!(restored.grid(), g.grid());
        assert_eq!(restored.notes(), g.notes());
        assert_eq!(restored.mistakes, 2);
        assert_eq!(restored.difficulty, Some(Difficulty::Easy));
        assert!(Game::from_save("garbage").is_none());
    }

    #[test]
    fn clock_formats() {
        let c = Clock::default();
        assert_eq!(c.format(), "00:00");
    }
}
