//! English.

use super::Strings;
use sudoku_solver::{Difficulty, Technique};

pub const STRINGS: Strings = Strings {
    app_name: "Sudoku",

    new_game: "New game",
    undo_tip: "Undo (⌘Z)",
    redo_tip: "Redo (⇧⌘Z)",
    show_panel_tip: "Show side panel (⌘B)",
    hide_panel_tip: "Hide side panel (⌘B)",
    pause_tip: "Pause / new game (P)",
    resume_tip: "Resume (P)",
    badge_multiple: "Multiple solutions",
    badge_no_solution: "No solution",

    editor_banner: "Type the givens of your puzzle, then press Done.",
    cancel: "Cancel",
    done: "Done",
    previewing: "Previewing: {}",
    apply: "Apply",
    back_to_game: "Back to game",

    generating: "Generating a {} puzzle…",
    generating_detail: "Rating candidates with the logical solver",
    paused: "Paused",
    resume: "Continue",
    new_or_import: "New game / Import puzzle",
    import_section: "Import",
    history: "Game history",
    history_empty: "Games you play will be listed here.",
    status_in_progress: "In progress",
    status_solved: "Solved",
    progress: "progress",
    today: "Today",
    yesterday: "Yesterday",
    days_ago: "{} days ago",
    back: "Back",

    mode_notes: "Notes",
    hint: "Hint",

    toast_no_solution: "This puzzle has no solution",
    toast_multiple: "Warning: this puzzle has more than one solution",
    toast_digit_twice: "{} appears twice in {}",
    toast_min_givens: "Enter at least 17 givens",
    toast_wrong_entry: "Hint: the digit in {} is not correct",
    toast_no_step: "No step found — the candidates may be inconsistent",
    toast_candidates_recomputed: "Notes filled with all candidates",
    toast_copied: "Puzzle copied to the clipboard",
    toast_bad_clipboard: "The clipboard does not contain a valid puzzle",

    path_step_label: "step {} of the solution path",
    available_step: "available step",

    tab_hint: "Hint",
    tab_steps: "Steps",
    tab_path: "Path",
    tab_stats: "Stats",

    editor_title: "Enter your own puzzle",
    editor_text: "Select cells and type digits to place givens. The puzzle is checked for a unique solution when you press Done.",
    thinking: "Thinking…",
    thinking_text: "Searching for the simplest next step.",
    solved_title: "Solved",
    solved_text: "Start a new game whenever you are ready.",
    stuck_title: "Stuck?",
    stuck_text: "A hint first points at the area to look at. Ask again to see the full pattern, then apply it.",
    get_hint: "Get a hint",
    quick_tools: "Quick tools",
    shortcut: "Shortcut",
    hint_stage_area: "Look at the area",
    hint_stage_full: "Full pattern",
    restart: "Restart",
    fill_candidates: "Fill candidates",
    copy_puzzle: "Copy puzzle",
    paste_puzzle: "Paste puzzle",
    reveal_solution: "Reveal solution",
    show_pattern: "Show the pattern",
    dismiss: "Dismiss",
    apply_tip: "Apply this step (Enter)",

    finding_steps: "Finding every available step…",
    nothing_to_do: "Nothing to do",
    no_step_available: "No logical step is available.",
    filter_all: "All",
    filter_advanced: "Advanced",
    filter_singles: "Singles",
    previewing_badge: "Previewing",
    steps_count: "{} steps",
    steps_hint: "Click a step to preview it on the board.",
    no_matching_steps: "No matching steps",
    try_another_filter: "Try another filter.",
    solving_path: "Solving from the current position…",
    nothing_left: "Nothing left",
    grid_complete: "The grid is already complete.",
    solution_path: "Solution path",
    steps_left: "Steps left",
    hardest: "Hardest",
    key_techniques_only: "Key techniques only",
    singles_skipped: "{} singles",

    no_solution_title: "No solution",
    no_solution_text: "This puzzle cannot be solved.",
    multiple_title: "Multiple solutions",
    multiple_text: "The puzzle is not uniquely solvable, so it cannot be rated. Uniqueness techniques may give wrong results.",
    difficulty: "Difficulty",
    score: "Score",
    hardest_technique: "Hardest technique",
    logical_steps: "Logical steps",
    techniques_needed: "Techniques needed",
    rating: "Rating the puzzle…",
    this_game: "This game",
    filled_of: "{} / {} filled",
    givens_count: "{} givens",
    time: "Time",
    mistakes: "Mistakes",
    hints_used: "Hints used",
    waiting: "Waiting for a puzzle…",
    analysing: "Analysing",

    fish_body: "Fish body",
    fins: "Fins",
    chain_on: "Chain: on",
    chain_off: "Chain: off",
    wing_digit: "Wing digit",
    pivot_link: "Pivot / link",
    conclusion: "Conclusion",
    assumption: "Assumption",
    pattern: "Pattern",
    supporting: "Supporting",
    color_a: "Colour / set A",
    color_b: "Colour / set B",
    color_c: "Colour / set C",
    removed: "Removed",
    strong_link: "strong",
    weak_link: "weak link",

    enter_your_own: "Enter your own",
    solved_big: "Solved!",
    hints: "Hints",
    close: "Close",
    minimize_tip: "Minimize",
    maximize_tip: "Maximize",
    restore_tip: "Restore down",
    language: "Language",

    menu_game: "Game",
    menu_edit: "Edit",
    menu_view: "View",
    menu_help: "Help",
    menu_services: "Services",
    menu_quit: "Quit Sudoku",
    menu_new_game: "New Game…",
    menu_pause: "Pause",
    menu_undo: "Undo",
    menu_redo: "Redo",
    menu_toggle_notes: "Toggle Notes Mode",
    menu_recompute: "Fill Candidates",
    menu_toggle_candidates: "Show All Candidates",
    menu_toggle_theme: "Toggle Light / Dark",
    menu_toggle_panel: "Show / Hide Side Panel",
    menu_next_language: "Next Language",

    settings_tip: "Settings (⌘,)",
    settings_title: "Settings",
    settings_nav_group: "Preferences",
    settings_open_hint: "Open settings",
    section_shortcuts: "Shortcuts",
    section_general: "General",
    appearance_subtitle: "Theme, layout and motion.",
    gameplay_subtitle: "Aids shown on the board while you solve.",
    shortcuts_subtitle: "Keyboard commands for the board, solving aids and the window.",
    general_subtitle: "Language and default preferences.",
    theme: "Theme",
    display: "Display",
    board_aids: "Board aids",
    shortcut_groups: ["Board & input", "Solving & aids", "Game & view"],
    reset_defaults: "Reset to defaults",
    reset_defaults_desc: "Restore every preference. Saved games and history are kept.",
    reset: "Reset",
    toast_settings_reset: "Preferences restored to defaults",
    appearance: "Appearance",
    appearance_system: "System",
    appearance_light: "Light",
    appearance_dark: "Dark",
    gameplay: "Gameplay",
    auto_candidates: "Show all candidates",
    auto_candidates_desc: "Display every possible candidate instead of your own notes.",
    highlight_conflicts: "Highlight conflicts",
    highlight_conflicts_desc: "Show digits that repeat in a row, column or box in red.",
    erase: "Erase",
    menu_settings: "Settings…",
    color: "Color",
    pairs: "Pairs",
    clear_colors: "Clear colors",
    set_all_singles: "Set all singles",
    solve_to_next: "Solve to next technique",
    toast_singles_placed: "Placed {} singles",
    toast_no_singles: "No singles to place",
    minimal_mode: "Minimalist mode",
    minimal_mode_desc: "Show only the board. Left-click a cell to enter a digit, right-click to write notes (in every selected cell).",
    animations: "Animations",
    animations_desc: "Animate selection, digits, dialogs and the side panel.",

    shortcuts: [
        "Enter digit (or pencil mark in notes mode)",
        "Toggle pencil mark",
        "Select several cells",
        "Erase",
        "Move selection",
        "Toggle notes mode",
        "Color mode (1–6 pick a color)",
        "Highlight cells with two notes",
        "Hint (press again for more detail)",
        "Apply hint",
        "Set all singles",
        "Solve to the next technique",
        "Show all candidates",
        "Fill candidates into notes",
        "Pause",
        "Toggle light / dark",
        "Switch language",
        "Show / hide side panel",
        "Toggle minimalist mode",
        "Settings",
        "Undo / redo",
        "New game",
        "Copy / paste puzzle",
    ],

    technique: |t| t.name(),
    technique_summary,
    category: |c| c.name(),
    difficulty_name: |d| d.name(),
    difficulty_blurb,
};

