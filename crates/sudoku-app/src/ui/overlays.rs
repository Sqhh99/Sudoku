//! The game menu, modal dialogs (settings, solved) and toasts.

use crate::actions::SHORTCUT_KEYS;
use crate::assets::Icon;
use crate::game::Validity;
use crate::i18n::{Language, Strings, fill, tr};
use crate::theme::{Appearance, Theme};
use crate::ui::app::{Overlay, SettingsPage, SudokuApp};
use crate::ui::components::{Button, ButtonStyle, Switch, badge, caption, card, icon, kbd, segmented};
use crate::ui::motion;
use gpui::{
    Animation, AnimationExt, AnyElement, Context, FontWeight, IntoElement, MouseButton, ParentElement, Styled, Window,
    div, ease_out_quint, prelude::*, px, relative,
};
use std::time::Duration;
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
        let dialog = card(&theme)
            .id("dialog")
            .w(px(width))
            .p_5()
            .shadow_2xl()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(content);
        Some(
            div()
                .id("overlay")
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .occlude()
                .on_mouse_down(MouseButton::Left, close)
                .child(motion::enter(dialog, ("dialog-enter", overlay as u32), 16., motion::NORMAL))
                .with_animation(("overlay-fade", overlay as u32), Animation::new(motion::FAST), |d, t| {
                    d.bg(gpui::black().opacity(0.35 * t))
                })
                .into_any_element(),
        )
    }

    /// The pause / game menu shown over a blurred board: continue, resume
    /// the previous game or start a new one.
    ///
    /// Everything below the header is one list of identical rows (icon slot,
    /// title, detail, chevron) so the menu reads as a single surface; only
    /// "Continue" uses the accent colour.
    /// `side_panel_width` is the room taken by the side panel on the right,
    /// if it is open.
    pub(crate) fn render_game_menu(&mut self, side_panel_width: Option<f32>, cx: &mut Context<Self>) -> AnyElement {
        let theme = Theme::get(cx).clone();
        let t = tr(cx);
        let card = card(&theme)
            .id("game-menu")
            .w(px(400.))
            .p_4()
            .shadow_2xl()
            .flex()
            .flex_col()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());

        let card = if let Some(d) = self.pending {
            card.items_center()
                .gap_3()
                .py_6()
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
            let mut card = card.child(self.render_menu_header(playable, &theme, t));
            if playable {
                card = card.child(
                    div()
                        .id("menu-continue")
                        .mt_4()
                        .h(px(44.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap_2()
                        .rounded_xl()
                        .bg(theme.accent)
                        .text_color(theme.on_accent)
                        .font_weight(FontWeight::SEMIBOLD)
                        .cursor_pointer()
                        .hover(|s| s.opacity(0.92))
                        .on_click(cx.listener(|this, _, _, cx| this.close_menu(cx)))
                        .child(icon(Icon::Play, px(16.), theme.on_accent))
                        .child(t.resume),
                );
            }

            // New game: one row per difficulty.
            let mut list = div().flex().flex_col().mt_4().child(section_label(t.new_game, &theme));
            for d in Difficulty::ALL {
                let dot = div().size(px(10.)).rounded_full().bg(theme.difficulty(d));
                list = list.child(
                    menu_row(("level", d as u32), &theme, dot, (t.difficulty_name)(d), (t.difficulty_blurb)(d))
                        .on_click(cx.listener(move |this, _, _, cx| this.request_game(d, cx))),
                );
            }

            // Other ways to get a puzzle, in the same row style.
            list = list.child(div().h(px(1.)).my_2().bg(theme.border));
            if let Some(previous) = &self.previous {
                let detail = menu_summary(previous, t);
                list = list.child(
                    menu_row(
                        "menu-previous",
                        &theme,
                        icon(Icon::RotateCcw, px(15.), theme.text_muted),
                        t.resume_previous,
                        &detail,
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.resume_previous(cx))),
                );
            }
            list = list
                .child(
                    menu_row("new-paste", &theme, icon(Icon::ClipboardPaste, px(15.), theme.text_muted), t.paste_puzzle, "")
                        .on_click(cx.listener(|this, _, _, cx| this.paste_puzzle(cx))),
                )
                .child(
                    menu_row("new-own", &theme, icon(Icon::SquarePen, px(15.), theme.text_muted), t.enter_your_own, "")
                        .on_click(cx.listener(|this, _, _, cx| this.start_editor(cx))),
                );
            card.child(list)
        };

        let backdrop = theme.background;
        div()
            .id("game-menu-backdrop")
            .absolute()
            .inset_0()
            .flex()
            .flex_row()
            .occlude()
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.close_menu(cx)))
            // Centre the card over the board, not over board and side panel.
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(motion::enter(card, "game-menu-enter", 16., motion::NORMAL)),
            )
            .children(side_panel_width.map(|w| div().w(px(w)).flex_none()))
            .with_animation("game-menu-fade", Animation::new(motion::FAST), move |d, t| d.bg(backdrop.opacity(0.55 * t)))
            .into_any_element()
    }

    /// Title, time, difficulty and progress of the current game.
    fn render_menu_header(&self, playable: bool, theme: &Theme, t: &'static Strings) -> impl IntoElement {
        let title = div()
            .flex()
            .items_baseline()
            .child(
                div()
                    .flex_1()
                    .text_xl()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(if playable { t.paused } else { t.new_game }),
            )
            .when(playable, |d| {
                d.child(div().text_base().font_family("Menlo").text_color(theme.text_muted).child(self.game.clock.format()))
            });
        if !playable {
            return div().px_2().pt_1().child(title);
        }
        let progress = self.game.progress();
        let level = self.game.difficulty.map(|d| {
            div()
                .flex()
                .items_center()
                .gap_1p5()
                .child(div().size(px(7.)).rounded_full().bg(theme.difficulty(d)))
                .child((t.difficulty_name)(d))
        });
        div()
            .px_2()
            .pt_1()
            .flex()
            .flex_col()
            .gap_2()
            .child(title)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .text_sm()
                    .text_color(theme.text_muted)
                    .children(level)
                    .child(
                        div().flex_1().h(px(3.)).rounded_full().bg(theme.border).child(
                            // Fills up as the menu opens.
                            div().h_full().rounded_full().bg(theme.accent).with_animation(
                                "menu-progress",
                                Animation::new(Duration::from_millis(700)).with_easing(ease_out_quint()),
                                move |d, t| d.w(relative(progress * t)),
                            ),
                        ),
                    )
                    .child(format!("{}%", (progress * 100.0).round())),
            )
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
        // Rises in, stays, and fades out just before it is removed.
        let phases = vec![
            Animation::new(Duration::from_millis(220)).with_easing(ease_out_quint()),
            Animation::new(Duration::from_millis(2140)),
            Animation::new(Duration::from_millis(220)),
        ];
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
                        .child(toast.text.clone())
                        .with_animations(("toast", toast.id as u32), phases, |d, phase, t| {
                            let shown = match phase {
                                0 => t,
                                1 => 1.0,
                                _ => 1.0 - t,
                            };
                            d.opacity(shown).relative().top(px(12. * (1.0 - shown)))
                        }),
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
            div().id("settings-body").max_h(px(560.)).overflow_y_scroll().child(motion::fade_in(
                div().child(body),
                ("settings-page", page as u32),
                motion::FAST,
            )),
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
                    // `min_w_0` lets long descriptions wrap instead of
                    // pushing the switch out of the dialog.
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap_0p5()
                        .child(div().text_sm().font_weight(FontWeight::MEDIUM).child(title))
                        .child(div().text_xs().text_color(theme.text_muted).child(desc)),
                )
                .child(div().flex_none().child(switch))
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
            .child(toggle_row(
                t.minimal_mode,
                t.minimal_mode_desc,
                Switch::new("minimal", self.settings.minimal_mode)
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_minimal_mode(cx))),
            ))
            .child(toggle_row(
                t.animations,
                t.animations_desc,
                Switch::new("animations", self.settings.animations)
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_animations(cx))),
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

