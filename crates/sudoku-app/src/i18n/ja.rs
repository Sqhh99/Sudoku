//! 日本語 (Japanese).

use super::Strings;
use sudoku_solver::{Difficulty, Technique};

pub const STRINGS: Strings = Strings {
    app_name: "数独",

    new_game: "新しいゲーム",
    undo_tip: "元に戻す (⌘Z)",
    redo_tip: "やり直す (⇧⌘Z)",
    show_panel_tip: "サイドパネルを表示 (⌘B)",
    hide_panel_tip: "サイドパネルを隠す (⌘B)",
    pause_tip: "一時停止 / 新しいゲーム (P)",
    resume_tip: "再開 (P)",
    badge_multiple: "複数解あり",
    badge_no_solution: "解なし",

    editor_banner: "問題のヒント数字を入力し、「完了」を押してください。",
    cancel: "キャンセル",
    done: "完了",
    previewing: "プレビュー中: {}",
    apply: "適用",
    back_to_game: "ゲームに戻る",

    generating: "{}の問題を生成中…",
    generating_detail: "論理ソルバーで難易度を判定しています",
    paused: "一時停止中",
    resume: "続ける",
    new_or_import: "新しいゲーム / 問題を取り込む",
    import_section: "取り込む",
    history: "プレイ履歴",
    history_empty: "プレイしたゲームがここに表示されます。",
    status_in_progress: "プレイ中",
    status_solved: "クリア",
    progress: "進捗",
    today: "今日",
    yesterday: "昨日",
    days_ago: "{}日前",
    back: "戻る",

    mode_notes: "メモ",
    hint: "ヒント",

    toast_no_solution: "この問題には解がありません",
    toast_multiple: "注意: この問題には複数の解があります",
    toast_digit_twice: "{} が {} に 2 回出現しています",
    toast_min_givens: "ヒント数字を 17 個以上入力してください",
    toast_wrong_entry: "ヒント: {} の数字は正しくありません",
    toast_no_step: "手が見つかりません。候補が矛盾している可能性があります",
    toast_candidates_recomputed: "すべての候補をメモに埋めました",
    toast_copied: "問題をクリップボードにコピーしました",
    toast_bad_clipboard: "クリップボードに有効な問題がありません",

    path_step_label: "解答手順のステップ {}",
    available_step: "使える手",

    tab_steps: "手筋",
    tab_path: "手順",
    tab_stats: "統計",
    tab_cell: "マス",
    no_cell: "マスが選ばれていません",
    no_cell_text: "盤面のマスを選ぶと、ここに大きく表示されます。",
    given_cell: "ヒント数字",
    cell_digit: "数字",
    section_board: "盤面",
    symbols: "表示方法",
    symbol_names: ["数字", "色"],
    board_colors: "色",
    board_colors_text: "変更は現在のライト／ダーク表示に適用され、カラーテーマを変えても残ります。",
    board_part_names: [
        "ヒント数字",
        "自分の数字",
        "メモ",
        "マス",
        "選んだ数字",
        "ブロックの線",
        "マスの線",
    ],
    restore_color: "元に戻す",
    board_font: "フォント",
    default_font: "標準",

    editor_title: "問題を入力",
    editor_text: "マスを選んで数字を入力し、ヒント数字を配置します。「完了」を押すと解が一つだけか確認します。",
    thinking: "考え中…",
    get_hint: "ヒントを見る",
    restart: "最初から",
    copy_puzzle: "問題をコピー",
    paste_puzzle: "問題を貼り付け",
    open_file: "ファイルを開く…",
    share: "共有と書き出し",
    print: "印刷と画像",
    picture: "画像",
    save_picture: "画像を保存…",
    document: "PDF 文書",
    this_puzzle: "この問題…",
    print_solution: "解き方の手順…",
    singles_count: "シングル: {}",
    booklet: "新しい問題の冊子",
    per_page: "1 ページの問題数",
    print_ratings: "難易度とスコア",
    print_candidates: "候補を記入する",
    print_solutions: "最後に解答を付ける",
    print_fold: "折って綴じる順に並べる",
    solutions: "解答",
    make_booklet: "冊子を作成（{} 問）…",
    making_booklet: "冊子を作成しています…",
    making_booklet_detail: "1 問ずつ作成し、難易度を評価しています。",
    toast_booklet: "冊子を保存しました（{} 問）",
    toast_no_booklet: "問題を作成できませんでした",
    training: "トレーニング",
    training_modes: ["学ぶ", "練習する"],
    training_mode_texts: [
        "選んだ手筋の直前の盤面から始めます。候補はすべて記入済みです。",
        "ヒント数字だけの盤面から始めます。解く途中で選んだ手筋が使えます。",
    ],
    start_exercise: "開始する",
    next_exercise: "次の練習問題",
    searching_exercise: "練習問題を探しています…",
    searching_exercise_detail: "めずらしい手筋では時間がかかることがあります。",
    toast_exercise: "次の一手を探しましょう: {}",
    savepoints: "セーブポイント",
    savepoints_text: "この問題の途中の盤面に戻れます。戻る操作は取り消せます。",
    create_savepoint: "セーブポイントを作成",
    exercise_start: "練習問題の開始時",
    delete: "削除",
    toast_savepoint: "セーブポイントを作成しました",
    digit_filter: "選んだ数字の表示",
    digit_filter_names: ["数字のみ", "入るマス", "入らないマス"],
    remaining_difficulty: "残りの難易度",
    remaining_difficulty_desc: "一手ごとに残りの部分を評価して「統計」タブに表示します。間違った数字に気づく手がかりになることがあります。",
    section_puzzles: "新しい問題",
    symmetry: "ヒント数字の配置",
    symmetry_names: [
        "180° 回転",
        "90° 回転",
        "左右対称",
        "上下対称",
        "上下左右対称",
        "対角線",
        "すべて",
        "なし",
    ],
    own_pattern: "自分で決める配置",
    use_pattern: "この配置を使う",
    use_pattern_desc: "新しい問題のヒント数字を、ちょうどこのマスに置きます。",
    pattern_ready: "変わった配置や高い難易度では、時間がかかるか、見つからないことがあります。",
    pattern_impossible: "まだ使えません。解を 1 つにするには {} 個以上のヒント数字が必要で、同じブロックを通る行や列を 2 本以上空にはできません。",
    pattern_hint: "マスをクリックしてヒント数字を追加・削除します。上の対称性は保たれます。",
    pattern_from_game: "この問題から写す",
    pattern_clear: "消去",
    copy_as: "形式を選んでコピー",
    save_as: "別名で保存…",
    format_names: [
        "ヒント数字を 1 行で",
        "すべての数字を 1 行で",
        "候補つきの盤面",
        "候補と次の一手",
        "HoDoKu ライブラリ形式",
        "SimpleSudoku",
    ],
    file_names: ["HoDoKu", "SimpleSudoku", "候補つきテキスト"],
    toast_bad_file: "このファイルに有効な問題がありません",
    toast_file_saved: "問題を保存しました",
    reveal_solution: "答えを表示",
    show_pattern: "パターンを表示",
    dismiss: "閉じる",
    apply_tip: "この手を適用 (Enter)",

    finding_steps: "使えるすべての手を探しています…",
    nothing_to_do: "手がありません",
    no_step_available: "使える論理的な手がありません。",
    filter_all: "すべて",
    filter_advanced: "上級",
    filter_singles: "シングル",
    previewing_badge: "プレビュー中",
    steps_count: "{} 手",
    no_matching_steps: "該当する手はありません",
    try_another_filter: "別のフィルターを選んでください。",
    solving_path: "現在の局面から解いています…",
    nothing_left: "残りなし",
    grid_complete: "盤面はすでに完成しています。",
    solution_path: "解答手順",
    steps_left: "残り手数",
    hardest: "最難",
    key_techniques_only: "主要な手筋のみ",
    singles_skipped: "シングル {} 手",

    no_solution_title: "解なし",
    no_solution_text: "この問題は解けません。",
    multiple_title: "複数解",
    multiple_text: "解が一つに定まらないため難易度を判定できません。一意性を使う手筋は誤った結果になる場合があります。",
    difficulty: "難易度",
    score: "スコア",
    hardest_technique: "最難の手筋",
    logical_steps: "論理手数",
    techniques_needed: "必要な手筋",
    backdoors: "バックドア",
    backdoors_text: "いくつかの数字、または候補の除外だけで、残りがシングルで解けるもの。",
    backdoor_kinds: ["数字", "除外"],
    backdoors_searching: "探しています…",
    backdoors_none: "{} 個以内では見つかりません",
    backdoors_not_needed: "シングルだけで解けます",
    backdoors_more: "ほか {} 組",
    rating: "難易度を判定中…",
    this_game: "このゲーム",
    filled_of: "{} / {} マス入力",
    givens_count: "ヒント数 {}",
    time: "時間",
    mistakes: "ミス",
    hints_used: "使ったヒント",
    waiting: "問題を待っています…",
    analysing: "分析中",

    enter_your_own: "自分で入力",
    solved_big: "クリア！",
    hints: "ヒント",
    close: "閉じる",
    minimize_tip: "最小化",
    maximize_tip: "最大化",
    restore_tip: "元のサイズに戻す",
    language: "言語",

    menu_game: "ゲーム",
    menu_edit: "編集",
    menu_view: "表示",
    menu_help: "ヘルプ",
    menu_services: "サービス",
    menu_quit: "数独を終了",
    menu_new_game: "新しいゲーム…",
    menu_pause: "一時停止",
    menu_undo: "元に戻す",
    menu_redo: "やり直す",
    menu_toggle_notes: "メモモードの切り替え",
    menu_recompute: "候補を埋める",
    menu_toggle_candidates: "すべての候補を表示",
    menu_toggle_theme: "ライト / ダーク切り替え",
    menu_toggle_panel: "サイドパネルの表示 / 非表示",
    menu_next_language: "次の言語",

    settings_tip: "設定 (⌘,)",
    settings_title: "設定",
    settings_open_hint: "設定を開く",
    section_shortcuts: "ショートカット",
    section_general: "一般",
    theme: "テーマ",
    color_theme: "配色",
    color_theme_names: [
        "インディゴ",
        "オーシャン",
        "フォレスト",
        "プラム",
        "セピア",
        "Nord",
        "Solarized",
        "グラファイト",
    ],
    visual_effect: "ウィンドウ効果",
    visual_effect_names: ["単色", "すりガラス", "アクリル", "リキッドガラス"],
    display: "表示",
    board_aids: "盤面の補助",
    shortcut_groups: ["盤面と入力", "解法と補助", "ゲームと表示"],
    reset_defaults: "初期設定に戻す",
    reset_defaults_desc: "すべての設定を元に戻します。保存したゲームと履歴は残ります。",
    reset: "リセット",
    toast_settings_reset: "設定を初期状態に戻しました",
    appearance: "外観",
    appearance_system: "システム",
    appearance_light: "ライト",
    appearance_dark: "ダーク",
    gameplay: "ゲームプレイ",
    auto_candidates: "すべての候補を表示",
    auto_candidates_desc: "自分のメモの代わりに、入りうる候補をすべて表示します。",
    highlight_conflicts: "重複を強調表示",
    highlight_conflicts_desc: "行・列・ブロック内で重複している数字を赤で表示します。",
    erase: "消去",
    menu_settings: "設定…",
    color: "色",
    pairs: "ペア",
    clear_colors: "色をすべて消す",
    set_all_singles: "全シングル配置",
    solve_to_next: "次の手筋まで解く",
    toast_singles_placed: "シングルを {} 個配置しました",
    toast_no_singles: "配置できるシングルはありません",

    section_solver: "ソルバー",
    solver_techniques: "手筋",
    solver_techniques_hint: "上から順に試します。ドラッグで順番を、クリックで難易度とスコアを変更できます。",
    use_to_solve: "解く",
    use_to_list: "一覧",
    move_up: "上へ移動",
    move_down: "下へ移動",
    uniqueness_rules: "一意性の手筋",
    uniqueness_rules_desc: "解がただ一つであることを利用する手筋を使います。",
    level_limits: "難易度ごとの最高スコア",
    level_limits_desc: "スコアがこれを超えると一つ上の難易度になります。⇧ を押しながらで大きく変更します。",
    search_limits: "探索の上限",
    limit_names: [
        "大きなフィッシュのフィン",
        "エンドフィン",
        "クラーケンフィッシュのサイズ",
        "クラーケンフィッシュのフィン",
        "チェーンのリンク数",
        "ALS チェーンの集合数",
    ],
    als_overlap: "ALS の重なり",
    als_overlap_desc: "一つの手順の ALS がマスを共有することを許します。見つかる手順は増えますが、時間がかかります。",
    reset_solver: "ソルバーをリセット",
    reset_solver_desc: "手筋、その順番と評価、探索の上限を元に戻します。",
    settings_file: "設定ファイル",
    settings_file_desc: "設定をファイルに保存したり、ファイルから読み込んだりします。HoDoKu の .hcfg はソルバーの設定だけを変更します。",
    load_file: "読み込む…",
    save_file: "書き出す…",
    toast_settings_imported: "設定を読み込みました",
    toast_settings_exported: "設定を書き出しました",
    toast_bad_settings: "設定ファイルではありません",
    toast_not_written: "ファイルを書き込めませんでした",
    toast_not_generated: "このソルバー設定では「{}」の問題が見つかりません",
    toast_no_step_enabled: "有効な手筋では手が見つかりません",
    minimal_mode: "ミニマルモード",
    minimal_mode_desc: "盤面だけを表示します。マスを左クリックで数字、右クリックでメモを入力します（選択中のすべてのマス）。",
    animations: "アニメーション",
    animations_desc: "選択、数字、ダイアログ、サイドパネルの動きを表示します。",

    shortcuts: [
        "数字を入力（メモモードでは候補メモ）",
        "候補メモの切り替え",
        "複数のマスを選択",
        "消去",
        "選択を移動",
        "メモモードの切り替え",
        "色モード（1–6 で色を選択）",
        "メモが二つのマスを強調表示",
        "ヒント（もう一度で詳細）",
        "ヒントを適用",
        "シングルをすべて配置",
        "次の手筋まで解く",
        "すべての候補を表示",
        "候補をメモに埋める",
        "一時停止",
        "ライト / ダーク切り替え",
        "言語を切り替え",
        "サイドパネルの表示 / 非表示",
        "ミニマルモードの切り替え",
        "設定",
        "元に戻す / やり直す",
        "新しいゲーム",
        "問題のコピー / 貼り付け",
        "ファイルを開く / 保存",
        "選んだ数字の表示を切り替え",
        "セーブポイントを作成 / 一覧",
        "次の練習問題",
    ],

    technique,
    technique_summary,
    difficulty_name,
    difficulty_blurb,
};

