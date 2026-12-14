//! Core Sudoku data model shared by the solver, the generator and the app.
//!
//! * [`sets`] – bit sets for digits and cells.
//! * [`units`] – grid geometry (rows, columns, boxes, peers).
//! * [`grid`] – the [`Grid`] holding values, givens and candidates.
//! * [`brute_force`] – a fast backtracking solver for validation.

pub mod brute_force;
pub mod grid;
pub mod sets;
pub mod units;

pub use brute_force::Solutions;
pub use grid::{Candidate, Grid, ParseError};
pub use sets::{CellSet, DigitSet};
pub use units::{
    Cell, Unit, UnitKind, box_of, cell_at, cell_name, col_of, common_units, peers, row_of, sees, units_of,
};
