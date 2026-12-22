//! Liquid motion, part of the liquid glass effect.
//!
//! Whatever moves here is a [`Blob`]: a rectangle whose edges hang on springs
//! of their own. The edge in front runs ahead and the one behind catches up,
//! so it stretches on the way, gets thinner as it does, and wobbles to rest.
//!
//! - [`hover`] marks a control. The one under the pointer is covered by a drop
//!   of glass that flows from control to control ([`surface`] draws it).
//! - [`marker`] shows which one of several options is chosen.
//! - [`lit`] lets the pointer light up the rim of a slab.
//! - [`pour`] lets a dialog or menu appear.
//!
//! With the other window effects these fall back to plain hover colours and
//! entrances. Without animations the drop is simply where it belongs.

use crate::theme::{Glass, Theme};
use crate::ui::motion::{self, SWING, wobble};
use gpui::{
    AbsoluteLength, Animation, AnimationExt, AnyElement, App, BorderStyle, Bounds, BoxShadow, ContentMask, Corners,
    DispatchPhase, Div, ElementId, Global, HitboxBehavior, Hsla, IntoElement, MouseButton, MouseDownEvent,
    MouseExitEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, Point, SpringConfig, SpringState, Stateful,
    Styled, Window, canvas, div, linear_color_stop, linear_gradient, point, prelude::*, px, quad, size,
    transparent_black,
};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// The edge a blob moves towards.
const LEAD: SpringConfig = SpringConfig::new(430., 27., 1.);
/// The edge it leaves behind.
const TRAIL: SpringConfig = SpringConfig::new(200., 19., 1.);
/// Being pressed, and letting go.
const PRESS: SpringConfig = SpringConfig::new(620., 22., 1.);
/// The light that comes with the pointer.
const LIGHT: SpringConfig = SpringConfig::new(300., 30., 1.);
const FADE: SpringConfig = SpringConfig::new(260., 32., 1.);

/// Farther than this the drop does not flow, but forms anew.
const REACH: f32 = 280.;
/// Radius of the drop between controls.
const BEAD: f32 = 9.;
/// Longest time step, so that a hiccup does not skip the motion.
const MAX_STEP: f32 = 0.05;

const RIPPLE: Duration = Duration::from_millis(620);

// ----------------------------------------------------------------- blob

/// Left, top, right and bottom edge.
type Sides = [f32; 4];

fn sides(b: Bounds<Pixels>) -> Sides {
    [b.left().into(), b.top().into(), b.right().into(), b.bottom().into()]
}

fn bounds([l, t, r, b]: Sides) -> Bounds<Pixels> {
    Bounds::new(point(px(l), px(t)), size(px(r - l), px(b - t)))
}

fn at_rest(position: f32) -> SpringState {
    SpringState { position, velocity: 0. }
}

/// A rectangle that moves like a drop of liquid.
#[derive(Clone, Copy)]
struct Blob {
    edges: [SpringState; 4],
    springs: [SpringConfig; 4],
    /// Where it was sent off.
    origin: Sides,
    target: Sides,
}

impl Blob {
    fn new(at: Sides) -> Self {
        Self {
            edges: at.map(at_rest),
            springs: [LEAD; 4],
            origin: at,
            target: at,
        }
    }

    /// Sends the blob to `target`, from wherever it is.
    fn aim(&mut self, target: Sides) {
        if target == self.target {
            return;
        }
        for (near, far) in [(0, 2), (1, 3)] {
            let travel = target[near] + target[far] - self.edges[near].position - self.edges[far].position;
            (self.springs[near], self.springs[far]) = if travel.abs() < 1. {
                (LEAD, LEAD)
            } else if travel < 0. {
                (LEAD, TRAIL)
            } else {
                (TRAIL, LEAD)
            };
        }
        self.origin = self.edges.map(|e| e.position);
        self.target = target;
    }

    /// Moves along with what it lies on, without any motion of its own.
    fn carry(&mut self, target: Sides) {
        for i in 0..4 {
            let shift = target[i] - self.target[i];
            self.edges[i].position += shift;
            self.origin[i] += shift;
        }
        self.target = target;
    }

