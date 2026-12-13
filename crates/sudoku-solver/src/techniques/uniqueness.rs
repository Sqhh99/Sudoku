//! Uniqueness techniques: Unique Rectangles (types 1, 2, 4, 5), Hidden
//! Rectangle and BUG+1. They assume the puzzle has exactly one solution.

use crate::step::{Collector, Role, Step};
use crate::technique::Technique;
use std::ops::ControlFlow;
use sudoku_core::{CellSet, DigitSet, Grid, Unit, box_of, cell_at, cell_name, col_of, common_units, row_of};

/// A candidate deadly pattern: four empty cells in two rows, two columns
/// and two boxes, all containing the digits `a` and `b`.
struct Rectangle {
    cells: [u8; 4],
    a: u8,
    b: u8,
}

fn rectangles(grid: &Grid) -> Vec<Rectangle> {
    let mut out = Vec::new();
    for r1 in 0..9u8 {
        for r2 in r1 + 1..9 {
            for c1 in 0..9u8 {
                for c2 in c1 + 1..9 {
                    // Cells in order: r1c1, r1c2, r2c1, r2c2 (0 and 3 are diagonal).
                    let cells = [cell_at(r1, c1), cell_at(r1, c2), cell_at(r2, c1), cell_at(r2, c2)];
                    if cells.iter().any(|&c| grid.value(c) != 0) {
                        continue;
                    }
                    let boxes: DigitSet = cells.iter().map(|&c| box_of(c) + 1).collect();
                    if boxes.len() != 2 {
                        continue;
                    }
                    let common = cells.iter().fold(DigitSet::ALL, |acc, &c| acc & grid.candidates(c));
                    let digits: Vec<u8> = common.iter().collect();
                    for (i, &a) in digits.iter().enumerate() {
                        for &b in &digits[i + 1..] {
                            out.push(Rectangle { cells, a, b });
                        }
                    }
                }
            }
        }
    }
    out
}

fn ur_step(grid: &Grid, technique: Technique, rect: &Rectangle, extra: &str) -> Step {
    let mut cells = rect.cells.to_vec();
    cells.sort_unstable();
    let mut step = Step::new(technique).with_description(format!(
        "{}/{} {}{}",
        rect.a,
        rect.b,
        cells.iter().map(|&c| cell_name(c)).collect::<Vec<_>>().join(","),
        extra
    ));
    for &c in &rect.cells {
        for d in [rect.a, rect.b] {
            if grid.has_candidate(c, d) {
                step.highlight(c, d, Role::Primary);
            }
        }
    }
    step
}

pub fn unique_rectangle(grid: &Grid, wanted: Technique, out: &mut Collector) -> ControlFlow<()> {
    for rect in rectangles(grid) {
        let ab = DigitSet::from_iter([rect.a, rect.b]);
        let extra_cells: Vec<u8> =
            rect.cells.iter().copied().filter(|&c| grid.candidates(c) != ab).collect();
        match (wanted, extra_cells.len()) {
            (Technique::UniqueRectangle1, 1) => {
                let target = extra_cells[0];
                let mut step = ur_step(grid, wanted, &rect, "");
                step.eliminate(target, rect.a);
                step.eliminate(target, rect.b);
                out.add(step)?;
            }
            (Technique::UniqueRectangle2 | Technique::UniqueRectangle5, 2 | 3) => {
                let extras = extra_cells
                    .iter()
                    .fold(DigitSet::EMPTY, |acc, &c| acc | grid.candidates(c).difference(ab));
                if extras.len() != 1 || extra_cells.iter().any(|&c| grid.candidates(c).len() != 3) {
                    continue;
                }
                let set: CellSet = extra_cells.iter().copied().collect();
                let is_side = extra_cells.len() == 2
                    && common_units(set).iter().any(|u| u.is_line());
                let technique =
                    if is_side { Technique::UniqueRectangle2 } else { Technique::UniqueRectangle5 };
                if technique != wanted {
                    continue;
                }
                let c = extras.first().unwrap_or_default();
                let targets = set.common_peers() & grid.positions(c);
                if targets.is_empty() {
                    continue;
                }
                let mut step = ur_step(grid, technique, &rect, &format!(" (+{c})"));
                for &e in &extra_cells {
                    step.highlight(e, c, Role::Secondary);
                }
                for t in targets.iter() {
                    step.eliminate(t, c);
                }
                out.add(step)?;
            }
            (Technique::UniqueRectangle4, 2) => {
                let set: CellSet = extra_cells.iter().copied().collect();
                for unit in common_units(set) {
                    for (strong, weak) in [(rect.a, rect.b), (rect.b, rect.a)] {
                        if grid.positions_in(strong, unit) != set {
                            continue;
                        }
                        let mut step = ur_step(
                            grid,
                            wanted,
                            &rect,
                            &format!(" ({strong} {unit})"),
                        );
                        for &e in &extra_cells {
                            step.eliminate(e, weak);
                        }
                        step.base_units.push(unit);
                        out.add(step)?;
                    }
                }
            }
            _ => {}
        }
    }
    ControlFlow::Continue(())
}

