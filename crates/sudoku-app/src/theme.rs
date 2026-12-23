//! Colour themes, each in light and dark, and window materials.

use crate::board_style::{BoardPart, BoardStyle};
use gpui::{
    App, BoxShadow, Global, Hsla, Pixels, Rgba, SharedString, WindowAppearance, WindowBackgroundAppearance, px, rgb,
};
use sudoku_solver::{Difficulty, Role};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Appearance {
    Light,
    Dark,
}

impl Appearance {
    pub fn from_window(appearance: WindowAppearance) -> Self {
        match appearance {
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Self::Dark,
            _ => Self::Light,
        }
    }

    pub fn toggled(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }
}

/// A family of colours. Each has a light and a dark palette, so the choice is
/// independent of [`Appearance`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColorTheme {
    #[default]
    Indigo,
    Ocean,
    Forest,
    Plum,
    Sepia,
    Nord,
    Solarized,
    Graphite,
}

impl ColorTheme {
    /// In the order of the settings page and of
    /// [`Strings::color_theme_names`](crate::i18n::Strings::color_theme_names).
    pub const ALL: [ColorTheme; 8] = [
        Self::Indigo,
        Self::Ocean,
        Self::Forest,
        Self::Plum,
        Self::Sepia,
        Self::Nord,
        Self::Solarized,
        Self::Graphite,
    ];

    /// Name in the settings file.
    pub fn code(self) -> &'static str {
        match self {
            Self::Indigo => "indigo",
            Self::Ocean => "ocean",
            Self::Forest => "forest",
            Self::Plum => "plum",
            Self::Sepia => "sepia",
            Self::Nord => "nord",
            Self::Solarized => "solarized",
            Self::Graphite => "graphite",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.code() == code)
    }

    fn palette(self, appearance: Appearance) -> &'static Palette {
        let (light, dark) = match self {
            Self::Indigo => (&INDIGO_LIGHT, &INDIGO_DARK),
            Self::Ocean => (&OCEAN_LIGHT, &OCEAN_DARK),
            Self::Forest => (&FOREST_LIGHT, &FOREST_DARK),
            Self::Plum => (&PLUM_LIGHT, &PLUM_DARK),
            Self::Sepia => (&SEPIA_LIGHT, &SEPIA_DARK),
            Self::Nord => (&NORD_LIGHT, &NORD_DARK),
            Self::Solarized => (&SOLARIZED_LIGHT, &SOLARIZED_DARK),
            Self::Graphite => (&GRAPHITE_LIGHT, &GRAPHITE_DARK),
        };
        match appearance {
            Appearance::Light => light,
            Appearance::Dark => dark,
        }
    }
}

/// What the window is made of. The glass effects show whatever is behind the
/// window, blurred; the board, dialogs and pop-ups stay opaque, since GPUI
/// cannot blur the window's own content behind them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VisualEffect {
    #[default]
    Solid,
    /// Neutral and fairly clear.
    Frosted,
    /// Denser and tinted with the accent colour.
    Acrylic,
    /// A clear window with controls on shiny slabs of glass. The window itself
    /// is the system's Liquid Glass where there is one, see
    /// [`WindowGlass`](crate::window_glass::WindowGlass).
    Liquid,
}

impl VisualEffect {
    pub const ALL: [VisualEffect; 4] = [Self::Solid, Self::Frosted, Self::Acrylic, Self::Liquid];

    /// Name in the settings file.
    pub fn code(self) -> &'static str {
        match self {
            Self::Solid => "solid",
            Self::Frosted => "frosted",
            Self::Acrylic => "acrylic",
            Self::Liquid => "liquid",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|e| e.code() == code)
    }

    pub fn is_glass(self) -> bool {
        self != Self::Solid
    }

    pub fn window_background(self) -> WindowBackgroundAppearance {
        if self.is_glass() {
            WindowBackgroundAppearance::Blurred
        } else {
            WindowBackgroundAppearance::Opaque
        }
    }
}

/// The colours that differ between themes; [`Theme`] derives the rest.
struct Palette {
    background: u32,
    surface: u32,
    surface_raised: u32,
    surface_hover: u32,
    border: u32,
    /// Also the colour of the givens.
    text: u32,
    text_muted: u32,
    text_faint: u32,
    /// Also the colour of the player's digits, so it must not look like the
    /// red of a wrong one.
    accent: u32,
    on_accent: u32,
    board_lines: u32,
    board_thin_lines: u32,
    cell: u32,
    cell_peer: u32,
    cell_same_digit: u32,
    candidate_text: u32,
}

