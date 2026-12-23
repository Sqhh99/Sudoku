//! Game state independent of the UI: the puzzle, the player's progress,
//! undo history and the clock.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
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
        Self {
            accumulated: elapsed,
            running_since: None,
        }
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
        if h > 0 {
            format!("{h}:{m:02}:{s:02}")
        } else {
            format!("{m:02}:{s:02}")
        }
    }
}

/// The player's pencil marks, one digit set per cell.
pub type Notes = [DigitSet; 81];

/// Number of colours in the manual colouring palette.
pub const PALETTE_SIZE: u8 = 6;

/// Colours the player painted, as palette indices `1..=PALETTE_SIZE`
/// (`0` = none). Purely visual help; never used by the solver.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Colors {
    pub cells: [u8; 81],
    /// Indexed by cell, then digit − 1.
    pub candidates: [[u8; 9]; 81],
}

impl Default for Colors {
    fn default() -> Self {
        Self {
            cells: [0; 81],
            candidates: [[0; 9]; 81],
        }
    }
}

impl Colors {
    pub fn candidate(&self, cell: Cell, digit: u8) -> u8 {
        self.candidates[cell as usize][digit as usize - 1]
    }

    pub fn is_empty(&self) -> bool {
        self.cells.iter().all(|&c| c == 0) && self.candidates.iter().flatten().all(|&c| c == 0)
    }
}

/// Everything an undo step restores.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Snapshot {
    grid: Grid,
    notes: Notes,
    colors: Colors,
}

/// A puzzle being played.
///
/// Two candidate sets are kept apart on purpose:
/// * the grid's candidates are the *logical* state the solver works on
///   (reduced only by placed values and by hints the player applied);
/// * [`Notes`] are the player's own pencil marks, empty at the start.
#[derive(Clone, Debug)]
pub struct Game {
    /// Identifies the game in the history; kept across saves.
    pub id: u64,
    /// When the game was last played, in seconds since the Unix epoch.
    pub last_played: u64,
    grid: Grid,
    notes: Notes,
    colors: Colors,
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
            id: new_id(),
            last_played: now_secs(),
            grid,
            notes: [DigitSet::EMPTY; 81],
            colors: Colors::default(),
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

    /// Starts from a position that may already hold digits and eliminated
    /// candidates besides the givens. Without givens, all digits count as
    /// such.
    pub fn from_position(position: &Grid) -> Self {
        if position.givens().is_empty() {
            return Self::new(Grid::from_values(position.values()));
        }
        let mut game = Self::new(position.puzzle());
        game.grid = position.clone();
        game
    }

    pub fn grid(&self) -> &Grid {
        &self.grid
    }

    pub fn notes(&self) -> &Notes {
        &self.notes
    }

    pub fn colors(&self) -> &Colors {
        &self.colors
    }

    pub fn validity(&self) -> Validity {
        self.validity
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
        Snapshot {
            grid: self.grid.clone(),
            notes: self.notes,
            colors: self.colors.clone(),
        }
    }

    fn restore(&mut self, s: Snapshot) -> Snapshot {
        let current = self.snapshot();
        self.grid = s.grid;
        self.notes = s.notes;
        self.colors = s.colors;
        current
    }

    /// Runs `change`, recording an undo point if it changed anything.
    fn edit(&mut self, change: impl FnOnce(&mut Grid, &mut Notes)) -> bool {
        self.edit_all(|g, n, _| change(g, n))
    }

    fn edit_all(&mut self, change: impl FnOnce(&mut Grid, &mut Notes, &mut Colors)) -> bool {
        let before = self.snapshot();
        change(&mut self.grid, &mut self.notes, &mut self.colors);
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
        self.apply_steps(std::slice::from_ref(step))
    }

    /// Applies several steps as a single undo step.
    pub fn apply_steps(&mut self, steps: &[Step]) -> bool {
        self.edit(|g, n| {
            for step in steps {
                step.apply(g);
                for p in &step.placements {
                    clear_notes_for_placement(n, p.cell, p.digit);
                }
                for e in &step.eliminations {
                    n[e.cell as usize].remove(e.digit);
                }
            }
        })
    }

