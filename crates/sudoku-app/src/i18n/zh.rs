//! 简体中文 (Simplified Chinese). Technique names follow HoDoKu's zh_CN
//! translation where it has one, and common Chinese Sudoku terms otherwise.

use super::Strings;
use sudoku_solver::{Difficulty, Technique};

pub const STRINGS: Strings = Strings {
    app_name: "数独",

    new_game: "新游戏",
    undo_tip: "撤销 (⌘Z)",
    redo_tip: "重做 (⇧⌘Z)",
    show_panel_tip: "显示侧边栏 (⌘B)",
    hide_panel_tip: "隐藏侧边栏 (⌘B)",
    pause_tip: "暂停 / 新游戏 (P)",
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
    new_or_import: "新游戏 / 导入题目",
    import_section: "导入",
    history: "游戏记录",
    history_empty: "玩过的游戏会显示在这里。",
    status_in_progress: "进行中",
    status_solved: "已完成",
    progress: "进度",
    today: "今天",
    yesterday: "昨天",
    days_ago: "{} 天前",
    back: "返回",

    mode_notes: "笔记",
    hint: "提示",

    toast_no_solution: "此题无解",
    toast_multiple: "注意：此题有多个解",
    toast_digit_twice: "{} 在 {} 中出现了两次",
    toast_min_givens: "请至少输入 17 个已知数",
    toast_wrong_entry: "提示：{} 中的数字不正确",
    toast_no_step: "找不到下一步，候选数可能不一致",
    toast_candidates_recomputed: "已将全部候选数填入笔记",
    toast_copied: "题目已复制到剪贴板",
    toast_bad_clipboard: "剪贴板中没有有效的题目",

    path_step_label: "解题路径第 {} 步",
    available_step: "可用步骤",

    tab_steps: "步骤",
    tab_path: "路径",
    tab_stats: "统计",

    editor_title: "输入自己的题目",
    editor_text: "选择格子并输入数字来放置已知数。点击“完成”时会检查题目是否唯一解。",
    thinking: "思考中…",
    get_hint: "获取提示",
    restart: "重新开始",
    copy_puzzle: "复制题目",
    paste_puzzle: "粘贴题目",
    reveal_solution: "显示答案",
    show_pattern: "显示模式",
    dismiss: "关闭",
    apply_tip: "应用此步骤 (Enter)",

    finding_steps: "正在查找所有可用步骤…",
    nothing_to_do: "无可用步骤",
    no_step_available: "没有可用的逻辑步骤。",
    filter_all: "全部",
    filter_advanced: "进阶",
    filter_singles: "唯一数",
    previewing_badge: "预览中",
    steps_count: "{} 步",
    no_matching_steps: "没有符合条件的步骤",
    try_another_filter: "试试其他筛选条件。",
    solving_path: "正在从当前局面求解…",
    nothing_left: "已无剩余",
    grid_complete: "盘面已经完成。",
    solution_path: "解题路径",
    steps_left: "剩余步数",
    hardest: "最难",
    key_techniques_only: "仅关键技巧",
    singles_skipped: "{} 步唯一数",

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
    filled_of: "已填 {} / {}",
    givens_count: "{} 个已知数",
    time: "用时",
    mistakes: "错误",
    hints_used: "已用提示",
    waiting: "等待题目…",
    analysing: "分析中",

    enter_your_own: "自行输入",
    solved_big: "完成！",
    hints: "提示",
    close: "关闭",
    minimize_tip: "最小化",
    maximize_tip: "最大化",
    restore_tip: "向下还原",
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
    settings_open_hint: "打开设置",
    section_shortcuts: "快捷键",
    section_general: "通用",
    theme: "主题",
    color_theme: "配色",
    color_theme_names: ["靛蓝", "海洋", "森林", "梅紫", "纸墨", "Nord", "Solarized", "石墨"],
    visual_effect: "窗口效果",
    visual_effect_names: ["纯色", "毛玻璃", "亚克力", "液态玻璃"],
    display: "显示",
    board_aids: "棋盘辅助",
    shortcut_groups: ["棋盘与输入", "解题与辅助", "游戏与视图"],
    reset_defaults: "恢复默认设置",
    reset_defaults_desc: "还原所有偏好设置，已保存的对局和历史记录会保留。",
    reset: "重置",
    toast_settings_reset: "已恢复默认设置",
    appearance: "外观",
    appearance_system: "跟随系统",
    appearance_light: "浅色",
    appearance_dark: "深色",
    gameplay: "游戏",
    auto_candidates: "显示全部候选数",
    auto_candidates_desc: "显示所有可能的候选数，而不是你自己的笔记。",
    highlight_conflicts: "标出冲突",
    highlight_conflicts_desc: "将在行、列或宫中重复的数字显示为红色。",
    erase: "清除",
    menu_settings: "设置…",
    color: "涂色",
    pairs: "双值",
    clear_colors: "清除所有颜色",
    set_all_singles: "填入所有唯一数",
    solve_to_next: "解到下一个技巧",
    toast_singles_placed: "已填入 {} 个唯一数",
    toast_no_singles: "没有可填的唯一数",

    section_solver: "求解器",
    solver_techniques: "技巧",
    solver_techniques_hint: "从上到下依次尝试。拖动可调整顺序，点击可修改难度和分数。",
    use_to_solve: "解题",
    use_to_list: "列出",
    move_up: "上移",
    move_down: "下移",
    uniqueness_rules: "唯一性技巧",
    uniqueness_rules_desc: "使用依赖“谜题只有一个解”的技巧。",
    level_limits: "各难度的最高分",
    level_limits_desc: "分数超过上限时，难度升高一级。按住 ⇧ 可大幅调整。",
    search_limits: "搜索上限",
    limit_names: [
        "大型鱼的鳍数",
        "内鳍数",
        "Kraken 鱼的大小",
        "Kraken 鱼的鳍数",
        "链的长度",
        "ALS 链的集合数",
    ],
    als_overlap: "允许 ALS 重叠",
    als_overlap_desc: "同一步骤中的 ALS 可以共用格子。能找到更多步骤，但耗时更长。",
    reset_solver: "重置求解器",
    reset_solver_desc: "还原技巧及其顺序和评分，以及搜索上限。",
    settings_file: "设置文件",
    settings_file_desc: "将偏好设置保存到文件，或从文件载入。HoDoKu 的 .hcfg 文件只会更改求解器设置。",
    load_file: "导入…",
    save_file: "导出…",
    toast_settings_imported: "已导入设置",
    toast_settings_exported: "已导出设置",
    toast_bad_settings: "这不是设置文件",
    toast_not_written: "无法写入文件",
    toast_not_generated: "用当前的求解器设置找不到“{}”谜题",
    toast_no_step_enabled: "用已启用的技巧找不到下一步",
    minimal_mode: "极简模式",
    minimal_mode_desc: "只显示盘面。左键点击格子填入数字，右键点击写入笔记（作用于所有选中的格子）。",
    animations: "动画",
    animations_desc: "为选择、数字、对话框和侧边栏启用过渡动画。",

    shortcuts: [
        "填入数字（笔记模式下为候选数）",
        "切换候选数笔记",
        "选择多个格子",
        "清除",
        "移动选择",
        "切换笔记模式",
        "涂色模式（1–6 选择颜色）",
        "标出有两个笔记的格子",
        "提示（再按一次查看详情）",
        "应用提示",
        "填入所有唯一数",
        "解到下一个技巧",
        "显示全部候选数",
        "将候选数填入笔记",
        "暂停",
        "切换浅色 / 深色",
        "切换语言",
        "显示 / 隐藏侧边栏",
        "切换极简模式",
        "设置",
        "撤销 / 重做",
        "新游戏",
        "复制 / 粘贴题目",
    ],

    technique,
    technique_summary,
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
        Squirmbag => "五阶鱼",
        Whale => "六阶鱼",
        Leviathan => "七阶鱼",
        RemotePair => "远程数对",
        BugPlusOne => "BUG+1",
        Skyscraper => "摩天楼",
        DualTwoStringKite => "双重双线风筝",
        TwoStringKite => "双线风筝",
        TurbotFish => "多宝鱼",
        DualEmptyRectangle => "双重空矩形",
        EmptyRectangle => "空矩形",
        WWing => "W 翼",
        XyWing => "XY 翼",
        XyzWing => "XYZ 翼",
        UniqueRectangle1 => "唯一矩形 类型 1",
        UniqueRectangle2 => "唯一矩形 类型 2",
        UniqueRectangle3 => "唯一矩形 类型 3",
        UniqueRectangle4 => "唯一矩形 类型 4",
        UniqueRectangle5 => "唯一矩形 类型 5",
        UniqueRectangle6 => "唯一矩形 类型 6",
        AvoidableRectangle1 => "可避免矩形 类型 1",
        AvoidableRectangle2 => "可避免矩形 类型 2",
        SueDeCoq => "Sue de Coq",
        HiddenRectangle => "隐藏矩形",
        FinnedXWing => "鳍 X 翼",
        SashimiXWing => "退化鳍 X 翼",
        FinnedSwordfish => "鳍剑鱼",
        SashimiSwordfish => "退化鳍剑鱼",
        FinnedJellyfish => "鳍水母",
        SashimiJellyfish => "退化鳍水母",
        FinnedSquirmbag => "鳍五阶鱼",
        SashimiSquirmbag => "退化鳍五阶鱼",
        FinnedWhale => "鳍六阶鱼",
        SashimiWhale => "退化鳍六阶鱼",
        FinnedLeviathan => "鳍七阶鱼",
        SashimiLeviathan => "退化鳍七阶鱼",
        SimpleColors => "简单染色",
        MultiColors => "多重染色",
        XChain => "X 链",
        XyChain => "XY 链",
        NiceLoop => "环 / AIC",
        GroupedNiceLoop => "区块环 / 区块 AIC",
        AlsXz => "ALS-XZ",
        AlsXyWing => "ALS-XY 翼",
        AlsXyChain => "ALS-XY 链",
        DeathBlossom => "死亡绽放",
        FrankenXWing => "弗兰肯 X 翼",
        FrankenSwordfish => "弗兰肯剑鱼",
        FrankenJellyfish => "弗兰肯水母",
        FrankenSquirmbag => "弗兰肯五阶鱼",
        FrankenWhale => "弗兰肯六阶鱼",
        FrankenLeviathan => "弗兰肯七阶鱼",
        FinnedFrankenXWing => "鳍弗兰肯 X 翼",
        FinnedFrankenSwordfish => "鳍弗兰肯剑鱼",
        FinnedFrankenJellyfish => "鳍弗兰肯水母",
        FinnedFrankenSquirmbag => "鳍弗兰肯五阶鱼",
        FinnedFrankenWhale => "鳍弗兰肯六阶鱼",
        FinnedFrankenLeviathan => "鳍弗兰肯七阶鱼",
        MutantXWing => "变异 X 翼",
        MutantSwordfish => "变异剑鱼",
        MutantJellyfish => "变异水母",
        MutantSquirmbag => "变异五阶鱼",
        MutantWhale => "变异六阶鱼",
        MutantLeviathan => "变异七阶鱼",
        FinnedMutantXWing => "鳍变异 X 翼",
        FinnedMutantSwordfish => "鳍变异剑鱼",
        FinnedMutantJellyfish => "鳍变异水母",
        FinnedMutantSquirmbag => "鳍变异五阶鱼",
        FinnedMutantWhale => "鳍变异六阶鱼",
        FinnedMutantLeviathan => "鳍变异七阶鱼",
        KrakenFish1 => "海怪鱼 类型 1",
        KrakenFish2 => "海怪鱼 类型 2",
        ForcingChain => "强制链",
        ForcingNet => "强制网",
        TemplateSet => "模板（填数）",
        TemplateDelete => "模板（删数）",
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
        XWing | Swordfish | Jellyfish | Squirmbag | Whale | Leviathan => {
            "某数字在 N 条线上被限制在 N 条交叉线内，可从交叉线的其他位置删除。"
        }
        FinnedXWing | FinnedSwordfish | FinnedJellyfish | SashimiXWing | SashimiSwordfish | SashimiJellyfish
        | FinnedSquirmbag | SashimiSquirmbag | FinnedWhale | SashimiWhale | FinnedLeviathan | SashimiLeviathan => {
            "带有额外“鳍”的鱼：同时看到鱼和鳍的格子可删除该数字。"
        }
        RemotePair => "相同双值格组成的链中数字交替出现，同时看到两端的格子可删除这两个数字。",
        BugPlusOne => "除一个格子外所有格子都是双值格，这个额外的格子必须避免致命模式。",
        Skyscraper | TwoStringKite | TurbotFish => {
            "两条强链由一条弱链相连：其中一端必为真，同时看到两端的格子可删除该数字。"
        }
        DualTwoStringKite => "经过宫内同样两个格子的两个双线风筝，分别删除不同的候选数。",
        DualEmptyRectangle => "同一宫内的两个空矩形，分别删除不同的候选数。",
        EmptyRectangle => "宫内候选数形成十字，配合一条强链排除某个格子。",
        WWing => "两个相同的双值格由强链相连：其中一个必定是另一个数字。",
        XyWing => "一个枢纽和两个钳子：无论枢纽取哪个值，总有一个钳子是共同的数字。",
        XyzWing => "枢纽有三个候选数的 XY 翼，同时看到三者的格子可删除该数字。",
        UniqueRectangle1 | UniqueRectangle2 | UniqueRectangle4 | UniqueRectangle5 | UniqueRectangle6
        | HiddenRectangle => "四个格子不能形成会导致两个解的致命模式。",
        UniqueRectangle3 => "矩形中两个格子的额外候选数合成一个虚拟格，与同一单元的其他格子组成显性数组。",
        AvoidableRectangle1 | AvoidableRectangle2 => {
            "已解出（非已知数）的格子不能构成致命模式，否则它们的数字可以互换。"
        }
        SueDeCoq => "宫与行（列）交叉处的格子与行内、宫内的格子分享数字，从而在两个单元中锁定这些数字。",
        SimpleColors => "将某数字的共轭对染成两色；自相矛盾的颜色，或同时看到两种颜色的格子可被清除。",
        MultiColors => "两个染色簇通过弱链相互作用，从而排除候选数。",
        XChain => "单一数字的强弱交替链：其中一端为真。",
        XyChain => "经过双值格的链：两端的候选数中有一个为真。",
        NiceLoop => "交替推理链（AIC）：至少一端为真（若成环则所有链接都被锁定）。",
        GroupedNiceLoop => "经过区块的链：宫与行（列）交叉处含同一候选数的几个格子合在一起，当作一个节点。",
        AlsXz => "两个由受限共同数相连的 ALS 锁定它们的共同数字。",
        AlsXyWing => "由两个受限共同数串联起来的三个 ALS。",
        AlsXyChain => "由 ALS 串成的链：首尾的 ALS 之一被锁定，因此它们的共同数字被锁定。",
        DeathBlossom => {
            "某格的每个候选数都能看到各自一个 ALS 中该数字的所有位置。无论哪个为真，总有一个 ALS 被锁定，因此能看到所有 ALS 中某个共同数字的格子可删除该数字。"
        }
        FrankenXWing | FrankenSwordfish | FrankenJellyfish | FrankenSquirmbag | FrankenWhale | FrankenLeviathan => {
            "除行列外还用到宫的鱼：每个覆盖单元中的该数字都来自基础单元，因此可删除其余候选数。"
        }
        FinnedFrankenXWing
        | FinnedFrankenSwordfish
        | FinnedFrankenJellyfish
        | FinnedFrankenSquirmbag
        | FinnedFrankenWhale
        | FinnedFrankenLeviathan => {
            "用到宫且带有额外“鳍”的鱼：鱼成立或某个鳍为真，两种情况下都被排除的格子可删除该数字。"
        }
        MutantXWing | MutantSwordfish | MutantJellyfish | MutantSquirmbag | MutantWhale | MutantLeviathan => {
            "在同一组单元中混用行和列（可能还有宫）的鱼：每个覆盖单元中的该数字都来自基础单元，因此可删除其余候选数。"
        }
        FinnedMutantXWing
        | FinnedMutantSwordfish
        | FinnedMutantJellyfish
        | FinnedMutantSquirmbag
        | FinnedMutantWhale
        | FinnedMutantLeviathan => "带有额外“鳍”的变异鱼：鱼成立或某个鳍为真，两种情况下都被排除的格子可删除该数字。",
        KrakenFish1 => "带鳍的鱼，且从每个鳍出发都有一条链得到与鱼本身相同的删除。",
        KrakenFish2 => "某个覆盖单元中的该数字位于鱼身或某个鳍上，从这些位置出发的链都得到相同的删除。",
        ForcingChain => "从某个假设出发沿链推导会得到矛盾，或者所有可能的情况都得到同一个结果。",
        ForcingNet => "与强制链类似，但有些结论需要由前面的多个结论共同推出，因此链会分叉与汇合。",
        TemplateSet => "模板是把一个数字放满整个盘面的一种方式。所有剩余模板都包含的格子必定是该数字。",
        TemplateDelete => "模板是把一个数字放满整个盘面的一种方式。不属于任何剩余模板的候选数可以删除。",
        BruteForce => "没有可用的逻辑技巧，直接填入答案数字。",
    }
}