const INDIGO_LIGHT: Palette = Palette {
    background: 0xf3f4f8,
    surface: 0xffffff,
    surface_raised: 0xf8f9fc,
    surface_hover: 0xeef0f6,
    border: 0xe3e6ee,
    text: 0x161a26,
    text_muted: 0x5f677a,
    text_faint: 0x9aa1b2,
    accent: 0x5b5bd6,
    on_accent: 0xffffff,
    board_lines: 0x2b3040,
    board_thin_lines: 0xc4c8d4,
    cell: 0xffffff,
    cell_peer: 0xeef0fb,
    cell_same_digit: 0xdcdcf8,
    candidate_text: 0x7a8296,
};
const INDIGO_DARK: Palette = Palette {
    background: 0x0d0f14,
    surface: 0x161921,
    surface_raised: 0x1c2029,
    surface_hover: 0x252a35,
    border: 0x2a2f3b,
    text: 0xe8eaf0,
    text_muted: 0x99a1b3,
    text_faint: 0x5d6577,
    accent: 0x8b8bf5,
    on_accent: 0x0d0f14,
    board_lines: 0x4a5163,
    board_thin_lines: 0x2b303c,
    cell: 0x1a1d26,
    cell_peer: 0x22263a,
    cell_same_digit: 0x2e3160,
    candidate_text: 0x8a92a6,
};
const OCEAN_LIGHT: Palette = Palette {
    background: 0xeef5f9,
    surface: 0xffffff,
    surface_raised: 0xf5fafc,
    surface_hover: 0xe6f0f5,
    border: 0xd8e5ec,
    text: 0x0f2230,
    text_muted: 0x506877,
    text_faint: 0x8ea4b1,
    accent: 0x0b729c,
    on_accent: 0xffffff,
    board_lines: 0x1f3b4d,
    board_thin_lines: 0xbccdd7,
    cell: 0xffffff,
    cell_peer: 0xe7f3f9,
    cell_same_digit: 0xcbe6f3,
    candidate_text: 0x6c8494,
};
const OCEAN_DARK: Palette = Palette {
    background: 0x08131b,
    surface: 0x0f1d27,
    surface_raised: 0x142531,
    surface_hover: 0x1c303e,
    border: 0x223847,
    text: 0xe3eef5,
    text_muted: 0x8fa8b7,
    text_faint: 0x557081,
    accent: 0x4cc2ee,
    on_accent: 0x08131b,
    board_lines: 0x41606f,
    board_thin_lines: 0x223642,
    cell: 0x12222d,
    cell_peer: 0x173040,
    cell_same_digit: 0x1c4660,
    candidate_text: 0x7f9aaa,
};
const FOREST_LIGHT: Palette = Palette {
    background: 0xf1f6f1,
    surface: 0xffffff,
    surface_raised: 0xf6faf6,
    surface_hover: 0xe8f0e8,
    border: 0xdbe6db,
    text: 0x14241a,
    text_muted: 0x536859,
    text_faint: 0x92a597,
    accent: 0x2b7a4b,
    on_accent: 0xffffff,
    board_lines: 0x25402f,
    board_thin_lines: 0xc0cec3,
    cell: 0xffffff,
    cell_peer: 0xe9f4ec,
    cell_same_digit: 0xcfe8d6,
    candidate_text: 0x6f8576,
};
const FOREST_DARK: Palette = Palette {
    background: 0x0b120e,
    surface: 0x131c16,
    surface_raised: 0x19241d,
    surface_hover: 0x223027,
    border: 0x293a2f,
    text: 0xe4efe7,
    text_muted: 0x95aa9b,
    text_faint: 0x5a7062,
    accent: 0x62c98a,
    on_accent: 0x0b120e,
    board_lines: 0x47604f,
    board_thin_lines: 0x26352b,
    cell: 0x16211a,
    cell_peer: 0x1c3024,
    cell_same_digit: 0x24492f,
    candidate_text: 0x859b8c,
};
const PLUM_LIGHT: Palette = Palette {
    background: 0xf8f3f8,
    surface: 0xffffff,
    surface_raised: 0xfcf8fc,
    surface_hover: 0xf4ebf4,
    border: 0xeadfea,
    text: 0x271527,
    text_muted: 0x735c73,
    text_faint: 0xad99ad,
    accent: 0x9a3399,
    on_accent: 0xffffff,
    board_lines: 0x422a42,
    board_thin_lines: 0xd3c5d3,
    cell: 0xffffff,
    cell_peer: 0xf8ecf8,
    cell_same_digit: 0xefd5ef,
    candidate_text: 0x8c768c,
};
const PLUM_DARK: Palette = Palette {
    background: 0x140d15,
    surface: 0x1e1520,
    surface_raised: 0x261b28,
    surface_hover: 0x332536,
    border: 0x3d2d40,
    text: 0xf2e8f3,
    text_muted: 0xb29db5,
    text_faint: 0x745f77,
    accent: 0xda8fdf,
    on_accent: 0x140d15,
    board_lines: 0x634d67,
    board_thin_lines: 0x3a2b3d,
    cell: 0x221825,
    cell_peer: 0x33213a,
    cell_same_digit: 0x4d2c54,
    candidate_text: 0xa38ea6,
};
const SEPIA_LIGHT: Palette = Palette {
    background: 0xf4ecdc,
    surface: 0xfdf8ee,
    surface_raised: 0xf8f1e2,
    surface_hover: 0xefe5d0,
    border: 0xe3d6bd,
    text: 0x3a2c1b,
    text_muted: 0x6f5c43,
    text_faint: 0xa8967b,
    accent: 0x8a5a1c,
    on_accent: 0xfffaf0,
    board_lines: 0x4f3d27,
    board_thin_lines: 0xd3c4a8,
    cell: 0xfdf8ee,
    cell_peer: 0xf6ebd3,
    cell_same_digit: 0xecd8ae,
    candidate_text: 0x88745a,
};
const SEPIA_DARK: Palette = Palette {
    background: 0x17120c,
    surface: 0x211a12,
    surface_raised: 0x2a2118,
    surface_hover: 0x382d20,
    border: 0x433627,
    text: 0xefe4d2,
    text_muted: 0xb3a189,
    text_faint: 0x776650,
    accent: 0xdba75f,
    on_accent: 0x17120c,
    board_lines: 0x6a563d,
    board_thin_lines: 0x3d3123,
    cell: 0x251d14,
    cell_peer: 0x35291a,
    cell_same_digit: 0x513c1f,
    candidate_text: 0xa3917a,
};
const NORD_LIGHT: Palette = Palette {
    background: 0xe9edf3,
    surface: 0xf8f9fb,
    surface_raised: 0xf1f4f8,
    surface_hover: 0xe2e7ef,
    border: 0xd5dce6,
    text: 0x2e3440,
    text_muted: 0x566073,
    text_faint: 0x929db0,
    accent: 0x456a9a,
    on_accent: 0xffffff,
    board_lines: 0x3b4252,
    board_thin_lines: 0xbfc7d4,
    cell: 0xf8f9fb,
    cell_peer: 0xe8eef6,
    cell_same_digit: 0xcfdeed,
    candidate_text: 0x737e92,
};
const NORD_DARK: Palette = Palette {
    background: 0x2a303b,
    surface: 0x323946,
    surface_raised: 0x3a4250,
    surface_hover: 0x454e5f,
    border: 0x4c566a,
    text: 0xeceff4,
    text_muted: 0xb3bdcd,
    text_faint: 0x7c889d,
    accent: 0x88c0d0,
    on_accent: 0x2a303b,
    board_lines: 0x6b7890,
    board_thin_lines: 0x475164,
    cell: 0x353d4a,
    cell_peer: 0x3d4a5a,
    cell_same_digit: 0x466274,
    candidate_text: 0xa4afc1,
};
const SOLARIZED_LIGHT: Palette = Palette {
    background: 0xf5eedb,
    surface: 0xfdf6e3,
    surface_raised: 0xf8f1dd,
    surface_hover: 0xede6d1,
    border: 0xe0d9c3,
    text: 0x073642,
    text_muted: 0x4f656c,
    text_faint: 0x98a3a1,
    accent: 0x1d6da5,
    on_accent: 0xfdf6e3,
    board_lines: 0x2d505a,
    board_thin_lines: 0xcfcbb8,
    cell: 0xfdf6e3,
    cell_peer: 0xf0eedd,
    cell_same_digit: 0xd3e2e2,
    candidate_text: 0x748286,
};
const SOLARIZED_DARK: Palette = Palette {
    background: 0x002b36,
    surface: 0x073642,
    surface_raised: 0x0c3e4b,
    surface_hover: 0x144a58,
    border: 0x1b5362,
    text: 0xeee8d5,
    text_muted: 0x9fb0b1,
    text_faint: 0x64808a,
    accent: 0x52ade9,
    on_accent: 0x002b36,
    board_lines: 0x4f7580,
    board_thin_lines: 0x1d4d5a,
    cell: 0x083844,
    cell_peer: 0x0d4656,
    cell_same_digit: 0x125a78,
    candidate_text: 0x93a5a7,
};
const GRAPHITE_LIGHT: Palette = Palette {
    background: 0xf3f3f3,
    surface: 0xffffff,
    surface_raised: 0xf8f8f8,
    surface_hover: 0xededed,
    border: 0xe0e0e0,
    text: 0x1a1a1a,
    text_muted: 0x606060,
    text_faint: 0x9c9c9c,
    accent: 0x47657f,
    on_accent: 0xffffff,
    board_lines: 0x303030,
    board_thin_lines: 0xc8c8c8,
    cell: 0xffffff,
    cell_peer: 0xf0f1f2,
    cell_same_digit: 0xdce2e7,
    candidate_text: 0x7b7b7b,
};
const GRAPHITE_DARK: Palette = Palette {
    background: 0x0f0f0f,
    surface: 0x1a1a1a,
    surface_raised: 0x212121,
    surface_hover: 0x2c2c2c,
    border: 0x333333,
    text: 0xececec,
    text_muted: 0xa3a3a3,
    text_faint: 0x666666,
    accent: 0x9db8d0,
    on_accent: 0x0f0f0f,
    board_lines: 0x555555,
    board_thin_lines: 0x303030,
    cell: 0x1e1e1e,
    cell_peer: 0x282a2c,
    cell_same_digit: 0x37424c,
    candidate_text: 0x929292,
};

