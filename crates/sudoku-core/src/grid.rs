//! The Sudoku grid: placed values, givens and pencil-mark candidates.

use crate::sets::{CellSet, DigitSet};
use crate::units::{Cell, Unit, cell_name, peers};
use std::fmt;

/// A candidate digit in a cell.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Candidate {
    pub cell: Cell,
    pub digit: u8,
}

impl Candidate {
    pub const fn new(cell: Cell, digit: u8) -> Self {
        Self { cell, digit }
    }

    /// Dense index `0..729`.
    pub const fn index(self) -> usize {
        self.cell as usize * 9 + (self.digit as usize - 1)
    }

    pub const fn from_index(index: usize) -> Self {
        Self {
            cell: (index / 9) as u8,
            digit: (index % 9) as u8 + 1,
        }
    }
}

impl fmt::Display for Candidate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}({})", cell_name(self.cell), self.digit)
    }
}

impl fmt::Debug for Candidate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ParseError {
    #[error("expected 81 cells but found {0}")]
    WrongLength(usize),
    #[error("digit {digit} appears twice in {unit}")]
    Conflict { digit: u8, unit: Unit },
}

/// Full state of a puzzle in progress.
///
/// Candidates are only stored for empty cells; filled cells have an empty
/// candidate set. `positions[d]` mirrors the candidates as a per-digit cell
/// set so that the solver can query "where can `d` go" in O(1).
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Grid {
    values: [u8; 81],
    givens: CellSet,
    candidates: [DigitSet; 81],
    positions: [CellSet; 10],
}

impl Default for Grid {
    fn default() -> Self {
        Self::empty()
    }
}

impl Grid {
    /// An empty grid where every cell has every candidate.
    pub fn empty() -> Self {
        let mut positions = [CellSet::ALL; 10];
        positions[0] = CellSet::EMPTY;
        Self {
            values: [0; 81],
            givens: CellSet::EMPTY,
            candidates: [DigitSet::ALL; 81],
            positions,
        }
    }

    /// Builds a grid whose non-zero values are givens.
    pub fn from_values(values: &[u8; 81]) -> Self {
        let mut grid = Self::empty();
        for (cell, &v) in values.iter().enumerate() {
            if v != 0 {
                grid.values[cell] = v;
                grid.givens.insert(cell as u8);
            }
        }
        grid.rebuild_candidates();
        grid
    }

    /// Parses a puzzle in any common one-line or block format.
    ///
    /// Digits `1-9` are values; `.`, `0`, `_`, `*` and `x` are empty cells;
    /// everything else (whitespace, `|`, `-`, `+`) is ignored. Rejects
    /// puzzles whose givens conflict.
    pub fn parse(text: &str) -> Result<Self, ParseError> {
        let mut values = Vec::with_capacity(81);
        for ch in text.chars() {
            match ch {
                '1'..='9' => values.push(ch as u8 - b'0'),
                '.' | '0' | '_' | '*' | 'x' | 'X' => values.push(0),
                _ => {}
            }
        }
        if values.len() != 81 {
            return Err(ParseError::WrongLength(values.len()));
        }
        let mut arr = [0u8; 81];
        arr.copy_from_slice(&values);
        let grid = Self::from_values(&arr);
        if let Some((digit, unit)) = grid.first_conflict() {
            return Err(ParseError::Conflict { digit, unit });
        }
        Ok(grid)
    }

    #[inline]
    pub fn value(&self, cell: Cell) -> u8 {
        self.values[cell as usize]
    }

    #[inline]
    pub fn values(&self) -> &[u8; 81] {
        &self.values
    }

    #[inline]
    pub fn is_given(&self, cell: Cell) -> bool {
        self.givens.contains(cell)
    }

    #[inline]
    pub fn givens(&self) -> CellSet {
        self.givens
    }

    #[inline]
    pub fn candidates(&self, cell: Cell) -> DigitSet {
        self.candidates[cell as usize]
    }

    #[inline]
    pub fn has_candidate(&self, cell: Cell, digit: u8) -> bool {
        self.candidates[cell as usize].contains(digit)
    }

    /// Cells where `digit` is still a candidate.
    #[inline]
    pub fn positions(&self, digit: u8) -> CellSet {
        self.positions[digit as usize]
    }

