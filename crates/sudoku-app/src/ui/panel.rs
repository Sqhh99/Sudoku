//! Side panel: hints, the list of available steps, the solution path and
//! puzzle statistics.

use crate::assets::Icon;
use crate::game::Validity;
use crate::i18n::{Strings, fill, tr};
use crate::theme::Theme;
use crate::ui::app::{Computed, Panel, PreviewSource, StepFilter, SudokuApp};
use crate::ui::board::Reveal;
use crate::ui::components::{Button, ButtonStyle, badge, caption, card, difficulty_meter, icon, kbd, segmented};
use crate::ui::motion;
use gpui::{
    AnyElement, Context, FontWeight, Hsla, IntoElement, ParentElement, SharedString, Styled, Window, div, prelude::*,
    px, relative,
};
use sudoku_solver::{Category, Difficulty, Role, Step};

const MONO: &str = "Menlo";

impl SudokuApp {
    pub(crate) fn render_panel(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::get(cx).clone();
        let t = tr(cx);
        let mut tabs = div()
            .flex()
            .gap_0p5()
            .p_0p5()
            .m_2()
            .rounded_lg()
            .bg(theme.surface_raised)
            .border_1()
            .border_color(theme.border);
        for (id, panel, ic, label) in [
            ("tab-hint", Panel::Hint, Icon::Lightbulb, t.tab_hint),
            ("tab-steps", Panel::Steps, Icon::SearchCheck, t.tab_steps),
            ("tab-path", Panel::Path, Icon::Route, t.tab_path),
            ("tab-stats", Panel::Stats, Icon::Gauge, t.tab_stats),
        ] {
            tabs = tabs.child(
                tab_button(id, ic, label, self.panel == panel, &theme)
                    .on_click(cx.listener(move |this, _, _, cx| this.set_panel(panel, cx))),
            );
        }

        let content: AnyElement = match self.panel {
            Panel::Hint => self.render_hint_tab(&theme, t, cx),
            Panel::Steps => self.render_steps_tab(&theme, t, cx),
            Panel::Path => self.render_path_tab(&theme, t, cx),
            Panel::Stats => self.render_stats_tab(&theme, t).into_any_element(),
        };
        // The quick tools sit at the bottom of the hint tab, or below the
        // hint when the window is too short for both.
        let footer =
            (self.panel == Panel::Hint && self.editor.is_none()).then(|| self.render_quick_tools(&theme, t, cx));

        card(&theme)
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .shadow_sm()
            .child(tabs)
            .child(hairline(&theme))
            .child(
                div()
                    .id("panel-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p_4()
                    .child(motion::enter(
                        div()
                            .min_h_full()
                            .flex()
                            .flex_col()
                            .child(content)
                            .when_some(footer, |el, footer| el.child(div().flex_1().min_h_4()).child(footer)),
                        ("panel-tab", self.panel as u32),
                        6.,
                        motion::FAST,
                    )),
            )
    }

    // ------------------------------------------------------------------ hint

    fn render_hint_tab(&mut self, theme: &Theme, t: &'static Strings, cx: &mut Context<Self>) -> AnyElement {
        if self.editor.is_some() {
            return empty_state(theme, Icon::SquarePen, t.editor_title, t.editor_text).into_any_element();
        }
        if self.hint_task.is_some() {
            return empty_state(theme, Icon::Brain, t.thinking, t.thinking_text).into_any_element();
        }
        if let Some(hint) = &self.hint {
            return self
                .render_hint_card(&hint.step, hint.reveal, theme, t, cx)
                .into_any_element();
        }
        if self.game.is_complete() {
            return empty_state(theme, Icon::Trophy, t.solved_title, t.solved_text).into_any_element();
        }
        section(theme)
            .px_4()
            .pb_4()
            .child(empty_state(theme, Icon::Lightbulb, t.stuck_title, t.stuck_text))
            .child(
                Button::new("get-hint")
                    .icon(Icon::Lightbulb)
                    .label(t.get_hint)
                    .style(ButtonStyle::Primary)
                    .full_width()
                    .on_click(cx.listener(|this, _, _, cx| this.hint(cx))),
            )
            .child(
                div()
                    .flex()
                    .justify_center()
                    .items_center()
                    .gap_1p5()
                    .pt_3()
                    .text_xs()
                    .text_color(theme.text_faint)
                    .child(t.shortcut)
                    .child(kbd("H", theme)),
            )
            .into_any_element()
    }

    fn render_quick_tools(&self, theme: &Theme, t: &'static Strings, cx: &mut Context<Self>) -> gpui::Div {
        let tool = |id: &'static str, ic: Icon, label: &'static str| {
            Button::new(id)
                .icon(ic)
                .label(label)
                .style(ButtonStyle::Subtle)
                .full_width()
        };
        div()
            .flex_none()
            .flex()
            .flex_col()
            .gap_2()
            .pt_3()
            .border_t_1()
            .border_color(theme.border)
            .child(caption(t.quick_tools, theme))
            .child(
                div()
                    .grid()
                    .grid_cols(2)
                    .gap_2()
                    .child(
                        tool("act-singles", Icon::ListChecks, t.set_all_singles)
                            .on_click(cx.listener(|this, _, _, cx| this.set_all_singles(cx))),
                    )
                    .child(
                        tool("act-cands", Icon::Highlighter, t.fill_candidates)
                            .on_click(cx.listener(|this, _, _, cx| this.fill_notes(cx))),
                    )
                    .child(
                        tool("act-copy", Icon::Copy, t.copy_puzzle)
                            .on_click(cx.listener(|this, _, _, cx| this.copy_puzzle(cx))),
                    )
                    .child(
                        tool("act-restart", Icon::RotateCcw, t.restart)
                            .on_click(cx.listener(|this, _, _, cx| this.restart(cx))),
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
        let (stage, stage_label) = match reveal {
            Reveal::Area => (1, t.hint_stage_area),
            Reveal::Full => (2, t.hint_stage_full),
        };
        let segment = |on: bool| {
            div()
                .w(px(18.))
                .h(px(4.))
                .rounded_full()
                .bg(if on { theme.accent } else { theme.border })
        };
        let mut body = section(theme)
            .gap_3()
            .p_4()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().flex().gap_1().child(segment(true)).child(segment(stage == 2)))
                    .child(
                        div()
                            .text_xs()
                            .font_family(MONO)
                            .text_color(theme.text_faint)
                            .child(format!("{stage}/2")),
                    )
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme.text_muted)
                            .child(stage_label),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_xl()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child((t.technique)(tech)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_1p5()
                            .child(badge(
                                (t.difficulty_name)(tech.difficulty()),
                                theme.difficulty_text(tech.difficulty()),
                            ))
                            .child(badge((t.category)(tech.category()), theme.text_muted)),
                    ),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(theme.text_muted)
                    .child((t.technique_summary)(tech)),
            );

        body = match reveal {
            Reveal::Area => body.child(
                Button::new("reveal")
                    .icon(Icon::Eye)
                    .label(t.show_pattern)
                    .style(ButtonStyle::Subtle)
                    .full_width()
                    .on_click(cx.listener(|this, _, _, cx| this.hint(cx))),
            ),
            Reveal::Full => body
                .child(motion::enter(
                    div().flex().flex_col().gap_3().child(formula(step, theme)).child(
                        div()
                            .px_3()
                            .py_2()
                            .rounded_lg()
                            .border_1()
                            .border_color(theme.border)
                            .bg(theme.surface)
                            .child(legend(step, theme, t)),
                    ),
                    "hint-full",
                    6.,
                    motion::FAST,
                ))
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            Button::new("dismiss-hint")
                                .icon(Icon::X)
                                .label(t.dismiss)
                                .style(ButtonStyle::Subtle)
                                .grow(true)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.hint = None;
                                    cx.notify();
                                })),
                        )
                        .child(
                            Button::new("apply-hint")
                                .icon(Icon::Check)
                                .label(t.apply)
                                .style(ButtonStyle::Primary)
                                .grow(true)
                                .tooltip(t.apply_tip)
                                .on_click(cx.listener(|this, _, _, cx| this.apply_hint(cx))),
                        ),
                ),
        };
        body
    }

    // ----------------------------------------------------------------- steps

    fn render_steps_tab(&mut self, theme: &Theme, t: &'static Strings, cx: &mut Context<Self>) -> AnyElement {
        let Some(steps) = self.all_steps.value(self.revision) else {
            return loading_or_idle(theme, t, &self.all_steps, t.finding_steps).into_any_element();
        };
        if steps.is_empty() {
            return empty_state(theme, Icon::CircleCheck, t.nothing_to_do, t.no_step_available).into_any_element();
        }
        let filter = self.step_filter;
        let visible: Vec<(usize, &Step)> = steps
            .iter()
            .enumerate()
            .filter(|(_, s)| filter.accepts(s.technique))
            .collect();

        let mut pills = segmented(theme);
        for f in StepFilter::ALL {
            let label = match f {
                StepFilter::All => t.filter_all,
                StepFilter::Advanced => t.filter_advanced,
                StepFilter::Singles => t.filter_singles,
            };
            pills = pills.child(
                pill(("step-filter", f as u32), label, filter == f, theme)
                    .on_click(cx.listener(move |this, _, _, cx| this.set_step_filter(f, cx))),
            );
        }
        let mut col = div().flex().flex_col().gap_3().child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .flex_1()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(fill(t.steps_count, &[&visible.len()])),
                )
                .child(pills),
        );
        if visible.is_empty() {
            return col
                .child(empty_state(
                    theme,
                    Icon::Funnel,
                    t.no_matching_steps,
                    t.try_another_filter,
                ))
                .into_any_element();
        }

        let selected = self
            .preview
            .as_ref()
            .filter(|p| p.source == PreviewSource::Available)
            .map(|p| p.step.to_string());
        let hover = theme.surface_hover;
        for (group_idx, group) in visible.chunk_by(|a, b| a.1.technique == b.1.technique).enumerate() {
            let tech = group[0].1.technique;
            let expanded = self.expanded_step_groups.contains(&tech);
            let has_preview = selected
                .as_deref()
                .is_some_and(|sel| group.iter().any(|(_, s)| s.to_string() == sel));
            let collapsed_preview = !expanded && has_preview;
            let header = div()
                .id(("step-group", group_idx as u32))
                .flex()
                .items_center()
                .gap_2()
                .px_3()
                .py_2()
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .on_click(cx.listener(move |this, _, _, cx| this.toggle_step_group(tech, cx)))
                .child(icon(
                    if expanded {
                        Icon::ChevronDown
                    } else {
                        Icon::ChevronRight
                    },
                    px(14.),
                    theme.text_faint,
                ))
                .child(difficulty_dot(theme.difficulty(tech.difficulty()), 8.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child((t.technique)(tech)),
                )
                .when(collapsed_preview, |el| {
                    el.child(
                        div()
                            .flex_none()
                            .flex()
                            .items_center()
                            .gap_1()
                            .px_1p5()
                            .py(px(1.))
                            .rounded_full()
                            .bg(theme.accent_soft)
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme.accent)
                            .child(icon(Icon::Eye, px(11.), theme.accent))
                            .child(t.previewing_badge),
                    )
                })
                .child(count_badge(group.len(), theme));

            let mut group_card = section(theme)
                .overflow_hidden()
                .when(collapsed_preview, |el| el.border_color(theme.accent.opacity(0.4)))
                .child(header);
            if expanded {
                for &(i, step) in group {
                    let is_selected = selected.as_deref() == Some(step.to_string().as_str());
                    let step_clone = step.clone();
                    group_card =
                        group_card
                            .child(hairline(theme))
                            .child(step_row(("step", i as u32), step, is_selected, theme, t).on_click(
                                cx.listener(move |this, _, _, cx| this.preview_step(step_clone.clone(), cx)),
                            ));
                }
            }
            col = col.child(group_card);
        }
        col.into_any_element()
    }

    // ------------------------------------------------------------------ path

    fn render_path_tab(&mut self, theme: &Theme, t: &'static Strings, cx: &mut Context<Self>) -> AnyElement {
        let Some(entries) = self.path.value(self.revision) else {
            return loading_or_idle(theme, t, &self.path, t.solving_path).into_any_element();
        };
        if entries.is_empty() {
            return empty_state(theme, Icon::CircleCheck, t.nothing_left, t.grid_complete).into_any_element();
        }
        let score: u32 = entries.iter().map(|e| e.step.technique.score()).sum();
        let hardest = entries
            .iter()
            .map(|e| e.step.technique.difficulty())
            .max()
            .unwrap_or(Difficulty::Easy);
        let mut per_level = [0usize; Difficulty::ALL.len()];
        for e in entries {
            per_level[e.step.technique.difficulty() as usize] += 1;
        }

        // Composition of the remaining path by difficulty.
        let mut bar = div()
            .flex()
            .h(px(6.))
            .rounded_full()
            .overflow_hidden()
            .bg(theme.surface_hover);
        let mut bar_legend = div().flex().flex_wrap().gap_x_3().gap_y_1();
        for (d, &n) in Difficulty::ALL.iter().zip(&per_level).filter(|(_, n)| **n > 0) {
            bar = bar.child(
                div()
                    .h_full()
                    .w(relative(n as f32 / entries.len() as f32))
                    .bg(theme.difficulty(*d)),
            );
            bar_legend = bar_legend.child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .text_xs()
                    .text_color(theme.text_muted)
                    .child(difficulty_dot(theme.difficulty(*d), 6.))
                    .child((t.difficulty_name)(*d))
                    .child(
                        div()
                            .font_family(MONO)
                            .text_color(theme.text_faint)
                            .child(n.to_string()),
                    ),
            );
        }
        let summary = section(theme)
            .gap_3()
            .p_3()
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(metric(theme, t.steps_left, entries.len().to_string(), None))
                    .child(metric(theme, t.score, score.to_string(), None))
                    .child(metric(
                        theme,
                        t.hardest,
                        (t.difficulty_name)(hardest),
                        Some(theme.difficulty_text(hardest)),
                    )),
            )
            .child(bar)
            .child(bar_legend);

        let key_only = self.path_key_only;
        let toolbar = div()
            .flex()
            .items_center()
            .gap_2()
            .child(div().flex_1().child(caption(t.solution_path, theme)))
            .child(
                filter_toggle("path-key-only", t.key_techniques_only, key_only, theme)
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_path_key_only(cx))),
            );

        let is_key = |i: usize| entries[i].step.technique.category() != Category::Singles;
        let mut timeline = div().relative().flex().flex_col().gap_0p5().child(
            // The rail behind the nodes.
            div()
                .absolute()
                .top(px(14.))
                .bottom(px(14.))
                .left(px(14.))
                .w(px(2.))
                .rounded_full()
                .bg(theme.border),
        );
        let selected = self.preview.as_ref().map(|p| p.source);
        let mut skipped = 0;
        let mut shown = 0;
        for (i, entry) in entries.iter().enumerate() {
            if key_only && !is_key(i) {
                skipped += 1;
                continue;
            }
            if skipped > 0 {
                timeline = timeline.child(skipped_row(skipped, theme, t));
                skipped = 0;
            }
            shown += 1;
            let is_selected = selected == Some(PreviewSource::Path(i));
            timeline = timeline.child(
                path_row(i, &entry.step, is_selected, theme, t)
                    .on_click(cx.listener(move |this, _, _, cx| this.preview_path_step(i, cx))),
            );
        }
        if skipped > 0 {
            timeline = timeline.child(skipped_row(skipped, theme, t));
        }

        let col = div().flex().flex_col().gap_3().child(summary).child(toolbar);
        if shown == 0 {
            return col
                .child(empty_state(
                    theme,
                    Icon::Funnel,
                    t.no_matching_steps,
                    t.try_another_filter,
                ))
                .into_any_element();
        }
        col.child(timeline).into_any_element()
    }

    // ----------------------------------------------------------------- stats

    fn render_stats_tab(&mut self, theme: &Theme, t: &'static Strings) -> impl IntoElement {
        let mut col = div().flex().flex_col().gap_3();
        match (&self.rating, self.game.validity()) {
            (_, Validity::Invalid) => {
                col = col.child(section(theme).child(empty_state(
                    theme,
                    Icon::TriangleAlert,
                    t.no_solution_title,
                    t.no_solution_text,
                )));
            }
            (_, Validity::Multiple) => {
                col = col.child(section(theme).child(empty_state(
                    theme,
                    Icon::TriangleAlert,
                    t.multiple_title,
                    t.multiple_text,
                )));
            }
            (Computed::Ready { value, .. }, _) => {
                let hardest = value.hardest().map(|s| (t.technique)(s.technique)).unwrap_or("—");
                let hero = section(theme)
                    .gap_3()
                    .p_4()
                    .child(
                        div()
                            .flex()
                            .items_end()
                            .gap_3()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(label(theme, t.difficulty))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .child(difficulty_meter(value.difficulty, theme))
                                            .child(
                                                div()
                                                    .text_xl()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(theme.difficulty_text(value.difficulty))
                                                    .child((t.difficulty_name)(value.difficulty)),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .items_end()
                                    .gap_1()
                                    .child(label(theme, t.score))
                                    .child(
                                        div()
                                            .text_xl()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child(value.score.to_string()),
                                    ),
                            ),
                    )
                    .child(hairline(theme))
                    .child(
                        div()
                            .flex()
                            .gap_3()
                            .child(key_value(theme, t.hardest_technique, hardest.into()))
                            .child(key_value(theme, t.logical_steps, value.steps.len().to_string().into())),
                    );

                let counts = value.technique_counts();
                let max = counts.iter().map(|(_, n)| *n).max().unwrap_or(1).max(1);
                let mut techniques = section(theme)
                    .gap_2()
                    .p_3()
                    .child(div().pb_1().child(caption(t.techniques_needed, theme)));
                for (tech, n) in counts {
                    let color = theme.difficulty(tech.difficulty());
                    techniques = techniques.child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_xs()
                            .child(difficulty_dot(color, 7.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_color(theme.text)
                                    .child((t.technique)(tech)),
                            )
                            .child(
                                div()
                                    .flex_none()
                                    .w(px(64.))
                                    .h(px(5.))
                                    .rounded_full()
                                    .bg(theme.surface_hover)
                                    .child(
                                        div()
                                            .h_full()
                                            .rounded_full()
                                            .bg(color)
                                            .w(relative(n as f32 / max as f32)),
                                    ),
                            )
                            .child(
                                div()
                                    .flex_none()
                                    .w(px(32.))
                                    .flex()
                                    .justify_end()
                                    .font_family(MONO)
                                    .text_color(theme.text_muted)
                                    .child(format!("×{n}")),
                            ),
                    );
                }
                col = col.child(hero).child(techniques);
            }
            (computed, _) => {
                col = col.child(section(theme).child(loading_or_idle(theme, t, computed, t.rating)));
            }
        }

        let givens = self.game.grid().givens().len() as usize;
        let open = 81 - givens;
        let filled = open - self.game.grid().unsolved_count().min(open);
        let progress = self.game.progress();
        let game_card = section(theme)
            .gap_3()
            .p_3()
            .child(caption(t.this_game, theme))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .child(
                        div().h(px(6.)).rounded_full().bg(theme.surface_hover).child(
                            div()
                                .h_full()
                                .rounded_full()
                                .bg(theme.accent)
                                .w(relative(progress.clamp(0., 1.))),
                        ),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_1p5()
                            .text_xs()
                            .text_color(theme.text_muted)
                            .child(fill(t.filled_of, &[&filled, &open]))
                            .child(div().text_color(theme.text_faint).child("·"))
                            .child(fill(t.givens_count, &[&givens]))
                            .child(div().flex_1())
                            .child(
                                div()
                                    .font_family(MONO)
                                    .text_color(theme.text)
                                    .child(format!("{:.0}%", progress * 100.)),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(kpi(theme, t.time, self.game.clock.format()))
                    .child(kpi(theme, t.mistakes, self.game.mistakes.to_string()))
                    .child(kpi(theme, t.hints_used, self.game.hints_used.to_string())),
            );
        col.child(game_card)
    }
}

