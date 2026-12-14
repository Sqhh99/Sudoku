//! Basic fish (X-Wing, Swordfish, Jellyfish) and their finned / sashimi
//! variants.

use crate::step::{Collector, Role, Step};
use crate::technique::Technique;
use crate::util::for_each_combination;
use std::ops::ControlFlow;
use sudoku_core::{CellSet, Grid, Unit, UnitKind, box_of, col_of, row_of};

/// Which fish variant a finder is looking for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FishKind {
    Basic,
    Finned,
    Sashimi,
}

pub fn technique_for(size: usize, kind: FishKind) -> Option<Technique> {
    use Technique::*;
    Some(match (size, kind) {
        (2, FishKind::Basic) => XWing,
        (3, FishKind::Basic) => Swordfish,
        (4, FishKind::Basic) => Jellyfish,
        (2, FishKind::Finned) => FinnedXWing,
        (3, FishKind::Finned) => FinnedSwordfish,
        (4, FishKind::Finned) => FinnedJellyfish,
        (2, FishKind::Sashimi) => SashimiXWing,
        (3, FishKind::Sashimi) => SashimiSwordfish,
        (4, FishKind::Sashimi) => SashimiJellyfish,
        _ => return None,
    })
}

/// Index of the cover line a cell belongs to, for the given base kind.
fn cross_index(cell: u8, base: UnitKind) -> u8 {
    if base == UnitKind::Row {
        col_of(cell)
    } else {
        row_of(cell)
    }
}

fn line(kind: UnitKind, index: u8) -> Unit {
    Unit { kind, index }
}

pub fn find(grid: &Grid, size: usize, kind: FishKind, out: &mut Collector) -> ControlFlow<()> {
    let Some(technique) = technique_for(size, kind) else {
        return ControlFlow::Continue(());
    };
    for digit in 1..=9u8 {
        for (base_kind, cover_kind) in [(UnitKind::Row, UnitKind::Col), (UnitKind::Col, UnitKind::Row)] {
            let max_per_line = if kind == FishKind::Basic { size } else { size + 3 };
            let lines: Vec<u8> = (0..9u8)
                .filter(|&i| {
                    let n = grid.positions_in(digit, line(base_kind, i)).len() as usize;
                    (if kind == FishKind::Basic { 2 } else { 1 }..=max_per_line).contains(&n)
                })
                .collect();
            for_each_combination(&lines, size, &mut |bases| {
                let base_cells = bases.iter().fold(CellSet::EMPTY, |acc, &i| {
                    acc | grid.positions_in(digit, line(base_kind, i))
                });
                let covers: Vec<u8> = {
                    let mut mask = 0u16;
                    for c in base_cells.iter() {
                        mask |= 1 << cross_index(c, base_kind);
                    }
                    (0..9u8).filter(|i| mask & (1 << i) != 0).collect()
                };
                if kind == FishKind::Basic {
                    if covers.len() != size {
                        return ControlFlow::Continue(());
                    }
                    let step = build(
                        grid,
                        technique,
                        digit,
                        base_kind,
                        cover_kind,
                        bases,
                        &covers,
                        base_cells,
                        CellSet::EMPTY,
                        None,
                    );
                    return out.add(step);
                }
                if covers.len() <= size {
                    return ControlFlow::Continue(());
                }
                for_each_combination(&covers, size, &mut |cover| {
                    let cover_cells = cover
                        .iter()
                        .fold(CellSet::EMPTY, |acc, &i| acc | line(cover_kind, i).cells());
                    let fins = base_cells - cover_cells;
                    let fin_box = box_of(fins.first().unwrap_or_default());
                    if fins.is_empty() || !fins.iter().all(|c| box_of(c) == fin_box) {
                        return ControlFlow::Continue(());
                    }
                    // Each base line needs a body candidate; a line with just
                    // one makes the fish "sashimi".
                    let mut sashimi = false;
                    for &b in bases {
                        let body = (grid.positions_in(digit, line(base_kind, b)) & cover_cells).len();
                        if body == 0 {
                            return ControlFlow::Continue(());
                        }
                        sashimi |= body == 1;
                    }
                    if sashimi != (kind == FishKind::Sashimi) {
                        return ControlFlow::Continue(());
                    }
                    let step = build(
                        grid,
                        technique,
                        digit,
                        base_kind,
                        cover_kind,
                        bases,
                        cover,
                        base_cells,
                        fins,
                        Some(fin_box),
                    );
                    out.add(step)
                })
            })?;
        }
    }
    ControlFlow::Continue(())
}

#[allow(clippy::too_many_arguments)]
fn build(
    grid: &Grid,
    technique: Technique,
    digit: u8,
    base_kind: UnitKind,
    cover_kind: UnitKind,
    bases: &[u8],
    covers: &[u8],
    base_cells: CellSet,
    fins: CellSet,
    fin_box: Option<u8>,
) -> Step {
    let base_units: Vec<Unit> = bases.iter().map(|&i| line(base_kind, i)).collect();
    let cover_units: Vec<Unit> = covers.iter().map(|&i| line(cover_kind, i)).collect();
    let base_area = base_units.iter().fold(CellSet::EMPTY, |acc, u| acc | u.cells());
    let mut targets = cover_units.iter().fold(CellSet::EMPTY, |acc, u| acc | u.cells()) - base_area;
    if let Some(b) = fin_box {
        targets &= Unit::boxed(b).cells();
    }
    targets &= grid.positions(digit);

    let fmt_units = |units: &[Unit]| units.iter().map(|u| u.to_string()).collect::<String>();
    let mut description = format!("{} {} {}", digit, fmt_units(&base_units), fmt_units(&cover_units));
    if !fins.is_empty() {
        let fin_list: Vec<u8> = fins.iter().collect();
        description.push_str(&format!(" ({})", crate::step::compress_cells(&fin_list)));
    }
    let mut step = Step::new(technique).with_description(description);
    for c in (base_cells - fins).iter() {
        step.highlight(c, digit, Role::Primary);
    }
    for c in fins.iter() {
        step.highlight(c, digit, Role::Secondary);
    }
    for c in targets.iter() {
        step.eliminate(c, digit);
    }
    step.base_units = base_units;
    step.cover_units = cover_units;
    step
}
