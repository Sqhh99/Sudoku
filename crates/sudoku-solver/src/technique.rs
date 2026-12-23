//! The catalogue of solving techniques with their rating metadata.
//!
//! Scores, difficulty levels and the search order follow HoDoKu's defaults so
//! that puzzle ratings are comparable.

use std::fmt;

/// Overall puzzle difficulty, derived from the hardest technique needed and
/// the accumulated score.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
    Unfair,
    Extreme,
}

impl Difficulty {
    pub const ALL: [Difficulty; 5] = [Self::Easy, Self::Medium, Self::Hard, Self::Unfair, Self::Extreme];

    /// Highest total score a puzzle of this level may reach.
    pub const fn max_score(self) -> u32 {
        match self {
            Self::Easy => 800,
            Self::Medium => 1000,
            Self::Hard => 1600,
            Self::Unfair => 1800,
            Self::Extreme => u32::MAX,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Easy => "Easy",
            Self::Medium => "Medium",
            Self::Hard => "Hard",
            Self::Unfair => "Unfair",
            Self::Extreme => "Extreme",
        }
    }

    pub fn next(self) -> Option<Self> {
        Self::ALL.get(self as usize + 1).copied()
    }

    pub fn prev(self) -> Option<Self> {
        (self as usize).checked_sub(1).map(|i| Self::ALL[i])
    }
}

impl fmt::Display for Difficulty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Family a technique belongs to; used for grouping in the UI.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Category {
    Singles,
    Intersections,
    Subsets,
    BasicFish,
    FinnedFish,
    FrankenFish,
    FinnedFrankenFish,
    MutantFish,
    FinnedMutantFish,
    SingleDigitPatterns,
    Wings,
    Uniqueness,
    Coloring,
    Miscellaneous,
    Chains,
    AlmostLockedSets,
    LastResort,
}

impl Category {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Singles => "Singles",
            Self::Intersections => "Intersections",
            Self::Subsets => "Subsets",
            Self::BasicFish => "Basic Fish",
            Self::FinnedFish => "Finned Fish",
            Self::FrankenFish => "Franken Fish",
            Self::FinnedFrankenFish => "Finned Franken Fish",
            Self::MutantFish => "Mutant Fish",
            Self::FinnedMutantFish => "Finned Mutant Fish",
            Self::SingleDigitPatterns => "Single Digit Patterns",
            Self::Wings => "Wings",
            Self::Uniqueness => "Uniqueness",
            Self::Coloring => "Coloring",
            Self::Miscellaneous => "Miscellaneous",
            Self::Chains => "Chains and Loops",
            Self::AlmostLockedSets => "Almost Locked Sets",
            Self::LastResort => "Last Resort",
        }
    }
}

macro_rules! techniques {
    (@enabled) => { true };
    (@enabled off) => { false };
    ($( $variant:ident => $name:literal, $cat:ident, $level:ident, $score:literal $(, $off:ident)?; )*) => {
        /// A solving technique.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum Technique {
            $( $variant, )*
        }

        impl Technique {
            /// Every technique in default search order (easiest first).
            pub const ALL: &'static [Technique] = &[ $( Technique::$variant, )* ];

            pub const fn name(self) -> &'static str {
                match self { $( Technique::$variant => $name, )* }
            }

            /// Stable identifier for files, e.g. `NakedPair`.
            pub const fn code(self) -> &'static str {
                match self { $( Technique::$variant => stringify!($variant), )* }
            }

            pub fn from_code(code: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|t| t.code() == code)
            }

            pub const fn category(self) -> Category {
                match self { $( Technique::$variant => Category::$cat, )* }
            }

            pub const fn difficulty(self) -> Difficulty {
                match self { $( Technique::$variant => Difficulty::$level, )* }
            }

            /// Score added to the puzzle rating each time the technique is used.
            pub const fn score(self) -> u32 {
                match self { $( Technique::$variant => $score, )* }
            }

            /// Whether the solver uses the technique unless told otherwise.
            pub const fn enabled_by_default(self) -> bool {
                match self { $( Technique::$variant => techniques!(@enabled $($off)?), )* }
            }
        }
    };
}

