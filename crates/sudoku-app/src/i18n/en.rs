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

    tab_steps: "Steps",
    tab_path: "Path",
    tab_stats: "Stats",
    tab_cell: "Cell",
    no_cell: "No cell selected",
    no_cell_text: "Select a cell on the board to see it enlarged.",
    given_cell: "Given",
    cell_digit: "Digit",
    section_board: "Board",
    symbols: "Shown as",
    symbol_names: ["Digits", "Colors"],
    board_colors: "Colors",
    board_colors_text: "Changes apply to the current light or dark appearance and stay when you switch the color theme.",
    board_part_names: [
        "Givens",
        "Your digits",
        "Notes",
        "Cells",
        "Selected digit",
        "Box lines",
        "Cell lines",
    ],
    restore_color: "Restore",
    board_font: "Font",
    default_font: "Default",

    editor_title: "Enter your own puzzle",
    editor_text: "Select cells and type digits to place givens. The puzzle is checked for a unique solution when you press Done.",
    thinking: "Thinking…",
    get_hint: "Get a hint",
    restart: "Restart",
    copy_puzzle: "Copy puzzle",
    paste_puzzle: "Paste puzzle",
    open_file: "Open file…",
    share: "Share & export",
    print: "Print & pictures",
    picture: "Picture",
    save_picture: "Save picture…",
    document: "PDF document",
    this_puzzle: "This puzzle…",
    print_solution: "Solution path…",
    singles_count: "Singles: {}",
    booklet: "Booklet of new puzzles",
    per_page: "Puzzles per page",
    print_ratings: "Level and score",
    print_candidates: "Candidates filled in",
    print_solutions: "Solutions at the end",
    print_fold: "Arrange pages to fold",
    solutions: "Solutions",
    make_booklet: "Make booklet ({})…",
    making_booklet: "Making the booklet…",
    making_booklet_detail: "Every puzzle is generated and rated.",
    toast_booklet: "Booklet saved, puzzles: {}",
    toast_no_booklet: "No puzzles could be generated",
    training: "Training",
    training_modes: ["Learn", "Practise"],
    training_mode_texts: [
        "Starts right before a chosen technique, with all candidates filled in.",
        "Starts at the givens; a chosen technique helps on the way to the solution.",
    ],
    start_exercise: "Start exercise",
    next_exercise: "Next Exercise",
    searching_exercise: "Searching for an exercise…",
    searching_exercise_detail: "Rare techniques can take a while.",
    toast_exercise: "Find the next step: {}",
    savepoints: "Savepoints",
    savepoints_text: "Positions of this game to return to. Going back can be undone.",
    create_savepoint: "Create Savepoint",
    exercise_start: "Start of the exercise",
    delete: "Delete",
    toast_savepoint: "Savepoint created",
    digit_filter: "Selected digit",
    digit_filter_names: ["Digits only", "Possible cells", "Excluded cells"],
    remaining_difficulty: "Remaining difficulty",
    remaining_difficulty_desc: "Rates the rest of the puzzle in the Stats tab after every move. This can give away wrong digits.",
    section_puzzles: "New puzzles",
    symmetry: "Arrangement of the givens",
    symmetry_names: [
        "Half turn",
        "Quarter turn",
        "Left–right",
        "Top–bottom",
        "Both mirrors",
        "Diagonal",
        "All",
        "None",
    ],
    own_pattern: "Your own pattern",
    use_pattern: "Use this pattern",
    use_pattern_desc: "New puzzles have their givens in exactly these cells.",
    pattern_ready: "Unusual patterns and difficult levels can take long or yield nothing.",
    pattern_impossible: "Not used yet: a unique puzzle needs at least {} givens and no two empty rows or columns through the same box.",
    pattern_hint: "Click cells to add or remove givens. The arrangement above is kept.",
    pattern_from_game: "Copy from this puzzle",
    pattern_clear: "Clear",
    copy_as: "Copy as",
    save_as: "Save as…",
    format_names: [
        "Givens in one line",
        "All digits in one line",
        "Grid with candidates",
        "Candidates and next step",
        "HoDoKu library line",
        "SimpleSudoku",
    ],
    file_names: ["HoDoKu", "SimpleSudoku", "Text with candidates"],
    toast_bad_file: "This file does not contain a valid puzzle",
    toast_file_saved: "Puzzle saved",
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
    backdoors: "Backdoors",
    backdoors_text: "A few digits, or a few eliminated candidates, after which singles solve the rest.",
    backdoor_kinds: ["Digits", "Eliminations"],
    backdoors_searching: "Searching…",
    backdoors_none: "None with up to {}",
    backdoors_not_needed: "Singles are enough",
    backdoors_more: "and {} more",
    rating: "Rating the puzzle…",
    this_game: "This game",
    filled_of: "{} / {} filled",
    givens_count: "{} givens",
    time: "Time",
    mistakes: "Mistakes",
    hints_used: "Hints used",
    waiting: "Waiting for a puzzle…",
    analysing: "Analysing",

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
    settings_open_hint: "Open settings",
    section_shortcuts: "Shortcuts",
    section_general: "General",
    theme: "Theme",
    color_theme: "Color theme",
    color_theme_names: [
        "Indigo",
        "Ocean",
        "Forest",
        "Plum",
        "Sepia",
        "Nord",
        "Solarized",
        "Graphite",
    ],
    visual_effect: "Window effect",
    visual_effect_names: ["Solid", "Frosted glass", "Acrylic", "Liquid glass"],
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

    section_solver: "Solver",
    solver_techniques: "Techniques",
    solver_techniques_hint: "Tried from top to bottom. Drag a technique to move it, click it to change its level and score.",
    use_to_solve: "Solve",
    use_to_list: "List",
    move_up: "Move up",
    move_down: "Move down",
    uniqueness_rules: "Uniqueness techniques",
    uniqueness_rules_desc: "Use techniques that rely on the puzzle having a single solution.",
    level_limits: "Highest score per level",
    level_limits_desc: "A puzzle with a higher score moves up a level. Hold ⇧ for larger steps.",
    search_limits: "Search limits",
    limit_names: [
        "Fins of large fish",
        "Endo fins",
        "Kraken fish size",
        "Kraken fish fins",
        "Links of a chain",
        "Sets of an ALS chain",
    ],
    als_overlap: "Overlapping almost locked sets",
    als_overlap_desc: "Let the sets of one step share cells. Finds more steps, but takes longer.",
    reset_solver: "Reset the solver",
    reset_solver_desc: "Restore the techniques, their order and ratings, and the search limits.",
    settings_file: "Settings file",
    settings_file_desc: "Keep your preferences in a file or load them from one. HoDoKu's .hcfg files change the solver only.",
    load_file: "Import…",
    save_file: "Export…",
    toast_settings_imported: "Settings imported",
    toast_settings_exported: "Settings exported",
    toast_bad_settings: "This is not a settings file",
    toast_not_written: "The file could not be written",
    toast_not_generated: "No {} puzzle found with these solver settings",
    toast_no_step_enabled: "No step found with the enabled techniques",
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
        "Open / save file",
        "What the selected digit marks",
        "Create savepoint / show them",
        "Next exercise",
    ],

    technique: |t| t.name(),
    technique_summary,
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
        XWing | Swordfish | Jellyfish | Squirmbag | Whale | Leviathan => {
            "A digit in N lines is confined to N crossing lines, which then lose it everywhere else."
        }
        FinnedXWing | FinnedSwordfish | FinnedJellyfish | SashimiXWing | SashimiSwordfish | SashimiJellyfish
        | FinnedSquirmbag | SashimiSquirmbag | FinnedWhale | SashimiWhale | FinnedLeviathan | SashimiLeviathan => {
            "A fish with extra 'fin' candidates: cells seeing both the fish and its fins lose the digit."
        }
        RemotePair => "A chain of identical bivalue cells alternates digits; cells seeing both ends lose both.",
        BugPlusOne => "All cells but one are bivalue; the extra cell must avoid the deadly pattern.",
        Skyscraper | TwoStringKite | TurbotFish => {
            "Two strong links joined by a weak link: one end must be true, so cells seeing both ends lose the digit."
        }
        DualTwoStringKite => {
            "Two 2-String Kites through the same two cells of a box, which eliminate different candidates."
        }
        DualEmptyRectangle => "Two Empty Rectangles in the same box, which eliminate different candidates.",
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
        GroupedNiceLoop => {
            "A chain that also passes through groups: cells in a box and a line that count as one, because one of them holds the digit."
        }
        AlsXz => "Two almost locked sets linked by a restricted common digit lock their shared digit.",
        AlsXyWing => "Three almost locked sets chained by two restricted commons.",
        AlsXyChain => {
            "A chain of almost locked sets: the first or the last one is locked, so they lock a shared digit."
        }
        DeathBlossom => {
            "Each candidate of a cell sees its places in an almost locked set of its own. Whichever is true, one of the sets is locked, so a digit they all share leaves the cells that see it in every set."
        }
        FrankenXWing | FrankenSwordfish | FrankenJellyfish | FrankenSquirmbag | FrankenWhale | FrankenLeviathan => {
            "A fish whose sets may be boxes as well as lines. Each cover set gets its digit from the base sets, so its other candidates go."
        }
        FinnedFrankenXWing
        | FinnedFrankenSwordfish
        | FinnedFrankenJellyfish
        | FinnedFrankenSquirmbag
        | FinnedFrankenWhale
        | FinnedFrankenLeviathan => {
            "A fish using boxes, with extra 'fin' candidates: either the fish or a fin is true, so cells ruled out by both lose the digit."
        }
        MutantXWing | MutantSwordfish | MutantJellyfish | MutantSquirmbag | MutantWhale | MutantLeviathan => {
            "A fish that mixes rows and columns, and perhaps boxes, within its sets. Each cover set gets its digit from the base sets, so its other candidates go."
        }
        FinnedMutantXWing
        | FinnedMutantSwordfish
        | FinnedMutantJellyfish
        | FinnedMutantSquirmbag
        | FinnedMutantWhale
        | FinnedMutantLeviathan => {
            "A mutant fish with extra 'fin' candidates: either the fish or a fin is true, so cells ruled out by both lose the digit."
        }
        KrakenFish1 => {
            "A finned fish where a chain leads from every fin to the same elimination that the fish itself makes."
        }
        KrakenFish2 => {
            "The digit of one cover set is in the fish or in a fin, and a chain leads from each of these places to the same elimination."
        }
        ForcingChain => {
            "Following chains from an assumption leads to a contradiction, or every possible case leads to the same result."
        }
        ForcingNet => {
            "Like a forcing chain, but some conclusions need several earlier ones together, so the chains branch and join."
        }
        TemplateSet => {
            "A template is a way to place a digit in the whole grid. A cell that is part of every remaining template holds the digit."
        }
        TemplateDelete => {
            "A template is a way to place a digit in the whole grid. A candidate that is part of no remaining template goes."
        }
        BruteForce => "No logical technique applies; the solution value is placed directly.",
    }
}
