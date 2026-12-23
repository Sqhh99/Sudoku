//! A single logical deduction and everything needed to explain and draw it.

use crate::technique::Technique;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::ops::ControlFlow;
use sudoku_core::{Candidate, Cell, CellSet, Grid, Unit, cell_name};

/// How a highlighted candidate takes part in a pattern. The UI maps each role
/// to a colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Role {
    /// Main pattern candidate (subset members, fish body, chain "on" nodes).
    Primary,
    /// Supporting candidate (fins, chain "off" nodes, wing pivots).
    Secondary,
    /// Endo fin: a fish candidate that lies in two base sets.
    EndoFin,
    /// First colour of a colouring cluster.
    ColorA,
    /// Opposite colour of [`Role::ColorA`].
    ColorB,
    /// First colour of a second cluster.
    ColorC,
    /// Opposite colour of [`Role::ColorC`].
    ColorD,
}

/// A node of a chain: a candidate, or a group of candidates for one digit in
/// the intersection of a line and a box. A group is true if one of its cells
/// holds the digit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Node {
    pub cells: CellSet,
    pub digit: u8,
}

impl Node {
    pub fn is_group(&self) -> bool {
        self.cells.len() > 1
    }

    pub fn candidates(self) -> impl Iterator<Item = Candidate> {
        self.cells.iter().map(move |c| Candidate::new(c, self.digit))
    }
}

impl From<Candidate> for Node {
    fn from(c: Candidate) -> Self {
        Self {
            cells: CellSet::single(c.cell),
            digit: c.digit,
        }
    }
}

impl std::fmt::Display for Node {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let cells: Vec<Cell> = self.cells.iter().collect();
        write!(f, "({}){}", self.digit, compress_cells(&cells))
    }
}

/// A strong or weak inference between two nodes, drawn as an arrow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Link {
    pub from: Node,
    pub to: Node,
    pub strong: bool,
}

/// A deduction produced by a technique.
#[derive(Clone, Debug)]
pub struct Step {
    pub technique: Technique,
    /// Cells that get a value.
    pub placements: Vec<Candidate>,
    /// Candidates that are removed.
    pub eliminations: Vec<Candidate>,
    /// Candidates that make up the pattern.
    pub highlights: Vec<(Candidate, Role)>,
    /// Primary units (e.g. fish base sets or the unit of a hidden single).
    pub base_units: Vec<Unit>,
    /// Secondary units (e.g. fish cover sets).
    pub cover_units: Vec<Unit>,
    /// Chain links.
    pub links: Vec<Link>,
    /// Language-neutral notation of the pattern, e.g. `4/7 r1c28`. The
    /// technique name is not included; UIs show it (translated) separately.
    pub description: String,
}

impl Step {
    pub fn new(technique: Technique) -> Self {
        Self {
            technique,
            placements: Vec::new(),
            eliminations: Vec::new(),
            highlights: Vec::new(),
            base_units: Vec::new(),
            cover_units: Vec::new(),
            links: Vec::new(),
            description: String::new(),
        }
    }

    pub fn place(mut self, cell: Cell, digit: u8) -> Self {
        self.placements.push(Candidate::new(cell, digit));
        self
    }

    pub fn eliminate(&mut self, cell: Cell, digit: u8) {
        let c = Candidate::new(cell, digit);
        if !self.eliminations.contains(&c) {
            self.eliminations.push(c);
        }
    }

    pub fn highlight(&mut self, cell: Cell, digit: u8, role: Role) {
        let c = Candidate::new(cell, digit);
        if !self.highlights.iter().any(|(h, _)| *h == c) {
            self.highlights.push((c, role));
        }
    }

    pub fn with_description(mut self, text: impl Into<String>) -> Self {
        self.description = text.into();
        self
    }

    /// Whether the step changes the grid at all.
    pub fn is_productive(&self) -> bool {
        !self.placements.is_empty() || !self.eliminations.is_empty()
    }

    /// Applies the step to a grid.
    pub fn apply(&self, grid: &mut Grid) {
        for p in &self.placements {
            if grid.value(p.cell) == 0 {
                grid.set_value(p.cell, p.digit);
            }
        }
        for e in &self.eliminations {
            grid.remove_candidate(e.cell, e.digit);
        }
    }

