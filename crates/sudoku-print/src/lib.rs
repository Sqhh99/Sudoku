//! Pictures (PNG) and printable documents (PDF) of Sudoku puzzles.
//!
//! Everything is drawn as SVG first, see [`Drawing`], and then turned into
//! one of the two formats.

mod board;
mod document;
mod drawing;
mod output;

pub use board::{Palette, Position};
pub use document::{BookletOptions, Entry, PER_PAGE, booklet, puzzle_page, solution_path};
pub use drawing::{Drawing, Paper};
pub use output::Renderer;
