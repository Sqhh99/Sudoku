//! Pictures of the board, and documents to print.

use crate::assets::Icon;
use crate::i18n::{Strings, fill, tr};
use crate::theme::Theme;
use crate::ui::app::{Pending, SudokuApp};
use crate::ui::board::Reveal;
use crate::ui::components::{Button, ButtonStyle, Switch, segmented};
use crate::ui::overlays::section_label;
use gpui::{AsyncApp, Context, Hsla, Rgba, WeakEntity, div, prelude::*, px};
use rand::SeedableRng;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use sudoku_core::Candidate;
use sudoku_generator::{Generated, GeneratorOptions, generate, generate_training};
use sudoku_print::{
    BookletOptions, Entry, PER_PAGE, Palette, Paper, Position, Renderer, booklet, puzzle_page, solution_path,
};
use sudoku_solver::{Difficulty, Technique};

/// Widths of a picture, in pixels.
const PICTURE_SIZES: [u32; 3] = [500, 1000, 2000];
/// Most puzzles of one kind in a booklet.
const MOST_PUZZLES: usize = 40;
/// Threads that generate the puzzles of a booklet.
const MOST_WORKERS: usize = 4;

/// The choices of the page for pictures and documents.
#[derive(Clone, Debug)]
pub struct PrintForm {
    size: u32,
    paper: Paper,
    /// Puzzles per level, and at the end those for training.
    counts: [usize; Difficulty::ALL.len() + 1],
    per_page: usize,
    ratings: bool,
    candidates: bool,
    solutions: bool,
    fold: bool,
}

impl Default for PrintForm {
    fn default() -> Self {
        Self {
            size: 1000,
            paper: Paper::default(),
            counts: [0, 4, 4, 0, 0, 0],
            per_page: 4,
            ratings: true,
            candidates: false,
            solutions: true,
            fold: false,
        }
    }
}

/// `0xrrggbb` of an opaque colour.
fn hex(color: Hsla) -> u32 {
    let Rgba { r, g, b, .. } = color.into();
    [r, g, b]
        .into_iter()
        .fold(0, |hex, v| hex << 8 | (v * 255.0).round() as u32)
}

/// The puzzles for a booklet, in the order of `kinds`. Those that could not be
/// found are missing.
fn generate_all(kinds: &[(GeneratorOptions, Vec<Technique>)], cancel: &AtomicBool) -> Vec<Generated> {
    let next = AtomicUsize::new(0);
    let found = Mutex::new(Vec::new());
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get() / 2);
    std::thread::scope(|scope| {
        for _ in 0..workers.clamp(1, MOST_WORKERS) {
            scope.spawn(|| {
                let mut rng = rand::rngs::StdRng::from_os_rng();
                while let Some((i, (options, techniques))) = {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    kinds.get(i).map(|kind| (i, kind))
                } {
                    let puzzle = if techniques.is_empty() {
                        generate(options, &mut rng, cancel)
                    } else {
                        generate_training(options, techniques, &mut rng, cancel)
                    };
                    if let Some(puzzle) = puzzle {
                        found.lock().expect("no worker panics").push((i, puzzle));
                    }
                }
            });
        }
    });
    let mut found = found.into_inner().expect("no worker panics");
    found.sort_by_key(|(i, _)| *i);
    found.into_iter().map(|(_, puzzle)| puzzle).collect()
}

