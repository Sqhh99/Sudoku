//! 简体中文 (Simplified Chinese). Technique names follow HoDoKu's zh_CN
//! translation where it has one, and common Chinese Sudoku terms otherwise.

use super::Strings;
use sudoku_solver::{Category, Difficulty, Technique};

pub const STRINGS: Strings = Strings {
    app_name: "数独",

    new_game: "新游戏",
    new_game_tip: "新游戏 (⌘N)",
    undo_tip: "撤销 (⌘Z)",
    redo_tip: "重做 (⇧⌘Z)",
    show_panel_tip: "显示侧边栏 (⌘B)",
    hide_panel_tip: "隐藏侧边栏 (⌘B)",
    pause_tip: "暂停 (P)",
    resume_tip: "继续 (P)",
    badge_multiple: "多解",
    badge_no_solution: "无解",

    editor_banner: "输入题目的已知数，然后点击“完成”。",
    cancel: "取消",
    done: "完成",
    previewing: "预览：{}",
    apply: "应用",
    back_to_game: "返回游戏",

    generating: "正在生成{}题目…",
    generating_detail: "正在用逻辑求解器评定难度",
    paused: "已暂停",
    resume: "继续",
    resume_previous: "继续上一局",

    mode_notes: "笔记",
    erase_tip: "清除 (⌫)",
    hint: "提示",
    hint_tip: "显示下一步逻辑推理 (H)",
    digit_tip: "{} — 点击填入，⇧{} 记为笔记",

    toast_no_solution: "此题无解",
    toast_multiple: "注意：此题有多个解",
    toast_digit_twice: "{} 在 {} 中出现了两次",
    toast_min_givens: "请至少输入 17 个已知数",
    toast_wrong_entries: "有填错的数字，请先改正再获取提示",
    toast_no_step: "找不到下一步，候选数可能不一致",
    toast_candidates_recomputed: "已将全部候选数填入笔记",
    toast_copied: "题目已复制到剪贴板",
    toast_bad_clipboard: "剪贴板中没有有效的题目",

    path_step_label: "解题路径第 {} 步",
    available_step: "可用步骤",

    tab_hint: "提示",
    tab_steps: "步骤",
    tab_path: "路径",
    tab_stats: "统计",

    editor_title: "输入自己的题目",
    editor_text: "选择格子并输入数字来放置已知数。点击“完成”时会检查题目是否唯一解。",
    thinking: "思考中…",
    thinking_text: "正在寻找最简单的下一步。",
    solved_title: "已完成",
    solved_text: "准备好后就开始新游戏吧。",
    stuck_title: "卡住了？",
    stuck_text: "提示会先指出需要观察的区域。再次请求可查看完整的模式，然后应用它。",
    get_hint: "获取提示",
    game_caption: "游戏",
    restart: "重新开始",
    fill_candidates: "填充候选数",
    copy_puzzle: "复制题目",
    paste_puzzle: "粘贴题目",
    reveal_solution: "显示答案",
    enter_puzzle: "输入题目",
    next_step: "下一步",
    show_pattern: "显示模式",
    dismiss: "关闭",
    apply_tip: "应用此步骤 (Enter)",

    finding_steps: "正在查找所有可用步骤…",
    nothing_to_do: "无可用步骤",
    no_step_available: "没有可用的逻辑步骤。",
    steps_available: "共有 {} 个可用步骤。点击即可在盘面上预览。",
    solving_path: "正在从当前局面求解…",
    nothing_left: "已无剩余",
    grid_complete: "盘面已经完成。",
    path_summary: "{} 步 · 分数 {}",

    no_solution_title: "无解",
    no_solution_text: "此题无法求解。",
    multiple_title: "多解",
    multiple_text: "此题没有唯一解，无法评定难度。唯一性技巧可能给出错误结果。",
    difficulty: "难度",
    score: "分数",
    hardest_technique: "最难技巧",
    logical_steps: "逻辑步数",
    techniques_needed: "所需技巧",
    rating: "正在评定难度…",
    this_game: "本局",
    time: "用时",
    givens: "已知数",
    empty_cells: "空格",
    mistakes: "错误",
    hints_used: "已用提示",
    waiting: "等待题目…",
    analysing: "分析中",

    fish_body: "鱼身",
    fins: "鳍",
    chain_on: "链：真",
    chain_off: "链：假",
    wing_digit: "翼数字",
    pivot_link: "枢纽 / 链接",
    conclusion: "结论",
    assumption: "假设",
    pattern: "模式",
    supporting: "辅助",
    color_a: "颜色 / 集合 A",
    color_b: "颜色 / 集合 B",
    color_c: "颜色 / 集合 C",
    removed: "删除",
    strong_link: "强链",
    weak_link: "弱链",

    enter_your_own: "自行输入",
    solved_big: "完成！",
    hints: "提示",
    close: "关闭",
    language: "语言",

    menu_game: "游戏",
    menu_edit: "编辑",
    menu_view: "显示",
    menu_help: "帮助",
    menu_services: "服务",
    menu_quit: "退出数独",
    menu_new_game: "新游戏…",
    menu_pause: "暂停",
    menu_undo: "撤销",
    menu_redo: "重做",
    menu_toggle_notes: "切换笔记模式",
    menu_recompute: "填充候选数",
    menu_toggle_candidates: "显示全部候选数",
    menu_toggle_theme: "切换浅色 / 深色",
    menu_toggle_panel: "显示 / 隐藏侧边栏",
    menu_next_language: "切换语言",

    settings_tip: "设置 (⌘,)",
    settings_title: "设置",
    tab_general: "通用",
    tab_keyboard: "键盘",
    appearance: "外观",
    appearance_system: "跟随系统",
    appearance_light: "浅色",
    appearance_dark: "深色",
    gameplay: "游戏",
    auto_candidates: "显示全部候选数",
    auto_candidates_desc: "显示所有可能的候选数，而不是你自己的笔记。",
    highlight_mistakes: "标出错误",
    highlight_mistakes_desc: "将与答案矛盾的数字显示为红色。",
    erase: "清除",
    notes_tip: "笔记模式 (N)：数字键切换候选数笔记。拖动或 ⌘ 点击可选择多个格子。",
    menu_settings: "设置…",

    shortcuts: [
        "填入数字（笔记模式下为候选数）",
        "切换候选数笔记",
        "选择多个格子",
        "清除",
        "移动选择",
        "切换笔记模式",
        "提示（再按一次查看详情）",
        "应用提示",
        "显示全部候选数",
        "将候选数填入笔记",
        "暂停",
        "切换浅色 / 深色",
        "切换语言",
        "显示 / 隐藏侧边栏",
        "设置",
        "撤销 / 重做",
        "新游戏",
        "复制 / 粘贴题目",
    ],

    technique,
    technique_summary,
    category,
    difficulty_name,
    difficulty_blurb,
};

