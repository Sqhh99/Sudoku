//! Where the givens of generated puzzles are.

use sudoku_core::{Cell, CellSet, Unit, cell_at, col_of, row_of};

/// Moves a row and column to another place in the grid.
type Change = fn(u8, u8) -> (u8, u8);

/// Clue layout of generated puzzles: which changes of the grid leave the
/// pattern of the givens as it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Symmetry {
    None,
    /// A half turn (the classic layout).
    #[default]
    Rotational,
    /// Every quarter turn.
    QuarterTurn,
    /// Swapping left and right.
    Horizontal,
    /// Swapping top and bottom.
    Vertical,
    /// Both of these.
    BothMirrors,
    /// Mirroring at the diagonal from the top left to the bottom right.
    Diagonal,
    /// Everything: all mirrors and turns.
    Full,
}

impl Symmetry {
    pub const ALL: [Symmetry; 8] = [
        Self::Rotational,
        Self::QuarterTurn,
        Self::Horizontal,
        Self::Vertical,
        Self::BothMirrors,
        Self::Diagonal,
        Self::Full,
        Self::None,
    ];

    /// Stable name for settings and the command line.
    pub const fn code(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Rotational => "half-turn",
            Self::QuarterTurn => "quarter-turn",
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
            Self::BothMirrors => "both-mirrors",
            Self::Diagonal => "diagonal",
            Self::Full => "full",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.code() == code)
    }

    /// The changes that generate all others of this symmetry.
    fn generators(self) -> &'static [Change] {
        match self {
            Self::None => &[],
            Self::Rotational => &[|r, c| (8 - r, 8 - c)],
            Self::QuarterTurn => &[|r, c| (c, 8 - r)],
            Self::Horizontal => &[|r, c| (r, 8 - c)],
            Self::Vertical => &[|r, c| (8 - r, c)],
            Self::BothMirrors => &[|r, c| (r, 8 - c), |r, c| (8 - r, c)],
            Self::Diagonal => &[|r, c| (c, r)],
            Self::Full => &[|r, c| (c, 8 - r), |r, c| (r, 8 - c)],
        }
    }

    /// All cells that are given or empty together with `cell`.
    pub fn orbit(self, cell: Cell) -> CellSet {
        let mut orbit = CellSet::single(cell);
        loop {
            let mut next = orbit;
            for c in orbit.iter() {
                for change in self.generators() {
                    let (row, col) = change(row_of(c), col_of(c));
                    next.insert(cell_at(row, col));
                }
            }
            if next == orbit {
                return orbit;
            }
            orbit = next;
        }
    }
}

/// Fewest givens of a puzzle with a unique solution.
pub const MIN_GIVENS: u32 = 17;

/// Whether a puzzle with givens in exactly these cells could have a unique
/// solution. `false` is certain, `true` is not.
pub fn is_possible_pattern(pattern: CellSet) -> bool {
    // Two empty rows of a band could be swapped, as could columns.
    let swappable = |lines: Vec<Unit>| {
        lines
            .chunks(3)
            .any(|band| band.iter().filter(|line| !line.cells().intersects(pattern)).count() > 1)
    };
    pattern.len() >= MIN_GIVENS && !swappable(Unit::rows().collect()) && !swappable(Unit::cols().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orbits_partition_the_grid() {
        for symmetry in Symmetry::ALL {
            for c in 0..81 {
                let orbit = symmetry.orbit(c);
                assert!(orbit.contains(c));
                assert!(orbit.iter().all(|o| symmetry.orbit(o) == orbit), "{symmetry:?}");
            }
        }
    }

    #[test]
    fn orbits_have_the_expected_cells() {
        // r1c2 in each layout.
        let cells = |s: Symmetry| s.orbit(1).iter().collect::<Vec<_>>();
        assert_eq!(cells(Symmetry::None), [1]);
        assert_eq!(cells(Symmetry::Rotational), [1, 79]);
        assert_eq!(cells(Symmetry::QuarterTurn), [1, 17, 63, 79]);
        assert_eq!(cells(Symmetry::Horizontal), [1, 7]);
        assert_eq!(cells(Symmetry::Vertical), [1, 73]);
        assert_eq!(cells(Symmetry::BothMirrors), [1, 7, 73, 79]);
        assert_eq!(cells(Symmetry::Diagonal), [1, 9]);
        assert_eq!(cells(Symmetry::Full), [1, 7, 9, 17, 63, 71, 73, 79]);
        assert_eq!(cells(Symmetry::Full).len(), 8);
        assert_eq!(Symmetry::Full.orbit(40), CellSet::single(40));
    }

    #[test]
    fn codes_roundtrip() {
        for symmetry in Symmetry::ALL {
            assert_eq!(Symmetry::from_code(symmetry.code()), Some(symmetry));
        }
        assert_eq!(Symmetry::from_code("spiral"), None);
    }

    #[test]
    fn impossible_patterns_are_recognised() {
        assert!(is_possible_pattern(CellSet::ALL));
        assert!(!is_possible_pattern((0..16).collect()));
        // Rows 1 and 2 empty, then columns 4 and 6.
        assert!(!is_possible_pattern((18..81).collect()));
        assert!(!is_possible_pattern(
            (0..81).filter(|c| ![3, 5].contains(&col_of(*c))).collect()
        ));
        // Rows 1 and 4 are in different bands.
        assert!(is_possible_pattern(
            (0..81).filter(|c| ![0, 3].contains(&row_of(*c))).collect()
        ));
    }
}
