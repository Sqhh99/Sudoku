//! The game menu, modal dialogs (settings, solved) and toasts.

use crate::actions::SHORTCUT_KEYS;
use crate::assets::Icon;
use crate::game::Validity;
use crate::i18n::{Language, Strings, fill, tr};
use crate::theme::{Appearance, Theme};
use crate::ui::app::{Overlay, SettingsPage, SudokuApp};
use crate::ui::components::{Button, ButtonStyle, Switch, badge, caption, card, icon, kbd, segmented};
use gpui::{
    AnyElement, Context, FontWeight, IntoElement, MouseButton, ParentElement, Styled, Window, div, prelude::*, px,
};
use sudoku_solver::Difficulty;

impl SudokuApp {
    pub(crate) fn render_overlay(&mut self, _: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let overlay = self.overlay?;
        let theme = Theme::get(cx).clone();
        let t = tr(cx);
        let content = match overlay {
            Overlay::Settings => self.render_settings(&theme, t, cx).into_any_element(),
            Overlay::Solved => self.render_solved(&theme, t, cx).into_any_element(),
        };
        let width = if overlay == Overlay::Settings { 500. } else { 460. };
        let close = cx.listener(|this, _, _, cx| {
            this.overlay = None;
            cx.notify();
        });
        Some(
            div()
                .id("overlay")
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .bg(gpui::black().opacity(0.35))
                .occlude()
                .on_mouse_down(MouseButton::Left, close)
                .child(
                    card(&theme)
                        .id("dialog")
                        .w(px(width))
                        .p_5()
                        .shadow_2xl()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(content),
                )
                .into_any_element(),
        )
    }

    /// The pause / game menu shown over a blurred board: continue, resume
    /// the previous game or start a new one.
    /// `side_panel_width` is the room taken by the side panel on the right,
    /// if it is open.
    pub(crate) fn render_game_menu(&mut self, side_panel_width: Option<f32>, cx: &mut Context<Self>) -> AnyElement {
        let theme = Theme::get(cx).clone();
        let t = tr(cx);
        let card = card(&theme)
            .id("game-menu")
            .w(px(400.))
            .p_5()
            .shadow_2xl()
            .flex()
            .flex_col()
            .gap_3()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());

