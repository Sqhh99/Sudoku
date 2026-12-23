//! The Sudoku board: cells, pencil marks, selection, step highlighting and
//! chain arrows.

use crate::game::{Colors, Notes};
use crate::theme::Theme;
use crate::ui::components::symbol;
use crate::ui::liquid::{self, Choice, MarkerStyle};
use crate::ui::motion;
use crate::ui::selection_outline::{outline_loops, paint_selection};
use gpui::{
    Animation, AnimationExt, App, Bounds, BoxShadow, FontWeight, Hsla, IntoElement, MouseButton, ParentElement,
    PathBuilder, Pixels, Point, RenderOnce, SpringAnimation, Styled, Window, canvas, div, point, prelude::*, px, size,
};
use std::f32::consts::PI;
use std::rc::Rc;
use std::time::Duration;
use sudoku_core::{Candidate, Cell, CellSet, DigitSet, Grid, Unit, col_of, peers, row_of};
use sudoku_solver::{Link, Node, Role, Step};

/// A mouse press on a cell.
#[derive(Clone, Copy, Debug)]
pub struct CellPress {
    pub cell: Cell,
    /// ⌘ or ⇧ held: add to / remove from the selection instead of replacing it.
    pub extend: bool,
}

pub type CellPressHandler = Rc<dyn Fn(&CellPress, &mut Window, &mut App)>;
/// Called when the pointer enters a cell with the button held (drag-select).
pub type CellDragHandler = Rc<dyn Fn(&Cell, &mut Window, &mut App)>;
/// Called when a note is clicked in colour mode.
pub type CandidateHandler = Rc<dyn Fn(&Candidate, &mut Window, &mut App)>;

/// How much of a step to reveal on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reveal {
    /// Only tint the units involved ("look here").
    Area,
    /// Show the whole pattern, links and eliminations.
    Full,
}

/// Cells lighting up in a wave that spreads from `origin`, after the player
/// completed a row, column or box (or the whole puzzle).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Flash {
    pub origin: Cell,
    pub cells: CellSet,
    /// Changes for every new flash so its animation restarts.
    pub serial: u64,
}

impl Flash {
    /// Seconds the wave needs to travel one cell.
    const STEP: f32 = 0.05;
    /// Seconds each cell stays lit.
    const PULSE: f32 = 0.45;

    fn delay(&self, cell: Cell) -> f32 {
        let dr = row_of(cell) as f32 - row_of(self.origin) as f32;
        let dc = col_of(cell) as f32 - col_of(self.origin) as f32;
        (dr * dr + dc * dc).sqrt() * Self::STEP
    }

    /// Length of the whole wave, in seconds.
    pub fn total(&self) -> f32 {
        self.cells.iter().map(|c| self.delay(c)).fold(0.0, f32::max) + Self::PULSE
    }

    /// Brightness (`0..=1`) of `cell` at normalised time `t` of the wave.
    fn level(&self, cell: Cell, t: f32) -> f32 {
        let x = (t * self.total() - self.delay(cell)) / Self::PULSE;
        if (0.0..1.0).contains(&x) { (x * PI).sin() } else { 0.0 }
    }
}

/// Corner radius of a cell's outline with liquid glass, per cell size.
const LIQUID_RADIUS: f32 = 0.24;

/// Outer corner radius of the board.
const BOARD_RADIUS: f32 = 12.;

/// Pixel layout of the board. Boxes are separated by thick lines, cells by
/// thin ones.
#[derive(Clone, Copy, Debug)]
pub struct Geometry {
    pub cell: f32,
    pub thin: f32,
    pub thick: f32,
}

impl Geometry {
    pub fn for_size(board: f32) -> Self {
        let thick = 3.0;
        let thin = 1.0;
        let cell = ((board - 4.0 * thick - 6.0 * thin) / 9.0).floor();
        Self { cell, thin, thick }
    }

    pub fn size(&self) -> f32 {
        4.0 * self.thick + 6.0 * self.thin + 9.0 * self.cell
    }