pub fn hidden_rectangle(grid: &Grid, out: &mut Collector) -> ControlFlow<()> {
    for rect in rectangles(grid) {
        let ab = DigitSet::from_iter([rect.a, rect.b]);
        // Corner i is diagonal to corner 3 - i.
        for i in 0..4 {
            let (x, y) = (rect.cells[i], rect.cells[3 - i]);
            if grid.candidates(x) != ab {
                continue;
            }
            let row_pair = CellSet::from_iter(rect.cells.iter().copied().filter(|&c| row_of(c) == row_of(y)));
            let col_pair = CellSet::from_iter(rect.cells.iter().copied().filter(|&c| col_of(c) == col_of(y)));
            for (strong, weak) in [(rect.a, rect.b), (rect.b, rect.a)] {
                if grid.positions_in(strong, Unit::row(row_of(y))) != row_pair
                    || grid.positions_in(strong, Unit::col(col_of(y))) != col_pair
                {
                    continue;
                }
                let mut step = ur_step(grid, Technique::HiddenRectangle, &rect, &format!(" ({strong})"));
                step.eliminate(y, weak);
                step.base_units = vec![Unit::row(row_of(y)), Unit::col(col_of(y))];
                out.add(step)?;
            }
        }
    }
    ControlFlow::Continue(())
}

/// Bivalue Universal Grave + 1: if every empty cell but one has exactly two
/// candidates, the odd cell must take the digit that appears three times in
/// its units.
pub fn bug_plus_one(grid: &Grid, out: &mut Collector) -> ControlFlow<()> {
    let mut odd = None;
    for c in 0..81u8 {
        if grid.value(c) != 0 {
            continue;
        }
        match grid.candidates(c).len() {
            2 => {}
            3 if odd.is_none() => odd = Some(c),
            _ => return ControlFlow::Continue(()),
        }
    }
    let Some(cell) = odd else { return ControlFlow::Continue(()) };
    // The extra digit is the one whose removal leaves a true BUG: every
    // remaining candidate then appears exactly twice in each of its units.
    let is_bug_without = |extra: u8| {
        Unit::all().all(|u| {
            (1..=9u8).all(|d| {
                let mut n = grid.positions_in(d, u).len();
                if d == extra && u.cells().contains(cell) {
                    n -= 1;
                }
                n == 0 || n == 2
            })
        })
    };
    let digit = grid.candidates(cell).iter().find(|&d| is_bug_without(d));
    let Some(digit) = digit else { return ControlFlow::Continue(()) };
    let mut step = Step::new(Technique::BugPlusOne).place(cell, digit).with_description(format!(
        "{}={}",
        cell_name(cell),
        digit
    ));
    step.highlight(cell, digit, Role::Primary);
    out.add(step)
}
