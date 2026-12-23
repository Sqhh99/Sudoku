//! The game menu, modal dialogs (settings, solved) and toasts.

use crate::actions::{SHORTCUT_GROUPS, SHORTCUT_KEYS};
use crate::assets::Icon;
use crate::game::Game;
use crate::game::Validity;
use crate::i18n::{Language, Strings, fill, tr};
use crate::settings::DigitFilter;
use crate::theme::{Appearance, ColorTheme, Theme, VisualEffect};
use crate::ui::app::{MenuPage, Overlay, Pending, SettingsPage, SudokuApp};
use crate::ui::components::{
    Button, ButtonStyle, Switch, badge, caption, card, difficulty_label, difficulty_meter, difficulty_tag, icon, kbd,
    segmented,
};
use crate::ui::liquid::{self, Choice};
use crate::ui::motion;
use gpui::{
    Animation, AnimationExt, AnyElement, Bounds, Context, Corners, FontWeight, IntoElement, MouseButton, ParentElement,
    Styled, Window, canvas, div, ease_out_quint, point, prelude::*, px, relative, size,
};
use std::time::Duration;
use sudoku_solver::Difficulty;

impl SudokuApp {
    pub(crate) fn render_overlay(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let overlay = self.overlay?;
        let theme = Theme::get(cx).clone();
        let t = tr(cx);
        let content = match overlay {
            Overlay::Settings => self.render_settings(&theme, t, cx).into_any_element(),
            Overlay::Solved => self.render_solved(&theme, t, cx).into_any_element(),
        };
        let close = cx.listener(|this, _, _, cx| {
            this.overlay = None;
            cx.notify();
        });
        let dialog = card(&theme)
            .shadow_2xl()
            .id("dialog")
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
        let dialog = match overlay {
            // Fixed size, kept inside the window.
            Overlay::Settings => {
                let viewport = window.viewport_size();
                let (width, height) = SETTINGS_SIZE;
                dialog
                    .w(px((f32::from(viewport.width) - 48.).min(width)))
                    .h(px((f32::from(viewport.height) - 80.).min(height)))
                    .overflow_hidden()
            }
            Overlay::Solved => dialog.w(px(460.)).p_5(),
        }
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
                .child(liquid::pour(
                    dialog,
                    ("dialog-enter", overlay as u32),
                    16.,
                    motion::NORMAL,
                    &theme,
                ))
                .with_animation(
                    ("overlay-fade", overlay as u32),
                    Animation::new(motion::FAST),
                    |d, t| d.bg(gpui::black().opacity(0.35 * t)),
                )
                .into_any_element(),
        )
    }

    /// The pause / game menu shown over a blurred board, in two levels: the
    /// main page (game status, continue, and entries for a new game and the
    /// history) and one page per entry, with a back button.
    ///
    /// `side_panel_width` is the room taken by the side panel on the right,
    /// if it is open.
    pub(crate) fn render_game_menu(&mut self, side_panel_width: Option<f32>, cx: &mut Context<Self>) -> AnyElement {
        let theme = Theme::get(cx).clone();
        let t = tr(cx);
        let card = card(&theme)
            .shadow_2xl()
            .id("game-menu")
            .w(px(400.))
            .p_4()
            .flex()
            .flex_col()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());

        let card = if let Some(pending) = self.pending {
            let (title, text) = match pending {
                Pending::Level(d) => (fill(t.generating, &[&(t.difficulty_name)(d)]), t.generating_detail),
                Pending::Booklet => (t.making_booklet.to_string(), t.making_booklet_detail),
                Pending::Exercise => (t.searching_exercise.to_string(), t.searching_exercise_detail),
            };
            card.items_center()
                .gap_3()
                .py_6()
                .child(icon(Icon::Sparkles, px(28.), theme.accent))
                .child(div().text_lg().font_weight(FontWeight::SEMIBOLD).child(title))
                .child(div().text_sm().text_color(theme.text_muted).text_center().child(text))
                .child(
                    Button::new("cancel-generate")
                        .label(t.cancel)
                        .style(ButtonStyle::Subtle)
                        .on_click(cx.listener(|this, _, _, cx| this.cancel_pending(cx))),
                )
        } else {
            let page = self.menu_page;
            let content = match page {
                MenuPage::Main => self.render_menu_main(&theme, t, cx).into_any_element(),
                MenuPage::NewGame => self.render_menu_new_game(&theme, t, cx).into_any_element(),
                MenuPage::History => self.render_menu_history(&theme, t, cx).into_any_element(),
                MenuPage::Share => self.render_menu_share(&theme, t, cx).into_any_element(),
                MenuPage::Training => self.render_menu_training(&theme, t, cx).into_any_element(),
                MenuPage::Print => self.render_menu_print(&theme, t, cx).into_any_element(),
                MenuPage::Savepoints => self.render_menu_savepoints(&theme, t, cx).into_any_element(),
            };
            // Deeper pages come in from the right, the main page from the left.
            let from = if page == MenuPage::Main { -14. } else { 14. };
            let content = div().flex().flex_col().child(content);
            let id = ("menu-page", page as u32);
            if theme.glass.is_some() {
                card.child(content.with_animation(id, Animation::new(motion::SWING), move |d, t| {
                    d.opacity((t * 5.).min(1.))
                        .relative()
                        .left(px(2. * from * (1. - motion::wobble(t, 5.))))
                }))
            } else {
                card.child(content.with_animation(
                    id,
                    Animation::new(motion::FAST).with_easing(motion::ease_out),
                    move |d, t| d.opacity(t).relative().left(px(from * (1. - t))),
                ))
            }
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
                    .child(liquid::pour(card, "game-menu-enter", 16., motion::NORMAL, &theme)),
            )
            .children(side_panel_width.map(|w| div().w(px(w)).flex_none()))
            .with_animation("game-menu-fade", Animation::new(motion::FAST), move |d, t| {
                d.bg(backdrop.opacity(0.55 * t))
            })
            .into_any_element()
    }

    /// Status of the current game, continue / restart / copy, and the two entries.
    fn render_menu_main(&self, theme: &Theme, t: &'static Strings, cx: &mut Context<Self>) -> impl IntoElement {
        let playable = self.game.validity() == Validity::Unique && !self.game.is_complete();
        let has_puzzle = !self.game.grid().givens().is_empty();
        let mut col = div()
            .flex()
            .flex_col()
            .child(self.render_menu_header(playable, theme, t));
        if playable || has_puzzle {
            let secondary = |id: &'static str, ic: Icon, label: &'static str| {
                div()
                    .id(id)
                    .h(px(44.))
                    .px_3()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap_1p5()
                    .rounded_xl()
                    .bg(theme.surface_raised)
                    .border_1()
                    .border_color(theme.border)
                    .text_color(theme.text)
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .cursor_pointer()
                    .map(|el| liquid::hover(el, theme.surface_hover, theme))
                    .child(icon(ic, px(15.), theme.text_muted))
                    .child(div().min_w_0().truncate().child(label))
            };
            let mut actions = div().mt_4().flex().items_center().gap_2();
            if playable {
                actions = actions.child(
                    div()
                        .id("menu-continue")
                        .flex_1()
                        .min_w_0()
                        .h(px(44.))
                        .px_3()
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap_1p5()
                        .rounded_xl()
                        .bg(theme.accent)
                        .text_color(theme.on_accent)
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .cursor_pointer()
                        .map(|el| match theme.glass {
                            Some(_) => liquid::hover(el, theme.accent, theme),
                            None => el.hover(|s| s.opacity(0.92)),
                        })
                        .on_click(cx.listener(|this, _, _, cx| this.close_menu(cx)))
                        .child(icon(Icon::Play, px(16.), theme.on_accent))
                        .child(div().min_w_0().truncate().child(t.resume)),
                );
            }
            actions = actions
                .child(
                    secondary("menu-restart", Icon::RotateCcw, t.restart)
                        .when(!playable, |el| el.flex_1().min_w_0())
                        .when(playable, |el| el.flex_none())
                        .on_click(cx.listener(|this, _, _, cx| this.restart(cx))),
                )
                .child(
                    secondary("menu-copy", Icon::Copy, t.copy_puzzle)
                        .when(!playable, |el| el.flex_1().min_w_0())
                        .when(playable, |el| el.flex_none())
                        .on_click(cx.listener(|this, _, _, cx| this.copy_puzzle(cx))),
                );
            col = col.child(actions);
        }
        let history_count = self.history.len().to_string();
        col.child(
            div()
                .flex()
                .flex_col()
                .mt_3()
                .child(
                    menu_row(
                        "menu-new",
                        theme,
                        icon(Icon::Sparkles, px(15.), theme.accent),
                        t.new_or_import,
                        "",
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.set_menu_page(MenuPage::NewGame, cx))),
                )
                .child(
                    menu_row(
                        "menu-training",
                        theme,
                        icon(Icon::GraduationCap, px(15.), theme.text_muted),
                        t.training,
                        "",
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.set_menu_page(MenuPage::Training, cx))),
                )
                .when(playable, |el| {
                    let count = self.game.savepoints().len().to_string();
                    el.child(
                        menu_row(
                            "menu-savepoints",
                            theme,
                            icon(Icon::Bookmark, px(15.), theme.text_muted),
                            t.savepoints,
                            if self.game.savepoints().is_empty() { "" } else { &count },
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.set_menu_page(MenuPage::Savepoints, cx))),
                    )
                })
                .child(
                    menu_row(
                        "menu-print",
                        theme,
                        icon(Icon::Printer, px(15.), theme.text_muted),
                        t.print,
                        "",
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.set_menu_page(MenuPage::Print, cx))),
                )
                .when(has_puzzle, |el| {
                    el.child(
                        menu_row(
                            "menu-share",
                            theme,
                            icon(Icon::Share, px(15.), theme.text_muted),
                            t.share,
                            "",
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.set_menu_page(MenuPage::Share, cx))),
                    )
                })
                .child(
                    menu_row(
                        "menu-history",
                        theme,
                        icon(Icon::History, px(15.), theme.text_muted),
                        t.history,
                        if self.history.is_empty() { "" } else { &history_count },
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.set_menu_page(MenuPage::History, cx))),
                ),
        )
    }

    /// Title line of a second-level page, with a back button.
    pub(super) fn render_menu_subheader(
        &self,
        title: &'static str,
        t: &'static Strings,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        div()
            .flex()
            .items_center()
            .gap_1()
            .mb_2()
            .child(
                Button::new("menu-back")
                    .icon(Icon::ChevronLeft)
                    .tooltip(t.back)
                    .on_click(cx.listener(|this, _, _, cx| this.set_menu_page(MenuPage::Main, cx))),
            )
            .child(div().text_lg().font_weight(FontWeight::SEMIBOLD).child(title))
    }

    /// Difficulties, then the ways to bring a puzzle in.
    fn render_menu_new_game(&self, theme: &Theme, t: &'static Strings, cx: &mut Context<Self>) -> impl IntoElement {
        let mut list = div()
            .flex()
            .flex_col()
            .child(self.render_menu_subheader(t.new_game, t, cx));
        for d in Difficulty::ALL {
            list = list.child(
                menu_row(
                    ("level", d as u32),
                    theme,
                    difficulty_meter(d, theme),
                    (t.difficulty_name)(d),
                    (t.difficulty_blurb)(d),
                )
                .on_click(cx.listener(move |this, _, _, cx| this.request_game(d, cx))),
            );
        }
        list.child(div().h(px(1.)).my_2().bg(theme.border))
            .child(section_label(t.import_section, theme))
            .child(
                menu_row(
                    "new-paste",
                    theme,
                    icon(Icon::ClipboardPaste, px(15.), theme.text_muted),
                    t.paste_puzzle,
                    "",
                )
                .on_click(cx.listener(|this, _, _, cx| this.paste_puzzle(cx))),
            )
            .child(
                menu_row(
                    "new-open",
                    theme,
                    icon(Icon::FolderOpen, px(15.), theme.text_muted),
                    t.open_file,
                    "",
                )
                .on_click(cx.listener(|this, _, _, cx| this.open_file(cx))),
            )
            .child(
                menu_row(
                    "new-own",
                    theme,
                    icon(Icon::SquarePen, px(15.), theme.text_muted),
                    t.enter_your_own,
                    "",
                )
                .on_click(cx.listener(|this, _, _, cx| this.start_editor(cx))),
            )
    }

    /// Past games as compact cards, most recent first.
    fn render_menu_history(&self, theme: &Theme, t: &'static Strings, cx: &mut Context<Self>) -> impl IntoElement {
        let header = self.render_menu_subheader(t.history, t, cx);
        if self.history.is_empty() {
            return div().flex().flex_col().child(header).child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_2()
                    .py_8()
                    .child(icon(Icon::History, px(24.), theme.text_faint))
                    .child(div().text_sm().text_color(theme.text_muted).child(t.history_empty)),
            );
        }
        let today = chrono::Local::now().date_naive();
        let mut list = div().flex().flex_col().gap_2();
        for game in &self.history {
            list = list.child(history_card(game, today, theme, t, cx));
        }
        div()
            .flex()
            .flex_col()
            .child(header)
            .child(div().id("history-list").max_h(px(440.)).overflow_y_scroll().child(list))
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
                    .child(if playable { t.paused } else { t.app_name }),
            )
            .when(playable, |d| {
                d.child(
                    div()
                        .text_base()
                        .font_family("Menlo")
                        .text_color(theme.text_muted)
                        .child(self.game.clock.format()),
                )
            });
        if !playable {
            return div().px_2().pt_1().child(title);
        }
        let progress = self.game.progress();
        let level = self
            .game
            .difficulty
            .map(|d| difficulty_label(d, (t.difficulty_name)(d), theme));
        div().px_2().pt_1().flex().flex_col().gap_2().child(title).child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .text_sm()
                .text_color(theme.text_muted)
                .children(level)
                .child(div().flex_1().h(px(3.)).rounded_full().bg(theme.border).child(
                    // Fills up as the menu opens.
                    div().h_full().rounded_full().bg(theme.accent).with_animation(
                        "menu-progress",
                        Animation::new(Duration::from_millis(700)).with_easing(ease_out_quint()),
                        move |d, t| d.w(relative(progress * t)),
                    ),
                ))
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
                            .on_click(cx.listener(|this, _, _, cx| this.open_new_game_menu(cx))),
                    ),
            )
    }

    pub(crate) fn render_toast(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let toast = self.toast.as_ref()?;
        let theme = Theme::get(cx);
        let liquid = theme.glass.is_some();
        // Rises in, stays, and fades out just before it is removed.
        let rise = if liquid {
            Animation::new(motion::SWING)
        } else {
            Animation::new(Duration::from_millis(220)).with_easing(ease_out_quint())
        };
        let stay = Animation::new(Duration::from_millis(2360) - rise.duration);
        let phases = vec![rise, stay, Animation::new(Duration::from_millis(220))];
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
                        .with_animations(("toast", toast.id as u32), phases, move |d, phase, t| {
                            let shown = match phase {
                                0 if liquid => motion::wobble(t, 5.),
                                0 => t,
                                1 => 1.0,
                                _ => 1.0 - t,
                            };
                            let rise = if liquid { 30. } else { 12. };
                            d.opacity(shown.min(1.)).relative().top(px(rise * (1.0 - shown)))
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
        .child(
            div()
                .text_lg()
                .font_weight(FontWeight::SEMIBOLD)
                .child(value.to_string()),
        )
        .child(div().text_xs().text_color(theme.text_muted).child(label.to_string()))
}

/// The settings dialog at its largest; it shrinks with small windows.
const SETTINGS_SIZE: (f32, f32) = (700., 540.);
/// Width of the settings navigation rail.
const SETTINGS_NAV_WIDTH: f32 = 184.;

impl SudokuApp {
    /// The settings dialog: a navigation rail on the left and the selected
    /// section on the right, under a fixed header. The dialog has a fixed
    /// size, so switching sections never makes it jump; long sections
    /// scroll inside it.
    fn render_settings(&mut self, theme: &Theme, t: &'static Strings, cx: &mut Context<Self>) -> impl IntoElement {
        let page = self.settings_page;
        let mut sections = div().flex().flex_col().gap_0p5();
        for p in SettingsPage::ALL {
            let (ic, label) = settings_page_text(p, t);
            sections = sections.child(settings_nav_item(p, ic, label, p == page, theme).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.settings_page = p;
                    cx.notify();
                },
            )));
        }
        let nav = div()
            .w(px(SETTINGS_NAV_WIDTH))
            .flex_none()
            .h_full()
            .flex()
            .flex_col()
            .p_3()
            // Follow the dialog's corners: its clip is rectangular.
            .rounded_l(theme.card_radius())
            .bg(theme.surface_raised)
            .border_r_1()
            .border_color(theme.border)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_1()
                    .pt_1()
                    .pb_4()
                    .child(
                        div()
                            .size(px(28.))
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_lg()
                            .bg(theme.accent_soft)
                            .child(icon(Icon::Settings, px(16.), theme.accent)),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_base()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(t.settings_title),
                    ),
            )
            .child(sections)
            .child(div().flex_1())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .text_xs()
                    .text_color(theme.text_faint)
                    .child(div().flex_1().min_w_0().truncate().child(t.settings_open_hint))
                    .child(kbd("⌘,", theme)),
            );

        let (_, title) = settings_page_text(page, t);
        let header = div()
            .flex_none()
            .flex()
            .items_center()
            .gap_3()
            .px_6()
            .py_4()
            .border_b_1()
            .border_color(theme.border)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_lg()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title),
            )
            .child(
                Button::new("close-settings")
                    .icon(Icon::X)
                    .tooltip(t.close)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.overlay = None;
                        cx.notify();
                    })),
            );
        let body = match page {
            SettingsPage::Appearance => self.render_appearance_settings(theme, t, cx).into_any_element(),
            SettingsPage::Gameplay => self.render_gameplay_settings(theme, t, cx).into_any_element(),
            SettingsPage::Board => self.render_board_settings(theme, t, cx).into_any_element(),
            SettingsPage::Puzzles => self.render_puzzle_settings(theme, t, cx).into_any_element(),
            SettingsPage::Solver => self.render_solver_settings(theme, t, cx).into_any_element(),
            SettingsPage::Shortcuts => render_shortcuts(theme, t).into_any_element(),
            SettingsPage::General => self.render_general_settings(theme, t, cx).into_any_element(),
        };
        let content = div().flex_1().min_w_0().h_full().flex().flex_col().child(header).child(
            div()
                .id(("settings-body", page as u32))
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .px_6()
                .py_5()
                .child(motion::fade_in(
                    div().child(body),
                    ("settings-page", page as u32),
                    motion::FAST,
                )),
        );
        div().size_full().flex().flex_row().child(nav).child(content)
    }

    fn render_appearance_settings(
        &mut self,
        theme: &Theme,
        t: &'static Strings,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let appearance = self.settings.appearance;
        let appearance_button =
            |id: &'static str, value: Option<Appearance>, ic: Icon, label: &'static str, cx: &mut Context<Self>| {
                Button::new(id)
                    .icon(ic)
                    .label(label)
                    .active(appearance == value)
                    .choice("appearance", value.map_or(0, |v| v as u64 + 1))
                    .grow(true)
                    .on_click(cx.listener(move |this, _, window, cx| this.set_appearance(value, window, cx)))
            };
        let themes = segmented(theme)
            .child(appearance_button(
                "app-system",
                None,
                Icon::Monitor,
                t.appearance_system,
                cx,
            ))
            .child(appearance_button(
                "app-light",
                Some(Appearance::Light),
                Icon::Sun,
                t.appearance_light,
                cx,
            ))
            .child(appearance_button(
                "app-dark",
                Some(Appearance::Dark),
                Icon::Moon,
                t.appearance_dark,
                cx,
            ));
        let mut colors = div().grid().grid_cols(4).gap_2();
        for (color, name) in ColorTheme::ALL.into_iter().zip(t.color_theme_names) {
            let selected = self.settings.color_theme == color;
            colors = colors.child(
                color_theme_tile(color, name, selected, theme)
                    .on_click(cx.listener(move |this, _, window, cx| this.set_color_theme(color, window, cx))),
            );
        }
        let mut effects = segmented(theme);
        for (effect, name) in VisualEffect::ALL.into_iter().zip(t.visual_effect_names) {
            effects = effects.child(
                Button::new(("effect", effect as u32))
                    .label(name)
                    .active(self.settings.visual_effect == effect)
                    .choice("effect", effect as u64)
                    .grow(true)
                    .on_click(cx.listener(move |this, _, window, cx| this.set_visual_effect(effect, window, cx))),
            );
        }
        let display = grouped_card(theme)
            .child(toggle_row(
                t.minimal_mode,
                t.minimal_mode_desc,
                Switch::new("minimal", self.settings.minimal_mode)
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_minimal_mode(cx))),
                theme,
            ))
            .child(hairline(theme))
            .child(toggle_row(
                t.animations,
                t.animations_desc,
                Switch::new("animations", self.settings.animations)
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_animations(cx))),
                theme,
            ));
        settings_sections()
            .child(settings_group(t.theme, themes, theme))
            .child(settings_group(t.color_theme, colors, theme))
            .child(settings_group(t.visual_effect, effects, theme))
            .child(settings_group(t.display, display, theme))
    }

    fn render_gameplay_settings(
        &mut self,
        theme: &Theme,
        t: &'static Strings,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let aids = grouped_card(theme)
            .child(toggle_row(
                t.auto_candidates,
                t.auto_candidates_desc,
                Switch::new("auto-cands", self.settings.auto_candidates)
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_auto_candidates(cx))),
                theme,
            ))
            .child(hairline(theme))
            .child(toggle_row(
                t.highlight_conflicts,
                t.highlight_conflicts_desc,
                Switch::new("conflicts", self.settings.highlight_conflicts)
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_highlight_conflicts(cx))),
                theme,
            ))
            .child(hairline(theme))
            .child(toggle_row(
                t.remaining_difficulty,
                t.remaining_difficulty_desc,
                Switch::new("remaining", self.settings.remaining_difficulty)
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_remaining_difficulty(cx))),
                theme,
            ));
        let mut filters = segmented(theme);
        for (filter, name) in DigitFilter::ALL.into_iter().zip(t.digit_filter_names) {
            filters = filters.child(
                Button::new(("digit-filter", filter as u32))
                    .label(name)
                    .active(self.settings.digit_filter == filter)
                    .choice("digit-filter", filter as u64)
                    .grow(true)
                    .on_click(cx.listener(move |this, _, _, cx| this.set_digit_filter(filter, cx))),
            );
        }
        settings_sections()
            .child(settings_group(t.board_aids, aids, theme))
            .child(settings_group(t.digit_filter, filters, theme))
    }

    fn render_general_settings(
        &mut self,
        theme: &Theme,
        t: &'static Strings,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let mut languages = segmented(theme);
        for lang in Language::ALL {
            languages = languages.child(
                Button::new(("lang", lang as u32))
                    .label(lang.native_name())
                    .active(self.settings.language == lang)
                    .choice("language", lang as u64)
                    .grow(true)
                    .on_click(cx.listener(move |this, _, window, cx| this.set_language(lang, window, cx))),
            );
        }
        let reset = grouped_card(theme).child(
            settings_row(t.reset_defaults, t.reset_defaults_desc, theme).child(
                div().flex_none().child(
                    Button::new("reset-settings")
                        .icon(Icon::RotateCcw)
                        .label(t.reset)
                        .style(ButtonStyle::Subtle)
                        .on_click(cx.listener(|this, _, window, cx| this.reset_settings(window, cx))),
                ),
            ),
        );
        let file = grouped_card(theme).child(
            settings_row(t.settings_file, t.settings_file_desc, theme).child(
                div()
                    .flex_none()
                    .flex()
                    .gap_2()
                    .child(
                        Button::new("import-settings")
                            .label(t.load_file)
                            .style(ButtonStyle::Subtle)
                            .on_click(cx.listener(|this, _, window, cx| this.import_settings(window, cx))),
                    )
                    .child(
                        Button::new("export-settings")
                            .label(t.save_file)
                            .style(ButtonStyle::Subtle)
                            .on_click(cx.listener(|this, _, window, cx| this.export_settings(window, cx))),
                    ),
            ),
        );
        settings_sections()
            .child(settings_group(t.language, languages, theme))
            .child(file)
            .child(reset)
    }
}