fn difficulty_name(d: Difficulty) -> &'static str {
    match d {
        Difficulty::Easy => "初級",
        Difficulty::Medium => "中級",
        Difficulty::Hard => "上級",
        Difficulty::Unfair => "難問",
        Difficulty::Extreme => "超難問",
    }
}

fn difficulty_blurb(d: Difficulty) -> &'static str {
    match d {
        Difficulty::Easy => "シングルのみ — 気軽なウォームアップ",
        Difficulty::Medium => "ロックド候補とサブセット",
        Difficulty::Hard => "フィッシュ、ウィング、カラーリング、一意性",
        Difficulty::Unfair => "チェーンと ALS",
        Difficulty::Extreme => "フォーシングチェーンなど",
    }
}

fn technique(t: Technique) -> &'static str {
    use Technique::*;
    match t {
        FullHouse => "フルハウス",
        NakedSingle => "ネイキッドシングル",
        HiddenSingle => "ヒドゥンシングル",
        LockedPair => "ロックドペア",
        LockedTriple => "ロックドトリプル",
        LockedCandidatesPointing => "ロックド候補（ポインティング）",
        LockedCandidatesClaiming => "ロックド候補（クレーミング）",
        NakedPair => "ネイキッドペア",
        NakedTriple => "ネイキッドトリプル",
        HiddenPair => "ヒドゥンペア",
        HiddenTriple => "ヒドゥントリプル",
        NakedQuadruple => "ネイキッドクアッド",
        HiddenQuadruple => "ヒドゥンクアッド",
        XWing => "X-ウィング",
        Swordfish => "ソードフィッシュ",
        Jellyfish => "ジェリーフィッシュ",
        Squirmbag => "スクワームバッグ",
        Whale => "ホエール",
        Leviathan => "リヴァイアサン",
        RemotePair => "リモートペア",
        BugPlusOne => "BUG+1",
        Skyscraper => "スカイスクレイパー",
        DualTwoStringKite => "デュアル2ストリングカイト",
        TwoStringKite => "2ストリングカイト",
        TurbotFish => "ターボットフィッシュ",
        DualEmptyRectangle => "デュアルエンプティレクタングル",
        EmptyRectangle => "エンプティレクタングル",
        WWing => "W-ウィング",
        XyWing => "XY-ウィング",
        XyzWing => "XYZ-ウィング",
        UniqueRectangle1 => "ユニークレクタングル タイプ1",
        UniqueRectangle2 => "ユニークレクタングル タイプ2",
        UniqueRectangle3 => "ユニークレクタングル タイプ3",
        UniqueRectangle4 => "ユニークレクタングル タイプ4",
        UniqueRectangle5 => "ユニークレクタングル タイプ5",
        UniqueRectangle6 => "ユニークレクタングル タイプ6",
        AvoidableRectangle1 => "アボイダブルレクタングル タイプ1",
        AvoidableRectangle2 => "アボイダブルレクタングル タイプ2",
        SueDeCoq => "スー・デ・コック",
        HiddenRectangle => "ヒドゥンレクタングル",
        FinnedXWing => "フィン付き X-ウィング",
        SashimiXWing => "サシミ X-ウィング",
        FinnedSwordfish => "フィン付きソードフィッシュ",
        SashimiSwordfish => "サシミソードフィッシュ",
        FinnedJellyfish => "フィン付きジェリーフィッシュ",
        SashimiJellyfish => "サシミジェリーフィッシュ",
        FinnedSquirmbag => "フィン付きスクワームバッグ",
        SashimiSquirmbag => "サシミスクワームバッグ",
        FinnedWhale => "フィン付きホエール",
        SashimiWhale => "サシミホエール",
        FinnedLeviathan => "フィン付きリヴァイアサン",
        SashimiLeviathan => "サシミリヴァイアサン",
        SimpleColors => "シンプルカラー",
        MultiColors => "マルチカラー",
        XChain => "X-チェーン",
        XyChain => "XY-チェーン",
        NiceLoop => "ナイスループ / AIC",
        GroupedNiceLoop => "グループ化ナイスループ / AIC",
        AlsXz => "ALS-XZ",
        AlsXyWing => "ALS-XY-ウィング",
        AlsXyChain => "ALS-XY-チェーン",
        DeathBlossom => "デスブロッサム",
        FrankenXWing => "フランケン X-ウィング",
        FrankenSwordfish => "フランケンソードフィッシュ",
        FrankenJellyfish => "フランケンジェリーフィッシュ",
        FrankenSquirmbag => "フランケンスクワームバッグ",
        FrankenWhale => "フランケンホエール",
        FrankenLeviathan => "フランケンリヴァイアサン",
        FinnedFrankenXWing => "フィン付きフランケン X-ウィング",
        FinnedFrankenSwordfish => "フィン付きフランケンソードフィッシュ",
        FinnedFrankenJellyfish => "フィン付きフランケンジェリーフィッシュ",
        FinnedFrankenSquirmbag => "フィン付きフランケンスクワームバッグ",
        FinnedFrankenWhale => "フィン付きフランケンホエール",
        FinnedFrankenLeviathan => "フィン付きフランケンリヴァイアサン",
        MutantXWing => "ミュータント X-ウィング",
        MutantSwordfish => "ミュータントソードフィッシュ",
        MutantJellyfish => "ミュータントジェリーフィッシュ",
        MutantSquirmbag => "ミュータントスクワームバッグ",
        MutantWhale => "ミュータントホエール",
        MutantLeviathan => "ミュータントリヴァイアサン",
        FinnedMutantXWing => "フィン付きミュータント X-ウィング",
        FinnedMutantSwordfish => "フィン付きミュータントソードフィッシュ",
        FinnedMutantJellyfish => "フィン付きミュータントジェリーフィッシュ",
        FinnedMutantSquirmbag => "フィン付きミュータントスクワームバッグ",
        FinnedMutantWhale => "フィン付きミュータントホエール",
        FinnedMutantLeviathan => "フィン付きミュータントリヴァイアサン",
        KrakenFish1 => "クラーケンフィッシュ タイプ1",
        KrakenFish2 => "クラーケンフィッシュ タイプ2",
        ForcingChain => "フォーシングチェーン",
        ForcingNet => "フォーシングネット",
        TemplateSet => "テンプレート（配置）",
        TemplateDelete => "テンプレート（除去）",
        BruteForce => "総当たり",
    }
}

