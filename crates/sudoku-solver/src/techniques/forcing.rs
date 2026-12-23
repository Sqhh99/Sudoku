//! Forcing chains and nets, Kraken fish, and Brute Force as the last resort.
//!
//! Both forcing techniques work with statements: a candidate (or a group of
//! candidates, see [`Node`]) is on or off. A node that is on turns off all it
//! sees; the last node left in a cell or unit is turned on. In a chain every
//! conclusion has a single cause, in a net it may need several.
//!
//! For each candidate, a [`Table`] holds all that follows from it being on,
//! and another all that follows from it being off. They prove a result by
//! * contradiction: an assumption turns a node both on and off, or leaves a
//!   cell or unit without a candidate, so the assumption is false;
//! * verity: all candidates of a cell or unit, or both states of a candidate,
//!   lead to the same statement, so it is true.

use super::chains::Graph;
use super::fish::{self, Fish, Query, Reach, Shape};
use crate::step::{Collector, Link, Node, Role, Step, compress_cells, digits_text};
use crate::technique::Technique;
use std::collections::HashSet;
use std::ops::ControlFlow;
use sudoku_core::{Candidate, CellSet, Grid, Unit, cell_name};

/// A statement: `node * 2`, plus 1 if the node is on.
type Statement = u16;

fn is_on(s: Statement) -> bool {
    s % 2 == 1
}

fn opposite(s: Statement) -> Statement {
    s ^ 1
}

fn node_of(s: Statement) -> usize {
    s as usize / 2
}

/// A cell, or a digit in a unit: one of its candidates is on.
struct Region {
    unit: Option<Unit>,
    /// Node numbers of its candidates.
    nodes: Vec<u16>,
}

/// `result` holds once all of `causes` hold.
struct Rule {
    causes: Vec<Statement>,
    result: Statement,
}

/// Everything that can be concluded from statements in the current grid.
struct Rules {
    /// The candidates of the grid, then the groups.
    nodes: Vec<Node>,
    /// How many nodes are candidates.
    candidates: usize,
    /// Candidates that are alone in a cell or unit: plain singles, which
    /// need no proof.
    singles: Vec<u16>,
    /// The regions with several candidates.
    regions: Vec<Region>,
    /// The regions of each node; none for groups.
    regions_of: Vec<Vec<u16>>,
    /// What each statement implies on its own.
    implied: Vec<Vec<Statement>>,
    /// Rules with several causes; only nets have them.
    joint: Vec<Rule>,
    /// The joint rules that each statement is a cause of.
    joint_of: Vec<Vec<u16>>,
}

impl Rules {
    fn new(grid: &Grid, net: bool) -> Self {
        let mut graph = Graph::build(grid);
        graph.add_groups(grid);
        // Renumber the nodes without the candidates that are not in the grid.
        let kept: Vec<usize> = (0..graph.nodes.len())
            .filter(|&i| i >= 729 || graph.nodes[i].candidates().all(|c| grid.has_candidate(c.cell, c.digit)))
            .collect();
        let mut number = vec![u16::MAX; graph.nodes.len()];
        for (new, &old) in kept.iter().enumerate() {
            number[old] = new as u16;
        }
        let nodes: Vec<Node> = kept.iter().map(|&i| graph.nodes[i]).collect();
        let candidates = kept.iter().filter(|&&i| i < 729).count();
        let number_of = |cell, digit| number[Candidate::new(cell, digit).index()];

        let mut implied = Vec::with_capacity(nodes.len() * 2);
        for &old in &kept {
            implied.push(graph.strong[old].iter().map(|&n| number[n as usize] * 2 + 1).collect());
            // Groups first: turning on the rest of a unit then has one cause.
            let (single, groups): (Vec<u16>, Vec<u16>) = graph.weak[old].iter().partition(|&&n| n < 729);
            implied.push(groups.iter().chain(&single).map(|&n| number[n as usize] * 2).collect());
        }

        let mut regions = Vec::new();
        let mut joint = Vec::new();
        for cell in 0..81u8 {
            let nodes: Vec<u16> = grid.candidates(cell).iter().map(|d| number_of(cell, d)).collect();
            regions.push(Region { unit: None, nodes });
        }
        for unit in Unit::all() {
            for digit in 1..=9u8 {
                let places = grid.positions_in(digit, unit);
                let nodes = places.iter().map(|c| number_of(c, digit)).collect();
                regions.push(Region {
                    unit: Some(unit),
                    nodes,
                });
            }
        }
        let singles = regions
            .iter()
            .filter(|r| r.nodes.len() == 1)
            .map(|r| r.nodes[0])
            .collect();
        regions.retain(|r| r.nodes.len() > 1);
        let mut regions_of = vec![Vec::new(); nodes.len()];
        for (i, region) in regions.iter().enumerate() {
            for &n in &region.nodes {
                regions_of[n as usize].push(i as u16);
            }
        }
        if net {
            for region in &regions {
                let mut add = |result: usize, in_result: &dyn Fn(u16) -> bool| {
                    let rest = region.nodes.iter().filter(|&&n| !in_result(n));
                    let causes: Vec<Statement> = rest.map(|&n| n * 2).collect();
                    if causes.len() > 1 {
                        let result = result as Statement * 2 + 1;
                        joint.push(Rule { causes, result });
                    }
                };
                for &n in &region.nodes {
                    add(n as usize, &|m| m == n);
                }
                let Some(unit) = region.unit else { continue };
                let digit = nodes[region.nodes[0] as usize].digit;
                for (g, group) in nodes.iter().enumerate().skip(candidates) {
                    if group.digit == digit && group.cells.is_subset_of(unit.cells()) {
                        add(g, &|m| nodes[m as usize].cells.is_subset_of(group.cells));
                    }
                }
            }
        }
        let mut joint_of = vec![Vec::new(); nodes.len() * 2];
        for (i, rule) in joint.iter().enumerate() {
            for &c in &rule.causes {
                joint_of[c as usize].push(i as u16);
            }
        }
        Self {
            nodes,
            candidates,
            singles,
            regions,
            regions_of,
            implied,
            joint,
            joint_of,
        }
    }

