//! The Board page of the settings dialog: colours, font, and colours instead
//! of digits.

use crate::board_style::{BoardPart, BoardStyle, PALETTE_COLUMNS, StylePart, palette};
use crate::i18n::Strings;
use crate::theme::Theme;
use crate::ui::app::SudokuApp;
use crate::ui::components::{Button, ButtonStyle, segmented, symbol};
use crate::ui::liquid;
use crate::ui::overlays::{grouped_card, hairline, settings_group, settings_sections};
use gpui::{Context, FontWeight, Hsla, SharedString, Window, div, prelude::*, px, rgb, uniform_list};
use std::rc::Rc;

impl SudokuApp {
    pub(crate) fn update_board(
        &mut self,
        change: impl FnOnce(&mut BoardStyle),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.update_settings(|s| change(&mut s.board));
        self.apply_theme(window, cx);
    }

    /// Changes the colour of the selected part; `None` restores it.
    pub(crate) fn pick_board_color(&mut self, color: Option<u32>, window: &mut Window, cx: &mut Context<Self>) {
        let (part, appearance) = (self.style_part, Theme::get(cx).appearance);
        self.update_board(|b| b.set(part, appearance, color), window, cx);
    }

    pub(super) fn render_board_settings(
        &mut self,
        theme: &Theme,
        t: &'static Strings,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let show_symbols = self.settings.board.show_symbols;
        let mut symbols = segmented(theme);
        for (on, name) in [false, true].into_iter().zip(t.symbol_names) {
            symbols = symbols.child(
                Button::new(("symbols", u32::from(on)))
                    .label(name)
                    .active(show_symbols == on)
                    .choice("symbols", u64::from(on))
                    .grow(true)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.update_board(|b| b.show_symbols = on, window, cx);
                    })),
            );
        }
        settings_sections()
            .child(div().flex().justify_center().child(sample(theme)))
            .child(settings_group(t.symbols, symbols, theme))
            .child(settings_group(
                t.board_colors,
                self.render_board_colors(theme, t, cx),
                theme,
            ))
            .child(settings_group(t.board_font, self.render_fonts(theme, t, cx), theme))
    }

    /// The parts of the board, and a palette for the selected one.
    fn render_board_colors(&self, theme: &Theme, t: &'static Strings, cx: &mut Context<Self>) -> impl IntoElement {
        let mut parts: Vec<(StylePart, SharedString, Hsla)> = BoardPart::ALL
            .into_iter()
            .zip(t.board_part_names)
            .map(|(part, name)| (StylePart::Board(part), name.into(), theme.board_part(part)))
            .collect();
        if let Some(symbols) = theme.symbols {
            let digits = (1..=9u8).zip(symbols);
            parts.extend(digits.map(|(d, color)| (StylePart::Symbol(d), d.to_string().into(), color)));
        }
        let mut chips = div().flex().flex_wrap().gap_1p5();
        for (i, (part, name, color)) in parts.into_iter().enumerate() {
            let selected = self.style_part == part;
            chips = chips.child(
                div()
                    .id(("style-part", i))
                    .flex()
                    .items_center()
                    .gap_2()
                    .h(px(30.))
                    .px_2p5()
                    .rounded_full()
                    .border_1()
                    .border_color(if selected { theme.accent } else { theme.border })
                    .when(selected, |el| el.bg(theme.accent_soft))
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .cursor_pointer()
                    .map(|el| liquid::hover(el, theme.surface_hover, theme))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.style_part = part;
                        cx.notify();
                    }))
                    .child(
                        div()
                            .size(px(14.))
                            .rounded_full()
                            .bg(color)
                            .border_1()
                            .border_color(theme.text_faint),
                    )
                    .child(name),
            );
        }
        let mut colors = div().flex().flex_col().gap_1();
        for (row, shades) in palette().chunks(PALETTE_COLUMNS).enumerate() {
            let mut line = div().flex().gap_1();
            for (i, &hex) in shades.iter().enumerate() {
                line = line.child(
                    div()
                        .id(("board-color", row * PALETTE_COLUMNS + i))
                        .flex_1()
                        .h(px(20.))
                        .rounded_sm()
                        .bg(rgb(hex))
                        .border_1()
                        .border_color(theme.border)
                        .cursor_pointer()
                        .hover(|el| el.border_color(theme.text))
                        .on_click(cx.listener(move |this, _, window, cx| this.pick_board_color(Some(hex), window, cx))),
                );
            }
            colors = colors.child(line);
        }
        let changed = self.settings.board.is_changed(self.style_part, theme.appearance);
        grouped_card(theme)
            .child(div().p_3().child(chips))
            .child(hairline(theme))
            .child(div().p_3().child(colors))
            .child(hairline(theme))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .p_3()
                    .child(
                        div()
                            .flex_1()
                            .text_xs()
                            .text_color(theme.text_muted)
                            .child(t.board_colors_text),
                    )
                    .child(
                        Button::new("restore-color")
                            .label(t.restore_color)
                            .style(ButtonStyle::Subtle)
                            .disabled(!changed)
                            .on_click(cx.listener(|this, _, window, cx| this.pick_board_color(None, window, cx))),
                    ),
            )
    }

    /// The installed fonts, each written in itself.
    fn render_fonts(&mut self, theme: &Theme, t: &'static Strings, cx: &mut Context<Self>) -> impl IntoElement {
        let fonts = self
            .fonts
            .get_or_insert_with(|| {
                let mut names = cx.text_system().all_font_names();
                // The system hides these from its own font lists.
                names.retain(|name| !name.starts_with(['.', '@']));
                names.sort_unstable();
                names.dedup();
                names.into_iter().map(SharedString::from).collect::<Rc<[_]>>()
            })
            .clone();
        let (current, theme, app) = (self.settings.board.font.clone(), theme.clone(), cx.entity());
        let default = t.default_font;
        grouped_card(&theme.clone()).child(
            uniform_list("fonts", fonts.len() + 1, move |range, _, _| {
                let row = |i: usize| {
                    let font = i.checked_sub(1).map(|i| fonts[i].clone());
                    let (selected, app) = (font == current, app.clone());
                    div()
                        .id(("font", i))
                        .flex()
                        .items_center()
                        .gap_3()
                        .h(px(34.))
                        .px_4()
                        .when(selected, |el| el.bg(theme.accent_soft).text_color(theme.accent))
                        .cursor_pointer()
                        .hover(|el| el.bg(theme.surface_hover))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_sm()
                                .child(font.clone().unwrap_or(default.into())),
                        )
                        .child(
                            div()
                                .text_base()
                                .when_some(font.clone(), |el, font| el.font_family(font))
                                .child("123456789"),
                        )
                        .on_click(move |_, window, cx| {
                            let font = font.clone();
                            app.update(cx, |this, cx| this.update_board(|b| b.font = font, window, cx));
                        })
                };
                range.map(row).collect()
            })
            .h(px(204.)),
        )
    }
}