    /// Offset of row or column `i` from the board's edge.
    pub fn offset(&self, i: u8) -> f32 {
        let i = i as f32;
        let band = (i / 3.0).floor();
        self.thick + band * (3.0 * self.cell + 2.0 * self.thin + self.thick) + (i % 3.0) * (self.cell + self.thin)
    }

    /// [`Self::offset`] for a fractional row or column, for things moving
    /// between cells.
    pub fn offset_at(&self, i: f32) -> f32 {
        let i = i.clamp(0.0, 8.0);
        let (lo, hi) = (i.floor() as u8, i.ceil() as u8);
        let (a, b) = (self.offset(lo), self.offset(hi));
        a + (b - a) * i.fract()
    }

    /// Centre of a candidate's slot, relative to the board.
    pub fn candidate_center(&self, c: Candidate) -> (f32, f32) {
        let slot = self.cell / 3.0;
        let i = (c.digit - 1) as f32;
        let x = self.offset(col_of(c.cell)) + (i % 3.0) * slot + slot / 2.0;
        let y = self.offset(row_of(c.cell)) + (i / 3.0).floor() * slot + slot / 2.0;
        (x, y)
    }

    /// The two closest candidates of two nodes, where their link is drawn.
    fn link_ends(&self, link: &Link) -> (Candidate, Candidate) {
        let distance = |(a, b): &(Candidate, Candidate)| {
            let ((x1, y1), (x2, y2)) = (self.candidate_center(*a), self.candidate_center(*b));
            (x2 - x1).hypot(y2 - y1)
        };
        link.from
            .candidates()
            .flat_map(|a| link.to.candidates().map(move |b| (a, b)))
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))
            .expect("nodes are not empty")
    }

    /// Outline around the candidates of a group node, relative to the board.
    fn group_outline(&self, node: Node) -> Bounds<Pixels> {
        let radius = self.cell / 3.0 * 0.45 + 2.5;
        let centers = || node.candidates().map(|c| self.candidate_center(c));
        let (left, top) = centers().fold((f32::MAX, f32::MAX), |a, c| (a.0.min(c.0), a.1.min(c.1)));
        let (right, bottom) = centers().fold((0f32, 0f32), |a, c| (a.0.max(c.0), a.1.max(c.1)));
        Bounds::from_corners(point(px(left), px(top)), point(px(right), px(bottom))).dilate(px(radius))
    }

    /// Where the outline of a selected cell belongs, relative to the board.
    fn selected(&self, cell: Cell) -> Bounds<Pixels> {
        let (x, y) = (self.offset(col_of(cell)), self.offset(row_of(cell)));
        Bounds::new(point(px(x), px(y)), size(px(self.cell), px(self.cell))).dilate(px(1.5))
    }

    /// Radius that makes an inner layer follow the board's rounded frame.
    fn inner_radius(&self) -> gpui::Pixels {
        px(BOARD_RADIUS - self.thick)
    }
}

/// Which outer corner of the board a cell (or box) occupies.
#[derive(Clone, Copy)]
enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Corner {
    fn of_cell(cell: Cell) -> Option<Self> {
        match cell {
            0 => Some(Self::TopLeft),
            8 => Some(Self::TopRight),
            72 => Some(Self::BottomLeft),
            80 => Some(Self::BottomRight),
            _ => None,
        }
    }

    fn of_box(b: u8) -> Option<Self> {
        match b {
            0 => Some(Self::TopLeft),
            2 => Some(Self::TopRight),
            6 => Some(Self::BottomLeft),
            8 => Some(Self::BottomRight),
            _ => None,
        }
    }
}

/// Rounds the corner of `el` that touches the board's frame, so that no
/// square layer pokes out of the rounded outline.
fn round_corner(el: gpui::Div, corner: Option<Corner>, radius: gpui::Pixels) -> gpui::Div {
    match corner {
        Some(Corner::TopLeft) => el.rounded_tl(radius),
        Some(Corner::TopRight) => el.rounded_tr(radius),
        Some(Corner::BottomLeft) => el.rounded_bl(radius),
        Some(Corner::BottomRight) => el.rounded_br(radius),
        None => el,
    }
}

