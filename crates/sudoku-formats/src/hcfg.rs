//! Solver profiles from HoDoKu's configuration files (`*.hcfg`).
//!
//! Such a file lists what differs from HoDoKu's defaults, by position in its
//! table of techniques. Only the solver's part is read; appearance and the
//! progress options have no counterpart here.

use crate::java::{changed_flag_property, elements, number_property, property};
use roxmltree::{Document, Node};
use sudoku_solver::Technique::{self, *};
use sudoku_solver::{Difficulty, Limit, SolverConfig};

/// HoDoKu's table of techniques (`Options.DEFAULT_SOLVER_STEPS`) without its
/// first two entries: the number that defines the search order, and whether
/// "find all steps" includes it by default.
const TABLE: [(Technique, i64, bool); 90] = [
    (FullHouse, 100, true),
    (NakedSingle, 200, true),
    (HiddenSingle, 300, true),
    (LockedPair, 1000, true),
    (LockedTriple, 1100, true),
    (LockedCandidatesPointing, 1200, true),
    (NakedPair, 1300, true),
    (NakedTriple, 1400, true),
    (HiddenPair, 1500, true),
    (HiddenTriple, 1600, true),
    (NakedQuadruple, 2000, true),
    (HiddenQuadruple, 2100, true),
    (XWing, 2200, false),
    (Swordfish, 2300, false),
    (Jellyfish, 2400, false),
    (Squirmbag, 2500, false),
    (Whale, 2600, false),
    (Leviathan, 2700, false),
    (RemotePair, 2800, true),
    (BugPlusOne, 2900, true),
    (Skyscraper, 3000, true),
    (WWing, 3200, true),
    (TwoStringKite, 3100, true),
    (XyWing, 3300, true),
    (XyzWing, 3400, true),
    (UniqueRectangle1, 3500, true),
    (UniqueRectangle2, 3600, true),
    (UniqueRectangle3, 3700, true),
    (UniqueRectangle4, 3800, true),
    (UniqueRectangle5, 3900, true),
    (UniqueRectangle6, 4000, true),
    (FinnedXWing, 4100, false),
    (SashimiXWing, 4200, false),
    (FinnedSwordfish, 4300, false),
    (SashimiSwordfish, 4400, false),
    (FinnedJellyfish, 4500, false),
    (SashimiJellyfish, 4600, false),
    (FinnedSquirmbag, 4700, false),
    (SashimiSquirmbag, 4800, false),
    (FinnedWhale, 4900, false),
    (SashimiWhale, 5000, false),
    (FinnedLeviathan, 5100, false),
    (SashimiLeviathan, 5200, false),
    (SueDeCoq, 5300, true),
    (XChain, 5400, true),
    (XyChain, 5500, true),
    (NiceLoop, 5600, true),
    (AlsXz, 5700, true),
    (AlsXyWing, 5800, true),
    (AlsXyChain, 5900, true),
    (DeathBlossom, 6000, true),
    (FrankenXWing, 6100, false),
    (FrankenSwordfish, 6200, false),
    (FrankenJellyfish, 6300, false),
    (FrankenSquirmbag, 6400, false),
    (FrankenWhale, 6500, false),
    (FrankenLeviathan, 6600, false),
    (FinnedFrankenXWing, 6700, false),
    (FinnedFrankenSwordfish, 6800, false),
    (FinnedFrankenJellyfish, 6900, false),
    (FinnedFrankenSquirmbag, 7000, false),
    (FinnedFrankenWhale, 7100, false),
    (FinnedFrankenLeviathan, 7200, false),
    (MutantXWing, 7300, false),
    (MutantSwordfish, 7400, false),
    (MutantJellyfish, 7500, false),
    (MutantSquirmbag, 7600, false),
    (MutantWhale, 7700, false),
    (MutantLeviathan, 7800, false),
    (FinnedMutantXWing, 7900, false),
    (FinnedMutantSwordfish, 8000, false),
    (FinnedMutantJellyfish, 8100, false),
    (FinnedMutantSquirmbag, 8200, false),
    (FinnedMutantWhale, 8300, false),
    (FinnedMutantLeviathan, 8400, false),
    (TemplateSet, 8700, false),
    (TemplateDelete, 8800, false),
    (ForcingChain, 8500, false),
    (ForcingNet, 8600, false),
    (BruteForce, 8900, false),
    (GroupedNiceLoop, 5650, true),
    (EmptyRectangle, 3170, true),
    (HiddenRectangle, 4010, true),
    (AvoidableRectangle1, 4020, true),
    (AvoidableRectangle2, 4030, true),
    (SimpleColors, 5330, true),
    (MultiColors, 5360, true),
    (KrakenFish1, 8450, false),
    (TurbotFish, 3120, true),
    (LockedCandidatesClaiming, 1210, true),
];
/// Position of the first entry of [`TABLE`] in HoDoKu's table.
const FIRST: usize = 2;

