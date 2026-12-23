//! Almost Locked Sets: ALS-XZ, ALS-XY-Wing, ALS-XY-Chain and Death Blossom.
//!
//! An ALS is a group of N cells in one unit holding exactly N+1 candidates.
//! Two ALS are linked by a "restricted common candidate" (RCC) `x` when
//! every `x` in one sees every `x` in the other: then `x` can be true in at
//! most one of them, which locks the remaining digits of the other.

use crate::config::Limits;
use crate::step::{Collector, Link, Role, Step, compress_cells, digits_text};
use crate::technique::Technique;
use std::ops::ControlFlow;
use sudoku_core::{Candidate, Cell, CellSet, DigitSet, Grid, Unit, cell_name};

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
            out.push(Als {
                cells: set,
                digits,
                positions,
                unit,
            });
        }
    }
    out
}

/// Restricted common candidates between two ALS. `overlap` allows them to
/// share cells, but none that holds a restricted common.
fn rccs(a: &Als, b: &Als, overlap: bool) -> DigitSet {
    if !overlap && a.cells.intersects(b.cells) {
        return DigitSet::EMPTY;
    }
    let mut out = DigitSet::EMPTY;
    for d in a.digits.intersection(b.digits).iter() {
        let (pa, pb) = (a.positions[d as usize], b.positions[d as usize]);
        // Every d in A must see every d in B, and no d may lie in the overlap
        // region of both (a cell is no peer of itself).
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

pub fn als_xz(grid: &Grid, limits: &Limits, out: &mut Collector) -> ControlFlow<()> {
    let all = collect_als(grid);
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            let rcc = rccs(a, b, limits.als_overlap);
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
            step.description = format!("A={}, B={}, X={}", a.describe(), b.describe(), digits_text(rcc));
            highlight_als(&mut step, grid, a, Role::ColorA);
            highlight_als(&mut step, grid, b, Role::ColorB);
            out.add(step)?;
        }
    }
    ControlFlow::Continue(())
}

