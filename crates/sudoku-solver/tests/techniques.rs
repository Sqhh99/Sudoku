//! Regression fixtures for the technique finders.
//!
//! Each fixture is a grid state, an effect the technique must report there,
//! and (when one exists) a "breaker": a candidate whose return removes the
//! pattern, so the same effect must then disappear. Every step reported on
//! a fixture is checked against the unique brute-force solution.
//!
//! Fixture notation:
//! * `grid`: 81 characters, digits for placed values (`.` or `0` for empty);
//! * `ops`: space-separated operations applied after `grid`, in order:
//!   `r1c2=5` places a value (not a given), `r1c2-37` removes candidates;
//! * `breaker`: `r1c2+3` adds a candidate back.
//!
//! New fixtures come from the miner in
//! `crates/sudoku-generator/tests/fixture_miner.rs`.

use Technique::*;
use sudoku_core::{Grid, brute_force, cell_at};
use sudoku_solver::{Solver, SolverConfig, Step, Technique};

struct Fixture {
    technique: Technique,
    grid: &'static str,
    ops: &'static str,
    effect: &'static str,
    breaker: Option<&'static str>,
}

const fn fixture(
    technique: Technique,
    grid: &'static str,
    ops: &'static str,
    effect: &'static str,
    breaker: Option<&'static str>,
) -> Fixture {
    Fixture {
        technique,
        grid,
        ops,
        effect,
        breaker,
    }
}

// ----------------------------------------------------------------- fixtures

const SINGLES: &[Fixture] = &[
    // some
    fixture(
        FullHouse,
        "2578.9361...........9.51..4..5..2.3.4....6....9.1..2.......89..36.....5.......623",
        "",
        "r1c5=4",
        None,
    ),
    // some
    fixture(
        FullHouse,
        ".891.....7.2.8....5.3.76.8...7..1....58.3......1..27...7....9.29.43....5..6.294..",
        "",
        "r7c3=5",
        None,
    ),
    // some
    fixture(
        FullHouse,
        "935....4.842.7.5.9.719......5......63..4.1.7..6...3.....9.82........7.....6...1..",
        "",
        "r3c1=6",
        None,
    ),
    // any unit
    fixture(
        NakedSingle,
        ".2.....3....3.8...1.39..4....9..217..65.8129..1..935......34.....1..97..8..16.3.9",
        "r8c5-2",
        "r8c5=5",
        Some("r8c5+2"),
    ),
    // some
    fixture(
        HiddenSingle,
        "...9514.2.2...6.....52...9..5..1.783.3..7.....1....95.56.3....83..1..64.8........",
        "r1c3-8 r2c3-8",
        "r1c2=8",
        Some("r1c3+8"),
    ),
    // some
    fixture(
        HiddenSingle,
        "3....24...293..6..418.....22..6..5.4.......26.4.2.9781..2.9.8.51.45..26.....2.14.",
        "r1c5-6",
        "r3c5=6",
        Some("r1c5+6"),
    ),
    // some
    fixture(
        HiddenSingle,
        ".716.5.48.4..2.....85..4....9.48....82.15.439.149.2.8.1.2....947.9.4..214582..367",
        "r2c6-378 r2c7-5 r4c7-5 r6c7-5",
        "r2c4=8",
        Some("r2c6+8"),
    ),
];

const INTERSECTIONS: &[Fixture] = &[
    // some
    fixture(
        LockedCandidatesPointing,
        ".8.9514.2.2...6.....52...9..5..1.783.3..7.....1....95.56.3....83..1..64.8........",
        "r2c3-1 r5c1-2 r5c3-2 r5c6-2 r7c6-9 r8c6-9 r9c6-9",
        "r46c3<>2",
        Some("r5c3+2"),
    ),
    // some
    fixture(
        LockedCandidatesClaiming,
        "3...9...7...6..43.4..1...521..3...2.67...9.1323.5....4.6..4....9428..3.571.....4.",
        "r1c2-8 r1c3-58 r1c6-8 r2c3-589 r3c3-89 r4c2-9 r7c6-1",
        "r2c9,r3c7<>8",
        Some("r1c2+8"),
    ),
    // some
    fixture(
        LockedCandidatesClaiming,
        "3...9...7...6..43.4......521..3...2.67...9.1323.5....4.6..4....9428..3.571.....4.",
        "r7c4-1 r7c6-1",
        "r1c6,r2c5,r2c6,r3c5,r3c6<>1",
        Some("r7c4+1"),
    ),
];

