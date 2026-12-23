//! What the solver may use and how it rates: the solver profile.
//!
//! A profile is written as `key=value` lines, only for what differs from the
//! defaults (see [`SolverConfig::to_text`]), so that it can share a file with
//! other settings.

use crate::technique::{Difficulty, Technique};
use std::fmt::Write;

/// How the solver treats one technique.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rule {
    pub technique: Technique,
    /// Used for solving, hints and ratings.
    pub solve: bool,
    /// Listed by [`crate::Solver::all_steps`].
    pub list: bool,
    pub difficulty: Difficulty,
    pub score: u32,
}

impl Rule {
    pub fn new(technique: Technique) -> Self {
        let solve = technique.enabled_by_default();
        Self {
            technique,
            solve,
            // HoDoKu lists Death Blossoms, but does not solve with them.
            list: solve || technique == Technique::DeathBlossom,
            difficulty: technique.difficulty(),
            score: technique.score(),
        }
    }
}

/// How far the searches go. The defaults are HoDoKu's where it has them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Fins of Franken and mutant fish, endo fins included.
    pub fins: u8,
    /// Endo fins of Franken and mutant fish.
    pub endo_fins: u8,
    /// Largest Kraken fish.
    pub kraken_size: u8,
    /// Fins of a Kraken fish.
    pub kraken_fins: u8,
    /// Links of X-Chains, XY-Chains and Nice Loops.
    pub chain_links: u8,
    /// Sets of an ALS-XY-Chain.
    pub als_chain: u8,
    /// Whether the almost locked sets of a step may share cells.
    pub als_overlap: bool,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            fins: 5,
            endo_fins: 2,
            kraken_size: 4,
            kraken_fins: 2,
            chain_links: 24,
            als_chain: 6,
            als_overlap: false,
        }
    }
}

/// A numeric limit, for editors and files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limit {
    Fins,
    EndoFins,
    KrakenSize,
    KrakenFins,
    ChainLinks,
    AlsChain,
}

impl Limit {
    pub const ALL: [Limit; 6] = [
        Self::Fins,
        Self::EndoFins,
        Self::KrakenSize,
        Self::KrakenFins,
        Self::ChainLinks,
        Self::AlsChain,
    ];

    fn code(self) -> &'static str {
        match self {
            Self::Fins => "fins",
            Self::EndoFins => "endo_fins",
            Self::KrakenSize => "kraken_size",
            Self::KrakenFins => "kraken_fins",
            Self::ChainLinks => "chain_links",
            Self::AlsChain => "als_chain",
        }
    }

    /// The values it can take.
    pub fn range(self) -> std::ops::RangeInclusive<u8> {
        match self {
            Self::Fins | Self::KrakenFins => 1..=7,
            Self::EndoFins => 0..=5,
            Self::KrakenSize => 2..=7,
            Self::ChainLinks => 3..=39,
            Self::AlsChain => 4..=8,
        }
    }

    pub fn get(self, limits: &Limits) -> u8 {
        match self {
            Self::Fins => limits.fins,
            Self::EndoFins => limits.endo_fins,
            Self::KrakenSize => limits.kraken_size,
            Self::KrakenFins => limits.kraken_fins,
            Self::ChainLinks => limits.chain_links,
            Self::AlsChain => limits.als_chain,
        }
    }

    /// Sets the limit to the nearest allowed value.
    pub fn set(self, limits: &mut Limits, value: u8) {
        let field = match self {
            Self::Fins => &mut limits.fins,
            Self::EndoFins => &mut limits.endo_fins,
            Self::KrakenSize => &mut limits.kraken_size,
            Self::KrakenFins => &mut limits.kraken_fins,
            Self::ChainLinks => &mut limits.chain_links,
            Self::AlsChain => &mut limits.als_chain,
        };
        *field = value.clamp(*self.range().start(), *self.range().end());
    }
}

