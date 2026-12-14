//! Side panel: hints, the list of available steps, the solution path and
//! puzzle statistics.

use crate::assets::Icon;
use crate::game::Validity;
use crate::i18n::{Strings, fill, tr};
use crate::theme::Theme;
use crate::ui::app::{Computed, Panel, PreviewSource, SudokuApp};
use crate::ui::board::Reveal;
use crate::ui::components::{Button, ButtonStyle, badge, caption, card, icon, kbd};
use crate::ui::motion;
use gpui::{AnyElement, Context, FontWeight, Hsla, IntoElement, ParentElement, Styled, Window, div, prelude::*, px};
use sudoku_solver::{Category, Difficulty, Role, Step, Technique};

impl SudokuApp {
    pub(crate) fn render_panel(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::get(cx).clone();
        let t = tr(cx);
        let tab = |id: &'static str, panel: Panel, ic: Icon, label: &'static str, cx: &mut Context<Self>| {
            Button::new(id)
                .icon(ic)
                .label(label)
                .active(self.panel == panel)
                .on_click(cx.listener(move |this, _, _, cx| this.set_panel(panel, cx)))
        };
        let tabs = div()
            .flex()
            .gap_0p5()
            .p_1()
            .m_2()
            .rounded_lg()
            .bg(theme.surface_raised)
            .child(tab("tab-hint", Panel::Hint, Icon::Lightbulb, t.tab_hint, cx))
            .child(tab("tab-steps", Panel::Steps, Icon::SearchCheck, t.tab_steps, cx))
            .child(tab("tab-path", Panel::Path, Icon::Route, t.tab_path, cx))
            .child(tab("tab-stats", Panel::Stats, Icon::Gauge, t.tab_stats, cx));

        let content: AnyElement = match self.panel {
            Panel::Hint => self.render_hint_tab(&theme, t, cx).into_any_element(),
            Panel::Steps => self.render_steps_tab(&theme, t, cx).into_any_element(),
            Panel::Path => self.render_path_tab(&theme, t, cx).into_any_element(),
            Panel::Stats => self.render_stats_tab(&theme, t).into_any_element(),
        };

        card(&theme)
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .shadow_sm()
            .child(tabs)
            .child(div().h(px(1.)).bg(theme.border))
            .child(
                div()
                    .id("panel-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p_4()
                    .child(motion::enter(
                        div().child(content),
                        ("panel-tab", self.panel as u32),
                        6.,
                        motion::FAST,
                    )),
            )
    }

    fn render_hint_tab(&mut self, theme: &Theme, t: &'static Strings, cx: &mut Context<Self>) -> impl IntoElement {
        let mut col = div().flex().flex_col().gap_4();
        if self.editor.is_some() {
            return col.child(empty_state(theme, Icon::SquarePen, t.editor_title, t.editor_text));
        }
        if self.hint_task.is_some() {
            col = col.child(empty_state(theme, Icon::Brain, t.thinking, t.thinking_text));
        } else if let Some(hint) = &self.hint {
            col = col.child(self.render_hint_card(&hint.step, hint.reveal, theme, t, cx));
        } else if self.game.is_complete() {
            col = col.child(empty_state(theme, Icon::Trophy, t.solved_title, t.solved_text));
        } else {
            col = col
                .child(empty_state(theme, Icon::Lightbulb, t.stuck_title, t.stuck_text))
                .child(
                    Button::new("get-hint")
                        .icon(Icon::Lightbulb)
                        .label(t.get_hint)
                        .style(ButtonStyle::Primary)
                        .full_width()
                        .on_click(cx.listener(|this, _, _, cx| this.hint(cx))),
                );
        }

        let action = |id: &'static str, ic: Icon, label: &'static str| {
            Button::new(id)
                .icon(ic)
                .label(label)
                .style(ButtonStyle::Subtle)
                .full_width()
        };
        col.child(div().h(px(1.)).bg(theme.border))
            .child(caption(t.game_caption, theme))
            .child(
                div()
                    .grid()
                    .grid_cols(2)
                    .gap_2()
                    .child(
                        action("act-singles", Icon::ListChecks, t.set_all_singles)
                            .on_click(cx.listener(|this, _, _, cx| this.set_all_singles(cx))),
                    )
                    .child(
                        action("act-solve-next", Icon::FastForward, t.solve_to_next)
                            .on_click(cx.listener(|this, _, _, cx| this.solve_to_next_technique(cx))),
                    )
                    .child(
                        action("act-restart", Icon::RotateCcw, t.restart)
                            .on_click(cx.listener(|this, _, _, cx| this.restart(cx))),
                    )
                    .child(
                        action("act-cands", Icon::Highlighter, t.fill_candidates)
                            .on_click(cx.listener(|this, _, _, cx| this.fill_notes(cx))),
                    )
                    .child(
                        action("act-copy", Icon::Copy, t.copy_puzzle)
                            .on_click(cx.listener(|this, _, _, cx| this.copy_puzzle(cx))),
                    )
                    .child(
                        action("act-paste", Icon::ClipboardPaste, t.paste_puzzle)
                            .on_click(cx.listener(|this, _, _, cx| this.paste_puzzle(cx))),
                    )
                    .child(
                        action("act-solve", Icon::WandSparkles, t.reveal_solution)
                            .disabled(self.game.solution().is_none())
                            .on_click(cx.listener(|this, _, _, cx| this.reveal_solution(cx))),
                    )
                    .child(
                        action("act-own", Icon::SquarePen, t.enter_puzzle)
                            .on_click(cx.listener(|this, _, _, cx| this.start_editor(cx))),
                    ),
            )
    }

    fn render_hint_card(
        &self,
        step: &Step,
        reveal: Reveal,
        theme: &Theme,
        t: &'static Strings,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let tech = step.technique;
        let mut body = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(caption(t.next_step, theme))
            .child(
                div()
                    .text_xl()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child((t.technique)(tech)),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(badge(
                        (t.difficulty_name)(tech.difficulty()),
                        theme.difficulty(tech.difficulty()),
                    ))
                    .child(badge((t.category)(tech.category()), theme.text_muted)),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(theme.text_muted)
                    .child((t.technique_summary)(tech)),
            );

        match reveal {
            Reveal::Area => {
                body = body.child(
                    Button::new("reveal")
                        .icon(Icon::Eye)
                        .label(t.show_pattern)
                        .style(ButtonStyle::Subtle)
                        .full_width()
                        .on_click(cx.listener(|this, _, _, cx| this.hint(cx))),
                );
            }
            Reveal::Full => {
                body = body
                    .child(step_detail(step, theme))
                    .child(legend(step, theme, t))
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(
                                Button::new("dismiss-hint")
                                    .label(t.dismiss)
                                    .style(ButtonStyle::Subtle)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.hint = None;
                                        cx.notify();
                                    })),
                            )
                            .child(div().flex_1())
                            .child(
                                Button::new("apply-hint")
                                    .icon(Icon::Check)
                                    .label(t.apply)
                                    .style(ButtonStyle::Primary)
                                    .tooltip(t.apply_tip)
                                    .on_click(cx.listener(|this, _, _, cx| this.apply_hint(cx))),
                            ),
                    );
            }
        }
        body
    }

    fn render_steps_tab(&mut self, theme: &Theme, t: &'static Strings, cx: &mut Context<Self>) -> impl IntoElement {
        let mut col = div().flex().flex_col().gap_1();
        let Some(steps) = self.all_steps.value(self.revision) else {
            return col.child(loading_or_idle(theme, t, &self.all_steps, t.finding_steps));
        };
        if steps.is_empty() {
            return col.child(empty_state(
                theme,
                Icon::CircleCheck,
                t.nothing_to_do,
                t.no_step_available,
            ));
        }
        col = col.child(
            div()
                .pb_2()
                .text_sm()
                .text_color(theme.text_muted)
                .child(fill(t.steps_available, &[&steps.len()])),
        );
        let selected = self
            .preview
            .as_ref()
            .filter(|p| p.source == PreviewSource::Available)
            .map(|p| p.step.to_string());
        let mut current: Option<Technique> = None;
        for (i, step) in steps.iter().enumerate() {
            if current != Some(step.technique) {
                current = Some(step.technique);
                let count = steps.iter().filter(|s| s.technique == step.technique).count();
                col = col.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .pt_2()
                        .child(
                            div()
                                .size(px(8.))
                                .rounded_full()
                                .bg(theme.difficulty(step.technique.difficulty())),
                        )
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child((t.technique)(step.technique)),
                        )
                        .child(div().text_xs().text_color(theme.text_faint).child(count.to_string())),
                );
            }
            let is_selected = selected.as_deref() == Some(step.to_string().as_str());
            let step_clone = step.clone();
            col = col.child(
                list_item(("step", i), theme, is_selected)
                    .on_click(cx.listener(move |this, _, _, cx| this.preview_step(step_clone.clone(), cx)))
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.text_muted)
                            .child(step.description.clone()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .font_family("Menlo")
                            .text_color(theme.text)
                            .child(step.effect()),
                    ),
            );
        }
        col
    }

    fn render_path_tab(&mut self, theme: &Theme, t: &'static Strings, cx: &mut Context<Self>) -> impl IntoElement {
        let mut col = div().flex().flex_col().gap_1();
        let Some(entries) = self.path.value(self.revision) else {
            return col.child(loading_or_idle(theme, t, &self.path, t.solving_path));
        };
        if entries.is_empty() {
            return col.child(empty_state(theme, Icon::CircleCheck, t.nothing_left, t.grid_complete));
        }
        let score: u32 = entries.iter().map(|e| e.step.technique.score()).sum();
        let hardest = entries
            .iter()
            .map(|e| e.step.technique.difficulty())
            .max()
            .unwrap_or(Difficulty::Easy);
        col = col.child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .pb_2()
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.text_muted)
                        .child(fill(t.path_summary, &[&entries.len(), &score])),
                )
                .child(div().flex_1())
                .child(badge((t.difficulty_name)(hardest), theme.difficulty(hardest))),
        );
        let selected = self.preview.as_ref().map(|p| p.source);
        for (i, entry) in entries.iter().enumerate() {
            let tech = entry.step.technique;
            col = col.child(
                list_item(("path", i), theme, selected == Some(PreviewSource::Path(i)))
                    .on_click(cx.listener(move |this, _, _, cx| this.preview_path_step(i, cx)))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .w(px(24.))
                                    .text_xs()
                                    .font_family("Menlo")
                                    .text_color(theme.text_faint)
                                    .child(format!("{}", i + 1)),
                            )
                            .child(
                                div()
                                    .size(px(7.))
                                    .rounded_full()
                                    .bg(theme.difficulty(tech.difficulty())),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_sm()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child((t.technique)(tech)),
                            )
                            .child(
                                div()
                                    .flex_none()
                                    .text_xs()
                                    .font_family("Menlo")
                                    .text_color(theme.text_muted)
                                    .child(truncate(&entry.step.effect(), 22)),
                            ),
                    ),
            );
        }
        col
    }

    fn render_stats_tab(&mut self, theme: &Theme, t: &'static Strings) -> impl IntoElement {
        let mut col = div().flex().flex_col().gap_4();

        let rating_block: AnyElement = match (&self.rating, self.game.validity()) {
            (_, Validity::Invalid) => {
                empty_state(theme, Icon::TriangleAlert, t.no_solution_title, t.no_solution_text).into_any_element()
            }
            (_, Validity::Multiple) => {
                empty_state(theme, Icon::TriangleAlert, t.multiple_title, t.multiple_text).into_any_element()
            }
            (Computed::Ready { value, .. }, _) => {
                let counts = value.technique_counts();
                let max = counts.iter().map(|(_, n)| *n).max().unwrap_or(1).max(1);
                let mut list = div().flex().flex_col().gap_2();
                for (tech, n) in counts {
                    let color = theme.difficulty(tech.difficulty());
                    list = list.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .flex()
                                    .text_xs()
                                    .child(div().flex_1().text_color(theme.text).child((t.technique)(tech)))
                                    .child(div().text_color(theme.text_muted).child(n.to_string())),
                            )
                            .child(
                                div().h(px(5.)).rounded_full().bg(theme.surface_hover).child(
                                    div()
                                        .h_full()
                                        .rounded_full()
                                        .bg(color)
                                        .w(gpui::relative(n as f32 / max as f32)),
                                ),
                            ),
                    );
                }
                let hardest = value.hardest().map(|s| (t.technique)(s.technique)).unwrap_or("—");
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .gap_3()
                            .child(stat_tile(
                                theme,
                                t.difficulty,
                                (t.difficulty_name)(value.difficulty),
                                Some(theme.difficulty(value.difficulty)),
                            ))
                            .child(stat_tile(theme, t.score, &value.score.to_string(), None)),
                    )
                    .child(stat_row(theme, t.hardest_technique, hardest))
                    .child(stat_row(theme, t.logical_steps, &value.steps.len().to_string()))
                    .child(div().h(px(1.)).bg(theme.border))
                    .child(caption(t.techniques_needed, theme))
                    .child(list)
                    .into_any_element()
            }
            (computed, _) => loading_or_idle(theme, t, computed, t.rating).into_any_element(),
        };
        col = col.child(rating_block);

        let givens = self.game.grid().givens().len();
        col.child(div().h(px(1.)).bg(theme.border))
            .child(caption(t.this_game, theme))
            .child(stat_row(theme, t.time, &self.game.clock.format()))
            .child(stat_row(theme, t.givens, &givens.to_string()))
            .child(stat_row(
                theme,
                t.empty_cells,
                &self.game.grid().unsolved_count().to_string(),
            ))
            .child(stat_row(theme, t.mistakes, &self.game.mistakes.to_string()))
            .child(stat_row(theme, t.hints_used, &self.game.hints_used.to_string()))
    }
}

