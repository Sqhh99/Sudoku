//! The Solver page of the settings dialog: which techniques are used, in
//! which order, how they are rated, and how far the searches go.

use crate::assets::Icon;
use crate::i18n::Strings;
use crate::theme::Theme;
use crate::ui::app::SudokuApp;
use crate::ui::components::{Button, ButtonStyle, Switch, Tooltip, icon, segmented};
use crate::ui::liquid;
use crate::ui::overlays::{grouped_card, hairline, settings_group, settings_row, settings_sections, toggle_row};
use gpui::{
    AnyElement, Context, ElementId, FontWeight, IntoElement, ParentElement, Render, SharedString, Styled, Window, div,
    prelude::*, px,
};
use sudoku_solver::{Category, Difficulty, Limit, Rule, SolverConfig, Technique};

/// Width of the columns with the check boxes and of their headings.
const CHECK_WIDTH: f32 = 48.;
const HIGHEST_SCORE: u32 = 99_999;

/// A technique being dragged to another place in the search order.
struct DraggedTechnique {
    technique: Technique,
    name: SharedString,
}

/// What follows the pointer while dragging.
struct DragLabel(SharedString);

impl Render for DragLabel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::get(cx);
        div()
            .px_3()
            .py_1p5()
            .rounded_lg()
            .bg(theme.tooltip)
            .border_1()
            .border_color(theme.accent)
            .shadow_md()
            .text_sm()
            .text_color(theme.text)
            .child(self.0.clone())
    }
}

