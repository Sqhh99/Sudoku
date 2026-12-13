//! Naked and hidden subsets (pairs, triples, quadruples) and locked
//! pairs/triples.

use crate::step::{Collector, Role, Step, compress_cells, digits_text};
use crate::technique::Technique;
use crate::util::for_each_combination;
use std::ops::ControlFlow;
use sudoku_core::{CellSet, DigitSet, Grid, Unit, common_units};

/// Finds naked subsets of `size` cells. `locked` selects whether to report
/// subsets confined to a box-line intersection (Locked Pair/Triple) or the
/// ordinary ones (Naked Pair/Triple/Quadruple).
pub fn naked(grid: &Grid, size: usize, locked: bool, out: &mut Collector) -> ControlFlow<()> {
    let technique = match (size, locked) {
        (2, true) => Technique::LockedPair,
        (3, true) => Technique::LockedTriple,
        (2, false) => Technique::NakedPair,
        (3, false) => Technique::NakedTriple,
        (4, false) => Technique::NakedQuadruple,
        _ => return ControlFlow::Continue(()),
    };
    for unit in Unit::all() {
        let cells: Vec<u8> = unit
            .cells()
            .iter()
            .filter(|&c| grid.value(c) == 0 && (2..=size as u32).contains(&grid.candidates(c).len()))
            .collect();
        for_each_combination(&cells, size, &mut |combo| {
            let digits = combo.iter().fold(DigitSet::EMPTY, |acc, &c| acc | grid.candidates(c));
            if digits.len() as usize != size {
                return ControlFlow::Continue(());
            }
            let set: CellSet = combo.iter().copied().collect();
            let units = common_units(set);
            let is_locked = size <= 3 && units.len() == 2;
            if is_locked != locked {
                return ControlFlow::Continue(());
            }
            // A locked subset is found once per unit; only report it from its
            // first common unit so that the eliminations cover both units.
            if locked && units[0] != unit {
                return ControlFlow::Continue(());
            }
            let mut step = Step::new(technique).with_description(format!(
                "{} {}",
                digits_text(digits),
                compress_cells(combo)
            ));
            for &c in combo {
                for d in grid.candidates(c).iter() {
                    step.highlight(c, d, Role::Primary);
                }
            }
            let scope: Vec<Unit> = if locked { units } else { vec![unit] };
            for u in &scope {
                for c in (u.cells() - set).iter() {
                    for d in grid.candidates(c).intersection(digits).iter() {
                        step.eliminate(c, d);
                    }
                }
            }
            step.base_units = scope;
            out.add(step)
        })?;
    }
    ControlFlow::Continue(())
}

/// Finds hidden subsets: `size` digits that fit in only `size` cells of a
/// unit, so those cells can hold nothing else.
pub fn hidden(grid: &Grid, size: usize, out: &mut Collector) -> ControlFlow<()> {
    let technique = match size {
        2 => Technique::HiddenPair,
        3 => Technique::HiddenTriple,
        4 => Technique::HiddenQuadruple,
        _ => return ControlFlow::Continue(()),
    };
    for unit in Unit::all() {
        let empty = unit.cells() & grid.empty_cells();
        if empty.len() as usize <= size {
            continue;
        }
        let digits: Vec<u8> = (1..=9u8)
            .filter(|&d| (2..=size as u32).contains(&grid.positions_in(d, unit).len()))
            .collect();
        for_each_combination(&digits, size, &mut |combo| {
            let cells = combo.iter().fold(CellSet::EMPTY, |acc, &d| acc | grid.positions_in(d, unit));
            if cells.len() as usize != size {
                return ControlFlow::Continue(());
            }
            let subset: DigitSet = combo.iter().copied().collect();
            let cell_list: Vec<u8> = cells.iter().collect();
            let mut step = Step::new(technique).with_description(format!(
                "{} {}",
                digits_text(subset),
                compress_cells(&cell_list)
            ));
            for c in cells.iter() {
                for d in grid.candidates(c).iter() {
                    if subset.contains(d) {
                        step.highlight(c, d, Role::Primary);
                    } else {
                        step.eliminate(c, d);
                    }
                }
            }
            step.base_units.push(unit);
            out.add(step)
        })?;
    }
    ControlFlow::Continue(())
}
