//! Small reusable building blocks: icons, buttons, badges, tooltips.

use crate::assets::Icon;
use crate::theme::Theme;
use crate::ui::glass::{paint_core, paint_rim};
use crate::ui::liquid::{self, Choice};
use crate::ui::motion;
use gpui::{
    AbsoluteLength, AnimationExt, AnyView, App, Bounds, ClickEvent, Context, Corners, ElementId, FontWeight, Hsla,
    Interpolate, IntoElement, ParentElement, Pixels, Render, RenderOnce, SharedString, SpringAnimation, Styled, Svg,
    Window, canvas, div, prelude::*, px, svg,
};
use std::rc::Rc;
use sudoku_solver::Difficulty;

pub type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

pub fn icon(icon: Icon, size: Pixels, color: Hsla) -> Svg {
    svg().path(icon.path()).size(size).flex_none().text_color(color)
}

/// Makes an element that lies directly on the window a slab of liquid glass.
/// Does nothing with the other window effects. Goes after the corner radius
/// and before the content.
pub fn glass<E: Styled + ParentElement>(el: E, theme: &Theme) -> E {
    glass_tinted(el, gpui::transparent_black(), theme)
}

/// [`glass`] with some colour in it.
pub fn glass_tinted<E: Styled + ParentElement>(el: E, tint: Hsla, theme: &Theme) -> E {
    let Some(glass) = &theme.glass else { return el };
    let mut el = el.bg(glass.clear).shadow(glass.shadow.to_vec());
    let fill = theme.on_window(tint).alpha(glass.core.a);
    let core = on_shape(liquid::corners_of(&mut el), move |bounds, radii, window| {
        paint_core(bounds, radii, fill, window)
    });
    glass_edge(el.child(core), theme)
}

/// Only the rim of [`glass`], for things with a fill of their own.
pub fn glass_edge<E: Styled + ParentElement>(mut el: E, theme: &Theme) -> E {
    let Some(glass) = &theme.glass else { return el };
    let rim = glass.rim.clone();
    let rim = on_shape(liquid::corners_of(&mut el), move |bounds, radii, window| {
        paint_rim(bounds, radii, &rim, 1., window)
    });
    let light = liquid::lit(&mut el, glass);
    el.child(rim).child(light)
}

/// Paints on the surface of an element with these corners, below the children
/// that follow.
fn on_shape(
    corners: Corners<AbsoluteLength>,
    paint: impl Fn(Bounds<Pixels>, Corners<Pixels>, &mut Window) + 'static,
) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let radii = corners
                .to_pixels(window.rem_size())
                .clamp_radii_for_quad_size(bounds.size);
            paint(bounds, radii, window)
        },
    )
    .absolute()
    .inset_0()
}

/// A plain text tooltip.
pub struct Tooltip {
    text: SharedString,
}

impl Tooltip {
    pub fn view(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
        let text = text.into();
        move |_, cx| cx.new(|_| Tooltip { text: text.clone() }).into()
    }
}

impl Render for Tooltip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::get(cx);
        div()
            .px_2()
            .py_1()
            .rounded_md()
            .bg(theme.tooltip)
            .border_1()
            .border_color(theme.border)
            .shadow_md()
            .text_xs()
            .text_color(theme.text)
            .child(self.text.clone())
    }
}

/// Visual weight of a [`Button`].
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonStyle {
    /// Transparent until hovered.
    Ghost,
    /// Subtle filled surface.
    Subtle,
    /// Accent-coloured call to action.
    Primary,
}

/// A button with an optional icon and label.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    icon: Option<Icon>,
    label: Option<SharedString>,
    tooltip: Option<SharedString>,
    style: ButtonStyle,
    active: bool,
    disabled: bool,
    full_width: bool,
    grow: bool,
    vertical: bool,
    choice: Option<Choice>,
    on_click: Option<ClickHandler>,
}

