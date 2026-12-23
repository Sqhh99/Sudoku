//! Basic fish (X-Wing, Swordfish, Jellyfish) with their finned / sashimi
//! variants, and Franken fish, whose base and cover sets may include boxes.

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

/// Most fins a Franken fish may have, endo fins included (HoDoKu's default).
const MAX_FINS: u32 = 5;
/// Most endo fins a Franken fish may have (HoDoKu's default).
const MAX_ENDO_FINS: u32 = 2;

/// A base or cover set and its cells that can still hold the digit.
#[derive(Clone, Copy)]
struct Set {
    unit: Unit,
    cells: CellSet,
}

/// Franken fish: the base sets are parallel lines plus boxes, the cover sets
/// the crossing lines plus boxes. Both sides have at least one line, and at
/// least one set is a box.
///
/// With every fin false, the base sets hold `size` different true cells, all
/// of them in cover sets. Each of the `size` cover sets then takes exactly one
/// of them, so candidates outside the base sets and candidates in two cover
/// sets are false. An elimination must also see every fin.
pub fn find_franken(
    grid: &Grid,
    technique: Technique,
    size: usize,
    finned: bool,
    out: &mut Collector,
) -> ControlFlow<()> {
    for digit in 1..=9u8 {
        let positions = grid.positions(digit);
        let sets = |kind: UnitKind| {
            (0..9u8)
                .map(move |index| Unit { kind, index })
                .map(move |unit| Set {
                    unit,
                    cells: positions & unit.cells(),
                })
                .filter(|s| !s.cells.is_empty())
        };
        for (base_kind, cover_kind) in [(UnitKind::Row, UnitKind::Col), (UnitKind::Col, UnitKind::Row)] {
            let base_sets: Vec<Set> = sets(base_kind).chain(sets(UnitKind::Box)).collect();
            let cover_sets: Vec<Set> = sets(cover_kind).chain(sets(UnitKind::Box)).collect();
            for_each_combination(&base_sets, size, &mut |bases| {
                // Lines come first, so this is a base of boxes only.
                if !bases[0].unit.is_line() {
                    return ControlFlow::Continue(());
                }
                let mut base_cells = CellSet::EMPTY;
                let mut endo_fins = CellSet::EMPTY;
                for b in bases {
                    endo_fins |= base_cells & b.cells;
                    base_cells |= b.cells;
                }
                if endo_fins.len() > if finned { MAX_ENDO_FINS } else { 0 } {
                    return ControlFlow::Continue(());
                }
                let covers: Vec<Set> = cover_sets
                    .iter()
                    .filter(|c| c.cells.intersects(base_cells) && bases.iter().all(|b| b.unit != c.unit))
                    .copied()
                    .collect();
                let mut search = CoverSearch {
                    technique,
                    digit,
                    finned,
                    bases,
                    base_cells,
                    endo_fins,
                    covers: &covers,
                    chosen: Vec::with_capacity(size),
                    out,
                };
                let targets = positions & endo_fins.common_peers();
                search.assign(base_cells - endo_fins, CellSet::EMPTY, targets, 0)
            })?;
        }
    }
    ControlFlow::Continue(())
}

/// Finds the cover sets for one combination of base sets.
struct CoverSearch<'a> {
    technique: Technique,
    digit: u8,
    finned: bool,
    bases: &'a [Set],
    base_cells: CellSet,
    endo_fins: CellSet,
    /// Every set that may be used as a cover set.
    covers: &'a [Set],
    /// Indices into `covers`.
    chosen: Vec<usize>,
    out: &'a mut Collector,
}

