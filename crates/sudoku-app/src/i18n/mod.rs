//! Localisation.
//!
//! Every user-visible string lives in a [`Strings`] table, one per
//! [`Language`] (`en.rs`, `ja.rs`, `zh.rs`). Views fetch the active table
//! with [`tr`]. Templates use `{}` placeholders filled in order by [`fill`].
//! To add a language, copy `en.rs`, translate it and add a variant below.

mod en;
mod ja;
mod zh;

use gpui::{App, Global};
use std::fmt::Display;
use sudoku_solver::{Difficulty, Technique};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Language {
    English,
    Japanese,
    Chinese,
}

impl Language {
    pub const ALL: [Language; 3] = [Language::English, Language::Japanese, Language::Chinese];

    /// Stable identifier used in the settings file.
    pub fn code(self) -> &'static str {
        match self {
            Language::English => "en",
            Language::Japanese => "ja",
            Language::Chinese => "zh",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        let code = code.to_ascii_lowercase();
        Self::ALL.into_iter().find(|l| code.starts_with(l.code()))
    }

    /// The language's name written in itself.
    pub fn native_name(self) -> &'static str {
        match self {
            Language::English => "English",
            Language::Japanese => "日本語",
            Language::Chinese => "简体中文",
        }
    }

    /// The system language if supported, else English.
    pub fn detect() -> Self {
        sys_locale::get_locales()
            .find_map(|l| Self::from_code(&l))
            .unwrap_or(Language::English)
    }

    pub fn next(self) -> Self {
        Self::ALL[(self as usize + 1) % Self::ALL.len()]
    }

    pub fn strings(self) -> &'static Strings {
        match self {
            Language::English => &en::STRINGS,
            Language::Japanese => &ja::STRINGS,
            Language::Chinese => &zh::STRINGS,
        }
    }
}

/// The active language.
pub struct Locale(pub Language);

impl Global for Locale {}

/// The active string table.
pub fn tr(cx: &App) -> &'static Strings {
    cx.try_global::<Locale>()
        .map(|l| l.0)
        .unwrap_or(Language::English)
        .strings()
}

/// Replaces each `{}` in `template` with the next argument.
pub fn fill(template: &str, args: &[&dyn Display]) -> String {
    let mut out = String::with_capacity(template.len() + 16);
    let mut args = args.iter();
    let mut rest = template;
    while let Some(i) = rest.find("{}") {
        out.push_str(&rest[..i]);
        match args.next() {
            Some(a) => out.push_str(&a.to_string()),
            None => out.push_str("{}"),
        }
        rest = &rest[i + 2..];
    }
    out.push_str(rest);
    out
}

/// All user-visible text in one language.
pub struct Strings {
    pub app_name: &'static str,

    // Title bar
    pub new_game: &'static str,
    pub undo_tip: &'static str,
    pub redo_tip: &'static str,
    pub show_panel_tip: &'static str,
    pub hide_panel_tip: &'static str,
    pub pause_tip: &'static str,
    pub resume_tip: &'static str,
    pub badge_multiple: &'static str,
    pub badge_no_solution: &'static str,

    // Banner above the board
    pub editor_banner: &'static str,
    pub cancel: &'static str,
    pub done: &'static str,
    /// `{}` = what is previewed.
    pub previewing: &'static str,
    pub apply: &'static str,
    pub back_to_game: &'static str,

    // Board overlays
    /// `{}` = difficulty.
    pub generating: &'static str,
    pub generating_detail: &'static str,
    pub paused: &'static str,
    pub resume: &'static str,
    pub new_or_import: &'static str,
    pub import_section: &'static str,
    pub history: &'static str,
    pub history_empty: &'static str,
    pub status_in_progress: &'static str,
    pub status_solved: &'static str,
    pub progress: &'static str,
    pub today: &'static str,
    pub yesterday: &'static str,
    pub days_ago: &'static str,
    pub back: &'static str,

    // Keypad
    pub mode_notes: &'static str,
    pub hint: &'static str,

