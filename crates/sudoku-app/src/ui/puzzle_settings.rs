//! The Puzzles page of the settings dialog: where new puzzles have their
//! givens.

use crate::i18n::{Strings, fill};
use crate::settings::CluePattern;
use crate::theme::Theme;
use crate::ui::app::SudokuApp;
use crate::ui::components::{Button, ButtonStyle, Switch};
use crate::ui::liquid;
use crate::ui::overlays::{grouped_card, hairline, settings_group, settings_sections, toggle_row};
use gpui::{Context, FontWeight, div, prelude::*, px};
use sudoku_core::{CellSet, cell_at};
use sudoku_generator::{MIN_GIVENS, Symmetry, is_possible_pattern};

/// Cells that show a symmetry in its small picture, together with all that
/// belong to them.
const SAMPLE: [u8; 5] = [1, 11, 21, 30, 40];

impl SudokuApp {
    pub(super) fn render_puzzle_settings(
        &self,
        theme: &Theme,
        t: &'static Strings,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let mut layouts = div().grid().grid_cols(4).gap_2();
        for (symmetry, name) in Symmetry::ALL.into_iter().zip(t.symmetry_names) {
            let selected = self.settings.symmetry == symmetry;
            let cells = SAMPLE.iter().fold(CellSet::EMPTY, |all, &c| all | symmetry.orbit(c));
            layouts = layouts.child(
                div()
                    .id(("symmetry", symmetry as u32))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_1p5()
                    .py_2()
                    .rounded_lg()
                    .border_1()
                    .border_color(if selected { theme.accent } else { theme.border })
                    .bg(if selected {
                        theme.accent_soft
                    } else {
                        theme.surface_raised
                    })
                    .cursor_pointer()
                    .map(|el| liquid::hover(el, theme.surface_hover, theme))
                    .on_click(cx.listener(move |this, _, _, cx| this.set_symmetry(symmetry, cx)))
                    .child(picture(cells, theme))
                    .child(div().text_xs().font_weight(FontWeight::MEDIUM).child(name)),
            );
        }

        let pattern = &self.settings.clue_pattern;
        let possible = is_possible_pattern(pattern.cells);
        let (status, color) = if possible {
            (t.pattern_ready.to_string(), theme.text_muted)
        } else {
            (fill(t.pattern_impossible, &[&MIN_GIVENS]), theme.warning)
        };
        let side = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_2()
            .text_xs()
            .child(
                div()
                    .text_lg()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(fill(t.givens_count, &[&pattern.cells.len()])),
            )
            .child(div().text_color(color).child(status))
            .child(div().text_color(theme.text_muted).child(t.pattern_hint))
            .child(div().flex_1())
            .child(
                Button::new("pattern-from-game")
                    .label(t.pattern_from_game)
                    .style(ButtonStyle::Subtle)
                    .disabled(self.game.grid().givens().is_empty())
                    .on_click(cx.listener(|this, _, _, cx| {
                        let givens = this.game.grid().givens();
                        this.update_pattern(|p| p.cells = givens, cx);
                    })),
            )
            .child(
                Button::new("pattern-clear")
                    .label(t.pattern_clear)
                    .style(ButtonStyle::Subtle)
                    .disabled(pattern.cells.is_empty())
                    .on_click(cx.listener(|this, _, _, cx| this.update_pattern(|p| p.cells = CellSet::EMPTY, cx))),
            );
        let own = grouped_card(theme)
            .child(toggle_row(
                t.use_pattern,
                t.use_pattern_desc,
                Switch::new("use-pattern", pattern.used)
                    .on_click(cx.listener(|this, _, _, cx| this.update_pattern(|p| p.used = !p.used, cx))),
                theme,
            ))
            .child(hairline(theme))
            .child(
                div()
                    .flex()
                    .gap_4()
                    .p_4()
                    .child(self.render_pattern_editor(theme, cx))
                    .child(side),
            );
        settings_sections()
            .child(settings_group(t.symmetry, layouts, theme))
            .child(settings_group(t.own_pattern, own, theme))
    }

    /// A grid to click the givens into; the chosen symmetry is kept.
    fn render_pattern_editor(&self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let cells = self.settings.clue_pattern.cells;
        let mut grid = div()
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(2.))
            .p(px(4.))
            .rounded_md()
            .bg(theme.board_lines);
        for row in 0..9 {
            let mut line = div()
                .flex()
                .gap(px(2.))
                .when(row % 3 == 0 && row > 0, |el| el.mt(px(2.)));
            for col in 0..9 {
                let cell = cell_at(row, col);
                let given = cells.contains(cell);
                line = line.child(
                    div()
                        .id(("pattern-cell", u32::from(cell)))
                        .size(px(24.))
                        .when(col % 3 == 0 && col > 0, |el| el.ml(px(2.)))
                        .rounded(px(3.))
                        .bg(if given { theme.accent } else { theme.cell })
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| this.toggle_pattern_cell(cell, cx))),
                );
            }
            grid = grid.child(line);
        }
        grid
    }

    pub(crate) fn set_symmetry(&mut self, symmetry: Symmetry, cx: &mut Context<Self>) {
        if self.settings.symmetry != symmetry {
            self.update_settings(|s| s.symmetry = symmetry);
            self.layout_changed(cx);
        }
    }

    pub(crate) fn toggle_pattern_cell(&mut self, cell: u8, cx: &mut Context<Self>) {
        let orbit = self.settings.symmetry.orbit(cell);
        self.update_pattern(
            |p| {
                p.cells = if p.cells.contains(cell) {
                    p.cells - orbit
                } else {
                    p.cells | orbit
                };
            },
            cx,
        );
    }

    fn update_pattern(&mut self, change: impl FnOnce(&mut CluePattern), cx: &mut Context<Self>) {
        self.update_settings(|s| change(&mut s.clue_pattern));
        self.layout_changed(cx);
    }
}

/// A tiny grid with some cells marked.
fn picture(cells: CellSet, theme: &Theme) -> impl IntoElement {
    let mut grid = div().flex().flex_col().gap(px(1.));
    for row in 0..9 {
        let mut line = div().flex().gap(px(1.));
        for col in 0..9 {
            let marked = cells.contains(cell_at(row, col));
            line = line.child(
                div()
                    .size(px(5.))
                    .rounded(px(1.))
                    .bg(if marked { theme.accent } else { theme.border }),
            );
        }
        grid = grid.child(line);
    }
    grid
}
