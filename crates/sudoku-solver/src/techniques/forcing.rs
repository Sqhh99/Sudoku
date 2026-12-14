//! Forcing chains (last resort) and Brute Force.
//!
//! Forcing chains assume a candidate and follow the singles it forces:
//! * a contradiction proves the assumption false;
//! * when every candidate of a cell (or every place for a digit in a unit)
//!   forces the same placement, that placement is proven.

use crate::step::{Collector, Role, Step};
use crate::technique::Technique;
use std::ops::ControlFlow;
use sudoku_core::{Candidate, Grid, Unit, cell_name};

/// Result of propagating singles from an assumption.
enum Outcome {
    Contradiction,
    Consistent(Box<Grid>),
}

/// Places `digit` in `cell` and keeps applying naked and hidden singles.
fn propagate(grid: &Grid, cell: u8, digit: u8) -> Outcome {
    let mut g = grid.clone();
    g.set_value(cell, digit);
    loop {
        if !g.dead_cells().is_empty() {
            return Outcome::Contradiction;
        }
        let mut progress = false;
        for c in 0..81u8 {
            if g.value(c) == 0 && g.candidates(c).len() == 1 {
                let d = g.candidates(c).first().unwrap_or_default();
                g.set_value(c, d);
                progress = true;
            }
        }
        for unit in Unit::all() {
            for d in 1..=9u8 {
                let places = g.positions_in(d, unit);
                let placed = unit.cells().iter().any(|c| g.value(c) == d);
                match (places.len(), placed) {
                    (0, false) => return Outcome::Contradiction,
                    (1, false) => {
                        g.set_value(places.first().unwrap_or_default(), d);
                        progress = true;
                    }
                    _ => {}
                }
            }
        }
        if g.first_conflict().is_some() {
            return Outcome::Contradiction;
        }
        if !progress {
            // Singles are exhausted: let cheap techniques prune candidates,
            // which turns plain forcing chains into forcing nets.
            match basic_step(&g) {
                Some(step) => step.apply(&mut g),
                None => return Outcome::Consistent(Box::new(g)),
            }
        }
    }
}

/// Techniques used inside forcing nets to keep branches short.
const NET_TECHNIQUES: [Technique; 4] = [
    Technique::LockedCandidatesPointing,
    Technique::LockedCandidatesClaiming,
    Technique::NakedPair,
    Technique::HiddenPair,
];

fn basic_step(grid: &Grid) -> Option<Step> {
    NET_TECHNIQUES.iter().find_map(|&t| {
        let mut out = Collector::first();
        let _ = super::find(t, grid, &mut out);
        out.into_first()
    })
}

pub fn forcing_chain(grid: &Grid, out: &mut Collector) -> ControlFlow<()> {
    // Contradiction forcing chains.
    for cell in 0..81u8 {
        for digit in grid.candidates(cell).iter() {
            if let Outcome::Contradiction = propagate(grid, cell, digit) {
                let mut step =
                    Step::new(Technique::ForcingChain).with_description(format!("{}={} ⇒ ⊥", cell_name(cell), digit));
                step.highlight(cell, digit, Role::Secondary);
                step.eliminate(cell, digit);
                out.add(step)?;
            }
        }
    }
    // Cell forcing chains.
    for cell in 0..81u8 {
        let cands = grid.candidates(cell);
        if grid.value(cell) != 0 || !(2..=3).contains(&cands.len()) {
            continue;
        }
        let branches: Vec<(Candidate, Outcome)> = cands
            .iter()
            .map(|d| (Candidate::new(cell, d), propagate(grid, cell, d)))
            .collect();
        let label = format!(
            "({}){}",
            crate::step::digits_text(cands).replace('/', ""),
            cell_name(cell)
        );
        report_verity(grid, &label, &branches, out)?;
    }
    // Unit forcing chains.
    for unit in Unit::all() {
        for digit in 1..=9u8 {
            let places = grid.positions_in(digit, unit);
            if !(2..=3).contains(&places.len()) {
                continue;
            }
            let branches: Vec<(Candidate, Outcome)> = places
                .iter()
                .map(|c| (Candidate::new(c, digit), propagate(grid, c, digit)))
                .collect();
            let label = format!(
                "({digit}){} [{unit}]",
                crate::step::compress_cells(&places.iter().collect::<Vec<_>>())
            );
            report_verity(grid, &label, &branches, out)?;
        }
    }
    ControlFlow::Continue(())
}

/// If every non-contradictory branch places the same value somewhere, that
/// value is certain.
fn report_verity(grid: &Grid, label: &str, branches: &[(Candidate, Outcome)], out: &mut Collector) -> ControlFlow<()> {
    let results: Vec<&Grid> = branches
        .iter()
        .filter_map(|(_, o)| match o {
            Outcome::Consistent(g) => Some(g.as_ref()),
            Outcome::Contradiction => None,
        })
        .collect();
    if results.len() != branches.len() {
        return ControlFlow::Continue(()); // contradictions are reported above
    }
    for cell in 0..81u8 {
        if grid.value(cell) != 0 {
            continue;
        }
        let v = results[0].value(cell);
        if v != 0 && results.iter().all(|g| g.value(cell) == v) {
            if branches.iter().any(|(c, _)| c.cell == cell) {
                continue; // the branch cell itself is not a conclusion
            }
            let mut step = Step::new(Technique::ForcingChain)
                .place(cell, v)
                .with_description(format!("{label} ⇒ {}={}", cell_name(cell), v));
            for (c, _) in branches {
                step.highlight(c.cell, c.digit, Role::Secondary);
            }
            step.highlight(cell, v, Role::Primary);
            out.add(step)?;
        }
    }
    ControlFlow::Continue(())
}

/// Places the solution value in the empty cell with the fewest candidates.
pub fn brute_force(grid: &Grid, out: &mut Collector) -> ControlFlow<()> {
    let Some(solution) = sudoku_core::brute_force::solve(grid.values()) else {
        return ControlFlow::Continue(());
    };
    let cell = (0..81u8)
        .filter(|&c| grid.value(c) == 0)
        .min_by_key(|&c| (grid.candidates(c).len(), (c as i32 - 40).abs()));
    let Some(cell) = cell else {
        return ControlFlow::Continue(());
    };
    let digit = solution[cell as usize];
    let mut step = Step::new(Technique::BruteForce)
        .place(cell, digit)
        .with_description(format!("{}={}", cell_name(cell), digit));
    step.highlight(cell, digit, Role::Primary);
    out.add(step)
}