const SUBSETS: &[Fixture] = &[
    // some
    fixture(
        LockedPair,
        "..6.....797..2....42...7....6...14....3...6.8.4.269...6....8.....71..85.......31.",
        "r4c4-57 r4c5-57 r5c1-57 r5c2-5 r5c8-7",
        "r4c89<>3, r4c13<>8",
        Some("r4c4+5"),
    ),
    // some
    fixture(
        LockedPair,
        "3....24...293..6..418.6...22..6..5.4.......26.4.2.9781..2.9.8.51.45..26.....2.14.",
        "r1c9-9",
        "r1c8,r2c8,r3c8,r8c9,r9c9<>7",
        Some("r1c9+9"),
    ),
    // some
    fixture(
        LockedTriple,
        ".1..742.54.6..219.5..8.13.4.5.41..2......7643.4...85198.5...........5....64..9.5.",
        "r1c4-3 r2c2-3 r4c1-7 r4c3-78 r5c1-9 r5c2-9 r5c3-9 r7c8-6 r8c8-6",
        "r5c4,r5c5,r6c1,r6c3<>2",
        Some("r4c3+8"),
    ),
    // some
    fixture(
        LockedTriple,
        "....35.47.4.7...537534..2..3...174.22...43.7..74269.3.61.3.2.8443....72.5..9.4316",
        "r1c2-9 r1c3-9 r1c4-8 r2c3-9 r4c3-9 r5c3-9 r5c7-5 r5c9-5 r8c4-58",
        "r2c5,r3c5,r8c6<>8",
        Some("r8c4+5"),
    ),
    // some
    fixture(
        NakedPair,
        ".1.8.9....7.3125.9...6.78.1962481735.817.5.9..5.29.18...6..8.5..3...4..8....7.9..",
        "r8c5-5",
        "r8c18<>2, r8c8<>6",
        Some("r8c5+5"),
    ),
    // some
    fixture(
        NakedPair,
        ".1..742.54.6..219.5..8.13.4.5.41..2......7643.4....5198.5...........5....64..9.5.",
        "r1c4-3 r2c2-3 r4c1-7 r4c3-78 r4c6-8",
        "r6c6<>3, r6c6<>6",
        Some("r4c6+8"),
    ),
    // some
    fixture(
        NakedPair,
        ".25.16..7.6..5...3...47.5.6.865..73.1..98.65..546..8...9..483656.82.5...5...6...8",
        "r4c6-2 r4c9-29 r5c6-2 r6c6-2 r6c8-2 r8c9-4 r9c3-2 r9c6-17 r9c7-9",
        "r9c4<>3",
        Some("r9c6+1"),
    ),
    // some
    fixture(
        NakedTriple,
        "...9514.2.2...6.....52...9..5..1.783.3..7.....1....95.56.3....83..1..64.8........",
        "r1c3-8 r2c3-8",
        "r1c2<>7",
        Some("r1c3+8"),
    ),
    // some
    fixture(
        NakedTriple,
        "..6.....797..2....42...7....6...14....3...6.8.4.269...6....8.....71..85.......31.",
        "r4c1-8 r4c3-8 r4c4-57 r4c5-57 r4c8-3 r4c9-3 r5c1-57 r5c2-5 r5c8-7",
        "r7c3<>1, r479c3<>5, r9c3<>8",
        Some("r4c3+8"),
    ),
    // some
    fixture(
        NakedTriple,
        "1974625386..8...9.....9.2..97.........16.94.3...5...293..758912719..4685.5.916347",
        "r2c5-7 r4c3-6 r6c6-7",
        "r45c5<>2, r46c5<>3",
        Some("r6c6+7"),
    ),
    // some
    fixture(
        NakedQuadruple,
        ".1..74..5..6..219....8.13...5.41..2......7643.4....5198.5...........5....64..9.5.",
        "r1c4-3 r2c1-35 r2c2-3 r3c5-5",
        "r3c19<>2, r3c9<>6, r3c19<>7, r3c1<>9",
        Some("r3c5+5"),
    ),
    // some
    fixture(
        NakedQuadruple,
        "3....24...293..6..418.6...22..6..5.4.......26.4.2.9781..2.9.8.51.45..26.....2.14.",
        "r1c8-7 r1c9-9 r2c8-7 r3c8-7 r8c9-7 r9c9-7",
        "r7c8<>3",
        Some("r1c8+7"),
    ),
    // some
    fixture(
        NakedQuadruple,
        "....3..47.4.7....37534..2..3...174.22...43.7..74269.3.61.3...8443....72.5..9.4316",
        "r1c4-58 r8c4-58",
        "r8c6<>5, r8c6<>8",
        Some("r8c4+5"),
    ),
    // some
    fixture(
        HiddenPair,
        ".25.16..7.6..5...3...47.5.6.865..73.1...8.65..546..8...9..483656.82.5...5...6...8",
        "r4c6-2 r5c6-2 r6c6-2",
        "r4c9<>2, r4c69<>9",
        Some("r4c6+2"),
    ),
    // some
    fixture(
        HiddenPair,
        ".716.5.48.4.82.....85..4....9.48....82.15.439.149.2.8.1.2....947.9.4..214582..367",
        "r2c6-37 r2c7-5 r3c7-7 r3c8-7 r4c7-5 r6c7-5",
        "r24c8<>1",
        Some("r3c8+7"),
    ),
    // some
    fixture(
        HiddenPair,
        ".25.16..7.6..5...3...47.5.6.865..73.1...8.65..546..8...9..483656.82.5...5...6...8",
        "r4c6-29 r4c9-29 r5c4-3 r5c6-2 r6c6-2 r6c8-2 r8c9-4 r9c3-2 r9c6-17 r9c7-9",
        "r9c4<>3, r9c4<>9",
        Some("r9c6+1"),
    ),
    // some
    fixture(
        HiddenTriple,
        "3....24..7293..6.8418.6...22..6..5.4.......2654.2.97816.2.9.8751.45..26.....2.14.",
        "r1c9-9",
        "r1c58<>5, r1c45<>7",
        Some("r1c9+9"),
    ),
    // some
    fixture(
        HiddenTriple,
        ".2.....3....3.8...1.39..4....9..217..65.8129..1..935......34.....1..97..8..16.3.9",
        "r8c5-2",
        "r12c5<>4, r123c5<>5",
        Some("r8c5+2"),
    ),
    // some
    fixture(
        HiddenTriple,
        ".2.....3....3.8...1.39..4....9..217..65.8129..1..935......34.....1..97..8..16.3.9",
        "r8c5-2",
        "r7c4,r8c4,r9c6<>5",
        Some("r8c5+2"),
    ),
    // some
    fixture(
        HiddenQuadruple,
        "..6.....797..2....42...7....6...14....3...6.8.4.269...6....8.....71..85.......31.",
        "r4c4-57 r4c5-57 r5c1-57 r5c2-5 r5c8-7",
        "r4c89<>3, r4c13<>8",
        Some("r4c4+5"),
    ),
    // some
    fixture(
        HiddenQuadruple,
        ".2.....3....3.8...1.39..4....9..217..65.8129..1..935......34.....1..97..8..16.3.9",
        "r8c5-2",
        "r1234c5<>5",
        Some("r8c5+2"),
    ),
    // some
    fixture(
        HiddenQuadruple,
        "3....24...293..6..418.6...22..6..5.4.......26.4.2.9781..2.9.8.51.45..26.....2.14.",
        "r1c9-9",
        "r123c8<>7",
        Some("r1c9+9"),
    ),
];