/// Which techniques the solver may use, how it rates them, and how far it
/// searches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SolverConfig {
    /// The techniques in search order.
    pub rules: Vec<Rule>,
    /// Highest total score of each level but the last, which has no limit.
    pub max_scores: [u32; 4],
    pub limits: Limits,
}

impl Default for SolverConfig {
    fn default() -> Self {
        Self {
            rules: Technique::ALL.iter().map(|&t| Rule::new(t)).collect(),
            max_scores: std::array::from_fn(|i| Difficulty::ALL[i].max_score()),
            limits: Limits::default(),
        }
    }
}

impl SolverConfig {
    /// The given techniques, both for solving and for listing.
    pub fn only(techniques: Vec<Technique>) -> Self {
        let on = |t| Rule {
            solve: true,
            list: true,
            ..Rule::new(t)
        };
        Self {
            rules: techniques.into_iter().map(on).collect(),
            ..Self::default()
        }
    }

    /// Only the default techniques up to (and including) `difficulty`, plus nothing
    /// else: used when a puzzle must be solvable by simpler means.
    pub fn up_to(difficulty: Difficulty) -> Self {
        let mut techniques = Self::default().techniques();
        techniques.retain(|t| t.difficulty() <= difficulty);
        Self::only(techniques)
    }

    pub fn singles_only() -> Self {
        Self::only(vec![
            Technique::FullHouse,
            Technique::NakedSingle,
            Technique::HiddenSingle,
        ])
    }

    /// The same profile, listing every technique.
    pub fn listing_all(mut self) -> Self {
        self.rules.iter_mut().for_each(|r| r.list = true);
        self
    }

    /// The techniques for solving, in search order.
    pub fn techniques(&self) -> Vec<Technique> {
        self.rules.iter().filter(|r| r.solve).map(|r| r.technique).collect()
    }

    /// The techniques that are listed, in search order.
    pub fn listed(&self) -> Vec<Technique> {
        self.rules.iter().filter(|r| r.list).map(|r| r.technique).collect()
    }

    pub fn rule(&self, technique: Technique) -> Rule {
        let rule = self.rules.iter().find(|r| r.technique == technique);
        rule.copied().unwrap_or_else(|| Rule::new(technique))
    }

    pub fn rule_mut(&mut self, technique: Technique) -> Option<&mut Rule> {
        self.rules.iter_mut().find(|r| r.technique == technique)
    }

    pub fn difficulty(&self, technique: Technique) -> Difficulty {
        self.rule(technique).difficulty
    }

    pub fn score(&self, technique: Technique) -> u32 {
        self.rule(technique).score
    }

    /// Highest total score of a puzzle of this level.
    pub fn max_score(&self, difficulty: Difficulty) -> u32 {
        self.max_scores.get(difficulty as usize).copied().unwrap_or(u32::MAX)
    }

    /// Sets the highest score of a level and moves the others along, so that
    /// a higher level never has a lower limit. No effect on the last level.
    pub fn set_max_score(&mut self, difficulty: Difficulty, score: u32) {
        let level = difficulty as usize;
        if level >= self.max_scores.len() {
            return;
        }
        for (i, max) in self.max_scores.iter_mut().enumerate() {
            if i == level || (i < level && *max > score) || (i > level && *max < score) {
                *max = score;
            }
        }
    }

    /// Moves a technique up (earlier) or down in the search order.
    pub fn shift(&mut self, technique: Technique, up: bool) {
        let Some(from) = self.rules.iter().position(|r| r.technique == technique) else {
            return;
        };
        let to = if up { from.checked_sub(1) } else { Some(from + 1) };
        if let Some(to) = to.filter(|&to| to < self.rules.len()) {
            self.rules.swap(from, to);
        }
    }

    /// Moves a technique to the place of another one.
    pub fn move_to(&mut self, technique: Technique, target: Technique) {
        let position = |t| self.rules.iter().position(|r| r.technique == t);
        if let (Some(from), Some(to)) = (position(technique), position(target)) {
            let rule = self.rules.remove(from);
            self.rules.insert(to, rule);
        }
    }