#[derive(IntoElement)]
pub struct Board {
    /// Values and givens.
    pub grid: Grid,
    /// Pencil marks to show in empty cells.
    pub notes: Notes,
    pub geometry: Geometry,
    pub selection: CellSet,
    pub cursor: Option<Cell>,
    pub highlight_digit: Option<u8>,
    /// Cells marked by the digit filter, and their tint.
    pub filtered: Option<(CellSet, Hsla)>,
    /// Cells whose digit repeats in a row, column or box.
    pub conflicts: CellSet,
    pub step: Option<(Step, Reveal)>,
    pub hidden: bool,
    /// Colours painted by the player.
    pub colors: Colors,
    /// Highlight cells with exactly two notes.
    pub pairs_filter: bool,
    /// Clicking a note paints it instead of selecting the cell.
    pub color_mode: bool,
    /// The digit the player placed last, with a serial that restarts its
    /// landing animation.
    pub placed: Option<(Cell, u64)>,
    pub flash: Option<Flash>,
    pub on_press: CellPressHandler,
    pub on_drag: CellDragHandler,
    pub on_candidate: CandidateHandler,
    /// Right mouse button pressed on a cell.
    pub on_secondary: CellDragHandler,
    /// Left mouse button released over a cell (ends a click or a drag).
    pub on_release: CellDragHandler,
}

/// Per-candidate decoration derived from the active step.
#[derive(Clone, Copy, PartialEq)]
enum Mark {
    None,
    Role(Role),
    Placement,
    Elimination,
}

impl Board {
    fn full_step(&self) -> Option<&Step> {
        match &self.step {
            Some((step, Reveal::Full)) => Some(step),
            _ => None,
        }
    }

    fn mark(&self, cell: Cell, digit: u8) -> Mark {
        let Some(step) = self.full_step() else {
            return Mark::None;
        };
        let c = Candidate::new(cell, digit);
        if step.eliminations.contains(&c) {
            Mark::Elimination
        } else if step.placements.contains(&c) {
            Mark::Placement
        } else if let Some((_, role)) = step.highlights.iter().find(|(h, _)| *h == c) {
            Mark::Role(*role)
        } else {
            Mark::None
        }
    }

    /// Notes plus every candidate the shown step refers to, so a hint is
    /// readable even when the player has not written those notes.
    fn shown_candidates(&self, cell: Cell) -> DigitSet {
        let mut set = self.notes[cell as usize];
        if let Some(step) = self.full_step() {
            let touched = step
                .highlights
                .iter()
                .map(|(c, _)| *c)
                .chain(step.eliminations.iter().copied())
                .chain(step.placements.iter().copied());
            for c in touched {
                if c.cell == cell {
                    set.insert(c.digit);
                }
            }
        }
        set
    }

    fn unit_tint(&self, cell: Cell, theme: &Theme) -> Option<Hsla> {
        let (step, _) = self.step.as_ref()?;
        let in_units = |units: &[Unit]| units.iter().any(|u| u.cells().contains(cell));
        if in_units(&step.base_units) {
            Some(theme.base_unit)
        } else if in_units(&step.cover_units) {
            Some(theme.cover_unit)
        } else {
            None
        }
    }

    fn cell_background(&self, cell: Cell, theme: &Theme) -> Hsla {
        let value = self.grid.value(cell);
        let single = self.selection.len() == 1;
        if value != 0 && self.grid.is_given(cell) && self.conflicts.contains(cell) {
            theme.cell // the red conflict tint goes on top of a plain cell
        } else if (value != 0 && self.highlight_digit == Some(value))
            || (self.pairs_filter && value == 0 && self.notes[cell as usize].len() == 2)
        {
            theme.cell_same_digit
        } else if let Some((_, tint)) = self.filtered.filter(|(cells, _)| cells.contains(cell)) {
            theme.cell.blend(tint)
        } else if single && self.step.is_none() && self.cursor.is_some_and(|s| peers(s).contains(cell)) {
            theme.cell_peer
        } else {
            theme.cell
        }
    }