// -------------------------------------------------------------- building blocks

/// A tab of the panel header; the four share the width evenly.
fn tab_button(
    id: &'static str,
    ic: Icon,
    label: &'static str,
    active: bool,
    theme: &Theme,
) -> gpui::Stateful<gpui::Div> {
    let (bg, fg) = if active {
        (theme.accent_soft, theme.accent)
    } else {
        (gpui::transparent_black(), theme.text_muted)
    };
    let hover = theme.surface_hover;
    div()
        .id(id)
        .flex_1()
        .min_w_0()
        .h(px(30.))
        .flex()
        .items_center()
        .justify_center()
        .gap_1()
        .px_1()
        .rounded_md()
        .bg(bg)
        .text_color(fg)
        .text_sm()
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .when(!active, |el| el.hover(move |s| s.bg(hover)))
        .child(icon(ic, px(15.), fg))
        .child(div().truncate().child(label))
}

/// A small toggle button, inside a [`segmented`] row or on its own.
fn pill(id: impl Into<gpui::ElementId>, label: &'static str, active: bool, theme: &Theme) -> gpui::Stateful<gpui::Div> {
    let hover = theme.surface_hover;
    div()
        .id(id)
        .flex()
        .items_center()
        .px_2()
        .h(px(22.))
        .rounded_md()
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .when(active, |el| el.bg(theme.accent_soft).text_color(theme.accent))
        .when(!active, |el| {
            el.text_color(theme.text_muted).hover(move |s| s.bg(hover))
        })
        .child(label)
}

