//! Puzzles as text: the formats for the clipboard and for text files.

use crate::library;
use std::fmt::Write as _;
use sudoku_core::{Cell, CellSet, DigitSet, Grid, ParseError};
use sudoku_solver::{Category, Role, Step};

/// A way to write a puzzle as text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    /// The givens in one line, dots for empty cells.
    Givens,
    /// All placed digits in one line.
    Values,
    /// A grid with the candidates of every cell.
    PencilMarks,
    /// [`Self::PencilMarks`] with the cells and eliminations of a step marked,
    /// and the step below it.
    PencilMarksWithStep,
    /// HoDoKu's library format: one line with the givens, the placed digits,
    /// the eliminated candidates and optionally a step.
    Library,
    /// Three grids for SimpleSudoku: givens, placed digits, candidates.
    SimpleSudoku,
}

impl Format {
    pub const ALL: [Format; 6] = [
        Self::Givens,
        Self::Values,
        Self::PencilMarks,
        Self::PencilMarksWithStep,
        Self::Library,
        Self::SimpleSudoku,
    ];
}

/// Writes `grid`. Formats that can show a step do so if there is one.
pub fn write(grid: &Grid, format: Format, step: Option<&Step>) -> String {
    match format {
        Format::Givens => grid.to_puzzle_string(),
        Format::Values => grid.to_values_string(),
        Format::PencilMarks => pencil_marks(grid, None),
        Format::PencilMarksWithStep => pencil_marks(grid, step),
        Format::Library => library::write(grid, step),
        Format::SimpleSudoku => format!(
            "{}\n\n{}\n\n{}",
            boxed(&grid.to_puzzle_string()),
            boxed(&grid.to_values_string()),
            simple_pencil_marks(grid)
        ),
    }
}

/// Digits of a cell: its value, or its candidates.
fn cell_digits(grid: &Grid, cell: Cell) -> String {
    match grid.value(cell) {
        0 if grid.candidates(cell).is_empty() => ".".into(),
        0 => grid.candidates(cell).iter().map(|d| (b'0' + d) as char).collect(),
        v => v.to_string(),
    }
}

fn pencil_marks(grid: &Grid, step: Option<&Step>) -> String {
    let mut cells: Vec<String> = (0..81).map(|c| cell_digits(grid, c)).collect();
    if let Some(step) = step {
        mark_step(&mut cells, step);
    }
    let width = |col: usize| (0..9).map(|row| cells[row * 9 + col].len()).max().unwrap_or(0) + 2;
    let widths: Vec<usize> = (0..9).map(width).collect();
    let border = |ends: char, middle: char| {
        let stacks: Vec<String> = widths.chunks(3).map(|w| "-".repeat(w.iter().sum())).collect();
        format!("{ends}{}{ends}\n", stacks.join(&middle.to_string()))
    };
    let mut out = border('.', '.');
    for (r, row) in cells.chunks(9).enumerate() {
        if r == 3 || r == 6 {
            out += &border(':', '+');
        }
        for (c, text) in row.iter().enumerate() {
            let lead = if c % 3 == 0 { "| " } else { " " };
            let _ = write!(out, "{lead}{text:<width$}", width = widths[c] - 1);
        }
        out += "|\n";
    }
    out += &border('\'', '\'');
    if let Some(step) = step {
        out += &step.to_string();
    }
    out
}

/// Marks the pattern (`*`, `#` for fins, `@` for endo fins) and eliminations
/// (`-` before the digit).
fn mark_step(cells: &mut [String], step: &Step) {
    let is_fish = matches!(
        step.technique.category(),
        Category::BasicFish
            | Category::FinnedFish
            | Category::FrankenFish
            | Category::FinnedFrankenFish
            | Category::MutantFish
            | Category::FinnedMutantFish
    );
    let mut marks = [' '; 81];
    for (candidate, role) in &step.highlights {
        let mark = match role {
            Role::EndoFin => '@',
            Role::Secondary if is_fish => '#',
            _ => '*',
        };
        let old = &mut marks[candidate.cell as usize];
        if *old == ' ' || mark != '*' {
            *old = mark;
        }
    }
    for placement in &step.placements {
        marks[placement.cell as usize] = '*';
    }
    for elimination in &step.eliminations {
        let digit = (b'0' + elimination.digit) as char;
        let cell = &mut cells[elimination.cell as usize];
        *cell = cell.replace(digit, &format!("-{digit}"));
    }
    for (col, _) in marks.iter().enumerate().take(9) {
        let rows = (0..9).map(|row| row * 9 + col);
        // Keep the digits of a column aligned if a cell of it has a mark.
        if rows.clone().any(|c| marks[c] != ' ' || cells[c].starts_with('-')) {
            for c in rows {
                if marks[c] != ' ' || !cells[c].starts_with('-') {
                    cells[c].insert(0, marks[c]);
                }
            }
        }
    }
}

