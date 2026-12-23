//! The player's changes to the look of the board: colours, font, and colours
//! instead of digits.

use crate::theme::Appearance;
use gpui::{Hsla, Rgba, SharedString, hsla, rgb};

/// A part of the board whose colour can be changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoardPart {
    Givens,
    Digits,
    Notes,
    Cells,
    /// Cells with the selected digit.
    Selected,
    BoxLines,
    CellLines,
}

impl BoardPart {
    /// In the order of
    /// [`Strings::board_part_names`](crate::i18n::Strings::board_part_names).
    pub const ALL: [BoardPart; 7] = [
        Self::Givens,
        Self::Digits,
        Self::Notes,
        Self::Cells,
        Self::Selected,
        Self::BoxLines,
        Self::CellLines,
    ];

    const fn code(self) -> &'static str {
        match self {
            Self::Givens => "givens",
            Self::Digits => "digits",
            Self::Notes => "notes",
            Self::Cells => "cells",
            Self::Selected => "selected",
            Self::BoxLines => "box-lines",
            Self::CellLines => "cell-lines",
        }
    }
}

/// What the colour palette changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StylePart {
    Board(BoardPart),
    /// The colour that stands for a digit (`1..=9`).
    Symbol(u8),
}

/// Colours that stand for the digits 1 to 9, easy to tell apart.
const SYMBOLS: [u32; 9] = [
    0xe6194b, 0xf58231, 0xffe119, 0x3cb44b, 0x42d4f4, 0x4363d8, 0x911eb4, 0xf5a3c7, 0x9a6324,
];

/// Changes to the colour theme's board, one set per [`Appearance`].
#[derive(Clone, Debug, PartialEq)]
pub struct BoardStyle {
    colors: [[Option<u32>; BoardPart::ALL.len()]; 2],
    symbols: [u32; 9],
    /// Show colours instead of digits.
    pub show_symbols: bool,
    /// Of digits and notes; the app's font if not set.
    pub font: Option<SharedString>,
}

impl Default for BoardStyle {
    fn default() -> Self {
        Self {
            colors: Default::default(),
            symbols: SYMBOLS,
            show_symbols: false,
            font: None,
        }
    }
}

fn parse_color(text: &str) -> Option<u32> {
    let digits = text.len() == 6 && text.bytes().all(|b| b.is_ascii_hexdigit());
    digits.then(|| u32::from_str_radix(text, 16).ok()).flatten()
}

impl BoardStyle {
    /// The settings keys of [`Self::entries`].
    pub const KEYS: [&str; 5] = [
        "board_colors_light",
        "board_colors_dark",
        "symbols",
        "symbol_colors",
        "board_font",
    ];

    /// The player's colour for a part, if it was changed.
    pub fn color(&self, part: BoardPart, appearance: Appearance) -> Option<Hsla> {
        self.colors[appearance as usize][part as usize].map(|hex| rgb(hex).into())
    }

    pub fn symbol_colors(&self) -> [Hsla; 9] {
        self.symbols.map(|hex| rgb(hex).into())
    }

    /// Changes a colour; `None` returns to the default.
    pub fn set(&mut self, part: StylePart, appearance: Appearance, color: Option<u32>) {
        match part {
            StylePart::Board(part) => self.colors[appearance as usize][part as usize] = color,
            StylePart::Symbol(digit) => {
                let i = usize::from(digit.clamp(1, 9) - 1);
                self.symbols[i] = color.unwrap_or(SYMBOLS[i]);
            }
        }
    }

    pub fn is_changed(&self, part: StylePart, appearance: Appearance) -> bool {
        match part {
            StylePart::Board(part) => self.colors[appearance as usize][part as usize].is_some(),
            StylePart::Symbol(digit) => {
                let i = usize::from(digit.clamp(1, 9) - 1);
                self.symbols[i] != SYMBOLS[i]
            }
        }
    }

