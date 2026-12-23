//! Basic fish (X-Wing, Swordfish, Jellyfish and larger) with their finned / sashimi
//! variants, and Franken and mutant fish, whose base and cover sets may
//! include boxes or mix rows and columns.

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
        (5, FishKind::Basic) => Squirmbag,
        (6, FishKind::Basic) => Whale,
        (7, FishKind::Basic) => Leviathan,
        (2, FishKind::Finned) => FinnedXWing,
        (3, FishKind::Finned) => FinnedSwordfish,
        (4, FishKind::Finned) => FinnedJellyfish,
        (5, FishKind::Finned) => FinnedSquirmbag,
        (6, FishKind::Finned) => FinnedWhale,
        (7, FishKind::Finned) => FinnedLeviathan,
        (2, FishKind::Sashimi) => SashimiXWing,
        (3, FishKind::Sashimi) => SashimiSwordfish,
        (4, FishKind::Sashimi) => SashimiJellyfish,
        (5, FishKind::Sashimi) => SashimiSquirmbag,
        (6, FishKind::Sashimi) => SashimiWhale,
        (7, FishKind::Sashimi) => SashimiLeviathan,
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

/// Most fins a fish may have, endo fins included (HoDoKu's default).
const MAX_FINS: u32 = 5;
/// Most endo fins a fish may have (HoDoKu's default).
const MAX_ENDO_FINS: u32 = 2;
/// Bound on the work for one technique, so that the largest fish cannot stall
/// the solver. Fish up to size 3 and Franken fish of size 4 stay far below it.
const MAX_EXPANSIONS: usize = 3_000_000;

/// A base or cover set and its cells that can still hold the digit.
#[derive(Clone, Copy)]
pub(super) struct Set {
    pub unit: Unit,
    pub cells: CellSet,
}

/// Fish by the kinds of their sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// Parallel lines, covered by crossing lines.
    Basic,
    /// Parallel lines or lines and boxes, covered by crossing lines or
    /// crossing lines and boxes.
    Franken,
    /// Any other mix.
    Mutant,
}

impl Shape {
    fn of(base: &[Set], cover: &[Set]) -> Self {
        let kinds = |sets: &[Set]| sets.iter().fold(0u8, |acc, s| acc | 1 << s.unit.kind as u8);
        let (row, col, boxed) = (
            1 << UnitKind::Row as u8,
            1 << UnitKind::Col as u8,
            1 << UnitKind::Box as u8,
        );
        let (base, cover) = (kinds(base), kinds(cover));
        let crossing = |b: u8, c: u8| base & !boxed == b && cover & !boxed == c;
        if !crossing(row, col) && !crossing(col, row) {
            Self::Mutant
        } else if (base | cover) & boxed == 0 {
            Self::Basic
        } else {
            Self::Franken
        }
    }
}

/// What a fin rules out.
pub(super) enum Reach<'a> {
    /// The cells it sees.
    Peers,
    /// The given cells, by the cell of the fin.
    Cells(&'a [CellSet; 81]),
    /// Unknown: report every fish, whatever its fins.
    Any,
}

impl Reach<'_> {
    /// The cells of `targets` that every fin rules out.
    fn of(&self, fins: CellSet, targets: CellSet) -> CellSet {
        match self {
            Self::Any => targets,
            Self::Peers if fins.is_empty() => targets,
            Self::Peers => targets & fins.common_peers(),
            Self::Cells(cells) => fins.iter().fold(targets, |acc, f| acc & cells[f as usize]),
        }
    }
}

/// Which fish to look for.
pub(super) struct Query<'a> {
    pub digit: u8,
    pub shape: Shape,
    pub size: usize,
    pub min_fins: u32,
    /// Endo fins included.
    pub max_fins: u32,
    pub max_endo_fins: u32,
    pub reach: Reach<'a>,
}

/// A fish.
///
/// With every fin false, the base sets hold as many different true cells as
/// there are sets, all of them in cover sets. Each cover set then takes
/// exactly one of them, so candidates outside the base sets and candidates in
/// two cover sets are false.
pub(super) struct Fish<'a> {
    pub digit: u8,
    pub base: &'a [Set],
    pub cover: Vec<Set>,
    pub base_cells: CellSet,
    pub exo_fins: CellSet,
    pub endo_fins: CellSet,
    /// Candidates that are false if no fin is true.
    pub excluded: CellSet,
    /// Those of them that every fin rules out.
    pub eliminations: CellSet,
}

