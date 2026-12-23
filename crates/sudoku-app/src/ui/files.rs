//! Opening, copying and saving puzzles in the formats of other programs.

use crate::assets::Icon;
use crate::i18n::{Strings, tr};
use crate::theme::Theme;
use crate::ui::app::SudokuApp;
use crate::ui::components::icon;
use crate::ui::overlays::{menu_row, section_label};
use gpui::{ClipboardItem, Context, PathPromptOptions, div, prelude::*, px};
use std::io::Read;
use std::path::Path;
use sudoku_formats::puzzle_file::{self, FileKind};
use sudoku_formats::text::{self, Format};

/// Puzzle files are tiny; do not read anything that cannot be one.
const MAX_FILE_SIZE: u64 = 16 * 1024 * 1024;

fn read_file(path: &Path) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    let file = std::fs::File::open(path).ok()?;
    file.take(MAX_FILE_SIZE).read_to_end(&mut bytes).ok()?;
    Some(bytes)
}

impl SudokuApp {
    /// Lets the player pick a puzzle file.
    pub(crate) fn open_file(&mut self, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = picked.await else { return };
            let Some(path) = paths.into_iter().next() else { return };
            let bytes = cx.background_spawn(async move { read_file(&path) }).await;
            let _ = this.update(cx, |this, cx| this.load_file(bytes.as_deref(), cx));
        })
        .detach();
    }

    /// Starts the puzzle in a file; `None` if it could not be read.
    pub(crate) fn load_file(&mut self, bytes: Option<&[u8]>, cx: &mut Context<Self>) {
        match bytes.and_then(puzzle_file::read) {
            Some(grid) => {
                self.editor = None;
                self.load_custom(grid, cx);
            }
            None => self.show_toast(tr(cx).toast_bad_file, cx),
        }
    }

    /// Lets the player save the current position to a file.
    pub(crate) fn save_file(&mut self, kind: FileKind, cx: &mut Context<Self>) {
        if self.editor.is_some() || self.game.grid().givens().is_empty() {
            return;
        }
        let folder = dirs::document_dir().or_else(dirs::home_dir).unwrap_or_default();
        let name = format!("sudoku.{}", kind.extension());
        let picked = cx.prompt_for_new_path(&folder, Some(&name));
        let grid = self.game.grid().clone();
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(path))) = picked.await else { return };
            let written = cx
                .background_spawn(async move { std::fs::write(path, puzzle_file::write(&grid, kind, None)) })
                .await;
            let _ = this.update(cx, |this, cx| {
                let t = tr(cx);
                let message = match written {
                    Ok(()) => t.toast_file_saved,
                    Err(_) => t.toast_not_written,
                };
                this.show_toast(message, cx);
            });
        })
        .detach();
    }

    /// Copies the current position as text. A format that shows a step shows
    /// the one previewed on the board, or else the next one.
    pub(crate) fn copy_as(&mut self, format: Format, cx: &mut Context<Self>) {
        let preview = self.preview.as_ref().map(|p| (p.grid.clone(), p.step.clone()));
        let grid = self.game.grid().clone();
        let solver = self.solver();
        let job = cx.background_spawn(async move {
            if format != Format::PencilMarksWithStep {
                return text::write(&grid, format, None);
            }
            match preview {
                Some((grid, step)) => text::write(&grid, format, Some(&step)),
                None => text::write(&grid, format, solver.next_step(&grid).as_ref()),
            }
        });
        cx.spawn(async move |this, cx| {
            let text = job.await;
            let _ = this.update(cx, |this, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(text));
                this.show_toast(tr(cx).toast_copied, cx);
            });
        })
        .detach();
    }

    /// Ways to copy and save the puzzle.
    pub(super) fn render_menu_share(
        &self,
        theme: &Theme,
        t: &'static Strings,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let mut list = div()
            .flex()
            .flex_col()
            .child(self.render_menu_subheader(t.share, t, cx))
            .child(section_label(t.copy_as, theme));
        for (format, name) in Format::ALL.into_iter().zip(t.format_names) {
            list = list.child(
                menu_row(
                    ("copy-as", format as u32),
                    theme,
                    icon(Icon::Copy, px(15.), theme.text_muted),
                    name,
                    "",
                )
                .on_click(cx.listener(move |this, _, _, cx| this.copy_as(format, cx))),
            );
        }
        list = list
            .child(div().h(px(1.)).my_2().bg(theme.border))
            .child(section_label(t.save_as, theme));
        for (kind, name) in FileKind::ALL.into_iter().zip(t.file_names) {
            list = list.child(
                menu_row(
                    ("save-as", kind as u32),
                    theme,
                    icon(Icon::Download, px(15.), theme.text_muted),
                    name,
                    &format!(".{}", kind.extension()),
                )
                .on_click(cx.listener(move |this, _, _, cx| this.save_file(kind, cx))),
            );
        }
        list
    }
}
