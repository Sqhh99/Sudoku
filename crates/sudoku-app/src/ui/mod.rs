//! GPUI views. [`app::SudokuApp`] is the root; the other modules add
//! rendering for one region of the window each.

pub mod app;
pub mod board;
mod board_settings;
mod cell_tab;
pub mod components;
mod files;
pub mod glass;
mod layout;
pub mod liquid;
pub mod motion;
mod overlays;
mod panel;
mod print;
mod puzzle_settings;
mod savepoints;
mod selection_outline;
mod solver_settings;
mod training;