fn technique_summary(t: Technique) -> &'static str {
    use Technique::*;
    match t {
        FullHouse => "ハウスに空きマスが一つだけ残っています。そのマスには足りない数字が入ります。",
        NakedSingle => "このマスに残っている候補は一つだけです。",
        HiddenSingle => "ある数字が行・列・ブロックの中で一つのマスにしか入りません。",
        LockedPair | LockedTriple => {
            "ブロックと行（列）の交差部分にネイキッドサブセットがあり、両方のハウスから候補を除去できます。"
        }
        LockedCandidatesPointing => "ブロック内である数字が一つの線に限られるため、その線の残りから除去できます。",
        LockedCandidatesClaiming => {
            "行（列）内である数字が一つのブロックに限られるため、そのブロックの残りから除去できます。"
        }
        NakedPair | NakedTriple | NakedQuadruple => {
            "ハウス内の N マスがちょうど N 種類の候補を共有しています。それらの数字は他のマスから除去できます。"
        }
        HiddenPair | HiddenTriple | HiddenQuadruple => {
            "N 種類の数字がハウス内の N マスにしか入りません。それらのマスには他の数字は入りません。"
        }
        XWing | Swordfish | Jellyfish | Squirmbag | Whale | Leviathan => {
            "N 本の線にある数字が N 本の交差する線に限られるため、交差する線の他の場所から除去できます。"
        }
        FinnedXWing | FinnedSwordfish | FinnedJellyfish | SashimiXWing | SashimiSwordfish | SashimiJellyfish
        | FinnedSquirmbag | SashimiSquirmbag | FinnedWhale | SashimiWhale | FinnedLeviathan | SashimiLeviathan => {
            "余分な「フィン」を持つフィッシュです。フィッシュとフィンの両方を見るマスからその数字を除去できます。"
        }
        RemotePair => "同じ二候補マスの連鎖では数字が交互に入ります。両端を見るマスから両方の数字を除去できます。",
        BugPlusOne => "一つを除くすべてのマスが二候補です。余分なマスは死の形を避けなければなりません。",
        Skyscraper | TwoStringKite | TurbotFish => {
            "弱リンクでつながった二つの強リンクです。どちらかの端が真なので、両端を見るマスから除去できます。"
        }
        DualTwoStringKite => {
            "ブロック内の同じ二つのマスを通る二つの2ストリングカイトで、それぞれ別の候補を除去します。"
        }
        DualEmptyRectangle => "同じブロックにある二つのエンプティレクタングルで、それぞれ別の候補を除去します。",
        EmptyRectangle => "ブロック内の候補が十字形を作り、強リンクと組み合わせて一つのマスを除外します。",
        WWing => "強リンクでつながった同じ二候補マスのペアです。どちらかにもう一方の数字が入ります。",
        XyWing => "ピボットと二つのピンサーです。ピボットがどちらでも、どちらかのピンサーに共通の数字が入ります。",
        XyzWing => "三候補のピボットを持つ XY-ウィングです。三つすべてを見るマスから除去できます。",
        UniqueRectangle1 | UniqueRectangle2 | UniqueRectangle4 | UniqueRectangle5 | UniqueRectangle6
        | HiddenRectangle => "四つのマスが、解が二つになる「死の形」を作ってはいけません。",
        UniqueRectangle3 => {
            "長方形の二つのマスの余分な候補が一つの仮想マスとなり、同じハウスの他のマスとネイキッドサブセットを作ります。"
        }
        AvoidableRectangle1 | AvoidableRectangle2 => {
            "ヒントではない解決済みのマスが死の形を完成させてはいけません。そうでなければ数字を入れ替えられてしまいます。"
        }
        SueDeCoq => {
            "ブロックと行（列）の交差部分のマスが、行側とブロック側のマスと数字を分け合い、両方のハウスで数字を固定します。"
        }
        SimpleColors => {
            "数字の共役ペアを二色で塗り分けます。矛盾した色、または両方の色を見るマスの候補を除去できます。"
        }
        MultiColors => "二つの色のクラスターが弱リンクでつながり、候補を除外します。",
        XChain => "一つの数字の強リンクと弱リンクを交互につないだチェーンです。どちらかの端が真です。",
        XyChain => "二候補マスをたどるチェーンです。両端の候補のどちらかが真です。",
        NiceLoop => {
            "交互推論チェーン（AIC）です。少なくとも一方の端が真です（ループならすべてのリンクが固定されます）。"
        }
        GroupedNiceLoop => {
            "グループも通るチェーンです。グループとは、ブロックと行（列）の交差部分で同じ数字の候補を持つマスをまとめて一つと数えたものです。"
        }
        AlsXz => "制限共通数字でつながった二つの ALS が、共通の数字を固定します。",
        AlsXyWing => "二つの制限共通数字でつながった三つの ALS です。",
        AlsXyChain => "ALS をつないだチェーンです。最初か最後の ALS が固定されるため、共通の数字が固定されます。",
        DeathBlossom => {
            "あるマスの各候補が、それぞれ別の ALS にある同じ数字のマスをすべて見ています。どの候補が真でも ALS の一つが固定されるため、すべての ALS に共通する数字は、その数字のマスをすべて見るマスから除去できます。"
        }
        FrankenXWing | FrankenSwordfish | FrankenJellyfish | FrankenSquirmbag | FrankenWhale | FrankenLeviathan => {
            "行や列に加えてブロックも使うフィッシュです。各カバー側のハウスの数字はベース側から入るため、他の候補を除去できます。"
        }
        FinnedFrankenXWing
        | FinnedFrankenSwordfish
        | FinnedFrankenJellyfish
        | FinnedFrankenSquirmbag
        | FinnedFrankenWhale
        | FinnedFrankenLeviathan => {
            "ブロックも使う「フィン」付きのフィッシュです。フィッシュかフィンのどちらかが真なので、どちらの場合も入らないマスからその数字を除去できます。"
        }
        MutantXWing | MutantSwordfish | MutantJellyfish | MutantSquirmbag | MutantWhale | MutantLeviathan => {
            "行と列（場合によってはブロックも）を混ぜて使うフィッシュです。各カバー側のハウスの数字はベース側から入るため、他の候補を除去できます。"
        }
        FinnedMutantXWing
        | FinnedMutantSwordfish
        | FinnedMutantJellyfish
        | FinnedMutantSquirmbag
        | FinnedMutantWhale
        | FinnedMutantLeviathan => {
            "「フィン」付きのミュータントフィッシュです。フィッシュかフィンのどちらかが真なので、どちらの場合も入らないマスからその数字を除去できます。"
        }
        KrakenFish1 => "フィン付きフィッシュで、すべてのフィンから、フィッシュ自身と同じ除去へチェーンがつながります。",
        KrakenFish2 => {
            "一つのカバー側のハウスの数字は、フィッシュかフィンのどこかに入ります。そのすべての場所から同じ除去へチェーンがつながります。"
        }
        ForcingChain => "仮定からチェーンをたどると矛盾に行き着くか、考えられるすべての場合が同じ結果になります。",
        ForcingNet => {
            "フォーシングチェーンに似ていますが、いくつかの結論を組み合わせて次の結論を導くため、チェーンが枝分かれし、合流します。"
        }
        TemplateSet => {
            "テンプレートとは、一つの数字を盤面全体に配置する方法です。残っているすべてのテンプレートに含まれるマスには、その数字が入ります。"
        }
        TemplateDelete => {
            "テンプレートとは、一つの数字を盤面全体に配置する方法です。残っているどのテンプレートにも含まれない候補を除去できます。"
        }
        BruteForce => "論理的な手筋が見つからないため、答えの数字を直接配置します。",
    }
}