    /// Cells of `unit` where `digit` is still a candidate.
    #[inline]
    pub fn positions_in(&self, digit: u8, unit: Unit) -> CellSet {
        self.positions[digit as usize] & unit.cells()
    }

    /// All empty cells.
    pub fn empty_cells(&self) -> CellSet {
        (0..81u8).filter(|&c| self.values[c as usize] == 0).collect()
    }

    pub fn unsolved_count(&self) -> usize {
        self.values.iter().filter(|&&v| v == 0).count()
    }

    pub fn candidate_count(&self) -> u32 {
        self.candidates.iter().map(|c| c.len()).sum()
    }

    pub fn is_solved(&self) -> bool {
        self.unsolved_count() == 0 && self.first_conflict().is_none()
    }

    /// Count how many cells already hold `digit`.
    pub fn digit_count(&self, digit: u8) -> usize {
        self.values.iter().filter(|&&v| v == digit).count()
    }

    /// Places `digit` in `cell` and removes it from the peers' candidates.
    pub fn set_value(&mut self, cell: Cell, digit: u8) {
        debug_assert!((1..=9).contains(&digit));
        let old = self.candidates[cell as usize];
        for d in old.iter() {
            self.positions[d as usize].remove(cell);
        }
        self.candidates[cell as usize] = DigitSet::EMPTY;
        self.values[cell as usize] = digit;
        for p in peers(cell).iter() {
            self.remove_candidate(p, digit);
        }
    }

    /// Places a value that becomes part of the puzzle definition.
    pub fn set_given(&mut self, cell: Cell, digit: u8) {
        self.set_value(cell, digit);
        self.givens.insert(cell);
    }

    /// Empties a non-given cell and restores the candidates that the removed
    /// value had blocked.
    pub fn clear_value(&mut self, cell: Cell) {
        let old = self.values[cell as usize];
        if old == 0 || self.givens.contains(cell) {
            return;
        }
        self.values[cell as usize] = 0;
        let allowed = self.allowed_digits(cell);
        self.candidates[cell as usize] = allowed;
        for d in allowed.iter() {
            self.positions[d as usize].insert(cell);
        }
        for p in peers(cell).iter() {
            if self.values[p as usize] == 0 && self.allowed_digits(p).contains(old) {
                self.add_candidate_unchecked(p, old);
            }
        }
    }

    /// Digits not used by any peer of `cell`.
    pub fn allowed_digits(&self, cell: Cell) -> DigitSet {
        let mut used = DigitSet::EMPTY;
        for p in peers(cell).iter() {
            let v = self.values[p as usize];
            if v != 0 {
                used.insert(v);
            }
        }
        DigitSet::ALL.difference(used)
    }

    /// Removes a candidate. Returns whether it was present.
    #[inline]
    pub fn remove_candidate(&mut self, cell: Cell, digit: u8) -> bool {
        let set = &mut self.candidates[cell as usize];
        if set.contains(digit) {
            set.remove(digit);
            self.positions[digit as usize].remove(cell);
            true
        } else {
            false
        }
    }

    /// Adds a candidate if the cell is empty and no peer holds the digit.
    pub fn add_candidate(&mut self, cell: Cell, digit: u8) -> bool {
        if self.values[cell as usize] != 0 || !self.allowed_digits(cell).contains(digit) {
            return false;
        }
        self.add_candidate_unchecked(cell, digit);
        true
    }

    fn add_candidate_unchecked(&mut self, cell: Cell, digit: u8) {
        self.candidates[cell as usize].insert(digit);
        self.positions[digit as usize].insert(cell);
    }

    /// Recomputes all candidates from the placed values.
    pub fn rebuild_candidates(&mut self) {
        self.positions = [CellSet::EMPTY; 10];
        for cell in 0..81u8 {
            let set = if self.values[cell as usize] == 0 {
                self.allowed_digits(cell)
            } else {
                DigitSet::EMPTY
            };
            self.candidates[cell as usize] = set;
            for d in set.iter() {
                self.positions[d as usize].insert(cell);
            }
        }
    }

    /// A copy containing only the givens (the original puzzle).
    pub fn puzzle(&self) -> Grid {
        let mut values = [0u8; 81];
        for c in self.givens.iter() {
            values[c as usize] = self.values[c as usize];
        }
        Grid::from_values(&values)
    }