    /// Settings keys and values.
    pub fn entries(&self) -> [(&'static str, String); 5] {
        let colors = |appearance: Appearance| {
            let changed = BoardPart::ALL.into_iter().filter_map(|part| {
                let hex = self.colors[appearance as usize][part as usize]?;
                Some(format!("{}:{hex:06x}", part.code()))
            });
            changed.collect::<Vec<_>>().join(",")
        };
        let [light, dark, symbols, symbol_colors, font] = Self::KEYS;
        [
            (light, colors(Appearance::Light)),
            (dark, colors(Appearance::Dark)),
            (symbols, if self.show_symbols { "colors" } else { "digits" }.into()),
            (symbol_colors, self.symbols.map(|hex| format!("{hex:06x}")).join(",")),
            (font, self.font.as_deref().unwrap_or_default().into()),
        ]
    }

    /// Reads one entry; anything invalid is ignored.
    pub fn apply_entry(&mut self, key: &str, value: &str) {
        let mut colors = |appearance: Appearance| {
            for (code, hex) in value.split(',').filter_map(|entry| entry.split_once(':')) {
                let part = BoardPart::ALL.into_iter().find(|p| p.code() == code);
                if let (Some(part), Some(hex)) = (part, parse_color(hex)) {
                    self.colors[appearance as usize][part as usize] = Some(hex);
                }
            }
        };
        match key {
            "board_colors_light" => colors(Appearance::Light),
            "board_colors_dark" => colors(Appearance::Dark),
            "symbols" => self.show_symbols = value == "colors",
            "symbol_colors" => {
                let symbols: Vec<u32> = value.split(',').filter_map(parse_color).collect();
                if let Ok(symbols) = symbols.try_into() {
                    self.symbols = symbols;
                }
            }
            "board_font" => self.font = (!value.is_empty()).then(|| value.to_string().into()),
            _ => {}
        }
    }
}

/// Columns of [`palette`].
pub const PALETTE_COLUMNS: usize = 12;

/// The colours to choose from, row by row: a row of greys, then shades from
/// light to dark, one hue per column.
pub fn palette() -> Vec<u32> {
    let hex = |color: Hsla| {
        let Rgba { r, g, b, .. } = color.into();
        let channel = |v: f32| (v * 255.).round() as u32;
        channel(r) << 16 | channel(g) << 8 | channel(b)
    };
    let columns = PALETTE_COLUMNS as f32;
    let greys = (0..PALETTE_COLUMNS).map(|i| hsla(0., 0., 1. - i as f32 / (columns - 1.), 1.));
    let shades = [0.92, 0.8, 0.66, 0.52, 0.38, 0.24, 0.13]
        .into_iter()
        .flat_map(|light| (0..PALETTE_COLUMNS).map(move |i| hsla(i as f32 / columns, 0.75, light, 1.)));
    greys.chain(shades).map(hex).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_roundtrip() {
        let mut style = BoardStyle {
            show_symbols: true,
            font: Some("Avenir Next".into()),
            ..BoardStyle::default()
        };
        style.set(StylePart::Board(BoardPart::Cells), Appearance::Dark, Some(0x00000a));
        style.set(
            StylePart::Board(BoardPart::CellLines),
            Appearance::Light,
            Some(0xffeedd),
        );
        style.set(StylePart::Symbol(9), Appearance::Light, Some(0x123456));
        let mut read = BoardStyle::default();
        for (key, value) in style.entries() {
            read.apply_entry(key, &value);
        }
        assert_eq!(read, style);
        assert_eq!(style.color(BoardPart::Cells, Appearance::Light), None);

        style.set(StylePart::Symbol(9), Appearance::Light, None);
        assert!(!style.is_changed(StylePart::Symbol(9), Appearance::Light));
    }

    #[test]
    fn invalid_entries_are_ignored() {
        let mut style = BoardStyle::default();
        for (key, value) in [
            ("board_colors_dark", "cells:12345,nothing:123456,givens,:,digits:+12345"),
            ("symbol_colors", "123456,123456"),
            ("symbols", "letters"),
            ("board_font", ""),
        ] {
            style.apply_entry(key, value);
        }
        assert_eq!(style, BoardStyle::default());
    }

    #[test]
    fn the_palette_has_distinct_colors() {
        let mut colors = palette();
        assert_eq!(colors.len() % PALETTE_COLUMNS, 0);
        assert!(colors.contains(&0xffffff) && colors.contains(&0x000000));
        let count = colors.len();
        colors.sort_unstable();
        colors.dedup();
        assert_eq!(colors.len(), count);
    }
}