techniques! {
    FullHouse => "Full House", Singles, Easy, 4;
    NakedSingle => "Naked Single", Singles, Easy, 4;
    HiddenSingle => "Hidden Single", Singles, Easy, 14;
    LockedPair => "Locked Pair", Intersections, Medium, 40;
    LockedTriple => "Locked Triple", Intersections, Medium, 60;
    LockedCandidatesPointing => "Locked Candidates (Pointing)", Intersections, Medium, 50;
    LockedCandidatesClaiming => "Locked Candidates (Claiming)", Intersections, Medium, 50;
    NakedPair => "Naked Pair", Subsets, Medium, 60;
    NakedTriple => "Naked Triple", Subsets, Medium, 80;
    HiddenPair => "Hidden Pair", Subsets, Medium, 70;
    HiddenTriple => "Hidden Triple", Subsets, Medium, 100;
    NakedQuadruple => "Naked Quadruple", Subsets, Hard, 120;
    HiddenQuadruple => "Hidden Quadruple", Subsets, Hard, 150;
    XWing => "X-Wing", BasicFish, Hard, 140;
    Swordfish => "Swordfish", BasicFish, Hard, 150;
    Jellyfish => "Jellyfish", BasicFish, Hard, 160;
    Squirmbag => "Squirmbag", BasicFish, Unfair, 470, off;
    Whale => "Whale", BasicFish, Unfair, 470, off;
    Leviathan => "Leviathan", BasicFish, Unfair, 470, off;
    RemotePair => "Remote Pair", Chains, Hard, 110;
    BugPlusOne => "BUG+1", Uniqueness, Hard, 100;
    Skyscraper => "Skyscraper", SingleDigitPatterns, Hard, 130;
    DualTwoStringKite => "Dual 2-String Kite", SingleDigitPatterns, Hard, 150, off;
    TwoStringKite => "2-String Kite", SingleDigitPatterns, Hard, 150;
    TurbotFish => "Turbot Fish", SingleDigitPatterns, Hard, 120;
    DualEmptyRectangle => "Dual Empty Rectangle", SingleDigitPatterns, Hard, 120, off;
    EmptyRectangle => "Empty Rectangle", SingleDigitPatterns, Hard, 120;
    WWing => "W-Wing", Wings, Hard, 150;
    XyWing => "XY-Wing", Wings, Hard, 160;
    XyzWing => "XYZ-Wing", Wings, Hard, 180;
    UniqueRectangle1 => "Unique Rectangle Type 1", Uniqueness, Hard, 100;
    UniqueRectangle2 => "Unique Rectangle Type 2", Uniqueness, Hard, 100;
    UniqueRectangle3 => "Unique Rectangle Type 3", Uniqueness, Hard, 100;
    UniqueRectangle4 => "Unique Rectangle Type 4", Uniqueness, Hard, 100;
    UniqueRectangle5 => "Unique Rectangle Type 5", Uniqueness, Hard, 100;
    UniqueRectangle6 => "Unique Rectangle Type 6", Uniqueness, Hard, 100;
    HiddenRectangle => "Hidden Rectangle", Uniqueness, Hard, 100;
    AvoidableRectangle1 => "Avoidable Rectangle Type 1", Uniqueness, Hard, 100;
    AvoidableRectangle2 => "Avoidable Rectangle Type 2", Uniqueness, Hard, 100;
    FinnedXWing => "Finned X-Wing", FinnedFish, Hard, 130;
    SashimiXWing => "Sashimi X-Wing", FinnedFish, Hard, 150;
    FinnedSwordfish => "Finned Swordfish", FinnedFish, Unfair, 200;
    SashimiSwordfish => "Sashimi Swordfish", FinnedFish, Unfair, 240;
    FinnedJellyfish => "Finned Jellyfish", FinnedFish, Unfair, 250;
    SashimiJellyfish => "Sashimi Jellyfish", FinnedFish, Unfair, 260;
    FinnedSquirmbag => "Finned Squirmbag", FinnedFish, Unfair, 470, off;
    SashimiSquirmbag => "Sashimi Squirmbag", FinnedFish, Unfair, 470, off;
    FinnedWhale => "Finned Whale", FinnedFish, Unfair, 470, off;
    SashimiWhale => "Sashimi Whale", FinnedFish, Unfair, 470, off;
    FinnedLeviathan => "Finned Leviathan", FinnedFish, Unfair, 470, off;
    SashimiLeviathan => "Sashimi Leviathan", FinnedFish, Unfair, 470, off;
    SueDeCoq => "Sue de Coq", Miscellaneous, Unfair, 250;
    SimpleColors => "Simple Colors", Coloring, Hard, 150;
    MultiColors => "Multi Colors", Coloring, Hard, 200;
    XChain => "X-Chain", Chains, Unfair, 260;
    XyChain => "XY-Chain", Chains, Unfair, 260;
    NiceLoop => "Nice Loop / AIC", Chains, Unfair, 280;
    GroupedNiceLoop => "Grouped Nice Loop / AIC", Chains, Unfair, 300;
    AlsXz => "ALS-XZ", AlmostLockedSets, Unfair, 300;
    AlsXyWing => "ALS-XY-Wing", AlmostLockedSets, Unfair, 320;
    AlsXyChain => "ALS-XY-Chain", AlmostLockedSets, Unfair, 340;
    DeathBlossom => "Death Blossom", AlmostLockedSets, Unfair, 360, off;
    FrankenXWing => "Franken X-Wing", FrankenFish, Unfair, 300;
    FrankenSwordfish => "Franken Swordfish", FrankenFish, Unfair, 350;
    FrankenJellyfish => "Franken Jellyfish", FrankenFish, Unfair, 370, off;
    FrankenSquirmbag => "Franken Squirmbag", FrankenFish, Extreme, 470, off;
    FrankenWhale => "Franken Whale", FrankenFish, Extreme, 470, off;
    FrankenLeviathan => "Franken Leviathan", FrankenFish, Extreme, 470, off;
    FinnedFrankenXWing => "Finned Franken X-Wing", FinnedFrankenFish, Unfair, 390;
    FinnedFrankenSwordfish => "Finned Franken Swordfish", FinnedFrankenFish, Unfair, 410;
    FinnedFrankenJellyfish => "Finned Franken Jellyfish", FinnedFrankenFish, Unfair, 430, off;
    FinnedFrankenSquirmbag => "Finned Franken Squirmbag", FinnedFrankenFish, Extreme, 470, off;
    FinnedFrankenWhale => "Finned Franken Whale", FinnedFrankenFish, Extreme, 470, off;
    FinnedFrankenLeviathan => "Finned Franken Leviathan", FinnedFrankenFish, Extreme, 470, off;
    MutantXWing => "Mutant X-Wing", MutantFish, Extreme, 450, off;
    MutantSwordfish => "Mutant Swordfish", MutantFish, Extreme, 450, off;
    MutantJellyfish => "Mutant Jellyfish", MutantFish, Extreme, 450, off;
    MutantSquirmbag => "Mutant Squirmbag", MutantFish, Extreme, 470, off;
    MutantWhale => "Mutant Whale", MutantFish, Extreme, 470, off;
    MutantLeviathan => "Mutant Leviathan", MutantFish, Extreme, 470, off;
    FinnedMutantXWing => "Finned Mutant X-Wing", FinnedMutantFish, Extreme, 470, off;
    FinnedMutantSwordfish => "Finned Mutant Swordfish", FinnedMutantFish, Extreme, 470, off;
    FinnedMutantJellyfish => "Finned Mutant Jellyfish", FinnedMutantFish, Extreme, 470, off;
    FinnedMutantSquirmbag => "Finned Mutant Squirmbag", FinnedMutantFish, Extreme, 470, off;
    FinnedMutantWhale => "Finned Mutant Whale", FinnedMutantFish, Extreme, 470, off;
    FinnedMutantLeviathan => "Finned Mutant Leviathan", FinnedMutantFish, Extreme, 470, off;
    KrakenFish1 => "Kraken Fish Type 1", LastResort, Extreme, 500, off;
    KrakenFish2 => "Kraken Fish Type 2", LastResort, Extreme, 500, off;
    ForcingChain => "Forcing Chain", LastResort, Extreme, 500;
    ForcingNet => "Forcing Net", LastResort, Extreme, 700;
    TemplateSet => "Template Set", LastResort, Extreme, 10000, off;
    TemplateDelete => "Template Delete", LastResort, Extreme, 10000, off;
    BruteForce => "Brute Force", LastResort, Extreme, 10000;
}

impl fmt::Display for Technique {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn difficulty_walk() {
        assert_eq!(Difficulty::Easy.next(), Some(Difficulty::Medium));
        assert_eq!(Difficulty::Extreme.next(), None);
        assert_eq!(Difficulty::Easy.prev(), None);
        assert_eq!(Technique::ALL.first(), Some(&Technique::FullHouse));
        assert_eq!(Technique::XWing.category(), Category::BasicFish);
    }
}