        let card = if let Some(d) = self.pending {
            card.items_center()
                .child(icon(Icon::Sparkles, px(28.), theme.accent))
                .child(
                    div()
                        .text_lg()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(fill(t.generating, &[&(t.difficulty_name)(d)])),
                )
                .child(div().text_sm().text_color(theme.text_muted).child(t.generating_detail))
                .child(
                    Button::new("cancel-generate")
                        .label(t.cancel)
                        .style(ButtonStyle::Subtle)
                        .on_click(cx.listener(|this, _, _, cx| this.cancel_pending(cx))),
                )
        } else {
            let playable = self.game.validity() == Validity::Unique && !self.game.is_complete();
            let summary = |game: &crate::game::Game| {
                let mut parts = Vec::new();
                if let Some(d) = game.difficulty {
                    parts.push((t.difficulty_name)(d).to_string());
                }
                parts.push(format!("{}%", (game.progress() * 100.0).round()));
                parts.push(game.clock.format());
                parts.join(" · ")
            };
            let mut card = card.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_xl()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(if playable { t.paused } else { t.new_game }),
                    )
                    .children(
                        playable.then(|| div().text_sm().text_color(theme.text_muted).child(summary(&self.game))),
                    ),
            );
            if playable {
                card = card.child(
                    Button::new("menu-continue")
                        .icon(Icon::Play)
                        .label(t.resume)
                        .style(ButtonStyle::Primary)
                        .full_width()
                        .on_click(cx.listener(|this, _, _, cx| this.close_menu(cx))),
                );
            }
            if let Some(previous) = &self.previous {
                let detail = summary(previous);
                let hover = theme.surface_hover;
                card = card.child(
                    div()
                        .id("menu-previous")
                        .flex()
                        .items_center()
                        .gap_3()
                        .px_3()
                        .py_2()
                        .rounded_lg()
                        .border_1()
                        .border_color(theme.border)
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover))
                        .on_click(cx.listener(|this, _, _, cx| this.resume_previous(cx)))
                        .child(icon(Icon::RotateCcw, px(16.), theme.text_muted))
                        .child(
                            div()
                                .flex_1()
                                .flex()
                                .flex_col()
                                .child(div().text_sm().font_weight(FontWeight::MEDIUM).child(t.resume_previous))
                                .child(div().text_xs().text_color(theme.text_muted).child(detail)),
                        ),
                );
            }
            let mut levels = div().flex().flex_col().gap_0p5();
            for d in Difficulty::ALL {
                let color = theme.difficulty(d);
                let hover = theme.surface_hover;
                levels = levels.child(
                    div()
                        .id(("level", d as u32))
                        .flex()
                        .items_center()
                        .gap_3()
                        .px_3()
                        .py_2()
                        .rounded_lg()
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover))
                        .on_click(cx.listener(move |this, _, _, cx| this.request_game(d, cx)))
                        .child(div().size(px(9.)).rounded_full().bg(color))
                        .child(
                            div()
                                .w(px(84.))
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child((t.difficulty_name)(d)),
                        )
                        .child(div().flex_1().text_xs().text_color(theme.text_muted).child((t.difficulty_blurb)(d))),
                );
            }
            card.child(div().h(px(1.)).bg(theme.border))
                .child(caption(t.new_game, &theme))
                .child(levels)
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            Button::new("new-paste")
                                .icon(Icon::ClipboardPaste)
                                .label(t.paste_puzzle)
                                .style(ButtonStyle::Subtle)
                                .grow(true)
                                .on_click(cx.listener(|this, _, _, cx| this.paste_puzzle(cx))),
                        )
                        .child(
                            Button::new("new-own")
                                .icon(Icon::SquarePen)
                                .label(t.enter_your_own)
                                .style(ButtonStyle::Subtle)
                                .grow(true)
                                .on_click(cx.listener(|this, _, _, cx| this.start_editor(cx))),
                        ),
                )
        };

        div()
            .id("game-menu-backdrop")
            .absolute()
            .inset_0()
            .flex()
            .flex_row()
            .bg(theme.background.opacity(0.55))
            .occlude()
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.close_menu(cx)))
            // Centre the card over the board, not over board and side panel.
            .child(div().flex_1().h_full().flex().items_center().justify_center().child(card))
            .children(side_panel_width.map(|w| div().w(px(w)).flex_none()))
            .into_any_element()
    }

    fn render_solved(&mut self, theme: &Theme, t: &'static Strings, cx: &mut Context<Self>) -> impl IntoElement {
        let difficulty = self.game.difficulty;
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_3()
            .py_2()
            .child(
                div()
                    .size(px(64.))
                    .rounded_full()
                    .bg(theme.warning.opacity(0.16))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon(Icon::Trophy, px(32.), theme.warning)),
            )
            .child(div().text_2xl().font_weight(FontWeight::BOLD).child(t.solved_big))
            .children(difficulty.map(|d| badge((t.difficulty_name)(d), theme.difficulty(d))))
            .child(
                div()
                    .flex()
                    .gap_6()
                    .py_2()
                    .child(metric(theme, t.time, &self.game.clock.format()))
                    .child(metric(theme, t.mistakes, &self.game.mistakes.to_string()))
                    .child(metric(theme, t.hints, &self.game.hints_used.to_string())),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .w_full()
                    .child(
                        Button::new("solved-close")
                            .label(t.close)
                            .style(ButtonStyle::Subtle)
                            .full_width()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.overlay = None;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("solved-new")
                            .icon(Icon::Sparkles)
                            .label(t.new_game)
                            .style(ButtonStyle::Primary)
                            .full_width()
                            .on_click(cx.listener(|this, _, _, cx| this.open_menu(cx))),
                    ),
            )
    }

    pub(crate) fn render_toast(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let toast = self.toast.as_ref()?;
        let theme = Theme::get(cx);
        Some(
            div()
                .absolute()
                .bottom(px(28.))
                .left_0()
                .right_0()
                .flex()
                .justify_center()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_4()
                        .py_2()
                        .rounded_full()
                        .bg(theme.text)
                        .text_color(theme.background)
                        .text_sm()
                        .shadow_lg()
                        .child(icon(Icon::Info, px(15.), theme.background))
                        .child(toast.text.clone()),
                )
                .into_any_element(),
        )
    }
}

fn metric(theme: &Theme, label: &str, value: &str) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .child(div().text_lg().font_weight(FontWeight::SEMIBOLD).child(value.to_string()))
        .child(div().text_xs().text_color(theme.text_muted).child(label.to_string()))
}