impl Fish<'_> {
    pub fn fins(&self) -> CellSet {
        self.exo_fins | self.endo_fins
    }

    /// The fish without its eliminations.
    pub fn step(&self, technique: Technique) -> Step {
        let base_units: Vec<Unit> = self.base.iter().map(|b| b.unit).collect();
        let mut cover_units: Vec<Unit> = self.cover.iter().map(|c| c.unit).collect();
        cover_units.sort_unstable_by_key(|u| u.id());
        let units = |units: &[Unit]| units.iter().map(|u| u.to_string()).collect::<String>();
        let cells = |set: CellSet| crate::step::compress_cells(&set.iter().collect::<Vec<_>>());
        let mut description = format!("{} {} {}", self.digit, units(&base_units), units(&cover_units));
        if !self.exo_fins.is_empty() {
            description.push_str(&format!(" ({})", cells(self.exo_fins)));
        }
        if !self.endo_fins.is_empty() {
            description.push_str(&format!(" ef({})", cells(self.endo_fins)));
        }
        let mut step = Step::new(technique).with_description(description);
        for (set, role) in [
            (self.base_cells - self.fins(), Role::Primary),
            (self.exo_fins, Role::Secondary),
            (self.endo_fins, Role::EndoFin),
        ] {
            for c in set.iter() {
                step.highlight(c, self.digit, role);
            }
        }
        step.base_units = base_units;
        step.cover_units = cover_units;
        step
    }
}

/// Franken and mutant fish of one size, with or without fins.
pub fn find_complex(
    grid: &Grid,
    technique: Technique,
    shape: Shape,
    size: usize,
    finned: bool,
    out: &mut Collector,
) -> ControlFlow<()> {
    let mut budget = MAX_EXPANSIONS;
    for digit in 1..=9u8 {
        let query = Query {
            digit,
            shape,
            size,
            min_fins: u32::from(finned),
            max_fins: if finned { MAX_FINS } else { 0 },
            max_endo_fins: if finned { MAX_ENDO_FINS } else { 0 },
            reach: Reach::Peers,
        };
        for_each_fish(grid, &query, &mut budget, &mut |fish| {
            let mut step = fish.step(technique);
            for c in fish.eliminations.iter() {
                step.eliminate(c, digit);
            }
            out.add(step)
        })?;
    }
    ControlFlow::Continue(())
}

type Visitor<'a> = dyn FnMut(&Fish) -> ControlFlow<()> + 'a;

/// Calls `visit` for every fish of the query that eliminates something. Stops
/// when `budget` runs out.
pub(super) fn for_each_fish(grid: &Grid, query: &Query, budget: &mut usize, visit: &mut Visitor) -> ControlFlow<()> {
    let positions = grid.positions(query.digit);
    let sets = |kinds: &[UnitKind]| -> Vec<Set> {
        let units = kinds.iter().flat_map(|&kind| (0..9u8).map(move |i| line(kind, i)));
        units
            .map(|unit| Set {
                unit,
                cells: positions & unit.cells(),
            })
            .filter(|s| !s.cells.is_empty())
            .collect()
    };
    let (row, col, boxed) = (UnitKind::Row, UnitKind::Col, UnitKind::Box);
    let sides: Vec<(Vec<Set>, Vec<Set>)> = match query.shape {
        Shape::Basic => vec![(sets(&[row]), sets(&[col])), (sets(&[col]), sets(&[row]))],
        Shape::Franken => vec![
            (sets(&[row, boxed]), sets(&[col, boxed])),
            (sets(&[col, boxed]), sets(&[row, boxed])),
        ],
        Shape::Mutant => vec![(sets(&[row, col, boxed]), sets(&[row, col, boxed]))],
    };
    for (base_sets, cover_sets) in &sides {
        let mut search = BaseSearch {
            query,
            positions,
            base_sets,
            cover_sets,
            chosen: Vec::with_capacity(query.size),
            budget: &mut *budget,
            visit: &mut *visit,
        };
        search.choose(0, CellSet::EMPTY, CellSet::EMPTY)?;
    }
    ControlFlow::Continue(())
}

/// Tries all combinations of base sets with few enough endo fins.
struct BaseSearch<'a> {
    query: &'a Query<'a>,
    positions: CellSet,
    base_sets: &'a [Set],
    cover_sets: &'a [Set],
    chosen: Vec<Set>,
    budget: &'a mut usize,
    visit: &'a mut Visitor<'a>,
}