/// A grid of single characters with SimpleSudoku's borders.
pub(crate) fn boxed(cells: &str) -> String {
    let mut out = String::from(" *-----------*\n");
    let cells = cells.as_bytes();
    for (r, row) in cells.chunks(9).enumerate() {
        if r == 3 || r == 6 {
            out += " |---+---+---|\n";
        }
        let stacks: Vec<String> = row.chunks(3).map(|s| String::from_utf8_lossy(s).into_owned()).collect();
        let _ = writeln!(out, " |{}|", stacks.join("|"));
    }
    out + " *-----------*\n"
}

fn simple_pencil_marks(grid: &Grid) -> String {
    let cells: Vec<String> = (0..81).map(|c| cell_digits(grid, c)).collect();
    let width = cells.iter().map(String::len).max().unwrap_or(1);
    let line = "-".repeat(3 * width + 7);
    let outer = format!(" *{line}-{line}-{line}*\n");
    let mut out = outer.clone();
    for (r, row) in cells.chunks(9).enumerate() {
        if r == 3 || r == 6 {
            let _ = writeln!(out, " *{line}+{line}+{line}|");
        }
        for stack in row.chunks(3) {
            out += " |";
            for cell in stack {
                let _ = write!(out, " {cell:<width$} ");
            }
        }
        out += " |\n";
    }
    out + &outer
}

/// Reads a puzzle in any of the formats of [`Format`] and in the usual
/// variations: other borders, `0` or `*` for empty cells, one line with
/// comments behind it.
pub fn read(text: &str) -> Result<Grid, ParseError> {
    let line = text.trim();
    if !line.contains('\n')
        && let Some(case) = library::read(line)
    {
        return case.map(|case| case.grid);
    }
    let plain = Grid::parse(text);
    if let Err(ParseError::WrongLength(_)) = plain {
        if let Some(grid) = read_blocks(text) {
            return grid;
        }
        // A line of a collection: the puzzle among other information.
        let words = text.split(|c: char| c.is_whitespace() || ",;#\"".contains(c));
        for word in words.filter(|w| w.len() == 81) {
            if let Ok(grid) = Grid::parse(word) {
                return Ok(grid);
            }
        }
    }
    plain
}

/// The nine cells in a line of a grid, or `None` for borders and other text.
fn row_cells(line: &str) -> Option<Vec<String>> {
    if line.contains("---") {
        return None;
    }
    let line = line.replace('|', " ");
    let words: Vec<&str> = line.split_whitespace().collect();
    let joined = words.concat();
    let cells: Vec<String> = if words.len() == 9 {
        // Drop what marks a step: `*3-4`, `#12`, `A56`.
        let unmarked = |w: &&str| {
            w.trim_start_matches(|c: char| "*#@".contains(c) || c.is_ascii_uppercase())
                .replace('-', "")
        };
        words.iter().map(unmarked).collect()
    } else if joined.len() == 9 {
        joined.chars().map(String::from).collect()
    } else {
        return None;
    };
    let is_cell = |c: &String| c == "." || (!c.is_empty() && c.chars().all(|c| c.is_ascii_digit()));
    cells.iter().all(is_cell).then_some(cells)
}

/// Reads one grid, or several of the same puzzle: first the givens, then the
/// placed digits, then the candidates.
fn read_blocks(text: &str) -> Option<Result<Grid, ParseError>> {
    let rows: Vec<Vec<String>> = text.lines().filter_map(row_cells).collect();
    if rows.is_empty() || !rows.len().is_multiple_of(9) {
        return None;
    }
    let blocks: Vec<Vec<String>> = rows.chunks(9).map(|b| b.concat()).collect();
    let has_candidates = |block: &&Vec<String>| block.iter().any(|c| c.len() > 1);
    let candidates = blocks.iter().find(has_candidates);
    let mut digits = blocks.iter().filter(|b| !has_candidates(b));
    let values = |block: &[String]| -> [u8; 81] { std::array::from_fn(|c| block[c].parse().unwrap_or(0)) };
    let (givens, placed) = match (digits.next(), candidates) {
        (Some(givens), _) => {
            let givens = values(givens);
            (givens, digits.next().map_or(givens, |b| values(b)))
        }
        (None, Some(candidates)) => {
            let placed = values_of_candidates(candidates);
            (placed, placed)
        }
        (None, None) => return None,
    };
    let allowed = candidates.map(|block| {
        let digits = |cell: &String| -> DigitSet { cell.bytes().filter(|b| *b > b'0').map(|b| b - b'0').collect() };
        std::array::from_fn(|c| digits(&block[c]))
    });
    Some(assemble(&givens, &placed, allowed.as_ref()))
}