fn difficulty_name(d: Difficulty) -> &'static str {
    match d {
        Difficulty::Easy => "简单",
        Difficulty::Medium => "中等",
        Difficulty::Hard => "困难",
        Difficulty::Unfair => "超难",
        Difficulty::Extreme => "极难",
    }
}

fn difficulty_blurb(d: Difficulty) -> &'static str {
    match d {
        Difficulty::Easy => "仅需唯一数 — 轻松热身",
        Difficulty::Medium => "区块摒除与数组",
        Difficulty::Hard => "鱼、翼、染色与唯一性",
        Difficulty::Unfair => "链与 ALS",
        Difficulty::Extreme => "强制链及更高级技巧",
    }
}

fn category(c: Category) -> &'static str {
    match c {
        Category::Singles => "唯一数",
        Category::Intersections => "区块",
        Category::Subsets => "数组",
        Category::BasicFish => "基本鱼",
        Category::FinnedFish => "鳍鱼",
        Category::SingleDigitPatterns => "单数字模式",
        Category::Wings => "翼",
        Category::Uniqueness => "唯一性",
        Category::Coloring => "染色",
        Category::Chains => "链与环",
        Category::AlmostLockedSets => "ALS",
        Category::LastResort => "最后手段",
    }
}

fn technique(t: Technique) -> &'static str {
    use Technique::*;
    match t {
        FullHouse => "满单元",
        NakedSingle => "显性唯一数",
        HiddenSingle => "隐藏唯一数",
        LockedPair => "锁定数对",
        LockedTriple => "锁定三数组",
        LockedCandidatesPointing => "区块摒除（宫对行列）",
        LockedCandidatesClaiming => "区块摒除（行列对宫）",
        NakedPair => "显性数对",
        NakedTriple => "显性三数组",
        HiddenPair => "隐藏数对",
        HiddenTriple => "隐藏三数组",
        NakedQuadruple => "显性四数组",
        HiddenQuadruple => "隐藏四数组",
        XWing => "X 翼",
        Swordfish => "剑鱼",
        Jellyfish => "水母",
        RemotePair => "远程数对",
        BugPlusOne => "BUG+1",
        Skyscraper => "摩天楼",
        TwoStringKite => "双线风筝",
        TurbotFish => "多宝鱼",
        EmptyRectangle => "空矩形",
        WWing => "W 翼",
        XyWing => "XY 翼",
        XyzWing => "XYZ 翼",
        UniqueRectangle1 => "唯一矩形 类型 1",
        UniqueRectangle2 => "唯一矩形 类型 2",
        UniqueRectangle4 => "唯一矩形 类型 4",
        UniqueRectangle5 => "唯一矩形 类型 5",
        HiddenRectangle => "隐藏矩形",
        FinnedXWing => "鳍 X 翼",
        SashimiXWing => "退化鳍 X 翼",
        FinnedSwordfish => "鳍剑鱼",
        SashimiSwordfish => "退化鳍剑鱼",
        FinnedJellyfish => "鳍水母",
        SashimiJellyfish => "退化鳍水母",
        SimpleColors => "简单染色",
        MultiColors => "多重染色",
        XChain => "X 链",
        XyChain => "XY 链",
        NiceLoop => "环 / AIC",
        AlsXz => "ALS-XZ",
        AlsXyWing => "ALS-XY 翼",
        ForcingChain => "强制链",
        BruteForce => "暴力猜解",
    }
}

