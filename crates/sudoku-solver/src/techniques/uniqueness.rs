//! Uniqueness techniques: Unique Rectangles (types 1–6), Hidden Rectangle,
//! Avoidable Rectangles (types 1, 2) and BUG+1. They assume the puzzle has
//! exactly one solution.

use crate::step::{Collector, Role, Step};
use crate::technique::Technique;
use std::ops::ControlFlow;
use sudoku_core::{CellSet, DigitSet, Grid, Unit, box_of, cell_at, cell_name, col_of, common_units, row_of};

/// A candidate deadly pattern: four empty cells in two rows, two columns
/// and two boxes that could all hold the digits `a` and `b` if only the
/// placed digits counted. Candidates that are already eliminated may be
/// missing: the pattern would still have two solutions.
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
                    let common = cells.iter().fold(DigitSet::ALL, |acc, &c| acc & grid.allowed_digits(c));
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

/// Eliminates those of `digits` that `cell` still has as candidates.
fn eliminate_present(grid: &Grid, step: &mut Step, cell: u8, digits: DigitSet) {
    for d in grid.candidates(cell).intersection(digits).iter() {
        step.eliminate(cell, d);
    }
}

/// Whether `digit` still has to go into `unit`, and only into `cells`.
fn confined(grid: &Grid, digit: u8, unit: Unit, cells: CellSet) -> bool {
    let positions = grid.positions_in(digit, unit);
    !positions.is_empty() && positions.is_subset_of(cells)
}

pub fn unique_rectangle(grid: &Grid, wanted: Technique, out: &mut Collector) -> ControlFlow<()> {
    for rect in rectangles(grid) {
        let ab = DigitSet::from_iter([rect.a, rect.b]);
        let extra_cells: Vec<u8> = rect
            .cells
            .iter()
            .copied()
            .filter(|&c| grid.candidates(c) != ab)
            .collect();
        match (wanted, extra_cells.len()) {
            (Technique::UniqueRectangle1, 1) => {
                let target = extra_cells[0];
                let mut step = ur_step(grid, wanted, &rect, "");
                eliminate_present(grid, &mut step, target, ab);
                out.add(step)?;
            }
            (Technique::UniqueRectangle2 | Technique::UniqueRectangle5, 2 | 3) => {
                let extras = extra_cells
                    .iter()
                    .fold(DigitSet::EMPTY, |acc, &c| acc | grid.candidates(c).difference(ab));
                if extras.len() != 1 {
                    continue;
                }
                let set: CellSet = extra_cells.iter().copied().collect();
                let is_side = extra_cells.len() == 2 && common_units(set).iter().any(|u| u.is_line());
                let technique = if is_side {
                    Technique::UniqueRectangle2
                } else {
                    Technique::UniqueRectangle5
                };
                if technique != wanted {
                    continue;
                }
                let c = extras.first().unwrap_or_default();
                let targets = set.common_peers() & grid.positions(c);
                if targets.is_empty() {
                    continue;
                }
                let mut step = ur_step(grid, technique, &rect, &format!(" (+{c})"));
                for &e in extra_cells.iter().filter(|&&e| grid.has_candidate(e, c)) {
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
                        if !confined(grid, strong, unit, set) {
                            continue;
                        }
                        let mut step = ur_step(grid, wanted, &rect, &format!(" ({strong} {unit})"));
                        for &e in &extra_cells {
                            eliminate_present(grid, &mut step, e, DigitSet::single(weak));
                        }
                        step.base_units.push(unit);
                        out.add(step)?;
                    }
                }
            }
            (Technique::UniqueRectangle3, 2) => {
                ur_type3(grid, &rect, &extra_cells, out)?;
            }
            (Technique::UniqueRectangle6, 2) => {
                ur_type6(grid, &rect, &extra_cells, out)?;
            }
            _ => {}
        }
    }
    ControlFlow::Continue(())
}