fn list_item(id: (&'static str, usize), theme: &Theme, selected: bool) -> gpui::Stateful<gpui::Div> {
    let hover = theme.surface_hover;
    div()
        .id((id.0, id.1 as u32))
        .flex()
        .flex_col()
        .gap_0p5()
        .px_2p5()
        .py_1p5()
        .rounded_lg()
        .cursor_pointer()
        .border_1()
        .border_color(if selected {
            theme.accent
        } else {
            gpui::transparent_black()
        })
        .bg(if selected {
            theme.accent_soft
        } else {
            gpui::transparent_black()
        })
        .hover(move |s| s.bg(hover))
}

fn empty_state(theme: &Theme, ic: Icon, title: &str, text: &str) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_2()
        .py_4()
        .child(
            div()
                .size(px(44.))
                .rounded_full()
                .bg(theme.accent_soft)
                .flex()
                .items_center()
                .justify_center()
                .child(icon(ic, px(22.), theme.accent)),
        )
        .child(
            div()
                .text_base()
                .font_weight(FontWeight::SEMIBOLD)
                .child(title.to_string()),
        )
        .child(
            div()
                .text_sm()
                .text_center()
                .text_color(theme.text_muted)
                .child(text.to_string()),
        )
}

fn loading_or_idle<T>(theme: &Theme, t: &Strings, computed: &Computed<T>, text: &str) -> impl IntoElement {
    let text = if computed.is_running() { text } else { t.waiting };
    empty_state(theme, Icon::Brain, t.analysing, text)
}

