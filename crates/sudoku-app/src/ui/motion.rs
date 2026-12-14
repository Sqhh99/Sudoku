//! Shared motion vocabulary: durations, easings, springs and small helpers
//! for entrance animations.
//!
//! Every animation goes through GPUI's animation elements, which honour
//! [`App::reduce_motion`](gpui::App::reduce_motion) (set from the
//! "Animations" preference), so turning motion off needs no special cases.

use gpui::{Animation, AnimationExt, ElementId, IntoElement, SpringConfig, Styled, ease_out_quint, px};
use std::time::Duration;

/// Small things: pop-ups, digits, fades.
pub const FAST: Duration = Duration::from_millis(150);
/// Dialogs and cards entering.
pub const NORMAL: Duration = Duration::from_millis(240);
/// Side panel opening or closing.
pub const PANEL: Duration = Duration::from_millis(260);

/// A quick, slightly springy motion for things that follow the pointer
/// (selection, switch knobs, progress).
pub const SNAPPY: SpringConfig = SpringConfig::new(520.0, 38.0, 1.0);

/// Ease-out curve used by entrance animations.
pub fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(4)
}

/// Ease-out with a small overshoot, for things that "land".
pub fn ease_out_back(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

/// Fades an element in while it slides `distance` pixels into place
/// (positive: from below). Plays once each time the element appears.
pub fn enter<E>(el: E, id: impl Into<ElementId>, distance: f32, duration: Duration) -> impl IntoElement
where
    E: IntoElement + Styled + 'static,
{
    el.with_animation(
        id,
        Animation::new(duration).with_easing(ease_out_quint()),
        move |el, t| el.opacity(t).relative().top(px(distance * (1.0 - t))),
    )
}

/// Fades an element in. Plays once each time the element appears.
pub fn fade_in<E>(el: E, id: impl Into<ElementId>, duration: Duration) -> impl IntoElement
where
    E: IntoElement + Styled + 'static,
{
    el.with_animation(id, Animation::new(duration).with_easing(ease_out), |el, t| {
        el.opacity(t)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easings_start_at_zero_and_end_at_one() {
        for f in [ease_out, ease_out_back] {
            assert!(f(0.0).abs() < 1e-5);
            assert!((f(1.0) - 1.0).abs() < 1e-5);
        }
        // The overshoot goes past the target before settling.
        assert!((0..100).map(|i| ease_out_back(i as f32 / 100.0)).any(|v| v > 1.0));
    }
}