/// One box of a board in the current style.
fn sample(theme: &Theme) -> impl IntoElement {
    // A given, digits of the player, notes; the second row has the selected
    // digit.
    let cells: [(u8, bool); 9] = [
        (5, true),
        (3, false),
        (0, false),
        (6, true),
        (7, false),
        (2, true),
        (0, false),
        (9, true),
        (8, false),
    ];
    let mut board = div()
        .grid()
        .grid_cols(3)
        .gap(px(1.))
        .border(px(3.))
        .border_color(theme.board_lines)
        .bg(theme.board_thin_lines)
        .rounded_lg()
        .when_some(theme.board_font.clone(), |el, font| el.font_family(font));
    for (i, (digit, given)) in cells.into_iter().enumerate() {
        let cell = div()
            .size(px(44.))
            .flex()
            .items_center()
            .justify_center()
            .bg(if i == 4 { theme.cell_same_digit } else { theme.cell });
        board = board.child(if digit == 0 {
            let mut notes = div().grid().grid_cols(3).size_full();
            for d in 1..=9u8 {
                let slot = div().h(px(14.)).flex().items_center().justify_center();
                notes = notes.child(slot.when([1, 4, 8].contains(&d), |el| {
                    match symbol(d, 8., false, theme) {
                        Some(circle) => el.child(circle),
                        None => el
                            .text_size(px(10.))
                            .text_color(theme.candidate_text)
                            .child(d.to_string()),
                    }
                }));
            }
            cell.child(notes)
        } else {
            let color = if given { theme.given_text } else { theme.value_text };
            match symbol(digit, 29., false, theme) {
                Some(circle) => cell.child(circle.when(given, |c| c.border_2().border_color(color))),
                None => cell
                    .text_size(px(25.))
                    .font_weight(if given {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .text_color(color)
                    .child(digit.to_string()),
            }
        });
    }
    board
}