    /// Effect in standard notation, e.g. `r1c2=5` or `r3c4,r3c6<>7`.
    pub fn effect(&self) -> String {
        let mut out = String::new();
        for p in &self.placements {
            if !out.is_empty() {
                out.push_str(", ");
            }
            let _ = write!(out, "{}={}", cell_name(p.cell), p.digit);
        }
        let mut by_digit: BTreeMap<u8, Vec<Cell>> = BTreeMap::new();
        for e in &self.eliminations {
            by_digit.entry(e.digit).or_default().push(e.cell);
        }
        for (digit, mut cells) in by_digit {
            cells.sort_unstable();
            if !out.is_empty() {
                out.push_str(", ");
            }
            let _ = write!(out, "{}<>{}", compress_cells(&cells), digit);
        }
        out
    }

    /// Key identifying the effect of a step, used to remove duplicates.
    pub(crate) fn effect_key(&self) -> (Technique, Vec<Candidate>, Vec<Candidate>) {
        let mut p = self.placements.clone();
        let mut e = self.eliminations.clone();
        p.sort_unstable();
        e.sort_unstable();
        (self.technique, p, e)
    }
}

impl std::fmt::Display for Step {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}: {} => {}",
            self.technique.name(),
            self.description,
            self.effect()
        )
    }
}

/// Formats a list of cells compactly, grouping by row or column when
/// possible: `r1c2,r1c5` becomes `r1c25`.
pub fn compress_cells(cells: &[Cell]) -> String {
    use sudoku_core::{col_of, row_of};
    if cells.is_empty() {
        return String::new();
    }
    if cells.len() > 1 {
        if cells.iter().all(|&c| row_of(c) == row_of(cells[0])) {
            let cols: String = cells.iter().map(|&c| char::from(b'1' + col_of(c))).collect();
            return format!("r{}c{}", row_of(cells[0]) + 1, cols);
        }
        if cells.iter().all(|&c| col_of(c) == col_of(cells[0])) {
            let rows: String = cells.iter().map(|&c| char::from(b'1' + row_of(c))).collect();
            return format!("r{}c{}", rows, col_of(cells[0]) + 1);
        }
    }
    cells.iter().map(|&c| cell_name(c)).collect::<Vec<_>>().join(",")
}

/// Formats a digit set as `1/4/7`.
pub fn digits_text(digits: impl IntoIterator<Item = u8>) -> String {
    digits.into_iter().map(|d| d.to_string()).collect::<Vec<_>>().join("/")
}

/// Receives steps from technique finders.
///
/// In "first" mode it stops the search as soon as a productive step arrives;
/// in "all" mode it gathers every distinct step.
pub struct Collector {
    steps: Vec<Step>,
    first_only: bool,
    seen: std::collections::HashSet<(Technique, Vec<Candidate>, Vec<Candidate>)>,
}

impl Collector {
    pub fn first() -> Self {
        Self {
            steps: Vec::new(),
            first_only: true,
            seen: Default::default(),
        }
    }

    pub fn all() -> Self {
        Self {
            steps: Vec::new(),
            first_only: false,
            seen: Default::default(),
        }
    }

    /// Adds a step. Returns `Break` when the caller should stop searching.
    pub fn add(&mut self, step: Step) -> ControlFlow<()> {
        if !step.is_productive() {
            return ControlFlow::Continue(());
        }
        if self.seen.insert(step.effect_key()) {
            self.steps.push(step);
        }
        if self.first_only {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    }

    /// Whether every step is wanted (as opposed to just the first one).
    pub fn wants_all(&self) -> bool {
        !self.first_only
    }

    pub fn is_done(&self) -> bool {
        self.first_only && !self.steps.is_empty()
    }

    pub fn into_steps(self) -> Vec<Step> {
        self.steps
    }

    pub fn into_first(self) -> Option<Step> {
        self.steps.into_iter().next()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compress() {
        assert_eq!(compress_cells(&[1, 4]), "r1c25");
        assert_eq!(compress_cells(&[0, 9, 18]), "r123c1");
        assert_eq!(compress_cells(&[0, 10]), "r1c1,r2c2");
    }

    #[test]
    fn effect_text() {
        let mut s = Step::new(Technique::NakedPair);
        s.eliminate(0, 3);
        s.eliminate(4, 3);
        s.eliminate(5, 1);
        assert_eq!(s.effect(), "r1c6<>1, r1c15<>3");
    }
}