    fn render_cell(&self, cell: Cell, theme: &Theme) -> impl IntoElement {
        let g = self.geometry;
        let (x, y) = (g.offset(col_of(cell)), g.offset(row_of(cell)));
        let value = self.grid.value(cell);
        let corner = Corner::of_cell(cell);
        let (on_press, on_drag) = (self.on_press.clone(), self.on_drag.clone());
        let (on_secondary, on_release) = (self.on_secondary.clone(), self.on_release.clone());

        let mut el = round_corner(
            div()
                .absolute()
                .left(px(x))
                .top(px(y))
                .size(px(g.cell))
                .bg(self.cell_background(cell, theme)),
            corner,
            g.inner_radius(),
        )
        .id(("cell", cell as u32))
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, move |e, window, cx| {
            let extend = e.modifiers.platform || e.modifiers.shift;
            on_press(&CellPress { cell, extend }, window, cx);
        })
        .on_mouse_move(move |e, window, cx| {
            if e.pressed_button == Some(MouseButton::Left) {
                on_drag(&cell, window, cx);
            }
        })
        .on_mouse_down(MouseButton::Right, move |_, window, cx| {
            cx.stop_propagation();
            on_secondary(&cell, window, cx);
        })
        .on_mouse_up(MouseButton::Left, move |_, window, cx| on_release(&cell, window, cx));

        let painted = self.colors.cells[cell as usize];
        if painted != 0 && !self.hidden {
            el = el.child(round_corner(
                div().absolute().inset_0().bg(theme.paint(painted).opacity(0.32)),
                corner,
                g.inner_radius(),
            ));
        }
        if let Some(tint) = self.unit_tint(cell, theme) {
            el = el.child(round_corner(
                div().absolute().inset_0().bg(tint),
                corner,
                g.inner_radius(),
            ));
        }
        if self.hidden {
            // A soft blob instead of the digit makes the board look blurred.
            if value != 0 {
                let blob = g.cell * 0.22;
                el = el.child(div().absolute().inset_0().flex().items_center().justify_center().child(
                    div().size(px(blob)).rounded_full().shadow(vec![
                        BoxShadow::new(px(0.), px(0.), theme.given_text.opacity(0.35))
                            .blur_radius(px(g.cell * 0.32))
                            .spread_radius(px(g.cell * 0.08)),
                    ]),
                ));
            }
            return el;
        }
        if theme.glass.is_some() {
            el = el.child(liquid::target(px(g.cell * LIQUID_RADIUS), 0.6, false));
        }

        if let Some(flash) = self.flash.filter(|f| f.cells.contains(cell)) {
            let color = theme.accent;
            el = el.child(
                round_corner(div().absolute().inset_0(), corner, g.inner_radius()).with_animation(
                    ("flash", flash.serial as u32),
                    Animation::new(Duration::from_secs_f32(flash.total())),
                    move |d, t| d.bg(color.opacity(0.3 * flash.level(cell, t))),
                ),
            );
        }

        // In a clash only the player's own digits turn red; a given they
        // clash with keeps its colour and gets a red-tinted cell instead.
        let conflict = value != 0 && self.conflicts.contains(cell);
        if conflict && self.grid.is_given(cell) {
            el = el.child(round_corner(
                div().absolute().inset_0().bg(theme.wrong_text.opacity(0.14)),
                corner,
                g.inner_radius(),
            ));
        }

