//! HoDoKu's library format, which describes a position and a step in it:
//! `:0400:1:<cells>:<eliminated>:<eliminations>:<placements>:`.
//!
//! Collections of such lines are used as regression tests of a solver.

use crate::text::assemble;
use sudoku_core::{Candidate, Cell, DigitSet, Grid, ParseError};
use sudoku_solver::Technique::{self, *};
use sudoku_solver::{Role, Step};

/// The codes of the techniques. Those with several codes have variants that
/// are one technique here.
const CODES: [(&str, Technique); 100] = [
    ("0000", FullHouse),
    ("0002", HiddenSingle),
    ("0003", NakedSingle),
    ("0100", LockedCandidatesPointing),
    ("0101", LockedCandidatesClaiming),
    ("0110", LockedPair),
    ("0111", LockedTriple),
    ("0200", NakedPair),
    ("0201", NakedTriple),
    ("0202", NakedQuadruple),
    ("0210", HiddenPair),
    ("0211", HiddenTriple),
    ("0212", HiddenQuadruple),
    ("0300", XWing),
    ("0301", Swordfish),
    ("0302", Jellyfish),
    ("0303", Squirmbag),
    ("0304", Whale),
    ("0305", Leviathan),
    ("0310", FinnedXWing),
    ("0311", FinnedSwordfish),
    ("0312", FinnedJellyfish),
    ("0313", FinnedSquirmbag),
    ("0314", FinnedWhale),
    ("0315", FinnedLeviathan),
    ("0320", SashimiXWing),
    ("0321", SashimiSwordfish),
    ("0322", SashimiJellyfish),
    ("0323", SashimiSquirmbag),
    ("0324", SashimiWhale),
    ("0325", SashimiLeviathan),
    ("0330", FrankenXWing),
    ("0331", FrankenSwordfish),
    ("0332", FrankenJellyfish),
    ("0333", FrankenSquirmbag),
    ("0334", FrankenWhale),
    ("0335", FrankenLeviathan),
    ("0340", FinnedFrankenXWing),
    ("0341", FinnedFrankenSwordfish),
    ("0342", FinnedFrankenJellyfish),
    ("0343", FinnedFrankenSquirmbag),
    ("0344", FinnedFrankenWhale),
    ("0345", FinnedFrankenLeviathan),
    ("0350", MutantXWing),
    ("0351", MutantSwordfish),
    ("0352", MutantJellyfish),
    ("0353", MutantSquirmbag),
    ("0354", MutantWhale),
    ("0355", MutantLeviathan),
    ("0360", FinnedMutantXWing),
    ("0361", FinnedMutantSwordfish),
    ("0362", FinnedMutantJellyfish),
    ("0363", FinnedMutantSquirmbag),
    ("0364", FinnedMutantWhale),
    ("0365", FinnedMutantLeviathan),
    ("0371", KrakenFish1),
    ("0372", KrakenFish2),
    ("0400", Skyscraper),
    ("0401", TwoStringKite),
    ("0402", EmptyRectangle),
    ("0403", TurbotFish),
    ("0404", DualTwoStringKite),
    ("0405", DualEmptyRectangle),
    ("0500", SimpleColors),
    ("0501", SimpleColors),
    ("0502", MultiColors),
    ("0503", MultiColors),
    ("0600", UniqueRectangle1),
    ("0601", UniqueRectangle2),
    ("0602", UniqueRectangle3),
    ("0603", UniqueRectangle4),
    ("0604", UniqueRectangle5),
    ("0605", UniqueRectangle6),
    ("0606", HiddenRectangle),
    ("0607", AvoidableRectangle1),
    ("0608", AvoidableRectangle2),
    ("0610", BugPlusOne),
    ("0701", XChain),
    ("0702", XyChain),
    ("0703", RemotePair),
    ("0706", NiceLoop),
    ("0707", NiceLoop),
    ("0708", NiceLoop),
    ("0709", GroupedNiceLoop),
    ("0710", GroupedNiceLoop),
    ("0711", GroupedNiceLoop),
    ("0800", XyWing),
    ("0801", XyzWing),
    ("0803", WWing),
    ("0901", AlsXz),
    ("0902", AlsXyWing),
    ("0903", AlsXyChain),
    ("0904", DeathBlossom),
    ("1101", SueDeCoq),
    ("1201", TemplateSet),
    ("1202", TemplateDelete),
    ("1301", ForcingChain),
    ("1302", ForcingChain),
    ("1303", ForcingNet),
    ("1304", ForcingNet),
];

