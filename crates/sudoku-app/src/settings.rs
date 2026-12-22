//! Preferences remembered between launches, stored as `key=value` lines in
//! the platform config directory (e.g. `~/Library/Application Support/sudoku`).

use crate::i18n::Language;
use crate::theme::{Appearance, ColorTheme, VisualEffect};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub language: Language,
    /// `None` follows the system appearance.
    pub appearance: Option<Appearance>,
    pub color_theme: ColorTheme,
    /// Window material: solid, or a glass that shows the desktop behind it.
    pub visual_effect: VisualEffect,
    pub panel_open: bool,
    /// Show every logical candidate instead of the player's own notes.
    pub auto_candidates: bool,
    /// Colour digits that repeat in a row, column or box.
    pub highlight_conflicts: bool,
    /// Only the board; digits are entered through a pop-up on the cell.
    pub minimal_mode: bool,
    /// Animate interface transitions (off: reduce motion).
    pub animations: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: Language::detect(),
            appearance: None,
            color_theme: ColorTheme::default(),
            visual_effect: VisualEffect::default(),
            panel_open: true,
            auto_candidates: false,
            highlight_conflicts: true,
            minimal_mode: false,
            animations: true,
        }
    }
}

impl Settings {
    fn path() -> Option<PathBuf> {
        Some(dirs::config_dir()?.join("sudoku").join("settings.txt"))
    }

    pub fn load() -> Self {
        let text = Self::path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .unwrap_or_default();
        Self::parse(&text)
    }

    fn parse(text: &str) -> Self {
        let mut settings = Self::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            match (key.trim(), value.trim()) {
                ("language", v) => {
                    if let Some(l) = Language::from_code(v) {
                        settings.language = l;
                    }
                }
                ("appearance", "light") => settings.appearance = Some(Appearance::Light),
                ("appearance", "dark") => settings.appearance = Some(Appearance::Dark),
                ("color_theme", v) => {
                    if let Some(theme) = ColorTheme::from_code(v) {
                        settings.color_theme = theme;
                    }
                }
                ("visual_effect", v) => {
                    if let Some(effect) = VisualEffect::from_code(v) {
                        settings.visual_effect = effect;
                    }
                }
                ("panel_open", v) => settings.panel_open = v != "false",
                ("auto_candidates", v) => settings.auto_candidates = v == "true",
                ("highlight_conflicts", v) => settings.highlight_conflicts = v != "false",
                ("minimal_mode", v) => settings.minimal_mode = v == "true",
                ("animations", v) => settings.animations = v != "false",
                _ => {}
            }
        }
        settings
    }

    fn serialize(&self) -> String {
        let appearance = match self.appearance {
            Some(Appearance::Light) => "light",
            Some(Appearance::Dark) => "dark",
            None => "system",
        };
        format!(
            "language={}\nappearance={}\ncolor_theme={}\nvisual_effect={}\npanel_open={}\nauto_candidates={}\nhighlight_conflicts={}\nminimal_mode={}\nanimations={}\n",
            self.language.code(),
            appearance,
            self.color_theme.code(),
            self.visual_effect.code(),
            self.panel_open,
            self.auto_candidates,
            self.highlight_conflicts,
            self.minimal_mode,
            self.animations
        )
    }

    /// The defaults for every preference. Whether the side panel is open is
    /// window layout rather than a preference, so it is kept.
    pub fn reset(&self) -> Self {
        Self {
            panel_open: self.panel_open,
            ..Self::default()
        }
    }

    /// Writes the settings; failures are ignored (preferences are optional).
    pub fn save(&self) {
        let Some(path) = Self::path() else { return };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(path, self.serialize());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let s = Settings {
            language: Language::Japanese,
            appearance: Some(Appearance::Dark),
            color_theme: ColorTheme::Nord,
            visual_effect: VisualEffect::Acrylic,
            panel_open: false,
            auto_candidates: true,
            highlight_conflicts: false,
            minimal_mode: true,
            animations: false,
        };
        assert_eq!(Settings::parse(&s.serialize()), s);
    }

    #[test]
    fn reset_restores_preferences_but_keeps_the_panel() {
        let changed = Settings {
            language: Language::Japanese,
            appearance: Some(Appearance::Dark),
            color_theme: ColorTheme::Nord,
            visual_effect: VisualEffect::Acrylic,
            panel_open: false,
            auto_candidates: true,
            highlight_conflicts: false,
            minimal_mode: true,
            animations: false,
        };
        let reset = changed.reset();
        assert!(!reset.panel_open);
        assert_eq!(
            reset,
            Settings {
                panel_open: false,
                ..Settings::default()
            }
        );
    }

    #[test]
    fn ignores_garbage() {
        let s = Settings::parse("nonsense\nlanguage=xx\npanel_open=true");
        assert!(s.panel_open);
    }

    /// Files written by newer versions (unknown keys) or edited by hand
    /// (spaces, blank lines, odd values) still load what they can.
    #[test]
    fn unknown_keys_and_odd_values_are_tolerated() {
        let s = Settings::parse(
            "future_option=42\n\n  language = ja \nappearance=sepia\nminimal_mode=true\nanimations=false\nsolver.profile=fast=yes\n",
        );
        let defaults = Settings::default();
        assert_eq!(s.language, Language::Japanese);
        assert_eq!(
            s.appearance, defaults.appearance,
            "unknown appearance keeps the default"
        );
        assert!(s.minimal_mode);
        assert!(!s.animations);
        assert_eq!(s.panel_open, defaults.panel_open);
        assert_eq!(s.auto_candidates, defaults.auto_candidates);
        // Unknown keys are dropped on the next save, known ones survive.
        let again = Settings::parse(&s.serialize());
        assert_eq!(again, s);
        assert!(!s.serialize().contains("future_option"));
    }

    /// Files from before colour themes and window effects keep the old look,
    /// as do names this version does not know.
    #[test]
    fn missing_or_unknown_looks_fall_back() {
        for text in [
            "appearance=dark\n",
            "appearance=dark\ncolor_theme=neon\nvisual_effect=mica\n",
        ] {
            let s = Settings::parse(text);
            assert_eq!(s.appearance, Some(Appearance::Dark));
            assert_eq!(s.color_theme, ColorTheme::Indigo);
            assert_eq!(s.visual_effect, VisualEffect::Solid);
        }
    }

    #[test]
    fn empty_file_gives_defaults() {
        assert_eq!(Settings::parse(""), Settings::default());
    }
}