    /// The differences from the default profile as `key=value` lines:
    /// ```text
    /// solver.order=FullHouse,HiddenSingle,…
    /// solver.technique.NakedPair=solve+list,hard,120
    /// solver.max_scores=800,1000,1600,1800
    /// solver.limit.fins=4
    /// solver.limit.als_overlap=true
    /// ```
    pub fn to_text(&self) -> String {
        let default = Self::default();
        let mut out = String::new();
        if !self
            .rules
            .iter()
            .map(|r| r.technique)
            .eq(Technique::ALL.iter().copied())
        {
            let order: Vec<&str> = self.rules.iter().map(|r| r.technique.code()).collect();
            let _ = writeln!(out, "solver.order={}", order.join(","));
        }
        for rule in self.rules.iter().filter(|r| **r != Rule::new(r.technique)) {
            let uses = match (rule.solve, rule.list) {
                (true, true) => "solve+list",
                (true, false) => "solve",
                (false, true) => "list",
                (false, false) => "off",
            };
            let level = rule.difficulty.name().to_lowercase();
            let code = rule.technique.code();
            let _ = writeln!(out, "solver.technique.{code}={uses},{level},{}", rule.score);
        }
        if self.max_scores != default.max_scores {
            let scores = self.max_scores.map(|s| s.to_string());
            let _ = writeln!(out, "solver.max_scores={}", scores.join(","));
        }
        for limit in Limit::ALL {
            let value = limit.get(&self.limits);
            if value != limit.get(&default.limits) {
                let _ = writeln!(out, "solver.limit.{}={value}", limit.code());
            }
        }
        if self.limits.als_overlap != default.limits.als_overlap {
            let _ = writeln!(out, "solver.limit.als_overlap={}", self.limits.als_overlap);
        }
        out
    }

    /// Applies one entry of [`Self::to_text`]. Returns whether the key belongs
    /// to a solver profile. Names and values it does not know are ignored, as
    /// they may come from another version.
    pub fn apply_entry(&mut self, key: &str, value: &str) -> bool {
        let Some(key) = key.strip_prefix("solver.") else {
            return false;
        };
        if let Some(code) = key.strip_prefix("technique.") {
            if let Some(rule) = Technique::from_code(code).and_then(|t| self.rule_mut(t)) {
                parse_rule(rule, value);
            }
        } else if let Some(code) = key.strip_prefix("limit.") {
            if code == "als_overlap" {
                self.limits.als_overlap = value == "true";
            } else if let (Some(limit), Ok(value)) = (Limit::ALL.iter().find(|l| l.code() == code), value.parse()) {
                limit.set(&mut self.limits, value);
            }
        } else if key == "order" {
            self.set_order(
                &value
                    .split(',')
                    .filter_map(|c| Technique::from_code(c.trim()))
                    .collect::<Vec<_>>(),
            );
        } else if key == "max_scores" {
            let scores: Vec<u32> = value.split(',').filter_map(|s| s.trim().parse().ok()).collect();
            if let Ok(scores) = <[u32; 4]>::try_from(scores)
                && scores.is_sorted()
            {
                self.max_scores = scores;
            }
        } else {
            return false;
        }
        true
    }

    /// Puts the techniques in this order. Those it leaves out (added in a
    /// later version, say) stay behind their predecessor in the default order.
    pub fn set_order(&mut self, order: &[Technique]) {
        let mut techniques: Vec<Technique> = Vec::with_capacity(Technique::ALL.len());
        for &t in order {
            if !techniques.contains(&t) {
                techniques.push(t);
            }
        }
        for (i, &t) in Technique::ALL.iter().enumerate() {
            if !techniques.contains(&t) {
                let before = i.checked_sub(1).map(|p| Technique::ALL[p]);
                let at = techniques.iter().position(|x| Some(*x) == before).map_or(0, |p| p + 1);
                techniques.insert(at, t);
            }
        }
        self.rules = techniques.into_iter().map(|t| self.rule(t)).collect();
    }
}