    fn settle(&mut self) {
        self.edges = self.target.map(at_rest);
    }

    fn step(&mut self, dt: f32) {
        for i in 0..4 {
            self.edges[i] = self.springs[i].step(self.edges[i], self.target[i], dt);
        }
        if self.is_settled() {
            self.settle();
        }
    }

    fn is_settled(&self) -> bool {
        (0..4).all(|i| self.springs[i].is_settled(self.edges[i], self.target[i], 0.1))
    }

    fn centre(&self) -> (f32, f32) {
        let [l, t, r, b] = self.edges.map(|e| e.position);
        ((l + r) / 2., (t + b) / 2.)
    }

    /// The outline to draw: what is stretched one way gets thinner the other.
    fn shape(&self) -> Sides {
        let [l, t, r, b] = self.edges.map(|e| e.position);
        let [tl, tt, tr, tb] = self.target;
        let (w, h) = ((r - l).max(1.), (b - t).max(1.));
        let stretch = |now: f32, rest: f32| (now / rest.max(1.)).max(1.);
        let thin = |other: f32| other.powf(-0.4).max(0.55);
        let (w, h) = (w * thin(stretch(h, tb - tt)), h * thin(stretch(w, tr - tl)));
        let (x, y) = ((l + r) / 2., (t + b) / 2.);
        [x - w / 2., y - h / 2., x + w / 2., y + h / 2.]
    }

    /// The [`shape`](Self::shape), kept from swinging more than `slack` beyond
    /// where it is going, as if it hit a wall there.
    fn shape_within(&self, slack: f32) -> Sides {
        let [l, t, r, b] = self.shape();
        let [tl, tt, tr, tb] = self.target;
        // An edge still on its way from the other side is beyond as well.
        let [from_l, from_t, from_r, from_b] = self.origin;
        [
            l.max(tl.min(from_l) - slack),
            t.max(tt.min(from_t) - slack),
            r.min(tr.max(from_r) + slack),
            b.min(tb.max(from_b) + slack),
        ]
    }

    /// Corner radius of a `shape` of the blob, if it is `radius` at rest: the
    /// more it stretches, the rounder its ends.
    fn round(&self, [l, t, r, b]: Sides, radius: f32) -> f32 {
        let [tl, tt, tr, tb] = self.target;
        let half = (r - l).min(b - t) / 2.;
        let longer = |now: f32, rest: f32| now / rest.max(1.) - 1.;
        let stretch = longer(r - l, tr - tl).max(longer(b - t, tb - tt));
        let radius = radius.min(half);
        radius + (half - radius) * (stretch * 1.5).clamp(0., 1.)
    }
}

// ---------------------------------------------------------------- state

/// The liquid parts of the app's one window. Changed while painting, hence
/// the cells.
#[derive(Default)]
pub struct Liquid {
    /// Counts painted frames, to notice what was not on screen in the last one.
    frame: Cell<u64>,
    /// The control under the pointer, as found while painting this frame.
    hovered: RefCell<Option<Spot>>,
    drop: RefCell<Droplet>,
    markers: RefCell<HashMap<&'static str, MarkerState>>,
    light: Cell<Light>,
}

impl Global for Liquid {}

/// Where a control is.
#[derive(Clone, Copy)]
struct Spot {
    bounds: Bounds<Pixels>,
    radius: f32,
    /// What it is clipped to, such as a scroll area.
    mask: Bounds<Pixels>,
    strength: f32,
}

struct Droplet {
    blob: Option<Blob>,
    radius: SpringState,
    /// `0` gone, `1` there.
    presence: SpringState,
    /// `0` untouched, `1` pressed flat.
    press: SpringState,
    pressed: bool,
    mask: Option<Bounds<Pixels>>,
    ripples: Vec<Ripple>,
    updated: Option<Instant>,
}

impl Default for Droplet {
    fn default() -> Self {
        Self {
            blob: None,
            radius: at_rest(BEAD),
            presence: at_rest(0.),
            press: at_rest(0.),
            pressed: false,
            mask: None,
            ripples: Vec::new(),
            updated: None,
        }
    }
}

#[derive(Clone, Copy)]
struct Ripple {
    at: Point<Pixels>,
    reach: f32,
    start: Instant,
    mask: Bounds<Pixels>,
}

