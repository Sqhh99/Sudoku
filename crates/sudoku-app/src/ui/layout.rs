//! Window chrome: title bar, board column and keypad.

use crate::assets::Icon;
use crate::game::{InputMode, Validity};
use crate::i18n::{Strings, fill, tr};
use crate::settings::DigitFilter;
use crate::theme::Theme;
use crate::ui::app::{PreviewSource, SudokuApp};
use crate::ui::board::{Board, CellPress, Geometry, Reveal};
use crate::ui::components::{
    Button, ButtonStyle, Tooltip, difficulty_label, glass, glass_edge, glass_tinted, icon, status_label, symbol,
};
use crate::ui::liquid;
use crate::ui::motion;
use gpui::{
    Animation, AnimationExt, AnyElement, Context, FontWeight, IntoElement, MouseButton, ParentElement, SpringAnimation,
    Styled, Window, WindowControlArea, div, prelude::*, px, relative, rgb, transparent_black,
};
use std::rc::Rc;
use sudoku_core::CellSet;

const TITLE_BAR_HEIGHT: f32 = 56.;
/// Width of one Windows caption button, as in Windows 11.
const CAPTION_BUTTON_WIDTH: f32 = 46.;
/// Windows 11's close-button red.
const CAPTION_CLOSE_RED: u32 = 0xc42b1c;
const PANEL_WIDTH: f32 = 348.;
/// Keypad height (below the board) at scale 1.
const KEYPAD_HEIGHT: f32 = 132.;
/// Window height at which the keypad is drawn at scale 1; it grows and
/// shrinks with the window from there.
const REFERENCE_HEIGHT: f32 = 860.;
const BANNER_HEIGHT: f32 = 44.;
/// Width of the keypad beside the board, at scale 1.
const SIDE_KEYPAD_WIDTH: f32 = 232.;

/// Narrowest slab that holds a digit and its count, at scale 1.
const SLAB_KEY_WIDTH: f32 = 58.;

/// Where the keypad goes relative to the board.
#[derive(Clone, Copy, PartialEq, Eq)]
enum KeypadPlacement {
    Below,
    Beside,
}