/// Icon and navigation label / page title of a settings section.
fn settings_page_text(page: SettingsPage, t: &'static Strings) -> (Icon, &'static str) {
    match page {
        SettingsPage::Appearance => (Icon::Palette, t.appearance),
        SettingsPage::Gameplay => (Icon::Grid, t.gameplay),
        SettingsPage::Board => (Icon::Brush, t.section_board),
        SettingsPage::Puzzles => (Icon::Sparkles, t.section_puzzles),
        SettingsPage::Solver => (Icon::Brain, t.section_solver),
        SettingsPage::Shortcuts => (Icon::Keyboard, t.section_shortcuts),
        SettingsPage::General => (Icon::SlidersHorizontal, t.section_general),
    }
}

/// One entry of the settings navigation rail.
fn settings_nav_item(
    page: SettingsPage,
    ic: Icon,
    label: &'static str,
    active: bool,
    theme: &Theme,
) -> gpui::Stateful<gpui::Div> {
    let item = div()
        .id(("settings-nav", page as u32))
        .h(px(34.))
        .px_2()
        .flex()
        .items_center()
        .gap_2p5()
        .rounded_lg()
        .text_sm()
        .cursor_pointer();
    let (icon_color, text_color) = if active {
        (theme.accent, theme.text)
    } else {
        (theme.text_faint, theme.text_muted)
    };
    let item = if active {
        let choice = Choice {
            group: "settings-nav",
            key: page as u64,
        };
        liquid::marker(item.font_weight(FontWeight::SEMIBOLD), choice, theme)
    } else {
        liquid::hover(item.font_weight(FontWeight::MEDIUM), theme.surface_hover, theme)
    };
    item.child(icon(ic, px(16.), icon_color))
        .child(div().flex_1().min_w_0().truncate().text_color(text_color).child(label))
}