impl Button {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            icon: None,
            label: None,
            tooltip: None,
            style: ButtonStyle::Ghost,
            active: false,
            disabled: false,
            full_width: false,
            grow: false,
            vertical: false,
            choice: None,
            on_click: None,
        }
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip = Some(text.into());
        self
    }

    pub fn style(mut self, style: ButtonStyle) -> Self {
        self.style = style;
        self
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    /// Icon above a small label, for tool palettes.
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// Makes it one of several options, of which the active one is chosen.
    pub fn choice(mut self, group: &'static str, key: u64) -> Self {
        self.choice = Some(Choice { group, key });
        self
    }

    /// Share the remaining space of a flex row with sibling buttons.
    pub fn grow(mut self, grow: bool) -> Self {
        self.grow = grow;
        self
    }

    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::get(cx).clone();
        let (bg, fg, hover_bg) = match (self.style, self.active) {
            (ButtonStyle::Primary, _) => (theme.accent, theme.on_accent, theme.accent.opacity(0.88)),
            (_, true) => (theme.accent_soft, theme.accent, theme.accent.opacity(0.2)),
            (ButtonStyle::Subtle, false) => (theme.surface_raised, theme.text, theme.surface_hover),
            (ButtonStyle::Ghost, false) => (gpui::transparent_black(), theme.text_muted, theme.surface_hover),
        };
        let icon_only = self.label.is_none();
        let mut el = div()
            .id(self.id)
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .gap_1p5()
            .h(px(32.))
            .rounded(if self.vertical && theme.glass.is_some() {
                px(16.)
            } else {
                theme.control_radius(px(8.))
            })
            .bg(bg)
            .text_color(fg)
            .text_sm()
            .font_weight(FontWeight::MEDIUM);
        el = if self.vertical {
            el.flex_col().gap_1().h(px(52.)).px_1().text_xs()
        } else if icon_only {
            el.w(px(32.))
        } else {
            el.px_3()
        };
        if self.style == ButtonStyle::Subtle && !self.active {
            el = el.border_1().border_color(theme.border);
        }
        if self.style == ButtonStyle::Primary {
            el = glass_edge(el, &theme);
        }
        if let Some(choice) = self.choice.filter(|_| self.active) {
            el = liquid::marker(el.bg(gpui::transparent_black()), choice, &theme);
        }
        if self.full_width {
            el = el.w_full();
        }
        if self.grow {
            el = el.flex_1();
        }
        if let Some(i) = self.icon {
            el = el.child(icon(i, px(if self.vertical { 18. } else { 16. }), fg));
        }
        if let Some(label) = self.label {
            // Long translations shorten with an ellipsis instead of spilling out.
            el = el.child(div().min_w_0().truncate().child(label));
        }
        if self.disabled {
            el = el.opacity(0.4);
        } else {
            el = liquid::hover(el.cursor_pointer(), hover_bg, &theme);
            if let Some(handler) = self.on_click {
                el = el.on_click(move |e, w, cx| handler(e, w, cx));
            }
        }
        if let Some(tip) = self.tooltip {
            el = el.tooltip(Tooltip::view(tip));
        }
        el
    }
}

/// Small rounded label, e.g. a difficulty.
pub fn badge(text: impl Into<SharedString>, color: Hsla) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_1p5()
        .px_2()
        .py_0p5()
        .rounded_full()
        .bg(color.opacity(0.14))
        .text_color(color)
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .child(div().size(px(6.)).rounded_full().bg(color))
        .child(text.into())
}

/// A keyboard key cap.
pub fn kbd(text: impl Into<SharedString>, theme: &Theme) -> impl IntoElement {
    div()
        .px_1p5()
        .py_0p5()
        .rounded_md()
        .border_1()
        .border_color(theme.border)
        .bg(theme.surface_raised)
        .text_xs()
        .font_family("Menlo")
        .text_color(theme.text_muted)
        .child(text.into())
}

/// Uppercase caption above a group of controls.
pub fn caption(text: impl Into<SharedString>, theme: &Theme) -> impl IntoElement {
    div()
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme.text_faint)
        .child(text.into().to_uppercase())
}

/// A rounded surface with a border.
pub fn card(theme: &Theme) -> gpui::Div {
    div()
        .rounded(theme.card_radius())
        .bg(theme.surface)
        .border_1()
        .border_color(theme.border)
}

