//! Chains: Remote Pair, X-Chain, XY-Chain and Nice Loops / AICs.
//!
//! All chain techniques share one engine working on the implication graph of
//! candidates. A chain alternates strong links ("if A is false then B is
//! true") and weak links ("if B is true then C is false"). Starting from a
//! candidate assumed false and ending on a candidate proven true shows that
//! at least one of the two endpoints is true.

use crate::step::{Collector, Link, Role, Step};
use crate::technique::Technique;
use std::collections::VecDeque;
use std::fmt::Write as _;
use std::ops::ControlFlow;
use sudoku_core::{Candidate, CellSet, DigitSet, Grid, cell_name, peers, sees};

/// Restricts which links a chain may use.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ChainKind {
    /// Single digit: conjugate pairs and same-digit weak links.
    X,
    /// Strong links inside bivalue cells, weak links between cells.
    Xy,
    /// Any link (Alternating Inference Chain).
    Aic,
}

const MAX_CHAIN_LINKS: usize = 24;

/// Adjacency of the implication graph for the current grid.
struct Graph {
    strong: Vec<Vec<u16>>,
    weak: Vec<Vec<u16>>,
}

impl Graph {
    fn build(grid: &Grid) -> Self {
        let mut strong = vec![Vec::new(); 729];
        let mut weak = vec![Vec::new(); 729];
        for cell in 0..81u8 {
            let cands = grid.candidates(cell);
            for d in cands.iter() {
                let me = Candidate::new(cell, d).index();
                // Inside the cell.
                for other in cands.iter().filter(|&o| o != d) {
                    let idx = Candidate::new(cell, other).index() as u16;
                    weak[me].push(idx);
                    if cands.len() == 2 {
                        strong[me].push(idx);
                    }
                }
                // Same digit in peer cells.
                for p in (peers(cell) & grid.positions(d)).iter() {
                    weak[me].push(Candidate::new(p, d).index() as u16);
                }
                for u in sudoku_core::units::units_of(cell) {
                    let places = grid.positions_in(d, u);
                    if places.len() == 2 {
                        let other = (places - CellSet::single(cell)).first().unwrap_or_default();
                        let idx = Candidate::new(other, d).index() as u16;
                        if !strong[me].contains(&idx) {
                            strong[me].push(idx);
                        }
                    }
                }
            }
        }
        Self { strong, weak }
    }
}

fn link_allowed(kind: ChainKind, grid: &Grid, from: Candidate, to: Candidate, strong: bool) -> bool {
    match kind {
        ChainKind::X => from.digit == to.digit,
        ChainKind::Xy => {
            if strong {
                from.cell == to.cell && grid.candidates(from.cell).len() == 2
            } else {
                from.cell != to.cell && from.digit == to.digit
            }
        }
        ChainKind::Aic => true,
    }
}

/// A chain from `nodes[0]` (assumed false) to `nodes.last()` (then true).
/// Links alternate strong, weak, strong, ...
struct Chain {
    nodes: Vec<Candidate>,
}

impl Chain {
    fn notation(&self) -> String {
        let mut s = String::new();
        for (i, n) in self.nodes.iter().enumerate() {
            if i > 0 {
                s.push_str(if i % 2 == 1 { " = " } else { " - " });
            }
            let _ = write!(s, "({}){}", n.digit, cell_name(n.cell));
        }
        s
    }

    fn links(&self) -> Vec<Link> {
        self.nodes
            .windows(2)
            .enumerate()
            .map(|(i, w)| Link {
                from: w[0],
                to: w[1],
                strong: i % 2 == 0,
            })
            .collect()
    }
}

