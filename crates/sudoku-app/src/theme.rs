//! Light and dark colour palettes.

use gpui::{App, Global, Hsla, WindowAppearance, rgb};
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

/// Blue/orange, green/pink, yellow/purple: complementary pairs for colouring
/// the two sides of a chain or cluster.
const PALETTE: [u32; 6] = [0x3b82f6, 0xf97316, 0x22c55e, 0xec4899, 0xeab308, 0xa855f7];

fn c(hex: u32) -> Hsla {
    rgb(hex).into()
}

/// Every colour the UI uses. Views never hard-code colours.
#[derive(Clone, Debug)]
pub struct Theme {
    pub appearance: Appearance,

    // Chrome
    pub background: Hsla,
    pub surface: Hsla,
    pub surface_raised: Hsla,
    pub surface_hover: Hsla,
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
    pub role_a: Hsla,
    pub role_b: Hsla,
    pub role_c: Hsla,
    pub role_d: Hsla,
    pub elimination: Hsla,
    pub link: Hsla,

    /// Manual colouring swatches, in pairs (1/2, 3/4, 5/6).
    pub palette: [Hsla; 6],
}

impl Global for Theme {}

impl Theme {
    pub fn new(appearance: Appearance) -> Self {
        match appearance {
            Appearance::Light => Self::light(),
            Appearance::Dark => Self::dark(),
        }
    }

    pub fn light() -> Self {
        let accent = c(0x5b5bd6);
        Self {
            appearance: Appearance::Light,
            background: c(0xf3f4f8),
            surface: c(0xffffff),
            surface_raised: c(0xf8f9fc),
            surface_hover: c(0xeef0f6),
            border: c(0xe3e6ee),
            text: c(0x161a26),
            text_muted: c(0x5f677a),
            text_faint: c(0x9aa1b2),
            accent,
            accent_soft: accent.opacity(0.12),
            on_accent: c(0xffffff),
            warning: c(0xd97706),
            danger: c(0xdc2626),

            board_lines: c(0x2b3040),
            board_thin_lines: c(0xc4c8d4),
            cell: c(0xffffff),
            cell_peer: c(0xeef0fb),
            cell_same_digit: c(0xdcdcf8),
            given_text: c(0x161a26),
            value_text: accent,
            wrong_text: c(0xdc2626),
            candidate_text: c(0x7a8296),
            base_unit: c(0x3b82f6).opacity(0.10),
            cover_unit: c(0xf59e0b).opacity(0.12),

            role_primary: c(0x22c55e),
            role_secondary: c(0x3b82f6),
            role_a: c(0xf59e0b),
            role_b: c(0x06b6d4),
            role_c: c(0xec4899),
            role_d: c(0x84cc16),
            elimination: c(0xef4444),
            link: c(0xdc2626),
            palette: PALETTE.map(c),
        }
    }

    pub fn dark() -> Self {
        let accent = c(0x8b8bf5);
        Self {
            appearance: Appearance::Dark,
            background: c(0x0d0f14),
            surface: c(0x161921),
            surface_raised: c(0x1c2029),
            surface_hover: c(0x252a35),
            border: c(0x2a2f3b),
            text: c(0xe8eaf0),
            text_muted: c(0x99a1b3),
            text_faint: c(0x5d6577),
            accent,
            accent_soft: accent.opacity(0.16),
            on_accent: c(0x0d0f14),
            warning: c(0xfbbf24),
            danger: c(0xf87171),

            board_lines: c(0x4a5163),
            board_thin_lines: c(0x2b303c),
            cell: c(0x1a1d26),
            cell_peer: c(0x22263a),
            cell_same_digit: c(0x2e3160),
            given_text: c(0xeef0f6),
            value_text: accent,
            wrong_text: c(0xf87171),
            candidate_text: c(0x8a92a6),
            base_unit: c(0x3b82f6).opacity(0.14),
            cover_unit: c(0xf59e0b).opacity(0.14),

            role_primary: c(0x22c55e),
            role_secondary: c(0x3b82f6),
            role_a: c(0xf59e0b),
            role_b: c(0x06b6d4),
            role_c: c(0xec4899),
            role_d: c(0x84cc16),
            elimination: c(0xef4444),
            link: c(0xf87171),
            palette: PALETTE.map(c),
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

    /// Finished, all good.
    pub fn success(&self) -> Hsla {
        c(0x22c55e)
    }

    /// The current theme.
    pub fn get(cx: &App) -> &Theme {
        cx.global::<Theme>()
    }
}