/// A coloured dot and text without a background, for quiet status labels.
pub fn status_label(text: impl Into<SharedString>, color: Hsla) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_1p5()
        .text_sm()
        .font_weight(FontWeight::MEDIUM)
        .text_color(color)
        .child(div().size(px(7.)).rounded_full().bg(color))
        .child(text.into())
}

/// Five rising bars, filled up to the level: a difficulty at a glance.
pub fn difficulty_meter(difficulty: Difficulty, theme: &Theme) -> gpui::Div {
    let level = Difficulty::ALL.iter().position(|d| *d == difficulty).unwrap_or(0);
    let color = theme.difficulty(difficulty);
    let mut meter = div().flex_none().flex().items_end().gap(px(1.5)).h(px(12.));
    for i in 0..Difficulty::ALL.len() {
        meter = meter.child(
            div()
                .w(px(3.))
                .h(px(4. + 2. * i as f32))
                .rounded(px(1.))
                .bg(if i <= level { color } else { theme.border }),
        );
    }
    meter
}

/// A difficulty's meter and name without a background, for the title bar
/// and the game menu.
pub fn difficulty_label(difficulty: Difficulty, name: &'static str, theme: &Theme) -> gpui::Div {
    div()
        .flex()
        .items_center()
        .gap_1p5()
        .child(difficulty_meter(difficulty, theme))
        .child(
            div()
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.text_muted)
                .child(name),
        )
}

/// A difficulty as a small tinted tag, for cards.
pub fn difficulty_tag(difficulty: Difficulty, name: &'static str, theme: &Theme) -> gpui::Div {
    let color = theme.difficulty(difficulty);
    div()
        .flex_none()
        .px_1p5()
        .py(px(1.))
        .rounded_md()
        .bg(color.opacity(0.14))
        .text_color(theme.difficulty_text(difficulty))
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .child(name)
}

/// An on/off switch.
#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    on: bool,
    on_click: Option<ClickHandler>,
}

impl Switch {
    pub fn new(id: impl Into<ElementId>, on: bool) -> Self {
        Self {
            id: id.into(),
            on,
            on_click: None,
        }
    }

    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Switch {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::get(cx);
        let (off, on) = (theme.border, theme.accent);
        // A liquid knob gets longer on its way.
        let stretch = if theme.glass.is_some() { 9. } else { 0. };
        let mut track = div()
            .id("track")
            .flex_none()
            .w(px(38.))
            .h(px(22.))
            .p(px(2.))
            .flex()
            .rounded_full()
            .cursor_pointer();
        if let Some(handler) = self.on_click {
            track = track.on_click(move |e, w, cx| handler(e, w, cx));
        }
        // The knob slides across and the track blends to the accent colour.
        track.with_spring(
            self.id,
            SpringAnimation::new(motion::SNAPPY).to(if self.on { 1.0 } else { 0.0 }),
            move |track, v: f32| {
                let longer = stretch * (v.clamp(0., 1.) * std::f32::consts::PI).sin();
                track.bg(Hsla::interpolate(off, on, v.clamp(0.0, 1.0))).child(
                    div()
                        .relative()
                        .left(px(16. * v - longer / 2.))
                        .flex_none()
                        .w(px(18. + longer))
                        .h(px(18.))
                        .rounded_full()
                        .bg(gpui::white())
                        .shadow_sm(),
                )
            },
        )
    }
}

/// A row of mutually exclusive options.
pub fn segmented(theme: &Theme) -> gpui::Div {
    div()
        .flex()
        .p_0p5()
        .gap_0p5()
        .rounded(theme.control_radius(px(8.)))
        .bg(theme.surface_raised)
        .border_1()
        .border_color(theme.border)
}

/// What stands for `digit`: its colour as a circle if the player wants
/// colours, else nothing. `label` writes the digit into the circle.
pub fn symbol(digit: u8, size: f32, label: bool, theme: &Theme) -> Option<gpui::Div> {
    let color = theme.symbols?[usize::from(digit.clamp(1, 9) - 1)];
    Some(
        div()
            .size(px(size))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(color)
            .when(label, |el| {
                el.text_size(px(size * 0.5))
                    .line_height(px(size))
                    .text_color(Theme::text_on(color))
                    .child(digit.to_string())
            }),
    )
}