/// Breadth-first search for chains starting at `start` (assumed false).
/// Calls `found` for every reachable "true" endpoint.
fn search(grid: &Grid, graph: &Graph, kind: ChainKind, start: Candidate, found: &mut dyn FnMut(Chain)) {
    // State index: candidate * 2 + (1 if the candidate is "on").
    let mut parent = vec![u16::MAX; 729 * 2];
    let mut depth = vec![0u8; 729 * 2];
    let start_state = start.index() * 2;
    parent[start_state] = start_state as u16;
    let mut queue = VecDeque::from([start_state]);
    while let Some(state) = queue.pop_front() {
        let node = Candidate::from_index(state / 2);
        let on = state % 2 == 1;
        if depth[state] as usize >= MAX_CHAIN_LINKS {
            continue;
        }
        let neighbours = if on {
            &graph.weak[node.index()]
        } else {
            &graph.strong[node.index()]
        };
        for &next in neighbours {
            let next_c = Candidate::from_index(next as usize);
            if !link_allowed(kind, grid, node, next_c, !on) {
                continue;
            }
            let next_state = next as usize * 2 + usize::from(!on);
            if parent[next_state] != u16::MAX {
                continue;
            }
            parent[next_state] = state as u16;
            depth[next_state] = depth[state] + 1;
            queue.push_back(next_state);
            if !on && depth[next_state] >= 3 {
                // Reached an "on" node: rebuild the chain.
                let mut nodes = Vec::with_capacity(depth[next_state] as usize + 1);
                let mut s = next_state;
                loop {
                    nodes.push(Candidate::from_index(s / 2));
                    if s == start_state {
                        break;
                    }
                    s = parent[s] as usize;
                }
                nodes.reverse();
                // Keep only simple chains: a node repeated in both states is
                // logically fine but confusing to read.
                let mut uniq: Vec<usize> = nodes.iter().map(|n| n.index()).collect();
                uniq.sort_unstable();
                uniq.dedup();
                if uniq.len() == nodes.len() {
                    found(Chain { nodes });
                }
            }
        }
    }
}

/// Eliminations implied by "`a` or `b` is true".
fn endpoint_eliminations(grid: &Grid, a: Candidate, b: Candidate, out: &mut Vec<Candidate>) {
    if a.digit == b.digit {
        let targets = CellSet::from_iter([a.cell, b.cell]).common_peers() & grid.positions(a.digit);
        out.extend(targets.iter().map(|c| Candidate::new(c, a.digit)));
    } else if a.cell == b.cell {
        for d in grid.candidates(a.cell).iter() {
            if d != a.digit && d != b.digit {
                out.push(Candidate::new(a.cell, d));
            }
        }
    } else if sees(a.cell, b.cell) {
        if grid.has_candidate(a.cell, b.digit) {
            out.push(Candidate::new(a.cell, b.digit));
        }
        if grid.has_candidate(b.cell, a.digit) {
            out.push(Candidate::new(b.cell, a.digit));
        }
    }
}

/// For a closed loop every weak link acts as a strong one, which removes the
/// linked digit from cells seeing both ends (or other digits of a cell).
fn loop_eliminations(grid: &Grid, nodes: &[Candidate], out: &mut Vec<Candidate>) {
    let n = nodes.len();
    for i in (1..n).step_by(2) {
        let (u, v) = (nodes[i], nodes[(i + 1) % n]);
        endpoint_eliminations(grid, u, v, out);
    }
}

fn is_weakly_linked(a: Candidate, b: Candidate) -> bool {
    (a.cell == b.cell && a.digit != b.digit) || (a.digit == b.digit && sees(a.cell, b.cell))
}

fn chain_step(grid: &Grid, technique: Technique, chain: &Chain, is_loop: bool) -> Step {
    let mut elims = Vec::new();
    let (first, last) = (chain.nodes[0], *chain.nodes.last().unwrap_or(&chain.nodes[0]));
    endpoint_eliminations(grid, first, last, &mut elims);
    if is_loop {
        loop_eliminations(grid, &chain.nodes, &mut elims);
    }
    let mut notation = chain.notation();
    if is_loop {
        // Close the loop back to the first node.
        let _ = write!(notation, " - ({}){}", first.digit, cell_name(first.cell));
    }
    let mut step = Step::new(technique).with_description(notation);
    for (i, n) in chain.nodes.iter().enumerate() {
        step.highlight(
            n.cell,
            n.digit,
            if i % 2 == 1 { Role::Primary } else { Role::Secondary },
        );
    }
    step.links = chain.links();
    if is_loop {
        step.links.push(Link {
            from: last,
            to: first,
            strong: false,
        });
    }
    let chain_set: Vec<Candidate> = chain.nodes.clone();
    for e in elims {
        if !chain_set.contains(&e) || !is_loop {
            step.eliminate(e.cell, e.digit);
        }
    }
    step
}