/// Blue/orange, green/pink, yellow/purple: complementary pairs for colouring
/// the two sides of a chain or cluster.
const SWATCHES: [u32; 6] = [0x3b82f6, 0xf97316, 0x22c55e, 0xec4899, 0xeab308, 0xa855f7];

fn c(hex: u32) -> Hsla {
    rgb(hex).into()
}

/// `a` with `amount` (`0..=1`) of `b` mixed in.
fn mix(a: u32, b: u32, amount: f32) -> Hsla {
    let (a, b) = (rgb(a), rgb(b));
    let channel = |a: f32, b: f32| a + (b - a) * amount;
    Rgba {
        r: channel(a.r, b.r),
        g: channel(a.g, b.g),
        b: channel(a.b, b.b),
        a: 1.,
    }
    .into()
}

/// How the thick rim of a piece of liquid glass deals with light, which comes
/// from the top left. Drawn by [`paint_rim`](crate::ui::glass::paint_rim).
#[derive(Clone, Debug)]
pub struct Rim {
    /// Reflection where the rim faces the light, and the fainter one where the
    /// light leaves on the other side.
    pub glint: [Hsla; 2],
    /// Light inside the glass next to the first reflection.
    pub glow: Hsla,
    /// The side turned away from the light.
    pub shade: Hsla,
    /// A thick edge splits light: a trace of colour on either side.
    pub fringe: [Hsla; 2],
    /// Hairline that sets the glass off from what is around it.
    pub outline: Hsla,
}