/// Techniques that have no fixture yet (tracked in
/// `docs/tasks/2026-12-14-test-coverage.md`). Shrinks to empty.
const PENDING: &[Technique] = &[
    XWing,
    Swordfish,
    Jellyfish,
    FinnedXWing,
    FinnedSwordfish,
    FinnedJellyfish,
    SashimiXWing,
    SashimiSwordfish,
    SashimiJellyfish,
    RemotePair,
    BugPlusOne,
    Skyscraper,
    TwoStringKite,
    TurbotFish,
    EmptyRectangle,
    WWing,
    XyWing,
    XyzWing,
    UniqueRectangle1,
    UniqueRectangle2,
    UniqueRectangle3,
    UniqueRectangle4,
    UniqueRectangle5,
    UniqueRectangle6,
    HiddenRectangle,
    AvoidableRectangle1,
    AvoidableRectangle2,
    SueDeCoq,
    SimpleColors,
    MultiColors,
    XChain,
    XyChain,
    NiceLoop,
    AlsXz,
    AlsXyWing,
    AlsXyChain,
    ForcingChain,
    BruteForce,
];

const ALL_FIXTURES: &[&[Fixture]] = &[SINGLES, INTERSECTIONS, SUBSETS];

// ------------------------------------------------------------------ harness

/// `r1c2` → cell index.
fn parse_cell(text: &str) -> u8 {
    let b = text.as_bytes();
    assert!(b.len() == 4 && b[0] == b'r' && b[2] == b'c', "bad cell {text}");
    cell_at(b[1] - b'1', b[3] - b'1')
}

fn apply_op(grid: &mut Grid, op: &str) {
    let (cell, rest) = op.split_at(4);
    let cell = parse_cell(cell);
    let (kind, digits) = rest.split_at(1);
    for d in digits.bytes().map(|b| b - b'0') {
        match kind {
            "=" => grid.set_value(cell, d),
            "-" => assert!(grid.remove_candidate(cell, d), "{op}: candidate not present"),
            "+" => assert!(grid.add_candidate(cell, d), "{op}: candidate not allowed"),
            _ => panic!("bad operation {op}"),
        }
    }
}

fn build(grid: &str, ops: &str) -> Grid {
    let mut g = Grid::parse(grid).unwrap_or_else(|e| panic!("bad grid {grid}: {e:?}"));
    for op in ops.split_whitespace() {
        apply_op(&mut g, op);
    }
    g
}