/// A choice of colour theme: a few cells of the board in its colours (for the
/// current light or dark appearance) over its name.
fn color_theme_tile(color: ColorTheme, name: &'static str, selected: bool, theme: &Theme) -> gpui::Stateful<gpui::Div> {
    let look = Theme::new(color, theme.appearance, VisualEffect::Solid);
    let cell = |bg, digit: &'static str, fg| {
        div()
            .size(px(20.))
            .flex()
            .items_center()
            .justify_center()
            .bg(bg)
            .text_color(fg)
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .child(digit)
    };
    let preview = div()
        .h(px(44.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_lg()
        .bg(look.background)
        .child(
            div()
                .flex()
                .gap(px(1.))
                .p(px(1.))
                .bg(look.board_lines)
                .child(cell(look.cell, "5", look.given_text))
                .child(cell(look.cell_same_digit, "3", look.value_text))
                .child(cell(look.accent, "8", look.on_accent)),
        );
    div()
        .id(("color-theme", color as u32))
        .min_w_0()
        .flex()
        .flex_col()
        .gap_1()
        .p_1()
        .rounded_xl()
        .border_2()
        .border_color(if selected { theme.accent } else { theme.border })
        .cursor_pointer()
        .when(!selected, |el| liquid::hover(el, theme.surface_hover, theme))
        .child(preview)
        .child(
            div()
                .truncate()
                .text_center()
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(if selected { theme.accent } else { theme.text_muted })
                .child(name),
        )
}

/// The column of groups that makes up a settings section.
pub(super) fn settings_sections() -> gpui::Div {
    div().flex().flex_col().gap_6()
}

/// A caption over a group of settings.
pub(super) fn settings_group(title: &'static str, content: impl IntoElement, theme: &Theme) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(caption(title, theme))
        .child(content)
}

/// A bordered card for rows of settings; separate rows with [`hairline`].
pub(super) fn grouped_card(theme: &Theme) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .rounded_xl()
        .border_1()
        .border_color(theme.border)
        .bg(theme.surface)
}

