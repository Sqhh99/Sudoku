//! Savepoints: positions of the current game to return to.

use crate::assets::Icon;
use crate::i18n::{Strings, tr};
use crate::theme::Theme;
use crate::ui::app::{MenuPage, SudokuApp};
use crate::ui::components::{Button, ButtonStyle, icon};
use crate::ui::liquid;
use gpui::{Context, FontWeight, div, prelude::*, px};

impl SudokuApp {
    pub(crate) fn create_savepoint(&mut self, cx: &mut Context<Self>) {
        if self.editor.is_some() || self.is_busy() || self.game.is_complete() || !self.game.create_savepoint(false) {
            return;
        }
        self.save_games();
        self.show_toast(tr(cx).toast_savepoint, cx);
    }

    /// Opens the game menu at the list of savepoints.
    pub(crate) fn show_savepoints(&mut self, cx: &mut Context<Self>) {
        self.open_menu(cx);
        if self.can_have_savepoints() {
            self.set_menu_page(MenuPage::Savepoints, cx);
        }
    }

    fn can_have_savepoints(&self) -> bool {
        self.menu_visible() && !self.game.is_complete() && !self.game.grid().givens().is_empty()
    }

    pub(crate) fn restore_savepoint(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.game.restore_savepoint(index) {
            self.edited(cx);
        }
        self.close_menu(cx);
    }

    /// The savepoints, latest first, and a button for another one.
    pub(super) fn render_menu_savepoints(
        &self,
        theme: &Theme,
        t: &'static Strings,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let mut list = div().flex().flex_col();
        for (i, point) in self.game.savepoints().iter().enumerate().rev() {
            let created = i64::try_from(point.created).unwrap_or(0);
            let time = chrono::DateTime::from_timestamp(created, 0).unwrap_or_default();
            let time = time.with_timezone(&chrono::Local).format("%m-%d %H:%M:%S").to_string();
            let name = if point.exercise {
                t.exercise_start.to_string()
            } else {
                time
            };
            list = list.child(
                div()
                    .id(("savepoint", i))
                    .flex()
                    .items_center()
                    .gap_3()
                    .h(px(42.))
                    .px_2()
                    .rounded_lg()
                    .cursor_pointer()
                    .map(|el| liquid::hover(el, theme.surface_hover, theme))
                    .on_click(cx.listener(move |this, _, _, cx| this.restore_savepoint(i, cx)))
                    .child(icon(Icon::Bookmark, px(15.), theme.text_muted))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .child(name),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.text_muted)
                            .child(format!("{} / 81", point.filled())),
                    )
                    .child(
                        Button::new(("delete-savepoint", i))
                            .icon(Icon::X)
                            .tooltip(t.delete)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.game.delete_savepoint(i);
                                cx.notify();
                            })),
                    ),
            );
        }
        let text = |text: &'static str| div().px_2().pb_2().text_xs().text_color(theme.text_muted).child(text);
        div()
            .flex()
            .flex_col()
            .child(self.render_menu_subheader(t.savepoints, t, cx))
            .child(text(t.savepoints_text))
            .child(
                div()
                    .id("savepoint-list")
                    .max_h(px(340.))
                    .overflow_y_scroll()
                    .child(list),
            )
            .child(
                div().pt_3().child(
                    Button::new("create-savepoint")
                        .icon(Icon::Plus)
                        .label(t.create_savepoint)
                        .style(ButtonStyle::Subtle)
                        .full_width()
                        .on_click(cx.listener(|this, _, _, cx| this.create_savepoint(cx))),
                ),
            )
    }
}