/// Small grey heading inside the game menu.
fn section_label(text: &str, theme: &Theme) -> impl IntoElement {
    div().px_2().pb_1().text_xs().font_weight(FontWeight::SEMIBOLD).text_color(theme.text_faint).child(text.to_string())
}

/// One row of the game menu: a leading mark, a title, an optional detail
/// and a chevron. Every option in the menu uses this, so they line up.
fn menu_row(
    id: impl Into<gpui::ElementId>,
    theme: &Theme,
    lead: impl IntoElement,
    title: &str,
    detail: &str,
) -> gpui::Stateful<gpui::Div> {
    let hover = theme.surface_hover;
    div()
        .id(id)
        .h(px(42.))
        .px_2()
        .flex()
        .items_center()
        .gap_3()
        .rounded_lg()
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .child(div().w(px(18.)).flex().justify_center().child(lead))
        .child(div().flex_none().text_sm().font_weight(FontWeight::MEDIUM).text_color(theme.text).child(title.to_string()))
        .child(div().flex_1().min_w_0().truncate().text_right().text_xs().text_color(theme.text_muted).child(detail.to_string()))
        .child(icon(Icon::ChevronRight, px(14.), theme.text_faint))
}

/// "Hard · 37% · 03:53" for a saved game.
fn menu_summary(game: &crate::game::Game, t: &Strings) -> String {
    let mut parts = Vec::new();
    if let Some(d) = game.difficulty {
        parts.push((t.difficulty_name)(d).to_string());
    }
    parts.push(format!("{}%", (game.progress() * 100.0).round()));
    parts.push(game.clock.format());
    parts.join(" · ")
}
