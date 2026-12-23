//! Developer tool: scripted offscreen screenshots.
//!
//! Build with `--features snapshot` and run with
//! `SUDOKU_SNAPSHOT="out_dir;cmd,cmd|cmd,cmd|..."`. Each `|`-separated group
//! of commands is executed, then the window is rendered to
//! `out_dir/shot-N.png`. The app quits when the script ends.
//!
//! Commands: `wait`, `now` (capture without settling), `select:<cell>`, `digit:<d>`, `note:<d>`, `hint`,
//! `apply`, `panel:steps|path|stats`, `preview:<i>`, `previewstep:<i>`, `stepgroup:<i>`,
//! `stepfilter:all|advanced|singles`, `pathkey` (toggle), `theme`,
//! `notes`, `menu`, `menupage:new|history|main`, `continue`, `editor`, `overlay:settings|solved`,
//! `settingspage:appearance|gameplay|solver|shortcuts|general`, `resetsettings`, `pause`, `auto`,
//! `fill`, `addselect:<cell>`,
//! `lang:en|ja|zh`, `sidepanel` (toggle), `resize:<w>x<h>`, `color`,
//! `paint:<1-6>`, `paintnote:<cell>.<digit>`, `pairs`, `singles`, `solvenext`,
//! `minimal`, `chrome:windows|mac`, `click:<cell>`, `rclick:<cell>`, `popdigit:<d>`,
//! `move:<x>x<y>` (pointer), `mousedown:<x>x<y>`, `mouseup:<x>x<y>`, `sleep:<ms>`,
//! `wheel:<x>x<y>/<pixels>` (scroll down), `importsettings:<path>`, `technique:<code>` (open in the solver settings),
//! `puzzle:<81 chars>`, `colortheme:<code>`, `effect:solid|frosted|acrylic|liquid`.

use crate::board_style::{BoardPart, StylePart, palette};
use crate::i18n::Language;
use crate::ui::app::{Overlay, Panel, SudokuApp};
use gpui::{
    App, AppContext as _, AsyncApp, Context, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    PlatformInput, ScrollDelta, ScrollEvent, Window, WindowHandle, point, px,
};
use std::time::Duration;

pub fn start(handle: WindowHandle<SudokuApp>, spec: String, cx: &mut App) {
    cx.spawn(async move |cx: &mut AsyncApp| {
        let (dir, script) = spec.split_once(';').unwrap_or((".", ""));
        let _ = std::fs::create_dir_all(dir);
        // Give the generator time to deliver the first puzzle.
        cx.background_executor().timer(Duration::from_millis(1500)).await;
        for (n, group) in script.split('|').enumerate() {
            // `now` captures mid-animation instead of letting things settle.
            let mut settle = Duration::from_millis(600);
            for cmd in group.split(',').filter(|c| !c.is_empty()) {
                if cmd == "wait" {
                    cx.background_executor().timer(Duration::from_millis(1200)).await;
                    continue;
                }
                if cmd == "now" {
                    settle = Duration::ZERO;
                    continue;
                }
                if let Some(ms) = cmd.strip_prefix("sleep:").and_then(|ms| ms.parse().ok()) {
                    cx.background_executor().timer(Duration::from_millis(ms)).await;
                    continue;
                }
                if let Some(event) = pointer_event(cmd) {
                    // Outside of `handle.update`, as the views handle it.
                    let _ = cx.update_window(handle.into(), |_, window, cx| window.dispatch_event(event, cx));
                    cx.background_executor().timer(Duration::from_millis(20)).await;
                    continue;
                }
                let _ = handle.update(cx, |app, window, cx| app.run_command(cmd, window, cx));
                cx.background_executor().timer(Duration::from_millis(150)).await;
            }
            // Let analysis tasks finish and a frame render.
            cx.background_executor().timer(settle).await;
            // Draw explicitly: the display link does not fire while the screen
            // is locked or the window is hidden.
            let _ = cx.update_window(handle.into(), |_, window, cx| {
                window.refresh();
                window.draw(cx).clear(cx);
            });
            let path = format!("{dir}/shot-{n}.png");
            let _ = cx.update_window(handle.into(), |_, window, _| match window.render_to_image() {
                Ok(img) => match img.save(&path) {
                    Ok(()) => eprintln!("snapshot: wrote {path}"),
                    Err(e) => eprintln!("snapshot: {e}"),
                },
                Err(e) => eprintln!("snapshot: render failed: {e}"),
            });
        }
        cx.update(|cx| cx.quit());
    })
    .detach();
}

