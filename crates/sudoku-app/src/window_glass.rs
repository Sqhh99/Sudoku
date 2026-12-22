//! The system's Liquid Glass as the window's backdrop.
//!
//! GPUI can neither blur nor bend what is behind an element, but macOS 26 and
//! later have a view that does both. One such view fills the window beneath
//! everything GPUI draws. Older systems and other platforms have no such view,
//! and keep the plain blur of the other glass effects.

use crate::theme::Appearance;
use gpui::{App, NativeView, Window};

pub struct WindowGlass {
    element: NativeView,
    #[cfg(target_os = "macos")]
    view: macos::View,
}

impl WindowGlass {
    /// Puts glass behind the window's content, for as long as the returned
    /// value lives. `None` where the system has no Liquid Glass.
    #[cfg(target_os = "macos")]
    pub fn new(window: &mut Window, cx: &mut App) -> Option<Self> {
        let (view, element) = macos::View::attach(window, cx)?;
        // The glass blurs the desktop itself; over the window's own blur it
        // would have nothing left to bend.
        window.set_background_appearance(gpui::WindowBackgroundAppearance::Transparent);
        Some(Self { element, view })
    }

    #[cfg(not(target_os = "macos"))]
    pub fn new(_: &mut Window, _: &mut App) -> Option<Self> {
        None
    }

    /// Follows the app's light or dark appearance, which can differ from the
    /// system's, and the shape of the window.
    #[cfg_attr(not(target_os = "macos"), allow(unused_variables))]
    pub fn sync(&mut self, appearance: Appearance, fullscreen: bool) {
        #[cfg(target_os = "macos")]
        self.view.sync(appearance, fullscreen);
    }

    /// Fills its container with the glass. Whatever lies over it has to
    /// occlude the mouse, or clicks go to the glass.
    pub fn element(&self) -> NativeView {
        self.element.clone()
    }
}

#[cfg(target_os = "macos")]
mod macos {
    use super::*;
    use objc2::{rc::Retained, runtime::AnyClass};
    use objc2_app_kit::{NSAppearance, NSAppearanceCustomization, NSGlassEffectView, NSGlassEffectViewStyle};
    use objc2_foundation::{MainThreadMarker, ns_string};
    use std::ptr::NonNull;

    /// Corner radius of a macOS window with a plain title bar.
    const WINDOW_RADIUS: f64 = 16.;

    pub struct View {
        glass: Retained<NSGlassEffectView>,
        /// What the view was last set to.
        synced: Option<(Appearance, bool)>,
    }

    impl View {
        #[allow(unsafe_code)]
        pub fn attach(window: &mut Window, cx: &mut App) -> Option<(Self, NativeView)> {
            // Using the class where it does not exist would panic.
            AnyClass::get(c"NSGlassEffectView")?;
            let glass = NSGlassEffectView::new(MainThreadMarker::new()?);
            glass.setStyle(NSGlassEffectViewStyle::Regular);
            // SAFETY: The pointer is a live `NSView` (`NSGlassEffectView` is a
            // subclass), just created and so in no view hierarchy. GPUI retains
            // it, and nothing here touches its frame, visibility or superview.
            let element = unsafe { NativeView::new(NonNull::from(&*glass).cast(), window, cx) }.ok()?;
            Some((Self { glass, synced: None }, element))
        }

        pub fn sync(&mut self, appearance: Appearance, fullscreen: bool) {
            if self.synced.replace((appearance, fullscreen)) == Some((appearance, fullscreen)) {
                return;
            }
            // The values of `NSAppearanceNameAqua` and `NSAppearanceNameDarkAqua`.
            let name = match appearance {
                Appearance::Light => ns_string!("NSAppearanceNameAqua"),
                Appearance::Dark => ns_string!("NSAppearanceNameDarkAqua"),
            };
            self.glass.setAppearance(NSAppearance::appearanceNamed(name).as_deref());
            self.glass.setCornerRadius(if fullscreen { 0. } else { WINDOW_RADIUS });
        }
    }
}
