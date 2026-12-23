//! Chains: Remote Pair, X-Chain, XY-Chain, Nice Loops / AICs and their
//! grouped form.
//!
//! Apart from Remote Pair, the chain techniques share one engine working on
//! the implication graph of nodes: candidates, and for grouped chains also
//! groups of candidates. A chain alternates strong links ("if A is false then
//! B is true") and weak links ("if B is true then C is false"). Starting from
//! a node assumed false and ending on a node proven true shows that at least
//! one of the two ends is true.

use crate::config::Limits;
use crate::step::{Collector, Link, Node, Role, Step};
use crate::technique::Technique;
use std::collections::VecDeque;
use std::ops::ControlFlow;
use sudoku_core::{Candidate, CellSet, DigitSet, Grid, Unit, cell_name, common_units, peers, sees};

/// Restricts which links a chain may use.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ChainKind {
    /// Single digit: conjugate pairs and same-digit weak links.
    X,
    /// Strong links inside bivalue cells, weak links between cells.
    Xy,
    /// Any link (Alternating Inference Chain).
    Aic,
    /// Any link, with at least one group node.
    GroupedAic,
}

/// Adjacency of the implication graph for the current grid.
pub(super) struct Graph {
    /// Every candidate by [`Candidate::index`] (also those not in the grid,
    /// which have no links), then the groups.
    pub nodes: Vec<Node>,
    pub strong: Vec<Vec<u16>>,
    pub weak: Vec<Vec<u16>>,
}

impl Graph {
    pub fn build(grid: &Grid) -> Self {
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
        let nodes = (0..729).map(|i| Candidate::from_index(i).into()).collect();
        Self { nodes, strong, weak }
    }

    /// Adds a node for every group: all candidates of a digit in the
    /// intersection of a line and a box, if there are at least two.
    pub fn add_groups(&mut self, grid: &Grid) {
        for digit in 1..=9u8 {
            let positions = grid.positions(digit);
            let first = self.nodes.len();
            for line in Unit::rows().chain(Unit::cols()) {
                for bx in Unit::boxes() {
                    let cells = positions & line.cells() & bx.cells();
                    if cells.len() > 1 {
                        self.nodes.push(Node { cells, digit });
                        self.strong.push(Vec::new());
                        self.weak.push(Vec::new());
                    }
                }
            }
            let groups = first..self.nodes.len();
            for g in groups.clone() {
                let cells = self.nodes[g].cells;
                let seen = cells.common_peers() & positions;
                for c in seen.iter().map(|c| Candidate::new(c, digit).index()) {
                    self.weak[g].push(c as u16);
                    self.weak[c].push(g as u16);
                }
                for other in groups.clone().filter(|&o| self.nodes[o].cells.is_subset_of(seen)) {
                    self.weak[g].push(other as u16);
                }
                for unit in common_units(cells) {
                    // The other node must hold every other place in the unit.
                    let rest = (positions & unit.cells()) - cells;
                    if let (1, Some(cell)) = (rest.len(), rest.first()) {
                        let c = Candidate::new(cell, digit).index();
                        self.strong[g].push(c as u16);
                        self.strong[c].push(g as u16);
                    } else if let Some(other) = groups.clone().find(|&o| self.nodes[o].cells == rest) {
                        self.strong[g].push(other as u16);
                    }
                }
            }
        }
    }
}

fn link_allowed(kind: ChainKind, from: Node, to: Node, strong: bool) -> bool {
    match kind {
        ChainKind::X => from.digit == to.digit,
        // A strong link within a cell means that the cell is bivalue.
        ChainKind::Xy => (from.cells == to.cells) == strong,
        ChainKind::Aic | ChainKind::GroupedAic => true,
    }
}

/// A chain from `nodes[0]` (assumed false) to `nodes.last()` (then true).
/// Links alternate strong, weak, strong, ...
struct Chain {
    nodes: Vec<Node>,
    /// The cells of all nodes by digit.
    used: [CellSet; 10],
}

