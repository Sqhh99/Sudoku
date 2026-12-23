//! Single-digit patterns: Skyscraper, 2-String Kite, Turbot Fish and Empty
//! Rectangle, and the dual forms of the kite and the rectangle.

use crate::step::{Collector, Link, Node, Role, Step};
use crate::technique::Technique;
use std::ops::ControlFlow;
use sudoku_core::{Candidate, CellSet, Grid, Unit, UnitKind, box_of, cell_at, cell_name, col_of, row_of, sees};

/// A conjugate pair: the only two places for a digit in a unit.
#[derive(Clone, Copy)]
pub struct StrongLink {
    pub a: u8,
    pub b: u8,
    pub unit: Unit,
}

pub fn strong_links(grid: &Grid, digit: u8) -> Vec<StrongLink> {
    let mut out: Vec<StrongLink> = Vec::new();
    for unit in Unit::all() {
        let places = grid.positions_in(digit, unit);
        if places.len() == 2 {
            let mut it = places.iter();
            let (a, b) = (it.next().unwrap_or_default(), it.next().unwrap_or_default());
            // A pair inside both a line and a box is the same link; keep one.
            if !out.iter().any(|l| l.a == a && l.b == b) {
                out.push(StrongLink { a, b, unit });
            }
        }
    }
    out
}

/// Skyscraper, 2-String Kite and Turbot Fish are all a chain of the form
/// `X = x - y = Y`; they differ only in the units the links live in.
pub fn turbot_family(grid: &Grid, wanted: Technique, out: &mut Collector) -> ControlFlow<()> {
    for digit in 1..=9u8 {
        let links = strong_links(grid, digit);
        for (i, l1) in links.iter().enumerate() {
            for l2 in &links[i + 1..] {
                if [l2.a, l2.b].iter().any(|&c| c == l1.a || c == l1.b) {
                    continue;
                }
                for (x, outer1) in [(l1.a, l1.b), (l1.b, l1.a)] {
                    for (y, outer2) in [(l2.a, l2.b), (l2.b, l2.a)] {
                        if !sees(x, y) {
                            continue;
                        }
                        let Some(technique) = classify(l1, l2, x, y, outer1, outer2) else {
                            continue;
                        };
                        if technique != wanted {
                            continue;
                        }
                        let targets =
                            (CellSet::single(outer1) | CellSet::single(outer2)).common_peers() & grid.positions(digit);
                        let targets = targets - CellSet::from_iter([x, y]);
                        if targets.is_empty() {
                            continue;
                        }
                        let mut step = Step::new(technique).with_description(format!(
                            "{} {} ({}={}-{}={})",
                            digit,
                            [l1.unit.to_string(), l2.unit.to_string()].join(","),
                            cell_name(outer1),
                            cell_name(x),
                            cell_name(y),
                            cell_name(outer2)
                        ));
                        step.highlight(outer1, digit, Role::Primary);
                        step.highlight(x, digit, Role::Secondary);
                        step.highlight(y, digit, Role::Primary);
                        step.highlight(outer2, digit, Role::Secondary);
                        let cand = |c| Node::from(Candidate::new(c, digit));
                        step.links = vec![
                            Link {
                                from: cand(outer1),
                                to: cand(x),
                                strong: true,
                            },
                            Link {
                                from: cand(x),
                                to: cand(y),
                                strong: false,
                            },
                            Link {
                                from: cand(y),
                                to: cand(outer2),
                                strong: true,
                            },
                        ];
                        for t in targets.iter() {
                            step.eliminate(t, digit);
                        }
                        step.base_units = vec![l1.unit, l2.unit];
                        out.add(step)?;
                    }
                }
            }
        }
    }
    ControlFlow::Continue(())
}

fn classify(l1: &StrongLink, l2: &StrongLink, x: u8, y: u8, o1: u8, o2: u8) -> Option<Technique> {
    let (k1, k2) = (l1.unit.kind, l2.unit.kind);
    if k1 == k2 && k1 != UnitKind::Box {
        // Parallel lines: the inner ends share a cross line.
        let same_cross = if k1 == UnitKind::Row {
            col_of(x) == col_of(y)
        } else {
            row_of(x) == row_of(y)
        };
        let outer_aligned = if k1 == UnitKind::Row {
            col_of(o1) == col_of(o2)
        } else {
            row_of(o1) == row_of(o2)
        };
        if same_cross {
            // Aligned outer ends would form an X-Wing instead.
            return (!outer_aligned).then_some(Technique::Skyscraper);
        }
        return Some(Technique::TurbotFish);
    }
    if k1 != UnitKind::Box && k2 != UnitKind::Box && box_of(x) == box_of(y) {
        return Some(Technique::TwoStringKite);
    }
    Some(Technique::TurbotFish)
}