/// Type 3: the two roof cells' extra digits act as one "virtual cell" that
/// forms a naked subset with other cells of a unit containing both roofs.
fn ur_type3(grid: &Grid, rect: &Rectangle, roofs: &[u8], out: &mut Collector) -> ControlFlow<()> {
    let ab = DigitSet::from_iter([rect.a, rect.b]);
    let roof_set: CellSet = roofs.iter().copied().collect();
    let extras = roofs
        .iter()
        .fold(DigitSet::EMPTY, |acc, &c| acc | grid.candidates(c).difference(ab));
    for unit in common_units(roof_set) {
        let others: Vec<u8> = (unit.cells() & (grid.empty_cells() - roof_set)).iter().collect();
        for size in 1..others.len() {
            let mut found = Ok(());
            let _ = crate::util::for_each_combination(&others, size, &mut |subset| {
                let digits = subset.iter().fold(extras, |acc, &c| acc | grid.candidates(c));
                if digits.len() as usize != size + 1 {
                    return ControlFlow::Continue(());
                }
                let locked: CellSet = subset.iter().copied().collect::<CellSet>() | roof_set;
                let mut step = ur_step(
                    grid,
                    Technique::UniqueRectangle3,
                    rect,
                    &format!(" ({} {})", crate::step::digits_text(digits), unit),
                );
                for &c in subset {
                    for d in grid.candidates(c).iter() {
                        step.highlight(c, d, Role::Secondary);
                    }
                }
                for &c in roofs {
                    for d in grid.candidates(c).difference(ab).iter() {
                        step.highlight(c, d, Role::Secondary);
                    }
                }
                for c in (unit.cells() - locked).iter() {
                    for d in grid.candidates(c).intersection(digits).iter() {
                        step.eliminate(c, d);
                    }
                }
                step.base_units.push(unit);
                if out.add(step).is_break() {
                    found = Err(());
                    return ControlFlow::Break(());
                }
                ControlFlow::Continue(())
            });
            if found.is_err() {
                return ControlFlow::Break(());
            }
        }
    }
    ControlFlow::Continue(())
}

/// Type 6: the extra cells are diagonal and one UR digit forms an X-Wing on
/// the rectangle's rows (or columns); that digit must then sit in the two
/// bivalue corners, so the extra cells lose it.
fn ur_type6(grid: &Grid, rect: &Rectangle, extras: &[u8], out: &mut Collector) -> ControlFlow<()> {
    let (e1, e2) = (extras[0], extras[1]);
    if row_of(e1) == row_of(e2) || col_of(e1) == col_of(e2) {
        return ControlFlow::Continue(()); // not diagonal
    }
    let corners = CellSet::from_iter(rect.cells);
    let rows = [Unit::row(row_of(rect.cells[0])), Unit::row(row_of(rect.cells[3]))];
    let cols = [Unit::col(col_of(rect.cells[0])), Unit::col(col_of(rect.cells[3]))];
    for digit in [rect.a, rect.b] {
        let x_wing = |units: &[Unit; 2]| units.iter().all(|&u| confined(grid, digit, u, corners));
        let lines = if x_wing(&rows) {
            rows
        } else if x_wing(&cols) {
            cols
        } else {
            continue;
        };
        let mut step = ur_step(grid, Technique::UniqueRectangle6, rect, &format!(" ({digit} X-Wing)"));
        for cell in [e1, e2] {
            eliminate_present(grid, &mut step, cell, DigitSet::single(digit));
        }
        step.base_units = lines.to_vec();
        out.add(step)?;
    }
    ControlFlow::Continue(())
}

