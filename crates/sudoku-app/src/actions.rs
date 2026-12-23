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
        OpenFile,
        SaveFile,
        CycleDigitFilter,
        CreateSavepoint,
        ShowSavepoints,
        NextExercise,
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
        ToggleColorMode,
        ToggleMinimalMode,
        TogglePairsFilter,
        SetAllSingles,
        SolveToNextTechnique,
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
        KeyBinding::new("cmd-o", OpenFile, ctx),
        KeyBinding::new("cmd-s", SaveFile, ctx),
        KeyBinding::new("f", CycleDigitFilter, ctx),
        KeyBinding::new("cmd-d", CreateSavepoint, ctx),
        KeyBinding::new("cmd-shift-d", ShowSavepoints, ctx),
        KeyBinding::new("cmd-shift-n", NextExercise, ctx),
        KeyBinding::new("p", TogglePause, ctx),
        KeyBinding::new("t", ToggleTheme, ctx),
        KeyBinding::new("c", ToggleCandidates, ctx),
        KeyBinding::new("cmd-r", ResetCandidates, ctx),
        KeyBinding::new("escape", Dismiss, ctx),
        KeyBinding::new("cmd-b", ToggleSidePanel, ctx),
        KeyBinding::new("l", NextLanguage, ctx),
        KeyBinding::new("cmd-,", OpenSettings, ctx),
        KeyBinding::new("o", ToggleColorMode, ctx),
        KeyBinding::new("m", ToggleMinimalMode, ctx),
        KeyBinding::new("b", TogglePairsFilter, ctx),
        KeyBinding::new("s", SetAllSingles, ctx),
        KeyBinding::new("shift-s", SolveToNextTechnique, ctx),
        KeyBinding::new("cmd-q", Quit, None),
    ]);
}

/// Keys shown in the shortcut list; descriptions come from
/// [`crate::i18n::Strings::shortcuts`] in the same order.
pub const SHORTCUT_KEYS: [&str; 27] = [
    "1 – 9",
    "⇧ 1 – 9",
    "⌘ click · drag",
    "⌫  0",
    "← ↑ → ↓",
    "N  Space",
    "O",
    "B",
    "H",
    "↩",
    "S",
    "⇧S",
    "C",
    "⌘R",
    "P",
    "T",
    "L",
    "⌘B",
    "M",
    "⌘,",
    "⌘Z  ⇧⌘Z",
    "⌘N",
    "⌘C  ⌘V",
    "⌘O  ⌘S",
    "F",
    "⌘D  ⇧⌘D",
    "⇧⌘N",
];

/// The shortcut list in groups, as indices into [`SHORTCUT_KEYS`]: board and
/// input, solving and aids, game and view. Headings come from
/// [`crate::i18n::Strings::shortcut_groups`].
pub const SHORTCUT_GROUPS: [&[usize]; 3] = [
    &[0, 1, 5, 2, 4, 3, 6, 20, 25, 22, 23],
    &[8, 9, 10, 11, 12, 13, 7, 24],
    &[21, 26, 14, 15, 18, 17, 16, 19],
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcut_groups_list_every_shortcut_once() {
        let mut seen: Vec<usize> = SHORTCUT_GROUPS.iter().flat_map(|g| g.iter().copied()).collect();
        seen.sort_unstable();
        assert_eq!(seen, (0..SHORTCUT_KEYS.len()).collect::<Vec<_>>());
    }
}
