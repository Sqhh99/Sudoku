//! Conditions on the solution of a puzzle.

use clap::{Args, ValueEnum};
use std::str::FromStr;
use sudoku_formats::library;
use sudoku_solver::{Difficulty, SolveResult, Technique};

#[derive(Clone, Copy, ValueEnum)]
pub enum Level {
    Easy,
    Medium,
    Hard,
    Unfair,
    Extreme,
}

impl From<Level> for Difficulty {
    fn from(level: Level) -> Self {
        Self::ALL[level as usize]
    }
}

/// Finds a technique by its code, its name or its code in HoDoKu's library.
/// Case, spaces and punctuation do not matter.
pub fn parse_technique(text: &str) -> Result<Technique, String> {
    let plain = |s: &str| -> String {
        let chars = s.chars().filter(|c| c.is_alphanumeric());
        chars.flat_map(char::to_lowercase).collect()
    };
    let wanted = plain(text);
    let matches = |t: &Technique| plain(t.code()) == wanted || plain(t.name()) == wanted;
    let technique = Technique::ALL.iter().copied().find(matches);
    technique
        .or_else(|| library::technique(text))
        .ok_or_else(|| format!("unknown technique `{text}`, see `sudoku-cli techniques`"))
}

/// A technique and how often a solution uses it: `XWing`, `XWing=2`,
/// `XWing=2..`, `XWing=1..3`.
#[derive(Clone, Debug, PartialEq)]
pub struct Uses {
    technique: Technique,
    min: usize,
    max: usize,
}

impl FromStr for Uses {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let (name, range) = text.split_once('=').unwrap_or((text, "1.."));
        let technique = parse_technique(name)?;
        let number = |s: &str, default| match s {
            "" => Ok(default),
            s => s.parse().map_err(|_| format!("`{range}` is not a number or range")),
        };
        let (min, max) = match range.split_once("..") {
            Some((min, max)) => (number(min, 0)?, number(max, usize::MAX)?),
            None => (number(range, 1)?, number(range, 1)?),
        };
        if min > max {
            return Err(format!("the range `{range}` is empty"));
        }
        Ok(Self { technique, min, max })
    }
}

#[derive(Args)]
pub struct Query {
    /// Solution uses this technique: `XWing`, `XWing=2`, `XWing=1..3`. Repeat
    /// for several techniques, which must all be used
    #[arg(short, long, value_name = "TECHNIQUE")]
    with: Vec<Uses>,
    /// Solution does not use this technique
    #[arg(short = 'x', long, value_name = "TECHNIQUE", value_parser = parse_technique)]
    without: Vec<Technique>,
    /// Lowest score
    #[arg(long, value_name = "SCORE")]
    min_score: Option<u32>,
    /// Highest score
    #[arg(long, value_name = "SCORE")]
    max_score: Option<u32>,
}

impl Query {
    pub fn matches(&self, result: &SolveResult) -> bool {
        let counts = result.technique_counts();
        let count = |technique| counts.iter().find(|(t, _)| *t == technique).map_or(0, |(_, n)| *n);
        self.with
            .iter()
            .all(|uses| (uses.min..=uses.max).contains(&count(uses.technique)))
            && self.without.iter().all(|t| count(*t) == 0)
            && self.min_score.is_none_or(|min| result.score >= min)
            && self.max_score.is_none_or(|max| result.score <= max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn techniques_are_found_by_code_and_name() {
        for name in ["XWing", "x-wing", "X Wing", "0300"] {
            assert_eq!(parse_technique(name), Ok(Technique::XWing), "{name}");
        }
        assert!(parse_technique("wing").is_err());
    }

    #[test]
    fn uses_have_ranges() {
        let uses = |text: &str| text.parse::<Uses>().map(|u| (u.min, u.max));
        assert_eq!(uses("xwing"), Ok((1, usize::MAX)));
        assert_eq!(uses("xwing=2"), Ok((2, 2)));
        assert_eq!(uses("xwing=2.."), Ok((2, usize::MAX)));
        assert_eq!(uses("xwing=..3"), Ok((0, 3)));
        assert!(uses("xwing=3..1").is_err() && uses("xwing=many").is_err());
    }
}