    fn text(&self, s: Statement) -> String {
        let node = self.nodes[node_of(s)];
        let cells: Vec<u8> = node.cells.iter().collect();
        let sign = if is_on(s) { "=" } else { "<>" };
        format!("{}{sign}{}", compress_cells(&cells), node.digit)
    }

    fn region_text(&self, region: &Region) -> String {
        let nodes = || region.nodes.iter().map(|&n| self.nodes[n as usize]);
        let digits = digits_text(nodes().map(|n| n.digit));
        let cells = nodes().fold(CellSet::EMPTY, |acc, n| acc | n.cells);
        match region.unit {
            Some(unit) => format!("({}){unit}", self.nodes[region.nodes[0] as usize].digit),
            None => format!(
                "({}){}",
                digits.replace('/', ""),
                cell_name(cells.first().unwrap_or_default())
            ),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Cause {
    /// The statement does not follow.
    Unknown,
    Assumed,
    Single(Statement),
    Joint(u16),
}

/// Why an assumption is impossible.
#[derive(Clone, Copy)]
enum Conflict {
    /// The node is both on and off.
    Node(u16),
    /// All candidates of the region are off.
    Region(u16),
}

/// All that follows from one assumption.
struct Table {
    /// The statements, causes before results.
    order: Vec<Statement>,
    /// Why each statement holds.
    cause: Vec<Cause>,
    conflicts: Vec<Conflict>,
}

impl Table {
    /// Follows the rules breadth first, so that proofs are short. With
    /// `stop_at_conflict`, only conclusions just as close as the first
    /// conflict are added.
    fn new(rules: &Rules, assumption: Statement, stop_at_conflict: bool) -> Self {
        let mut cause = vec![Cause::Unknown; rules.nodes.len() * 2];
        let mut order = vec![assumption];
        let mut conflicts = Vec::new();
        let mut open: Vec<u8> = rules.joint.iter().map(|r| r.causes.len() as u8).collect();
        let mut left: Vec<u8> = rules.regions.iter().map(|r| r.nodes.len() as u8).collect();
        cause[assumption as usize] = Cause::Assumed;
        let mut next = 0;
        let mut level_end = 1;
        while next < order.len() {
            if next == level_end {
                if stop_at_conflict && !conflicts.is_empty() {
                    break;
                }
                level_end = order.len();
            }
            let s = order[next];
            next += 1;
            if cause[opposite(s) as usize] != Cause::Unknown && !order[next..].contains(&opposite(s)) {
                conflicts.push(Conflict::Node(node_of(s) as u16));
            }
            if !is_on(s) {
                for &r in &rules.regions_of[node_of(s)] {
                    left[r as usize] -= 1;
                    if left[r as usize] == 0 {
                        conflicts.push(Conflict::Region(r));
                    }
                }
            }
            let mut conclude = |result: Statement, why: Cause| {
                if cause[result as usize] == Cause::Unknown {
                    cause[result as usize] = why;
                    order.push(result);
                }
            };
            for &result in &rules.implied[s as usize] {
                conclude(result, Cause::Single(s));
            }
            for &r in &rules.joint_of[s as usize] {
                open[r as usize] -= 1;
                if open[r as usize] == 0 {
                    conclude(rules.joint[r as usize].result, Cause::Joint(r));
                }
            }
        }
        Self {
            order,
            cause,
            conflicts,
        }
    }

    fn holds(&self, s: Statement) -> bool {
        self.cause[s as usize] != Cause::Unknown
    }

    fn causes<'a>(&'a self, rules: &'a Rules, s: Statement) -> &'a [Statement] {
        match &self.cause[s as usize] {
            Cause::Unknown | Cause::Assumed => &[],
            Cause::Single(c) => std::slice::from_ref(c),
            Cause::Joint(r) => &rules.joint[*r as usize].causes,
        }
    }

    /// The statements needed to prove `results`, unordered, and the number
    /// of links between them.
    fn proof(&self, rules: &Rules, results: &[Statement]) -> (Vec<Statement>, usize) {
        let mut seen = vec![false; self.cause.len()];
        let mut needed = Vec::new();
        let mut links = 0;
        let mut add = |needed: &mut Vec<Statement>, s: Statement| {
            if !std::mem::replace(&mut seen[s as usize], true) {
                needed.push(s);
            }
        };
        results.iter().for_each(|&s| add(&mut needed, s));
        let mut i = 0;
        while i < needed.len() {
            let causes = self.causes(rules, needed[i]);
            links += causes.len();
            causes.iter().for_each(|&c| add(&mut needed, c));
            i += 1;
        }
        (needed, links)
    }
}

#[derive(Clone, Copy)]
enum Argument {
    /// Both states of a candidate lead to the result.
    EitherState(u16),
    /// All candidates of a region lead to the result.
    EveryCandidate(u16),
    /// The opposite of the result leads to a conflict.
    Contradiction(Conflict),
}

#[derive(Clone, Copy)]
struct Proof {
    links: usize,
    argument: Argument,
}

/// The tables of all assumptions, and the shortest proof of each result.
struct Forcing {
    rules: Rules,
    tables: Vec<Table>,
    proofs: Vec<Option<Proof>>,
}

impl Forcing {
    fn new(grid: &Grid, net: bool) -> Self {
        let rules = Rules::new(grid, net);
        let assumptions = rules.candidates as Statement * 2;
        let tables: Vec<Table> = (0..assumptions).map(|s| Table::new(&rules, s, true)).collect();
        let proofs = vec![None; tables.len()];
        let mut forcing = Self { rules, tables, proofs };
        forcing.find_verities();
        forcing.find_contradictions();
        forcing
    }

    /// Keeps the proof if it is the first or shortest one of `result`.
    fn offer(&mut self, result: Statement, links: usize, argument: Argument) {
        if self.rules.singles.contains(&(node_of(result) as u16)) {
            return;
        }
        let best = &mut self.proofs[result as usize];
        if best.is_none_or(|b| links < b.links) {
            *best = Some(Proof { links, argument });
        }
    }

    fn find_verities(&mut self) {
        let either = (0..self.rules.candidates as u16).map(|n| (vec![n * 2 + 1, n * 2], Argument::EitherState(n)));
        let every = self.rules.regions.iter().enumerate().map(|(i, r)| {
            let cases = r.nodes.iter().map(|n| n * 2 + 1).collect();
            (cases, Argument::EveryCandidate(i as u16))
        });
        let mut lengths: Vec<Vec<Option<usize>>> = vec![Vec::new(); self.tables.len()];
        for (cases, argument) in either.chain(every).collect::<Vec<_>>() {
            // An impossible case is a contradiction, which says more.
            if cases.iter().any(|&c| !self.tables[c as usize].conflicts.is_empty()) {
                continue;
            }
            let Some(&shortest) = cases.iter().min_by_key(|&&c| self.tables[c as usize].order.len()) else {
                continue;
            };
            for i in 0..self.tables[shortest as usize].order.len() {
                let result = self.tables[shortest as usize].order[i];
                if node_of(result) >= self.rules.candidates
                    || cases.iter().any(|&c| node_of(c) == node_of(result))
                    || !cases.iter().all(|&c| self.tables[c as usize].holds(result))
                {
                    continue;
                }
                let mut links = 0;
                for &c in &cases {
                    let table = &self.tables[c as usize];
                    let known = &mut lengths[c as usize];
                    known.resize(table.cause.len(), None);
                    links += *known[result as usize].get_or_insert_with(|| table.proof(&self.rules, &[result]).1);
                }
                self.offer(result, links, argument);
            }
        }
    }

    fn find_contradictions(&mut self) {
        for assumption in 0..self.tables.len() as Statement {
            for i in 0..self.tables[assumption as usize].conflicts.len() {
                let conflict = self.tables[assumption as usize].conflicts[i];
                let ends = self.conflict_ends(conflict);
                let links = self.tables[assumption as usize].proof(&self.rules, &ends).1;
                self.offer(opposite(assumption), links, Argument::Contradiction(conflict));
            }
        }
    }

    fn conflict_ends(&self, conflict: Conflict) -> Vec<Statement> {
        match conflict {
            Conflict::Node(n) => vec![n * 2 + 1, n * 2],
            Conflict::Region(r) => self.rules.regions[r as usize].nodes.iter().map(|n| n * 2).collect(),
        }
    }

    /// Reports every proven result that `skip` does not hold, shortest proof
    /// first.
    fn report(&self, technique: Technique, skip: &HashSet<Candidate>, out: &mut Collector) -> ControlFlow<()> {
        let mut results: Vec<(usize, Statement)> = Vec::new();
        for (s, proof) in self.proofs.iter().enumerate() {
            let candidate = self.rules.nodes[s / 2].candidates().next();
            if let Some(proof) = proof
                && candidate.is_none_or(|c| !skip.contains(&c))
            {
                results.push((proof.links, s as Statement));
            }
        }
        // Between equal proofs, a placement is worth more.
        results.sort_by_key(|&(links, s)| (links, !is_on(s)));
        for (_, result) in results {
            if let Some(proof) = self.proofs[result as usize] {
                out.add(self.step(technique, result, proof.argument))?;
            }
        }
        ControlFlow::Continue(())
    }

    fn step(&self, technique: Technique, result: Statement, argument: Argument) -> Step {
        let rules = &self.rules;
        // Each case with the statements it has to lead to.
        let (title, cases, region) = match argument {
            Argument::EitherState(n) => {
                let cases = vec![(n * 2 + 1, vec![result]), (n * 2, vec![result])];
                let title = format!("{} / {}", rules.text(n * 2 + 1), rules.text(n * 2));
                (title, cases, None)
            }
            Argument::EveryCandidate(r) => {
                let region = &rules.regions[r as usize];
                let cases = region.nodes.iter().map(|n| (n * 2 + 1, vec![result])).collect();
                (rules.region_text(region), cases, Some(region))
            }
            Argument::Contradiction(conflict) => {
                let assumption = opposite(result);
                let (at, region) = match conflict {
                    Conflict::Node(n) => (rules.nodes[n as usize].to_string(), None),
                    Conflict::Region(r) => {
                        let region = &rules.regions[r as usize];
                        (rules.region_text(region), Some(region))
                    }
                };
                let title = format!("{} ⇒ ⊥ {at}", rules.text(assumption));
                (title, vec![(assumption, self.conflict_ends(conflict))], region)
            }
        };
        let mut links: Vec<Link> = Vec::new();
        let mut statements: Vec<Statement> = Vec::new();
        let mut branches: Vec<String> = Vec::new();
        for (assumption, ends) in cases {
            let table = &self.tables[assumption as usize];
            let (needed, _) = table.proof(rules, &ends);
            let ordered: Vec<Statement> = table.order.iter().copied().filter(|s| needed.contains(s)).collect();
            for &s in &ordered {
                for &c in table.causes(rules, s) {
                    let link = Link {
                        from: rules.nodes[node_of(c)],
                        to: rules.nodes[node_of(s)],
                        strong: is_on(s),
                    };
                    if !links.contains(&link) {
                        links.push(link);
                    }
                }
            }
            if ordered
                .iter()
                .any(|&s| matches!(table.cause[s as usize], Cause::Joint(_)))
            {
                // Too much to write out: name the assumption and what is
                // turned on.
                let mut parts = ordered.iter().filter(|&&s| is_on(s) || s == assumption);
                let first = parts.next().map(|&s| rules.text(s)).unwrap_or_default();
                let rest: Vec<String> = parts.map(|&s| rules.text(s)).collect();
                branches.push(format!("{first} → {}", rest.join(", ")));
            } else {
                for end in ends {
                    let mut path = vec![end];
                    while let [cause] = table.causes(rules, path[path.len() - 1]) {
                        path.push(*cause);
                    }
                    let path: Vec<String> = path.iter().rev().map(|&s| rules.text(s)).collect();
                    branches.push(path.join(" → "));
                }
            }
            statements.extend(ordered);
        }

        let mut step = Step::new(technique).with_description(format!("{title}: {}", branches.join("; ")));
        // A node can be on in one place and off in another; show it as on.
        for (on, role) in [(true, Role::Primary), (false, Role::Secondary)] {
            for &s in statements.iter().filter(|&&s| is_on(s) == on) {
                for c in rules.nodes[node_of(s)].candidates() {
                    step.highlight(c.cell, c.digit, role);
                }
            }
        }
        step.links = links;
        step.base_units.extend(region.and_then(|r| r.unit));
        for c in rules.nodes[node_of(result)].candidates() {
            if is_on(result) {
                step = step.place(c.cell, c.digit);
            } else {
                step.eliminate(c.cell, c.digit);
            }
        }
        step
    }

    /// The candidates that are placed or eliminated.
    fn results(&self) -> HashSet<Candidate> {
        let proven = self.proofs.iter().enumerate().filter(|(_, p)| p.is_some());
        proven.flat_map(|(s, _)| self.rules.nodes[s / 2].candidates()).collect()
    }
}

pub fn forcing_chain(grid: &Grid, out: &mut Collector) -> ControlFlow<()> {
    Forcing::new(grid, false).report(Technique::ForcingChain, &HashSet::new(), out)
}

/// Reports only what no forcing chain can prove.
pub fn forcing_net(grid: &Grid, out: &mut Collector) -> ControlFlow<()> {
    let chains = Forcing::new(grid, false).results();
    Forcing::new(grid, true).report(Technique::ForcingNet, &chains, out)
}

/// Largest Kraken fish, and the most fins it may have (HoDoKu's defaults).
const KRAKEN_SIZE: usize = 4;
const KRAKEN_FINS: u32 = 2;
/// Bound on the search for Kraken fish of one digit, size and shape.
const KRAKEN_EXPANSIONS: usize = 100_000;

/// Finned fish that need chains.
/// * Type 1: a chain leads from every fin to the elimination.
/// * Type 2: the digit of one cover set is in the fish or in a fin, and a
///   chain leads from each of these places to the same elimination.
pub fn kraken_fish(grid: &Grid, technique: Technique, out: &mut Collector) -> ControlFlow<()> {
    let kraken = Kraken::new(grid);
    // The first, smallest fish for each elimination is enough.
    let mut found = HashSet::new();
    for size in 2..=KRAKEN_SIZE {
        for shape in [Shape::Basic, Shape::Franken] {
            for digit in 1..=9u8 {
                let mut budget = KRAKEN_EXPANSIONS;
                let query = |reach| Query {
                    digit,
                    shape,
                    size,
                    min_fins: 1,
                    max_fins: KRAKEN_FINS,
                    max_endo_fins: 0,
                    reach,
                };
                if technique == Technique::KrakenFish1 {
                    let ruled_out = kraken.ruled_out(digit);
                    let query = query(Reach::Cells(&ruled_out));
                    fish::for_each_fish(grid, &query, &mut budget, &mut |fish| {
                        kraken.type_1(fish, &mut found, out)
                    })?;
                } else {
                    let query = query(Reach::Any);
                    fish::for_each_fish(grid, &query, &mut budget, &mut |fish| {
                        kraken.type_2(fish, &mut found, out)
                    })?;
                }
            }
        }
    }
    ControlFlow::Continue(())
}

/// All that follows from each candidate being on.
struct Kraken {
    rules: Rules,
    tables: Vec<Table>,
    /// The node number of each candidate, by [`Candidate::index`].
    number: Vec<u16>,
    /// Per candidate, the cells that lose each digit.
    off: Vec<[CellSet; 10]>,
}

impl Kraken {
    fn new(grid: &Grid) -> Self {
        let rules = Rules::new(grid, false);
        let mut number = vec![u16::MAX; 729];
        for (i, node) in rules.nodes[..rules.candidates].iter().enumerate() {
            for c in node.candidates() {
                number[c.index()] = i as u16;
            }
        }
        let tables: Vec<Table> = (0..rules.candidates as Statement)
            .map(|n| Table::new(&rules, n * 2 + 1, false))
            .collect();
        let off = tables
            .iter()
            .map(|table| {
                let mut off = [CellSet::EMPTY; 10];
                for &s in table.order.iter().filter(|&&s| !is_on(s)) {
                    let node = rules.nodes[node_of(s)];
                    off[node.digit as usize] |= node.cells;
                }
                off
            })
            .collect();
        Self {
            rules,
            tables,
            number,
            off,
        }
    }

    fn node(&self, cell: u8, digit: u8) -> u16 {
        self.number[Candidate::new(cell, digit).index()]
    }

    /// Per cell, where `digit` is ruled out if that cell holds it.
    fn ruled_out(&self, digit: u8) -> [CellSet; 81] {
        std::array::from_fn(|cell| match self.node(cell as u8, digit) {
            u16::MAX => CellSet::EMPTY,
            n => self.off[n as usize][digit as usize],
        })
    }

    fn type_1(&self, fish: &Fish, found: &mut HashSet<Candidate>, out: &mut Collector) -> ControlFlow<()> {
        // Without chains it is a plain finned fish.
        for c in (fish.eliminations - fish.fins().common_peers()).iter() {
            let result = Candidate::new(c, fish.digit);
            if found.insert(result) {
                let step = fish.step(Technique::KrakenFish1);
                out.add(self.with_chains(step, fish, fish.fins(), result))?;
            }
        }
        ControlFlow::Continue(())
    }

    fn type_2(&self, fish: &Fish, found: &mut HashSet<Candidate>, out: &mut Collector) -> ControlFlow<()> {
        for cover in &fish.cover {
            // If only base cells can hold the digit there, no fish is needed.
            let places = (cover.cells & fish.base_cells) - fish.excluded;
            if places == cover.cells {
                continue;
            }
            let cases = places | fish.fins();
            for digit in 1..=9u8 {
                let off = |c: u8| self.off[self.node(c, fish.digit) as usize][digit as usize];
                for c in cases.iter().fold(CellSet::ALL, |acc, c| acc & off(c)).iter() {
                    let result = Candidate::new(c, digit);
                    // Groups may name cells without the candidate.
                    if self.number[result.index()] == u16::MAX || !found.insert(result) {
                        continue;
                    }
                    let mut step = fish.step(Technique::KrakenFish2);
                    step.description.push_str(&format!(" [{}]", cover.unit));
                    out.add(self.with_chains(step, fish, cases, result))?;
                }
            }
        }
        ControlFlow::Continue(())
    }

    /// Adds the elimination and the chain from each case to it.
    fn with_chains(&self, mut step: Step, fish: &Fish, cases: CellSet, result: Candidate) -> Step {
        let rules = &self.rules;
        let target = self.number[result.index()] * 2;
        let mut branches = Vec::new();
        for case in cases.iter() {
            let table = &self.tables[self.node(case, fish.digit) as usize];
            // The candidate may only be off as part of a group.
            let end = if table.holds(target) {
                target
            } else {
                let within = |&&s: &&Statement| {
                    let node = rules.nodes[node_of(s)];
                    !is_on(s) && node.digit == result.digit && node.cells.contains(result.cell)
                };
                table.order.iter().find(within).copied().unwrap_or(target)
            };
            let mut path = vec![end];
            while let [cause] = table.causes(rules, path[path.len() - 1]) {
                path.push(*cause);
            }
            path.reverse();
            for pair in path.windows(2) {
                let link = Link {
                    from: rules.nodes[node_of(pair[0])],
                    to: rules.nodes[node_of(pair[1])],
                    strong: is_on(pair[1]),
                };
                if !step.links.contains(&link) {
                    step.links.push(link);
                }
            }
            for &s in &path[1..] {
                let role = if is_on(s) { Role::ColorA } else { Role::ColorB };
                for c in rules.nodes[node_of(s)].candidates() {
                    step.highlight(c.cell, c.digit, role);
                }
            }
            let path: Vec<String> = path.iter().map(|&s| rules.text(s)).collect();
            branches.push(path.join(" → "));
        }
        step.description.push_str(&format!(": {}", branches.join("; ")));
        step.eliminate(result.cell, result.digit);
        step
    }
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
