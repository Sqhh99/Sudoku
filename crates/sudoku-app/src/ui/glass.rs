//! Paints the material of liquid glass: a pane with a rounded, thick rim.
//!
//! GPUI cannot bend what is behind an element, so the look of the rim is built
//! from what a bent edge does to light:
//!
//! - The pane is clearer at the rim than in the middle ([`paint_core`]). What
//!   is behind the window gathers there, and text gets the denser part.
//! - The light comes from the top left. The rim shines where it faces the
//!   light and, more faintly, where the light leaves again on the other side;
//!   in between it is dark ([`paint_rim`]).

use crate::theme::Rim;
use gpui::{
    BorderStyle, Bounds, BoxShadow, Corners, Hsla, Path, PathBuilder, Pixels, Window, linear_color_stop,
    linear_gradient, point, px, quad, transparent_black,
};

/// Width of the rim, from the clear edge to the dense middle.
const BEZEL: f32 = 6.;
/// Width of the reflection on the rim.
const GLINT: f32 = 1.25;

/// The denser middle of a pane with these `bounds`.
pub fn paint_core(bounds: Bounds<Pixels>, radii: Corners<Pixels>, fill: Hsla, window: &mut Window) {
    let core = bounds.inset(px(BEZEL));
    let radii = radii.map(|r| (*r - px(BEZEL)).max(px(3.)));
    window.paint_drop_shadows(
        core,
        radii,
        &[BoxShadow::new(px(0.), px(0.), fill).blur_radius(px(BEZEL))],
    );
}

/// The rim of a pane, at `strength` in `0..=1`. Lies inside the `bounds`.
pub fn paint_rim(bounds: Bounds<Pixels>, radii: Corners<Pixels>, rim: &Rim, strength: f32, window: &mut Window) {
    let radii = radii.clamp_radii_for_quad_size(bounds.size);
    let inner = |offset: f32, blur: f32, color: Hsla| {
        BoxShadow::new(px(offset), px(offset), color.opacity(strength))
            .blur_radius(px(blur))
            .inset()
    };
    window.paint_inset_shadows(
        bounds,
        radii,
        &[
            inner(-2., 7., rim.shade),
            inner(2., 6., rim.glow),
            inner(1.75, 1.5, rim.fringe[0]),
            inner(-1.75, 1.5, rim.fringe[1]),
        ],
    );
    // Right inside the hairline.
    let inset = px(1. + GLINT / 2.);
    if let Some(line) = outline(bounds.inset(inset), radii.map(|r| *r - inset)) {
        for (angle, color, reach) in [(135., rim.glint[0], 0.6), (315., rim.glint[1], 0.45)] {
            let color = color.opacity(strength);
            let fading = linear_gradient(
                angle,
                linear_color_stop(color, 0.),
                linear_color_stop(color.opacity(0.), reach),
            );
            window.paint_path(line.clone(), fading);
        }
    }
    window.paint_quad(quad(
        bounds,
        radii,
        transparent_black(),
        px(1.),
        rim.outline.opacity(strength),
        BorderStyle::Solid,
    ));
}

/// A line of [`GLINT`]'s width along a rounded rectangle.
fn outline(b: Bounds<Pixels>, radii: Corners<Pixels>) -> Option<Path> {
    if b.size.width <= px(0.) || b.size.height <= px(0.) {
        return None;
    }
    let r = radii.map(|r| (*r).max(px(0.))).clamp_radii_for_quad_size(b.size);
    let (left, top, right, bottom) = (b.left(), b.top(), b.right(), b.bottom());
    let mut path = PathBuilder::stroke(px(GLINT));
    path.move_to(point(left + r.top_left, top));
    // Clockwise: up to where each corner starts, and round it.
    for (start, end, r) in [
        (
            point(right - r.top_right, top),
            point(right, top + r.top_right),
            r.top_right,
        ),
        (
            point(right, bottom - r.bottom_right),
            point(right - r.bottom_right, bottom),
            r.bottom_right,
        ),
        (
            point(left + r.bottom_left, bottom),
            point(left, bottom - r.bottom_left),
            r.bottom_left,
        ),
        (point(left, top + r.top_left), point(left + r.top_left, top), r.top_left),
    ] {
        path.line_to(start);
        if r > px(0.) {
            path.arc_to(point(r, r), px(0.), false, true, end);
        }
    }
    path.close();
    path.build().ok()
}