#[derive(Clone, Copy)]
struct Light {
    x: SpringState,
    y: SpringState,
    strength: SpringState,
}

impl Default for Light {
    fn default() -> Self {
        Self {
            x: at_rest(0.),
            y: at_rest(0.),
            strength: at_rest(0.),
        }
    }
}

struct MarkerState {
    key: u64,
    blob: Blob,
    /// The last frame it was painted in.
    frame: u64,
    updated: Instant,
}

/// Seconds since `updated`, at most [`MAX_STEP`].
fn step_since(updated: Option<Instant>, now: Instant) -> f32 {
    updated.map_or(0., |t| now.saturating_duration_since(t).as_secs_f32().min(MAX_STEP))
}

// ---------------------------------------------------------------- hover

/// The corner radii `el` was given so far.
fn corners_of(el: &mut impl Styled) -> Corners<AbsoluteLength> {
    let radii = &el.style().corner_radii;
    let or_square = |radius: Option<AbsoluteLength>| radius.unwrap_or(px(0.).into());
    Corners {
        top_left: or_square(radii.top_left),
        top_right: or_square(radii.top_right),
        bottom_right: or_square(radii.bottom_right),
        bottom_left: or_square(radii.bottom_left),
    }
}

/// Hover feedback for a control that has its corners set already: the drop
/// with liquid glass, `fill` as the background otherwise.
pub fn hover(mut el: Stateful<Div>, fill: Hsla, theme: &Theme) -> Stateful<Div> {
    if theme.glass.is_none() {
        return el.hover(move |s| s.bg(fill));
    }
    let radius = corners_of(&mut el).top_left;
    el.child(target(radius, 1.))
}

/// Makes the element it is a child of attract the drop, which shows there at
/// `strength` in `0..=1`.
pub fn target(radius: impl Into<AbsoluteLength>, strength: f32) -> impl IntoElement {
    let radius = radius.into();
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |bounds, hitbox, window, cx| {
            if !hitbox.is_hovered(window) {
                return;
            }
            let radius = f32::from(radius.to_pixels(window.rem_size()));
            // The square rows of a list get a drop that fits between their lines.
            let (bounds, radius) = if radius == 0. {
                (bounds.inset(px(3.)), 10.)
            } else {
                (bounds, radius)
            };
            let mask = window.content_mask().bounds;
            cx.global::<Liquid>().hovered.replace(Some(Spot {
                bounds,
                radius,
                mask,
                strength,
            }));
        },
    )
    .absolute()
    .inset_0()
}

/// Draws the drop and keeps everything liquid moving. Goes on top of the
/// window's content, and lets the mouse through.
pub fn surface(theme: &Theme) -> Option<impl IntoElement + use<>> {
    let glass = theme.glass.clone()?;
    Some(
        canvas(
            |_, _, _| {},
            move |_, _, window, cx| {
                listen(window);
                paint_drop(&glass, window, cx);
            },
        )
        .absolute()
        .inset_0(),
    )
}

/// Follows the pointer.
fn listen(window: &mut Window) {
    let view = window.current_view();
    window.on_mouse_event(move |_: &MouseMoveEvent, phase, _, cx| {
        if phase == DispatchPhase::Capture {
            cx.notify(view);
        }
    });
    window.on_mouse_event(move |_: &MouseExitEvent, phase, _, cx| {
        if phase == DispatchPhase::Capture {
            cx.notify(view);
        }
    });
    window.on_mouse_event(move |e: &MouseDownEvent, phase, _, cx| {
        if phase == DispatchPhase::Capture && e.button == MouseButton::Left {
            let still = cx.reduce_motion();
            cx.global::<Liquid>().press(e.position, still);
            cx.notify(view);
        }
    });
    window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
        if phase == DispatchPhase::Capture {
            cx.global::<Liquid>().drop.borrow_mut().pressed = false;
            cx.notify(view);
        }
    });
}