impl SudokuApp {
    pub(crate) fn render_title_bar(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::get(cx).clone();
        let t = tr(cx);
        let liquid = theme.glass.is_some();
        // Empty stretches of the title bar move the window. macOS needs the
        // mouse handler; Windows ignores it and uses the `Drag` hit-test area
        // instead, which also gives double-click to maximize, Snap and the
        // system menu. A drag area never contains buttons: it would take
        // their clicks.
        let drag_region = || {
            div()
                .flex_1()
                .h_full()
                .window_control_area(WindowControlArea::Drag)
                .on_mouse_down(MouseButton::Left, |e, window, _| {
                    if e.click_count >= 2 {
                        window.titlebar_double_click();
                    } else {
                        window.start_window_move();
                    }
                })
        };

        // Centre: difficulty, timer and pause, with a thin progress line below.
        let busy = self.is_busy();
        let status = match self.game.validity() {
            _ if busy || self.editor.is_some() => None,
            Validity::Multiple => Some(status_label(t.badge_multiple, theme.warning).into_any_element()),
            Validity::Invalid => Some(status_label(t.badge_no_solution, theme.danger).into_any_element()),
            Validity::Unique => self
                .game
                .difficulty
                .map(|d| difficulty_label(d, (t.difficulty_name)(d), &theme).into_any_element()),
        };
        let progress = self.game.progress();
        let centre = div()
            .flex()
            .flex_col()
            .items_center()
            .gap_1()
            .when(liquid, |el| {
                glass(el.pl_5().pr_3().pt_0p5().pb_1p5().gap_0().rounded_full(), &theme)
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .children(status)
                    .child(
                        div()
                            .text_base()
                            .font_family("Menlo")
                            .text_color(theme.text_muted)
                            .child(self.game.clock.format()),
                    )
                    .child(
                        Button::new("pause")
                            .icon(if self.paused { Icon::Play } else { Icon::Pause })
                            .tooltip(if self.paused { t.resume_tip } else { t.pause_tip })
                            .disabled(self.editor.is_some() || busy)
                            .on_click(cx.listener(|this, _, _, cx| this.toggle_pause(cx))),
                    ),
            )
            .child(div().w(px(160.)).h(px(2.)).rounded_full().bg(theme.border).child(
                div().h_full().rounded_full().bg(theme.accent).with_spring(
                    "progress",
                    SpringAnimation::new(motion::SNAPPY).to(progress),
                    |d, v: f32| d.w(relative(v.clamp(0.0, 1.0))),
                ),
            ));

        let panel_open = self.settings.panel_open;
        let group = || {
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap_1()
                .when(liquid, |el| glass(el.p_0p5().rounded_full(), &theme))
        };
        let undo = Button::new("undo")
            .icon(Icon::Undo)
            .tooltip(t.undo_tip)
            .disabled(!self.game.can_undo())
            .on_click(cx.listener(|this, _, _, cx| this.undo(cx)));
        let redo = Button::new("redo")
            .icon(Icon::Redo)
            .tooltip(t.redo_tip)
            .disabled(!self.game.can_redo())
            .on_click(cx.listener(|this, _, _, cx| this.redo(cx)));
        // Minimalist mode has no side panel to toggle.
        let panel_toggle = (!self.settings.minimal_mode).then(|| {
            Button::new("toggle-panel")
                .icon(if panel_open {
                    Icon::PanelRightClose
                } else {
                    Icon::PanelRightOpen
                })
                .tooltip(if panel_open { t.hide_panel_tip } else { t.show_panel_tip })
                .active(!panel_open)
                .on_click(cx.listener(|this, _, _, cx| this.toggle_side_panel(cx)))
        });
        let settings = Button::new("settings")
            .icon(Icon::Settings)
            .tooltip(t.settings_tip)
            .on_click(cx.listener(|this, _, _, cx| {
                this.overlay = Some(crate::ui::app::Overlay::Settings);
                cx.notify();
            }));

        // Equal-width sides keep the centre cluster centred in the window.
        let side = || div().flex_1().min_w_0().h_full().flex().items_center();
        let bar = div().h(px(TITLE_BAR_HEIGHT)).flex_none().flex().items_center();
        if self.windows_chrome {
            // Windows: undo, redo and settings on the left; the side-panel
            // toggle on the right, on the panel's side, just before the
            // caption buttons (drawn by `render_caption_buttons`).
            bar.pl_3()
                .child(
                    side()
                        .child(group().child(undo).child(redo).child(settings))
                        .child(drag_region()),
                )
                .child(centre)
                .child(
                    side()
                        .child(drag_region())
                        .children(panel_toggle.map(|toggle| div().flex_none().pr_2().child(group().child(toggle))))
                        .child(div().w(px(CAPTION_BUTTON_WIDTH * 3.)).flex_none()),
                )
        } else {
            // macOS: room for the traffic lights on the left, app buttons on
            // the right.
            bar.pl(px(84.)).pr_4().child(drag_region()).child(centre).child(
                side()
                    .child(drag_region())
                    .child(group().child(undo).child(redo).children(panel_toggle).child(settings)),
            )
        }
    }

    /// The Windows minimize, maximize / restore and close buttons, flush with
    /// the top-right corner. They are drawn as the window's last layer, above
    /// any dialog, like native caption buttons. Each one only marks its
    /// hit-test area: the platform performs the action, so a click handler
    /// here would run it twice.
    pub(crate) fn render_caption_buttons(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = Theme::get(cx);
        let t = tr(cx);
        let active = window.is_window_active();
        // The clear window of liquid glass is too little to see the glyphs on.
        let strip = div()
            .id("caption-buttons")
            .when(theme.glass.is_some(), |el| glass(el.rounded_bl(px(16.)), theme));
        let (max_icon, max_tip) = if window.is_maximized() {
            (Icon::CopyMirrored, t.restore_tip)
        } else {
            (Icon::Square, t.maximize_tip)
        };
        strip
            .absolute()
            .top_0()
            .right_0()
            .h(px(TITLE_BAR_HEIGHT))
            .flex()
            .occlude()
            .child(caption_button(
                "caption-min",
                WindowControlArea::Min,
                Icon::Minus,
                t.minimize_tip,
                active,
                theme,
            ))
            .child(caption_button(
                "caption-max",
                WindowControlArea::Max,
                max_icon,
                max_tip,
                active,
                theme,
            ))
            .child(caption_button(
                "caption-close",
                WindowControlArea::Close,
                Icon::X,
                t.close,
                active,
                theme,
            ))
            .into_any_element()
    }

    pub(crate) fn render_body(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let minimal = self.settings.minimal_mode;
        // Minimalist mode shows the board alone. The panel slides, so it
        // can be partly open.
        let panel = self.panel_fraction(window, cx);
        let viewport = window.viewport_size();
        let side = panel * (PANEL_WIDTH + 24.);
        let base_height = f32::from(viewport.height) - TITLE_BAR_HEIGHT - 40.;
        let width = f32::from(viewport.width) - side - 48.;
        // Pick whichever keypad placement leaves the larger board.
        // The keypad scales with the window so it stays in proportion to the
        // board when the window is zoomed or made full screen.
        let scale = (f32::from(viewport.height) / REFERENCE_HEIGHT).clamp(0.85, 2.0);
        let fixed_banner = self.editor.is_some() || self.preview.is_some();
        let probe_height = base_height - if fixed_banner { BANNER_HEIGHT } else { 0. };
        let probe_below = (probe_height - KEYPAD_HEIGHT * scale - 16.).min(width);
        let probe_beside = probe_height.min(width - SIDE_KEYPAD_WIDTH * scale - 32. * scale);
        let placement = if probe_beside > probe_below + 24. {
            KeypadPlacement::Beside
        } else {
            KeypadPlacement::Below
        };
        // Hints sit in the compact card above a side keypad when it is beside
        // the board, and in the slim banner above the board otherwise.
        let hint_in_banner = minimal || placement == KeypadPlacement::Below;
        let banner = self.render_banner(hint_in_banner, cx);
        let banner_height = if banner.is_some() { BANNER_HEIGHT } else { 0. };
        let height = base_height - banner_height;
        let below = (height - KEYPAD_HEIGHT * scale - 16.).min(width);
        let beside = height.min(width - SIDE_KEYPAD_WIDTH * scale - 32. * scale);
        let board_size = if minimal {
            height.min(width)
        } else if placement == KeypadPlacement::Beside {
            beside
        } else {
            below
        }
        .max(300.);
        let geometry = Geometry::for_size(board_size);

        // Presses on the board, banner or keypad must not reach the root,
        // which deselects on any other click. Only those elements block it,
        // not the space around them.
        let theme = Theme::get(cx).clone();
        let keep_selection = |el: gpui::Div| el.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
        let board_column = div()
            .flex()
            .flex_col()
            .gap_2()
            .children(banner.map(|b| {
                let banner = b.w(px(geometry.size()));
                keep_selection(div().child(liquid::enter(banner, "banner", -6., motion::FAST, &theme)))
            }))
            .child(keep_selection(
                div()
                    .relative()
                    .child(self.render_board(geometry, cx))
                    .children(self.render_popup(geometry, cx)),
            ));
        let play_area = match placement {
            _ if minimal => board_column,
            KeypadPlacement::Below => board_column
                .gap_4()
                .child(keep_selection(div().child(self.render_keypad(
                    geometry.size(),
                    placement,
                    scale,
                    cx,
                )))),
            // The keypad sits centred beside the board.
            KeypadPlacement::Beside => div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(32. * scale))
                .child(board_column)
                .child(keep_selection(div().child(self.render_keypad(
                    SIDE_KEYPAD_WIDTH * scale,
                    placement,
                    scale,
                    cx,
                )))),
        };

        div()
            .flex_1()
            .min_h_0()
            .relative()
            .flex()
            .flex_row()
            .gap_6()
            .px_6()
            .pb_6()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(play_area),
            )
            .children((panel > 0.).then(|| {
                // Pinned to the right edge and clipped, so it slides in from
                // the window's edge; the negative margin eats the row gap
                // while it is narrow.
                div()
                    .w(px(PANEL_WIDTH * panel))
                    .ml(px(-24. * (1. - panel)))
                    .flex_none()
                    .h_full()
                    .flex()
                    .justify_end()
                    .overflow_hidden()
                    .opacity(panel.min(1.).powf(0.5))
                    .child(
                        div()
                            .w(px(PANEL_WIDTH))
                            .flex_none()
                            .h_full()
                            .child(self.render_panel(window, cx)),
                    )
            }))
            .children(
                self.menu_visible()
                    .then(|| self.render_game_menu((panel > 0.).then_some(24. + side), cx)),
            )
    }

    /// Context line above the board while entering a puzzle, previewing a
    /// step, or showing a hint without a side keypad; `None` otherwise so the
    /// board can use the space.
    fn render_banner(&mut self, hint_in_banner: bool, cx: &mut Context<Self>) -> Option<gpui::Div> {
        let theme = Theme::get(cx).clone();
        let t = tr(cx);
        let row = div()
            .h(px(BANNER_HEIGHT - 8.))
            .flex()
            .items_center()
            .gap_2()
            .px_3()
            .rounded(theme.control_radius(px(8.)));
        let row = glass_edge(row, &theme);
        if self.editor.is_some() {
            return Some(
                row.bg(theme.on_window(theme.accent_soft))
                    .child(icon(Icon::SquarePen, px(16.), theme.accent))
                    .child(div().flex_1().text_sm().truncate().child(t.editor_banner))
                    .child(
                        Button::new("editor-cancel")
                            .label(t.cancel)
                            .on_click(cx.listener(|this, _, _, cx| this.cancel_editor(cx))),
                    )
                    .child(
                        Button::new("editor-done")
                            .label(t.done)
                            .icon(Icon::Check)
                            .style(ButtonStyle::Primary)
                            .on_click(cx.listener(|this, _, _, cx| this.finish_editor(cx))),
                    ),
            );
        }
        if hint_in_banner && self.preview.is_none() && (self.hint.is_some() || self.hint_task.is_some()) {
            return Some(self.render_hint_bar(row, &theme, t, cx));
        }
        let preview = self.preview.as_ref()?;
        let can_apply = preview.grid == *self.game.grid();
        let what = match preview.source {
            PreviewSource::Path(i) => fill(t.path_step_label, &[&(i + 1)]),
            PreviewSource::Available => t.available_step.to_string(),
        };
        Some(
            row.bg(theme.on_window(theme.cover_unit))
                .child(icon(Icon::Eye, px(16.), theme.warning))
                .child(div().flex_1().text_sm().truncate().child(fill(t.previewing, &[&what])))
                .children(can_apply.then(|| {
                    Button::new("preview-apply")
                        .label(t.apply)
                        .icon(Icon::Check)
                        .on_click(cx.listener(|this, _, _, cx| this.apply_preview(cx)))
                }))
                .child(
                    Button::new("preview-close")
                        .label(t.back_to_game)
                        .style(ButtonStyle::Subtle)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.preview = None;
                            cx.notify();
                        })),
                ),
        )
    }

    /// Compact hint card shown above the side keypad.
    fn render_hint_card_compact(&self, theme: &Theme, t: &'static Strings, cx: &mut Context<Self>) -> AnyElement {
        let card = div()
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .rounded(theme.card_radius())
            .bg(theme.on_window(theme.accent_soft))
            .map(|el| glass_edge(el, theme))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon(Icon::Lightbulb, px(16.), theme.accent))
                    .child(
                        div().flex_1().text_sm().font_weight(FontWeight::SEMIBOLD).child(
                            self.hint
                                .as_ref()
                                .map(|h| (t.technique)(h.step.technique))
                                .unwrap_or(t.thinking),
                        ),
                    )
                    .children(self.hint.is_some().then(|| {
                        Button::new("bar-dismiss")
                            .icon(Icon::X)
                            .tooltip(t.dismiss)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.hint = None;
                                cx.notify();
                            }))
                    })),
            );
        let Some(hint) = &self.hint else {
            return card.into_any_element();
        };
        match hint.reveal {
            Reveal::Area => card
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.text_muted)
                        .child((t.technique_summary)(hint.step.technique)),
                )
                .child(
                    Button::new("bar-reveal")
                        .icon(Icon::Eye)
                        .label(t.show_pattern)
                        .style(ButtonStyle::Subtle)
                        .full_width()
                        .on_click(cx.listener(|this, _, _, cx| this.hint(cx))),
                )
                .into_any_element(),
            Reveal::Full => card
                .child(
                    div()
                        .text_xs()
                        .font_family("Menlo")
                        .text_color(theme.accent)
                        .child(hint.step.effect()),
                )
                .child(
                    Button::new("bar-apply")
                        .icon(Icon::Check)
                        .label(t.apply)
                        .style(ButtonStyle::Primary)
                        .full_width()
                        .tooltip(t.apply_tip)
                        .on_click(cx.listener(|this, _, _, cx| this.apply_hint(cx))),
                )
                .into_any_element(),
        }
    }

    /// Hint shown as a slim bar above the board (minimalist mode).
    fn render_hint_bar(&self, row: gpui::Div, theme: &Theme, t: &'static Strings, cx: &mut Context<Self>) -> gpui::Div {
        let row = row
            .bg(theme.on_window(theme.accent_soft))
            .child(icon(Icon::Lightbulb, px(16.), theme.accent));
        let Some(hint) = &self.hint else {
            return row.child(div().flex_1().text_sm().child(t.thinking));
        };
        let mut text = div().flex_1().min_w_0().flex().items_center().gap_2().text_sm().child(
            div()
                .flex_none()
                .font_weight(FontWeight::SEMIBOLD)
                .child((t.technique)(hint.step.technique)),
        );
        if hint.reveal == Reveal::Full {
            text = text.child(
                div()
                    .truncate()
                    .font_family("Menlo")
                    .text_xs()
                    .text_color(theme.accent)
                    .child(hint.step.effect()),
            );
        }
        let row =
            row.child(text).child(
                Button::new("bar-dismiss")
                    .icon(Icon::X)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.hint = None;
                        cx.notify();
                    })),
            );
        match hint.reveal {
            Reveal::Area => row.child(
                Button::new("bar-reveal")
                    .icon(Icon::Eye)
                    .label(t.show_pattern)
                    .on_click(cx.listener(|this, _, _, cx| this.hint(cx))),
            ),
            Reveal::Full => row.child(
                Button::new("bar-apply")
                    .icon(Icon::Check)
                    .label(t.apply)
                    .style(ButtonStyle::Primary)
                    .on_click(cx.listener(|this, _, _, cx| this.apply_hint(cx))),
            ),
        }
    }

    /// Minimalist mode's digit pop-up, placed under (or above) its cell.
    fn render_popup(&self, g: Geometry, cx: &mut Context<Self>) -> Option<AnyElement> {
        let popup = self
            .popup
            .filter(|_| self.settings.minimal_mode && !self.menu_visible())?;
        let theme = Theme::get(cx).clone();
        const KEY: f32 = 34.;
        const GAP: f32 = 2.;
        const PAD: f32 = 6.;
        let (w, h) = (5. * KEY + 4. * GAP + 2. * PAD, 2. * KEY + GAP + 2. * PAD);
        let size = g.size();
        let (row, col) = (sudoku_core::row_of(popup.cell), sudoku_core::col_of(popup.cell));
        let centre = g.offset(col) + g.cell / 2.;
        let left = (centre - w / 2.).clamp(4., size - w - 4.);
        let below = g.offset(row) + g.cell + 6.;
        let top = if below + h <= size {
            below
        } else {
            g.offset(row) - h - 6.
        };

        let grid = self.display_grid();
        let notes = self.display_notes();
        // Digits already noted in every selected empty cell are marked.
        let marked = |d: u8| -> bool {
            if popup.notes {
                let empty: Vec<u8> = self.selection.iter().filter(|&c| grid.value(c) == 0).collect();
                !empty.is_empty() && empty.iter().all(|&c| notes[c as usize].contains(d))
            } else {
                grid.value(popup.cell) == d
            }
        };
        let key = |id: (&'static str, u32), content: AnyElement, active: bool| {
            div()
                .id(id)
                .size(px(KEY))
                .flex()
                .items_center()
                .justify_center()
                .rounded_lg()
                .cursor_pointer()
                .when(active, |d| d.bg(theme.accent_soft).text_color(theme.accent))
                .map(|d| liquid::hover_digit(d, theme.surface_hover, &theme))
                .child(content)
        };
        let mut keys = div().flex().flex_wrap().gap(px(GAP)).w(px(5. * KEY + 4. * GAP));
        for d in 1..=9u8 {
            let label = div()
                .text_size(px(if popup.notes { 15. } else { 19. }))
                .font_weight(if popup.notes {
                    FontWeight::NORMAL
                } else {
                    FontWeight::MEDIUM
                })
                .map(|el| match symbol(d, 24., true, &theme) {
                    Some(circle) => el.child(circle),
                    None => el.child(d.to_string()),
                })
                .into_any_element();
            keys = keys.child(
                key(("popup-digit", d as u32), label, marked(d))
                    .on_click(cx.listener(move |this, _, _, cx| this.popup_digit(d, cx))),
            );
        }
        keys = keys.child(
            key(
                ("popup-clear", 0),
                icon(Icon::Eraser, px(16.), theme.text_muted).into_any_element(),
                false,
            )
            .on_click(cx.listener(|this, _, _, cx| this.popup_clear(cx))),
        );
        // Grows out of the cell it belongs to.
        let from_above = top < g.offset(row);
        let shift = if from_above { 6. } else { -6. };
        let id = ("popup-enter", popup.cell as u32 * 2 + popup.notes as u32);
        let keys = div()
            .rounded_xl()
            .shadow_lg()
            .id("digit-popup")
            .w(px(w))
            .h(px(h))
            .p(px(PAD))
            .bg(theme.surface)
            .border_1()
            // Notes pop-ups get an accent outline so the mode is obvious.
            .border_color(if popup.notes { theme.accent } else { theme.border })
            .text_color(theme.text)
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .child(keys);
        Some(if theme.glass.is_some() {
            div()
                .absolute()
                .left(px(left))
                .top(px(top))
                .child(liquid::pour(keys, id, 3. * shift, motion::FAST, &theme))
                .into_any_element()
        } else {
            keys.absolute()
                .left(px(left))
                .with_animation(
                    id,
                    Animation::new(motion::FAST).with_easing(motion::ease_out),
                    move |d, t| d.top(px(top + shift * (1. - t))).opacity(t),
                )
                .into_any_element()
        })
    }

    fn render_board(&mut self, geometry: Geometry, cx: &mut Context<Self>) -> impl IntoElement {
        let on_press = cx.listener(|this, press: &CellPress, _, cx| this.press_cell(press, cx));
        let on_drag = cx.listener(|this, cell: &u8, _, cx| this.drag_to_cell(*cell, cx));
        let on_candidate =
            cx.listener(|this, c: &sudoku_core::Candidate, _, cx| this.paint_candidate(c.cell, c.digit, cx));
        let on_secondary = cx.listener(|this, cell: &u8, _, cx| this.secondary_press_cell(*cell, cx));
        let on_release = cx.listener(|this, cell: &u8, _, cx| this.release_cell(*cell, cx));
        let step = if let Some(p) = &self.preview {
            Some((p.step.clone(), Reveal::Full))
        } else {
            self.hint.as_ref().map(|h| (h.step.clone(), h.reveal))
        };
        // Only rule violations are shown; comparing with the solution would
        // let players test digits until one is not marked.
        let conflicts: CellSet = if self.settings.highlight_conflicts && self.preview.is_none() && self.editor.is_none()
        {
            self.game.conflicts()
        } else {
            CellSet::EMPTY
        };
        Board {
            grid: self.display_grid(),
            notes: self.display_notes(),
            geometry,
            selection: if self.preview.is_some() {
                CellSet::EMPTY
            } else {
                self.selection
            },
            cursor: self.cursor,
            highlight_digit: self.filter_digit,
            filtered: self.filtered_cells(Theme::get(cx)),
            conflicts,
            step,
            hidden: self.menu_visible(),
            colors: if self.preview.is_some() {
                Default::default()
            } else {
                self.game.colors().clone()
            },
            pairs_filter: self.pairs_filter,
            color_mode: self.color_mode && self.preview.is_none(),
            placed: self.placed.filter(|_| self.preview.is_none() && self.editor.is_none()),
            flash: self.flash.filter(|_| self.preview.is_none() && self.editor.is_none()),
            on_press: Rc::new(on_press),
            on_drag: Rc::new(on_drag),
            on_candidate: Rc::new(on_candidate),
            on_secondary: Rc::new(on_secondary),
            on_release: Rc::new(on_release),
        }
    }

    /// The cells that the digit filter marks for the selected digit.
    fn filtered_cells(&self, theme: &Theme) -> Option<(CellSet, gpui::Hsla)> {
        let digit = self.filter_digit.filter(|_| self.editor.is_none())?;
        let grid = self.display_grid();
        let possible = grid.positions(digit);
        match self.settings.digit_filter {
            DigitFilter::Digits => None,
            DigitFilter::Possible => Some((possible, theme.success().opacity(0.28))),
            DigitFilter::Excluded => Some((CellSet::ALL - possible, theme.danger.opacity(0.2))),
        }
    }

    /// Colour swatches shown instead of the digits in colour mode.
    fn render_swatches(
        &mut self,
        beside: bool,
        scale: f32,
        theme: &Theme,
        t: &'static Strings,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let size = 40. * scale;
        let mut grid = if beside {
            div().grid().grid_cols(3).gap_1()
        } else {
            div().flex().gap_1()
        };
        for k in 1..=crate::game::PALETTE_SIZE {
            let active = self.active_color == k;
            grid = grid.child(
                div()
                    .id(("swatch", k as u32))
                    .when(!beside, |d| d.flex_1())
                    .h(px(size + 20.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_xl()
                    .map(|el| glass(el, theme))
                    .cursor_pointer()
                    .map(|el| liquid::hover(el, theme.surface_hover, theme))
                    .on_click(cx.listener(move |this, _, _, cx| this.pick_color(k, cx)))
                    .child(
                        div()
                            .size(px(size))
                            .rounded_full()
                            .bg(theme.paint(k))
                            .when(active, |d| d.border(px(3.)).border_color(theme.text)),
                    ),
            );
        }
        let clear = Button::new("clear-colors")
            .icon(Icon::Eraser)
            .label(t.clear_colors)
            .style(ButtonStyle::Subtle)
            .full_width()
            .disabled(self.game.colors().is_empty())
            .on_click(cx.listener(|this, _, _, cx| this.clear_colors(cx)));
        let clear = glass(div().rounded(theme.control_radius(px(8.))), theme).child(clear);
        div().flex().flex_col().gap_2().child(grid).child(clear)
    }

    fn render_keypad(
        &mut self,
        width: f32,
        placement: KeypadPlacement,
        scale: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = Theme::get(cx).clone();
        let t = tr(cx);
        let beside = placement == KeypadPlacement::Beside;
        let notes = self.mode == InputMode::Notes;

        let show_hint_card = beside && self.preview.is_none() && (self.hint.is_some() || self.hint_task.is_some());
        let hint_card = show_hint_card.then(|| {
            liquid::enter(
                div().child(self.render_hint_card_compact(&theme, t, cx)),
                "hint-card",
                8.,
                motion::FAST,
                &theme,
            )
        });

        // Keypad controls are self-explanatory; no tooltips to cover the board.
        let tool = |id: &'static str, ic: Icon, label: &'static str| {
            Button::new(id).icon(ic).label(label).vertical().grow(true)
        };
        let liquid = theme.glass.is_some();
        let tools = div()
            .flex()
            .items_center()
            .gap_0p5()
            .when(liquid, |el| glass(el.p_0p5().rounded(px(18.)), &theme))
            .child(
                tool("mode-notes", Icon::Pencil, t.mode_notes)
                    .active(notes)
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_mode(cx))),
            )
            .child(tool("erase", Icon::Eraser, t.erase).on_click(cx.listener(|this, _, _, cx| this.erase(cx))))
            .child(
                tool("color", Icon::Palette, t.color)
                    .active(self.color_mode)
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_color_mode(cx))),
            )
            .child(
                tool("pairs", Icon::Funnel, t.pairs)
                    .active(self.pairs_filter)
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_pairs_filter(cx))),
            )
            .child(tool("hint", Icon::Lightbulb, t.hint).on_click(cx.listener(|this, _, _, cx| this.hint(cx))));

        if self.color_mode {
            let swatches = self.render_swatches(beside, scale, &theme, t, cx);
            return div()
                .w(px(width))
                .flex()
                .flex_col()
                .gap(px(if liquid { 8. } else { 12. }))
                .children(hint_card)
                .child(tools)
                .child(swatches);
        }

        // Phone-style numpad beside the board, a single row below it.
        let order: [u8; 9] = if beside {
            [7, 8, 9, 4, 5, 6, 1, 2, 3]
        } else {
            [1, 2, 3, 4, 5, 6, 7, 8, 9]
        };
        // Slabs need some air between them, and a digit has to stay on its own.
        let key_gap = if liquid { 6. } else { 4. };
        let glyph_scale = if liquid && !beside {
            scale.min((width - 8. * key_gap) / 9. / SLAB_KEY_WIDTH)
        } else {
            scale
        };
        let key_height = if beside { 72. } else { 64. } * scale;
        let mut digits = if beside {
            div().grid().grid_cols(3).gap(px(key_gap))
        } else {
            div().flex().gap(px(key_gap))
        };
        // Circles are wider than digits and need the count closer.
        let count_shift = if theme.symbols.is_some() { -8. } else { -14. };
        for d in order {
            let remaining = if self.editor.is_some() {
                9
            } else {
                self.game.remaining(d)
            };
            let done = remaining == 0;
            let active = self.filter_digit == Some(d);
            let color = if active { theme.accent } else { theme.text };
            let key = div()
                .id(("digit", d as u32))
                .when(!beside, |k| k.flex_1())
                .h(px(key_height))
                .flex()
                .items_center()
                .justify_center()
                .map(|k| {
                    let tint = if active { theme.accent_soft } else { transparent_black() };
                    if liquid {
                        glass_tinted(k.rounded(px(18.)), tint, &theme)
                    } else {
                        k.rounded_xl().bg(tint)
                    }
                })
                .cursor_pointer()
                .map(|k| liquid::hover_digit(k, theme.surface_hover, &theme))
                .on_click(cx.listener(move |this, _, _, cx| this.enter_digit(d, false, cx)))
                .child(
                    // Digit with its remaining count as a superscript; it
                    // fades back once all nine are placed.
                    div()
                        .relative()
                        .child(
                            div()
                                .text_size(px(36. * glyph_scale))
                                .line_height(px(40. * glyph_scale))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(color)
                                .map(|el| match symbol(d, 34. * glyph_scale, true, &theme) {
                                    Some(circle) => {
                                        el.child(circle.when(active, |c| c.border(px(3.)).border_color(theme.accent)))
                                    }
                                    None => el
                                        .when_some(theme.board_font.clone(), |el, font| el.font_family(font))
                                        .child(d.to_string()),
                                }),
                        )
                        .when(!done, |w| {
                            w.child(
                                div()
                                    .absolute()
                                    .top(px(-4. * glyph_scale))
                                    .right(px(count_shift * glyph_scale))
                                    .text_size(px(14. * glyph_scale))
                                    .text_color(theme.text_faint)
                                    .child(remaining.to_string()),
                            )
                        })
                        .with_spring(
                            ("digit-done", d as u32),
                            SpringAnimation::new(motion::SNAPPY).to(if done { 1.0 } else { 0.0 }),
                            |w, v: f32| w.opacity(1.0 - 0.7 * v.clamp(0.0, 1.0)),
                        ),
                );
            digits = digits.child(key);
        }

        div()
            .w(px(width))
            .flex()
            .flex_col()
            .gap_3()
            .children(hint_card)
            .child(tools)
            .child(digits)
    }
}

/// One Windows caption button: a glyph that turns brighter on hover, and
/// white on red for close. Glyphs dim while the window is in the background.
fn caption_button(
    id: &'static str,
    area: WindowControlArea,
    glyph: Icon,
    tip: &'static str,
    active_window: bool,
    theme: &Theme,
) -> impl IntoElement {
    let close = area == WindowControlArea::Close;
    let (hover, pressed) = if close {
        let red: gpui::Hsla = rgb(CAPTION_CLOSE_RED).into();
        (red, red.opacity(0.9))
    } else {
        (theme.text.opacity(0.07), theme.text.opacity(0.04))
    };
    let color = if active_window { theme.text } else { theme.text_faint };
    div()
        .id(id)
        .group(id)
        .w(px(CAPTION_BUTTON_WIDTH))
        .h_full()
        .flex()
        .items_center()
        .justify_center()
        .window_control_area(area)
        .hover(move |s| s.bg(hover))
        .active(move |s| s.bg(pressed))
        .tooltip(Tooltip::view(tip))
        .child(
            icon(glyph, px(if close { 16. } else { 14. }), color)
                .when(close, |svg| svg.group_hover(id, |s| s.text_color(gpui::white()))),
        )
}