impl BaseSearch<'_> {
    fn choose(&mut self, from: usize, base_cells: CellSet, endo_fins: CellSet) -> ControlFlow<()> {
        let missing = self.query.size - self.chosen.len();
        if missing == 0 {
            return self.cover(base_cells, endo_fins);
        }
        for i in from..(self.base_sets.len() + 1).saturating_sub(missing) {
            let set = self.base_sets[i];
            // Lines come first, so the rest are boxes only.
            if self.query.shape != Shape::Mutant && self.chosen.is_empty() && !set.unit.is_line() {
                break;
            }
            let endo = endo_fins | (base_cells & set.cells);
            if endo.len() > self.query.max_endo_fins {
                continue;
            }
            self.chosen.push(set);
            self.choose(i + 1, base_cells | set.cells, endo)?;
            self.chosen.pop();
        }
        ControlFlow::Continue(())
    }

    fn cover(&mut self, base_cells: CellSet, endo_fins: CellSet) -> ControlFlow<()> {
        let base = &self.chosen;
        let covers: Vec<Set> = self
            .cover_sets
            .iter()
            .filter(|c| c.cells.intersects(base_cells) && base.iter().all(|b| b.unit != c.unit))
            .copied()
            .collect();
        let mut search = CoverSearch {
            query: self.query,
            base,
            base_cells,
            endo_fins,
            covers: &covers,
            chosen: Vec::with_capacity(self.query.size),
            budget: &mut *self.budget,
            visit: &mut *self.visit,
        };
        let targets = self.query.reach.of(endo_fins, self.positions);
        search.assign(base_cells - endo_fins, CellSet::EMPTY, targets, 0)
    }
}

/// Finds the cover sets for one combination of base sets.
struct CoverSearch<'a, 'v> {
    query: &'a Query<'a>,
    base: &'a [Set],
    base_cells: CellSet,
    endo_fins: CellSet,
    /// Every set that may be used as a cover set.
    covers: &'a [Set],
    /// Indices into `covers`.
    chosen: Vec<usize>,
    budget: &'a mut usize,
    visit: &'a mut Visitor<'v>,
}

impl CoverSearch<'_, '_> {
    /// Decides for the first cell of `open` (base cells neither covered nor
    /// fins yet) which cover set holds it or whether it is a fin.
    ///
    /// `targets` are the candidates that every fin so far rules out.
    /// `excluded` has a bit for each cover set ruled out by an earlier branch,
    /// so that no fish is visited twice.
    fn assign(&mut self, open: CellSet, exo_fins: CellSet, targets: CellSet, mut excluded: u32) -> ControlFlow<()> {
        if targets.is_empty() || *self.budget == 0 {
            return ControlFlow::Continue(());
        }
        *self.budget -= 1;
        let Some(cell) = open.first() else {
            return self.fill(exo_fins, targets, excluded, 0);
        };
        let fins_left = self.query.max_fins - self.endo_fins.len() - exo_fins.len();
        if self.chosen.len() == self.base.len() {
            // No cover set left: everything still open is a fin.
            if open.len() > fins_left {
                return ControlFlow::Continue(());
            }
            return self.report(exo_fins | open, self.query.reach.of(open, targets));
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
            let targets = self.query.reach.of(fin, targets);
            self.assign(open - fin, exo_fins | fin, targets, excluded)?;
        }
        ControlFlow::Continue(())
    }

