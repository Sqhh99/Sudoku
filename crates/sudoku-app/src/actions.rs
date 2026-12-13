//! Keyboard-driven commands and their default bindings.

use gpui::{App, KeyBinding, actions};

/// Key context of the main window.
pub const CONTEXT: &str = "Sudoku";

actions!(
    sudoku,
    [
        NewGame,
        Undo,
        Redo,
        Hint,
        ApplyHint,
        ToggleNotes,
        Erase,
        MoveUp,
        MoveDown,
        MoveLeft,
        MoveRight,
        CopyPuzzle,
        PastePuzzle,
        TogglePause,
        ToggleTheme,
        ToggleCandidates,
        ResetCandidates,
        Restart,
        RevealSolution,
        Dismiss,
        ToggleSidePanel,
        NextLanguage,
        OpenSettings,
        Quit,
    ]
);

pub fn bind_keys(cx: &mut App) {
    let ctx = Some(CONTEXT);
    cx.bind_keys([
        KeyBinding::new("cmd-n", NewGame, ctx),
        KeyBinding::new("cmd-z", Undo, ctx),
        KeyBinding::new("cmd-shift-z", Redo, ctx),
        KeyBinding::new("h", Hint, ctx),
        KeyBinding::new("enter", ApplyHint, ctx),
        KeyBinding::new("n", ToggleNotes, ctx),
        KeyBinding::new("space", ToggleNotes, ctx),
        KeyBinding::new("backspace", Erase, ctx),
        KeyBinding::new("delete", Erase, ctx),
        KeyBinding::new("0", Erase, ctx),
        KeyBinding::new("up", MoveUp, ctx),
        KeyBinding::new("down", MoveDown, ctx),
        KeyBinding::new("left", MoveLeft, ctx),
        KeyBinding::new("right", MoveRight, ctx),
        KeyBinding::new("cmd-c", CopyPuzzle, ctx),
        KeyBinding::new("cmd-v", PastePuzzle, ctx),
        KeyBinding::new("p", TogglePause, ctx),
        KeyBinding::new("t", ToggleTheme, ctx),
        KeyBinding::new("c", ToggleCandidates, ctx),
        KeyBinding::new("cmd-r", ResetCandidates, ctx),
        KeyBinding::new("escape", Dismiss, ctx),
        KeyBinding::new("cmd-b", ToggleSidePanel, ctx),
        KeyBinding::new("l", NextLanguage, ctx),
        KeyBinding::new("cmd-,", OpenSettings, ctx),
        KeyBinding::new("cmd-q", Quit, None),
    ]);
}

/// Keys shown in the shortcut list; descriptions come from
/// [`crate::i18n::Strings::shortcuts`] in the same order.
pub const SHORTCUT_KEYS: [&str; 18] = [
    "1 – 9",
    "⇧ 1 – 9",
    "⌘ click · drag",
    "⌫  0",
    "← ↑ → ↓",
    "N  Space",
    "H",
    "↩",
    "C",
    "⌘R",
    "P",
    "T",
    "L",
    "⌘B",
    "⌘,",
    "⌘Z  ⇧⌘Z",
    "⌘N",
    "⌘C  ⌘V",
];
