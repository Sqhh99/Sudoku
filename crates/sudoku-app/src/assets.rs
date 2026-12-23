//! Embedded assets and the icon set (Lucide, ISC licence).

use gpui::{AssetSource, Result, SharedString};
use std::borrow::Cow;

macro_rules! icons {
    ($( $variant:ident => $file:literal, )*) => {
        /// Icons bundled with the app.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Icon {
            $( $variant, )*
        }

        impl Icon {
            pub fn path(self) -> SharedString {
                match self {
                    $( Icon::$variant => concat!("icons/", $file, ".svg").into(), )*
                }
            }
        }

        fn load_icon(path: &str) -> Option<&'static [u8]> {
            match path {
                $( concat!("icons/", $file, ".svg") => Some(include_bytes!(concat!("../../../assets/icons/", $file, ".svg"))), )*
                _ => None,
            }
        }

        const ICON_PATHS: &[&str] = &[ $( concat!("icons/", $file, ".svg"), )* ];
    };
}

icons! {
    Bookmark => "bookmark",
    Brush => "brush",
    Brain => "brain",
    Check => "check",
    ChevronDown => "chevron-down",
    ChevronLeft => "chevron-left",
    ChevronRight => "chevron-right",
    ChevronUp => "chevron-up",
    CircleCheck => "circle-check",
    ClipboardPaste => "clipboard-paste",
    Copy => "copy",
    // Lucide `copy` mirrored: the Windows "restore down" glyph.
    CopyMirrored => "copy-mirrored",
    Download => "download",
    Eraser => "eraser",
    Eye => "eye",
    FolderOpen => "folder-open",
    Funnel => "funnel",
    Gauge => "gauge",
    GraduationCap => "graduation-cap",
    Grid => "grid-3x3",
    History => "history",
    Info => "info",
    Keyboard => "keyboard",
    Lightbulb => "lightbulb",
    Minus => "minus",
    Monitor => "monitor",
    Moon => "moon",
    PanelRightClose => "panel-right-close",
    PanelRightOpen => "panel-right-open",
    Palette => "palette",
    Pause => "pause",
    Pencil => "pencil",
    Play => "play",
    Printer => "printer",
    Plus => "plus",
    Redo => "redo-2",
    RotateCcw => "rotate-ccw",
    Route => "route",
    Settings => "settings",
    SearchCheck => "search-check",
    Share => "share",
    SlidersHorizontal => "sliders-horizontal",
    Sparkles => "sparkles",
    SquarePen => "square-pen",
    Timer => "timer",
    Square => "square",
    Sun => "sun",
    TriangleAlert => "triangle-alert",
    Trophy => "trophy",
    Undo => "undo-2",
    ZoomIn => "zoom-in",
    X => "x",
}

/// Serves the embedded files to GPUI.
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        Ok(load_icon(path).map(Cow::Borrowed))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(ICON_PATHS
            .iter()
            .filter(|p| p.starts_with(path))
            .map(|p| (*p).into())
            .collect())
    }
}
