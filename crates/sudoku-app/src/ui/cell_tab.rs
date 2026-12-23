//! The Cell tab of the side panel: the selected cell, enlarged, with a button
//! for every digit, note and colour.

use crate::assets::Icon;
use crate::game::{InputMode, PALETTE_SIZE};
use crate::i18n::Strings;
use crate::theme::Theme;
use crate::ui::app::SudokuApp;
use crate::ui::components::{caption, symbol};
use crate::ui::liquid;
use crate::ui::panel::empty_state;
use gpui::{AnyElement, Context, FontWeight, div, prelude::*, px};
use sudoku_core::cell_name;

impl SudokuApp {
    /// Enters a digit or note into the selection, whatever the input mode is.
    pub(crate) fn enter_in_cell(&mut self, digit: u8, note: bool, cx: &mut Context<Self>) {
        let mode = std::mem::replace(&mut self.mode, InputMode::Value);
        self.enter_digit(digit, note, cx);
        self.mode = mode;
    }

    pub(super) fn render_cell_tab(&self, theme: &Theme, t: &'static Strings, cx: &mut Context<Self>) -> AnyElement {
        let Some(cell) = self.cursor.filter(|c| self.selection.contains(*c)) else {
            return empty_state(theme, Icon::ZoomIn, t.no_cell, t.no_cell_text).into_any_element();
        };
        let grid = self.game.grid();
        let value = grid.value(cell);
        let several = self.selection.len() > 1;
        let title = if several {
            format!("{} +{}", cell_name(cell), self.selection.len() - 1)
        } else {
            cell_name(cell)
        };
        let status = if grid.is_given(cell) && !several {
            t.given_cell
        } else {
            ""
        };
        let header = div()
            .flex()
            .items_center()
            .child(div().flex_1().text_lg().font_weight(FontWeight::SEMIBOLD).child(title))
            .child(div().text_xs().text_color(theme.text_muted).child(status));
        let key = |id: (&'static str, u32), digit: u8, height: f32| {
            div()
                .id(id)
                .h(px(height))
                .flex()
                .items_center()
                .justify_center()
                .rounded_lg()
                .border_1()
                .border_color(theme.border)
                .map(|el| match symbol(digit, height * 0.62, true, theme) {
                    Some(circle) => el.child(circle),
                    None => el
                        .text_size(px(height * 0.46))
                        .when_some(theme.board_font.clone(), |el, font| el.font_family(font))
                        .child(digit.to_string()),
                })
        };
        let grid_of = || div().grid().grid_cols(3).gap_1p5();

        let mut digits = grid_of();
        for d in 1..=9u8 {
            digits = digits.child(
                key(("cell-digit", u32::from(d)), d, 52.)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.text)
                    .when(value == d, |el| el.bg(theme.accent_soft).border_color(theme.accent))
                    .cursor_pointer()
                    .map(|el| liquid::hover(el, theme.surface_hover, theme))
                    .on_click(cx.listener(move |this, _, _, cx| this.enter_in_cell(d, false, cx))),
            );
        }
        let allowed = grid.allowed_digits(cell);
        // With several cells, the notes that all of the empty ones have.
        let empty = self.selection.iter().filter(|&c| grid.value(c) == 0);
        let noted = empty
            .map(|c| self.game.notes()[usize::from(c)])
            .reduce(|all, notes| all & notes)
            .unwrap_or_default();
        let mut notes = grid_of();
        for d in 1..=9u8 {
            let set = noted.contains(d);
            let painted = if several {
                0
            } else {
                self.game.colors().candidate(cell, d)
            };
            let paint = self.color_mode && set && !several;
            notes = notes.child(
                key(("cell-note", u32::from(d)), d, 40.)
                    .text_color(match () {
                        () if set && !several && !allowed.contains(d) => theme.wrong_text,
                        () if set => theme.text,
                        () => theme.text_faint,
                    })
                    .when(set, |el| el.bg(theme.accent_soft).border_color(theme.accent))
                    .when(set && painted != 0, |el| el.bg(theme.paint(painted).opacity(0.5)))
                    .cursor_pointer()
                    .map(|el| liquid::hover(el, theme.surface_hover, theme))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if paint {
                            this.paint_candidate(cell, d, cx);
                        } else {
                            this.enter_in_cell(d, true, cx);
                        }
                    })),
            );
        }
        let current = self.game.colors().cells[usize::from(cell)];
        let mut colors = div().flex().justify_between();
        for k in 1..=PALETTE_SIZE {
            colors = colors.child(
                div()
                    .id(("cell-color", u32::from(k)))
                    .size(px(34.))
                    .rounded_full()
                    .bg(theme.paint(k))
                    .when(current == k, |el| el.border(px(3.)).border_color(theme.text))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| this.pick_color(k, cx))),
            );
        }
        let editable = !grid.is_given(cell);
        let section = |title: &'static str, content: gpui::Div| {
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(caption(title, theme))
                .child(content)
        };
        div()
            .flex()
            .flex_col()
            .gap_5()
            .child(header)
            // Several cells take notes only.
            .when(editable && !several, |el| el.child(section(t.cell_digit, digits)))
            .when(several || (editable && value == 0), |el| {
                el.child(section(t.mode_notes, notes))
            })
            .child(section(t.color, colors))
            .into_any_element()
    }
}