/// Every step one technique reports, as the solver's step lists do.
fn steps(technique: Technique, grid: &Grid) -> Vec<Step> {
    let solver = Solver::new(SolverConfig {
        techniques: vec![technique],
    });
    if technique == BruteForce {
        solver.next_step(grid).into_iter().collect()
    } else {
        solver.all_steps(grid)
    }
}

/// The unique solution, checking that the fixture's candidates allow it.
fn solution(grid: &Grid) -> [u8; 81] {
    let solutions = brute_force::count_solutions(grid.values());
    assert!(solutions.is_unique(), "fixture is not uniquely solvable");
    let solution = *solutions.solution().unwrap();
    for cell in 0..81u8 {
        if grid.value(cell) == 0 {
            assert!(
                grid.has_candidate(cell, solution[cell as usize]),
                "fixture removed the solution from {}",
                sudoku_core::cell_name(cell)
            );
        }
    }
    solution
}

/// Problems with one step, if any.
fn unsound(step: &Step, technique: Technique, solution: &[u8; 81], grid: &Grid) -> Option<String> {
    if step.technique != technique {
        return Some(format!("reported as {:?}: {step}", step.technique));
    }
    for p in &step.placements {
        if solution[p.cell as usize] != p.digit {
            return Some(format!("wrong placement: {step}"));
        }
    }
    for e in &step.eliminations {
        if solution[e.cell as usize] == e.digit {
            return Some(format!("eliminates the solution: {step}"));
        }
        if !grid.has_candidate(e.cell, e.digit) {
            return Some(format!("eliminates a missing candidate: {step}"));
        }
    }
    None
}

/// Checks one fixture; returns a description of every failure.
fn check(f: &Fixture) -> Vec<String> {
    let mut errors = Vec::new();
    let grid = build(f.grid, f.ops);
    let solution = solution(&grid);
    let found = steps(f.technique, &grid);
    errors.extend(found.iter().filter_map(|s| unsound(s, f.technique, &solution, &grid)));
    if !found.iter().any(|s| s.effect() == f.effect) {
        let effects: Vec<String> = found.iter().map(Step::effect).collect();
        errors.push(format!("missing `{}`; found {effects:?}", f.effect));
    }
    if let Some(breaker) = f.breaker {
        let mut broken = grid.clone();
        apply_op(&mut broken, breaker);
        let found = steps(f.technique, &broken);
        errors.extend(found.iter().filter_map(|s| unsound(s, f.technique, &solution, &broken)));
        if found.iter().any(|s| s.effect() == f.effect) {
            errors.push(format!("still reports `{}` after {breaker}", f.effect));
        }
    }
    errors
        .into_iter()
        .map(|e| format!("{:?} on {} {}: {e}", f.technique, f.grid, f.ops))
        .collect()
}

fn check_all(fixtures: &[Fixture]) {
    let errors: Vec<String> = fixtures.iter().flat_map(check).collect();
    assert!(errors.is_empty(), "{} failure(s):\n{}", errors.len(), errors.join("\n"));
}

// -------------------------------------------------------------------- tests

#[test]
fn singles() {
    check_all(SINGLES);
}

#[test]
fn intersections() {
    check_all(INTERSECTIONS);
}

#[test]
fn subsets() {
    check_all(SUBSETS);
}

/// A unit with two empty cells is not a full house: emptying a second cell
/// of the fixture's row hides the step.
#[test]
fn full_house_needs_a_single_gap() {
    let row = "2578.9361...........9.51..4..5..2.3.4....6....9.1..2.......89..36.....5.......623";
    assert!(steps(FullHouse, &build(row, "")).iter().any(|s| s.effect() == "r1c5=4"));
    let two_gaps = format!(".{}", &row[1..]);
    let found = steps(FullHouse, &build(&two_gaps, ""));
    assert!(
        found.iter().all(|s| s.effect() != "r1c5=4" && s.effect() != "r1c1=2"),
        "{found:?}"
    );
}

#[test]
fn every_technique_has_a_fixture_or_is_pending() {
    for &t in Technique::ALL {
        let covered = ALL_FIXTURES.iter().flat_map(|f| f.iter()).any(|f| f.technique == t);
        let pending = PENDING.contains(&t);
        assert!(covered != pending, "{t:?}: covered={covered}, pending={pending}");
    }
}

#[test]
fn notation() {
    assert_eq!(parse_cell("r1c1"), 0);
    assert_eq!(parse_cell("r9c9"), 80);
    let g = build(
        "53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79",
        "r1c3=4 r1c4-6",
    );
    assert_eq!(g.value(2), 4);
    assert!(!g.is_given(2));
    assert!(!g.has_candidate(3, 6));
    assert!(g.has_candidate(3, 2));
}
