//! Documents to print: single puzzles, solutions and booklets.

use crate::board::{Palette, Position, draw};
use crate::drawing::{Anchor, Drawing, Paper, Text};
use sudoku_core::{Grid, brute_force};
use sudoku_solver::{Category, Step};

/// A puzzle and the line over it.
#[derive(Clone, Debug)]
pub struct Entry {
    pub grid: Grid,
    pub label: String,
}

/// Numbers of puzzles that fit well on a page.
pub const PER_PAGE: [usize; 4] = [1, 2, 4, 6];

#[derive(Clone, Debug)]
pub struct BookletOptions {
    pub paper: Paper,
    /// One of [`PER_PAGE`].
    pub per_page: usize,
    /// Fill in the candidates.
    pub candidates: bool,
    /// Solutions at the end, under this title.
    pub solutions: Option<String>,
    /// Pages of half the size, two on each side of a sheet, in the order for
    /// a stack that is printed on both sides and folded.
    pub fold: bool,
}

const MARGIN: f32 = 42.0;
const HEADING: Text = Text {
    size: 16.0,
    color: 0x000000,
    bold: true,
    anchor: Anchor::Start,
};
const BODY: Text = Text {
    size: 9.0,
    color: 0x333333,
    bold: false,
    anchor: Anchor::Start,
};

/// Boards of equal size in rows and columns.
struct Tiles {
    columns: usize,
    rows: usize,
    /// Width of a board.
    board: f32,
    /// Space for text over each board.
    caption: f32,
    /// Position of the first tile, and from one to the next.
    start: (f32, f32),
    step: (f32, f32),
}

impl Tiles {
    /// `columns` × `rows` tiles as large as possible in the page below `top`.
    fn new(page: (f32, f32), top: f32, columns: usize, rows: usize, caption: f32) -> Self {
        let gap = 20.0;
        let (w, h) = (page.0 - 2.0 * MARGIN, page.1 - top - MARGIN);
        let width = (w - gap * (columns - 1) as f32) / columns as f32;
        let height = (h - gap * (rows - 1) as f32) / rows as f32 - caption;
        let board = width.min(height);
        // Spread over the page if there is room.
        let step = (
            (w + gap) / columns as f32,
            ((h + gap) / rows as f32).min(board + caption + 3.0 * gap),
        );
        Self {
            columns,
            rows,
            board,
            caption,
            start: (MARGIN + (step.0 - gap - board) / 2.0, top),
            step,
        }
    }

    fn per_page(&self) -> usize {
        self.columns * self.rows
    }

    /// Top left corner of tile `i`, where its caption starts.
    fn corner(&self, i: usize) -> (f32, f32) {
        let (column, row) = (i % self.columns, i / self.columns);
        (
            self.start.0 + column as f32 * self.step.0,
            self.start.1 + row as f32 * self.step.1,
        )
    }
}

fn solution(grid: &Grid) -> Grid {
    let mut solved = grid.puzzle();
    if let Some(solution) = brute_force::solve(solved.values()) {
        for cell in 0..81u8 {
            if !solved.is_given(cell) {
                solved.set_value(cell, solution[usize::from(cell)]);
            }
        }
    }
    solved
}

/// One page with a position under a title.
pub fn puzzle_page(title: &str, position: &Position, paper: Paper) -> Drawing {
    let (w, h) = paper.size();
    let mut page = Drawing::new(w, h);
    page.text(MARGIN, MARGIN + HEADING.size, title, HEADING);
    let board = draw(position, &Palette::default(), w - 2.0 * MARGIN);
    page.place(&board, MARGIN, MARGIN + 2.5 * HEADING.size);
    page
}

