//! Templates: all ways to place a digit in the whole grid.
//!
//! A template is a set of nine cells, one in each row, column and box. Those
//! that fit the grid show where a digit must go (cells in every template) and
//! where it cannot go (cells in none).

use crate::step::{Collector, Role, Step};
use crate::technique::Technique;
use std::ops::ControlFlow;
use sudoku_core::{CellSet, Grid, Unit};

/// The cells that every remaining template of a digit has in common, and the
/// cells that any of them uses.
#[derive(Clone, Copy)]
struct Summary {
    common: CellSet,
    used: CellSet,
    count: usize,
}

/// The templates of each digit. Templates that take a cell which another digit
/// needs in all of its templates are dropped until nothing changes.
/// Returns `None` if a digit has no template left.
fn summaries(grid: &Grid) -> Option<Vec<Summary>> {
    let mut templates: Vec<Vec<CellSet>> = (1..=9u8)
        .map(|digit| {
            let allowed = grid.positions(digit) | placed(grid, digit);
            let mut out = Vec::new();
            extend(allowed, 0, CellSet::EMPTY, &mut out);
            out
        })
        .collect();
    loop {
        if templates.iter().any(Vec::is_empty) {
            return None;
        }
        let summaries: Vec<Summary> = templates
            .iter()
            .map(|list| Summary {
                common: list.iter().fold(CellSet::ALL, |acc, &t| acc & t),
                used: list.iter().fold(CellSet::EMPTY, |acc, &t| acc | t),
                count: list.len(),
            })
            .collect();
        let mut changed = false;
        for (i, list) in templates.iter_mut().enumerate() {
            let taken = (0..9)
                .filter(|&k| k != i)
                .fold(CellSet::EMPTY, |acc, k| acc | summaries[k].common);
            let before = list.len();
            list.retain(|t| !t.intersects(taken));
            changed |= list.len() != before;
        }
        if !changed {
            return Some(summaries);
        }
    }
}

fn placed(grid: &Grid, digit: u8) -> CellSet {
    (0..81u8).filter(|&c| grid.value(c) == digit).collect()
}

/// Adds every template that extends `cells` from `row` down. Placed digits
/// leave no other position in their units, so they need no special care.
fn extend(allowed: CellSet, row: u8, cells: CellSet, out: &mut Vec<CellSet>) {
    if row == 9 {
        out.push(cells);
        return;
    }
    for c in (allowed & Unit::row(row).cells()).iter() {
        if !CellSet::single(c).common_peers().intersects(cells) {
            extend(allowed, row + 1, cells | CellSet::single(c), out);
        }
    }
}

fn step(grid: &Grid, technique: Technique, digit: u8, summary: Summary) -> Step {
    let mut step = Step::new(technique).with_description(format!("{digit} ×{}", summary.count));
    for c in (grid.positions(digit) & summary.used).iter() {
        let role = if summary.common.contains(c) {
            Role::Primary
        } else {
            Role::Secondary
        };
        step.highlight(c, digit, role);
    }
    step
}

/// Places a digit in the cells that all of its templates share.
pub fn template_set(grid: &Grid, out: &mut Collector) -> ControlFlow<()> {
    for (digit, summary) in (1..=9u8).zip(summaries(grid).unwrap_or_default()) {
        let mut found = step(grid, Technique::TemplateSet, digit, summary);
        for c in (summary.common & grid.empty_cells()).iter() {
            found = found.place(c, digit);
        }
        out.add(found)?;
    }
    ControlFlow::Continue(())
}

/// Removes a digit from the cells that none of its templates uses.
pub fn template_delete(grid: &Grid, out: &mut Collector) -> ControlFlow<()> {
    for (digit, summary) in (1..=9u8).zip(summaries(grid).unwrap_or_default()) {
        let mut found = step(grid, Technique::TemplateDelete, digit, summary);
        for c in (grid.positions(digit) - summary.used).iter() {
            found.eliminate(c, digit);
        }
        out.add(found)?;
    }
    ControlFlow::Continue(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_grid_has_46656_templates_per_digit() {
        let mut out = Vec::new();
        extend(CellSet::ALL, 0, CellSet::EMPTY, &mut out);
        assert_eq!(out.len(), 46_656);
    }
}