/// A [`pill`] that stands alone, with a funnel to say it filters.
fn filter_toggle(id: &'static str, label: &'static str, active: bool, theme: &Theme) -> gpui::Stateful<gpui::Div> {
    let fg = if active { theme.accent } else { theme.text_muted };
    pill(id, label, active, theme)
        .gap_1()
        .border_1()
        .border_color(if active {
            theme.accent.opacity(0.4)
        } else {
            theme.border
        })
        .child(icon(Icon::Funnel, px(12.), fg))
}

/// A grouped block inside a tab.
fn section(theme: &Theme) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .rounded_lg()
        .border_1()
        .border_color(theme.border)
        .bg(theme.surface_raised)
}

fn hairline(theme: &Theme) -> gpui::Div {
    div().flex_none().h(px(1.)).bg(theme.border)
}

fn difficulty_dot(color: Hsla, size: f32) -> gpui::Div {
    div().flex_none().size(px(size)).rounded_full().bg(color)
}

fn count_badge(n: usize, theme: &Theme) -> gpui::Div {
    div()
        .flex_none()
        .px_1p5()
        .rounded_md()
        .bg(theme.surface_hover)
        .text_xs()
        .font_family(MONO)
        .text_color(theme.text_muted)
        .child(n.to_string())
}

fn label(theme: &Theme, text: &'static str) -> gpui::Div {
    div().text_xs().text_color(theme.text_muted).child(text)
}