pub(super) fn hairline(theme: &Theme) -> impl IntoElement {
    div().h(px(1.)).bg(theme.border)
}

/// A row of a [`grouped_card`]: a title over a description; add the control
/// as the last child.
pub(super) fn settings_row(title: &'static str, desc: &'static str, theme: &Theme) -> gpui::Div {
    div().flex().items_center().gap_4().px_4().py_3().child(
        // `min_w_0` lets long descriptions wrap instead of pushing the
        // control out of the dialog.
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_0p5()
            .child(div().text_sm().font_weight(FontWeight::MEDIUM).child(title))
            .child(div().text_xs().text_color(theme.text_muted).child(desc)),
    )
}

pub(super) fn toggle_row(title: &'static str, desc: &'static str, switch: Switch, theme: &Theme) -> gpui::Div {
    settings_row(title, desc, theme).child(div().flex_none().child(switch))
}

/// The keyboard shortcuts in [`SHORTCUT_GROUPS`], one card per group.
fn render_shortcuts(theme: &Theme, t: &Strings) -> impl IntoElement {
    let mut sections = settings_sections();
    for (group, title) in SHORTCUT_GROUPS.iter().zip(t.shortcut_groups) {
        let mut card = grouped_card(theme);
        for (i, &index) in group.iter().enumerate() {
            if i > 0 {
                card = card.child(hairline(theme));
            }
            card = card.child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .px_4()
                    .py_2()
                    .text_sm()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_color(theme.text)
                            .child(t.shortcuts[index]),
                    )
                    .child(div().flex_none().child(kbd(SHORTCUT_KEYS[index], theme))),
            );
        }
        sections = sections.child(settings_group(title, card, theme));
    }
    sections
}

