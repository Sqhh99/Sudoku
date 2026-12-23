//! Preferences remembered between launches, stored as `key=value` lines in
//! the platform config directory (e.g. `~/Library/Application Support/sudoku`).

use crate::i18n::Language;
use crate::theme::{Appearance, ColorTheme, VisualEffect};
use std::path::PathBuf;
use sudoku_formats::hcfg;
use sudoku_solver::SolverConfig;

/// The keys of a settings file, besides those of the solver profile.
const KEYS: [&str; 9] = [
    "language",
    "appearance",
    "color_theme",
    "visual_effect",
    "panel_open",
    "auto_candidates",
    "highlight_conflicts",
    "minimal_mode",
    "animations",
];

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
    /// Techniques, ratings and search limits of the solver.
    pub solver: SolverConfig,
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
            solver: SolverConfig::default(),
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
        Self::parse_known(text).unwrap_or_default()
    }

    /// The settings after importing a file: one written by
    /// [`Self::export`], or a configuration of HoDoKu, which changes the
    /// solver only. `None` if the text is neither.
    pub fn import(&self, text: &str) -> Option<Self> {
        if let Some(solver) = hcfg::read(text) {
            return Some(Self { solver, ..self.clone() });
        }
        Some(Self {
            panel_open: self.panel_open,
            ..Self::parse_known(text)?
        })
    }

    /// The text of a settings file.
    pub fn export(&self) -> String {
        self.serialize()
    }

    /// Like [`Self::parse`], but `None` without a single known key.
    fn parse_known(text: &str) -> Option<Self> {
        let mut settings = Self::default();
        let mut known = false;
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let (key, value) = (key.trim(), value.trim());
            known |= KEYS.contains(&key) || settings.solver.apply_entry(key, value);
            match (key, value) {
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
        known.then_some(settings)
    }

    fn serialize(&self) -> String {
        let appearance = match self.appearance {
            Some(Appearance::Light) => "light",
            Some(Appearance::Dark) => "dark",
            None => "system",
        };
        format!(
            "language={}\nappearance={}\ncolor_theme={}\nvisual_effect={}\npanel_open={}\nauto_candidates={}\nhighlight_conflicts={}\nminimal_mode={}\nanimations={}\n{}",
            self.language.code(),
            appearance,
            self.color_theme.code(),
            self.visual_effect.code(),
            self.panel_open,
            self.auto_candidates,
            self.highlight_conflicts,
            self.minimal_mode,
            self.animations,
            self.solver.to_text()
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
    use sudoku_solver::Technique;

    fn changed_solver() -> SolverConfig {
        let mut solver = SolverConfig::default();
        solver.rule_mut(Technique::Swordfish).unwrap().solve = false;
        solver.shift(Technique::XWing, true);
        solver.limits.als_overlap = true;
        solver
    }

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
            solver: changed_solver(),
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
            solver: changed_solver(),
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
    fn exported_files_can_be_imported() {
        let mut changed = Settings {
            color_theme: ColorTheme::Nord,
            panel_open: false,
            ..Settings::default()
        };
        changed.solver.rule_mut(Technique::XWing).unwrap().score = 1;
        let current = Settings::default();
        let imported = current.import(&changed.export()).unwrap();
        let expected = Settings {
            panel_open: current.panel_open,
            ..changed
        };
        assert_eq!(imported, expected);
        // Every key the export uses counts as known.
        for line in expected.export().lines() {
            assert!(current.import(line).is_some(), "{line}");
        }
    }

    #[test]
    fn hodoku_files_change_the_solver_only() {
        let current = Settings {
            color_theme: ColorTheme::Nord,
            ..Settings::default()
        };
        let file =
            r#"<java><object class="sudoku.Options"><void property="maxFins"><int>3</int></void></object></java>"#;
        let imported = current.import(file).unwrap();
        assert_eq!(imported.solver.limits.fins, 3);
        assert_eq!(
            Settings {
                solver: SolverConfig::default(),
                ..imported
            },
            current
        );
    }

    #[test]
    fn unrelated_files_are_refused() {
        for text in ["", "hello", "a=b\nc=d", "<html></html>"] {
            assert_eq!(Settings::default().import(text), None, "{text}");
        }
    }

    #[test]
    fn empty_file_gives_defaults() {
        assert_eq!(Settings::parse(""), Settings::default());
    }
}