/// The effect of a step as chips: placements in green, eliminations in red.
fn effect_chips(step: &Step, theme: &Theme) -> gpui::Div {
    let effect = step.effect();
    let mut row = div().flex().flex_wrap().items_center().gap_1();
    // `Step::effect` separates its parts with ", " (cell lists use bare commas).
    for part in effect.split(", ").filter(|p| !p.is_empty()) {
        let color = if part.contains("<>") {
            theme.elimination
        } else {
            theme.success()
        };
        row = row.child(
            div()
                .px_1p5()
                .py(px(1.))
                .rounded_md()
                .bg(color.opacity(0.12))
                .text_color(theme.ink(color))
                .text_xs()
                .font_family(MONO)
                .child(part.to_string()),
        );
    }
    // Singles describe themselves as `r1c2=6 (b1)`: the unit goes beside
    // the chips instead of repeating the effect on a line of its own.
    if let Some(rest) = step
        .description
        .strip_prefix(&effect)
        .map(str::trim)
        .filter(|r| !r.is_empty())
    {
        row = row.child(
            div()
                .text_xs()
                .font_family(MONO)
                .text_color(theme.text_faint)
                .child(rest.to_string()),
        );
    }
    row
}

/// The pattern of a step, unless its description only restates the effect.
fn pattern_note(step: &Step) -> Option<String> {
    let description = step.description.trim();
    (!description.is_empty() && !description.starts_with(&step.effect())).then(|| description.to_string())
}