fn stat_tile(theme: &Theme, label: &str, value: &str, color: Option<Hsla>) -> impl IntoElement {
    div()
        .flex_1()
        .flex()
        .flex_col()
        .gap_1()
        .p_3()
        .rounded_lg()
        .bg(theme.surface_raised)
        .border_1()
        .border_color(theme.border)
        .child(div().text_xs().text_color(theme.text_muted).child(label.to_string()))
        .child(
            div()
                .text_xl()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(color.unwrap_or(theme.text))
                .child(value.to_string()),
        )
}

fn stat_row(theme: &Theme, label: &str, value: &str) -> impl IntoElement {
    div()
        .flex()
        .text_sm()
        .child(div().flex_1().text_color(theme.text_muted).child(label.to_string()))
        .child(div().font_weight(FontWeight::MEDIUM).child(value.to_string()))
}

fn step_detail(step: &Step, theme: &Theme) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .p_3()
        .rounded_lg()
        .bg(theme.surface_raised)
        .border_1()
        .border_color(theme.border)
        .child(div().text_sm().font_family("Menlo").child(step.description.clone()))
        .child(
            div()
                .flex()
                .items_center()
                .gap_1p5()
                .child(icon(Icon::ChevronRight, px(14.), theme.accent))
                .child(
                    div()
                        .text_sm()
                        .font_family("Menlo")
                        .text_color(theme.accent)
                        .child(step.effect()),
                ),
        )
}

