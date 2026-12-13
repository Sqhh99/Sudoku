//! Almost Locked Sets: ALS-XZ and ALS-XY-Wing.
//!
//! An ALS is a group of N cells in one unit holding exactly N+1 candidates.
//! Two ALS are linked by a "restricted common candidate" (RCC) `x` when
//! every `x` in one sees every `x` in the other: then `x` can be true in at
//! most one of them, which locks the remaining digits of the other.

use crate::step::{Collector, Role, Step, compress_cells, digits_text};
use crate::technique::Technique;
use std::ops::ControlFlow;
use sudoku_core::{CellSet, DigitSet, Grid, Unit};

/// Largest ALS considered; bigger sets are rarely useful and slow the search.
const MAX_ALS_SIZE: usize = 5;

#[derive(Clone)]
struct Als {
    cells: CellSet,
    digits: DigitSet,
    /// Cells of the ALS holding each digit.
    positions: [CellSet; 10],
    unit: Unit,
}

impl Als {
    fn describe(&self) -> String {
        let cells: Vec<u8> = self.cells.iter().collect();
        format!("{} {{{}}}", compress_cells(&cells), digits_text(self.digits))
    }
}

fn collect_als(grid: &Grid) -> Vec<Als> {
    let mut out: Vec<Als> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for unit in Unit::all() {
        let cells: Vec<u8> = (unit.cells() & grid.empty_cells()).iter().collect();
        let n = cells.len();
        for mask in 1u32..(1 << n) {
            let size = mask.count_ones() as usize;
            if size > MAX_ALS_SIZE || size >= n {
                continue;
            }
            let mut set = CellSet::EMPTY;
            let mut digits = DigitSet::EMPTY;
            for (i, &c) in cells.iter().enumerate() {
                if mask & (1 << i) != 0 {
                    set.insert(c);
                    digits |= grid.candidates(c);
                }
            }
            if digits.len() as usize != size + 1 || !seen.insert(set) {
                continue;
            }
            let mut positions = [CellSet::EMPTY; 10];
            for d in digits.iter() {
                positions[d as usize] = set & grid.positions(d);
            }
            out.push(Als { cells: set, digits, positions, unit });
        }
    }
    out
}

/// Restricted common candidates between two non-overlapping ALS.
fn rccs(a: &Als, b: &Als) -> DigitSet {
    if a.cells.intersects(b.cells) {
        return DigitSet::EMPTY;
    }
    let mut out = DigitSet::EMPTY;
    for d in a.digits.intersection(b.digits).iter() {
        let (pa, pb) = (a.positions[d as usize], b.positions[d as usize]);
        // Every d in A must see every d in B, and no d may lie in the overlap
        // region of both (already excluded by disjointness).
        if pb.is_subset_of(pa.common_peers()) {
            out.insert(d);
        }
    }
    out
}

/// Candidates of `digit` that see every `digit` in `sources`.
fn seeing_all(grid: &Grid, digit: u8, sources: CellSet, exclude: CellSet) -> CellSet {
    if sources.is_empty() {
        return CellSet::EMPTY;
    }
    (sources.common_peers() & grid.positions(digit)) - exclude
}

fn highlight_als(step: &mut Step, grid: &Grid, als: &Als, role: Role) {
    for c in als.cells.iter() {
        for d in grid.candidates(c).iter() {
            step.highlight(c, d, role);
        }
    }
    if !step.base_units.contains(&als.unit) {
        step.base_units.push(als.unit);
    }
}

pub fn als_xz(grid: &Grid, out: &mut Collector) -> ControlFlow<()> {
    let all = collect_als(grid);
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            let rcc = rccs(a, b);
            if rcc.is_empty() {
                continue;
            }
            let both = a.cells | b.cells;
            let mut step = Step::new(Technique::AlsXz);
            for z in a.digits.intersection(b.digits).difference(rcc).iter() {
                let sources = a.positions[z as usize] | b.positions[z as usize];
                for t in seeing_all(grid, z, sources, both).iter() {
                    step.eliminate(t, z);
                }
            }
            let doubly = rcc.len() >= 2;
            if doubly {
                // Both RCCs are locked between the sets: each ALS becomes a
                // locked set for its remaining digits, and every RCC is
                // confined to the two sets.
                for als in [a, b] {
                    for d in als.digits.difference(rcc).iter() {
                        for t in seeing_all(grid, d, als.positions[d as usize], both).iter() {
                            step.eliminate(t, d);
                        }
                    }
                }
                for x in rcc.iter() {
                    let sources = a.positions[x as usize] | b.positions[x as usize];
                    for t in seeing_all(grid, x, sources, both).iter() {
                        step.eliminate(t, x);
                    }
                }
            }
            if !step.is_productive() {
                continue;
            }
            step.description = format!(
                "A={}, B={}, X={}",
                a.describe(),
                b.describe(),
                digits_text(rcc)
            );
            highlight_als(&mut step, grid, a, Role::ColorA);
            highlight_als(&mut step, grid, b, Role::ColorB);
            out.add(step)?;
        }
    }
    ControlFlow::Continue(())
}

pub fn als_xy_wing(grid: &Grid, out: &mut Collector) -> ControlFlow<()> {
    let all = collect_als(grid);
    // Pre-compute RCC partners for every ALS.
    let mut partners: Vec<Vec<(usize, DigitSet)>> = vec![Vec::new(); all.len()];
    for i in 0..all.len() {
        for j in i + 1..all.len() {
            let r = rccs(&all[i], &all[j]);
            if !r.is_empty() {
                partners[i].push((j, r));
                partners[j].push((i, r));
            }
        }
    }
    for (ci, c) in all.iter().enumerate() {
        let list = &partners[ci];
        for (k, &(ai, rx)) in list.iter().enumerate() {
            for &(bi, ry) in &list[k + 1..] {
                let (a, b) = (&all[ai], &all[bi]);
                if a.cells.intersects(b.cells) {
                    continue;
                }
                for x in rx.iter() {
                    for y in ry.iter() {
                        if x == y {
                            continue;
                        }
                        let exclude = a.cells | b.cells | c.cells;
                        let mut step = Step::new(Technique::AlsXyWing);
                        for z in a.digits.intersection(b.digits).iter() {
                            if z == x || z == y {
                                continue;
                            }
                            let sources = a.positions[z as usize] | b.positions[z as usize];
                            for t in seeing_all(grid, z, sources, exclude).iter() {
                                step.eliminate(t, z);
                            }
                        }
                        if !step.is_productive() {
                            continue;
                        }
                        step.description = format!(
                            "C={}, A={}, B={}, X={}, Y={}",
                            c.describe(),
                            a.describe(),
                            b.describe(),
                            x,
                            y
                        );
                        highlight_als(&mut step, grid, a, Role::ColorA);
                        highlight_als(&mut step, grid, b, Role::ColorB);
                        highlight_als(&mut step, grid, c, Role::ColorC);
                        out.add(step)?;
                    }
                }
            }
        }
    }
    ControlFlow::Continue(())
}