/// Reads `uses,level,score`; each part it cannot read keeps its value.
fn parse_rule(rule: &mut Rule, value: &str) {
    let mut parts = value.split(',').map(str::trim);
    if let Some((solve, list)) = match parts.next() {
        Some("solve+list") => Some((true, true)),
        Some("solve") => Some((true, false)),
        Some("list") => Some((false, true)),
        Some("off") => Some((false, false)),
        _ => None,
    } {
        (rule.solve, rule.list) = (solve, list);
    }
    let level = parts.next().unwrap_or_default();
    if let Some(d) = Difficulty::ALL
        .into_iter()
        .find(|d| d.name().eq_ignore_ascii_case(level))
    {
        rule.difficulty = d;
    }
    if let Some(score) = parts.next().and_then(|s| s.parse().ok()) {
        rule.score = score;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> SolverConfig {
        let mut config = SolverConfig::default();
        for (key, value) in text.lines().filter_map(|l| l.split_once('=')) {
            config.apply_entry(key, value);
        }
        config
    }

    fn rule_mut(config: &mut SolverConfig, technique: Technique) -> &mut Rule {
        config.rule_mut(technique).unwrap()
    }

    #[test]
    fn a_moved_technique_takes_the_place_of_the_target() {
        let mut config = SolverConfig::default();
        let order = |c: &SolverConfig| c.rules[..4].iter().map(|r| r.technique).collect::<Vec<_>>();
        let [a, b, c, d] = order(&config)[..] else {
            unreachable!()
        };
        config.move_to(a, c);
        assert_eq!(order(&config), [b, c, a, d]);
        config.move_to(a, b);
        assert_eq!(config, SolverConfig::default());
    }

    #[test]
    fn text_roundtrip() {
        assert_eq!(SolverConfig::default().to_text(), "");
        let mut config = SolverConfig::default();
        config.shift(Technique::NakedPair, true);
        rule_mut(&mut config, Technique::Swordfish).solve = false;
        rule_mut(&mut config, Technique::KrakenFish1).score = 999;
        rule_mut(&mut config, Technique::XyWing).difficulty = Difficulty::Unfair;
        config.set_max_score(Difficulty::Hard, 900);
        config.limits = Limits {
            fins: 3,
            endo_fins: 0,
            kraken_size: 3,
            kraken_fins: 1,
            chain_links: 11,
            als_chain: 5,
            als_overlap: true,
        };
        assert_eq!(config.max_scores, [800, 900, 900, 1800]);
        assert_eq!(parse(&config.to_text()), config, "{}", config.to_text());
    }

    #[test]
    fn unknown_or_odd_entries_are_ignored() {
        let config = parse(
            "solver.technique.Telepathy=off,easy,1\nsolver.limit.fins=200\nsolver.limit.luck=3\nsolver.max_scores=5,4,3,2\nsolver.technique.XWing=maybe,impossible,many\nother=1",
        );
        let mut expected = SolverConfig::default();
        expected.limits.fins = 7;
        assert_eq!(config, expected);
        assert!(!SolverConfig::default().apply_entry("language", "en"));
    }

    #[test]
    fn a_partial_order_keeps_every_technique() {
        let config = parse("solver.order=HiddenSingle,FullHouse,XWing,HiddenSingle,Unknown");
        let order: Vec<Technique> = config.rules.iter().map(|r| r.technique).collect();
        assert_eq!(order.len(), Technique::ALL.len());
        let at = |t| order.iter().position(|x| *x == t).unwrap();
        assert!(at(Technique::HiddenSingle) < at(Technique::FullHouse));
        assert_eq!(at(Technique::NakedSingle), at(Technique::FullHouse) + 1);
        assert_eq!(at(Technique::Swordfish), at(Technique::XWing) + 1);
    }
}