pub fn als_xy_wing(grid: &Grid, limits: &Limits, out: &mut Collector) -> ControlFlow<()> {
    let all = collect_als(grid);
    // Pre-compute RCC partners for every ALS.
    let mut partners: Vec<Vec<(usize, DigitSet)>> = vec![Vec::new(); all.len()];
    for i in 0..all.len() {
        for j in i + 1..all.len() {
            let r = rccs(&all[i], &all[j], limits.als_overlap);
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
                if !limits.als_overlap && a.cells.intersects(b.cells) {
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

/// Bound on search work so a crowded grid cannot stall the solver.
const MAX_CHAIN_EXPANSIONS: usize = 100_000;

/// ALS-XY-Chain: ALS linked one after another by restricted commons, where
/// consecutive links use different digits. Either the first or the last ALS
/// is then locked, so a digit `z` they share (other than the first and last
/// link digits) leaves every cell seeing all of its places in both.
pub fn als_xy_chain(grid: &Grid, limits: &Limits, out: &mut Collector) -> ControlFlow<()> {
    let all = collect_als(grid);
    let mut partners: Vec<Vec<(usize, DigitSet)>> = vec![Vec::new(); all.len()];
    for i in 0..all.len() {
        for j in i + 1..all.len() {
            let r = rccs(&all[i], &all[j], limits.als_overlap);
            if !r.is_empty() {
                partners[i].push((j, r));
                partners[j].push((i, r));
            }
        }
    }
    let mut budget = MAX_CHAIN_EXPANSIONS;
    for start in 0..all.len() {
        let mut path = vec![start];
        let mut links: Vec<u8> = Vec::new();
        extend_chain(grid, limits, &all, &partners, &mut path, &mut links, &mut budget, out)?;
        if budget == 0 {
            break;
        }
    }
    ControlFlow::Continue(())
}

#[allow(clippy::too_many_arguments)]
fn extend_chain(
    grid: &Grid,
    limits: &Limits,
    all: &[Als],
    partners: &[Vec<(usize, DigitSet)>],
    path: &mut Vec<usize>,
    links: &mut Vec<u8>,
    budget: &mut usize,
    out: &mut Collector,
) -> ControlFlow<()> {
    if *budget == 0 {
        return ControlFlow::Continue(());
    }
    *budget -= 1;
    // Chains of two or three ALS are ALS-XZ and ALS-XY-Wing.
    if path.len() >= 4 {
        report_chain(grid, all, path, links, out)?;
    }
    if path.len() >= limits.als_chain.into() {
        return ControlFlow::Continue(());
    }
    let last = *path.last().unwrap_or(&0);
    let used = path.iter().fold(CellSet::EMPTY, |acc, &i| acc | all[i].cells);
    for &(next, rcc) in &partners[last] {
        if path.contains(&next) || (!limits.als_overlap && all[next].cells.intersects(used)) {
            continue;
        }
        for x in rcc.iter() {
            if links.last() == Some(&x) {
                continue; // consecutive links must differ
            }
            path.push(next);
            links.push(x);
            let flow = extend_chain(grid, limits, all, partners, path, links, budget, out);
            path.pop();
            links.pop();
            flow?;
        }
    }
    ControlFlow::Continue(())
}

fn report_chain(grid: &Grid, all: &[Als], path: &[usize], links: &[u8], out: &mut Collector) -> ControlFlow<()> {
    let (first, last) = (&all[path[0]], &all[path[path.len() - 1]]);
    let (x_first, x_last) = (links[0], links[links.len() - 1]);
    let exclude = path.iter().fold(CellSet::EMPTY, |acc, &i| acc | all[i].cells);
    let mut step = Step::new(Technique::AlsXyChain);
    for z in first.digits.intersection(last.digits).iter() {
        if z == x_first || z == x_last {
            continue;
        }
        let sources = first.positions[z as usize] | last.positions[z as usize];
        for t in seeing_all(grid, z, sources, exclude).iter() {
            step.eliminate(t, z);
        }
    }
    if !step.is_productive() {
        return ControlFlow::Continue(());
    }
    let mut text = all[path[0]].describe();
    for (k, &i) in path.iter().enumerate().skip(1) {
        text.push_str(&format!(" -{}- {}", links[k - 1], all[i].describe()));
    }
    step.description = text;
    let roles = [Role::ColorA, Role::ColorB, Role::ColorC, Role::ColorD];
    for (k, &i) in path.iter().enumerate() {
        highlight_als(&mut step, grid, &all[i], roles[k % roles.len()]);
    }
    out.add(step)
}

/// Bound on the combinations of petals tried, so a crowded grid cannot stall
/// the solver.
const MAX_BLOSSOM_EXPANSIONS: usize = 500_000;

/// Death Blossom: a stem cell with one ALS (petal) for each of its candidates,
/// where the stem sees every place of that candidate in the petal. Whichever
/// digit the stem takes, its petal loses that digit and is locked. A digit `z`
/// that all petals have is then in one of them, so cells seeing all of its
/// places in every petal lose it.
pub fn death_blossom(grid: &Grid, limits: &Limits, out: &mut Collector) -> ControlFlow<()> {
    let all = collect_als(grid);
    let mut budget = MAX_BLOSSOM_EXPANSIONS;
    for stem in grid.empty_cells().iter() {
        let digits: Vec<u8> = grid.candidates(stem).iter().collect();
        if digits.len() < 2 {
            continue;
        }
        let petals: Vec<Vec<&Als>> = digits
            .iter()
            .map(|&d| {
                let sees_stem = |als: &&Als| {
                    let places = als.positions[d as usize];
                    !places.is_empty() && places.common_peers().contains(stem)
                };
                all.iter().filter(sees_stem).collect()
            })
            .collect();
        if petals.iter().any(Vec::is_empty) {
            continue;
        }
        let mut search = Blossom {
            stem,
            digits: &digits,
            petals: &petals,
            overlap: limits.als_overlap,
            chosen: Vec::new(),
            budget: &mut budget,
            grid,
            out: &mut *out,
        };
        // Per digit, the cells that lose it if all petals so far have it.
        let mut targets = [CellSet::EMPTY; 10];
        for z in (1..=9u8).filter(|z| !digits.contains(z)) {
            targets[z as usize] = grid.positions(z);
        }
        search.extend(CellSet::EMPTY, targets)?;
    }
    ControlFlow::Continue(())
}

struct Blossom<'a> {
    stem: Cell,
    digits: &'a [u8],
    /// The possible petals of each stem digit.
    petals: &'a [Vec<&'a Als>],
    /// Whether petals may share cells.
    overlap: bool,
    chosen: Vec<&'a Als>,
    budget: &'a mut usize,
    grid: &'a Grid,
    out: &'a mut Collector,
}

impl Blossom<'_> {
    fn extend(&mut self, used: CellSet, targets: [CellSet; 10]) -> ControlFlow<()> {
        let Some(petals) = self.petals.get(self.chosen.len()) else {
            return self.report(used, &targets);
        };
        for als in petals {
            if *self.budget == 0 {
                return ControlFlow::Continue(());
            }
            *self.budget -= 1;
            if !self.overlap && als.cells.intersects(used) {
                continue;
            }
            let mut left = [CellSet::EMPTY; 10];
            for z in als.digits.iter().map(usize::from) {
                left[z] = targets[z] & als.positions[z].common_peers();
            }
            if left.iter().all(|t| t.is_empty()) {
                continue;
            }
            self.chosen.push(als);
            self.extend(used | als.cells, left)?;
            self.chosen.pop();
        }
        ControlFlow::Continue(())
    }

    fn report(&mut self, used: CellSet, targets: &[CellSet; 10]) -> ControlFlow<()> {
        let mut step = Step::new(Technique::DeathBlossom);
        for z in 1..=9u8 {
            for t in (targets[z as usize] - used).iter() {
                step.eliminate(t, z);
            }
        }
        if !step.is_productive() {
            return ControlFlow::Continue(());
        }
        let mut text = cell_name(self.stem);
        let roles = [Role::ColorA, Role::ColorB, Role::ColorC, Role::ColorD];
        for (i, (&d, als)) in self.digits.iter().zip(&self.chosen).enumerate() {
            let separator = if i == 0 { ": " } else { "; " };
            text.push_str(&format!("{separator}{d} - {}", als.describe()));
            step.highlight(self.stem, d, Role::Primary);
            highlight_als(&mut step, self.grid, als, roles[i % roles.len()]);
            for c in als.positions[d as usize].iter() {
                step.links.push(Link {
                    from: Candidate::new(self.stem, d).into(),
                    to: Candidate::new(c, d).into(),
                    strong: false,
                });
            }
        }
        step.description = text;
        // Tinting the units of all petals would colour most of the board.
        step.base_units.clear();
        self.out.add(step)
    }
}