/// Looks of liquid glass.
#[derive(Clone, Debug)]
pub struct Glass {
    /// Fill of a whole slab. Its rim has only this and is fairly clear.
    pub clear: Hsla,
    /// Goes on top in the middle of a slab, below the text.
    pub core: Hsla,
    pub rim: Rim,
    /// What a slab casts on the window: close to it, and around it.
    pub shadow: [BoxShadow; 2],

    /// Fill of the drop that covers what the pointer is on, top and bottom. It
    /// lies above the text.
    pub lens: [Hsla; 2],
    pub lens_rim: Rim,
    /// Light the drop throws on what is around it.
    pub cast: Hsla,
    /// The spot of light in the glass at the pointer, where it is brightest.
    pub bloom: Hsla,
    /// What the pointer makes of the rims close to it.
    pub rim_light: Hsla,
}

/// Every colour the UI uses. Views never hard-code colours.
#[derive(Clone, Debug)]
pub struct Theme {
    pub appearance: Appearance,
    pub effect: VisualEffect,

    /// Fill of the window itself; translucent with a glass effect.
    pub window: Hsla,
    /// Fill of the side panel; translucent with a glass effect.
    pub panel: Hsla,
    /// Fill of controls and sections on a panel or card; translucent with a
    /// glass effect, so not for anything that floats over other content.
    pub surface_raised: Hsla,
    /// Fill of hovered controls, chips and tracks; a faint veil over whatever
    /// is below with liquid glass.
    pub surface_hover: Hsla,
    /// Set with liquid glass, whose window is too clear for small text: what
    /// lies directly on it needs a slab, see
    /// [`glass`](crate::ui::components::glass).
    pub glass: Option<Glass>,