/// Explains what the colours on the board mean for this step.
fn legend(step: &Step, theme: &Theme, t: &Strings) -> impl IntoElement {
    let mut items: Vec<(Hsla, &str)> = Vec::new();
    let has = |role: Role| step.highlights.iter().any(|(_, r)| *r == role);
    let (primary, secondary) = match step.technique.category() {
        Category::BasicFish | Category::FinnedFish => (t.fish_body, t.fins),
        Category::Chains | Category::SingleDigitPatterns => (t.chain_on, t.chain_off),
        Category::Wings => (t.wing_digit, t.pivot_link),
        Category::LastResort => (t.conclusion, t.assumption),
        _ => (t.pattern, t.supporting),
    };
    if has(Role::Primary) || !step.placements.is_empty() {
        items.push((theme.role_primary, primary));
    }
    if has(Role::Secondary) {
        items.push((theme.role_secondary, secondary));
    }
    if has(Role::ColorA) {
        items.push((theme.role_a, t.color_a));
    }
    if has(Role::ColorB) {
        items.push((theme.role_b, t.color_b));
    }
    if has(Role::ColorC) {
        items.push((theme.role_c, t.color_c));
    }
    if !step.eliminations.is_empty() {
        items.push((theme.elimination, t.removed));
    }
    let mut row = div().flex().flex_wrap().gap_x_3().gap_y_1();
    for (color, label) in items {
        row = row.child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .text_xs()
                .text_color(theme.text_muted)
                .child(div().size(px(9.)).rounded_full().bg(color))
                .child(label.to_string()),
        );
    }
    if !step.links.is_empty() {
        row = row.child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .text_xs()
                .text_color(theme.text_muted)
                .child(kbd("—", theme))
                .child(t.strong_link.to_string())
                .child(kbd("- -", theme))
                .child(t.weak_link.to_string()),
        );
    }
    row
}

fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_string()
    } else {
        let mut s: String = text.chars().take(max - 1).collect();
        s.push('…');
        s
    }
}
