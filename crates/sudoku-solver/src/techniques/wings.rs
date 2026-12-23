//! XY-Wing, XYZ-Wing and W-Wing.

use crate::step::{Collector, Link, Node, Role, Step};
use crate::technique::Technique;
use std::ops::ControlFlow;
use sudoku_core::{Candidate, CellSet, Grid, Unit, cell_name, peers, sees};

fn cells_with_count(grid: &Grid, n: u32) -> Vec<u8> {
    (0..81u8)
        .filter(|&c| grid.value(c) == 0 && grid.candidates(c).len() == n)
        .collect()
}

/// Pivot `{x,y}` with pincers `{x,z}` and `{y,z}`: one pincer must be `z`.
pub fn xy_wing(grid: &Grid, out: &mut Collector) -> ControlFlow<()> {
    let bivalues = cells_with_count(grid, 2);
    for &pivot in &bivalues {
        let pc = grid.candidates(pivot);
        let wings: Vec<u8> = bivalues
            .iter()
            .copied()
            .filter(|&w| w != pivot && sees(w, pivot) && grid.candidates(w).intersection(pc).len() == 1)
            .collect();
        for (i, &a) in wings.iter().enumerate() {
            for &b in &wings[i + 1..] {
                let (ca, cb) = (grid.candidates(a), grid.candidates(b));
                let za = ca.difference(pc);
                if za != cb.difference(pc) || ca.intersection(pc) == cb.intersection(pc) {
                    continue;
                }
                let z = za.first().unwrap_or_default();
                let targets = CellSet::from_iter([a, b]).common_peers() & grid.positions(z);
                let targets = targets - CellSet::single(pivot);
                if targets.is_empty() {
                    continue;
                }
                let mut step = Step::new(Technique::XyWing).with_description(format!(
                    "{} {} → {},{}",
                    crate::step::digits_text(pc | za),
                    cell_name(pivot),
                    cell_name(a),
                    cell_name(b)
                ));
                for d in pc.iter() {
                    step.highlight(pivot, d, Role::Secondary);
                }
                for w in [a, b] {
                    for d in grid.candidates(w).iter() {
                        step.highlight(w, d, if d == z { Role::Primary } else { Role::Secondary });
                    }
                }
                for t in targets.iter() {
                    step.eliminate(t, z);
                }
                out.add(step)?;
            }
        }
    }
    ControlFlow::Continue(())
}

/// Pivot `{x,y,z}` with pincers `{x,z}` and `{y,z}`; `z` is removed from
/// cells seeing all three.
pub fn xyz_wing(grid: &Grid, out: &mut Collector) -> ControlFlow<()> {
    let bivalues = cells_with_count(grid, 2);
    for pivot in cells_with_count(grid, 3) {
        let pc = grid.candidates(pivot);
        let wings: Vec<u8> = bivalues
            .iter()
            .copied()
            .filter(|&w| sees(w, pivot) && grid.candidates(w).difference(pc).is_empty())
            .collect();
        for (i, &a) in wings.iter().enumerate() {
            for &b in &wings[i + 1..] {
                let (ca, cb) = (grid.candidates(a), grid.candidates(b));
                if ca == cb {
                    continue;
                }
                let common = ca.intersection(cb);
                if common.len() != 1 {
                    continue;
                }
                let z = common.first().unwrap_or_default();
                let targets = CellSet::from_iter([a, b, pivot]).common_peers() & grid.positions(z);
                if targets.is_empty() {
                    continue;
                }
                let mut step = Step::new(Technique::XyzWing).with_description(format!(
                    "{} {} → {},{}",
                    crate::step::digits_text(pc),
                    cell_name(pivot),
                    cell_name(a),
                    cell_name(b)
                ));
                for c in [pivot, a, b] {
                    for d in grid.candidates(c).iter() {
                        step.highlight(c, d, if d == z { Role::Primary } else { Role::Secondary });
                    }
                }
                for t in targets.iter() {
                    step.eliminate(t, z);
                }
                out.add(step)?;
            }
        }
    }
    ControlFlow::Continue(())
}

/// Two identical bivalue cells `{a,b}` connected by a strong link on `b`:
/// one of them must be `a`.
pub fn w_wing(grid: &Grid, out: &mut Collector) -> ControlFlow<()> {
    let bivalues = cells_with_count(grid, 2);
    for (i, &c1) in bivalues.iter().enumerate() {
        for &c2 in &bivalues[i + 1..] {
            let pair = grid.candidates(c1);
            if pair != grid.candidates(c2) || sees(c1, c2) {
                continue;
            }
            for link_digit in pair.iter() {
                let elim_digit = pair
                    .difference(sudoku_core::DigitSet::single(link_digit))
                    .first()
                    .unwrap_or_default();
                let targets = CellSet::from_iter([c1, c2]).common_peers() & grid.positions(elim_digit);
                if targets.is_empty() {
                    continue;
                }
                for unit in Unit::all() {
                    let places = grid.positions_in(link_digit, unit);
                    if places.len() != 2 || places.contains(c1) || places.contains(c2) {
                        continue;
                    }
                    let mut it = places.iter();
                    let (e1, e2) = (it.next().unwrap_or_default(), it.next().unwrap_or_default());
                    let (e1, e2) = if peers(c1).contains(e1) && peers(c2).contains(e2) {
                        (e1, e2)
                    } else if peers(c1).contains(e2) && peers(c2).contains(e1) {
                        (e2, e1)
                    } else {
                        continue;
                    };
                    let mut step = Step::new(Technique::WWing).with_description(format!(
                        "{}/{} {},{} [{} {}]",
                        elim_digit,
                        link_digit,
                        cell_name(c1),
                        cell_name(c2),
                        link_digit,
                        unit
                    ));
                    for c in [c1, c2] {
                        step.highlight(c, elim_digit, Role::Primary);
                        step.highlight(c, link_digit, Role::Secondary);
                    }
                    step.highlight(e1, link_digit, Role::Secondary);
                    step.highlight(e2, link_digit, Role::Secondary);
                    let cand = |c| Node::from(Candidate::new(c, link_digit));
                    step.links = vec![
                        Link {
                            from: cand(c1),
                            to: cand(e1),
                            strong: false,
                        },
                        Link {
                            from: cand(e1),
                            to: cand(e2),
                            strong: true,
                        },
                        Link {
                            from: cand(e2),
                            to: cand(c2),
                            strong: false,
                        },
                    ];
                    for t in targets.iter() {
                        step.eliminate(t, elim_digit);
                    }
                    step.cover_units.push(unit);
                    out.add(step)?;
                }
            }
        }
    }
    ControlFlow::Continue(())
}