    // Chrome, always opaque
    pub background: Hsla,
    pub surface: Hsla,
    pub tooltip: Hsla,
    pub border: Hsla,
    pub text: Hsla,
    pub text_muted: Hsla,
    pub text_faint: Hsla,
    pub accent: Hsla,
    pub accent_soft: Hsla,
    pub on_accent: Hsla,
    pub warning: Hsla,
    pub danger: Hsla,

    // Board
    pub board_lines: Hsla,
    pub board_thin_lines: Hsla,
    pub cell: Hsla,
    pub cell_peer: Hsla,
    pub cell_same_digit: Hsla,
    pub given_text: Hsla,
    pub value_text: Hsla,
    pub wrong_text: Hsla,
    pub candidate_text: Hsla,
    pub base_unit: Hsla,
    pub cover_unit: Hsla,

    // Step highlighting
    pub role_primary: Hsla,
    pub role_secondary: Hsla,
    pub role_endo_fin: Hsla,
    pub role_a: Hsla,
    pub role_b: Hsla,
    pub role_c: Hsla,
    pub role_d: Hsla,
    pub elimination: Hsla,
    pub link: Hsla,

    /// Manual colouring swatches, in pairs (1/2, 3/4, 5/6).
    pub palette: [Hsla; 6],

    /// Colours that stand for the digits, if the player wants them.
    pub symbols: Option<[Hsla; 9]>,
    /// Font of the board, if not the one of the app.
    pub board_font: Option<SharedString>,
}

impl Global for Theme {}

impl Theme {
    pub fn new(color_theme: ColorTheme, appearance: Appearance, effect: VisualEffect) -> Self {
        let p = color_theme.palette(appearance);
        let dark = appearance == Appearance::Dark;
        let by_appearance = |light: u32, dark_: u32| c(if dark { dark_ } else { light });
        let accent = c(p.accent);
        let danger = by_appearance(0xdc2626, 0xf87171);
        // The tints are dense enough to read text over any desktop (see the
        // contrast tests).
        let (window, panel, surface_raised) = match effect {
            VisualEffect::Solid => (c(p.background), c(p.surface), c(p.surface_raised)),
            VisualEffect::Frosted => (
                c(p.background).opacity(0.78),
                c(p.surface).opacity(0.45),
                c(p.surface_raised).opacity(0.5),
            ),
            VisualEffect::Acrylic => (
                mix(p.background, p.accent, 0.1).opacity(0.86),
                mix(p.surface, p.accent, 0.04).opacity(0.6),
                c(p.surface_raised).opacity(0.6),
            ),
            VisualEffect::Liquid => (
                // White slabs need something darker than white to lie on,
                // whatever the desktop is.
                if dark {
                    c(p.background).opacity(0.2)
                } else {
                    mix(p.background, p.text_muted, 0.22).opacity(0.5)
                },
                c(p.surface).opacity(0.9),
                c(p.surface_raised).opacity(0.5),
            ),
        };
        let glass = (effect == VisualEffect::Liquid).then(|| {
            let white = |light: f32, dark_: f32| gpui::white().opacity(if dark { dark_ } else { light });
            let ink = |light: f32, dark_: f32| {
                if dark {
                    gpui::black().opacity(dark_)
                } else {
                    c(p.text).opacity(light)
                }
            };
            let rim = Rim {
                glint: [white(1., 0.7), white(0.9, 0.32)],
                glow: white(0.8, 0.07),
                shade: ink(0.05, 0.3),
                fringe: [
                    c(0x22d3ee).opacity(if dark { 0.14 } else { 0.2 }),
                    c(0xf472b6).opacity(if dark { 0.12 } else { 0.17 }),
                ],
                outline: if dark { white(0., 0.13) } else { ink(0.2, 0.) },
            };
            Glass {
                clear: c(p.surface).opacity(if dark { 0.68 } else { 0.55 }),
                core: c(p.surface).opacity(0.8),
                shadow: [
                    BoxShadow::new(px(0.), px(1.), ink(0.1, 0.3)).blur_radius(px(2.)),
                    BoxShadow::new(px(0.), px(6.), ink(0.12, 0.28))
                        .blur_radius(px(14.))
                        .spread_radius(px(-2.)),
                ],
                lens: if dark {
                    [white(0., 0.07), accent.opacity(0.1)]
                } else {
                    [accent.opacity(0.03), accent.opacity(0.08)]
                },
                lens_rim: Rim {
                    // The drop lies on text, which has to stay clear.
                    glow: white(0.35, 0.07),
                    outline: accent.opacity(if dark { 0.35 } else { 0.5 }),
                    ..rim.clone()
                },
                rim,
                cast: accent.opacity(if dark { 0.3 } else { 0.1 }),
                bloom: if dark {
                    gpui::white().opacity(0.03)
                } else {
                    accent.opacity(0.04)
                },
                rim_light: if dark {
                    gpui::white().opacity(0.8)
                } else {
                    accent.opacity(0.7)
                },
            }
        });
        Self {
            appearance,
            effect,
            window,
            panel,
            surface_raised,
            surface_hover: if glass.is_some() {
                c(p.text).opacity(0.08)
            } else {
                c(p.surface_hover)
            },
            background: c(p.background),
            surface: c(p.surface),
            tooltip: c(p.surface_raised),
            // An opaque line would vanish where the desktop has its colour.
            border: if glass.is_some() {
                c(p.text).opacity(0.17)
            } else {
                c(p.border)
            },
            text: c(p.text),
            text_muted: c(p.text_muted),
            // Faint text would vanish where the desktop shows through.
            text_faint: mix(p.text_faint, p.text_muted, if effect.is_glass() { 0.7 } else { 0. }),
            accent,
            accent_soft: accent.opacity(if dark { 0.16 } else { 0.12 }),
            on_accent: c(p.on_accent),
            warning: by_appearance(0xd97706, 0xfbbf24),
            danger,

            board_lines: c(p.board_lines),
            board_thin_lines: c(p.board_thin_lines),
            cell: c(p.cell),
            cell_peer: c(p.cell_peer),
            cell_same_digit: c(p.cell_same_digit),
            given_text: c(p.text),
            value_text: accent,
            wrong_text: danger,
            candidate_text: c(p.candidate_text),
            base_unit: c(0x3b82f6).opacity(if dark { 0.14 } else { 0.10 }),
            cover_unit: c(0xf59e0b).opacity(if dark { 0.14 } else { 0.12 }),

            role_primary: c(0x22c55e),
            role_secondary: c(0x3b82f6),
            role_endo_fin: c(0xa855f7),
            role_a: c(0xf59e0b),
            role_b: c(0x06b6d4),
            role_c: c(0xec4899),
            role_d: c(0x84cc16),
            elimination: c(0xef4444),
            link: danger,
            palette: SWATCHES.map(c),
            symbols: None,
            board_font: None,
            glass,
        }
    }