    // Toasts
    pub toast_no_solution: &'static str,
    pub toast_multiple: &'static str,
    /// `{}` digit, `{}` unit.
    pub toast_digit_twice: &'static str,
    pub toast_min_givens: &'static str,
    /// `{}` = cell name.
    pub toast_wrong_entry: &'static str,
    pub toast_no_step: &'static str,
    pub toast_candidates_recomputed: &'static str,
    pub toast_copied: &'static str,
    pub toast_bad_clipboard: &'static str,

    // Previews
    /// `{}` = step number.
    pub path_step_label: &'static str,
    pub available_step: &'static str,

    // Panel tabs
    pub tab_steps: &'static str,
    pub tab_path: &'static str,
    pub tab_stats: &'static str,
    pub tab_cell: &'static str,
    pub no_cell: &'static str,
    pub no_cell_text: &'static str,
    pub given_cell: &'static str,
    pub cell_digit: &'static str,
    pub section_board: &'static str,
    pub symbols: &'static str,
    pub symbol_names: [&'static str; 2],
    pub board_colors: &'static str,
    pub board_colors_text: &'static str,
    pub board_part_names: [&'static str; 7],
    pub restore_color: &'static str,
    pub board_font: &'static str,
    pub default_font: &'static str,

    // Editor, hints and game actions
    pub editor_title: &'static str,
    pub editor_text: &'static str,
    pub thinking: &'static str,
    pub get_hint: &'static str,
    pub restart: &'static str,
    pub copy_puzzle: &'static str,
    pub paste_puzzle: &'static str,
    pub open_file: &'static str,
    pub share: &'static str,
    pub print: &'static str,
    pub picture: &'static str,
    pub save_picture: &'static str,
    pub document: &'static str,
    pub this_puzzle: &'static str,
    pub solution_path: &'static str,
    pub singles_count: &'static str,
    pub booklet: &'static str,
    pub per_page: &'static str,
    pub print_ratings: &'static str,
    pub print_candidates: &'static str,
    pub print_solutions: &'static str,
    pub print_fold: &'static str,
    pub solutions: &'static str,
    pub make_booklet: &'static str,
    pub making_booklet: &'static str,
    pub making_booklet_detail: &'static str,
    pub toast_booklet: &'static str,
    pub toast_no_booklet: &'static str,
    pub training: &'static str,
    pub training_modes: [&'static str; 2],
    pub training_mode_texts: [&'static str; 2],
    pub start_exercise: &'static str,
    pub next_exercise: &'static str,
    pub searching_exercise: &'static str,
    pub searching_exercise_detail: &'static str,
    pub toast_exercise: &'static str,
    pub savepoints: &'static str,
    pub savepoints_text: &'static str,
    pub create_savepoint: &'static str,
    pub exercise_start: &'static str,
    pub delete: &'static str,
    pub toast_savepoint: &'static str,
    pub digit_filter: &'static str,
    pub digit_filter_names: [&'static str; 3],
    pub remaining_difficulty: &'static str,
    pub remaining_difficulty_desc: &'static str,
    pub section_puzzles: &'static str,
    pub symmetry: &'static str,
    pub symmetry_names: [&'static str; 8],
    pub own_pattern: &'static str,
    pub use_pattern: &'static str,
    pub use_pattern_desc: &'static str,
    pub pattern_ready: &'static str,
    pub pattern_impossible: &'static str,
    pub pattern_hint: &'static str,
    pub pattern_from_game: &'static str,
    pub pattern_clear: &'static str,
    pub copy_as: &'static str,
    pub save_as: &'static str,
    /// Names of [`sudoku_formats::text::Format::ALL`].
    pub format_names: [&'static str; 6],
    /// Names of [`sudoku_formats::puzzle_file::FileKind::ALL`].
    pub file_names: [&'static str; 3],
    pub toast_bad_file: &'static str,
    pub toast_file_saved: &'static str,
    pub reveal_solution: &'static str,
    pub show_pattern: &'static str,
    pub dismiss: &'static str,
    pub apply_tip: &'static str,

    // Steps / path tabs
    pub finding_steps: &'static str,
    pub nothing_to_do: &'static str,
    pub no_step_available: &'static str,
    pub filter_all: &'static str,
    pub filter_advanced: &'static str,
    pub filter_singles: &'static str,
    pub previewing_badge: &'static str,
    /// `{}` = count.
    pub steps_count: &'static str,
    pub no_matching_steps: &'static str,
    pub try_another_filter: &'static str,
    pub solving_path: &'static str,
    pub nothing_left: &'static str,
    pub grid_complete: &'static str,
    pub print_solution: &'static str,
    pub steps_left: &'static str,
    pub hardest: &'static str,
    pub key_techniques_only: &'static str,
    /// `{}` = number of singles hidden by the filter.
    pub singles_skipped: &'static str,

    // Stats tab
    pub no_solution_title: &'static str,
    pub no_solution_text: &'static str,
    pub multiple_title: &'static str,
    pub multiple_text: &'static str,
    pub difficulty: &'static str,
    pub score: &'static str,
    pub hardest_technique: &'static str,
    pub logical_steps: &'static str,
    pub techniques_needed: &'static str,
    pub backdoors: &'static str,
    pub backdoors_text: &'static str,
    /// Names of the kinds: digits to place, candidates to eliminate.
    pub backdoor_kinds: [&'static str; 2],
    pub backdoors_searching: &'static str,
    /// `{}` = largest size searched for.
    pub backdoors_none: &'static str,
    pub backdoors_not_needed: &'static str,
    /// `{}` = number of further ones.
    pub backdoors_more: &'static str,
    pub rating: &'static str,
    pub this_game: &'static str,
    /// `{}` filled, `{}` open cells at the start.
    pub filled_of: &'static str,
    /// `{}` = count.
    pub givens_count: &'static str,
    pub time: &'static str,
    pub mistakes: &'static str,
    pub hints_used: &'static str,
    pub waiting: &'static str,
    pub analysing: &'static str,

    // Dialogs
    pub enter_your_own: &'static str,
    pub solved_big: &'static str,
    pub hints: &'static str,
    pub close: &'static str,
    /// Tooltips of the Windows caption buttons; Close uses [`Self::close`].
    pub minimize_tip: &'static str,
    pub maximize_tip: &'static str,
    pub restore_tip: &'static str,
    pub language: &'static str,

    // Menus
    pub menu_game: &'static str,
    pub menu_edit: &'static str,
    pub menu_view: &'static str,
    pub menu_help: &'static str,
    pub menu_services: &'static str,
    pub menu_quit: &'static str,
    pub menu_new_game: &'static str,
    pub menu_pause: &'static str,
    pub menu_undo: &'static str,
    pub menu_redo: &'static str,
    pub menu_toggle_notes: &'static str,
    pub menu_recompute: &'static str,
    pub menu_toggle_candidates: &'static str,
    pub menu_toggle_theme: &'static str,
    pub menu_toggle_panel: &'static str,
    pub menu_next_language: &'static str,

    // Settings and new controls
    pub settings_tip: &'static str,
    pub settings_title: &'static str,
    /// Next to the settings shortcut at the foot of the navigation rail.
    pub settings_open_hint: &'static str,
    pub section_shortcuts: &'static str,
    pub section_general: &'static str,
    pub theme: &'static str,
    pub color_theme: &'static str,
    /// Names of [`crate::theme::ColorTheme::ALL`], in the same order.
    pub color_theme_names: [&'static str; 8],
    pub visual_effect: &'static str,
    /// Names of [`crate::theme::VisualEffect::ALL`], in the same order.
    pub visual_effect_names: [&'static str; 4],
    pub display: &'static str,
    pub board_aids: &'static str,
    /// Headings of [`crate::actions::SHORTCUT_GROUPS`], in the same order.
    pub shortcut_groups: [&'static str; 3],
    pub reset_defaults: &'static str,
    pub reset_defaults_desc: &'static str,
    pub reset: &'static str,
    pub toast_settings_reset: &'static str,
    pub appearance: &'static str,
    pub appearance_system: &'static str,
    pub appearance_light: &'static str,
    pub appearance_dark: &'static str,
    pub gameplay: &'static str,
    pub auto_candidates: &'static str,
    pub auto_candidates_desc: &'static str,
    pub highlight_conflicts: &'static str,
    pub highlight_conflicts_desc: &'static str,
    pub minimal_mode: &'static str,
    pub minimal_mode_desc: &'static str,
    pub animations: &'static str,
    pub animations_desc: &'static str,
    pub erase: &'static str,
    pub menu_settings: &'static str,

    // Colouring, filters and solving aids
    pub color: &'static str,
    pub pairs: &'static str,
    pub clear_colors: &'static str,
    pub set_all_singles: &'static str,
    pub solve_to_next: &'static str,
    /// `{}` = count.
    pub toast_singles_placed: &'static str,
    pub toast_no_singles: &'static str,

    // Solver settings and settings files
    pub section_solver: &'static str,
    pub solver_techniques: &'static str,
    pub solver_techniques_hint: &'static str,
    pub use_to_solve: &'static str,
    pub use_to_list: &'static str,
    pub move_up: &'static str,
    pub move_down: &'static str,
    pub uniqueness_rules: &'static str,
    pub uniqueness_rules_desc: &'static str,
    pub level_limits: &'static str,
    pub level_limits_desc: &'static str,
    pub search_limits: &'static str,
    /// Names of [`sudoku_solver::Limit::ALL`], in the same order.
    pub limit_names: [&'static str; 6],
    pub als_overlap: &'static str,
    pub als_overlap_desc: &'static str,
    pub reset_solver: &'static str,
    pub reset_solver_desc: &'static str,
    pub settings_file: &'static str,
    pub settings_file_desc: &'static str,
    pub load_file: &'static str,
    pub save_file: &'static str,
    pub toast_settings_imported: &'static str,
    pub toast_settings_exported: &'static str,
    pub toast_bad_settings: &'static str,
    pub toast_not_written: &'static str,
    /// `{}` = difficulty.
    pub toast_not_generated: &'static str,
    pub toast_no_step_enabled: &'static str,

    /// Descriptions for [`crate::actions::SHORTCUT_KEYS`], in the same order.
    pub shortcuts: [&'static str; 27],

    pub technique: fn(Technique) -> &'static str,
    pub technique_summary: fn(Technique) -> &'static str,
    pub difficulty_name: fn(Difficulty) -> &'static str,
    pub difficulty_blurb: fn(Difficulty) -> &'static str,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fill_replaces_in_order() {
        assert_eq!(fill("{} of {}", &[&1, &"x"]), "1 of x");
        assert_eq!(fill("no args {}", &[]), "no args {}");
    }

    #[test]
    fn every_language_names_every_technique() {
        for lang in Language::ALL {
            let s = lang.strings();
            for &t in Technique::ALL {
                assert!(!(s.technique)(t).is_empty());
                assert!(!(s.technique_summary)(t).is_empty());
            }
            for d in Difficulty::ALL {
                assert!(!(s.difficulty_name)(d).is_empty());
            }
            // Templates keep their placeholders.
            assert_eq!(s.generating.matches("{}").count(), 1, "{lang:?}");
            assert_eq!(s.steps_count.matches("{}").count(), 1, "{lang:?}");
            assert_eq!(s.singles_skipped.matches("{}").count(), 1, "{lang:?}");
            assert_eq!(s.filled_of.matches("{}").count(), 2, "{lang:?}");
            assert_eq!(s.givens_count.matches("{}").count(), 1, "{lang:?}");
            assert_eq!(s.toast_digit_twice.matches("{}").count(), 2, "{lang:?}");
            assert_eq!(s.toast_wrong_entry.matches("{}").count(), 1, "{lang:?}");
            for text in [s.singles_count, s.make_booklet, s.toast_booklet] {
                assert_eq!(text.matches("{}").count(), 1, "{lang:?}");
            }
            assert_eq!(s.toast_exercise.matches("{}").count(), 1, "{lang:?}");
            assert_eq!(s.pattern_impossible.matches("{}").count(), 1, "{lang:?}");
            assert_eq!(s.backdoors_none.matches("{}").count(), 1, "{lang:?}");
            assert_eq!(s.backdoors_more.matches("{}").count(), 1, "{lang:?}");
            assert_eq!(s.toast_not_generated.matches("{}").count(), 1, "{lang:?}");
        }
    }

    #[test]
    fn language_codes() {
        assert_eq!(Language::from_code("ja-JP"), Some(Language::Japanese));
        assert_eq!(Language::from_code("zh-Hans-CN"), Some(Language::Chinese));
        assert_eq!(Language::from_code("fr-FR"), None);
    }
}
