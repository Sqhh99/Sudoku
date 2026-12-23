//! Drawing a position: digits, candidates, and the pattern of a step.

use crate::drawing::{Anchor, Drawing, Text};
use sudoku_core::{Candidate, Cell, DigitSet, Grid, col_of, row_of};
use sudoku_solver::{Link, Role, Step};

/// Colours of the board, `0xrrggbb`.
#[derive(Clone, Debug)]
pub struct Palette {
    pub box_lines: u32,
    pub cell_lines: u32,
    pub cell: u32,
    pub givens: u32,
    pub digits: u32,
    pub notes: u32,
    /// Colours to draw instead of the digits 1 to 9.
    pub symbols: Option<[u32; 9]>,
}

impl Default for Palette {
    /// For paper.
    fn default() -> Self {
        Self {
            box_lines: 0x000000,
            cell_lines: 0x9a9a9a,
            cell: 0xffffff,
            givens: 0x000000,
            digits: 0x1d4ed8,
            notes: 0x555555,
            symbols: None,
        }
    }
}

/// What to draw.
#[derive(Clone, Debug)]
pub struct Position<'a> {
    pub grid: &'a Grid,
    /// Small digits in the empty cells.
    pub notes: Option<[DigitSet; 81]>,
    /// The step to explain; its candidates are drawn in any case.
    pub step: Option<&'a Step>,
    /// Cells and candidates marked with a colour.
    pub cell_colors: Vec<(Cell, u32)>,
    pub note_colors: Vec<(Candidate, u32)>,
}

impl<'a> Position<'a> {
    pub fn new(grid: &'a Grid) -> Self {
        Self {
            grid,
            notes: None,
            step: None,
            cell_colors: Vec::new(),
            note_colors: Vec::new(),
        }
    }

    /// With all candidates, and the pattern of `step`.
    pub fn with_candidates(mut self, step: Option<&'a Step>) -> Self {
        self.notes = Some(std::array::from_fn(|c| self.grid.candidates(c as Cell)));
        self.step = step;
        self
    }
}

const ELIMINATION: u32 = 0xef4444;
const PLACEMENT: u32 = 0x22c55e;
const LINK: u32 = 0xdc2626;
const BASE_UNIT: u32 = 0x3b82f6;
const COVER_UNIT: u32 = 0xf59e0b;

fn role_color(role: Role) -> u32 {
    match role {
        Role::Primary => 0x22c55e,
        Role::Secondary => 0x3b82f6,
        Role::EndoFin => 0xa855f7,
        Role::ColorA => 0xf59e0b,
        Role::ColorB => 0x06b6d4,
        Role::ColorC => 0xec4899,
        Role::ColorD => 0x84cc16,
    }
}

/// `amount` (`0..=1`) of `top` over `below`.
fn mix(below: u32, top: u32, amount: f32) -> u32 {
    [16, 8, 0].into_iter().fold(0, |color, shift| {
        let channel = |c: u32| ((c >> shift) & 0xff) as f32;
        let mixed = channel(below) + (channel(top) - channel(below)) * amount;
        color << 8 | mixed.round() as u32
    })
}

/// Black or white, whichever is easier to read on `color`.
fn text_on(color: u32) -> u32 {
    let [r, g, b] = [16, 8, 0].map(|shift| ((color >> shift) & 0xff) as f32 / 255.0);
    if 0.299 * r + 0.587 * g + 0.114 * b > 0.6 {
        0x000000
    } else {
        0xffffff
    }
}

/// Lengths for a board whose width is `size`.
#[derive(Clone, Copy)]
struct Geometry {
    cell: f32,
    thin: f32,
    thick: f32,
}

impl Geometry {
    fn new(size: f32) -> Self {
        let (thick, thin) = (size / 200.0, size / 600.0);
        let cell = (size - 4.0 * thick - 6.0 * thin) / 9.0;
        Self { cell, thin, thick }
    }

    fn offset(&self, i: u8) -> f32 {
        let (band, rest) = (f32::from(i / 3), f32::from(i % 3));
        self.thick + band * (3.0 * self.cell + 2.0 * self.thin + self.thick) + rest * (self.cell + self.thin)
    }

    fn corner(&self, cell: Cell) -> (f32, f32) {
        (self.offset(col_of(cell)), self.offset(row_of(cell)))
    }

    fn center(&self, c: Candidate) -> (f32, f32) {
        let ((x, y), slot, i) = (self.corner(c.cell), self.cell / 3.0, c.digit - 1);
        let middle = |i: u8| (f32::from(i) + 0.5) * slot;
        (x + middle(i % 3), y + middle(i / 3))
    }
}

/// Draws a board `size` points wide.
pub fn draw(position: &Position, palette: &Palette, size: f32) -> Drawing {
    let g = Geometry::new(size);
    let mut out = Drawing::new(size, size);
    out.rect(0.0, 0.0, size, size, palette.box_lines);
    let box_size = 3.0 * g.cell + 2.0 * g.thin;
    for b in 0..9u8 {
        let (x, y) = (g.offset(b % 3 * 3), g.offset(b / 3 * 3));
        out.rect(x, y, box_size, box_size, palette.cell_lines);
    }
    for cell in 0..81 {
        draw_cell(&mut out, g, position, palette, cell);
    }
    for link in position.step.iter().flat_map(|s| &s.links) {
        draw_link(&mut out, g, link);
    }
    out
}