impl SudokuApp {
    pub(super) fn render_solver_settings(
        &mut self,
        theme: &Theme,
        t: &'static Strings,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let config = self.settings.solver.clone();

        let uniqueness = |r: &&Rule| r.technique.category() == Category::Uniqueness;
        let uses_uniqueness = config.rules.iter().filter(uniqueness).any(|r| r.solve || r.list);
        let general = grouped_card(theme)
            .child(toggle_row(
                t.uniqueness_rules,
                t.uniqueness_rules_desc,
                Switch::new("uniqueness", uses_uniqueness).on_click(cx.listener(move |this, _, _, cx| {
                    this.update_solver(|s| set_uniqueness(s, !uses_uniqueness), cx);
                })),
                theme,
            ))
            .child(hairline(theme))
            .child(
                settings_row(t.reset_solver, t.reset_solver_desc, theme).child(
                    div().flex_none().child(
                        Button::new("reset-solver")
                            .icon(Icon::RotateCcw)
                            .label(t.reset)
                            .style(ButtonStyle::Subtle)
                            .disabled(config == SolverConfig::default())
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.update_solver(|s| *s = SolverConfig::default(), cx);
                            })),
                    ),
                ),
            );

        let mut levels = grouped_card(theme);
        for (i, level) in Difficulty::ALL.into_iter().take(config.max_scores.len()).enumerate() {
            if i > 0 {
                levels = levels.child(hairline(theme));
            }
            levels = levels.child(value_row((t.difficulty_name)(level), theme).child(self.stepper(
                ("max-score", i as u32),
                config.max_score(level),
                50,
                move |s, value| s.set_max_score(level, value),
                theme,
                cx,
            )));
        }

        let mut limits = grouped_card(theme);
        for (limit, name) in Limit::ALL.into_iter().zip(t.limit_names) {
            limits = limits
                .child(value_row(name, theme).child(self.stepper(
                    ("limit", limit as u32),
                    u32::from(limit.get(&config.limits)),
                    1,
                    move |s, value| limit.set(&mut s.limits, u8::try_from(value).unwrap_or(u8::MAX)),
                    theme,
                    cx,
                )))
                .child(hairline(theme));
        }
        limits = limits.child(toggle_row(
            t.als_overlap,
            t.als_overlap_desc,
            Switch::new("als-overlap", config.limits.als_overlap).on_click(cx.listener(|this, _, _, cx| {
                this.update_solver(|s| s.limits.als_overlap = !s.limits.als_overlap, cx);
            })),
            theme,
        ));

        let heading = |text: &'static str| {
            div()
                .flex_none()
                .w(px(CHECK_WIDTH))
                .truncate()
                .text_center()
                .child(text)
        };
        let mut techniques = grouped_card(theme).overflow_hidden().child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .px_3()
                .py_2()
                .text_xs()
                .text_color(theme.text_muted)
                .child(div().flex_1().min_w_0().child(t.solver_techniques_hint))
                .child(heading(t.use_to_solve))
                .child(heading(t.use_to_list)),
        );
        for (i, rule) in config.rules.iter().enumerate() {
            techniques = techniques
                .child(hairline(theme))
                .child(self.technique_row(i, *rule, theme, t, cx));
        }

        settings_sections()
            .child(general)
            .child(settings_group(t.solver_techniques, techniques, theme))
            .child(settings_group(t.level_limits, levels, theme).child(note(t.level_limits_desc, theme)))
            .child(settings_group(t.search_limits, limits, theme))
    }

    /// A technique with its check boxes; the one being edited also shows its
    /// level, its score and buttons to move it.
    fn technique_row(
        &self,
        index: usize,
        rule: Rule,
        theme: &Theme,
        t: &'static Strings,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let technique = rule.technique;
        let name = (t.technique)(technique);
        let open = self.edited_technique == Some(technique);
        let used = rule.solve || rule.list;
        let check = |id: &'static str, on: bool, tip: &'static str, change: fn(&mut Rule)| {
            div().flex_none().w(px(CHECK_WIDTH)).flex().justify_center().child(
                check_box((id, index as u32), on, theme)
                    .tooltip(Tooltip::view(tip))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.update_solver(|s| s.rule_mut(technique).into_iter().for_each(change), cx);
                    })),
            )
        };
        let row = div()
            .id(("technique", index as u32))
            .flex()
            .items_center()
            .gap_1()
            .px_3()
            .py_1p5()
            .text_sm()
            .cursor_pointer()
            .map(|el| liquid::hover(el, theme.surface_hover, theme))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.edited_technique = (!open).then_some(technique);
                cx.notify();
            }))
            .on_drag(
                DraggedTechnique {
                    technique,
                    name: name.into(),
                },
                |dragged, _, _, cx| cx.new(|_| DragLabel(dragged.name.clone())),
            )
            .drag_over::<DraggedTechnique>({
                let color = theme.accent_soft;
                move |style, _, _, _| style.bg(color)
            })
            .on_drop(cx.listener(move |this, dragged: &DraggedTechnique, _, cx| {
                let dragged = dragged.technique;
                this.update_solver(|s| s.move_to(dragged, technique), cx);
            }))
            .child(
                div()
                    .flex_none()
                    .mr_1()
                    .size(px(8.))
                    .rounded_full()
                    .bg(theme.difficulty(rule.difficulty)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .font_weight(if open { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM })
                    .text_color(if used { theme.text } else { theme.text_faint })
                    .child(name),
            )
            .child(
                div()
                    .flex_none()
                    .text_xs()
                    .text_color(theme.text_faint)
                    .child(rule.score.to_string()),
            )
            .child(check("solve", rule.solve, t.use_to_solve, |r| r.solve = !r.solve))
            .child(check("list", rule.list, t.use_to_list, |r| r.list = !r.list));
        if !open {
            return row.into_any_element();
        }

        let mut levels = segmented(theme);
        for level in Difficulty::ALL {
            levels = levels.child(
                Button::new(("technique-level", level as u32))
                    .label((t.difficulty_name)(level))
                    .active(rule.difficulty == level)
                    .choice("technique-level", level as u64)
                    .grow(true)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.update_solver(
                            |s| s.rule_mut(technique).into_iter().for_each(|r| r.difficulty = level),
                            cx,
                        );
                    })),
            );
        }
        let shift = |id: &'static str, ic: Icon, tip: &'static str, up: bool, possible: bool| {
            Button::new(id)
                .icon(ic)
                .tooltip(tip)
                .disabled(!possible)
                .on_click(cx.listener(move |this, _, _, cx| this.update_solver(|s| s.shift(technique, up), cx)))
        };
        let last = self.settings.solver.rules.len() - 1;
        let editor = div()
            .flex()
            .flex_col()
            .gap_2()
            .px_3()
            .pb_3()
            .pt_1()
            .child(levels)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(shift("technique-up", Icon::ChevronUp, t.move_up, true, index > 0))
                    .child(shift(
                        "technique-down",
                        Icon::ChevronDown,
                        t.move_down,
                        false,
                        index < last,
                    ))
                    .child(div().flex_1())
                    .child(div().text_sm().text_color(theme.text_muted).child(t.score))
                    .child(self.stepper(
                        ("technique-score", index as u32),
                        rule.score,
                        10,
                        move |s, value| s.rule_mut(technique).into_iter().for_each(|r| r.score = value),
                        theme,
                        cx,
                    )),
            );
        div()
            .bg(theme.surface_raised)
            .child(row)
            .child(editor)
            .into_any_element()
    }

    /// A number with buttons to change it by `step`, or ten times that with
    /// the Shift key.
    fn stepper<F: Fn(&mut SolverConfig, u32) + Clone + 'static>(
        &self,
        id: (&'static str, u32),
        value: u32,
        step: u32,
        set: F,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<F> {
        let button = |side: &'static str, ic: Icon, up: bool| {
            let set = set.clone();
            Button::new(ElementId::from((ElementId::from(id), side)))
                .icon(ic)
                .on_click(cx.listener(move |this, event: &gpui::ClickEvent, _, cx| {
                    let step = if event.modifiers().shift { step * 10 } else { step };
                    let new = if up {
                        value.saturating_add(step).min(HIGHEST_SCORE)
                    } else {
                        value.saturating_sub(step)
                    };
                    this.update_solver(|s| set(s, new), cx);
                }))
        };
        div()
            .flex_none()
            .flex()
            .items_center()
            .child(button("less", Icon::Minus, false))
            .child(
                div()
                    .w(px(52.))
                    .text_center()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text)
                    .child(value.to_string()),
            )
            .child(button("more", Icon::Plus, true))
    }
}

