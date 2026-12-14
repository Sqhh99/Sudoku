//! Locked Candidates: pointing (box → line) and claiming (line → box).

use crate::step::{Collector, Role, Step, compress_cells};
use crate::technique::Technique;
use std::ops::ControlFlow;
use sudoku_core::{Grid, Unit, box_of, col_of, row_of};

/// Pointing: inside a box, a digit is confined to one row or column, so it
/// can be removed from the rest of that line.
pub fn pointing(grid: &Grid, out: &mut Collector) -> ControlFlow<()> {
    for bx in Unit::boxes() {
        for digit in 1..=9u8 {
            let places = grid.positions_in(digit, bx);
            if places.len() < 2 {
                continue;
            }
            let first = places.first().unwrap_or_default();
            let line = if places.iter().all(|c| row_of(c) == row_of(first)) {
                Unit::row(row_of(first))
            } else if places.iter().all(|c| col_of(c) == col_of(first)) {
                Unit::col(col_of(first))
            } else {
                continue;
            };
            let targets = grid.positions_in(digit, line) - bx.cells();
            if targets.is_empty() {
                continue;
            }
            out.add(locked_step(
                Technique::LockedCandidatesPointing,
                digit,
                places,
                targets,
                bx,
                line,
            ))?;
        }
    }
    ControlFlow::Continue(())
}

/// Claiming: inside a row or column, a digit is confined to one box, so it
/// can be removed from the rest of that box.
pub fn claiming(grid: &Grid, out: &mut Collector) -> ControlFlow<()> {
    for line in Unit::rows().chain(Unit::cols()) {
        for digit in 1..=9u8 {
            let places = grid.positions_in(digit, line);
            if places.len() < 2 {
                continue;
            }
            let b = box_of(places.first().unwrap_or_default());
            if !places.iter().all(|c| box_of(c) == b) {
                continue;
            }
            let bx = Unit::boxed(b);
            let targets = grid.positions_in(digit, bx) - line.cells();
            if targets.is_empty() {
                continue;
            }
            out.add(locked_step(
                Technique::LockedCandidatesClaiming,
                digit,
                places,
                targets,
                line,
                bx,
            ))?;
        }
    }
    ControlFlow::Continue(())
}

fn locked_step(
    technique: Technique,
    digit: u8,
    places: sudoku_core::CellSet,
    targets: sudoku_core::CellSet,
    base: Unit,
    cover: Unit,
) -> Step {
    let cells: Vec<u8> = places.iter().collect();
    let mut step =
        Step::new(technique).with_description(format!("{} {} → {} ({})", digit, base, cover, compress_cells(&cells)));
    for c in places.iter() {
        step.highlight(c, digit, Role::Primary);
    }
    for c in targets.iter() {
        step.eliminate(c, digit);
    }
    step.base_units.push(base);
    step.cover_units.push(cover);
    step
}