        if value != 0 {
            let given = self.grid.is_given(cell);
            let color = if conflict && !given {
                theme.wrong_text
            } else if given {
                theme.given_text
            } else {
                theme.value_text
            };
            let size = g.cell * 0.56;
            let digit = div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(size))
                .font_weight(if given {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .text_color(color)
                .map(|el| match symbol(value, g.cell * 0.66, false, theme) {
                    // A ring sets the givens apart, as their weight does.
                    Some(circle) => {
                        el.child(circle.when(given || conflict, |c| c.border(px(g.cell * 0.05)).border_color(color)))
                    }
                    None => el.child(value.to_string()),
                });
            let just_placed = self.placed.filter(|(c, _)| *c == cell).map(|(_, serial)| serial as u32);
            el = match just_placed {
                // A digit that breaks a rule shakes; any other lands with a
                // small bounce.
                Some(serial) if conflict && !given => {
                    let amplitude = g.cell * 0.07;
                    el.child(digit.with_animation(
                        ("shake", serial),
                        Animation::new(Duration::from_millis(420)),
                        move |d, t| {
                            let dx = (t * PI * 6.0).sin() * (1.0 - t) * amplitude;
                            d.left(px(dx)).right(px(-dx))
                        },
                    ))
                }
                Some(serial) => el.child(digit.with_animation(
                    ("pop", serial),
                    Animation::new(Duration::from_millis(280)),
                    move |d, t| {
                        d.text_size(px(size * (0.55 + 0.45 * motion::ease_out_back(t))))
                            .opacity((t * 3.0).min(1.0))
                    },
                )),
                None => el.child(digit),
            };
        } else {
            let shown = self.shown_candidates(cell);
            if !shown.is_empty() {
                el = el.child(self.render_candidates(cell, shown, theme));
            }
        }
        el
    }

    fn render_candidates(&self, cell: Cell, shown: DigitSet, theme: &Theme) -> impl IntoElement {
        let g = self.geometry;
        let slot = g.cell / 3.0;
        let allowed = self.grid.allowed_digits(cell);
        let mut rows: Vec<gpui::Div> = (0..3).map(|_| div().flex_1().flex().flex_row()).collect();
        for digit in 1..=9u8 {
            let present = shown.contains(digit);
            let mark = if present { self.mark(cell, digit) } else { Mark::None };
            let filtered = present && self.highlight_digit == Some(digit);
            let dot = slot * 0.9;
            let mut inner = div()
                .size(px(dot))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .text_size(px(slot * 0.68))
                .line_height(px(dot));
            if present {
                inner = match mark {
                    Mark::Elimination => inner.bg(theme.elimination).text_color(gpui::white()),
                    Mark::Placement => inner.bg(theme.role_primary).text_color(gpui::white()),
                    Mark::Role(role) => inner.bg(theme.role(role)).text_color(gpui::white()),
                    Mark::None if self.colors.candidate(cell, digit) != 0 => inner
                        .bg(theme.paint(self.colors.candidate(cell, digit)))
                        .text_color(gpui::white())
                        .font_weight(FontWeight::SEMIBOLD),
                    Mark::None if filtered => inner
                        .bg(theme.accent)
                        .text_color(theme.on_accent)
                        .font_weight(FontWeight::SEMIBOLD),
                    // A note that a placed peer already rules out.
                    Mark::None if !allowed.contains(digit) => {
                        inner.text_color(theme.wrong_text).font_weight(FontWeight::SEMIBOLD)
                    }
                    Mark::None => inner.text_color(theme.candidate_text),
                };
                if mark != Mark::None {
                    inner = inner.font_weight(FontWeight::SEMIBOLD);
                }
                inner = match symbol(digit, slot * 0.58, false, theme) {
                    // The ring's red may be the colour itself.
                    Some(circle) if mark == Mark::Elimination => inner.child(
                        circle
                            .text_size(px(slot * 0.6))
                            .line_height(px(slot * 0.58))
                            .text_color(theme.on_symbol(digit))
                            .child("×"),
                    ),
                    Some(circle) => {
                        let ruled_out = mark == Mark::None && !allowed.contains(digit);
                        inner.child(circle.when(ruled_out, |c| c.border(px(1.5)).border_color(theme.wrong_text)))
                    }
                    None => inner.child(digit.to_string()),
                };
            }
            let mut slot_el = div()
                .id(("cand", cell as u32 * 10 + digit as u32))
                .flex_1()
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .child(inner);
            if self.color_mode && present {
                let on_candidate = self.on_candidate.clone();
                slot_el = slot_el
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        cx.stop_propagation();
                        on_candidate(&Candidate::new(cell, digit), window, cx);
                    });
            }
            let row = &mut rows[((digit - 1) / 3) as usize];
            *row = std::mem::replace(row, div()).child(slot_el);
        }
        div().absolute().inset_0().flex().flex_col().children(rows)
    }
}

