//! Full House, Naked Single and Hidden Single.

use crate::step::{Collector, Role, Step};
use crate::technique::Technique;
use std::ops::ControlFlow;
use sudoku_core::{DigitSet, Grid, Unit, cell_name};

pub fn full_house(grid: &Grid, out: &mut Collector) -> ControlFlow<()> {
    for unit in Unit::all() {
        let empty = unit.cells() & grid.empty_cells();
        if empty.len() != 1 {
            continue;
        }
        let cell = empty.first().unwrap_or_default();
        let used: DigitSet = unit.cells().iter().map(|c| grid.value(c)).filter(|&v| v != 0).collect();
        let Some(digit) = DigitSet::ALL.difference(used).first() else { continue };
        if !grid.has_candidate(cell, digit) {
            continue;
        }
        let mut step = Step::new(Technique::FullHouse)
            .place(cell, digit)
            .with_description(format!("{}={} ({})", cell_name(cell), digit, unit));
        step.highlight(cell, digit, Role::Primary);
        step.base_units.push(unit);
        out.add(step)?;
    }
    ControlFlow::Continue(())
}

pub fn naked_single(grid: &Grid, out: &mut Collector) -> ControlFlow<()> {
    for cell in 0..81u8 {
        let cands = grid.candidates(cell);
        if grid.value(cell) == 0 && cands.len() == 1 {
            let digit = cands.first().unwrap_or_default();
            let mut step = Step::new(Technique::NakedSingle)
                .place(cell, digit)
                .with_description(format!("{}={}", cell_name(cell), digit));
            step.highlight(cell, digit, Role::Primary);
            out.add(step)?;
        }
    }
    ControlFlow::Continue(())
}

pub fn hidden_single(grid: &Grid, out: &mut Collector) -> ControlFlow<()> {
    // Boxes first: they are what human solvers scan for most naturally.
    for unit in Unit::boxes().chain(Unit::rows()).chain(Unit::cols()) {
        for digit in 1..=9u8 {
            let places = grid.positions_in(digit, unit);
            if places.len() != 1 {
                continue;
            }
            let cell = places.first().unwrap_or_default();
            let mut step = Step::new(Technique::HiddenSingle).place(cell, digit).with_description(format!(
                "{}={} ({})",
                cell_name(cell),
                digit,
                unit
            ));
            step.highlight(cell, digit, Role::Primary);
            step.base_units.push(unit);
            out.add(step)?;
        }
    }
    ControlFlow::Continue(())
}
