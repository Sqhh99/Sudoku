//! The macOS menu bar, rebuilt whenever the language changes.

use crate::actions::*;
use crate::i18n::tr;
use gpui::{App, Menu, MenuItem, SystemMenuType};

pub fn install(cx: &mut App) {
    let t = tr(cx);
    cx.set_menus([
        Menu::new(t.app_name).items([
            MenuItem::action(t.menu_settings, OpenSettings),
            MenuItem::separator(),
            MenuItem::os_submenu(t.menu_services, SystemMenuType::Services),
            MenuItem::separator(),
            MenuItem::action(t.menu_quit, Quit),
        ]),
        Menu::new(t.menu_game).items([
            MenuItem::action(t.menu_new_game, NewGame),
            MenuItem::action(t.next_exercise, NextExercise),
            MenuItem::separator(),
            MenuItem::action(t.open_file, OpenFile),
            MenuItem::action(t.save_as, SaveFile),
            MenuItem::action(t.restart, Restart),
            MenuItem::separator(),
            MenuItem::action(t.copy_puzzle, CopyPuzzle),
            MenuItem::action(t.paste_puzzle, PastePuzzle),
            MenuItem::separator(),
            MenuItem::action(t.menu_pause, TogglePause),
            MenuItem::action(t.reveal_solution, RevealSolution),
        ]),
        Menu::new(t.menu_edit).items([
            MenuItem::action(t.menu_undo, Undo),
            MenuItem::action(t.menu_redo, Redo),
            MenuItem::separator(),
            MenuItem::action(t.create_savepoint, CreateSavepoint),
            MenuItem::action(t.savepoints, ShowSavepoints),
            MenuItem::separator(),
            MenuItem::action(t.menu_toggle_notes, ToggleNotes),
            MenuItem::action(t.menu_recompute, ResetCandidates),
            MenuItem::separator(),
            MenuItem::action(t.set_all_singles, SetAllSingles),
            MenuItem::action(t.solve_to_next, SolveToNextTechnique),
        ]),
        Menu::new(t.menu_view).items([
            MenuItem::action(t.menu_toggle_panel, ToggleSidePanel),
            MenuItem::action(t.minimal_mode, ToggleMinimalMode),
            MenuItem::action(t.menu_toggle_candidates, ToggleCandidates),
            MenuItem::action(t.digit_filter, CycleDigitFilter),
            MenuItem::action(t.menu_toggle_theme, ToggleTheme),
            MenuItem::action(t.menu_next_language, NextLanguage),
        ]),
        Menu::new(t.menu_help).items([MenuItem::action(t.get_hint, Hint)]),
    ]);
}