    /// First digit that occurs twice in some unit.
    pub fn first_conflict(&self) -> Option<(u8, Unit)> {
        for unit in Unit::all() {
            let mut seen = DigitSet::EMPTY;
            for c in unit.cells().iter() {
                let v = self.values[c as usize];
                if v != 0 {
                    if seen.contains(v) {
                        return Some((v, unit));
                    }
                    seen.insert(v);
                }
            }
        }
        None
    }

    /// All cells whose value clashes with a peer.
    pub fn conflicting_cells(&self) -> CellSet {
        let mut out = CellSet::EMPTY;
        for cell in 0..81u8 {
            let v = self.values[cell as usize];
            if v != 0 && peers(cell).iter().any(|p| self.values[p as usize] == v) {
                out.insert(cell);
            }
        }
        out
    }

    /// Empty cells that have no candidate left (a sure sign of an error).
    pub fn dead_cells(&self) -> CellSet {
        (0..81u8)
            .filter(|&c| self.values[c as usize] == 0 && self.candidates[c as usize].is_empty())
            .collect()
    }

    /// One-line representation: givens only (`.` for empty).
    pub fn to_puzzle_string(&self) -> String {
        (0..81u8)
            .map(|c| {
                if self.givens.contains(c) {
                    (b'0' + self.values[c as usize]) as char
                } else {
                    '.'
                }
            })
            .collect()
    }

    /// One-line representation of every placed value.
    pub fn to_values_string(&self) -> String {
        self.values
            .iter()
            .map(|&v| if v == 0 { '.' } else { (b'0' + v) as char })
            .collect()
    }

    /// Multi-line pencil-mark grid, the format most Sudoku tools exchange.
    pub fn to_pencilmark_string(&self) -> String {
        let cell_text = |c: Cell| -> String {
            let v = self.values[c as usize];
            if v != 0 {
                v.to_string()
            } else {
                self.candidates[c as usize].iter().map(|d| (b'0' + d) as char).collect()
            }
        };
        let mut widths = [0usize; 9];
        for c in 0..81u8 {
            let w = &mut widths[(c % 9) as usize];
            *w = (*w).max(cell_text(c).len());
        }
        let separator = {
            let mut s = String::from("+");
            for stack in 0..3 {
                let w: usize = (0..3).map(|i| widths[stack * 3 + i] + 2).sum();
                s.push_str(&"-".repeat(w + 1));
                s.push('+');
            }
            s
        };
        let mut out = String::new();
        for r in 0..9u8 {
            if r % 3 == 0 {
                out.push_str(&separator);
                out.push('\n');
            }
            out.push('|');
            for col in 0..9u8 {
                let text = cell_text(r * 9 + col);
                out.push(' ');
                out.push_str(&format!("{:<w$}", text, w = widths[col as usize] + 1));
                if col % 3 == 2 {
                    out.push_str(" |");
                }
            }
            out.push('\n');
        }
        out.push_str(&separator);
        out
    }
}

impl fmt::Debug for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}", self.to_values_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PUZZLE: &str = "53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79";

    #[test]
    fn parse_and_roundtrip() {
        let g = Grid::parse(PUZZLE).unwrap();
        assert_eq!(g.to_puzzle_string(), PUZZLE);
        assert_eq!(g.unsolved_count(), 51);
        assert!(!g.has_candidate(2, 5));
        assert!(g.has_candidate(2, 4));
    }

    #[test]
    fn set_and_clear_restore_candidates() {
        let mut g = Grid::parse(PUZZLE).unwrap();
        let before = g.clone();
        g.set_value(2, 4);
        assert!(!g.has_candidate(3, 4));
        g.clear_value(2);
        assert_eq!(g, before);
    }

    #[test]
    fn rejects_conflicts() {
        let bad = format!("55{}", &PUZZLE[2..]);
        assert!(matches!(Grid::parse(&bad), Err(ParseError::Conflict { .. })));
        assert!(matches!(Grid::parse("123"), Err(ParseError::WrongLength(3))));
    }

    #[test]
    fn pencilmarks_contain_all_rows() {
        let g = Grid::parse(PUZZLE).unwrap();
        assert_eq!(g.to_pencilmark_string().lines().count(), 13);
    }
}