/// The pattern and its effect, for the fully revealed hint.
fn formula(step: &Step, theme: &Theme) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .p_3()
        .rounded_lg()
        .border_l_2()
        .border_color(theme.accent)
        .bg(theme.accent.opacity(0.06))
        .when_some(pattern_note(step), |el, rest| {
            el.child(div().text_sm().font_family(MONO).text_color(theme.text).child(rest))
        })
        .child(
            div()
                .flex()
                .items_start()
                .gap_1p5()
                .child(div().pt(px(2.)).child(icon(Icon::ChevronRight, px(14.), theme.accent)))
                .child(effect_chips(step, theme).flex_1()),
        )
}

/// One step in a technique group of the Steps tab.
fn step_row(
    id: (&'static str, u32),
    step: &Step,
    selected: bool,
    theme: &Theme,
    t: &Strings,
) -> gpui::Stateful<gpui::Div> {
    let hover = theme.surface_hover;
    div()
        .id(id)
        .relative()
        .flex()
        .flex_col()
        .gap_1()
        .px_3()
        .py_2()
        .cursor_pointer()
        .when(selected, |el| {
            el.bg(theme.accent_soft)
                .child(div().absolute().left_0().top_0().bottom_0().w(px(3.)).bg(theme.accent))
        })
        .when(!selected, |el| el.hover(move |s| s.bg(hover)))
        .child(
            div()
                .flex()
                .items_start()
                .gap_2()
                .child(effect_chips(step, theme).flex_1().min_w_0())
                .when(selected, |el| {
                    el.child(
                        div()
                            .flex_none()
                            .flex()
                            .items_center()
                            .gap_1()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme.accent)
                            .child(icon(Icon::Eye, px(12.), theme.accent))
                            .child(t.previewing_badge),
                    )
                }),
        )
        .when_some(pattern_note(step), |el, rest| {
            el.child(
                div()
                    .text_xs()
                    .font_family(MONO)
                    .text_color(theme.text_muted)
                    .child(rest),
            )
        })
}

