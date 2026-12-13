//! Sue de Coq.
//!
//! Take 2–3 empty cells `C` in the intersection of a box and a line, plus a
//! group `A` of other cells in the line and a group `B` of other cells in the
//! box. If `A` and `B` share no candidate and all of them together hold
//! exactly as many digits as they have cells, every one of those digits is
//! placed somewhere in `C ∪ A ∪ B`:
//! * digits of `A`, and digits of `C` not in `B`, leave the rest of the line;
//! * digits of `B`, and digits of `C` not in `A`, leave the rest of the box.

use crate::step::{Collector, Role, Step, compress_cells, digits_text};
use crate::technique::Technique;
use crate::util::for_each_combination;
use std::ops::ControlFlow;
use sudoku_core::{CellSet, DigitSet, Grid, Unit};

/// Largest group considered on either side of the intersection.
const MAX_SIDE: usize = 3;

fn digits_of(grid: &Grid, cells: &[u8]) -> DigitSet {
    cells.iter().fold(DigitSet::EMPTY, |acc, &c| acc | grid.candidates(c))
}

pub fn sue_de_coq(grid: &Grid, out: &mut Collector) -> ControlFlow<()> {
    for b in 0..9u8 {
        let bx = Unit::boxed(b);
        let (r0, c0) = ((b / 3) * 3, (b % 3) * 3);
        let lines = (r0..r0 + 3).map(Unit::row).chain((c0..c0 + 3).map(Unit::col));
        for line in lines {
            let empty = grid.empty_cells();
            let inter: Vec<u8> = (bx.cells() & line.cells() & empty).iter().collect();
            let line_rest: Vec<u8> = ((line.cells() - bx.cells()) & empty).iter().collect();
            let box_rest: Vec<u8> = ((bx.cells() - line.cells()) & empty).iter().collect();
            for size in 2..=inter.len() {
                for_each_combination(&inter, size, &mut |core| {
                    let vc = digits_of(grid, core);
                    if (vc.len() as usize) < core.len() + 2 {
                        return ControlFlow::Continue(());
                    }
                    for a_size in 1..=MAX_SIDE.min(line_rest.len()) {
                        for_each_combination(&line_rest, a_size, &mut |a| {
                            let va = digits_of(grid, a);
                            if !va.intersects(vc) {
                                return ControlFlow::Continue(());
                            }
                            for b_size in 1..=MAX_SIDE.min(box_rest.len()) {
                                for_each_combination(&box_rest, b_size, &mut |bcells| {
                                    let vb = digits_of(grid, bcells);
                                    if vb.intersects(va) || !vb.intersects(vc) {
                                        return ControlFlow::Continue(());
                                    }
                                    let all = vc | va | vb;
                                    if all.len() as usize != core.len() + a.len() + bcells.len() {
                                        return ControlFlow::Continue(());
                                    }
                                    out.add(build(grid, line, bx, core, a, bcells, vc, va, vb))
                                })?;
                            }
                            ControlFlow::Continue(())
                        })?;
                    }
                    ControlFlow::Continue(())
                })?;
            }
        }
    }
    ControlFlow::Continue(())
}

trait Intersects {
    fn intersects(self, other: Self) -> bool;
}

impl Intersects for DigitSet {
    fn intersects(self, other: Self) -> bool {
        !self.intersection(other).is_empty()
    }
}

#[allow(clippy::too_many_arguments)]
fn build(
    grid: &Grid,
    line: Unit,
    bx: Unit,
    core: &[u8],
    a: &[u8],
    b: &[u8],
    vc: DigitSet,
    va: DigitSet,
    vb: DigitSet,
) -> Step {
    let used: CellSet = core.iter().chain(a).chain(b).copied().collect();
    let line_digits = va | vc.difference(vb);
    let box_digits = vb | vc.difference(va);
    let mut step = Step::new(Technique::SueDeCoq).with_description(format!(
        "{} {{{}}} + {} {{{}}} + {} {{{}}}",
        compress_cells(core),
        digits_text(vc),
        compress_cells(a),
        digits_text(va),
        compress_cells(b),
        digits_text(vb)
    ));
    for c in (line.cells() - used).iter() {
        for d in grid.candidates(c).intersection(line_digits).iter() {
            step.eliminate(c, d);
        }
    }
    for c in (bx.cells() - used).iter() {
        for d in grid.candidates(c).intersection(box_digits).iter() {
            step.eliminate(c, d);
        }
    }
    for (cells, role) in [(core, Role::Primary), (a, Role::ColorA), (b, Role::ColorB)] {
        for &c in cells {
            for d in grid.candidates(c).iter() {
                step.highlight(c, d, role);
            }
        }
    }
    step.base_units = vec![line];
    step.cover_units = vec![bx];
    step
}
