//! Human-style Sudoku solver.
//!
//! The solver knows the techniques listed in [`Technique`]: singles,
//! intersections, subsets, fish, single-digit patterns, wings, uniqueness,
//! colouring, chains, almost locked sets and forcing chains. Each deduction
//! is a [`Step`] carrying enough information for a UI to highlight and
//! explain it. [`Solver::solve`] applies steps until the puzzle is solved
//! and rates it HoDoKu-style.

pub mod backdoor;
pub mod config;
pub mod solver;
pub mod step;
pub mod technique;
mod techniques;
mod util;

pub use backdoor::{BackdoorKind, MAX_BACKDOOR_SIZE, find_backdoors};
pub use config::{Limit, Limits, Rule, SolverConfig};
pub use solver::{SolveResult, Solver};
pub use step::{Collector, Link, Node, Role, Step};
pub use technique::{Category, Difficulty, Technique};