impl Liquid {
    /// The mouse button went down: flattens the drop, and sends out ripples.
    fn press(&self, at: Point<Pixels>, still: bool) {
        let mut drop = self.drop.borrow_mut();
        let (Some(blob), Some(mask)) = (drop.blob, drop.mask) else {
            return;
        };
        if still || drop.presence.position < 0.3 {
            return;
        }
        drop.pressed = true;
        let [l, t, r, b] = blob.target;
        drop.ripples.push(Ripple {
            at,
            reach: ((r - l).max(b - t) * 0.9).clamp(36., 110.),
            start: Instant::now(),
            mask,
        });
    }
}

fn paint_drop(glass: &Glass, window: &mut Window, cx: &mut App) {
    let still = cx.reduce_motion();
    let liquid = cx.global::<Liquid>();
    liquid.frame.set(liquid.frame.get() + 1);
    let now = Instant::now();
    let pointer = window.mouse_position();
    let (x, y) = (f32::from(pointer.x), f32::from(pointer.y));
    let spot = liquid.hovered.take();

    let mut drop = liquid.drop.borrow_mut();
    let drop = &mut *drop;
    let dt = step_since(drop.updated, now);

    // Where to: onto the control, or back to a bead at the pointer.
    let bead = [x - BEAD, y - BEAD, x + BEAD, y + BEAD];
    let aim = spot.map_or(bead, |s| sides(s.bounds));
    let gone = drop.presence.position < 0.02;
    let mut blob = match drop.blob {
        Some(blob) if !gone => blob,
        _ => Blob::new(bead),
    };
    let (cx0, cy0) = blob.centre();
    let (dx, dy) = ((aim[0] + aim[2]) / 2. - cx0, (aim[1] + aim[3]) / 2. - cy0);
    if (dx * dx + dy * dy).sqrt() > REACH {
        blob = Blob::new(bead);
    }
    blob.aim(aim);
    let presence = spot.map_or(0., |s| s.strength);
    let press = if drop.pressed && spot.is_some() { 1. } else { 0. };
    let radius = spot.map_or(BEAD, |s| {
        s.radius
            .min(f32::from(s.bounds.size.width.min(s.bounds.size.height)) / 2.)
    });
    if let Some(s) = spot {
        // On the way between two scroll areas it may be seen in both.
        drop.mask = Some(match drop.mask {
            Some(mask) if !gone && !blob.is_settled() => mask.union(&s.mask),
            _ => s.mask,
        });
    }

    // The light trails the pointer, and goes out when it leaves the window.
    let mut light = liquid.light.get();
    let inside = Bounds::new(Point::default(), window.viewport_size()).contains(&pointer);
    let strength = if inside && !still { 1. } else { 0. };

    if still {
        blob.settle();
        drop.radius = at_rest(radius);
        drop.presence = at_rest(presence);
        drop.press = at_rest(0.);
        drop.ripples.clear();
        light = Light::default();
    } else {
        blob.step(dt);
        drop.radius = LEAD.step(drop.radius, radius, dt);
        drop.presence = FADE.step(drop.presence, presence, dt);
        drop.press = PRESS.step(drop.press, press, dt);
        drop.ripples.retain(|r| now - r.start < RIPPLE);
        if light.strength.position < 0.02 {
            (light.x, light.y) = (at_rest(x), at_rest(y));
        }
        light.x = LIGHT.step(light.x, x, dt);
        light.y = LIGHT.step(light.y, y, dt);
        light.strength = FADE.step(light.strength, strength, dt);
    }
    liquid.light.set(light);

    let moving = !still
        && (!blob.is_settled()
            || !FADE.is_settled(drop.presence, presence, 0.01)
            || !PRESS.is_settled(drop.press, press, 0.01)
            || !LEAD.is_settled(drop.radius, radius, 0.1)
            || !LIGHT.is_settled(light.x, x, 0.3)
            || !LIGHT.is_settled(light.y, y, 0.3)
            || !FADE.is_settled(light.strength, strength, 0.01)
            || !drop.ripples.is_empty());
    drop.blob = Some(blob);
    drop.updated = moving.then_some(now);
    if moving {
        window.request_animation_frame();
    }

    let mask = drop.mask.map(|bounds| ContentMask { bounds });
    for ripple in &drop.ripples {
        window.with_content_mask(Some(ContentMask { bounds: ripple.mask }), |window| {
            paint_ripple(ripple, now, glass, window)
        });
    }
    let presence = drop.presence.position.clamp(0., 1.);
    if presence > 0.01 {
        // Pressed flat: a little smaller all around.
        let [l, t, r, b] = blob.shape();
        let squeeze = drop.press.position * ((r - l).min(b - t) * 0.07).clamp(1.5, 5.);
        let shape = [l + squeeze, t + squeeze, r - squeeze, b - squeeze];
        let (radius, shape) = (blob.round(shape, drop.radius.position), bounds(shape));
        window.with_content_mask(mask, |window| {
            paint_lens(shape, radius, presence, pointer, glass, window)
        });
    }
}