/// Switches the techniques that rely on a unique solution. On means their
/// defaults: some of them are only for experts.
fn set_uniqueness(config: &mut SolverConfig, on: bool) {
    for rule in &mut config.rules {
        if rule.technique.category() == Category::Uniqueness {
            let default = Rule::new(rule.technique);
            (rule.solve, rule.list) = (on && default.solve, on && default.list);
        }
    }
}

pub(super) fn check_box(id: impl Into<ElementId>, on: bool, theme: &Theme) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .size(px(18.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(5.))
        .border_1()
        .border_color(if on { theme.accent } else { theme.border })
        .when(on, |el| {
            el.bg(theme.accent).child(icon(Icon::Check, px(12.), theme.on_accent))
        })
}

/// A compact row of a card for a single value.
fn value_row(title: &'static str, theme: &Theme) -> gpui::Div {
    div().flex().items_center().gap_4().pl_4().pr_2().py_1().child(
        div()
            .flex_1()
            .min_w_0()
            .text_sm()
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.text)
            .child(title),
    )
}

fn note(text: &'static str, theme: &Theme) -> impl IntoElement {
    div().px_1().text_xs().text_color(theme.text_muted).child(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uniqueness_switch_restores_the_defaults() {
        let mut config = SolverConfig::default();
        set_uniqueness(&mut config, false);
        let left = config.techniques();
        assert!(left.iter().all(|t| t.category() != Category::Uniqueness));
        assert!(left.len() < SolverConfig::default().techniques().len());
        set_uniqueness(&mut config, true);
        assert_eq!(config, SolverConfig::default());
    }
}
