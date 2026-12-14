//! Geometry of the 9x9 grid: rows, columns, boxes and peers.

use crate::sets::CellSet;
use std::fmt;

/// Index of a cell, `0..81`, row-major.
pub type Cell = u8;

#[inline]
pub const fn row_of(cell: Cell) -> u8 {
    cell / 9
}

#[inline]
pub const fn col_of(cell: Cell) -> u8 {
    cell % 9
}

#[inline]
pub const fn box_of(cell: Cell) -> u8 {
    (cell / 27) * 3 + (cell % 9) / 3
}

#[inline]
pub const fn cell_at(row: u8, col: u8) -> Cell {
    row * 9 + col
}

/// Human-readable cell name, e.g. `r1c5`.
pub fn cell_name(cell: Cell) -> String {
    format!("r{}c{}", row_of(cell) + 1, col_of(cell) + 1)
}

/// The kind of a house (unit).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum UnitKind {
    Row,
    Col,
    Box,
}

/// A house: one of the 27 rows, columns or boxes.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Unit {
    pub kind: UnitKind,
    pub index: u8,
}

impl Unit {
    pub const fn row(index: u8) -> Self {
        Self {
            kind: UnitKind::Row,
            index,
        }
    }
    pub const fn col(index: u8) -> Self {
        Self {
            kind: UnitKind::Col,
            index,
        }
    }
    pub const fn boxed(index: u8) -> Self {
        Self {
            kind: UnitKind::Box,
            index,
        }
    }

    /// Dense id `0..27`: rows 0..9, columns 9..18, boxes 18..27.
    pub const fn id(self) -> usize {
        let base = match self.kind {
            UnitKind::Row => 0,
            UnitKind::Col => 9,
            UnitKind::Box => 18,
        };
        base + self.index as usize
    }

    pub const fn from_id(id: usize) -> Self {
        let index = (id % 9) as u8;
        match id / 9 {
            0 => Self::row(index),
            1 => Self::col(index),
            _ => Self::boxed(index),
        }
    }

    #[inline]
    pub fn cells(self) -> CellSet {
        UNIT_CELLS[self.id()]
    }

    /// The cells of the unit in their natural order.
    pub fn cell_list(self) -> [Cell; 9] {
        let mut out = [0u8; 9];
        for (i, slot) in out.iter_mut().enumerate() {
            let i = i as u8;
            *slot = match self.kind {
                UnitKind::Row => cell_at(self.index, i),
                UnitKind::Col => cell_at(i, self.index),
                UnitKind::Box => cell_at((self.index / 3) * 3 + i / 3, (self.index % 3) * 3 + i % 3),
            };
        }
        out
    }

    pub fn all() -> impl Iterator<Item = Unit> {
        (0..27).map(Unit::from_id)
    }

    pub fn rows() -> impl Iterator<Item = Unit> {
        (0..9).map(Unit::row)
    }

    pub fn cols() -> impl Iterator<Item = Unit> {
        (0..9).map(Unit::col)
    }

    pub fn boxes() -> impl Iterator<Item = Unit> {
        (0..9).map(Unit::boxed)
    }

    /// Whether this is a row or a column.
    pub const fn is_line(self) -> bool {
        !matches!(self.kind, UnitKind::Box)
    }
}

impl fmt::Display for Unit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let prefix = match self.kind {
            UnitKind::Row => "r",
            UnitKind::Col => "c",
            UnitKind::Box => "b",
        };
        write!(f, "{prefix}{}", self.index + 1)
    }
}

impl fmt::Debug for Unit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

/// The three units containing a cell: row, column, box.
pub const fn units_of(cell: Cell) -> [Unit; 3] {
    [
        Unit::row(row_of(cell)),
        Unit::col(col_of(cell)),
        Unit::boxed(box_of(cell)),
    ]
}

const fn build_unit_cells() -> [CellSet; 27] {
    let mut out = [CellSet::EMPTY; 27];
    let mut cell = 0u8;
    while cell < 81 {
        let r = row_of(cell) as usize;
        let c = col_of(cell) as usize;
        let b = box_of(cell) as usize;
        out[r] = out[r].union(CellSet::single(cell));
        out[9 + c] = out[9 + c].union(CellSet::single(cell));
        out[18 + b] = out[18 + b].union(CellSet::single(cell));
        cell += 1;
    }
    out
}

const fn build_peers() -> [CellSet; 81] {
    let units = build_unit_cells();
    let mut out = [CellSet::EMPTY; 81];
    let mut cell = 0u8;
    while cell < 81 {
        let set = units[row_of(cell) as usize]
            .union(units[9 + col_of(cell) as usize])
            .union(units[18 + box_of(cell) as usize]);
        out[cell as usize] = set.difference(CellSet::single(cell));
        cell += 1;
    }
    out
}

/// Cells of every unit, indexed by [`Unit::id`].
pub static UNIT_CELLS: [CellSet; 27] = build_unit_cells();
static PEERS: [CellSet; 81] = build_peers();

/// The 20 cells sharing a unit with `cell`.
#[inline]
pub fn peers(cell: Cell) -> CellSet {
    PEERS[cell as usize]
}

#[inline]
pub fn sees(a: Cell, b: Cell) -> bool {
    a != b && PEERS[a as usize].contains(b)
}

/// Units (other than none) that contain every cell of `cells`.
pub fn common_units(cells: CellSet) -> Vec<Unit> {
    Unit::all()
        .filter(|u| !cells.is_empty() && cells.is_subset_of(u.cells()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn geometry() {
        assert_eq!(box_of(cell_at(4, 4)), 4);
        assert_eq!(box_of(cell_at(8, 0)), 6);
        assert_eq!(peers(0).len(), 20);
        for u in Unit::all() {
            assert_eq!(u.cells().len(), 9);
            assert_eq!(Unit::from_id(u.id()), u);
            let list: CellSet = u.cell_list().into_iter().collect();
            assert_eq!(list, u.cells());
        }
        assert!(!sees(0, 80));
        assert!(sees(0, 10));
    }
}