/// Small grey heading inside the game menu.
pub(super) fn section_label(text: &str, theme: &Theme) -> impl IntoElement {
    div()
        .px_2()
        .pb_1()
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme.text_faint)
        .child(text.to_string())
}

/// One row of the game menu: a leading mark, a title, an optional detail
/// and a chevron. Every option in the menu uses this, so they line up.
pub(super) fn menu_row(
    id: impl Into<gpui::ElementId>,
    theme: &Theme,
    lead: impl IntoElement,
    title: &str,
    detail: &str,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .h(px(42.))
        .px_2()
        .flex()
        .items_center()
        .gap_3()
        .rounded_lg()
        .cursor_pointer()
        .map(|el| liquid::hover(el, theme.surface_hover, theme))
        .child(div().w(px(22.)).flex().justify_center().child(lead))
        .child(
            div()
                .flex_none()
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.text)
                .child(title.to_string()),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_right()
                .text_xs()
                .text_color(theme.text_muted)
                .child(detail.to_string()),
        )
        .child(icon(Icon::ChevronRight, px(14.), theme.text_faint))
}

/// One game of the history: a thumbnail of the board, its status and
/// difficulty, progress, time and when it was last played. Unfinished games
/// can be continued from here.
fn history_card(
    game: &Game,
    today: chrono::NaiveDate,
    theme: &Theme,
    t: &'static Strings,
    cx: &mut Context<SudokuApp>,
) -> gpui::Stateful<gpui::Div> {
    let solved = game.is_complete();
    let progress = game.progress();
    let (status, status_color) = if solved {
        (t.status_solved, theme.success())
    } else {
        (t.status_in_progress, theme.accent)
    };
    let when = relative_day(game.last_played, today, t);
    let id = game.id;
    let row = div()
        .id(("history", id))
        .flex()
        .items_center()
        .gap_3()
        .p_2()
        .rounded_xl()
        .border_1()
        .border_color(theme.border)
        .child(thumbnail(game, theme))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1p5()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme.text_muted)
                        .child(div().size(px(6.)).rounded_full().bg(status_color))
                        .child(div().flex_1().child(status))
                        .children(
                            game.difficulty
                                .map(|d| difficulty_tag(d, (t.difficulty_name)(d), theme)),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .flex_none()
                                .text_lg()
                                .font_weight(FontWeight::BOLD)
                                .child(format!("{}%", (progress * 100.0).round())),
                        )
                        .child(
                            div()
                                .flex_none()
                                .text_xs()
                                .text_color(theme.text_muted)
                                .child(t.progress),
                        )
                        .child(
                            div()
                                .flex_1()
                                .ml_1()
                                .h(px(4.))
                                .rounded_full()
                                .bg(theme.border)
                                .child(div().h_full().rounded_full().bg(status_color).w(relative(progress))),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .text_xs()
                        .text_color(theme.text_muted)
                        .child(icon(Icon::Timer, px(12.), theme.text_muted))
                        .child(format!("{} · {}", game.clock.format(), when)),
                ),
        );
    if solved {
        return row.child(
            div()
                .size(px(32.))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .child(icon(Icon::CircleCheck, px(18.), status_color)),
        );
    }
    liquid::hover(row.cursor_pointer(), theme.surface_hover, theme)
        .on_click(cx.listener(move |this, _, _, cx| this.resume_history(id, cx)))
        .child(
            div()
                .size(px(32.))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded_lg()
                .bg(theme.accent_soft)
                .child(icon(Icon::Play, px(14.), theme.accent)),
        )
}