/// A drop of clear glass over what is below.
fn paint_lens(
    shape: Bounds<Pixels>,
    radius: f32,
    presence: f32,
    pointer: Point<Pixels>,
    glass: &Glass,
    window: &mut Window,
) {
    let short = f32::from(shape.size.width.min(shape.size.height));
    let radii = px(radius.clamp(0., short / 2.)).into();
    let [top, bottom] = glass.lens.map(|c| c.opacity(presence));
    window.paint_drop_shadows(
        shape,
        radii,
        &[BoxShadow::new(px(0.), px(2.), glass.cast.opacity(presence)).blur_radius(px(12.))],
    );
    window.paint_quad(quad(
        shape,
        radii,
        linear_gradient(180., linear_color_stop(top, 0.), linear_color_stop(bottom, 1.)),
        px(0.),
        transparent_black(),
        BorderStyle::Solid,
    ));
    // Light gathers under the pointer.
    if shape.contains(&pointer) {
        window.with_content_mask(Some(ContentMask { bounds: shape }), |window| {
            paint_bloom(pointer, short * 0.4, glass.bloom.opacity(presence), window)
        });
    }
    window.paint_inset_shadows(shape, radii, &glass.edge(presence));
}

/// A soft spot of light, of `color` at its centre.
fn paint_bloom(at: Point<Pixels>, blur: f32, color: Hsla, window: &mut Window) {
    // A blurred dot as large as its blur keeps less than half its strength.
    const PEAK: f32 = 0.45;
    let dot = Bounds::centered_at(at, size(px(blur), px(blur)));
    let color = color.alpha((color.a / PEAK).min(1.));
    window.paint_drop_shadows(
        dot,
        px(blur / 2.).into(),
        &[BoxShadow::new(px(0.), px(0.), color).blur_radius(px(blur))],
    );
}

/// Two rings that run outwards, one after the other.
fn paint_ripple(ripple: &Ripple, now: Instant, glass: &Glass, window: &mut Window) {
    let t = (now - ripple.start).as_secs_f32() / RIPPLE.as_secs_f32();
    for (delay, strength) in [(0., 1.), (0.18, 0.55)] {
        let t = ((t - delay) / (1. - delay)).clamp(0., 1.);
        if t == 0. {
            continue;
        }
        let r = ripple.reach * motion::ease_out(t);
        let ring = Bounds::centered_at(ripple.at, size(px(2. * r), px(2. * r)));
        window.paint_quad(quad(
            ring,
            px(r),
            transparent_black(),
            px(1. + 2. * (1. - t)),
            glass.ripple.opacity(strength * (1. - t)),
            BorderStyle::Solid,
        ));
    }
}

// ---------------------------------------------------------------- light