/// The pages of a booklet.
pub fn booklet(entries: &[Entry], options: &BookletOptions) -> Vec<Drawing> {
    let (w, h) = options.paper.size();
    // Half a sheet on its side.
    let size = if options.fold { (h / 2.0, w) } else { (w, h) };
    let (columns, rows) = match options.per_page {
        0 | 1 => (1, 1),
        2 => (1, 2),
        3 | 4 => (2, 2),
        _ => (2, 3),
    };
    let palette = Palette::default();
    let mut pages = Vec::new();

    let caption = Text { size: 10.0, ..BODY };
    let tiles = Tiles::new(size, MARGIN, columns, rows, 16.0);
    for chunk in entries.chunks(tiles.per_page()) {
        let mut page = Drawing::new(size.0, size.1);
        for (i, entry) in chunk.iter().enumerate() {
            let (x, y) = tiles.corner(i);
            page.text(x, y + caption.size, &entry.label, caption);
            let mut position = Position::new(&entry.grid);
            if options.candidates {
                position = position.with_candidates(None);
            }
            page.place(&draw(&position, &palette, tiles.board), x, y + tiles.caption);
        }
        pages.push(page);
    }

    if let Some(title) = &options.solutions {
        let (columns, rows) = if options.fold { (3, 4) } else { (4, 5) };
        let top = MARGIN + 2.0 * HEADING.size;
        let tiles = Tiles::new(size, top, columns, rows, 12.0);
        let caption = Text { size: 8.0, ..BODY };
        let digits = Palette {
            digits: 0x333333,
            ..Palette::default()
        };
        for (p, chunk) in entries.chunks(tiles.per_page()).enumerate() {
            let mut page = Drawing::new(size.0, size.1);
            page.text(MARGIN, MARGIN + HEADING.size, title, HEADING);
            for (i, entry) in chunk.iter().enumerate() {
                let (x, y) = tiles.corner(i);
                let number = p * tiles.per_page() + i + 1;
                page.text(x, y + caption.size, &number.to_string(), caption);
                let solved = solution(&entry.grid);
                let board = draw(&Position::new(&solved), &digits, tiles.board);
                page.place(&board, x, y + tiles.caption);
            }
            pages.push(page);
        }
    }

    if !options.fold {
        return pages;
    }
    let blank = Drawing::new(size.0, size.1);
    fold_order(pages.len())
        .into_iter()
        .map(|[left, right]| {
            let mut sheet = Drawing::new(h, w);
            sheet.place(pages.get(left).unwrap_or(&blank), 0.0, 0.0);
            sheet.place(pages.get(right).unwrap_or(&blank), size.0, 0.0);
            sheet
        })
        .collect()
}

/// The pages on the left and right of each side of the sheets, so that the
/// folded stack reads in order. Numbers from `pages` on are blank.
fn fold_order(pages: usize) -> Vec<[usize; 2]> {
    let total = pages.next_multiple_of(4);
    (0..total / 2)
        .map(|side| {
            let (outer, inner) = (total - 1 - side, side);
            // Back sides are the other way round.
            if side % 2 == 0 { [outer, inner] } else { [inner, outer] }
        })
        .collect()
}

/// Breaks `text` into lines of about `width` points, at most `lines`.
fn wrap(text: &str, size: f32, width: f32, lines: usize) -> Vec<String> {
    let advance = |ch: char| size * if ch.is_ascii() { 0.54 } else { 1.0 };
    let mut out = vec![String::new()];
    let mut used = 0.0;
    for word in text.split_inclusive([' ', ',']) {
        let length: f32 = word.chars().map(advance).sum();
        if used > 0.0 && used + length > width {
            out.push(String::new());
            used = 0.0;
        }
        for ch in word.chars() {
            if used + advance(ch) > width {
                out.push(String::new());
                used = 0.0;
            }
            out.last_mut().expect("never empty").push(ch);
            used += advance(ch);
        }
    }
    if out.len() > lines {
        out.truncate(lines);
        let last = out.last_mut().expect("at least one line");
        last.pop();
        last.push('…');
    }
    out
}

