//! A page or picture made of simple shapes, kept as SVG.

use std::fmt::Write as _;

/// Paper sizes, upright.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Paper {
    #[default]
    A4,
    Letter,
}

impl Paper {
    pub const ALL: [Paper; 2] = [Self::A4, Self::Letter];

    /// Width and height in points.
    pub fn size(self) -> (f32, f32) {
        match self {
            Self::A4 => (595.0, 842.0),
            Self::Letter => (612.0, 792.0),
        }
    }
}

/// Where a text is relative to its position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Anchor {
    Start,
    Middle,
}

/// How a text looks.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Text {
    pub size: f32,
    pub color: u32,
    pub bold: bool,
    pub anchor: Anchor,
}

/// A page or picture. Colours are `0xrrggbb`; there is no transparency.
#[derive(Clone, Debug)]
pub struct Drawing {
    pub width: f32,
    pub height: f32,
    body: String,
}

/// Height of capitals and digits as a share of the text size.
const CAP_HEIGHT: f32 = 0.716;

impl Drawing {
    pub(crate) fn new(width: f32, height: f32) -> Self {
        Self {
            width,
            height,
            body: String::new(),
        }
    }

    pub(crate) fn push(&mut self, element: std::fmt::Arguments) {
        // Writing to a string cannot fail.
        let _ = self.body.write_fmt(element);
        self.body.push('\n');
    }

    pub(crate) fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: u32) {
        self.push(format_args!(
            r##"<rect x="{x:.2}" y="{y:.2}" width="{w:.2}" height="{h:.2}" fill="#{color:06x}"/>"##
        ));
    }

    pub(crate) fn circle(&mut self, x: f32, y: f32, r: f32, color: u32) {
        self.push(format_args!(
            r##"<circle cx="{x:.2}" cy="{y:.2}" r="{r:.2}" fill="#{color:06x}"/>"##
        ));
    }

    /// Text whose digits are centred at height `y`.
    pub(crate) fn centered(&mut self, x: f32, y: f32, text: &str, style: Text) {
        self.text(x, y + style.size * CAP_HEIGHT / 2.0, text, style);
    }

    /// Text on the baseline `y`.
    pub(crate) fn text(&mut self, x: f32, y: f32, text: &str, style: Text) {
        let Text { size, color, .. } = style;
        let weight = if style.bold { "bold" } else { "normal" };
        let anchor = match style.anchor {
            Anchor::Start => "start",
            Anchor::Middle => "middle",
        };
        let text = text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        self.push(format_args!(
            r##"<text x="{x:.2}" y="{y:.2}" font-size="{size:.2}" font-weight="{weight}" text-anchor="{anchor}" fill="#{color:06x}">{text}</text>"##
        ));
    }

    /// Puts `other` into this drawing.
    pub(crate) fn place(&mut self, other: &Drawing, x: f32, y: f32) {
        let body = &other.body;
        self.push(format_args!(r#"<g transform="translate({x:.2} {y:.2})">{body}</g>"#));
    }

    pub fn to_svg(&self) -> String {
        let Self { width, height, body } = self;
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}" font-family="Helvetica, Arial, Liberation Sans, sans-serif">
{body}</svg>
"#
        )
    }
}