    /// Paints `cells` with `color`, or clears them if they all have it
    /// already. `0` clears.
    pub fn paint_cells(&mut self, cells: CellSet, color: u8) -> bool {
        let all_have = cells.iter().all(|c| self.colors.cells[c as usize] == color);
        let color = if all_have { 0 } else { color };
        self.edit_all(|_, _, k| {
            for c in cells.iter() {
                k.cells[c as usize] = color;
            }
        })
    }

    /// Paints one candidate with `color`, or clears it if it has it already.
    pub fn paint_candidate(&mut self, cell: Cell, digit: u8, color: u8) -> bool {
        let current = self.colors.candidate(cell, digit);
        let color = if current == color { 0 } else { color };
        self.edit_all(|_, _, k| k.candidates[cell as usize][digit as usize - 1] = color)
    }

    /// Removes every painted colour.
    pub fn clear_colors(&mut self) -> bool {
        self.edit_all(|_, _, k| *k = Colors::default())
    }

    /// Fills every empty cell's notes with its logical candidates.
    pub fn fill_notes(&mut self) -> bool {
        self.edit(|g, n| {
            for c in 0..81u8 {
                n[c as usize] = if g.value(c) == 0 {
                    g.candidates(c)
                } else {
                    DigitSet::EMPTY
                };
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
        self.edit_all(|g, n, k| {
            *g = puzzle;
            *n = [DigitSet::EMPTY; 81];
            *k = Colors::default();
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
    /// Share of the empty cells the player has filled (`0..=1`).
    pub fn progress(&self) -> f32 {
        let open = 81 - self.grid.givens().len() as usize;
        if open == 0 {
            return 1.0;
        }
        (open - self.grid.unsolved_count().min(open)) as f32 / open as f32
    }

    /// Whether the player has done anything worth coming back to.
    pub fn in_progress(&self) -> bool {
        self.validity == Validity::Unique && !self.is_complete() && self.was_played()
    }

    /// Whether the game belongs in the history: played for a while, or
    /// solved.
    pub fn worth_keeping(&self) -> bool {
        self.validity == Validity::Unique && (self.is_complete() || self.was_played())
    }

    fn was_played(&self) -> bool {
        self.can_undo() || self.clock.elapsed() >= Duration::from_secs(10)
    }

    /// Records that the game was just played.
    pub fn touch(&mut self) {
        self.last_played = now_secs();
    }

    /// Serialises the game (without undo history) as `key=value` lines.
    pub fn to_save(&self) -> String {
        let digits = |set: DigitSet| set.iter().map(|d| char::from(b'0' + d)).collect::<String>();
        let list = |f: &dyn Fn(Cell) -> String| (0..81u8).map(f).collect::<Vec<_>>().join(",");
        let mut out = String::new();
        out.push_str(&format!("id={}\nplayed={}\n", self.id, self.last_played));
        out.push_str(&format!("puzzle={}\n", self.grid.to_puzzle_string()));
        out.push_str(&format!("values={}\n", self.grid.to_values_string()));
        out.push_str(&format!("candidates={}\n", list(&|c| digits(self.grid.candidates(c)))));
        out.push_str(&format!("notes={}\n", list(&|c| digits(self.notes[c as usize]))));
        if !self.colors.is_empty() {
            let colors: String = self.colors.cells.iter().map(|&k| char::from(b'0' + k)).collect();
            let cand: String = self
                .colors
                .candidates
                .iter()
                .flatten()
                .map(|&k| char::from(b'0' + k))
                .collect();
            out.push_str(&format!("cell_colors={colors}\ncandidate_colors={cand}\n"));
        }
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
            text.lines()
                .find_map(|l| l.strip_prefix(key).and_then(|r| r.strip_prefix('=')))
        };
        let parse_sets = |value: Option<&str>| -> Option<Vec<DigitSet>> {
            let sets: Vec<DigitSet> = value?
                .split(',')
                .map(|s| {
                    s.chars()
                        .filter_map(|ch| ch.to_digit(10))
                        .map(|d| d as u8)
                        .filter(|d| (1..=9).contains(d))
                        .collect()
                })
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
        let palette = |text: &str| -> Vec<u8> {
            text.chars()
                .map(|ch| ch.to_digit(10).map_or(0, |d| d as u8).min(PALETTE_SIZE))
                .collect()
        };
        if let Some(cells) = field("cell_colors").map(palette).filter(|v| v.len() == 81) {
            game.colors.cells.copy_from_slice(&cells);
        }
        if let Some(cands) = field("candidate_colors").map(palette).filter(|v| v.len() == 729) {
            for (c, chunk) in cands.chunks(9).enumerate() {
                game.colors.candidates[c].copy_from_slice(chunk);
            }
        }
        let number = |key: &str| field(key).and_then(|v| v.parse::<u64>().ok());
        game.clock = Clock::with_elapsed(Duration::from_secs(number("elapsed").unwrap_or(0)));
        game.mistakes = number("mistakes").unwrap_or(0) as u32;
        game.hints_used = number("hints").unwrap_or(0) as u32;
        game.difficulty = field("difficulty").and_then(|n| Difficulty::ALL.into_iter().find(|d| d.name() == n));
        game.score = number("score").map(|s| s as u32);
        if let Some(id) = number("id") {
            game.id = id;
        }
        if let Some(played) = number("played") {
            game.last_played = played;
        }
        Some(game)
    }

    /// How many more times each digit must be placed.
    pub fn remaining(&self, digit: u8) -> usize {
        9usize.saturating_sub(self.grid.digit_count(digit))
    }
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// A fresh game id: the creation time in microseconds, bumped if two games
/// are created within the same microsecond.
fn new_id() -> u64 {
    static LAST: AtomicU64 = AtomicU64::new(0);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_micros() as u64)
        .unwrap_or(0);
    let mut last = LAST.load(Ordering::Relaxed);
    loop {
        let id = now.max(last + 1);
        match LAST.compare_exchange_weak(last, id, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => return id,
            Err(seen) => last = seen,
        }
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

    const PUZZLE: &str = "53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79";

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
    fn colors_toggle_and_undo() {
        let mut g = game();
        let cells = CellSet::from_iter([2u8, 3]);
        assert!(g.paint_cells(cells, 2));
        assert_eq!(g.colors().cells[2], 2);
        // Painting the same colour again clears it.
        assert!(g.paint_cells(cells, 2));
        assert_eq!(g.colors().cells[3], 0);
        assert!(g.paint_candidate(2, 4, 5));
        assert_eq!(g.colors().candidate(2, 4), 5);
        assert!(g.undo());
        assert_eq!(g.colors().candidate(2, 4), 0);
    }

    #[test]
    fn save_roundtrip() {
        let mut g = game();
        g.paint_cells(CellSet::single(10), 3);
        g.paint_candidate(2, 4, 6);
        g.set_value(2, 4);
        g.toggle_notes(CellSet::from_iter([3u8, 5]), 2);
        g.difficulty = Some(Difficulty::Easy);
        g.mistakes = 2;
        let restored = Game::from_save(&g.to_save()).expect("parses");
        assert_eq!(restored.grid(), g.grid());
        assert_eq!(restored.notes(), g.notes());
        assert_eq!(restored.colors(), g.colors());
        assert_eq!(restored.mistakes, 2);
        assert_eq!(restored.difficulty, Some(Difficulty::Easy));
        assert_eq!((restored.id, restored.last_played), (g.id, g.last_played));
        assert!(Game::from_save("garbage").is_none());
    }

    /// Everything a player sees survives a save: placed values, eliminated
    /// candidates, notes, cell and candidate colours, timer and counters.
    #[test]
    fn save_restores_full_player_state() {
        let mut g = game();
        g.set_value(2, 4);
        g.toggle_notes(CellSet::from_iter([3u8, 5]), 2);
        g.paint_cells(CellSet::from_iter([10u8, 11]), 6);
        g.paint_candidate(3, 2, 1);
        assert!(g.apply_steps(&[{
            let mut s = Step::new(sudoku_solver::Technique::LockedCandidatesPointing);
            s.eliminate(3, 6);
            s
        }]));
        g.clock = Clock::with_elapsed(Duration::from_secs(3725));
        g.mistakes = 3;
        g.hints_used = 4;
        g.score = Some(321);
        let restored = Game::from_save(&g.to_save()).expect("parses");
        assert_eq!(restored.grid().values(), g.grid().values());
        assert_eq!(restored.grid().givens(), g.grid().givens());
        assert!(!restored.grid().has_candidate(3, 6), "eliminations are kept");
        for c in 0..81u8 {
            assert_eq!(
                restored.grid().candidates(c),
                g.grid().candidates(c),
                "r{}c{}",
                c / 9 + 1,
                c % 9 + 1
            );
        }
        assert_eq!(restored.notes(), g.notes());
        assert_eq!(restored.colors(), g.colors());
        assert_eq!(restored.clock.elapsed().as_secs(), 3725);
        assert_eq!(restored.clock.format(), g.clock.format());
        assert!(!restored.clock.is_running(), "a restored game starts paused");
        assert_eq!(
            (restored.mistakes, restored.hints_used, restored.score),
            (3, 4, Some(321))
        );
        assert_eq!(restored.to_save(), g.to_save());
    }

    /// Undo history is not saved: a restored game cannot undo past its
    /// restored state, and new moves undo back to exactly that state.
    #[test]
    fn restored_game_is_undo_safe() {
        let mut g = game();
        g.set_value(2, 4);
        g.toggle_notes(CellSet::single(3), 2);
        let mut restored = Game::from_save(&g.to_save()).expect("parses");
        assert!(!restored.can_undo());
        assert!(!restored.undo());
        let before = restored.to_save();
        assert!(restored.set_value(6, 9));
        assert!(restored.undo());
        assert_eq!(restored.to_save(), before);
        assert!(!restored.can_undo());
    }

    /// Saves from before ids and play times load with a fresh id.
    #[test]
    fn legacy_save_without_id_loads() {
        let g = game();
        let legacy: String = g
            .to_save()
            .lines()
            .filter(|l| !l.starts_with("id=") && !l.starts_with("played="))
            .map(|l| format!("{l}\n"))
            .collect();
        let restored = Game::from_save(&legacy).expect("parses");
        assert_ne!(restored.id, g.id);
        assert_eq!(restored.grid().values(), g.grid().values());
        // Unknown keys from newer versions are ignored.
        let newer = format!("{}future_key=1\n", g.to_save());
        assert_eq!(Game::from_save(&newer).expect("parses").to_save(), g.to_save());
    }

    #[test]
    fn ids_are_unique_and_progress_ignores_givens() {
        let (a, b) = (game(), game());
        assert_ne!(a.id, b.id);
        assert_eq!(a.progress(), 0.0);
    }

    #[test]
    fn clock_formats() {
        let c = Clock::default();
        assert_eq!(c.format(), "00:00");
    }

    #[test]
    fn positions_keep_their_progress() {
        let line = ":0000:x:1+97+4+6+2+5386..8...9.....+9.2..97.........+16.94.3...5...2+93..7+58+9+1+2+7+19..46+85.5.+91+6+34+7:643::";
        let position = sudoku_formats::text::read(line).unwrap();
        let game = Game::from_position(&position);
        assert_eq!(game.grid(), &position);
        assert_eq!(game.validity(), Validity::Unique);
        assert!(!game.can_undo());
        // Only the givens stay after a restart.
        let mut restarted = game.clone();
        restarted.restart();
        assert_eq!(restarted.grid(), &position.puzzle());
        // The save file holds everything as well.
        assert_eq!(Game::from_save(&game.to_save()).unwrap().grid(), &position);
    }
}
