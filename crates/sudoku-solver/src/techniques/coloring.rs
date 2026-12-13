//! Simple Colors (color trap / color wrap) and Multi Colors.

use super::single_digit::strong_links;
use crate::step::{Collector, Role, Step};
use crate::technique::Technique;
use std::ops::ControlFlow;
use sudoku_core::{CellSet, Grid, peers};

/// A connected cluster of conjugate pairs, split into two colours: exactly
/// one of the colours is true.
struct Cluster {
    colors: [CellSet; 2],
}

impl Cluster {
    fn all(&self) -> CellSet {
        self.colors[0] | self.colors[1]
    }
}

fn clusters(grid: &Grid, digit: u8) -> Vec<Cluster> {
    let links = strong_links(grid, digit);
    let mut adjacency: [Vec<u8>; 81] = std::array::from_fn(|_| Vec::new());
    for l in &links {
        adjacency[l.a as usize].push(l.b);
        adjacency[l.b as usize].push(l.a);
    }
    let mut seen = CellSet::EMPTY;
    let mut out = Vec::new();
    for start in 0..81u8 {
        if adjacency[start as usize].is_empty() || seen.contains(start) {
            continue;
        }
        let mut colors = [CellSet::EMPTY; 2];
        let mut stack = vec![(start, 0usize)];
        seen.insert(start);
        while let Some((cell, color)) = stack.pop() {
            colors[color].insert(cell);
            for &next in &adjacency[cell as usize] {
                if !seen.contains(next) {
                    seen.insert(next);
                    stack.push((next, 1 - color));
                }
            }
        }
        out.push(Cluster { colors });
    }
    out
}

/// Cells seeing at least one cell of `set`.
fn seen_by(set: CellSet) -> CellSet {
    set.iter().fold(CellSet::EMPTY, |acc, c| acc | peers(c))
}

fn colored_step(technique: Technique, digit: u8, clusters: &[&Cluster], text: String) -> Step {
    let mut step = Step::new(technique).with_description(text);
    let roles = [[Role::ColorA, Role::ColorB], [Role::ColorC, Role::ColorD]];
    for (cluster, roles) in clusters.iter().zip(roles) {
        for (set, role) in cluster.colors.iter().zip(roles) {
            for c in set.iter() {
                step.highlight(c, digit, role);
            }
        }
    }
    step
}

pub fn simple_colors(grid: &Grid, out: &mut Collector) -> ControlFlow<()> {
    for digit in 1..=9u8 {
        for cluster in clusters(grid, digit) {
            if cluster.all().len() < 4 {
                continue; // a lone conjugate pair is just a locked candidate
            }
            // Color wrap: two cells of one colour see each other.
            for (i, set) in cluster.colors.iter().enumerate() {
                if set.iter().any(|c| peers(c).intersects(*set)) {
                    let mut step = colored_step(
                        Technique::SimpleColors,
                        digit,
                        &[&cluster],
                        format!("{digit} (wrap)"),
                    );
                    for c in cluster.colors[i].iter() {
                        step.eliminate(c, digit);
                    }
                    out.add(step)?;
                }
            }
            // Color trap: a candidate sees both colours.
            let targets = seen_by(cluster.colors[0]) & seen_by(cluster.colors[1]) & grid.positions(digit);
            let targets = targets - cluster.all();
            if !targets.is_empty() {
                let mut step = colored_step(
                    Technique::SimpleColors,
                    digit,
                    &[&cluster],
                    format!("{digit} (trap)"),
                );
                for t in targets.iter() {
                    step.eliminate(t, digit);
                }
                out.add(step)?;
            }
        }
    }
    ControlFlow::Continue(())
}

pub fn multi_colors(grid: &Grid, out: &mut Collector) -> ControlFlow<()> {
    for digit in 1..=9u8 {
        let clusters = clusters(grid, digit);
        for (i, c1) in clusters.iter().enumerate() {
            for (j, c2) in clusters.iter().enumerate() {
                if i == j {
                    continue;
                }
                for a in 0..2 {
                    let seen_a = seen_by(c1.colors[a]);
                    // Type 2: colour a sees both colours of the other cluster,
                    // so colour a is false.
                    if seen_a.intersects(c2.colors[0]) && seen_a.intersects(c2.colors[1]) {
                        let mut step = colored_step(
                            Technique::MultiColors,
                            digit,
                            &[c1, c2],
                            format!("{digit} (2)"),
                        );
                        for c in c1.colors[a].iter() {
                            step.eliminate(c, digit);
                        }
                        out.add(step)?;
                    }
                    if i > j {
                        continue; // type 1 is symmetric
                    }
                    for b in 0..2 {
                        if !seen_a.intersects(c2.colors[b]) {
                            continue;
                        }
                        // Colours a and b exclude each other, so the opposite
                        // of a or the opposite of b is true.
                        let (oa, ob) = (c1.colors[1 - a], c2.colors[1 - b]);
                        let targets = seen_by(oa) & seen_by(ob) & grid.positions(digit);
                        let targets = targets - c1.all() - c2.all();
                        if targets.is_empty() {
                            continue;
                        }
                        let mut step = colored_step(
                            Technique::MultiColors,
                            digit,
                            &[c1, c2],
                            format!("{digit} (1)"),
                        );
                        for t in targets.iter() {
                            step.eliminate(t, digit);
                        }
                        out.add(step)?;
                    }
                }
            }
        }
    }
    ControlFlow::Continue(())
}