impl SudokuApp {
    fn render_settings(&mut self, theme: &Theme, t: &'static Strings, cx: &mut Context<Self>) -> impl IntoElement {
        let page = self.settings_page;
        let page_button = |id: &'static str, p: SettingsPage, label: &'static str, cx: &mut Context<Self>| {
            Button::new(id).label(label).active(page == p).grow(true).on_click(cx.listener(move |this, _, _, cx| {
                this.settings_page = p;
                cx.notify();
            }))
        };
        let header = div()
            .flex()
            .items_center()
            .gap_2()
            .child(icon(Icon::Settings, px(18.), theme.accent))
            .child(div().flex_1().text_lg().font_weight(FontWeight::SEMIBOLD).child(t.settings_title))
            .child(Button::new("close-settings").icon(Icon::X).on_click(cx.listener(|this, _, _, cx| {
                this.overlay = None;
                cx.notify();
            })));
        let pages = segmented(theme)
            .child(page_button("page-general", SettingsPage::General, t.tab_general, cx))
            .child(page_button("page-keys", SettingsPage::Keyboard, t.tab_keyboard, cx));
        let body = match page {
            SettingsPage::General => self.render_general_settings(theme, t, cx).into_any_element(),
            SettingsPage::Keyboard => render_shortcuts(theme, t).into_any_element(),
        };
        div().flex().flex_col().gap_4().child(header).child(pages).child(
            // The shortcut list is long; keep the dialog inside the window.
            div().id("settings-body").max_h(px(560.)).overflow_y_scroll().child(body),
        )
    }

    fn render_general_settings(&mut self, theme: &Theme, t: &'static Strings, cx: &mut Context<Self>) -> impl IntoElement {
        let appearance = self.settings.appearance;
        let appearance_button = |id: &'static str, value: Option<Appearance>, ic: Icon, label: &'static str, cx: &mut Context<Self>| {
            Button::new(id)
                .icon(ic)
                .label(label)
                .active(appearance == value)
                .grow(true)
                .on_click(cx.listener(move |this, _, window, cx| this.set_appearance(value, window, cx)))
        };
        let mut languages = segmented(theme);
        for lang in Language::ALL {
            languages = languages.child(
                Button::new(("lang", lang as u32))
                    .label(lang.native_name())
                    .active(self.settings.language == lang)
                    .grow(true)
                    .on_click(cx.listener(move |this, _, window, cx| this.set_language(lang, window, cx))),
            );
        }
        let toggle_row = |title: &'static str, desc: &'static str, switch: Switch| {
            div()
                .flex()
                .items_center()
                .gap_4()
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap_0p5()
                        .child(div().text_sm().font_weight(FontWeight::MEDIUM).child(title))
                        .child(div().text_xs().text_color(theme.text_muted).child(desc)),
                )
                .child(switch)
        };
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(caption(t.appearance, theme))
            .child(
                segmented(theme)
                    .child(appearance_button("app-system", None, Icon::Monitor, t.appearance_system, cx))
                    .child(appearance_button("app-light", Some(Appearance::Light), Icon::Sun, t.appearance_light, cx))
                    .child(appearance_button("app-dark", Some(Appearance::Dark), Icon::Moon, t.appearance_dark, cx)),
            )
            .child(div().h(px(4.)))
            .child(caption(t.language, theme))
            .child(languages)
            .child(div().h(px(4.)))
            .child(caption(t.gameplay, theme))
            .child(toggle_row(
                t.auto_candidates,
                t.auto_candidates_desc,
                Switch::new("auto-cands", self.settings.auto_candidates)
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_auto_candidates(cx))),
            ))
            .child(toggle_row(
                t.highlight_conflicts,
                t.highlight_conflicts_desc,
                Switch::new("conflicts", self.settings.highlight_conflicts)
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_highlight_conflicts(cx))),
            ))
    }
}

fn render_shortcuts(theme: &Theme, t: &Strings) -> impl IntoElement {
    let mut list = div().flex().flex_col().gap_2();
    for (keys, what) in SHORTCUT_KEYS.iter().zip(t.shortcuts) {
        list = list.child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .text_sm()
                .child(div().flex_1().text_color(theme.text_muted).child(what))
                .child(kbd(*keys, theme)),
        );
    }
    list
}