impl Chain {
    /// Returns `None` if two nodes share a candidate: that is logically fine
    /// but confusing to read.
    fn new(nodes: Vec<Node>) -> Option<Self> {
        let mut used = [CellSet::EMPTY; 10];
        for n in &nodes {
            let cells = &mut used[n.digit as usize];
            if cells.intersects(n.cells) {
                return None;
            }
            *cells |= n.cells;
        }
        Some(Self { nodes, used })
    }

    fn first(&self) -> Node {
        self.nodes[0]
    }

    fn last(&self) -> Node {
        self.nodes[self.nodes.len() - 1]
    }

    /// Whether the ends are weakly linked, which closes the chain to a loop.
    fn is_loop(&self) -> bool {
        let (a, b) = (self.last(), self.first());
        if a.digit == b.digit {
            b.cells.is_subset_of(a.cells.common_peers())
        } else {
            a.cells == b.cells && !a.is_group()
        }
    }

    /// Candidates the chain proves false.
    fn eliminations(&self, grid: &Grid, is_loop: bool) -> Vec<Candidate> {
        let mut out = Vec::new();
        either_end_eliminations(grid, self.first(), self.last(), &mut out);
        if is_loop {
            // Every weak link of a loop acts as a strong one too, so one of
            // its two nodes is true.
            for i in (1..self.nodes.len()).step_by(2) {
                let next = self.nodes[(i + 1) % self.nodes.len()];
                either_end_eliminations(grid, self.nodes[i], next, &mut out);
            }
            out.retain(|e| !self.used[e.digit as usize].contains(e.cell));
        }
        out
    }

    fn step(&self, technique: Technique, is_loop: bool, eliminations: Vec<Candidate>) -> Step {
        let mut links: Vec<Link> = self
            .nodes
            .windows(2)
            .enumerate()
            .map(|(i, w)| Link {
                from: w[0],
                to: w[1],
                strong: i % 2 == 0,
            })
            .collect();
        if is_loop {
            links.push(Link {
                from: self.last(),
                to: self.first(),
                strong: false,
            });
        }
        let mut notation = self.first().to_string();
        for l in &links {
            notation.push_str(if l.strong { " = " } else { " - " });
            notation.push_str(&l.to.to_string());
        }
        let mut step = Step::new(technique).with_description(notation);
        for (i, n) in self.nodes.iter().enumerate() {
            let role = if i % 2 == 1 { Role::Primary } else { Role::Secondary };
            for c in n.candidates() {
                step.highlight(c.cell, c.digit, role);
            }
        }
        step.links = links;
        for e in eliminations {
            step.eliminate(e.cell, e.digit);
        }
        step
    }
}

/// Whether a node of the path that led to `state` shares a candidate with
/// `node`.
fn on_path(graph: &Graph, parent: &[u16], mut state: usize, node: Node) -> bool {
    loop {
        let n = graph.nodes[state / 2];
        if n.digit == node.digit && n.cells.intersects(node.cells) {
            return true;
        }
        let previous = parent[state] as usize;
        if previous == state {
            return false;
        }
        state = previous;
    }
}

/// Breadth-first search for chains starting at node `start` (assumed false).
/// Calls `found` for every reachable "true" end.
fn search(graph: &Graph, kind: ChainKind, max_links: u8, start: usize, found: &mut dyn FnMut(Chain)) {
    // State index: node * 2 + (1 if the node is "on").
    let states = graph.nodes.len() * 2;
    let mut parent = vec![u16::MAX; states];
    let mut depth = vec![0u8; states];
    let start_state = start * 2;
    parent[start_state] = start_state as u16;
    let mut queue = VecDeque::from([start_state]);
    while let Some(state) = queue.pop_front() {
        let node = state / 2;
        let on = state % 2 == 1;
        if depth[state] >= max_links {
            continue;
        }
        let neighbours = if on { &graph.weak[node] } else { &graph.strong[node] };
        for &next in neighbours {
            let next = next as usize;
            if !link_allowed(kind, graph.nodes[node], graph.nodes[next], !on) {
                continue;
            }
            let next_state = next * 2 + usize::from(!on);
            if parent[next_state] != u16::MAX || on_path(graph, &parent, state, graph.nodes[next]) {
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
                    nodes.push(graph.nodes[s / 2]);
                    if s == start_state {
                        break;
                    }
                    s = parent[s] as usize;
                }
                nodes.reverse();
                if let Some(chain) = Chain::new(nodes) {
                    found(chain);
                }
            }
        }
    }
}