impl RenderOnce for Board {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::get(cx).clone();
        let g = self.geometry;
        let links: Vec<Link> = match self.full_step() {
            Some(step) if !self.hidden => step.links.clone(),
            _ => Vec::new(),
        };
        let link_color = theme.link;
        let mut board = div()
            .relative()
            .size(px(g.size()))
            .rounded(px(BOARD_RADIUS))
            .bg(theme.board_lines)
            .when_some(theme.board_font.clone(), |el, font| el.font_family(font))
            .shadow_lg();
        // Thin lines: each box gets its own backing so that only the gaps
        // between boxes show the thick line colour.
        let box_size = 3.0 * g.cell + 2.0 * g.thin;
        for b in 0..9u8 {
            board = board.child(round_corner(
                div()
                    .absolute()
                    .left(px(g.offset((b % 3) * 3)))
                    .top(px(g.offset((b / 3) * 3)))
                    .size(px(box_size))
                    .bg(theme.board_thin_lines),
                Corner::of_box(b),
                g.inner_radius(),
            ));
        }
        for cell in 0..81u8 {
            board = board.child(self.render_cell(cell, &theme));
        }
        if theme.glass.is_some() && !self.hidden && self.selection.len() == 1 {
            // Flows from cell to cell.
            let cell = self.selection.iter().next().expect("one cell is selected");
            let choice = Choice {
                group: "selected-cell",
                key: cell as u64,
            };
            let style = MarkerStyle {
                fill: theme.accent.opacity(0.13),
                radius: g.cell * LIQUID_RADIUS,
                outline: (2.5, theme.accent),
                slack: g.cell * 0.2,
            };
            board = board.child(
                canvas(
                    |_, _, _| {},
                    move |board, _, window, cx| {
                        let rest = g.selected(cell) + board.origin;
                        liquid::paint_marker(choice, rest, style, window, cx)
                    },
                )
                .absolute()
                .inset_0(),
            );
        } else if !self.hidden
            && let Some(anchor) = self
                .cursor
                .filter(|c| self.selection.contains(*c))
                .or(self.selection.iter().next())
        {
            let loops = outline_loops(self.selection);
            let (fill, stroke) = (theme.accent.opacity(0.13), theme.accent);
            let outline = canvas(
                |_, _, _| {},
                move |bounds, _, window, _| paint_selection(bounds, g, &loops, fill, stroke, window),
            )
            .absolute()
            .size(px(g.size()));
            // A single selected cell glides to its new place. The springs
            // run in cell units, so resizing the board does not move them,
            // and follow the cursor while several cells are selected too, so
            // the glide starts from the last cursor when that ends.
            let single = self.selection.len() == 1;
            let (col, row) = (col_of(anchor) as f32, row_of(anchor) as f32);
            let shift = move |animated: f32, target: f32| {
                px(if single {
                    g.offset_at(animated) - g.offset_at(target)
                } else {
                    0.
                })
            };
            board = board.child(
                outline
                    .with_spring(
                        "selection-x",
                        SpringAnimation::new(motion::SNAPPY).to(col),
                        move |c, v: f32| c.left(shift(v, col)),
                    )
                    .with_spring(
                        "selection-y",
                        SpringAnimation::new(motion::SNAPPY).to(row),
                        move |c, v: f32| c.map_element(|c| c.top(shift(v, row))),
                    ),
            );
        }
        // A capsule around each group node of a chain.
        let mut groups: Vec<Node> = Vec::new();
        for node in links.iter().flat_map(|l| [l.from, l.to]) {
            if node.is_group() && !groups.contains(&node) {
                groups.push(node);
            }
        }
        for node in groups {
            let bounds = g.group_outline(node);
            // Not from `mark`: a candidate of the group may also be eliminated.
            let role = self
                .full_step()
                .and_then(|s| s.highlights.iter().find(|(c, _)| node.candidates().any(|n| n == *c)))
                .map(|(_, role)| *role);
            let color = role.map_or(link_color, |role| theme.role(role));
            board = board.child(
                div()
                    .absolute()
                    .left(bounds.origin.x)
                    .top(bounds.origin.y)
                    .w(bounds.size.width)
                    .h(bounds.size.height)
                    .rounded_full()
                    .border_2()
                    .border_color(color)
                    .bg(color.opacity(0.18)),
            );
        }
        if !links.is_empty() {
            board = board.child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| paint_links(bounds, g, &links, link_color, window),
                )
                .absolute()
                .inset_0(),
            );
        }
        board
    }
}