fn technique_summary(t: Technique) -> &'static str {
    use Technique::*;
    match t {
        FullHouse => "某个单元只剩一个空格，填入缺少的数字即可。",
        NakedSingle => "这个格子只剩下一个候选数。",
        HiddenSingle => "某个数字在一行、一列或一宫中只能放在一个格子里。",
        LockedPair | LockedTriple => "显性数组位于宫与行（列）的交叉处，可同时清除两个单元中的候选数。",
        LockedCandidatesPointing => "宫内某数字只出现在一条线上，因此可从该线的其余格子中删除。",
        LockedCandidatesClaiming => "行（列）内某数字只出现在一个宫中，因此可从该宫的其余格子中删除。",
        NakedPair | NakedTriple | NakedQuadruple => {
            "单元内 N 个格子恰好共有 N 个候选数，这些数字可从该单元其他格子中删除。"
        }
        HiddenPair | HiddenTriple | HiddenQuadruple => {
            "N 个数字在单元内只能放在 N 个格子中，这些格子不能再填其他数字。"
        }
        XWing | Swordfish | Jellyfish => "某数字在 N 条线上被限制在 N 条交叉线内，可从交叉线的其他位置删除。",
        FinnedXWing | FinnedSwordfish | FinnedJellyfish | SashimiXWing | SashimiSwordfish | SashimiJellyfish => {
            "带有额外“鳍”的鱼：同时看到鱼和鳍的格子可删除该数字。"
        }
        RemotePair => "相同双值格组成的链中数字交替出现，同时看到两端的格子可删除这两个数字。",
        BugPlusOne => "除一个格子外所有格子都是双值格，这个额外的格子必须避免致命模式。",
        Skyscraper | TwoStringKite | TurbotFish => {
            "两条强链由一条弱链相连：其中一端必为真，同时看到两端的格子可删除该数字。"
        }
        EmptyRectangle => "宫内候选数形成十字，配合一条强链排除某个格子。",
        WWing => "两个相同的双值格由强链相连：其中一个必定是另一个数字。",
        XyWing => "一个枢纽和两个钳子：无论枢纽取哪个值，总有一个钳子是共同的数字。",
        XyzWing => "枢纽有三个候选数的 XY 翼，同时看到三者的格子可删除该数字。",
        UniqueRectangle1 | UniqueRectangle2 | UniqueRectangle4 | UniqueRectangle5 | HiddenRectangle => {
            "四个格子不能形成会导致两个解的致命模式。"
        }
        SimpleColors => "将某数字的共轭对染成两色；自相矛盾的颜色，或同时看到两种颜色的格子可被清除。",
        MultiColors => "两个染色簇通过弱链相互作用，从而排除候选数。",
        XChain => "单一数字的强弱交替链：其中一端为真。",
        XyChain => "经过双值格的链：两端的候选数中有一个为真。",
        NiceLoop => "交替推理链（AIC）：至少一端为真（若成环则所有链接都被锁定）。",
        AlsXz => "两个由受限共同数相连的 ALS 锁定它们的共同数字。",
        AlsXyWing => "由两个受限共同数串联起来的三个 ALS。",
        ForcingChain => "沿着某个假设推导下去，会得到矛盾或确定的数字。",
        BruteForce => "没有可用的逻辑技巧，直接填入答案数字。",
    }
}