/// The pointer's light on the rim of the slab it is a child of, and in it.
/// Sits below the slab's other children.
pub fn lit<E: Styled>(slab: &mut E, glass: &Glass) -> impl IntoElement + use<E> {
    let corners = corners_of(slab);
    let glass = glass.clone();
    canvas(
        |_, _, _| {},
        move |bounds, _, window, cx| {
            let light = cx.global::<Liquid>().light.get();
            let strength = light.strength.position.clamp(0., 1.);
            let at = point(px(light.x.position), px(light.y.position));
            const REACH: f32 = 150.;
            if strength < 0.02 || !bounds.dilate(px(REACH)).contains(&at) {
                return;
            }
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                paint_bloom(at, 90., glass.bloom.opacity(strength), window)
            });
            let radii = corners
                .to_pixels(window.rem_size())
                .clamp_radii_for_quad_size(bounds.size);
            // Nested windows onto the lit rim make it fade with the distance.
            const STEPS: i32 = 8;
            for i in 1..=STEPS {
                let reach = px(REACH * i as f32 / STEPS as f32);
                let bounds_near = Bounds::centered_at(at, size(reach * 2., reach * 2.));
                window.with_content_mask(Some(ContentMask { bounds: bounds_near }), |window| {
                    window.paint_quad(quad(
                        bounds,
                        radii,
                        transparent_black(),
                        px(1.5),
                        glass.rim_light.opacity(strength / STEPS as f32),
                        BorderStyle::Solid,
                    ));
                });
            }
        },
    )
    .absolute()
    .inset_0()
}

// --------------------------------------------------------------- marker

/// Looks of a marker.
#[derive(Clone, Copy)]
pub struct MarkerStyle {
    pub fill: Hsla,
    pub radius: f32,
    /// Width and colour of the outline.
    pub outline: (f32, Hsla),
    /// How far it may swing beyond its place.
    pub slack: f32,
}

/// One option of a group of which one is chosen.
#[derive(Clone, Copy)]
pub struct Choice {
    /// Names the group, the same for all its options.
    pub group: &'static str,
    /// Tells the options apart.
    pub key: u64,
}

/// Gives the chosen option, with its corners set already, its background. With
/// liquid glass that flows there from the option chosen before.
pub fn marker<E: Styled + ParentElement>(mut el: E, choice: Choice, theme: &Theme) -> E {
    if theme.glass.is_none() {
        return el.bg(theme.accent_soft);
    }
    let radius = corners_of(&mut el).top_left;
    let (fill, line) = (theme.accent_soft, theme.accent.opacity(0.35));
    el.child(
        canvas(
            |_, _, _| {},
            move |bounds, _, window, cx| {
                let style = MarkerStyle {
                    fill,
                    radius: radius.to_pixels(window.rem_size()).into(),
                    outline: (1., line),
                    // Options lie on a track with this much padding.
                    slack: 2.,
                };
                paint_marker(choice, bounds, style, window, cx)
            },
        )
        .absolute()
        .inset_0(),
    )
}

/// Paints the marker of a choice, which belongs at `rest`.
pub fn paint_marker(choice: Choice, rest: Bounds<Pixels>, style: MarkerStyle, window: &mut Window, cx: &mut App) {
    let Choice { group, key } = choice;
    let still = cx.reduce_motion();
    let liquid = cx.global::<Liquid>();
    let (now, frame) = (Instant::now(), liquid.frame.get());
    let target = sides(rest);
    let mut markers = liquid.markers.borrow_mut();
    let marker = markers.entry(group).or_insert_with(|| MarkerState {
        key,
        blob: Blob::new(target),
        frame,
        updated: now,
    });
    if still || frame > marker.frame + 1 {
        // It was not there a moment ago, so there is nowhere to come from.
        marker.blob = Blob::new(target);
    } else if marker.key == key {
        marker.blob.carry(target);
    } else {
        marker.blob.aim(target);
        marker.updated = now;
    }
    marker.key = key;
    marker.frame = frame;
    marker.blob.step(step_since(Some(marker.updated), now));
    marker.updated = now;
    if !marker.blob.is_settled() {
        window.request_animation_frame();
    }

    let shape = marker.blob.shape_within(style.slack);
    let (radius, shape) = (px(marker.blob.round(shape, style.radius)), bounds(shape));
    let (width, color) = style.outline;
    window.paint_quad(quad(shape, radius, style.fill, px(width), color, BorderStyle::Solid));
}

// ----------------------------------------------------------- entrances

/// [`motion::enter`], but with liquid glass it swings into place.
pub fn enter<E>(el: E, id: impl Into<ElementId>, distance: f32, duration: Duration, theme: &Theme) -> AnyElement
where
    E: IntoElement + Styled + 'static,
{
    if theme.glass.is_none() {
        return motion::enter(el, id, distance, duration).into_any_element();
    }
    el.with_animation(id, Animation::new(SWING), move |el, t| {
        el.opacity((t * 5.).min(1.))
            .relative()
            .top(px(2. * distance * (1. - wobble(t, 5.))))
    })
    .into_any_element()
}