    /// Every base cell is settled: adds any cover sets still missing.
    fn fill(&mut self, exo_fins: CellSet, targets: CellSet, excluded: u32, from: usize) -> ControlFlow<()> {
        if self.chosen.len() == self.base.len() {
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
        // One of the fins is true if a base set has nothing else: that is a
        // locked candidate, not a fish.
        if fins.len() < self.query.min_fins || self.base.iter().any(|b| b.cells.is_subset_of(fins)) {
            return ControlFlow::Continue(());
        }
        let cover: Vec<Set> = self.chosen.iter().map(|&i| self.covers[i]).collect();
        if Shape::of(self.base, &cover) != self.query.shape {
            return ControlFlow::Continue(());
        }
        let (mut covered, mut twice) = (CellSet::EMPTY, CellSet::EMPTY);
        for c in &cover {
            twice |= covered & c.cells;
            covered |= c.cells;
        }
        let excluded = (covered - self.base_cells) | twice;
        let eliminations = excluded & targets;
        if eliminations.is_empty() && !matches!(self.query.reach, Reach::Any) {
            return ControlFlow::Continue(());
        }
        (self.visit)(&Fish {
            digit: self.query.digit,
            base: self.base,
            cover,
            base_cells: self.base_cells,
            exo_fins,
            endo_fins: self.endo_fins,
            excluded,
            eliminations,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Solver;
    use std::collections::BTreeSet;
    use sudoku_core::Candidate;

    /// Every elimination set of Franken or mutant fish, by trying all base
    /// and cover combinations against the definition.
    fn by_definition(grid: &Grid, shape: Shape, size: usize, finned: bool) -> BTreeSet<Vec<Candidate>> {
        let mut found = BTreeSet::new();
        for digit in 1..=9u8 {
            let cells = |u: &Unit| grid.positions_in(digit, *u);
            let units: Vec<Unit> = Unit::all().filter(|u| !cells(u).is_empty()).collect();
            let count = |c: u8, units: &[Unit]| units.iter().filter(|u| u.cells().contains(c)).count();
            let has = |units: &[Unit], kind| units.iter().any(|u| u.kind == kind);
            let _ = for_each_combination(&units, size, &mut |bases| {
                let base: Vec<u8> = grid.positions(digit).iter().filter(|&c| count(c, bases) > 0).collect();
                let endo = base.iter().filter(|&&c| count(c, bases) > 1).count();
                if endo > if finned { 2 } else { 0 } {
                    return ControlFlow::Continue(());
                }
                for_each_combination(&units, size, &mut |covers| {
                    let (row, col, boxed) = (UnitKind::Row, UnitKind::Col, UnitKind::Box);
                    let crossing = |a, b| has(bases, a) && !has(bases, b) && has(covers, b) && !has(covers, a);
                    let actual = if !crossing(row, col) && !crossing(col, row) {
                        Shape::Mutant
                    } else if has(bases, boxed) || has(covers, boxed) {
                        Shape::Franken
                    } else {
                        Shape::Basic
                    };
                    let is_fin = |c: u8| count(c, bases) > 1 || count(c, covers) == 0;
                    let fins: Vec<u8> = base.iter().copied().filter(|&c| is_fin(c)).collect();
                    if actual != shape
                        || covers
                            .iter()
                            .any(|u| bases.contains(u) || !base.iter().any(|&c| u.cells().contains(c)))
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
        found
    }

    #[test]
    fn complex_search_matches_the_definition() {
        // Some states of a hard solve, plus HoDoKu's own example.
        let mut grids = vec![
            Grid::parse("52...617.174.536..6.9271..5..5.2...6.9.76..1...6.3...4..759236135261.9.79613.7.5.").unwrap(),
        ];
        let mut grid =
            Grid::parse("1.......2.9.4...5...6...7...5.9.3.......7.......85..4.7.....6...3...9.8...2.....1").unwrap();
        for i in 0.. {
            if i % 16 == 0 {
                grids.push(grid.clone());
            }
            let Some(step) = Solver::default().next_step(&grid) else {
                break;
            };
            step.apply(&mut grid);
        }
        let cases = [
            (Technique::FrankenXWing, Shape::Franken, 2, false),
            (Technique::FinnedFrankenXWing, Shape::Franken, 2, true),
            (Technique::MutantXWing, Shape::Mutant, 2, false),
            (Technique::FinnedMutantXWing, Shape::Mutant, 2, true),
            (Technique::FrankenSwordfish, Shape::Franken, 3, false),
            (Technique::FinnedFrankenSwordfish, Shape::Franken, 3, true),
            (Technique::MutantSwordfish, Shape::Mutant, 3, false),
            (Technique::FinnedMutantSwordfish, Shape::Mutant, 3, true),
        ];
        // Trying all combinations of three sets takes long, so do it only for
        // the grid with the fewest candidates.
        let small = grids
            .iter()
            .map(|g| g.empty_cells().iter().map(|c| g.candidates(c).len()).sum::<u32>())
            .enumerate()
            .filter(|&(_, n)| n > 60)
            .min_by_key(|&(_, n)| n)
            .map_or(0, |(i, _)| i);
        let mut total = 0;
        for (i, grid) in grids.iter().enumerate() {
            for (technique, shape, size, finned) in cases {
                if size > 2 && i != small && i != 0 {
                    continue;
                }
                let mut out = Collector::all();
                let _ = find_complex(grid, technique, shape, size, finned, &mut out);
                let found: BTreeSet<Vec<Candidate>> = out
                    .into_steps()
                    .into_iter()
                    .map(|mut s| {
                        s.eliminations.sort_unstable();
                        s.eliminations
                    })
                    .collect();
                assert_eq!(found, by_definition(grid, shape, size, finned), "{technique}");
                total += found.len();
            }
        }
        assert!(total > 100, "only {total} fish compared");
    }
}
