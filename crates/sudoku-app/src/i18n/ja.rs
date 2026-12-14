//! 日本語 (Japanese).

use super::Strings;
use sudoku_solver::{Category, Difficulty, Technique};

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

    tab_hint: "ヒント",
    tab_steps: "手筋",
    tab_path: "手順",
    tab_stats: "統計",

    editor_title: "問題を入力",
    editor_text: "マスを選んで数字を入力し、ヒント数字を配置します。「完了」を押すと解が一つだけか確認します。",
    thinking: "考え中…",
    thinking_text: "最も簡単な次の一手を探しています。",
    solved_title: "クリア",
    solved_text: "準備ができたら新しいゲームを始めましょう。",
    stuck_title: "行き詰まりましたか？",
    stuck_text: "ヒントはまず注目すべき範囲を示します。もう一度押すとパターン全体が表示され、適用できます。",
    get_hint: "ヒントを見る",
    quick_tools: "クイックツール",
    shortcut: "ショートカット",
    hint_stage_area: "注目するエリア",
    hint_stage_full: "パターン全体",
    restart: "最初から",
    fill_candidates: "候補を埋める",
    copy_puzzle: "問題をコピー",
    paste_puzzle: "問題を貼り付け",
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
    steps_hint: "クリックすると盤面でプレビューできます。",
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
    rating: "難易度を判定中…",
    this_game: "このゲーム",
    filled_of: "{} / {} マス入力",
    givens_count: "ヒント数 {}",
    time: "時間",
    mistakes: "ミス",
    hints_used: "使ったヒント",
    waiting: "問題を待っています…",
    analysing: "分析中",

    fish_body: "フィッシュ本体",
    fins: "フィン",
    chain_on: "チェーン: 真",
    chain_off: "チェーン: 偽",
    wing_digit: "ウィングの数字",
    pivot_link: "ピボット / リンク",
    conclusion: "結論",
    assumption: "仮定",
    pattern: "パターン",
    supporting: "補助",
    color_a: "色 / 集合 A",
    color_b: "色 / 集合 B",
    color_c: "色 / 集合 C",
    removed: "除去",
    strong_link: "強リンク",
    weak_link: "弱リンク",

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
    settings_nav_group: "環境設定",
    settings_open_hint: "設定を開く",
    section_shortcuts: "ショートカット",
    section_general: "一般",
    appearance_subtitle: "テーマ、レイアウト、アニメーション。",
    gameplay_subtitle: "解いている間に盤面に表示する補助。",
    shortcuts_subtitle: "盤面、解法の補助、ウィンドウのキーボード操作。",
    general_subtitle: "言語と初期設定。",
    theme: "テーマ",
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
    ],

    technique,
    technique_summary,
    category,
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

fn category(c: Category) -> &'static str {
    match c {
        Category::Singles => "シングル",
        Category::Intersections => "交差",
        Category::Subsets => "サブセット",
        Category::BasicFish => "基本フィッシュ",
        Category::FinnedFish => "フィン付きフィッシュ",
        Category::SingleDigitPatterns => "単一数字パターン",
        Category::Wings => "ウィング",
        Category::Uniqueness => "一意性",
        Category::Coloring => "カラーリング",
        Category::Miscellaneous => "その他",
        Category::Chains => "チェーンとループ",
        Category::AlmostLockedSets => "ALS",
        Category::LastResort => "最終手段",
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
        RemotePair => "リモートペア",
        BugPlusOne => "BUG+1",
        Skyscraper => "スカイスクレイパー",
        TwoStringKite => "2ストリングカイト",
        TurbotFish => "ターボットフィッシュ",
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
        SimpleColors => "シンプルカラー",
        MultiColors => "マルチカラー",
        XChain => "X-チェーン",
        XyChain => "XY-チェーン",
        NiceLoop => "ナイスループ / AIC",
        AlsXz => "ALS-XZ",
        AlsXyWing => "ALS-XY-ウィング",
        AlsXyChain => "ALS-XY-チェーン",
        ForcingChain => "フォーシングチェーン",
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
        XWing | Swordfish | Jellyfish => {
            "N 本の線にある数字が N 本の交差する線に限られるため、交差する線の他の場所から除去できます。"
        }
        FinnedXWing | FinnedSwordfish | FinnedJellyfish | SashimiXWing | SashimiSwordfish | SashimiJellyfish => {
            "余分な「フィン」を持つフィッシュです。フィッシュとフィンの両方を見るマスからその数字を除去できます。"
        }
        RemotePair => "同じ二候補マスの連鎖では数字が交互に入ります。両端を見るマスから両方の数字を除去できます。",
        BugPlusOne => "一つを除くすべてのマスが二候補です。余分なマスは死の形を避けなければなりません。",
        Skyscraper | TwoStringKite | TurbotFish => {
            "弱リンクでつながった二つの強リンクです。どちらかの端が真なので、両端を見るマスから除去できます。"
        }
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
        AlsXz => "制限共通数字でつながった二つの ALS が、共通の数字を固定します。",
        AlsXyWing => "二つの制限共通数字でつながった三つの ALS です。",
        AlsXyChain => "ALS をつないだチェーンです。最初か最後の ALS が固定されるため、共通の数字が固定されます。",
        ForcingChain => "仮定から結果をたどると、矛盾または確定する数字に行き着きます。",
        BruteForce => "論理的な手筋が見つからないため、答えの数字を直接配置します。",
    }
}