/// Reads the solver profile, or returns `None` if the text is not a HoDoKu
/// configuration.
pub fn read(text: &str) -> Option<SolverConfig> {
    let document = Document::parse(text).ok()?;
    let is_options = |n: &Node| n.has_tag_name("object") && n.attribute("class") == Some("sudoku.Options");
    let options = document.descendants().find(is_options)?;
    let mut config = SolverConfig::default();
    if let Some(steps) = property(options, "orgSolverSteps") {
        read_techniques(steps, &mut config);
    }
    if let Some(levels) = property(options, "difficultyLevels") {
        for (level, element) in elements(levels) {
            // The first entry is "incomplete".
            let level = level.checked_sub(1).and_then(|i| Difficulty::ALL.get(i));
            let score = number_property(element, "maxScore").and_then(|s| u32::try_from(s).ok());
            if let (Some(&level), Some(score)) = (level, score) {
                config.set_max_score(level, score);
            }
        }
    }
    for (name, limit) in [
        ("maxFins", Limit::Fins),
        ("maxEndoFins", Limit::EndoFins),
        ("krakenMaxFishSize", Limit::KrakenSize),
        ("maxKrakenFins", Limit::KrakenFins),
        ("allStepsAlsChainLength", Limit::AlsChain),
    ] {
        if let Some(value) = number_property(options, name).and_then(|v| u8::try_from(v).ok()) {
            limit.set(&mut config.limits, value);
        }
    }
    config.limits.als_overlap = changed_flag_property(options, "allowAlsOverlap", false);
    Some(config)
}

fn read_techniques(steps: Node, config: &mut SolverConfig) {
    let mut order = TABLE;
    for (position, step) in elements(steps) {
        let Some(entry) = position.checked_sub(FIRST).and_then(|i| order.get_mut(i)) else {
            continue;
        };
        if let Some(index) = number_property(step, "index") {
            entry.1 = index;
        }
        // HoDoKu has one entry for both types of Kraken Fish.
        let same = |t: Technique| t == entry.0 || (entry.0 == KrakenFish1 && t == KrakenFish2);
        for rule in config.rules.iter_mut().filter(|r| same(r.technique)) {
            rule.solve = changed_flag_property(step, "enabled", rule.solve);
            // Unlike HoDoKu, the default here is to list what is solved with.
            rule.list = match property(step, "allStepsEnabled") {
                Some(_) => changed_flag_property(step, "allStepsEnabled", entry.2),
                None => rule.list || rule.solve,
            };
            let level = number_property(step, "level").and_then(|l| usize::try_from(l - 1).ok());
            if let Some(&level) = level.and_then(|l| Difficulty::ALL.get(l)) {
                rule.difficulty = level;
            }
            if let Some(score) = number_property(step, "baseScore").and_then(|s| u32::try_from(s).ok()) {
                rule.score = score;
            }
        }
    }
    order.sort_by_key(|&(_, index, _)| index);
    let mut techniques: Vec<Technique> = order.iter().map(|&(t, ..)| t).collect();
    // Techniques without an entry stay next to their siblings.
    for (own, sibling, after) in [
        (KrakenFish2, KrakenFish1, 1),
        (DualTwoStringKite, TwoStringKite, 0),
        (DualEmptyRectangle, EmptyRectangle, 0),
    ] {
        if let Some(at) = techniques.iter().position(|&t| t == sibling) {
            techniques.insert(at + after, own);
        }
    }
    config.set_order(&techniques);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_covers_every_technique_in_the_default_order() {
        let mut table = TABLE.to_vec();
        table.sort_by_key(|&(_, index, _)| index);
        let expected = Technique::ALL
            .iter()
            .filter(|t| !matches!(t, DualTwoStringKite | DualEmptyRectangle | KrakenFish2));
        assert!(table.iter().map(|(t, ..)| t).eq(expected));
    }

    #[test]
    fn defaults_stay_defaults() {
        let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<java version="17" class="java.beans.XMLDecoder"><object class="sudoku.Options"/></java>"#;
        assert_eq!(read(text), Some(SolverConfig::default()));
        let empty = text.replace("/></java>", "><void property=\"orgSolverSteps\"/></object></java>");
        assert_eq!(read(&empty), Some(SolverConfig::default()));
    }

    /// A file written by HoDoKu 2.3.0 beta after changing some options.
    #[test]
    fn reads_a_file_from_hodoku() {
        let config = read(include_str!("../tests/data/hodoku.hcfg")).unwrap();
        let mut expected = SolverConfig::default();
        let rule = |config: &mut SolverConfig, t, solve, list, difficulty, score| {
            let r = config.rules.iter_mut().find(|r| r.technique == t).unwrap();
            (r.solve, r.list, r.difficulty, r.score) = (solve, list, difficulty, score);
        };
        rule(&mut expected, Swordfish, false, true, Difficulty::Hard, 222);
        rule(&mut expected, Whale, true, true, Difficulty::Extreme, 470);
        // Naked Pair was moved behind Hidden Triple.
        for _ in 0..3 {
            expected.shift(NakedPair, false);
        }
        expected.max_scores[2] = 2100;
        expected.max_scores[3] = 2100;
        expected.limits.fins = 3;
        expected.limits.endo_fins = 1;
        expected.limits.kraken_size = 5;
        expected.limits.kraken_fins = 3;
        expected.limits.als_chain = 7;
        expected.limits.als_overlap = true;
        assert_eq!(config, expected);
    }

    #[test]
    fn other_files_are_refused() {
        for text in [
            "",
            "language=en",
            "<java><object class=\"sudoku.Sudoku2\"/></java>",
            "<java>",
        ] {
            assert_eq!(read(text), None, "{text}");
        }
    }
}