/// Eliminations implied by "`a` or `b` is true".
fn either_end_eliminations(grid: &Grid, a: Node, b: Node, out: &mut Vec<Candidate>) {
    if a.digit == b.digit {
        let targets = (a.cells | b.cells).common_peers() & grid.positions(a.digit);
        out.extend(targets.iter().map(|c| Candidate::new(c, a.digit)));
        return;
    }
    let single = |n: Node| n.cells.first().filter(|_| !n.is_group());
    if let (Some(x), Some(y)) = (single(a), single(b))
        && x == y
    {
        let others = grid.candidates(x).iter().filter(|&d| d != a.digit && d != b.digit);
        out.extend(others.map(|d| Candidate::new(x, d)));
        return;
    }
    // A cell seeing all of the other node cannot hold that node's digit: it
    // holds its own if its node is true.
    for (n, other) in [(a, b), (b, a)] {
        if let Some(cell) = single(n)
            && grid.has_candidate(cell, other.digit)
            && other.cells.common_peers().contains(cell)
        {
            out.push(Candidate::new(cell, other.digit));
        }
    }
}

fn find_chains(
    grid: &Grid,
    kind: ChainKind,
    technique: Technique,
    limits: &Limits,
    out: &mut Collector,
) -> ControlFlow<()> {
    let mut graph = Graph::build(grid);
    if kind == ChainKind::GroupedAic {
        graph.add_groups(grid);
    }
    let want_all = out.wants_all();
    let mut best_len = usize::MAX;
    let mut steps: Vec<(usize, Step)> = Vec::new();
    let candidates = (0..729).filter(|&i| {
        let c = Candidate::from_index(i);
        grid.has_candidate(c.cell, c.digit)
    });
    for start in candidates.chain(729..graph.nodes.len()) {
        search(&graph, kind, limits.chain_links, start, &mut |chain| {
            let len = chain.nodes.len();
            // When only the best step is wanted, ignore longer chains.
            if !want_all && len > best_len {
                return;
            }
            let is_loop = match kind {
                ChainKind::X | ChainKind::Xy if chain.first().digit != chain.last().digit => return,
                ChainKind::X | ChainKind::Xy => false,
                // The plain technique reports chains without groups.
                ChainKind::GroupedAic if !chain.nodes.iter().any(Node::is_group) => return,
                ChainKind::Aic | ChainKind::GroupedAic => chain.is_loop(),
            };
            let eliminations = chain.eliminations(grid, is_loop);
            if !eliminations.is_empty() {
                best_len = best_len.min(len);
                steps.push((len, chain.step(technique, is_loop, eliminations)));
            }
        });
    }
    // Prefer short chains: they are easier to follow.
    steps.sort_by_key(|(len, step)| (*len, std::cmp::Reverse(step.eliminations.len())));
    for (_, step) in steps {
        out.add(step)?;
    }
    ControlFlow::Continue(())
}

pub fn x_chain(grid: &Grid, limits: &Limits, out: &mut Collector) -> ControlFlow<()> {
    find_chains(grid, ChainKind::X, Technique::XChain, limits, out)
}

pub fn xy_chain(grid: &Grid, limits: &Limits, out: &mut Collector) -> ControlFlow<()> {
    find_chains(grid, ChainKind::Xy, Technique::XyChain, limits, out)
}

pub fn nice_loop(grid: &Grid, limits: &Limits, out: &mut Collector) -> ControlFlow<()> {
    find_chains(grid, ChainKind::Aic, Technique::NiceLoop, limits, out)
}

pub fn grouped_nice_loop(grid: &Grid, limits: &Limits, out: &mut Collector) -> ControlFlow<()> {
    find_chains(grid, ChainKind::GroupedAic, Technique::GroupedNiceLoop, limits, out)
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
                        from: Candidate::new(w[0], digits[0]).into(),
                        to: Candidate::new(w[1], digits[0]).into(),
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