fn difficulty_blurb(d: Difficulty) -> &'static str {
    match d {
        Difficulty::Easy => "Singles only — a relaxing warm-up",
        Difficulty::Medium => "Locked candidates and subsets",
        Difficulty::Hard => "Fish, wings, colouring and uniqueness",
        Difficulty::Unfair => "Chains and almost locked sets",
        Difficulty::Extreme => "Forcing chains and beyond",
    }
}

fn technique_summary(t: Technique) -> &'static str {
    use Technique::*;
    match t {
        FullHouse => "A unit has a single empty cell left; it takes the missing digit.",
        NakedSingle => "Only one candidate remains in a cell.",
        HiddenSingle => "A digit fits in only one cell of a row, column or box.",
        LockedPair | LockedTriple => {
            "A naked subset sits in the intersection of a box and a line, clearing both units."
        }
        LockedCandidatesPointing => "Within a box a digit is confined to one line, so the rest of that line loses it.",
        LockedCandidatesClaiming => "Within a line a digit is confined to one box, so the rest of that box loses it.",
        NakedPair | NakedTriple | NakedQuadruple => {
            "N cells in a unit share exactly N candidates; those digits leave the other cells of the unit."
        }
        HiddenPair | HiddenTriple | HiddenQuadruple => {
            "N digits fit only in N cells of a unit; those cells can hold nothing else."
        }
        XWing | Swordfish | Jellyfish => {
            "A digit in N lines is confined to N crossing lines, which then lose it everywhere else."
        }
        FinnedXWing | FinnedSwordfish | FinnedJellyfish | SashimiXWing | SashimiSwordfish | SashimiJellyfish => {
            "A fish with extra 'fin' candidates: cells seeing both the fish and its fins lose the digit."
        }
        RemotePair => "A chain of identical bivalue cells alternates digits; cells seeing both ends lose both.",
        BugPlusOne => "All cells but one are bivalue; the extra cell must avoid the deadly pattern.",
        Skyscraper | TwoStringKite | TurbotFish => {
            "Two strong links joined by a weak link: one end must be true, so cells seeing both ends lose the digit."
        }
        EmptyRectangle => "A box's candidates form a cross that, with a strong link, rules out a cell.",
        WWing => "Two identical bivalue cells connected by a strong link: one of them holds the other digit.",
        XyWing => "A pivot and two pincers: whichever way the pivot goes, one pincer holds the shared digit.",
        XyzWing => "Like an XY-Wing with a three-candidate pivot; cells seeing all three lose the digit.",
        UniqueRectangle1 | UniqueRectangle2 | UniqueRectangle4 | UniqueRectangle5 | UniqueRectangle6
        | HiddenRectangle => "Four cells must not form a deadly pattern that would allow two solutions.",
        UniqueRectangle3 => {
            "The extra digits of two rectangle cells act as one cell that forms a naked subset with other cells of their unit."
        }
        AvoidableRectangle1 | AvoidableRectangle2 => {
            "Solved (non-given) cells must not complete a deadly pattern, or their digits could be swapped."
        }
        SueDeCoq => {
            "Cells in a box-line intersection share their digits with cells of the line and of the box, locking them in both units."
        }
        SimpleColors => {
            "Colour a digit's conjugate pairs; a colour that contradicts itself, or cells seeing both colours, can be cleared."
        }
        MultiColors => "Two colour clusters interact through a weak link and exclude candidates.",
        XChain => "A single-digit chain of alternating strong and weak links: one end is true.",
        XyChain => "A chain through bivalue cells: one of its two end candidates is true.",
        NiceLoop => "An alternating inference chain: at least one end is true (or a loop locks every link).",
        AlsXz => "Two almost locked sets linked by a restricted common digit lock their shared digit.",
        AlsXyWing => "Three almost locked sets chained by two restricted commons.",
        AlsXyChain => {
            "A chain of almost locked sets: the first or the last one is locked, so they lock a shared digit."
        }
        ForcingChain => "Following the consequences of an assumption leads to a contradiction or a forced value.",
        BruteForce => "No logical technique applies; the solution value is placed directly.",
    }
}