fn draw_cell(out: &mut Drawing, g: Geometry, position: &Position, palette: &Palette, cell: Cell) {
    let (x, y) = g.corner(cell);
    let mut background = palette.cell;
    if let Some((_, color)) = position.cell_colors.iter().find(|(c, _)| *c == cell) {
        background = mix(background, *color, 0.32);
    }
    if let Some(step) = position.step {
        if step.base_units.iter().any(|u| u.cells().contains(cell)) {
            background = mix(background, BASE_UNIT, 0.12);
        } else if step.cover_units.iter().any(|u| u.cells().contains(cell)) {
            background = mix(background, COVER_UNIT, 0.14);
        }
    }
    out.rect(x, y, g.cell, g.cell, background);

    let symbol = |digit: u8| palette.symbols.map(|s| s[usize::from(digit - 1)]);
    let value = position.grid.value(cell);
    if value != 0 {
        let given = position.grid.is_given(cell);
        let color = if given { palette.givens } else { palette.digits };
        let (x, y) = (x + g.cell / 2.0, y + g.cell / 2.0);
        match symbol(value) {
            Some(fill) => {
                if given {
                    out.circle(x, y, g.cell * 0.36, color);
                }
                out.circle(x, y, g.cell * 0.31, fill);
            }
            None => {
                let style = Text {
                    size: g.cell * 0.66,
                    color,
                    bold: given,
                    anchor: Anchor::Middle,
                };
                out.centered(x, y, &value.to_string(), style);
            }
        }
        return;
    }

    let slot = g.cell / 3.0;
    let noted = position.notes.map_or(DigitSet::EMPTY, |notes| notes[usize::from(cell)]);
    for digit in 1..=9u8 {
        let candidate = Candidate::new(cell, digit);
        let role = position.step.and_then(|step| {
            if step.eliminations.contains(&candidate) {
                Some(ELIMINATION)
            } else if step.placements.contains(&candidate) {
                Some(PLACEMENT)
            } else {
                let found = step.highlights.iter().find(|(c, _)| *c == candidate);
                found.map(|(_, role)| role_color(*role))
            }
        });
        if role.is_none() && !noted.contains(digit) {
            continue;
        }
        let painted = position.note_colors.iter().find(|(c, _)| *c == candidate);
        let mark = role.or(painted.map(|(_, color)| *color));
        let (x, y) = g.center(candidate);
        if let Some(mark) = mark {
            out.circle(x, y, slot * 0.46, mark);
        }
        let mut color = mark.map_or(palette.notes, |_| 0xffffff);
        let mut text = digit.to_string();
        if let Some(fill) = symbol(digit) {
            out.circle(x, y, slot * 0.3, fill);
            if role != Some(ELIMINATION) {
                continue;
            }
            // The mark's red may be the colour itself.
            (color, text) = (text_on(fill), "×".into());
        }
        let style = Text {
            size: slot * 0.74,
            color,
            bold: mark.is_some(),
            anchor: Anchor::Middle,
        };
        out.centered(x, y, &text, style);
    }
}

/// An arrow between the closest candidates of two nodes; weak links are
/// dashed.
fn draw_link(out: &mut Drawing, g: Geometry, link: &Link) {
    let ends = link
        .from
        .candidates()
        .flat_map(|a| link.to.candidates().map(move |b| (a, b)));
    let distance = |(a, b): (Candidate, Candidate)| {
        let ((x1, y1), (x2, y2)) = (g.center(a), g.center(b));
        (x2 - x1).hypot(y2 - y1)
    };
    let Some((from, to)) = ends.min_by(|a, b| distance(*a).total_cmp(&distance(*b))) else {
        return;
    };
    let ((x1, y1), (x2, y2)) = (g.center(from), g.center(to));
    let len = distance((from, to));
    if len < 0.01 {
        return;
    }
    let (ux, uy) = ((x2 - x1) / len, (y2 - y1) / len);
    // Bent towards the middle of the board, so that links in one line can be
    // told apart and stay on the board.
    let middle = out.width / 2.0;
    let (cx, cy) = ((x1 + x2) / 2.0, (y1 + y2) / 2.0);
    let side = if ux * (middle - cy) - uy * (middle - cx) >= 0.0 {
        1.0
    } else {
        -1.0
    };
    let bend = (len * 0.12).min(g.cell * 0.6) * side;
    let (mx, my) = (cx - uy * bend, cy + ux * bend);
    let radius = g.cell * 0.16;
    let tangent = (x2 - mx).hypot(y2 - my).max(0.001);
    let (tx, ty) = ((x2 - mx) / tangent, (y2 - my) / tangent);
    let (sx, sy) = (x1 + ux * radius, y1 + uy * radius);
    let (ex, ey) = (x2 - tx * radius, y2 - ty * radius);
    let width = g.cell * 0.03;
    let dash = if link.strong {
        String::new()
    } else {
        format!(r#" stroke-dasharray="{:.2} {:.2}""#, width * 2.5, width * 2.0)
    };
    out.push(format_args!(
        r##"<path d="M{sx:.2} {sy:.2}Q{mx:.2} {my:.2} {ex:.2} {ey:.2}" fill="none" stroke="#{LINK:06x}" stroke-width="{width:.2}"{dash}/>"##
    ));
    let head = g.cell * 0.12;
    let (bx, by) = (ex - tx * head, ey - ty * head);
    let (nx, ny) = (-ty * head / 2.0, tx * head / 2.0);
    out.push(format_args!(
        r##"<path d="M{ex:.2} {ey:.2}L{:.2} {:.2}L{:.2} {:.2}Z" fill="#{LINK:06x}"/>"##,
        bx + nx,
        by + ny,
        bx - nx,
        by - ny
    ));
}