/// The digits that a grid of candidates implies: a cell with a single
/// candidate that no other cell it sees could hold.
fn values_of_candidates(cells: &[String]) -> [u8; 81] {
    std::array::from_fn(|c| {
        let text = &cells[c];
        let taken = |digit: &str| {
            let peers: CellSet = sudoku_core::peers(c as Cell);
            peers.iter().any(|p| cells[p as usize].contains(digit))
        };
        if text.len() == 1 && !taken(text) {
            text.parse().unwrap_or(0)
        } else {
            0
        }
    })
}

/// Builds a grid from its givens, all placed digits (the givens may be left
/// out) and the candidates of the empty cells.
pub(crate) fn assemble(
    givens: &[u8; 81],
    placed: &[u8; 81],
    allowed: Option<&[DigitSet; 81]>,
) -> Result<Grid, ParseError> {
    let mut grid = Grid::from_values(givens);
    for c in 0..81u8 {
        if grid.value(c) == 0 && placed[c as usize] != 0 {
            grid.set_value(c, placed[c as usize]);
        }
    }
    if let Some((digit, unit)) = grid.first_conflict() {
        return Err(ParseError::Conflict { digit, unit });
    }
    if let Some(allowed) = allowed {
        for c in (0..81u8).filter(|&c| placed[c as usize] == 0) {
            for d in grid.candidates(c).iter() {
                if !allowed[c as usize].contains(d) {
                    grid.remove_candidate(c, d);
                }
            }
        }
    }
    Ok(grid)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sudoku_solver::Solver;

    const LIBRARY: &str = include_str!("../tests/data/library.txt");

    fn sample() -> Grid {
        read(LIBRARY).unwrap()
    }

    /// The files in `tests/data` were written by HoDoKu for one position.
    #[test]
    fn writes_the_same_text_as_hodoku() {
        let grid = sample();
        assert_eq!(write(&grid, Format::Library, None), LIBRARY);
        assert_eq!(
            write(&grid, Format::PencilMarks, None),
            include_str!("../tests/data/pencilmarks.txt")
        );
        assert_eq!(
            write(&grid, Format::SimpleSudoku, None),
            include_str!("../tests/data/simple_sudoku.txt")
        );
    }

    #[test]
    fn formats_with_everything_roundtrip() {
        let grid = sample();
        for format in [Format::Library, Format::SimpleSudoku] {
            assert_eq!(read(&write(&grid, format, None)).unwrap(), grid, "{format:?}");
        }
    }

    /// Without the givens, every placed digit counts as one.
    #[test]
    fn pencil_marks_keep_values_and_candidates() {
        let grid = sample();
        let step = Solver::default().next_step(&grid).unwrap();
        for step in [None, Some(&step)] {
            let read = read(&write(&grid, Format::PencilMarksWithStep, step)).unwrap();
            for c in 0..81 {
                assert_eq!((read.value(c), read.candidates(c)), (grid.value(c), grid.candidates(c)));
            }
        }
    }

    #[test]
    fn steps_are_marked_in_the_grid() {
        let grid = sample();
        let step = Solver::default().next_step(&grid).unwrap();
        let text = write(&grid, Format::PencilMarksWithStep, Some(&step));
        let marked = |mark: char| text.lines().take(13).any(|l| l.contains(mark));
        assert!(marked('*') && text.contains(&step.to_string()), "{text}");
        assert_eq!(text.matches('-').count() > 0, !step.eliminations.is_empty());
        let widths: Vec<usize> = text.lines().take(13).map(str::len).collect();
        assert!(widths.iter().all(|w| *w == widths[0]), "{text}");
    }

    const PUZZLE: &str = "53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79";

    #[test]
    fn variations_are_understood() {
        let expected = Grid::parse(PUZZLE).unwrap();
        let variations = [
            PUZZLE.replace('.', "0"),
            PUZZLE.replace('.', "*"),
            format!("{PUZZLE} # rated 9.9"),
            format!("17,2,3,4,{PUZZLE},Name-12,1.0s"),
            boxed(PUZZLE),
            boxed(PUZZLE).replace('\n', "\r\n"),
            PUZZLE
                .as_bytes()
                .chunks(9)
                .map(|r| String::from_utf8_lossy(r) + "\n")
                .collect(),
        ];
        for text in variations {
            assert_eq!(read(&text).as_ref(), Ok(&expected), "{text}");
        }
    }

    #[test]
    fn nonsense_is_refused() {
        for text in [
            "",
            "hello",
            "1 2 3 4 5 6 7 8 9",
            ":::::::",
            ":0000:x:12:999:::",
            "é".repeat(81).as_str(),
        ] {
            assert!(read(text).is_err(), "{text}");
        }
        let conflict = PUZZLE.replacen("53", "55", 1);
        assert!(matches!(read(&conflict), Err(ParseError::Conflict { .. })));
    }
}
