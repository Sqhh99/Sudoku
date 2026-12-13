//! Fast backtracking solver used for validation, uniqueness checks and
//! generating full solution grids.

use crate::units::{box_of, col_of, row_of};

const ALL: u16 = 0b11_1111_1110;

/// Bitmask backtracking search with "minimum remaining values" ordering.
struct Search<'a> {
    cells: [u8; 81],
    rows: [u16; 9],
    cols: [u16; 9],
    boxes: [u16; 9],
    limit: usize,
    found: usize,
    first: Option<[u8; 81]>,
    /// Picks the order in which candidate digits are tried; used to produce
    /// random solutions. Receives the candidate mask and returns digits.
    order: Option<&'a mut dyn FnMut(u16) -> Vec<u8>>,
}

impl<'a> Search<'a> {
    fn new(values: &[u8; 81], limit: usize) -> Option<Self> {
        let mut s = Search {
            cells: *values,
            rows: [0; 9],
            cols: [0; 9],
            boxes: [0; 9],
            limit,
            found: 0,
            first: None,
            order: None,
        };
        for (i, &v) in values.iter().enumerate() {
            if v != 0 {
                let bit = 1u16 << v;
                let (r, c, b) = Self::units(i);
                if (s.rows[r] | s.cols[c] | s.boxes[b]) & bit != 0 {
                    return None;
                }
                s.rows[r] |= bit;
                s.cols[c] |= bit;
                s.boxes[b] |= bit;
            }
        }
        Some(s)
    }

    #[inline]
    fn units(i: usize) -> (usize, usize, usize) {
        let c = i as u8;
        (row_of(c) as usize, col_of(c) as usize, box_of(c) as usize)
    }

    #[inline]
    fn mask(&self, i: usize) -> u16 {
        let (r, c, b) = Self::units(i);
        ALL & !(self.rows[r] | self.cols[c] | self.boxes[b])
    }

    fn run(&mut self) {
        if self.found >= self.limit {
            return;
        }
        // Find the empty cell with the fewest options.
        let mut best = usize::MAX;
        let mut best_count = 10;
        let mut best_mask = 0;
        for i in 0..81 {
            if self.cells[i] == 0 {
                let m = self.mask(i);
                let n = m.count_ones();
                if n < best_count {
                    best = i;
                    best_count = n;
                    best_mask = m;
                    if n <= 1 {
                        break;
                    }
                }
            }
        }
        if best == usize::MAX {
            self.found += 1;
            if self.first.is_none() {
                self.first = Some(self.cells);
            }
            return;
        }
        if best_mask == 0 {
            return;
        }
        let digits: Vec<u8> = match self.order.as_mut() {
            Some(order) => order(best_mask),
            None => (1..=9).filter(|d| best_mask & (1 << d) != 0).collect(),
        };
        let (r, c, b) = Self::units(best);
        for d in digits {
            let bit = 1u16 << d;
            self.cells[best] = d;
            self.rows[r] |= bit;
            self.cols[c] |= bit;
            self.boxes[b] |= bit;
            self.run();
            self.rows[r] &= !bit;
            self.cols[c] &= !bit;
            self.boxes[b] &= !bit;
            self.cells[best] = 0;
            if self.found >= self.limit {
                return;
            }
        }
    }
}

/// Outcome of counting the solutions of a puzzle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Solutions {
    None,
    Unique([u8; 81]),
    /// At least two solutions; carries the first one found.
    Multiple([u8; 81]),
}

impl Solutions {
    pub fn is_unique(&self) -> bool {
        matches!(self, Solutions::Unique(_))
    }

    pub fn solution(&self) -> Option<&[u8; 81]> {
        match self {
            Solutions::None => None,
            Solutions::Unique(s) | Solutions::Multiple(s) => Some(s),
        }
    }
}

/// Counts solutions, stopping at two.
pub fn count_solutions(values: &[u8; 81]) -> Solutions {
    let Some(mut s) = Search::new(values, 2) else {
        return Solutions::None;
    };
    s.run();
    match (s.found, s.first) {
        (0, _) | (_, None) => Solutions::None,
        (1, Some(sol)) => Solutions::Unique(sol),
        (_, Some(sol)) => Solutions::Multiple(sol),
    }
}

/// Returns any solution of the puzzle.
pub fn solve(values: &[u8; 81]) -> Option<[u8; 81]> {
    let mut s = Search::new(values, 1)?;
    s.run();
    s.first
}

/// Fills `values` to a complete grid, trying digits in the order given by
/// `shuffle` (which receives a list of candidate digits to permute).
pub fn solve_with_order(values: &[u8; 81], shuffle: &mut dyn FnMut(&mut [u8])) -> Option<[u8; 81]> {
    let mut order = |mask: u16| {
        let mut digits: Vec<u8> = (1..=9).filter(|d| mask & (1 << d) != 0).collect();
        shuffle(&mut digits);
        digits
    };
    let mut s = Search::new(values, 1)?;
    s.order = Some(&mut order);
    s.run();
    s.first
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Grid;

    #[test]
    fn solves_classic() {
        let g = Grid::parse(
            "53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79",
        )
        .unwrap();
        let sol = count_solutions(g.values());
        assert!(sol.is_unique());
        let s = sol.solution().unwrap();
        assert_eq!(s[0..9], [5, 3, 4, 6, 7, 8, 9, 1, 2]);
    }

    #[test]
    fn detects_multiple_and_none() {
        let empty = [0u8; 81];
        assert!(matches!(count_solutions(&empty), Solutions::Multiple(_)));
        let mut bad = [0u8; 81];
        bad[0] = 1;
        bad[1] = 1;
        assert_eq!(count_solutions(&bad), Solutions::None);
    }

    #[test]
    fn hardest_known_puzzle() {
        let g = Grid::parse(
            "8..........36......7..9.2...5...7.......457.....1...3...1....68..85...1..9....4..",
        )
        .unwrap();
        assert!(count_solutions(g.values()).is_unique());
    }
}