/// A line of a library.
#[derive(Clone, Debug, PartialEq)]
pub struct Case {
    pub grid: Grid,
    /// `None` for a position without a step or with an unknown code.
    pub technique: Option<Technique>,
    /// The step must *not* be found.
    pub fails: bool,
    pub eliminations: Vec<Candidate>,
    pub placements: Vec<Candidate>,
}

/// Reads a line, or returns `None` if it is in another format.
pub fn read(line: &str) -> Option<Result<Case, ParseError>> {
    let parts: Vec<&str> = line.trim().split(':').collect();
    if !(7..=8).contains(&parts.len()) || !parts[0].is_empty() {
        return None;
    }
    let (code, variant) = parts[1].split_once('-').unwrap_or((parts[1], ""));
    let mut givens = [0; 81];
    let mut placed = [0; 81];
    let mut cell = 0;
    let mut given = true;
    for ch in parts[3].chars() {
        let digit = match ch {
            '+' => {
                given = false;
                continue;
            }
            '1'..='9' => ch as u8 - b'0',
            '0' | '.' => 0,
            _ => continue,
        };
        if cell < 81 {
            placed[cell] = digit;
            if given {
                givens[cell] = digit;
            }
        }
        cell += 1;
        given = true;
    }
    if cell != 81 {
        return Some(Err(ParseError::WrongLength(cell)));
    }
    let mut allowed = [DigitSet::ALL; 81];
    for c in candidates(parts[4]) {
        allowed[c.cell as usize].remove(c.digit);
    }
    Some(assemble(&givens, &placed, Some(&allowed)).map(|grid| Case {
        grid,
        technique: technique(code),
        fails: variant.starts_with('x'),
        eliminations: candidates(parts[5]),
        placements: candidates(parts[6]),
    }))
}

/// Candidates written as digit, row and column.
fn candidates(text: &str) -> Vec<Candidate> {
    let candidate = |word: &str| match *word.as_bytes() {
        [d @ b'1'..=b'9', r @ b'1'..=b'9', c @ b'1'..=b'9'] => {
            Some(Candidate::new((r - b'1') * 9 + (c - b'1'), d - b'0'))
        }
        _ => None,
    };
    text.split_whitespace().filter_map(candidate).collect()
}

fn write_candidates(candidates: &[Candidate]) -> String {
    let mut sorted = candidates.to_vec();
    sorted.sort_by_key(|c| (c.digit, c.cell));
    let word = |c: &Candidate| format!("{}{}{}", c.digit, c.cell / 9 + 1, c.cell % 9 + 1);
    sorted.iter().map(word).collect::<Vec<_>>().join(" ")
}

pub fn technique(code: &str) -> Option<Technique> {
    CODES.iter().find(|(c, _)| *c == code).map(|&(_, t)| t)
}

/// The code of a technique; the first one if it has variants. `None` for
/// brute force, which has no code.
pub fn code(technique: Technique) -> Option<&'static str> {
    CODES.iter().find(|(_, t)| *t == technique).map(|&(c, _)| c)
}

