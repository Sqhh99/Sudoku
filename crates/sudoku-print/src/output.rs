//! Turning drawings into PNG and PDF files.

use crate::board::{Palette, Position, draw};
use crate::drawing::Drawing;
use flate2::{Compression, write::ZlibEncoder};
use pdf_writer::{Content, Filter, Finish, Pdf, Rect, Ref};
use resvg::tiny_skia::{PathSegment, Pixmap, Point, Transform};
use resvg::usvg::{self, FillRule, Group, Node, Options, Paint, Path, Tree, fontdb::Database};
use std::io::Write as _;
use std::sync::Arc;

/// Writes files; knows the fonts of the system, which take a moment to find.
pub struct Renderer {
    options: Options<'static>,
}

impl Default for Renderer {
    fn default() -> Self {
        let mut fonts = Database::new();
        fonts.load_system_fonts();
        Self {
            options: Options {
                fontdb: Arc::new(fonts),
                ..Options::default()
            },
        }
    }
}

impl Renderer {
    fn parse(&self, drawing: &Drawing) -> Tree {
        Tree::from_str(&drawing.to_svg(), &self.options).expect("our SVG is valid")
    }

    /// A picture of a position, `size` pixels wide.
    pub fn png(&self, position: &Position, palette: &Palette, size: u32) -> Vec<u8> {
        let size = size.clamp(50, 10_000);
        let tree = self.parse(&draw(position, palette, size as f32));
        let mut pixels = Pixmap::new(size, size).expect("the size is not zero");
        resvg::render(&tree, Transform::identity(), &mut pixels.as_mut());
        pixels.encode_png().expect("writing to memory works")
    }

    /// A document with one page per drawing, whose lengths are in points.
    pub fn pdf(&self, pages: &[Drawing]) -> Vec<u8> {
        let mut pdf = Pdf::new();
        let (catalog, tree) = (Ref::new(1), Ref::new(2));
        let page_id = |i: usize| Ref::new(3 + 2 * i as i32);
        let content_id = |i: usize| Ref::new(4 + 2 * i as i32);
        pdf.catalog(catalog).pages(tree);
        pdf.pages(tree)
            .kids((0..pages.len()).map(page_id))
            .count(pages.len() as i32);
        for (i, drawing) in pages.iter().enumerate() {
            let mut page = pdf.page(page_id(i));
            page.parent(tree)
                .media_box(Rect::new(0.0, 0.0, drawing.width, drawing.height))
                .contents(content_id(i));
            page.resources();
            page.finish();

            let mut content = Content::new();
            // PDF counts from the bottom.
            let flip = Transform::from_row(1.0, 0.0, 0.0, -1.0, 0.0, drawing.height);
            write_group(&mut content, self.parse(drawing).root(), flip);
            let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
            encoder.write_all(&content.finish()).expect("writing to memory works");
            let data = encoder.finish().expect("writing to memory works");
            pdf.stream(content_id(i), &data).filter(Filter::FlateDecode);
        }
        pdf.finish()
    }
}

/// Writes the paths of a group; text becomes outlines.
fn write_group(content: &mut Content, group: &Group, page: Transform) {
    for node in group.children() {
        match node {
            Node::Group(group) => write_group(content, group, page),
            Node::Path(path) => write_path(content, path, page),
            Node::Text(text) => write_group(content, text.flattened(), page),
            Node::Image(_) => {}
        }
    }
}

fn write_path(content: &mut Content, path: &Path, page: Transform) {
    let color = |paint: &Paint| match paint {
        Paint::Color(c) => [c.red, c.green, c.blue].map(|v| f32::from(v) / 255.0),
        _ => [0.0; 3],
    };
    let transform = page.pre_concat(path.abs_transform());
    let Some(outline) = path.data().clone().transform(transform) else {
        return;
    };
    // Relative to its start, a digit looks the same everywhere, which makes
    // for much smaller files.
    let start = match outline.segments().next() {
        Some(PathSegment::MoveTo(p)) => round(p),
        _ => return,
    };
    content.save_state();
    content.transform([1.0, 0.0, 0.0, 1.0, start.x, start.y]);
    if let Some(fill) = path.fill() {
        let [r, g, b] = color(fill.paint());
        content.set_fill_rgb(r, g, b);
        write_outline(content, &outline, start);
        match fill.rule() {
            FillRule::NonZero => content.fill_nonzero(),
            FillRule::EvenOdd => content.fill_even_odd(),
        };
    }
    if let Some(stroke) = path.stroke() {
        let [r, g, b] = color(stroke.paint());
        content.set_stroke_rgb(r, g, b);
        content.set_line_width(stroke.width().get());
        content.set_dash_pattern(stroke.dasharray().unwrap_or_default().iter().copied(), 0.0);
        write_outline(content, &outline, start);
        content.stroke();
    }
    content.restore_state();
}

/// Fine enough for any printer, and much shorter to write.
fn round(p: Point) -> Point {
    Point::from_xy((p.x * 100.0).round() / 100.0, (p.y * 100.0).round() / 100.0)
}

fn write_outline(content: &mut Content, outline: &usvg::tiny_skia_path::Path, start: Point) {
    let round = |p: Point| round(p - start);
    let mut at = Point::zero();
    for segment in outline.segments() {
        match segment {
            PathSegment::MoveTo(p) => {
                at = p;
                let p = round(p);
                content.move_to(p.x, p.y);
            }
            PathSegment::LineTo(p) => {
                at = p;
                let p = round(p);
                content.line_to(p.x, p.y);
            }
            PathSegment::QuadTo(c, p) => {
                // PDF only has cubic curves.
                let toward_control = |from: Point| {
                    let part = |from: f32, control: f32| from + (control - from) * 2.0 / 3.0;
                    Point::from_xy(part(from.x, c.x), part(from.y, c.y))
                };
                let (a, b) = (round(toward_control(at)), round(toward_control(p)));
                at = p;
                let p = round(p);
                content.cubic_to(a.x, a.y, b.x, b.y, p.x, p.y);
            }
            PathSegment::CubicTo(a, b, p) => {
                at = p;
                let [a, b, p] = [a, b, p].map(round);
                content.cubic_to(a.x, a.y, b.x, b.y, p.x, p.y);
            }
            PathSegment::Close => {
                content.close_path();
            }
        }
    }
}