    /// With the player's changes to the board.
    pub fn with_board_style(mut self, style: &BoardStyle) -> Self {
        if let Some(cell) = style.color(BoardPart::Cells, self.appearance) {
            self.cell = cell;
            self.cell_peer = cell.blend(self.accent.opacity(0.08));
            self.cell_same_digit = cell.blend(self.accent.opacity(0.25));
        }
        let parts = [
            (BoardPart::Givens, &mut self.given_text),
            (BoardPart::Digits, &mut self.value_text),
            (BoardPart::Notes, &mut self.candidate_text),
            (BoardPart::Selected, &mut self.cell_same_digit),
            (BoardPart::BoxLines, &mut self.board_lines),
            (BoardPart::CellLines, &mut self.board_thin_lines),
        ];
        for (part, target) in parts {
            if let Some(color) = style.color(part, self.appearance) {
                *target = color;
            }
        }
        self.symbols = style.show_symbols.then(|| style.symbol_colors());
        self.board_font = style.font.clone();
        self
    }

    /// The board's colour for a part.
    pub fn board_part(&self, part: BoardPart) -> Hsla {
        match part {
            BoardPart::Givens => self.given_text,
            BoardPart::Digits => self.value_text,
            BoardPart::Notes => self.candidate_text,
            BoardPart::Cells => self.cell,
            BoardPart::Selected => self.cell_same_digit,
            BoardPart::BoxLines => self.board_lines,
            BoardPart::CellLines => self.board_thin_lines,
        }
    }

    /// Text on the colour that stands for `digit`.
    pub fn on_symbol(&self, digit: u8) -> Hsla {
        let symbols = self.symbols.unwrap_or([self.text; 9]);
        Self::text_on(symbols[usize::from(digit.clamp(1, 9) - 1)])
    }

    /// Black or white, whichever is easier to read on an opaque `color`.
    pub fn text_on(color: Hsla) -> Hsla {
        let Rgba { r, g, b, .. } = color.into();
        if 0.299 * r + 0.587 * g + 0.114 * b > 0.6 {
            gpui::black()
        } else {
            gpui::white()
        }
    }