impl CoverSearch<'_> {
    /// Decides for the first cell of `open` (base cells neither covered nor
    /// fins yet) which cover set holds it or whether it is a fin.
    ///
    /// `targets` are the candidates that see every fin so far. `excluded` has
    /// a bit for each cover set ruled out by an earlier branch, so that no
    /// fish is visited twice.
    fn assign(&mut self, open: CellSet, exo_fins: CellSet, targets: CellSet, mut excluded: u32) -> ControlFlow<()> {
        if targets.is_empty() {
            return ControlFlow::Continue(());
        }
        let Some(cell) = open.first() else {
            return self.fill(exo_fins, targets, excluded, 0);
        };
        let fins_left = if self.finned {
            MAX_FINS - self.endo_fins.len() - exo_fins.len()
        } else {
            0
        };
        if self.chosen.len() == self.bases.len() {
            // No cover set left: everything still open is a fin.
            if open.len() > fins_left {
                return ControlFlow::Continue(());
            }
            return self.report(exo_fins | open, targets & open.common_peers());
        }
        for (i, cover) in self.covers.iter().enumerate() {
            if excluded & (1 << i) != 0 || !cover.cells.contains(cell) {
                continue;
            }
            if !cover.cells.intersects(exo_fins) {
                self.chosen.push(i);
                self.assign(open - cover.cells, exo_fins, targets, excluded)?;
                self.chosen.pop();
            }
            excluded |= 1 << i;
        }
        if fins_left > 0 {
            let fin = CellSet::single(cell);
            self.assign(open - fin, exo_fins | fin, targets & fin.common_peers(), excluded)?;
        }
        ControlFlow::Continue(())
    }

    /// Every base cell is settled: adds any cover sets still missing.
    fn fill(&mut self, exo_fins: CellSet, targets: CellSet, excluded: u32, from: usize) -> ControlFlow<()> {
        if self.chosen.len() == self.bases.len() {
            return self.report(exo_fins, targets);
        }
        for i in from..self.covers.len() {
            if excluded & (1 << i) == 0 && !self.chosen.contains(&i) && !self.covers[i].cells.intersects(exo_fins) {
                self.chosen.push(i);
                self.fill(exo_fins, targets, excluded, i + 1)?;
                self.chosen.pop();
            }
        }
        ControlFlow::Continue(())
    }

    fn report(&mut self, exo_fins: CellSet, targets: CellSet) -> ControlFlow<()> {
        let fins = exo_fins | self.endo_fins;
        let covers = || self.chosen.iter().map(|&i| self.covers[i]);
        let has_box = self.bases.iter().copied().chain(covers()).any(|s| !s.unit.is_line());
        if fins.is_empty() == self.finned || !has_box || !covers().any(|c| c.unit.is_line()) {
            return ControlFlow::Continue(());
        }
        // One of the fins is true if a base set has nothing else: that is a
        // locked candidate, not a fish.
        if self.bases.iter().any(|b| b.cells.is_subset_of(fins)) {
            return ControlFlow::Continue(());
        }
        let (mut covered, mut twice) = (CellSet::EMPTY, CellSet::EMPTY);
        for c in covers() {
            twice |= covered & c.cells;
            covered |= c.cells;
        }
        let eliminations = ((covered - self.base_cells) | twice) & targets;
        if eliminations.is_empty() {
            return ControlFlow::Continue(());
        }

        let base_units: Vec<Unit> = self.bases.iter().map(|b| b.unit).collect();
        let mut cover_units: Vec<Unit> = covers().map(|c| c.unit).collect();
        cover_units.sort_unstable_by_key(|u| u.id());
        let units = |units: &[Unit]| units.iter().map(|u| u.to_string()).collect::<String>();
        let cells = |set: CellSet| crate::step::compress_cells(&set.iter().collect::<Vec<_>>());
        let mut description = format!("{} {} {}", self.digit, units(&base_units), units(&cover_units));
        if !exo_fins.is_empty() {
            description.push_str(&format!(" ({})", cells(exo_fins)));
        }
        if !self.endo_fins.is_empty() {
            description.push_str(&format!(" ef({})", cells(self.endo_fins)));
        }
        let mut step = Step::new(self.technique).with_description(description);
        for (set, role) in [
            (self.base_cells - fins, Role::Primary),
            (exo_fins, Role::Secondary),
            (self.endo_fins, Role::EndoFin),
        ] {
            for c in set.iter() {
                step.highlight(c, self.digit, role);
            }
        }
        for c in eliminations.iter() {
            step.eliminate(c, self.digit);
        }
        step.base_units = base_units;
        step.cover_units = cover_units;
        self.out.add(step)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Solver;
    use std::collections::BTreeSet;
    use sudoku_core::Candidate;

    /// Every Franken elimination set, by trying all base and cover
    /// combinations against the definition.
    fn by_definition(grid: &Grid, size: usize, finned: bool) -> BTreeSet<Vec<Candidate>> {
        let mut found = BTreeSet::new();
        for digit in 1..=9u8 {
            let cells = |u: &Unit| grid.positions_in(digit, *u);
            for lines in [UnitKind::Row, UnitKind::Col] {
                let side = |line: UnitKind| -> Vec<Unit> {
                    Unit::all()
                        .filter(|u| (u.kind == line || u.kind == UnitKind::Box) && !cells(u).is_empty())
                        .collect()
                };
                let crossing = if lines == UnitKind::Row {
                    UnitKind::Col
                } else {
                    UnitKind::Row
                };
                let (base_side, cover_side) = (side(lines), side(crossing));
                let _ = for_each_combination(&base_side, size, &mut |bases| {
                    let count = |c: u8, units: &[Unit]| units.iter().filter(|u| u.cells().contains(c)).count();
                    let base: Vec<u8> = grid.positions(digit).iter().filter(|&c| count(c, bases) > 0).collect();
                    let endo = base.iter().filter(|&&c| count(c, bases) > 1).count();
                    if endo > 2 || !bases.iter().any(|u| u.is_line()) {
                        return ControlFlow::Continue(());
                    }
                    for_each_combination(&cover_side, size, &mut |covers| {
                        let is_fin = |c: u8| count(c, bases) > 1 || count(c, covers) == 0;
                        let fins: Vec<u8> = base.iter().copied().filter(|&c| is_fin(c)).collect();
                        if covers
                            .iter()
                            .any(|u| bases.contains(u) || !base.iter().any(|&c| u.cells().contains(c)))
                            || !covers.iter().any(|u| u.is_line())
                            || bases.iter().chain(covers).all(|u| u.is_line())
                            || fins.is_empty() == finned
                            || fins.len() > 5
                            || bases.iter().any(|u| cells(u).iter().all(is_fin))
                        {
                            return ControlFlow::Continue(());
                        }
                        let eliminated: Vec<Candidate> = grid
                            .positions(digit)
                            .iter()
                            .filter(|&c| count(c, covers) > usize::from(count(c, bases) > 0))
                            .filter(|&c| fins.iter().all(|&f| sudoku_core::sees(c, f)))
                            .map(|c| Candidate::new(c, digit))
                            .collect();
                        if !eliminated.is_empty() {
                            found.insert(eliminated);
                        }
                        ControlFlow::Continue(())
                    })
                });
            }
        }
        found
    }

    #[test]
    fn franken_search_matches_the_definition() {
        // Every few states of a hard solve, plus HoDoKu's own example.
        let mut grids = vec![
            Grid::parse("52...617.174.536..6.9271..5..5.2...6.9.76..1...6.3...4..759236135261.9.79613.7.5.").unwrap(),
        ];
        let mut grid =
            Grid::parse("1.......2.9.4...5...6...7...5.9.3.......7.......85..4.7.....6...3...9.8...2.....1").unwrap();
        for i in 0.. {
            if i % 8 == 0 {
                grids.push(grid.clone());
            }
            let Some(step) = Solver::default().next_step(&grid) else {
                break;
            };
            step.apply(&mut grid);
        }
        let mut total = 0;
        for grid in &grids {
            for (technique, size, finned) in [
                (Technique::FrankenXWing, 2, false),
                (Technique::FrankenSwordfish, 3, false),
                (Technique::FinnedFrankenXWing, 2, true),
                (Technique::FinnedFrankenSwordfish, 3, true),
            ] {
                let mut out = Collector::all();
                let _ = find_franken(grid, technique, size, finned, &mut out);
                let found: BTreeSet<Vec<Candidate>> = out
                    .into_steps()
                    .into_iter()
                    .map(|mut s| {
                        s.eliminations.sort_unstable();
                        s.eliminations
                    })
                    .collect();
                assert_eq!(found, by_definition(grid, size, finned), "{technique}");
                total += found.len();
            }
        }
        assert!(total > 100, "only {total} fish compared");
    }
}