fn find_chains(grid: &Grid, kind: ChainKind, technique: Technique, out: &mut Collector) -> ControlFlow<()> {
    let graph = Graph::build(grid);
    let want_all = out.wants_all();
    let mut best_len = usize::MAX;
    let mut steps: Vec<(usize, Step)> = Vec::new();
    for cell in 0..81u8 {
        for digit in grid.candidates(cell).iter() {
            let start = Candidate::new(cell, digit);
            search(grid, &graph, kind, start, &mut |chain| {
                let len = chain.nodes.len();
                // When only the best step is wanted, ignore longer chains.
                if !want_all && len > best_len {
                    return;
                }
                let last = *chain.nodes.last().unwrap_or(&start);
                if kind != ChainKind::Aic && last.digit != start.digit {
                    return;
                }
                let is_loop = kind == ChainKind::Aic && is_weakly_linked(last, start);
                let mut elims = Vec::new();
                endpoint_eliminations(grid, start, last, &mut elims);
                if is_loop {
                    loop_eliminations(grid, &chain.nodes, &mut elims);
                }
                if elims.is_empty() {
                    return;
                }
                let step = chain_step(grid, technique, &chain, is_loop);
                if step.is_productive() {
                    best_len = best_len.min(len);
                    steps.push((len, step));
                }
            });
        }
    }
    // Prefer short chains: they are easier to follow.
    steps.sort_by_key(|(len, step)| (*len, std::cmp::Reverse(step.eliminations.len())));
    for (_, step) in steps {
        out.add(step)?;
    }
    ControlFlow::Continue(())
}

pub fn x_chain(grid: &Grid, out: &mut Collector) -> ControlFlow<()> {
    find_chains(grid, ChainKind::X, Technique::XChain, out)
}

pub fn xy_chain(grid: &Grid, out: &mut Collector) -> ControlFlow<()> {
    find_chains(grid, ChainKind::Xy, Technique::XyChain, out)
}

pub fn nice_loop(grid: &Grid, out: &mut Collector) -> ControlFlow<()> {
    find_chains(grid, ChainKind::Aic, Technique::NiceLoop, out)
}

/// Remote Pair: a chain of cells with the same two candidates where each cell
/// sees the next. Cells an odd distance apart hold different digits, so any
/// cell seeing both loses both digits.
pub fn remote_pair(grid: &Grid, out: &mut Collector) -> ControlFlow<()> {
    let bivalues: Vec<u8> = (0..81u8).filter(|&c| grid.candidates(c).len() == 2).collect();
    let mut pairs: Vec<DigitSet> = bivalues.iter().map(|&c| grid.candidates(c)).collect();
    pairs.sort_by_key(|p| p.bits());
    pairs.dedup();
    for pair in pairs {
        let cells: Vec<u8> = bivalues
            .iter()
            .copied()
            .filter(|&c| grid.candidates(c) == pair)
            .collect();
        if cells.len() < 4 {
            continue;
        }
        for &start in &cells {
            // BFS over the cells with this pair.
            let mut parent = [u8::MAX; 81];
            let mut dist = [u8::MAX; 81];
            dist[start as usize] = 0;
            parent[start as usize] = start;
            let mut queue = VecDeque::from([start]);
            while let Some(c) = queue.pop_front() {
                for &n in &cells {
                    if dist[n as usize] == u8::MAX && sees(c, n) {
                        dist[n as usize] = dist[c as usize] + 1;
                        parent[n as usize] = c;
                        queue.push_back(n);
                    }
                }
            }
            for &end in &cells {
                let d = dist[end as usize];
                if end <= start || d == u8::MAX || d < 3 || d % 2 == 0 {
                    continue;
                }
                let mut path = vec![end];
                let mut c = end;
                while c != start {
                    c = parent[c as usize];
                    path.push(c);
                }
                path.reverse();
                let path_set: CellSet = path.iter().copied().collect();
                let targets = CellSet::from_iter([start, end]).common_peers() - path_set;
                let mut step = Step::new(Technique::RemotePair).with_description(format!(
                    "{} {}",
                    crate::step::digits_text(pair),
                    path.iter().map(|&c| cell_name(c)).collect::<Vec<_>>().join(" - ")
                ));
                let digits: Vec<u8> = pair.iter().collect();
                for (i, &c) in path.iter().enumerate() {
                    step.highlight(c, digits[0], if i % 2 == 0 { Role::ColorA } else { Role::ColorB });
                    step.highlight(c, digits[1], if i % 2 == 0 { Role::ColorB } else { Role::ColorA });
                }
                for w in path.windows(2) {
                    step.links.push(Link {
                        from: Candidate::new(w[0], digits[0]),
                        to: Candidate::new(w[1], digits[0]),
                        strong: false,
                    });
                }
                for t in targets.iter() {
                    for &d in &digits {
                        if grid.has_candidate(t, d) {
                            step.eliminate(t, d);
                        }
                    }
                }
                out.add(step)?;
            }
        }
    }
    ControlFlow::Continue(())
}