/// A document that explains a solution: the puzzle, then a board for every
/// step that is not a single, which are only counted. `name` gives the name
/// of a step's technique and `singles` the text for a number of singles.
pub fn solution_path(
    title: &str,
    grid: &Grid,
    steps: &[Step],
    paper: Paper,
    name: impl Fn(&Step) -> String,
    singles: impl Fn(usize) -> String,
) -> Vec<Drawing> {
    let mut pages = vec![puzzle_page(title, &Position::new(grid), paper)];
    let size = paper.size();
    let caption_lines = 4;
    let line = BODY.size * 1.25;
    let tiles = Tiles::new(size, MARGIN, 2, 2, caption_lines as f32 * line + 6.0);
    let mut state = grid.clone();
    let mut count = 0;
    let mut tile = tiles.per_page();
    // Without the explanation: singles since the last step with a board.
    let mut skipped = 0;
    let mut add = |board: Drawing, text: &str| {
        if tile == tiles.per_page() {
            pages.push(Drawing::new(size.0, size.1));
            tile = 0;
        }
        let page = pages.last_mut().expect("just added");
        let (x, y) = tiles.corner(tile);
        let lines = wrap(text, BODY.size, tiles.board, caption_lines);
        // Next to the board, whatever the number of lines.
        let top = y + tiles.caption - 6.0 - (lines.len() - 1) as f32 * line;
        for (i, text) in lines.iter().enumerate() {
            page.text(x, top + i as f32 * line, text, BODY);
        }
        page.place(&board, x, y + tiles.caption);
        tile += 1;
    };
    let palette = Palette::default();
    for step in steps {
        count += 1;
        if step.technique.category() == Category::Singles {
            skipped += 1;
        } else {
            let before = if skipped > 0 {
                format!("{} · ", singles(skipped))
            } else {
                String::new()
            };
            let effect = step.effect();
            let text = format!("{before}{count}. {}: {} ⇒ {effect}", name(step), step.description);
            let position = Position::new(&state).with_candidates(Some(step));
            add(draw(&position, &palette, tiles.board), &text);
            skipped = 0;
        }
        step.apply(&mut state);
    }
    if skipped > 0 {
        let board = draw(&Position::new(&state).with_candidates(None), &palette, tiles.board);
        add(board, &singles(skipped));
    }
    pages
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Renderer;
    use sudoku_solver::Solver;

    const PUZZLE: &str = "4.....8.5.3..........7......2.....6.....8.4......1.......6.3.7.5..2.....1.4......";

    fn options() -> BookletOptions {
        BookletOptions {
            paper: Paper::A4,
            per_page: 4,
            candidates: false,
            solutions: Some("Solutions".into()),
            fold: false,
        }
    }

    fn entries(count: usize) -> Vec<Entry> {
        let grid = Grid::parse(PUZZLE).unwrap();
        (1..=count)
            .map(|i| Entry {
                grid: grid.clone(),
                label: format!("Label {i}"),
            })
            .collect()
    }

    #[test]
    fn folded_sheets_read_in_order() {
        assert_eq!(fold_order(4), [[3, 0], [1, 2]]);
        assert_eq!(fold_order(5), [[7, 0], [1, 6], [5, 2], [3, 4]]);
        assert!(fold_order(0).is_empty());
    }

    #[test]
    fn booklets_have_all_puzzles_and_solutions() {
        for per_page in PER_PAGE {
            let options = BookletOptions { per_page, ..options() };
            let pages = booklet(&entries(21), &options);
            assert_eq!(pages.len(), 21usize.div_ceil(per_page) + 2);
            let text: String = pages.iter().map(Drawing::to_svg).collect();
            assert_eq!(text.matches("Label ").count(), 21);
            assert_eq!(text.matches("Solutions").count(), 2);
        }
        let folded = BookletOptions {
            fold: true,
            ..options()
        };
        // Two pages of puzzles and one of solutions: both sides of one sheet.
        assert_eq!(booklet(&entries(8), &folded).len(), 2);
    }

    #[test]
    fn boards_stay_on_the_page() {
        for paper in Paper::ALL {
            for (size, top) in [(paper.size(), MARGIN), ((paper.size().1 / 2.0, paper.size().0), 74.0)] {
                for (columns, rows) in [(1, 1), (1, 2), (2, 2), (2, 3), (3, 4), (4, 5)] {
                    let tiles = Tiles::new(size, top, columns, rows, 16.0);
                    let (x, y) = tiles.corner(tiles.per_page() - 1);
                    assert!(tiles.start.0 >= MARGIN - 0.1 && tiles.board > 50.0);
                    assert!(x + tiles.board <= size.0 - MARGIN + 0.1, "{paper:?} {columns}×{rows}");
                    assert!(y + tiles.caption + tiles.board <= size.1 - MARGIN + 0.1);
                    assert!(tiles.step.0 > tiles.board || columns == 1);
                }
            }
        }
    }

    #[test]
    fn text_is_wrapped() {
        assert_eq!(wrap("one two", 10.0, 1000.0, 3), ["one two"]);
        assert_eq!(wrap("one two", 10.0, 25.0, 3), ["one ", "two"]);
        assert_eq!(wrap("aaaaaaaaaa", 10.0, 28.0, 1), ["aaaa…"]);
    }

    #[test]
    fn documents_and_pictures_are_written() {
        let grid = Grid::parse(PUZZLE).unwrap();
        let steps = Solver::default().solve(&grid).steps;
        let singles = |n| format!("{n} singles");
        let pages = solution_path(
            "Title <1>",
            &grid,
            &steps,
            Paper::Letter,
            |s| s.technique.name().into(),
            singles,
        );
        assert!(pages.len() > 1);
        let renderer = Renderer::default();
        let pdf = renderer.pdf(&pages);
        assert!(pdf.starts_with(b"%PDF-") && pdf.trim_ascii_end().ends_with(b"%%EOF"));
        let png = renderer.png(
            &Position::new(&grid).with_candidates(steps.first()),
            &Palette::default(),
            300,
        );
        assert!(png.starts_with(b"\x89PNG"));
        assert_eq!(png[16..24], [0, 0, 1, 44, 0, 0, 1, 44]);
    }
}