/// Lets a dialog, menu or pop-up appear. With liquid glass its surface spreads
/// from a smaller drop and wobbles into shape under the content; otherwise it
/// slides in from `distance` pixels below.
pub fn pour(
    mut el: Stateful<Div>,
    id: impl Into<ElementId>,
    distance: f32,
    duration: Duration,
    theme: &Theme,
) -> AnyElement {
    if theme.glass.is_none() {
        return motion::enter(el, id, distance, duration).into_any_element();
    }
    // The surface moves on its own, so it becomes a layer of its own.
    let mut surface = div();
    let (from, to) = (el.style(), surface.style());
    to.background = from.background.take();
    to.box_shadow = from.box_shadow.take();
    to.corner_radii = from.corner_radii.clone();
    to.border_widths = from.border_widths.clone();
    to.border_color = from.border_color.replace(transparent_black());
    let surface = surface
        .absolute()
        .with_animation("surface", Animation::new(SWING), |surface, t| {
            surface.inset(px(26. * (1. - wobble(t, 5.))))
        });
    div()
        .child(surface)
        .child(el)
        .with_animation(id, Animation::new(SWING), move |d, t| {
            d.opacity((t * 6.).min(1.))
                .relative()
                .top(px(distance * (1. - wobble(t, 6.))))
        })
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1. / 60.;
    const A: Sides = [0., 0., 40., 40.];
    const B: Sides = [100., 0., 140., 40.];

    fn run(blob: &mut Blob, mut each: impl FnMut(&Blob)) -> usize {
        for frame in 0..600 {
            if blob.is_settled() {
                return frame;
            }
            blob.step(FRAME);
            each(blob);
        }
        panic!("the blob never comes to rest");
    }

    #[test]
    fn a_blob_stretches_on_the_way_and_comes_to_rest() {
        for (from, to) in [(A, B), (B, A)] {
            let mut blob = Blob::new(from);
            blob.aim(to);
            let (mut widest, mut thinnest) = (0f32, f32::MAX);
            let frames = run(&mut blob, |blob| {
                let [l, t, r, b] = blob.shape();
                widest = widest.max(r - l);
                thinnest = thinnest.min(b - t);
            });
            assert!(widest > 50., "only {widest} wide");
            assert!((22. ..38.).contains(&thinnest), "{thinnest} thin");
            assert!(frames < 90, "takes {frames} frames");
            assert_eq!(blob.shape(), to);
        }
    }

    #[test]
    fn a_blob_can_be_kept_on_its_track() {
        let mut blob = Blob::new(A);
        blob.aim(B);
        let (mut free, mut kept) = (0f32, 0f32);
        run(&mut blob, |blob| {
            free = free.max(blob.shape()[2]);
            let [l, _, r, _] = blob.shape_within(2.);
            assert!(l >= A[0] - 2. && l <= r);
            kept = kept.max(r);
        });
        assert!(free > B[2] + 4., "swings to {free}");
        assert_eq!(kept, B[2] + 2.);
    }

    #[test]
    fn a_blob_moves_with_what_it_lies_on() {
        let mut blob = Blob::new(A);
        blob.aim(B);
        blob.step(FRAME);
        let before = blob.edges;
        let scrolled = B.map(|v| v + 7.);
        blob.carry(scrolled);
        for (after, before) in blob.edges.iter().zip(before) {
            assert_eq!(after.velocity, before.velocity);
            assert!((after.position - before.position - 7.).abs() < 1e-3);
        }
        run(&mut blob, |_| {});
        assert_eq!(blob.shape(), scrolled);
    }

    /// Turning round half way must not jump.
    #[test]
    fn a_blob_can_change_its_mind() {
        let mut blob = Blob::new(A);
        blob.aim(B);
        (0..6).for_each(|_| blob.step(FRAME));
        let before = blob.edges;
        blob.aim(A);
        assert_eq!(blob.edges, before);
        run(&mut blob, |_| {});
        assert_eq!(blob.shape(), A);
    }
}