/// A small picture of the board: a dot for every filled cell, darker for
/// givens.
fn thumbnail(game: &Game, theme: &Theme) -> impl IntoElement {
    const SIZE: f32 = 64.;
    let values = *game.grid().values();
    let givens = game.grid().givens();
    let (given, entered) = (theme.given_text.opacity(0.8), theme.accent.opacity(0.75));
    let (thin, thick) = (theme.border.opacity(0.7), theme.text_faint.opacity(0.7));
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let origin = bounds.origin;
            let step = SIZE / 9.;
            for i in 1..9 {
                let color = if i % 3 == 0 { thick } else { thin };
                let at = px(i as f32 * step);
                window.paint_quad(gpui::fill(
                    Bounds::new(point(origin.x + at, origin.y), size(px(1.), px(SIZE))),
                    color,
                ));
                window.paint_quad(gpui::fill(
                    Bounds::new(point(origin.x, origin.y + at), size(px(SIZE), px(1.))),
                    color,
                ));
            }
            let dot = step * 0.56;
            for (cell, &v) in values.iter().enumerate() {
                if v == 0 {
                    continue;
                }
                let (r, c) = ((cell / 9) as f32, (cell % 9) as f32);
                let at = point(
                    origin.x + px(c * step + (step - dot) / 2. + 0.5),
                    origin.y + px(r * step + (step - dot) / 2. + 0.5),
                );
                let color = if givens.contains(cell as u8) { given } else { entered };
                window.paint_quad(
                    gpui::fill(Bounds::new(at, size(px(dot), px(dot))), color).corner_radii(Corners::all(px(dot / 2.))),
                );
            }
        },
    )
    .flex_none()
    .size(px(SIZE))
    .rounded_lg()
    .bg(theme.surface_raised)
}

/// "Today", "Yesterday", "3 days ago" or a date.
fn relative_day(timestamp: u64, today: chrono::NaiveDate, t: &Strings) -> String {
    let Some(day) =
        chrono::DateTime::from_timestamp(timestamp as i64, 0).map(|d| d.with_timezone(&chrono::Local).date_naive())
    else {
        return String::new();
    };
    match (today - day).num_days() {
        ..=0 => t.today.to_string(),
        1 => t.yesterday.to_string(),
        n @ 2..=6 => fill(t.days_ago, &[&n]),
        _ => day.format("%Y-%m-%d").to_string(),
    }
}