/// The event for `move`, `mousedown`, `mouseup` or `wheel` at a point in the
/// window.
fn pointer_event(cmd: &str) -> Option<PlatformInput> {
    let (name, at) = cmd.split_once(':')?;
    if !["move", "mousedown", "mouseup", "wheel"].contains(&name) {
        return None;
    }
    let (at, lines) = at.split_once('/').unwrap_or((at, "0"));
    let (x, y) = at.split_once('x')?;
    let position = point(px(x.parse().ok()?), px(y.parse().ok()?));
    let (button, modifiers) = (MouseButton::Left, Modifiers::default());
    Some(match name {
        "mousedown" => PlatformInput::MouseDown(MouseDownEvent {
            button,
            position,
            modifiers,
            click_count: 1,
            first_mouse: false,
        }),
        "mouseup" => PlatformInput::MouseUp(MouseUpEvent {
            button,
            position,
            modifiers,
            click_count: 1,
        }),
        "wheel" => PlatformInput::Scroll(ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(0.), px(-lines.parse::<f32>().ok()?))),
            ..Default::default()
        }),
        _ => PlatformInput::MouseMove(MouseMoveEvent {
            position,
            pressed_button: None,
            modifiers,
        }),
    })
}

impl SudokuApp {
    fn run_command(&mut self, cmd: &str, window: &mut Window, cx: &mut Context<Self>) {
        let (name, arg) = cmd.split_once(':').unwrap_or((cmd, ""));
        let num = || arg.parse::<u8>().unwrap_or(0);
        match name {
            "select" => {
                self.selection = sudoku_core::CellSet::single(num());
                self.cursor = Some(num());
            }
            "addselect" => {
                self.selection.insert(num());
                self.cursor = Some(num());
            }
            "digit" => self.enter_digit(num(), false, cx),
            "note" => self.enter_digit(num(), true, cx),
            "hint" => self.hint(cx),
            "apply" => self.apply_hint(cx),
            "panel" => {
                let panel = match arg {
                    "path" => Panel::Path,
                    "stats" => Panel::Stats,
                    "cell" => Panel::Cell,
                    _ => Panel::Steps,
                };
                self.set_panel(panel, cx);
            }
            "preview" => self.preview_path_step(arg.parse().unwrap_or(0), cx),
            // `previewstep:<i>` previews the i-th step the Steps tab lists.
            "previewstep" => {
                let filter = self.step_filter;
                let step = self.all_steps.value(self.revision).and_then(|steps| {
                    steps
                        .iter()
                        .filter(|s| filter.accepts(s.technique))
                        .nth(arg.parse().unwrap_or(0))
                        .cloned()
                });
                if let Some(step) = step {
                    self.preview_step(step, cx);
                }
            }
            "stepfilter" => {
                let filter = match arg {
                    "advanced" => crate::ui::app::StepFilter::Advanced,
                    "singles" => crate::ui::app::StepFilter::Singles,
                    _ => crate::ui::app::StepFilter::All,
                };
                self.set_step_filter(filter, cx);
            }
            // `stepgroup:<i>` toggles the i-th visible technique group in the Steps tab.
            "stepgroup" => {
                let filter = self.step_filter;
                let idx = arg.parse::<usize>().unwrap_or(0);
                let tech = self.all_steps.value(self.revision).and_then(|steps| {
                    let visible: Vec<_> = steps.iter().filter(|s| filter.accepts(s.technique)).collect();
                    visible
                        .chunk_by(|a, b| a.technique == b.technique)
                        .nth(idx)
                        .map(|g| g[0].technique)
                });
                if let Some(tech) = tech {
                    self.toggle_step_group(tech, cx);
                }
            }
            "pathkey" => self.toggle_path_key_only(cx),
            "theme" => self.toggle_theme(window, cx),
            // Codes as in the settings file.
            "colortheme" => {
                if let Some(color) = crate::theme::ColorTheme::from_code(arg) {
                    self.set_color_theme(color, window, cx);
                }
            }
            "effect" => {
                if let Some(effect) = crate::theme::VisualEffect::from_code(arg) {
                    self.set_visual_effect(effect, window, cx);
                }
            }
            "settingspage" => {
                use crate::ui::app::SettingsPage;
                self.settings_page = match arg {
                    "gameplay" => SettingsPage::Gameplay,
                    "puzzles" => SettingsPage::Puzzles,
                    "board" => SettingsPage::Board,
                    "solver" => SettingsPage::Solver,
                    "shortcuts" => SettingsPage::Shortcuts,
                    "general" => SettingsPage::General,
                    _ => SettingsPage::Appearance,
                };
            }
            "importsettings" => {
                let text = std::fs::read_to_string(arg).unwrap_or_default();
                self.load_settings(&text, window, cx);
            }
            "technique" => self.edited_technique = sudoku_solver::Technique::from_code(arg),
            "resetsettings" => self.reset_settings(window, cx),
            "chrome" => self.windows_chrome = arg == "windows",
            "auto" => self.toggle_auto_candidates(cx),
            "lang" => {
                if let Some(lang) = Language::from_code(arg) {
                    self.set_language(lang, window, cx);
                }
            }
            "sidepanel" => self.toggle_side_panel(cx),
            "color" => self.toggle_color_mode(cx),
            "paint" => self.pick_color(num(), cx),
            "paintnote" => {
                // `paintnote:<cell>.<digit>`
                if let Some((c, d)) = arg
                    .split_once('.')
                    .and_then(|(c, d)| Some((c.parse().ok()?, d.parse().ok()?)))
                {
                    self.paint_candidate(c, d, cx);
                }
            }
            "pairs" => self.toggle_pairs_filter(cx),
            "minimal" => self.toggle_minimal_mode(cx),
            // `click:<cell>` and `rclick:<cell>` simulate minimalist-mode clicks.
            "click" => {
                self.press_cell(
                    &crate::ui::board::CellPress {
                        cell: num(),
                        extend: false,
                    },
                    cx,
                );
                self.release_cell(num(), cx);
            }
            "rclick" => self.secondary_press_cell(num(), cx),
            "popdigit" => self.popup_digit(num(), cx),
            "singles" => self.set_all_singles(cx),
            "solvenext" => self.solve_to_next_technique(cx),
            "resize" => {
                // `resize:1600x1000`
                if let Some((w, h)) = arg
                    .split_once('x')
                    .and_then(|(w, h)| Some((w.parse::<f32>().ok()?, h.parse::<f32>().ok()?)))
                {
                    window.resize(gpui::size(gpui::px(w), gpui::px(h)));
                }
            }
            "notes" => self.toggle_mode(cx),
            "pause" => self.toggle_pause(cx),
            "fill" => self.fill_notes(cx),
            "menu" => self.open_menu(cx),
            // `menupage:new|history|share|training|savepoints|main`
            "menupage" => {
                self.menu_page = match arg {
                    "new" => crate::ui::app::MenuPage::NewGame,
                    "history" => crate::ui::app::MenuPage::History,
                    "share" => crate::ui::app::MenuPage::Share,
                    "training" => crate::ui::app::MenuPage::Training,
                    "print" => crate::ui::app::MenuPage::Print,
                    "savepoints" => crate::ui::app::MenuPage::Savepoints,
                    _ => crate::ui::app::MenuPage::Main,
                }
            }
            "continue" => self.close_menu(cx),
            "editor" => self.start_editor(cx),
            "overlay" => {
                self.overlay = match arg {
                    "settings" => Some(Overlay::Settings),
                    "solved" => Some(Overlay::Solved),
                    _ => None,
                }
            }
            // `train:<code>` adds or removes a technique.
            "train" => {
                if let Some(technique) = sudoku_solver::Technique::from_code(arg) {
                    self.toggle_trained(technique, cx);
                }
            }
            "exercise" => self.request_exercise(cx),
            "savepoint" => self.create_savepoint(cx),
            "restore" => self.restore_savepoint(num().into(), cx),
            "symmetry" => {
                if let Some(symmetry) = sudoku_generator::Symmetry::from_code(arg) {
                    self.set_symmetry(symmetry, cx);
                }
            }
            "patterncell" => self.toggle_pattern_cell(num(), cx),
            // `digitfilter:<0..2>`
            "digitfilter" => {
                let filter = crate::settings::DigitFilter::ALL[usize::from(num()) % 3];
                self.set_digit_filter(filter, cx);
            }
            "symbols" => self.update_board(|b| b.show_symbols = !b.show_symbols, window, cx),
            "boardfont" => self.update_board(|b| b.font = Some(arg.to_string().into()), window, cx),
            // `boardcolor:<part>-<palette index>`, with the parts in order.
            "boardcolor" => {
                if let Some((part, color)) = arg.split_once('-')
                    && let (Ok(part), Ok(color)) = (part.parse::<usize>(), color.parse::<usize>())
                {
                    self.style_part = StylePart::Board(BoardPart::ALL[part]);
                    self.pick_board_color(Some(palette()[color]), window, cx);
                }
            }
            // These write to the given file.
            "picture" => self.write_picture(arg.into(), cx),
            "solutionpdf" => self.write_document(arg.into(), true, cx),
            "booklet" => self.write_booklet(arg.into(), cx),
            "remaining" => self.toggle_remaining_difficulty(cx),
            "openfile" => self.load_file(std::fs::read(arg).ok().as_deref(), cx),
            // `backdoors:cells|candidates`
            "backdoors" => {
                let kind = match arg {
                    "candidates" => sudoku_solver::BackdoorKind::Candidates,
                    _ => sudoku_solver::BackdoorKind::Cells,
                };
                self.search_backdoors(kind, cx);
            }
            "puzzle" => {
                if let Ok(grid) = sudoku_formats::text::read(arg) {
                    self.load_custom_for_snapshot(grid, cx);
                }
            }
            _ => eprintln!("snapshot: unknown command {cmd}"),
        }
        cx.notify();
    }
}