impl SudokuApp {
    /// Lets the player choose a file and passes it to `then`.
    fn choose_file(
        &mut self,
        name: &str,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, PathBuf, &mut Context<Self>) + 'static,
    ) {
        let folder = dirs::document_dir().or_else(dirs::home_dir).unwrap_or_default();
        let picked = cx.prompt_for_new_path(&folder, Some(name));
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(path))) = picked.await {
                let _ = this.update(cx, |this, cx| then(this, path, cx));
            }
        })
        .detach();
    }

    /// Reports how writing a file went, and shows a document in the system's
    /// viewer, which can print it.
    fn file_written(
        &mut self,
        written: std::io::Result<()>,
        message: String,
        show: Option<&PathBuf>,
        cx: &mut Context<Self>,
    ) {
        match written {
            Ok(()) => {
                self.show_toast(message, cx);
                if let Some(path) = show.filter(|_| self.persists()) {
                    cx.open_with_system(path);
                }
            }
            Err(_) => self.show_toast(tr(cx).toast_not_written, cx),
        }
    }

    /// Writes a picture of the board as it is shown.
    pub(crate) fn write_picture(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let theme = Theme::get(cx);
        let palette = Palette {
            box_lines: hex(theme.board_lines),
            cell_lines: hex(theme.board_thin_lines),
            cell: hex(theme.cell),
            givens: hex(theme.given_text),
            digits: hex(theme.value_text),
            notes: hex(theme.candidate_text),
            symbols: theme.symbols.map(|symbols| symbols.map(hex)),
        };
        let paint = |k: u8| hex(theme.paint(k));
        let (mut cells, mut notes_painted) = (Vec::new(), Vec::new());
        let step = match (&self.preview, &self.hint) {
            (Some(preview), _) => Some(preview.step.clone()),
            (None, Some(hint)) if hint.reveal == Reveal::Full => Some(hint.step.clone()),
            _ => None,
        };
        if self.preview.is_none() {
            let colors = self.game.colors();
            for cell in 0..81u8 {
                let k = colors.cells[usize::from(cell)];
                cells.extend((k != 0).then(|| (cell, paint(k))));
                for digit in 1..=9 {
                    let k = colors.candidate(cell, digit);
                    notes_painted.extend((k != 0).then(|| (Candidate::new(cell, digit), paint(k))));
                }
            }
        }
        let (grid, notes, size) = (self.display_grid(), self.display_notes(), self.print.size);
        let job = cx.background_spawn(async move {
            let position = Position {
                notes: Some(notes),
                step: step.as_ref(),
                cell_colors: cells,
                note_colors: notes_painted,
                ..Position::new(&grid)
            };
            std::fs::write(path, Renderer::default().png(&position, &palette, size))
        });
        cx.spawn(async move |this, cx| {
            let written = job.await;
            let _ = this.update(cx, |this, cx| {
                this.file_written(written, tr(cx).toast_file_saved.into(), None, cx);
            });
        })
        .detach();
    }

    /// Writes a document with the puzzle, or with every step of its solution.
    pub(crate) fn write_document(&mut self, path: PathBuf, solution: bool, cx: &mut Context<Self>) {
        let (t, solver, paper) = (tr(cx), self.solver(), self.print.paper);
        let (puzzle, candidates) = (self.game.grid().puzzle(), self.print.candidates);
        let job = cx.background_spawn(async move {
            let result = solver.solve(&puzzle);
            let title = format!("{} ({})", (t.difficulty_name)(result.difficulty), result.score);
            let pages = if solution {
                solution_path(
                    &title,
                    &puzzle,
                    &result.steps,
                    paper,
                    |step| (t.technique)(step.technique).to_string(),
                    |count| fill(t.singles_count, &[&count]),
                )
            } else {
                let mut position = Position::new(&puzzle);
                if candidates {
                    position = position.with_candidates(None);
                }
                vec![puzzle_page(&title, &position, paper)]
            };
            let written = std::fs::write(&path, Renderer::default().pdf(&pages));
            (written, path)
        });
        cx.spawn(async move |this, cx| {
            let (written, path) = job.await;
            let _ = this.update(cx, |this, cx| {
                this.file_written(written, tr(cx).toast_file_saved.into(), Some(&path), cx);
            });
        })
        .detach();
    }

    /// Generates the puzzles of a booklet and writes it.
    pub(crate) fn write_booklet(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let form = self.print.clone();
        let trained = &self.settings.training.techniques;
        let mut kinds = Vec::new();
        for (level, count) in Difficulty::ALL.into_iter().zip(form.counts) {
            kinds.extend(std::iter::repeat_n((self.settings.generator(level), Vec::new()), count));
        }
        if !trained.is_empty() {
            let options = GeneratorOptions {
                max_attempts: usize::MAX,
                ..self.settings.generator(Difficulty::Extreme)
            };
            let count = form.counts[Difficulty::ALL.len()];
            kinds.extend(std::iter::repeat_n((options, trained.clone()), count));
        }
        if kinds.is_empty() {
            return;
        }
        self.stop_waiting();
        self.paused = true;
        self.game.clock.stop();
        self.pending = Some(Pending::Booklet);
        let t = tr(cx);
        let cancel = Arc::new(AtomicBool::new(false));
        let job = cx.background_spawn({
            let cancel = cancel.clone();
            async move {
                let puzzles = generate_all(&kinds, &cancel);
                if cancel.load(Ordering::Relaxed) || puzzles.is_empty() {
                    return None;
                }
                let entry = |(i, Generated { puzzle, rating, .. }): (usize, Generated)| Entry {
                    grid: puzzle,
                    label: if form.ratings {
                        format!(
                            "{}. {} ({})",
                            i + 1,
                            (t.difficulty_name)(rating.difficulty),
                            rating.score
                        )
                    } else {
                        format!("{}.", i + 1)
                    },
                };
                let entries: Vec<Entry> = puzzles.into_iter().enumerate().map(entry).collect();
                let options = BookletOptions {
                    paper: form.paper,
                    per_page: form.per_page,
                    candidates: form.candidates,
                    solutions: form.solutions.then(|| t.solutions.to_string()),
                    fold: form.fold,
                };
                let pdf = Renderer::default().pdf(&booklet(&entries, &options));
                Some((std::fs::write(&path, pdf), entries.len(), path))
            }
        });
        let task = cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let made = job.await;
            let _ = this.update(cx, |this, cx| {
                if this.pending != Some(Pending::Booklet) {
                    return;
                }
                this.pending = None;
                let t = tr(cx);
                match made {
                    Some((written, count, path)) => {
                        this.file_written(written, fill(t.toast_booklet, &[&count]), Some(&path), cx);
                    }
                    None => this.show_toast(t.toast_no_booklet, cx),
                }
                cx.notify();
            });
        });
        self.search = Some((vec![task], cancel));
        cx.notify();
    }

    pub(super) fn render_menu_print(
        &self,
        theme: &Theme,
        t: &'static Strings,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let form = &self.print;
        let no_puzzle = self.game.grid().givens().is_empty();
        let mut sizes = segmented(theme);
        for size in PICTURE_SIZES {
            sizes = sizes.child(
                Button::new(("picture-size", size))
                    .label(format!("{size} px"))
                    .active(form.size == size)
                    .choice("picture-size", u64::from(size))
                    .grow(true)
                    .on_click(cx.listener(move |this, _, _, cx| this.change_print(|p| p.size = size, cx))),
            );
        }
        let mut papers = segmented(theme);
        for (paper, name) in Paper::ALL.into_iter().zip(["A4", "Letter"]) {
            papers = papers.child(
                Button::new(("paper", paper as u32))
                    .label(name)
                    .active(form.paper == paper)
                    .choice("paper", paper as u64)
                    .grow(true)
                    .on_click(cx.listener(move |this, _, _, cx| this.change_print(|p| p.paper = paper, cx))),
            );
        }
        let mut per_page = segmented(theme);
        for count in PER_PAGE {
            per_page = per_page.child(
                Button::new(("per-page", count))
                    .label(count.to_string())
                    .active(form.per_page == count)
                    .choice("per-page", count as u64)
                    .grow(true)
                    .on_click(cx.listener(move |this, _, _, cx| this.change_print(|p| p.per_page = count, cx))),
            );
        }
        let row = |label: &'static str| {
            div()
                .flex()
                .items_center()
                .gap_2()
                .h(px(36.))
                .px_2()
                .child(div().flex_1().min_w_0().truncate().text_sm().child(label))
        };

        let mut counts = div().flex().flex_col();
        let trained = !self.settings.training.techniques.is_empty();
        let kinds = Difficulty::ALL.map(t.difficulty_name).into_iter().chain([t.training]);
        for (i, (name, count)) in kinds.zip(form.counts).enumerate() {
            let available = i < Difficulty::ALL.len() || trained;
            let count = if available { count } else { 0 };
            let button =
                |id: &'static str, ic: Icon, enabled: bool, change: fn(usize) -> usize, cx: &mut Context<Self>| {
                    Button::new((id, i))
                        .icon(ic)
                        .style(ButtonStyle::Subtle)
                        .disabled(!enabled)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.change_print(|p| p.counts[i] = change(p.counts[i]).min(MOST_PUZZLES), cx);
                        }))
                };
            counts = counts.child(
                row(name)
                    .when(!available, |el| el.text_color(theme.text_faint))
                    .child(button("fewer", Icon::Minus, count > 0, |n| n.saturating_sub(1), cx))
                    .child(div().w(px(24.)).text_center().text_sm().child(count.to_string()))
                    .child(button(
                        "more",
                        Icon::Plus,
                        available && count < MOST_PUZZLES,
                        |n| n + 1,
                        cx,
                    )),
            );
        }
        let switch =
            |id: &'static str, label: &'static str, on: bool, change: fn(&mut PrintForm), cx: &mut Context<Self>| {
                row(label).child(
                    Switch::new(id, on).on_click(cx.listener(move |this, _, _, cx| this.change_print(change, cx))),
                )
            };
        let total: usize = form.counts[..Difficulty::ALL.len()].iter().sum::<usize>()
            + if trained { form.counts[Difficulty::ALL.len()] } else { 0 };
        let document = |id: &'static str, label: &'static str, solution: bool, cx: &mut Context<Self>| {
            Button::new(id)
                .label(label)
                .style(ButtonStyle::Subtle)
                .grow(true)
                .disabled(no_puzzle)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.choose_file("sudoku.pdf", cx, move |this, path, cx| {
                        this.write_document(path, solution, cx)
                    });
                }))
        };
        let content = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(section_label(t.picture, theme))
            .child(sizes)
            .child(
                Button::new("save-picture")
                    .label(t.save_picture)
                    .style(ButtonStyle::Subtle)
                    .full_width()
                    .disabled(no_puzzle)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.choose_file("sudoku.png", cx, |this, path, cx| this.write_picture(path, cx));
                    })),
            )
            .child(section_label(t.document, theme))
            .child(papers)
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(document("print-puzzle", t.this_puzzle, false, cx))
                    .child(document("print-solution", t.print_solution, true, cx)),
            )
            .child(section_label(t.booklet, theme))
            .child(counts)
            .child(row(t.per_page).child(div().w(px(190.)).child(per_page)))
            .child(switch(
                "p-ratings",
                t.print_ratings,
                form.ratings,
                |p| p.ratings = !p.ratings,
                cx,
            ))
            .child(switch(
                "p-cands",
                t.print_candidates,
                form.candidates,
                |p| p.candidates = !p.candidates,
                cx,
            ))
            .child(switch(
                "p-solutions",
                t.print_solutions,
                form.solutions,
                |p| p.solutions = !p.solutions,
                cx,
            ))
            .child(switch("p-fold", t.print_fold, form.fold, |p| p.fold = !p.fold, cx));
        div()
            .flex()
            .flex_col()
            .child(self.render_menu_subheader(t.print, t, cx))
            .child(div().id("print-page").h(px(420.)).overflow_y_scroll().child(content))
            .child(
                div().pt_3().child(
                    Button::new("make-booklet")
                        .label(fill(t.make_booklet, &[&total]))
                        .style(ButtonStyle::Primary)
                        .full_width()
                        .disabled(total == 0)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.choose_file("booklet.pdf", cx, |this, path, cx| this.write_booklet(path, cx));
                        })),
                ),
            )
    }

    fn change_print(&mut self, change: impl FnOnce(&mut PrintForm), cx: &mut Context<Self>) {
        change(&mut self.print);
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn booklets_keep_the_order_and_can_be_cancelled() {
        let options = |level| (GeneratorOptions::new(level), Vec::new());
        let kinds = [Difficulty::Medium, Difficulty::Easy, Difficulty::Medium].map(options);
        let levels: Vec<_> = generate_all(&kinds, &AtomicBool::new(false))
            .into_iter()
            .map(|p| p.rating.difficulty)
            .collect();
        assert_eq!(levels, [Difficulty::Medium, Difficulty::Easy, Difficulty::Medium]);
        assert!(generate_all(&kinds, &AtomicBool::new(true)).is_empty());
    }

    #[test]
    fn colors_become_hexadecimal() {
        assert_eq!(hex(gpui::rgb(0x12ab0f).into()), 0x12ab0f);
    }
}