    /// Colour of palette entry `index` (`1..=6`).
    pub fn paint(&self, index: u8) -> Hsla {
        self.palette[(index.clamp(1, 6) - 1) as usize]
    }

    pub fn role(&self, role: Role) -> Hsla {
        match role {
            Role::Primary => self.role_primary,
            Role::Secondary => self.role_secondary,
            Role::EndoFin => self.role_endo_fin,
            Role::ColorA => self.role_a,
            Role::ColorB => self.role_b,
            Role::ColorC => self.role_c,
            Role::ColorD => self.role_d,
        }
    }

    pub fn difficulty(&self, difficulty: Difficulty) -> Hsla {
        match difficulty {
            Difficulty::Easy => c(0x22c55e),
            Difficulty::Medium => c(0x0ea5e9),
            Difficulty::Hard => c(0xf59e0b),
            Difficulty::Unfair => c(0xf97316),
            Difficulty::Extreme => c(0xef4444),
        }
    }

    /// A difficulty's colour, darkened in light mode so that it stays
    /// readable as text on a tint of itself.
    pub fn difficulty_text(&self, difficulty: Difficulty) -> Hsla {
        self.ink(self.difficulty(difficulty))
    }

    /// A colour darkened in light mode so that it stays readable as text on
    /// a tint of itself.
    pub fn ink(&self, color: Hsla) -> Hsla {
        match self.appearance {
            Appearance::Light => Hsla {
                l: color.l * 0.72,
                ..color
            },
            Appearance::Dark => color,
        }
    }

    /// Fill for something tinted that lies directly on the window. With liquid
    /// glass the tint colours a slab, so that text on it stays readable.
    pub fn on_window(&self, tint: Hsla) -> Hsla {
        match &self.glass {
            Some(glass) => {
                let tinted: Hsla = Rgba::from(self.surface).blend(tint.into()).into();
                // As dense as the middle of any other slab.
                tinted.opacity(1. - (1. - glass.clear.a) * (1. - glass.core.a))
            }
            None => tint,
        }
    }

    /// Corner radius of a control: `normal`, or a capsule with liquid glass.
    pub fn control_radius(&self, normal: Pixels) -> Pixels {
        // Radii are cut down to half the element's height.
        if self.glass.is_some() { px(999.) } else { normal }
    }

    /// Corner radius of dialogs and the side panel.
    pub fn card_radius(&self) -> Pixels {
        px(if self.glass.is_some() { 22. } else { 12. })
    }

    /// Finished, all good.
    pub fn success(&self) -> Hsla {
        c(0x22c55e)
    }