pub fn empty_rectangle(grid: &Grid, out: &mut Collector) -> ControlFlow<()> {
    for digit in 1..=9u8 {
        let conjugate_cols: Vec<StrongLink> = (0..9).filter_map(|c| two_places(grid, digit, Unit::col(c))).collect();
        let conjugate_rows: Vec<StrongLink> = (0..9).filter_map(|r| two_places(grid, digit, Unit::row(r))).collect();
        for b in 0..9u8 {
            let bx = Unit::boxed(b);
            let places = grid.positions_in(digit, bx);
            if places.len() < 2 {
                continue;
            }
            let (r0, c0) = ((b / 3) * 3, (b % 3) * 3);
            for r in r0..r0 + 3 {
                for c in c0..c0 + 3 {
                    let arms = (Unit::row(r).cells() | Unit::col(c).cells()) & bx.cells();
                    if !places.is_subset_of(arms)
                        || places.is_subset_of(Unit::row(r).cells())
                        || places.is_subset_of(Unit::col(c).cells())
                    {
                        continue;
                    }
                    // Conjugate pair in a column outside the box, one end on row r.
                    for link in &conjugate_cols {
                        let x = col_of(link.a);
                        if (c0..c0 + 3).contains(&x) {
                            continue;
                        }
                        for (q, p) in [(link.a, link.b), (link.b, link.a)] {
                            if row_of(q) != r || (r0..r0 + 3).contains(&row_of(p)) {
                                continue;
                            }
                            let target = cell_at(row_of(p), c);
                            if grid.has_candidate(target, digit) {
                                out.add(er_step(digit, bx, places, *link, q, p, target))?;
                            }
                        }
                    }
                    // Conjugate pair in a row outside the box, one end on column c.
                    for link in &conjugate_rows {
                        let y = row_of(link.a);
                        if (r0..r0 + 3).contains(&y) {
                            continue;
                        }
                        for (q, p) in [(link.a, link.b), (link.b, link.a)] {
                            if col_of(q) != c || (c0..c0 + 3).contains(&col_of(p)) {
                                continue;
                            }
                            let target = cell_at(r, col_of(p));
                            if grid.has_candidate(target, digit) {
                                out.add(er_step(digit, bx, places, *link, q, p, target))?;
                            }
                        }
                    }
                }
            }
        }
    }
    ControlFlow::Continue(())
}

fn two_places(grid: &Grid, digit: u8, unit: Unit) -> Option<StrongLink> {
    let places = grid.positions_in(digit, unit);
    if places.len() != 2 {
        return None;
    }
    let mut it = places.iter();
    Some(StrongLink {
        a: it.next()?,
        b: it.next()?,
        unit,
    })
}

fn er_step(digit: u8, bx: Unit, places: CellSet, link: StrongLink, q: u8, p: u8, target: u8) -> Step {
    let mut step = Step::new(Technique::EmptyRectangle).with_description(format!(
        "{} {} ({}={})",
        digit,
        bx,
        cell_name(q),
        cell_name(p)
    ));
    for c in places.iter() {
        step.highlight(c, digit, Role::Primary);
    }
    step.highlight(q, digit, Role::Secondary);
    step.highlight(p, digit, Role::Secondary);
    step.links.push(Link {
        from: Candidate::new(q, digit).into(),
        to: Candidate::new(p, digit).into(),
        strong: true,
    });
    step.eliminate(target, digit);
    step.base_units = vec![bx];
    step.cover_units = vec![link.unit];
    step
}

/// Two 2-String Kites joined through the same two box cells, each using the
/// other line of both, so that they eliminate different candidates.
pub fn dual_two_string_kite(grid: &Grid, out: &mut Collector) -> ControlFlow<()> {
    let mut kites = Collector::all();
    let _ = turbot_family(grid, Technique::TwoStringKite, &mut kites);
    // The weak link in the middle joins the two cells in the box.
    let pair = |s: &Step| (s.links[1].from.digit, s.links[1].from.cells | s.links[1].to.cells);
    join_pairs(Technique::DualTwoStringKite, &kites.into_steps(), &pair, out)
}

/// Two Empty Rectangles in the same box, with different eliminations.
pub fn dual_empty_rectangle(grid: &Grid, out: &mut Collector) -> ControlFlow<()> {
    let mut rectangles = Collector::all();
    let _ = empty_rectangle(grid, &mut rectangles);
    let boxed = |s: &Step| (s.eliminations[0].digit, s.base_units[0].cells());
    join_pairs(Technique::DualEmptyRectangle, &rectangles.into_steps(), &boxed, out)
}

/// Joins every two steps that share a key into one with the eliminations of
/// both, if they differ.
fn join_pairs(
    technique: Technique,
    steps: &[Step],
    key: &dyn Fn(&Step) -> (u8, CellSet),
    out: &mut Collector,
) -> ControlFlow<()> {
    for (i, a) in steps.iter().enumerate() {
        for b in steps[i + 1..].iter().filter(|b| key(a) == key(b)) {
            let covers = |x: &Step, y: &Step| y.eliminations.iter().all(|e| x.eliminations.contains(e));
            if covers(a, b) || covers(b, a) {
                continue;
            }
            let mut dual = Step::new(technique).with_description(format!("{} + {}", a.description, b.description));
            for s in [a, b] {
                for &(c, role) in &s.highlights {
                    dual.highlight(c.cell, c.digit, role);
                }
                for e in &s.eliminations {
                    dual.eliminate(e.cell, e.digit);
                }
                for l in &s.links {
                    let same = |o: &Link| (o.from, o.to) == (l.from, l.to) || (o.from, o.to) == (l.to, l.from);
                    if !dual.links.iter().any(same) {
                        dual.links.push(*l);
                    }
                }
                for (mine, theirs) in [
                    (&mut dual.base_units, &s.base_units),
                    (&mut dual.cover_units, &s.cover_units),
                ] {
                    for u in theirs {
                        if !mine.contains(u) {
                            mine.push(*u);
                        }
                    }
                }
            }
            out.add(dual)?;
        }
    }
    ControlFlow::Continue(())
}