/// Draws chain links as arrows between candidate centres: strong links are
/// solid, weak links dashed.
fn paint_links(bounds: Bounds<Pixels>, g: Geometry, links: &[Link], color: Hsla, window: &mut Window) {
    let origin = bounds.origin;
    let at = |(x, y): (f32, f32)| -> Point<Pixels> { point(origin.x + px(x), origin.y + px(y)) };
    let radius = g.cell / 3.0 * 0.45;
    for link in links {
        let (from, to) = g.link_ends(link);
        let (x1, y1) = g.candidate_center(from);
        let (x2, y2) = g.candidate_center(to);
        let (dx, dy) = (x2 - x1, y2 - y1);
        let len = (dx * dx + dy * dy).sqrt();
        if len < 1.0 {
            continue;
        }
        let (ux, uy) = (dx / len, dy / len);
        // Bend the arrow slightly so collinear links stay readable.
        let bend = (len * 0.12).min(g.cell * 0.6);
        // Bend towards the board centre so arcs never leave the board.
        let centre = g.size() / 2.0;
        let (cx0, cy0) = ((x1 + x2) / 2.0, (y1 + y2) / 2.0);
        let sign = if (-uy) * (centre - cx0) + ux * (centre - cy0) >= 0.0 {
            1.0
        } else {
            -1.0
        };
        let (mx, my) = (cx0 - uy * bend * sign, cy0 + ux * bend * sign);
        let start = (x1 + ux * radius, y1 + uy * radius);
        // Direction into the end point follows the curve's tangent.
        let (tx, ty) = (x2 - mx, y2 - my);
        let tlen = (tx * tx + ty * ty).sqrt().max(0.001);
        let (tx, ty) = (tx / tlen, ty / tlen);
        let end = (x2 - tx * radius, y2 - ty * radius);

        let width = px(1.6);
        let mut builder = PathBuilder::stroke(width);
        if !link.strong {
            builder = builder.dash_array(&[px(4.), px(3.)]);
        }
        builder.move_to(at(start));
        builder.curve_to(at(end), at((mx, my)));
        if let Ok(path) = builder.build() {
            window.paint_path(path, color);
        }

        // Arrow head.
        let head = 7.0;
        let (bx, by) = (end.0 - tx * head, end.1 - ty * head);
        let (nx, ny) = (-ty * head * 0.5, tx * head * 0.5);
        let mut arrow = PathBuilder::fill();
        arrow.add_polygon(&[at(end), at((bx + nx, by + ny)), at((bx - nx, by - ny))], true);
        if let Ok(path) = arrow.build() {
            window.paint_path(path, color);
        }
    }
}