    /// The current theme.
    pub fn get(cx: &App) -> &Theme {
        cx.global::<Theme>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(color: Rgba) -> f32 {
        let linear = |v: f32| {
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
    }

    /// WCAG contrast ratio of two opaque colours.
    fn contrast(a: Rgba, b: Rgba) -> f32 {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// `layers` painted in order over `base`.
    fn over(base: u32, layers: &[Hsla]) -> Rgba {
        layers.iter().fold(rgb(base), |below, &layer| below.blend(layer.into()))
    }

    fn every_theme(effect: VisualEffect) -> impl Iterator<Item = (String, Theme)> {
        ColorTheme::ALL.into_iter().flat_map(move |color| {
            [Appearance::Light, Appearance::Dark].map(|appearance| {
                let name = format!("{color:?} {appearance:?} {effect:?}");
                (name, Theme::new(color, appearance, effect))
            })
        })
    }

    #[test]
    fn codes_roundtrip() {
        for t in ColorTheme::ALL {
            assert_eq!(ColorTheme::from_code(t.code()), Some(t));
        }
        for e in VisualEffect::ALL {
            assert_eq!(VisualEffect::from_code(e.code()), Some(e));
        }
        assert_eq!(ColorTheme::from_code("neon"), None);
        assert_eq!(VisualEffect::from_code("mica"), None);
    }

    #[test]
    fn every_theme_is_readable() {
        for (name, t) in every_theme(VisualEffect::Solid) {
            for (what, fg, bg, min) in [
                ("text", t.text, t.background, 7.0),
                ("muted text", t.text_muted, t.background, 4.5),
                ("muted text on a section", t.text_muted, t.surface_raised, 4.5),
                ("button", t.on_accent, t.accent, 4.5),
                ("accent", t.accent, t.surface, 4.5),
                ("digit", t.value_text, t.cell, 4.5),
                ("digit on a peer", t.value_text, t.cell_peer, 4.0),
                ("digit on its like", t.value_text, t.cell_same_digit, 3.0),
                ("candidate", t.candidate_text, t.cell, 3.5),
            ] {
                let ratio = contrast(fg.into(), bg.into());
                assert!(ratio >= min, "{name}: {what} has contrast {ratio:.2}, needs {min}");
            }
        }
    }

    /// The player's digits use the accent, wrong ones are red.
    #[test]
    fn accents_do_not_look_like_errors() {
        for (name, t) in every_theme(VisualEffect::Solid) {
            let apart = (t.accent.h - t.danger.h).abs();
            let apart = apart.min(1.0 - apart) * 360.;
            assert!(apart > 25., "{name}: accent is {apart:.0} degrees from the error red");
        }
    }

    /// Whatever the desktop looks like, between black and white.
    #[test]
    fn glass_is_readable_over_any_desktop() {
        for effect in [VisualEffect::Frosted, VisualEffect::Acrylic] {
            for (name, t) in every_theme(effect) {
                for desktop in [0x000000, 0xffffff] {
                    let window = over(desktop, &[t.window]);
                    let panel = over(desktop, &[t.window, t.panel]);
                    for (what, fg, bg, min) in [
                        ("text", t.text, window, 4.5),
                        ("muted text", t.text_muted, window, 3.0),
                        ("faint text", t.text_faint, window, 2.0),
                        ("panel text", t.text, panel, 4.5),
                        ("muted panel text", t.text_muted, panel, 3.0),
                    ] {
                        let ratio = contrast(fg.into(), bg);
                        assert!(ratio >= min, "{name} over {desktop:06x}: {what} {ratio:.2} < {min}");
                    }
                }
            }
        }
    }

    /// The liquid window is so clear that nothing to read lies directly on it,
    /// only on slabs. The drop at the pointer lies over the text too.
    #[test]
    fn liquid_glass_is_readable_over_any_desktop() {
        for (name, t) in every_theme(VisualEffect::Liquid) {
            let glass = t.glass.as_ref().expect("liquid glass has slabs");
            for desktop in [0x000000, 0xffffff] {
                let mut checks = Vec::new();
                // Small print may reach half way into the clear rim.
                for core in [glass.core, glass.core.opacity(0.5)] {
                    let slab = over(desktop, &[t.window, glass.clear, core]);
                    checks.extend([
                        ("text", Rgba::from(t.text), slab, 4.5),
                        ("muted text", t.text_muted.into(), slab, 3.0),
                        ("faint text", t.text_faint.into(), slab, 2.0),
                    ]);
                    for lens in glass.lens {
                        let below = |color: Hsla| Rgba::from(color).blend(lens.into());
                        // Both the slab and the drop have a spot of light.
                        let lit = |color: Rgba| color.blend(glass.bloom.into()).blend(glass.bloom.into());
                        checks.extend([
                            ("text under the drop", below(t.text), slab.blend(lens.into()), 4.5),
                            (
                                "text in the pointer's light",
                                lit(below(t.text)),
                                lit(slab.blend(lens.into())),
                                4.5,
                            ),
                            (
                                "muted text under the drop",
                                below(t.text_muted),
                                slab.blend(lens.into()),
                                3.0,
                            ),
                        ]);
                    }
                }
                for tint in [t.accent_soft, t.cover_unit] {
                    let slab = over(desktop, &[t.window, t.on_window(tint)]);
                    checks.push(("text on a tinted slab", t.text.into(), slab, 4.5));
                }
                for (what, fg, bg, min) in checks {
                    let ratio = contrast(fg, bg);
                    assert!(ratio >= min, "{name} over {desktop:06x}: {what} {ratio:.2} < {min}");
                }
            }
        }
    }

    #[test]
    fn only_liquid_glass_has_slabs() {
        for effect in VisualEffect::ALL {
            for (name, t) in every_theme(effect) {
                assert_eq!(t.glass.is_some(), effect == VisualEffect::Liquid, "{name}");
                assert_eq!(t.on_window(t.accent_soft) == t.accent_soft, t.glass.is_none(), "{name}");
            }
        }
    }

    /// Only the window, the panel and what lies on them may be see-through.
    #[test]
    fn floating_surfaces_stay_opaque() {
        for effect in VisualEffect::ALL {
            for (name, t) in every_theme(effect) {
                for color in [t.background, t.surface, t.tooltip, t.cell, t.cell_peer, t.board_lines] {
                    assert_eq!(color.a, 1., "{name}");
                }
                assert_eq!(t.window.a < 1., effect.is_glass(), "{name}");
                assert_eq!(t.panel.a < 1., effect.is_glass(), "{name}");
            }
        }
    }
}