/// Avoidable Rectangles: like Unique Rectangles, but some corners are
/// already solved (not given). Corners on a diagonal must hold the same
/// digit in a deadly pattern, which fixes the value each open corner would
/// need to complete it.
pub fn avoidable_rectangle(grid: &Grid, wanted: Technique, out: &mut Collector) -> ControlFlow<()> {
    for r1 in 0..9u8 {
        for r2 in r1 + 1..9 {
            for c1 in 0..9u8 {
                for c2 in c1 + 1..9 {
                    let cells = [cell_at(r1, c1), cell_at(r1, c2), cell_at(r2, c1), cell_at(r2, c2)];
                    let boxes: DigitSet = cells.iter().map(|&c| box_of(c) + 1).collect();
                    if boxes.len() != 2 || cells.iter().any(|&c| grid.is_given(c)) {
                        continue;
                    }
                    let solved = cells.iter().filter(|&&c| grid.value(c) != 0).count();
                    if !(2..=3).contains(&solved) {
                        continue;
                    }
                    // Corners 0/3 and 1/2 are diagonal and must be equal.
                    let pair = |i: usize, j: usize| {
                        let (v, w) = (grid.value(cells[i]), grid.value(cells[j]));
                        match (v, w) {
                            (0, 0) => Some(0),
                            (0, x) | (x, 0) => Some(x),
                            (x, y) if x == y => Some(x),
                            _ => None,
                        }
                    };
                    let (Some(x), Some(y)) = (pair(0, 3), pair(1, 2)) else {
                        continue;
                    };
                    if x == 0 || y == 0 || x == y {
                        continue;
                    }
                    let needed = |i: usize| if i == 0 || i == 3 { x } else { y };
                    let open: Vec<usize> = (0..4).filter(|&i| grid.value(cells[i]) == 0).collect();
                    let technique = if open.len() == 1 {
                        Technique::AvoidableRectangle1
                    } else {
                        Technique::AvoidableRectangle2
                    };
                    if technique != wanted {
                        continue;
                    }
                    let mut step = Step::new(technique);
                    if let [i] = open[..] {
                        if grid.has_candidate(cells[i], needed(i)) {
                            step.eliminate(cells[i], needed(i));
                        }
                    } else {
                        // Both open corners must be {needed, z} with the same z.
                        let rest: Vec<DigitSet> = open
                            .iter()
                            .map(|&i| grid.candidates(cells[i]).difference(DigitSet::single(needed(i))))
                            .collect();
                        let ok = open
                            .iter()
                            .all(|&i| grid.candidates(cells[i]).len() == 2 && grid.has_candidate(cells[i], needed(i)))
                            && rest[0] == rest[1];
                        if !ok {
                            continue;
                        }
                        let z = rest[0].first().unwrap_or_default();
                        let pair_set = CellSet::from_iter(open.iter().map(|&i| cells[i]));
                        for t in (pair_set.common_peers() & grid.positions(z)).iter() {
                            step.eliminate(t, z);
                        }
                        for &i in &open {
                            step.highlight(cells[i], z, Role::Secondary);
                        }
                    }
                    if !step.is_productive() {
                        continue;
                    }
                    let mut sorted = cells.to_vec();
                    sorted.sort_unstable();
                    step.description = format!(
                        "{}/{} {}",
                        x.min(y),
                        x.max(y),
                        sorted.iter().map(|&c| cell_name(c)).collect::<Vec<_>>().join(",")
                    );
                    for &i in &open {
                        step.highlight(cells[i], needed(i), Role::Primary);
                    }
                    out.add(step)?;
                }
            }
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
                if !confined(grid, strong, Unit::row(row_of(y)), row_pair)
                    || !confined(grid, strong, Unit::col(col_of(y)), col_pair)
                {
                    continue;
                }
                let mut step = ur_step(grid, Technique::HiddenRectangle, &rect, &format!(" ({strong})"));
                eliminate_present(grid, &mut step, y, DigitSet::single(weak));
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
    let Some(cell) = odd else {
        return ControlFlow::Continue(());
    };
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
    let Some(digit) = digit else {
        return ControlFlow::Continue(());
    };
    let mut step = Step::new(Technique::BugPlusOne)
        .place(cell, digit)
        .with_description(format!("{}={}", cell_name(cell), digit));
    step.highlight(cell, digit, Role::Primary);
    out.add(step)
}