pub(crate) fn write(grid: &Grid, step: Option<&Step>) -> String {
    let mut cells = String::new();
    let mut eliminated = Vec::new();
    for c in 0..81 as Cell {
        match grid.value(c) {
            0 => {
                cells.push('.');
                let missing = |&d: &u8| !grid.has_candidate(c, d);
                eliminated.extend(grid.allowed_digits(c).iter().filter(missing).map(|d| (c, d)));
            }
            v => {
                if !grid.is_given(c) {
                    cells.push('+');
                }
                cells.push((b'0' + v) as char);
            }
        }
    }
    // By cell here, unlike the lists of a step.
    let eliminated: Vec<String> = eliminated
        .into_iter()
        .map(|(c, d)| write_candidates(&[Candidate::new(c, d)]))
        .collect();
    let eliminated = eliminated.join(" ");
    let Some(step) = step else {
        return format!(":0000:x:{cells}:{eliminated}::");
    };
    let digits: DigitSet = if step.placements.is_empty() {
        let main = step.highlights.iter().filter(|(_, role)| *role == Role::Primary);
        main.map(|(c, _)| c.digit).collect()
    } else {
        step.placements.iter().map(|c| c.digit).collect()
    };
    format!(
        ":{}:{}:{cells}:{eliminated}:{}:{}:",
        code(step.technique).unwrap_or("xxxx"),
        digits.iter().map(|d| (b'0' + d) as char).collect::<String>(),
        write_candidates(&step.eliminations),
        write_candidates(&step.placements),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    use sudoku_solver::{Solver, SolverConfig};

    #[test]
    fn every_technique_but_brute_force_has_a_code() {
        for &t in Technique::ALL {
            assert_eq!(code(t).is_none(), t == BruteForce, "{t:?}");
        }
        let codes: BTreeSet<&str> = CODES.iter().map(|(c, _)| *c).collect();
        assert_eq!(codes.len(), CODES.len());
    }

    #[test]
    fn steps_roundtrip() {
        let grid =
            Grid::parse("1.7....386..8...9.......2..97..........6.94.3...5...2.3..7.8.....9..46.5.5..1..4.").unwrap();
        for step in Solver::default().solve(&grid).steps {
            let case = read(&write(&grid, Some(&step))).unwrap().unwrap();
            assert_eq!(case.technique, Some(step.technique));
            let set = |c: &[Candidate]| c.iter().map(|c| (c.cell, c.digit)).collect::<BTreeSet<_>>();
            assert_eq!(set(&case.eliminations), set(&step.eliminations));
            assert_eq!(set(&case.placements), set(&step.placements));
        }
    }

    /// Steps that HoDoKu used to solve random puzzles.
    #[test]
    fn finds_the_steps_of_hodoku() {
        let mut missing = Vec::new();
        for line in include_str!("../tests/data/steps.txt").lines() {
            let case = read(line).unwrap().unwrap();
            let technique = case.technique.expect(line);
            let solver = Solver::new(SolverConfig::only(vec![technique]));
            let set = |c: &[Candidate]| c.iter().map(|c| (c.cell, c.digit)).collect::<BTreeSet<_>>();
            // What the steps rule out in total: HoDoKu splits some steps
            // differently, and rules out the other candidates of a cell where
            // we place its digit.
            let effect = |eliminations: &[Candidate], placements: &[Candidate]| {
                let mut out = set(eliminations);
                for p in placements {
                    let others = case.grid.candidates(p.cell).iter().filter(|d| *d != p.digit);
                    out.extend(others.map(|d| (p.cell, d)));
                }
                out
            };
            let wanted = effect(&case.eliminations, &case.placements);
            let steps = solver.all_steps(&case.grid);
            let placed: BTreeSet<_> = steps.iter().flat_map(|s| set(&s.placements)).collect();
            let found: BTreeSet<_> = steps
                .iter()
                .flat_map(|s| effect(&s.eliminations, &s.placements))
                .collect();
            if !wanted.is_subset(&found) || !(set(&case.placements).is_subset(&placed)) {
                missing.push((technique, line));
            }
        }
        // A locked pair here, chains that return to their first candidate, a
        // chain of overlapping ALS and a rare form of Sue de Coq.
        let known = [NakedPair, NiceLoop, SueDeCoq, AlsXyChain, XChain];
        let techniques: Vec<Technique> = missing.iter().map(|(t, _)| *t).collect();
        assert_eq!(techniques, known, "{missing:#?}");
    }
}
