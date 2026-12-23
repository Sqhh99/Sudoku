//! Training: puzzles whose solution uses the techniques the player picks.

use crate::game::Game;
use crate::i18n::{Strings, fill, tr};
use crate::theme::Theme;
use crate::ui::app::{MenuPage, Pending, SudokuApp};
use crate::ui::components::{Button, ButtonStyle, segmented};
use crate::ui::liquid;
use crate::ui::solver_settings::check_box;
use gpui::{Context, FontWeight, div, prelude::*, px};
use rand::SeedableRng;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use sudoku_generator::{Generated, GeneratorOptions, generate_training};
use sudoku_solver::{Difficulty, Technique};

/// Searches that run side by side; some techniques are rare.
const MOST_SEARCHES: usize = 4;

impl SudokuApp {
    /// Starts another exercise, or asks what to train.
    pub(crate) fn next_exercise(&mut self, cx: &mut Context<Self>) {
        if self.settings.training.techniques.is_empty() {
            self.open_menu(cx);
            self.set_menu_page(MenuPage::Training, cx);
        } else {
            self.request_exercise(cx);
        }
    }

    /// Searches for a puzzle with one of the chosen techniques.
    pub(crate) fn request_exercise(&mut self, cx: &mut Context<Self>) {
        if self.settings.training.techniques.is_empty() || self.editor.is_some() {
            return;
        }
        self.stop_waiting();
        self.overlay = None;
        self.paused = true;
        self.game.clock.stop();
        self.pending = Some(Pending::Exercise);
        let cancel = Arc::new(AtomicBool::new(false));
        let options = GeneratorOptions {
            // The player decides when to give up.
            max_attempts: usize::MAX,
            ..self.settings.generator(Difficulty::Extreme)
        };
        let cores = std::thread::available_parallelism().map_or(1, usize::from);
        let searches = (cores / 2).clamp(1, MOST_SEARCHES);
        let tasks = (0..searches)
            .map(|_| {
                let (options, cancel) = (options.clone(), cancel.clone());
                let techniques = self.settings.training.techniques.clone();
                let job = cx.background_spawn(async move {
                    let mut rng = rand::rngs::StdRng::from_os_rng();
                    let found = generate_training(&options, &techniques, &mut rng, &cancel);
                    // The first result ends the other searches.
                    found.filter(|_| !cancel.swap(true, Ordering::Relaxed))
                });
                cx.spawn(async move |this, cx| {
                    let found = job.await;
                    let _ = this.update(cx, |this, cx| {
                        if let Some(found) = found
                            && this.pending == Some(Pending::Exercise)
                        {
                            this.load_exercise(found, cx);
                        }
                    });
                })
            })
            .collect();
        self.exercise_search = Some((tasks, cancel));
        cx.notify();
    }

    fn load_exercise(&mut self, generated: Generated, cx: &mut Context<Self>) {
        self.pending = None;
        let training = self.settings.training.clone();
        let mut game = Game::new(generated.puzzle.clone());
        let steps = &generated.rating.steps;
        let first = steps.iter().position(|s| training.techniques.contains(&s.technique));
        let technique = first.map(|i| steps[i].technique);
        game.training = training.techniques;
        if !training.from_givens {
            game.start_exercise(&steps[..first.unwrap_or(0)]);
        }
        self.start_rated(game, generated.rating, cx);
        if let Some(technique) = technique.filter(|_| !training.from_givens) {
            let t = tr(cx);
            self.show_toast(fill(t.toast_exercise, &[&(t.technique)(technique)]), cx);
        }
    }

    pub(crate) fn toggle_trained(&mut self, technique: Technique, cx: &mut Context<Self>) {
        self.update_settings(|s| {
            let chosen = &mut s.training.techniques;
            match chosen.iter().position(|t| *t == technique) {
                Some(i) => {
                    chosen.remove(i);
                }
                None => chosen.push(technique),
            }
        });
        cx.notify();
    }

    /// How to train, the techniques by level, and the button to start.
    pub(super) fn render_menu_training(
        &self,
        theme: &Theme,
        t: &'static Strings,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let training = &self.settings.training;
        let mut modes = segmented(theme);
        for (from_givens, name) in [false, true].into_iter().zip(t.training_modes) {
            modes = modes.child(
                Button::new(("training-mode", u32::from(from_givens)))
                    .label(name)
                    .active(training.from_givens == from_givens)
                    .choice("training-mode", u64::from(from_givens))
                    .grow(true)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.update_settings(|s| s.training.from_givens = from_givens);
                        cx.notify();
                    })),
            );
        }
        let text = t.training_mode_texts[usize::from(training.from_givens)];

        let mut list = div().flex().flex_col();
        let solver = &self.settings.solver;
        for level in Difficulty::ALL {
            let trainable = |t: &Technique| *t != Technique::BruteForce && solver.difficulty(*t) == level;
            let mut techniques = solver.rules.iter().map(|r| r.technique).filter(trainable).peekable();
            if techniques.peek().is_none() {
                continue;
            }
            list = list.child(
                div()
                    .px_2()
                    .pt_3()
                    .pb_1()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.difficulty_text(level))
                    .child((t.difficulty_name)(level)),
            );
            for technique in techniques {
                let chosen = training.techniques.contains(&technique);
                let id = technique as u32;
                list = list.child(
                    div()
                        .id(("train", id))
                        .flex()
                        .items_center()
                        .gap_3()
                        .h(px(32.))
                        .px_2()
                        .rounded_lg()
                        .cursor_pointer()
                        .map(|el| liquid::hover(el, theme.surface_hover, theme))
                        .on_click(cx.listener(move |this, _, _, cx| this.toggle_trained(technique, cx)))
                        .child(check_box(("train-check", id), chosen, theme))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_sm()
                                .text_color(theme.text)
                                .child((t.technique)(technique)),
                        ),
                );
            }
        }
        div()
            .flex()
            .flex_col()
            .child(self.render_menu_subheader(t.training, t, cx))
            .child(modes)
            .child(div().px_2().pt_2().text_xs().text_color(theme.text_muted).child(text))
            .child(div().id("training-list").h(px(340.)).overflow_y_scroll().child(list))
            .child(
                div().pt_3().child(
                    Button::new("start-exercise")
                        .label(t.start_exercise)
                        .style(ButtonStyle::Primary)
                        .full_width()
                        .disabled(training.techniques.is_empty())
                        .on_click(cx.listener(|this, _, _, cx| this.request_exercise(cx))),
                ),
            )
    }
}