/// One entry of the solution path timeline; the selected one expands.
fn path_row(index: usize, step: &Step, selected: bool, theme: &Theme, t: &Strings) -> gpui::Stateful<gpui::Div> {
    let tech = step.technique;
    let hover = theme.surface_hover;
    let color = theme.difficulty(tech.difficulty());
    let node = div()
        .size(px(12.))
        .rounded_full()
        .bg(color)
        .border_2()
        .border_color(theme.surface);
    let mut text = div().flex_1().min_w_0().flex().flex_col().gap_1().child(
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(
                div()
                    .flex_none()
                    .w(px(22.))
                    .text_xs()
                    .font_family(MONO)
                    .text_color(theme.text_faint)
                    .child(format!("{}", index + 1)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_sm()
                    .font_weight(if selected {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .child((t.technique)(tech)),
            )
            .when(!selected, |el| {
                el.child(
                    div()
                        .flex_none()
                        .max_w(px(120.))
                        .truncate()
                        .text_xs()
                        .font_family(MONO)
                        .text_color(theme.text_muted)
                        .child(step.effect()),
                )
            }),
    );
    if selected {
        text = text.child(
            div()
                .pl(px(30.))
                .flex()
                .flex_col()
                .gap_1p5()
                .when_some(pattern_note(step), |el, rest| {
                    el.child(
                        div()
                            .text_xs()
                            .font_family(MONO)
                            .text_color(theme.text_muted)
                            .child(rest),
                    )
                })
                .child(effect_chips(step, theme)),
        );
    }
    div()
        .id(("path", index as u32))
        .flex()
        .gap_2()
        .px_2()
        .py_1p5()
        .rounded_lg()
        .cursor_pointer()
        .when(selected, |el| el.bg(theme.accent_soft))
        .when(!selected, |el| el.hover(move |s| s.bg(hover)))
        .child(
            div()
                .flex_none()
                .w(px(14.))
                .h(px(20.))
                .flex()
                .items_center()
                .justify_center()
                .child(node),
        )
        .child(text)
}

/// Singles hidden by "key techniques only", folded into one line.
fn skipped_row(n: usize, theme: &Theme, t: &Strings) -> gpui::Div {
    div()
        .flex()
        .items_center()
        .gap_2()
        .px_2()
        .py_0p5()
        .child(
            div()
                .flex_none()
                .w(px(14.))
                .flex()
                .justify_center()
                .child(div().size(px(6.)).rounded_full().bg(theme.text_faint)),
        )
        .child(
            div()
                .text_xs()
                .text_color(theme.text_faint)
                .child(fill(t.singles_skipped, &[&n])),
        )
}

/// A labelled number in the path summary.
fn metric(theme: &Theme, name: &'static str, value: impl Into<SharedString>, color: Option<Hsla>) -> gpui::Div {
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap_0p5()
        .child(label(theme, name))
        .child(
            div()
                .truncate()
                .text_lg()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(color.unwrap_or(theme.text))
                .child(value.into()),
        )
}

fn key_value(theme: &Theme, name: &'static str, value: SharedString) -> gpui::Div {
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap_0p5()
        .child(label(theme, name))
        .child(div().text_sm().font_weight(FontWeight::MEDIUM).child(value))
}

/// A small tile of the "This game" card.
fn kpi(theme: &Theme, name: &'static str, value: String) -> gpui::Div {
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap_1()
        .px_2p5()
        .py_2()
        .rounded_md()
        .bg(theme.surface)
        .border_1()
        .border_color(theme.border)
        .child(label(theme, name).truncate())
        .child(
            div()
                .text_base()
                .font_family(MONO)
                .font_weight(FontWeight::SEMIBOLD)
                .child(value),
        )
}

fn empty_state(theme: &Theme, ic: Icon, title: &str, text: &str) -> gpui::Div {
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

fn loading_or_idle<T>(theme: &Theme, t: &Strings, computed: &Computed<T>, text: &str) -> gpui::Div {
    let text = if computed.is_running() { text } else { t.waiting };
    empty_state(theme, Icon::Brain, t.analysing, text)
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
