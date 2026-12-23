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
use std::collections::BTreeSet;
use sudoku_core::{Candidate, CellSet, Grid, Unit, UnitKind, box_of, brute_force, cell_at, col_of, row_of, sees};
use sudoku_solver::{Node, Role, Solver, SolverConfig, Step, Technique};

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

const FISH: &[Fixture] = &[
    // row
    fixture(
        XWing,
        "3...9...7...6..43.4......521..3...2.67...9.1323.5....4.6..4....9428..3.571.....4.",
        "r7c4-1 r7c6-1",
        "r1c6,r2c5,r2c6,r3c5,r3c6<>1",
        Some("r7c6+1"),
    ),
    // col
    fixture(
        XWing,
        ".8.9514.2.2...6.....52...9..5..1.783.3..7.....1....95.56.3....83..1..64.8........",
        "r7c6-9 r8c6-9 r9c6-9",
        "r8c3,r8c5,r9c3,r9c5<>9",
        Some("r8c6+9"),
    ),
    // row
    fixture(
        Swordfish,
        ".8.9514.2.2...6.....52...9..5..1.783.3..7.....1....95.56.3....83..1..64.8........",
        "r7c6-9 r8c6-9 r9c6-9",
        "r789c3<>9",
        Some("r7c6+9"),
    ),
    // col
    fixture(
        Swordfish,
        "..6.....797..2....42...7....6...14....3...6.8.4.269...6....8.....71..85.......31.",
        "r4c4-57 r4c5-57 r5c1-57 r5c2-5 r5c8-7",
        "r7c45<>7",
        Some("r4c4+7"),
    ),
    // row
    fixture(
        Jellyfish,
        ".8.9514.2.2...6.....52...9..5..1.783.3..7.....1....95.56.3....83..1..64.8........",
        "r7c6-9 r8c6-9 r9c6-9",
        "r8c3,r8c5,r9c3,r9c5<>9",
        Some("r8c6+9"),
    ),
    // col
    fixture(
        Jellyfish,
        "3...9...7...6..43.4......521..3...2.67...9.1323.5....4.6..4....9428..3.571.....4.",
        "r7c4-1 r7c6-1",
        "r1c6,r2c5,r2c6,r3c5,r3c6<>1",
        Some("r7c6+1"),
    ),
    // row
    fixture(
        FinnedXWing,
        "....3..47.4.7....37534..2..3...174.22...43.7..74269.3.61.3...8443....72.5..9.4316",
        "r1c4-58 r8c4-58",
        "r8c6<>5",
        Some("r1c4+5"),
    ),
    // col
    fixture(
        FinnedXWing,
        "2....3.7..7.1523..3...9.25.5.7...1.2........39.6...5.77....961.6..871925......73.",
        "r7c2-34 r7c3-34 r9c1-4 r9c2-4 r9c3-4",
        "r5c7<>4",
        Some("r9c1+4"),
    ),
    // row
    fixture(
        FinnedSwordfish,
        "...9..83.8..1.3..2..3..817...1..7.5.....597.1754.61.....6714..8.....23.7..7......",
        "r3c4-24 r4c5-24 r4c7-9 r4c9-9",
        "r9c9<>9",
        Some("r4c7+9"),
    ),
    // col
    fixture(
        FinnedSwordfish,
        ".1..74..5..6..219.5..8.13...5.41..2......7643.4....5198.5...........5....64..9.5.",
        "r1c4-3 r2c1-3 r2c2-3",
        "r6c45<>3",
        Some("r2c2+3"),
    ),
    // row
    fixture(
        FinnedJellyfish,
        ".1..74..5..6..219.5..8.13...5.41..2......7643.4....5198.5...........5....64..9.5.",
        "r1c4-3 r2c1-3 r2c2-3",
        "r6c45<>3",
        Some("r2c2+3"),
    ),
    // col
    fixture(
        FinnedJellyfish,
        ".1..74..5..6..219.5..8.13...5.41..2......7643.4....5198.5...........5....64..9.5.",
        "r1c4-3 r2c1-3 r2c2-3",
        "r7c6<>3",
        Some("r1c4+3"),
    ),
    // row
    fixture(
        SashimiXWing,
        "..15..7.64..1.65.8365.7....9.....46.6.4.1.85....6249......6...5..6.8...4.....76.9",
        "r1c8-2 r2c8-2 r3c4-2 r3c6-2 r3c8-12",
        "r1c2<>2",
        Some("r2c8+2"),
    ),
    // col
    fixture(
        SashimiXWing,
        "2....3.7..7.1523..3...9.25.5.7...1.2........39.6...5.77....961.6..871925......73.",
        "r7c2-34 r7c3-34 r9c1-4 r9c2-4 r9c3-4",
        "r1c23<>4",
        Some("r9c1+4"),
    ),
    // row
    fixture(
        SashimiSwordfish,
        ".1..74..5..6..219.5..8.13...5.41..2......7643.4....5198.5...........5....64..9.5.",
        "r1c4-3 r2c1-3 r2c2-3",
        "r7c6<>3",
        Some("r1c4+3"),
    ),
    // col
    fixture(
        SashimiSwordfish,
        "2....3.7..7.1523..3...9.25.5.7...1.2........39.6...5.77....961.6..871925......73.",
        "r7c2-34 r7c3-34 r9c1-4 r9c2-4 r9c3-4",
        "r1c2<>4",
        Some("r7c3+4"),
    ),
    // row
    fixture(
        SashimiJellyfish,
        "2....3.7..7.1523..3...9.25.5.7...1.2........39.6...5.77....961.643871925......73.",
        "r1c9-48 r2c9-48 r3c9-48",
        "r1c2<>8",
        Some("r2c9+8"),
    ),
    // col
    fixture(
        SashimiJellyfish,
        "2....3.7..7.1523.63...9.2515.7...1.2........39.6...5.77....961.643871925......73.",
        "r1c9-48 r2c8-9",
        "r1c2<>9",
        Some("r2c8+9"),
    ),
];

const FRANKEN_FISH: &[Fixture] = &[
    // HoDoKu's example: 8 r236 c24b3 => r7c2<>8
    fixture(
        FrankenSwordfish,
        "52...617.174.536..6.9271..5..5.2...6.9.76..1...6.3...4..759236135261.9.79613.7.5.",
        "r1c4-8 r1c9-8 r2c8-9 r4c2-8 r4c4-89 r5c6-8 r6c1-8 r6c4-9 r6c6-8 r6c7-8 r6c8-8",
        "r7c2<>8",
        None,
    ),
    // row
    fixture(
        FrankenXWing,
        "...3.8.6...32.6.9865894..3.5....23878....9.2......4159.754.3.1..8.....4.4...2..7.",
        "r1c7-2 r1c9-2 r4c2-16 r4c3-16 r5c2-46 r5c3-46 r5c4-16 r5c5-156 r6c4-6 r6c5-6 r8c5-5",
        "r89c4<>5",
        Some("r8c5+5"),
    ),
    // row, cannibalistic
    fixture(
        FrankenXWing,
        "749631528653842719128975.4.415329867362718954987456.3.2.4.8..9.59126.48.8.6.94..2",
        "r7c7-3 r7c9-3 r9c7-3",
        "r3c9<>3",
        Some("r7c7+3"),
    ),
    // col
    fixture(
        FrankenXWing,
        "1974625386..83..9....19.2..97.2.......16.94.3...5...293..758912719324685.5.916347",
        "r3c8-7 r4c3-6 r6c6-7",
        "r2c6,r5c5<>7",
        Some("r3c8+7"),
    ),
    // col, cannibalistic
    fixture(
        FrankenXWing,
        "...1..67..........3..856.9..3..21.....6..875...7.....9...37...6...5..38.2........",
        "",
        "r1c2,r2c2,r2c3,r2c6,r2c7,r2c8,r2c9,r3c2<>2",
        None,
    ),
    // row
    fixture(
        FrankenSwordfish,
        "1974625386..83..9....19.2..97.2.......16.94.3...5...293..758912719324685.5.916347",
        "r3c8-7 r4c3-6 r6c6-7",
        "r5c5<>7",
        Some("r3c8+7"),
    ),
    // row, cannibalistic
    fixture(
        FrankenSwordfish,
        "...3.8.6...32.6.9865894..3.5....23878..5.9.2......4159.754.3.1..8.....4.4...2..7.",
        "r1c2-14 r1c3-2 r1c7-2 r1c9-2 r4c2-16 r4c3-16 r5c2-46 r5c3-46 r5c5-16 r6c2-2 r6c4-6 r6c5-6 r7c7-2 r8c5-5 r9c4-1",
        "r1c1<>2",
        Some("r1c3+2"),
    ),
    // col
    fixture(
        FrankenSwordfish,
        ".17.5..62.56.2.18.8241.659.2.5.1..496.94.2815148.9572.4835692717912.3.5.5627.193.",
        "r1c4-3 r2c4-3 r2c9-3 r5c5-3",
        "r6c4<>3",
        Some("r2c9+3"),
    ),
    // col, cannibalistic
    fixture(
        FrankenSwordfish,
        "9273.846.143256.9865894..3.594..2387831579624762..41592754.3.1638.....4.41..2..73",
        "r8c7-9 r9c7-5",
        "r8c69<>5",
        Some("r9c7+5"),
    ),
    // row
    fixture(
        FinnedFrankenXWing,
        "1974625386..83..9....19.2..97.2.......16.94.3...5...293..758912719324685.5.916347",
        "r3c8-7 r4c3-6 r6c6-7",
        "r6c7<>7",
        Some("r3c8+7"),
    ),
    // row, cannibalistic
    fixture(
        FinnedFrankenXWing,
        "1974625386..83..9....19.2..97.2.......16.94.3...5...293..758912719324685.5.916347",
        "r3c8-7 r4c3-6 r6c6-7",
        "r2c6<>7",
        Some("r3c8+7"),
    ),
    // row, endo fins
    fixture(
        FinnedFrankenXWing,
        "..12.95....915.2.45.2.481.9.149.78...5381.947.9.4356121..5..39.92....4...3569.72.",
        "r1c1-67 r1c9-6 r2c1-6 r2c2-6 r7c2-6 r8c3-8",
        "r8c8<>6",
        Some("r1c9+6"),
    ),
    // col
    fixture(
        FinnedFrankenXWing,
        "..12.95....915.2.45.2.481.9.149.78...5381.947.9.4356121..5..39.92....4...3569.72.",
        "r1c1-367 r1c9-6 r2c1-6 r2c2-6 r2c8-3 r7c2-6 r8c3-8 r8c8-6",
        "r2c6<>3",
        Some("r1c1+3"),
    ),
    // col, cannibalistic
    fixture(
        FinnedFrankenXWing,
        ".345..1262.9.1.574..542.938.23...485..1..2397..7...6123427..861..6....59..8.61.43",
        "r9c4-9",
        "r4c5<>9",
        Some("r9c4+9"),
    ),
    // col, endo fins
    fixture(
        FinnedFrankenXWing,
        "7..6......5.....1912.9.........2....36.7.895.98.........4.8......126..8......4..2",
        "",
        "r4c4789<>4",
        None,
    ),
    // row
    fixture(
        FinnedFrankenSwordfish,
        "1974625386..83..9....19.2..97.2.......16.94.3...5...293..758912719324685.5.916347",
        "r3c8-7 r4c3-6 r6c6-7",
        "r6c7<>7",
        Some("r3c8+7"),
    ),
    // row, cannibalistic
    fixture(
        FinnedFrankenSwordfish,
        "1974625386..83..9....19.2..97.2.......16.94.3...5...293..758912719324685.5.916347",
        "r3c8-7 r4c3-6 r6c6-7",
        "r2c6<>7",
        Some("r3c8+7"),
    ),
    // row, endo fins
    fixture(
        FinnedFrankenSwordfish,
        "..12.95....915.2.45.2.481.9.149.78...5381.947.9.4356121..5..39.92....4...3569.72.",
        "r1c1-67 r1c9-6 r2c1-6 r2c2-6 r7c2-6 r8c3-8",
        "r8c8<>6",
        Some("r1c9+6"),
    ),
    // row, endo fins, cannibalistic
    fixture(
        FinnedFrankenSwordfish,
        "..8..91....3.....7.923..8...2.4....1.....3.2.8.........4.9....2....14...1...5.78.",
        "",
        "r1c9<>4",
        None,
    ),
    // col
    fixture(
        FinnedFrankenSwordfish,
        "7.8.29143.1384.2974923718..32.48.9.197..63.288...9.....47938.1228.714..9139.5.784",
        "r5c3-5 r6c3-56 r6c4-5 r6c6-5 r6c7-56 r6c8-56",
        "r8c8<>5",
        Some("r6c3+5"),
    ),
    // col, cannibalistic
    fixture(
        FinnedFrankenSwordfish,
        ".345..1262.9.1.574..542.938.23...485..1..2397..7...6123427..861..6....59..8.61.43",
        "r9c4-9",
        "r46c5<>9",
        Some("r9c4+9"),
    ),
    // col, endo fins
    fixture(
        FinnedFrankenSwordfish,
        ".17.5..62.56.2.18.8241.659.2.5.1..496.94.2815148.9572.4835692717912.3.5.5627.193.",
        "r1c4-3 r2c4-3 r2c9-3 r5c5-3",
        "r6c4<>3",
        Some("r2c9+3"),
    ),
    // col, endo fins, cannibalistic
    fixture(
        FinnedFrankenSwordfish,
        ".....951...2.......9..834......5...83.....1....1.6.........5.8.5.9..7..6.6...8.7.",
        "",
        "r5c4<>2",
        None,
    ),
];

const SINGLE_DIGIT_AND_WINGS: &[Fixture] = &[
    // row
    fixture(
        Skyscraper,
        "....8.934.4.3.176838.6..512.9....38..36..8291.2..3.64....82.179.7...582....7..45.",
        "r1c1-2 r1c3-2 r9c1-169 r9c3-139",
        "r8c4<>9",
        Some("r9c1+9"),
    ),
    // col
    fixture(
        Skyscraper,
        "2....3.7..7.1523..3...9.25.5.7...1.2........39.6...5.77....961.6..871925......73.",
        "r7c2-34 r7c3-34 r9c1-4 r9c2-4 r9c3-4",
        "r1c2,r1c3,r2c8,r2c9<>4",
        Some("r9c1+4"),
    ),
    // row
    fixture(
        TwoStringKite,
        "3...9...7...6..43.4..1...521..3...2.67...9.1323.5....4.6..4....9428..3.571.....4.",
        "r1c2-8 r1c3-58 r1c6-8 r2c3-589 r3c3-89 r4c2-9 r7c6-1",
        "r7c6<>5",
        Some("r1c3+5"),
    ),
    // row
    fixture(
        TurbotFish,
        "3...9...7...6..43.4......521..3...2.67...9.1323.5....4.6..4....9428..3.571.....4.",
        "r1c3-58 r1c6-1 r2c3-589 r2c5-1 r2c6-1 r3c3-89 r3c5-1 r3c6-1 r7c4-1 r7c6-1",
        "r4c2<>9",
        Some("r2c3+9"),
    ),
    // col
    fixture(
        TurbotFish,
        "2....3.7..7.1523..3...9.25.5.7...1.2........39.6...5.77....961.643871925......73.",
        "r1c9-48 r2c9-48 r3c9-48",
        "r5c7<>4",
        Some("r1c9+4"),
    ),
    // box
    fixture(
        TurbotFish,
        ".1.8.93...7.3125.9...6.78.1962481735.817.5.9..5.29.18...6..8.5..3...4..8....7.9..",
        "r1c1-45 r1c8-4 r1c9-4 r2c1-4 r3c1-4 r3c3-45 r5c9-6 r6c3-4 r7c1-4 r7c2-4 r8c1-2 r8c3-5 r8c5-5 r8c8-26 r9c1-4 r9c8-46 r9c9-4",
        "r1c9<>6",
        Some("r5c9+6"),
    ),
    // box
    fixture(
        EmptyRectangle,
        "2....3.7..7.1523..3...9.25.5.7...1.2........39.6...5.77....961.643871925......73.",
        "r1c9-48 r2c9-48 r3c9-48",
        "r5c7<>4",
        Some("r1c9+4"),
    ),
    // any unit
    fixture(
        WWing,
        ".8.29...19..4152..1.287.....1.6.8..9...13.....2...716...13..64...67...13..8.617.2",
        "r4c1-3 r4c3-3 r5c2-9 r8c1-4 r8c2-4",
        "r8c5,r9c1,r9c2<>5",
        Some("r8c2+4"),
    ),
    // any unit
    fixture(
        XyWing,
        "..6.....797..2....42...7....6...14....3...6.8.4.269...6....8.....71..85.......31.",
        "r4c4-57 r4c5-57 r5c1-57 r5c2-5 r5c8-7",
        "r6c13<>1",
        Some("r5c1+5"),
    ),
    // any unit
    fixture(
        XyzWing,
        ".......8..8.4....2..2..89175.1....9883...9...9.768........6.8...5.8.43..3.8..2..6",
        "r1c1-46 r1c2-46 r1c3-46 r2c1-6 r2c3-6",
        "r79c2<>4",
        Some("r1c2+4"),
    ),
];

const UNIQUENESS_AND_MISC: &[Fixture] = &[
    // any unit
    fixture(
        BugPlusOne,
        "21.3.96.8..6..2139.93.617.26321958749752483611..637925.61..429335..2641742..13586",
        "r2c1-8 r2c4-7 r2c5-5 r3c4-5 r7c4-8 r7c5-7",
        "r2c4=8",
        Some("r2c1+8"),
    ),
    // any unit
    fixture(
        UniqueRectangle1,
        ".1.8.9....7.3125.9...6.78.1962481735.817.5.9..5.29.18...6..8.5..3...4..8....7.9..",
        "r1c1-3 r1c3-3 r8c5-5",
        "r3c3<>4, r3c3<>5",
        Some("r1c3+3"),
    ),
    // any unit
    fixture(
        UniqueRectangle2,
        "..5..932...9352.86.236...5...4563297952.7....376..15482.7.....55.8...419.91.35.72",
        "r1c1-4 r1c2-4 r1c4-48 r3c1-4 r7c2-3 r7c4-48 r7c5-9",
        "r3c6,r7c5<>8",
        Some("r1c4+8"),
    ),
    // row
    fixture(
        UniqueRectangle3,
        "..15.27.64..1.65.8365.7....9.....46.6.4.1.85....6249......6...5..6.8...4.....76.9",
        "r2c8-2 r3c8-12",
        "r1c2<>8",
        Some("r2c8+2"),
    ),
    // col
    fixture(
        UniqueRectangle3,
        "..29..83.8.51.3..2..3..817...1.37.5...8.597.1754.61.....6714..8..9.823.7..739....",
        "r3c4-24 r4c7-9 r4c9-9 r9c9-5",
        "r2c7<>9",
        Some("r4c9+9"),
    ),
    // box
    fixture(
        UniqueRectangle3,
        ".......8..8.4....2..2..89175.1....9883...9...9.768........6.8...5.8.43..3.8..2..6",
        "r1c1-46 r1c2-46 r1c3-46 r2c1-6 r2c3-6",
        "r1c4,r1c5,r2c5<>3, r1c4,r1c5,r2c5<>5",
        Some("r1c1+4"),
    ),
    // row
    fixture(
        UniqueRectangle4,
        "..15.27.64..1.65.8365.7....9.....46.6.4.1.85....6249......6...5..6.8...4.....76.9",
        "r2c8-2 r3c8-12",
        "r1c58<>9",
        Some("r2c8+2"),
    ),
    // col
    fixture(
        UniqueRectangle4,
        ".3265...78674.35.2.59..2...7831642596.1..58745.4.....39465.7.2.3.524...62.8..6..5",
        "r6c4-9",
        "r36c5<>8",
        Some("r6c4+9"),
    ),
    // box
    fixture(
        UniqueRectangle4,
        "....9..4..8.....2..97.1...6..9..8..38.3.6......63.4...932.4.871....8...2..8732...",
        "r8c4-56 r8c6-56",
        "r5c46<>1",
        Some("r8c4+5"),
    ),
    // any unit
    fixture(
        UniqueRectangle5,
        "35.267...674..12351.2354.67.61..9..38...13..6.3.6251.8913..6.52..6...3..54..326.9",
        "r4c5-8 r8c4-8",
        "r9c4<>8",
        Some("r4c5+8"),
    ),
    // row
    fixture(
        UniqueRectangle6,
        "....82...7.2..9538986357241.2.87.9...7429.....91.3...2..97.368...79.8...1.85.....",
        "r1c4-6 r2c5-1 r8c1-6",
        "r1c2,r2c4<>1",
        Some("r1c4+6"),
    ),
    // col
    fixture(
        UniqueRectangle6,
        "42...7..3368..51...79..8..6.935..6.2.12.7...5...2..31.2...9..34.3.75..6........5.",
        "r9c5-2",
        "r2c8,r3c5<>2",
        Some("r9c5+2"),
    ),
    // row
    fixture(
        HiddenRectangle,
        ".......8..8.4....2..2..89175.1....9883...9...9.768........6.8...5.8.43..3.8..2..6",
        "r1c1-46 r1c2-46 r1c3-46 r2c1-6 r2c3-6",
        "r1c6<>5",
        Some("r1c1+6"),
    ),
    // any unit
    fixture(
        AvoidableRectangle1,
        "1..68............78.3......6..3....8......4...7..46.5..9.83...6...4...323...17..5",
        "r1c2=2 r1c3=7 r1c7=5 r1c8=9 r2c4=5 r2c5=2 r3c2=5 r5c2=3 r5c6=8 r5c8=6 r6c3=8 r8c5=6 r2c6-9 r2c8-4 r3c4-1 r3c8-4 r4c3-25 r4c5-7 r4c6-15 r4c8-1 r9c3-4",
        "r3c7<>2",
        None,
    ),
    // any unit
    fixture(
        AvoidableRectangle2,
        "...9.1.3.53.7......9..4..1.....1..5.452.8......86......2......16...7248..4....6.5",
        "r1c2=8 r1c3=4 r1c5=5 r1c9=6 r2c3=1 r2c6=6 r3c3=6 r3c4=8 r3c6=3 r3c7=5 r4c2=6 r4c4=2 r4c6=4 r5c4=3 r5c6=7 r5c7=1 r5c8=6 r5c9=9 r6c1=1 r6c2=7 r6c5=9 r6c6=5 r7c3=5 r7c4=4 r7c6=8 r7c8=7 r8c2=1 r8c4=5 r9c3=7 r9c4=1 r9c6=9 r9c8=2 r4c7-3 r4c9-3",
        "r4c1,r8c3<>3",
        None,
    ),
    // row
    fixture(
        SueDeCoq,
        ".......8..8.4....2..2..89175.1....9883...9...9.768........6.8...5.8.43..3.8..2..6",
        "r1c1-46 r1c2-46 r1c3-46 r2c1-6 r2c3-6",
        "r2c56<>3, r2c56<>5, r2c6<>6, r1c3<>9",
        Some("r1c1+4"),
    ),
    // col
    fixture(
        SueDeCoq,
        "..6.....797..2....42...7....6...14....3...6.8.4.269...6....8.....71..85.......31.",
        "r4c4-57 r4c5-57 r5c1-57 r5c2-5 r5c8-7",
        "r1c2<>1, r79c3<>2, r79c3<>5, r9c3<>8",
        Some("r5c2+5"),
    ),
];

const COLORING_CHAINS_ALS_FORCING: &[Fixture] = &[
    // any unit
    fixture(
        SimpleColors,
        "...9..83.8..1.3..2..3..817...1..7.5.....597.1754.61.....6714..8.....23.7..7......",
        "r1c1-5 r3c1-5 r3c4-24 r4c5-24 r4c7-9 r4c9-9 r8c3-5 r9c1-3 r9c2-3",
        "r9c9<>5",
        Some("r3c1+5"),
    ),
    // any unit
    fixture(
        MultiColors,
        ".8.9514.2.2...6.....52...9..5..1.783.3..7.....1....95.56.3....83..1..64.8........",
        "r7c6-9 r8c6-9 r9c6-9",
        "r7c3<>9",
        Some("r7c6+9"),
    ),
    // any unit
    fixture(
        RemotePair,
        "2....3.7..7.1523.63...9.2515.7...1.2........39.6...5.77....961.643871925......73.",
        "r1c9-48 r2c8-9",
        "r1c3<>4, r1c23<>8",
        Some("r2c8+9"),
    ),
    // any unit
    fixture(
        XChain,
        ".8.9514.2.2...6.....52...9..5..1.783.3..7.....1....95.56.3....83..1..64.8........",
        "r7c6-9 r8c6-9 r9c6-9",
        "r7c3,r9c5<>9",
        Some("r7c6+9"),
    ),
    // any unit
    fixture(
        XyChain,
        "..6.....797..2....42...7....6...14....3...6.8.4.269...6....8.....71..85.......31.",
        "r4c4-57 r4c5-57 r5c1-57 r5c2-5 r5c8-7",
        "r4c89<>3",
        Some("r4c4+5"),
    ),
    // any unit
    fixture(
        NiceLoop,
        "3...9...7...6..43.4......521..3...2.67...9.1323.5....4.6..4....9428..3.571.....4.",
        "r7c4-1 r7c6-1",
        "r1c6,r2c5,r2c6,r3c5,r3c6<>1",
        Some("r7c6+1"),
    ),
    // HoDoKu's example
    fixture(
        GroupedNiceLoop,
        "48..12.391953..28......94...1.4..9.8864.91....79...14..5123.8.4..89........1.8...",
        "r4c8-2 r6c9-23",
        "r5c7,r5c8,r5c9,r6c4,r6c5,r6c6<>5",
        Some("r6c9+3"),
    ),
    // chains
    fixture(
        GroupedNiceLoop,
        "3...9...7...6..43.4..1...521..3...2.67...9.1323.5....4.6.74....9428..3.571.....4.",
        "r1c2-8 r1c3-58 r1c6-8 r2c3-589 r3c3-89 r4c2-9 r7c6-1",
        "r2c9,r3c7<>8",
        Some("r1c2+8"),
    ),
    fixture(
        GroupedNiceLoop,
        ".1..74..5..6..219.5..8.13...5.41..2......7643.4....5198.5...........5....64..9.5.",
        "r1c4-3 r2c1-3 r2c2-3",
        "r7c4,r7c5,r7c6,r9c1<>3",
        Some("r2c2+3"),
    ),
    // loops
    fixture(
        GroupedNiceLoop,
        "68.23795..7.16.38..3....76.8..5.26...63..8.2.2576.381.3..9.6178..8..42.67.6..1...",
        "",
        "r3c1,r3c3,r3c9,r4c9,r5c9,r6c9,r9c9<>4",
        None,
    ),
    fixture(
        GroupedNiceLoop,
        "....3..47.4.7....37534..2..3...174.22...43.7..74269.3.61.3...8443....72.5..9.4316",
        "",
        "r8c46<>5, r8c46<>8, r1245c3<>9",
        None,
    ),
    // row
    fixture(
        AlsXz,
        ".2.....3....3.8...1.39..4....9..217..65.8129..1..935......34.....1..97..8..16.3.9",
        "r8c5-2",
        "r124c5<>5",
        Some("r8c5+2"),
    ),
    // col
    fixture(
        AlsXz,
        "..6.....797..2....42...7....6...14....3...6.8.4.269...6....8.....71..85.......31.",
        "r4c4-57 r4c5-57 r5c1-57 r5c2-5 r5c8-7",
        "r6c3<>1, r7c2,r8c5,r8c6<>3, r1c1<>5, r1c1<>8, r79c2<>9",
        Some("r5c2+5"),
    ),
    // box
    fixture(
        AlsXz,
        "..15..7.64....65.8365.7....9.....46.6.4.1.85....6249......6...5..6.8...4.....76.9",
        "r1c8-2 r2c8-12 r3c4-12 r3c6-12 r3c8-12",
        "r4c5<>3",
        Some("r3c4+1"),
    ),
    // row
    fixture(
        AlsXyWing,
        ".......8..8.4....2..2..89175.1....9883...9...9.768........6.8...5.8.43..3.8..2..6",
        "r1c1-46 r1c2-46 r1c3-46 r2c1-6 r2c3-6",
        "r78c1<>7",
        Some("r1c1+4"),
    ),
    // col
    fixture(
        AlsXyWing,
        "3...9...7...6..43.4......521..3...2.67...9.1323.5....4.6..4....9428..3.571.....4.",
        "r7c4-1 r7c6-1",
        "r23c5<>1",
        Some("r7c4+1"),
    ),
    // box
    fixture(
        AlsXyWing,
        "..15..7.64....65.8365.7....9.....46.6.4.1.85....6249......6...5..6.8...4.....76.9",
        "r1c8-2 r2c8-12 r3c4-12 r3c6-12 r3c8-12",
        "r1c2<>2",
        Some("r3c6+2"),
    ),
    // row
    fixture(
        AlsXyChain,
        "3...9...7...6..43.4......521..3...2.67...9.1323.5....4.6..4....9428..3.571.....4.",
        "r7c4-1 r7c6-1",
        "r1c6,r3c7<>1",
        Some("r7c4+1"),
    ),
    // col
    fixture(
        AlsXyChain,
        ".8.9514.2.2...6.....52...9..5..1.783.3..7.....1....95.56.3....83..1..64.8........",
        "r5c1-2 r5c3-2 r5c6-2 r7c6-9 r8c6-9 r9c6-9",
        "r46c3<>2",
        Some("r5c3+2"),
    ),
    // box
    fixture(
        AlsXyChain,
        ".8.9514.2.2...6.....52...9..5..1.783.3..7.....1....95.56.3....83..1..64.8........",
        "r2c3-1 r5c1-2 r5c3-2 r5c6-2 r7c6-9 r8c6-9 r9c6-9",
        "r9c3<>9",
        Some("r2c3+1"),
    ),
    // no unit, placement
    fixture(
        ForcingChain,
        "..12..5.....15.2.45.2.481.9.149.78...5381.947.9.4356121..5..39..2....4...3569.72.",
        "r1c1-6 r2c1-6 r8c1-68 r8c3-8",
        "r8c1=9",
        Some("r8c1+6"),
    ),
    // no unit, elimination
    fixture(
        ForcingChain,
        "..6.....797..2....42...7....6...14....3...6.8.4.269...6....8.....71..85.......31.",
        "r1c4-3 r1c5-3 r1c6-3 r1c8-3 r4c1-8 r4c3-8 r4c4-57 r4c5-57 r4c8-3 r4c9-3 r5c1-57 r5c2-5 r5c8-7",
        "r2c6<>4",
        Some("r1c6+3"),
    ),
    // row, placement
    fixture(
        ForcingChain,
        ".345..1262.9.1.574..542.938.23...485..1..2397..7...6123427..861..6....59..8....43",
        "r9c4-9 r9c5-59 r9c6-59",
        "r5c4=8",
        Some("r9c4+9"),
    ),
    // row, elimination
    fixture(
        ForcingChain,
        "...3.8.6...32.6.9865894..3.5....23878....9.2......4159.754.3.1..8.....4.4...2..7.",
        "r1c7-2 r1c9-2 r4c2-16 r4c3-16 r5c2-46 r5c3-46 r5c4-16 r5c5-156 r6c4-6 r6c5-6 r8c5-5",
        "r1c5<>7",
        Some("r5c2+4"),
    ),
    // col, placement
    fixture(
        ForcingChain,
        ".3265....867..35.2.59..2...7.3.6425.6.1..58.45.4.....39465.7.2.3.524...62.8..6..5",
        "r3c7-7 r3c8-7 r3c9-7",
        "r7c5=8",
        Some("r3c9+7"),
    ),
    // col, elimination
    fixture(
        ForcingChain,
        ".3265....867..35.2.59..2...7.3.6425.6.1..58.45.4.....39465.7.2.3.524...62.8..6..5",
        "r3c7-7 r3c8-7 r3c9-7",
        "r1c6<>1",
        Some("r3c9+7"),
    ),
    // box, placement
    fixture(
        ForcingChain,
        "..6.....797..2....42...7....6...14....3...6.8.4.269...6....8.....71..85.......31.",
        "r1c4-3 r1c5-3 r1c6-3 r1c8-3 r4c1-8 r4c3-8 r4c4-57 r4c5-57 r4c8-3 r4c9-3 r5c1-57 r5c2-5 r5c8-7",
        "r2c6=3",
        Some("r1c6+3"),
    ),
    // box, elimination
    fixture(
        ForcingChain,
        ".3265....867..35.2.59..2...7.3.6425.6.1..58.45.4.....39465.7.2.3.524...62.8..6..5",
        "r3c7-7 r3c8-7 r3c9-7",
        "r1c7<>1",
        Some("r3c9+7"),
    ),
    // no unit, placement
    fixture(
        ForcingNet,
        ".2.....3....3.8...1.39..4....9..217..65.8129..1..935......34.....1..97..8..16.3.9",
        "r8c5-2",
        "r1c3=8",
        Some("r8c5+2"),
    ),
    // no unit, elimination
    fixture(
        ForcingNet,
        ".2.....3....3.8...1.39..4....9..217..65.8129..1..935......34.....1..97..8..16.3.9",
        "r8c5-2",
        "r1c3<>6",
        Some("r8c5+2"),
    ),
    // row, placement
    fixture(
        ForcingNet,
        ".345..1262.9.1.574..542.938.23...485..1..2397..7...6123427..861..6....59..8.6..43",
        "r9c4-9 r9c6-59",
        "r9c1=5",
        Some("r9c6+5"),
    ),
    // row, elimination
    fixture(
        ForcingNet,
        ".2.....3....3.8...1.39..4....9..217..65.8129..1..935......34.....1..97..8..16.3.9",
        "r8c5-2",
        "r1c3<>7",
        Some("r8c5+2"),
    ),
    // col, placement
    fixture(
        ForcingNet,
        ".3265....867..35.2.59..2...7.3.6425.6.1..58.45.4.....39465.7.2.3.524...62.8..6..5",
        "r3c7-7 r3c8-7 r3c9-7",
        "r1c1=1",
        Some("r3c9+7"),
    ),
    // col, elimination
    fixture(
        ForcingNet,
        ".2.....3....3.8...1.39..4....9..217..65.8129..1..935......34.....1..97..8..16.3.9",
        "r8c5-2",
        "r1c9<>6",
        Some("r8c5+2"),
    ),
    // box, placement
    fixture(
        ForcingNet,
        "...3.8.6...32.6.9865894..3.5....23878..5.9.2......4159.754.3.1..8.....4.4...2..7.",
        "r1c2-1 r1c7-2 r1c9-2 r2c2-1 r4c2-16 r4c3-16 r5c2-46 r5c3-46 r5c5-16 r6c4-6 r6c5-6 r7c7-2 r8c5-5",
        "r2c1=1",
        Some("r2c2+1"),
    ),
    // box, elimination
    fixture(
        ForcingNet,
        ".345..1262.9.1.574..542.938.23...485..1..2397..7...6123427..861..6....59..8.6..43",
        "r9c4-9 r9c6-59",
        "r6c2<>8",
        Some("r9c6+5"),
    ),
    // any unit
    fixture(
        BruteForce,
        ".2.....3....3.8...1.39..4....9..217..65.8129..1..935......34.....1..97..8..16.3.9",
        "r8c5-2",
        "r8c5=5",
        Some("r8c5+2"),
    ),
];

/// Techniques that have no fixture yet. Empty: every finder is covered;
/// a new technique must come with fixtures (see the miner).
const PENDING: &[Technique] = &[];

const ALL_FIXTURES: &[&[Fixture]] = &[
    SINGLES,
    INTERSECTIONS,
    SUBSETS,
    FISH,
    FRANKEN_FISH,
    SINGLE_DIGIT_AND_WINGS,
    UNIQUENESS_AND_MISC,
    COLORING_CHAINS_ALS_FORCING,
];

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
            "=" => {
                assert_eq!(grid.value(cell), 0, "{op}: cell already filled");
                grid.set_value(cell, d);
            }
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

#[test]
fn fish() {
    check_all(FISH);
}

#[test]
fn franken_fish() {
    check_all(FRANKEN_FISH);
}

#[test]
fn single_digit_patterns_and_wings() {
    check_all(SINGLE_DIGIT_AND_WINGS);
}

#[test]
fn uniqueness_and_misc() {
    check_all(UNIQUENESS_AND_MISC);
}

#[test]
fn coloring_chains_als_and_forcing() {
    check_all(COLORING_CHAINS_ALS_FORCING);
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

/// Fish: base and cover lines of the right size; eliminations in the cover
/// lines outside the base lines; fins only for finned and sashimi fish, all
/// in one box, and every elimination sees every fin.
#[test]
fn fish_geometry_and_fin_visibility() {
    for f in FISH {
        let grid = build(f.grid, f.ops);
        let size = match f.technique {
            XWing | FinnedXWing | SashimiXWing => 2,
            Swordfish | FinnedSwordfish | SashimiSwordfish => 3,
            _ => 4,
        };
        let basic = matches!(f.technique, XWing | Swordfish | Jellyfish);
        for step in steps(f.technique, &grid) {
            let area = |units: &[Unit]| units.iter().fold(CellSet::EMPTY, |acc, u| acc | u.cells());
            assert_eq!(step.base_units.len(), size, "{step}");
            assert_eq!(step.cover_units.len(), size, "{step}");
            let (base, cover) = (area(&step.base_units), area(&step.cover_units));
            let fins: Vec<u8> = step
                .highlights
                .iter()
                .filter(|(_, role)| *role == Role::Secondary)
                .map(|(c, _)| c.cell)
                .collect();
            assert_eq!(fins.is_empty(), basic, "fins on {step}");
            assert!(
                fins.iter().all(|&c| box_of(c) == box_of(fins[0])),
                "fins in several boxes: {step}"
            );
            for e in &step.eliminations {
                assert!(
                    cover.contains(e.cell) && !base.contains(e.cell),
                    "outside the cover lines: {step}"
                );
                assert!(
                    fins.iter().all(|&fin| sees(e.cell, fin)),
                    "does not see every fin: {step}"
                );
            }
        }
    }
}

/// Franken fish: parallel lines plus boxes in the base, crossing lines plus
/// boxes in the cover; every base candidate has the role its position calls
/// for; eliminations are covered more often than they are in the base and see
/// every fin.
#[test]
fn franken_geometry_and_roles() {
    let (mut endo_fins, mut cannibalistic) = (0, 0);
    for f in FRANKEN_FISH {
        let grid = build(f.grid, f.ops);
        let size = if matches!(f.technique, FrankenXWing | FinnedFrankenXWing) {
            2
        } else {
            3
        };
        for step in steps(f.technique, &grid) {
            let (base, cover) = (&step.base_units, &step.cover_units);
            assert_eq!((base.len(), cover.len()), (size, size), "{step}");
            let line_kinds = |units: &[Unit]| {
                let mut kinds: Vec<UnitKind> = units.iter().filter(|u| u.is_line()).map(|u| u.kind).collect();
                kinds.dedup();
                kinds
            };
            let (base_lines, cover_lines) = (line_kinds(base), line_kinds(cover));
            assert_eq!((base_lines.len(), cover_lines.len()), (1, 1), "{step}");
            assert_ne!(base_lines, cover_lines, "{step}");
            assert!(base.iter().chain(cover).any(|u| !u.is_line()), "no box: {step}");
            assert!(base.iter().all(|u| !cover.contains(u)), "{step}");

            let digit = step.eliminations[0].digit;
            let count = |cell: u8, units: &[Unit]| units.iter().filter(|u| u.cells().contains(cell)).count();
            for cell in grid.positions(digit).iter().filter(|&c| count(c, base) > 0) {
                let expected = match (count(cell, base), count(cell, cover)) {
                    (2.., _) => Role::EndoFin,
                    (_, 0) => Role::Secondary,
                    _ => Role::Primary,
                };
                let role = step.highlights.iter().find(|(c, _)| c.cell == cell).map(|(_, r)| *r);
                assert_eq!(role, Some(expected), "{}: {step}", sudoku_core::cell_name(cell));
            }
            let fins: Vec<u8> = step
                .highlights
                .iter()
                .filter(|(_, role)| *role != Role::Primary)
                .map(|(c, _)| c.cell)
                .collect();
            let finned = matches!(f.technique, FinnedFrankenXWing | FinnedFrankenSwordfish);
            assert_eq!(!fins.is_empty(), finned, "{step}");
            for e in &step.eliminations {
                let in_base = usize::from(count(e.cell, base) > 0);
                assert!(count(e.cell, cover) > in_base, "not eliminated by the covers: {step}");
                assert!(
                    fins.iter().all(|&fin| sees(e.cell, fin)),
                    "does not see every fin: {step}"
                );
                cannibalistic += in_base;
            }
            endo_fins += step.highlights.iter().filter(|(_, r)| *r == Role::EndoFin).count();
        }
    }
    assert!(endo_fins > 0 && cannibalistic > 0);
}

/// The corners of a rectangle step, from its description (`a/b r1c1,...`).
fn corners(step: &Step) -> Vec<u8> {
    let list = step.description.split_whitespace().nth(1).unwrap_or_default();
    list.split(',').map(parse_cell).collect()
}

/// Unique, hidden and avoidable rectangles span exactly two rows, two
/// columns and two boxes.
#[test]
fn rectangles_span_two_boxes() {
    let rectangle = |t: Technique| {
        matches!(
            t,
            UniqueRectangle1
                | UniqueRectangle2
                | UniqueRectangle3
                | UniqueRectangle4
                | UniqueRectangle5
                | UniqueRectangle6
                | HiddenRectangle
                | AvoidableRectangle1
                | AvoidableRectangle2
        )
    };
    let distinct = |cells: &[u8], key: fn(u8) -> u8| {
        let mut v: Vec<u8> = cells.iter().map(|&c| key(c)).collect();
        v.sort_unstable();
        v.dedup();
        v.len()
    };
    let mut checked = 0;
    for f in UNIQUENESS_AND_MISC.iter().filter(|f| rectangle(f.technique)) {
        for step in steps(f.technique, &build(f.grid, f.ops)) {
            let cells = corners(&step);
            assert_eq!(cells.len(), 4, "{step}");
            assert_eq!(distinct(&cells, row_of), 2, "{step}");
            assert_eq!(distinct(&cells, col_of), 2, "{step}");
            assert_eq!(distinct(&cells, box_of), 2, "{step}");
            checked += 1;
        }
    }
    assert!(checked > 0);
}

/// Avoidable rectangles rely on solved corners being the player's own
/// placements: the same state with those values as givens yields nothing.
#[test]
fn avoidable_rectangles_ignore_givens() {
    for f in UNIQUENESS_AND_MISC
        .iter()
        .filter(|f| matches!(f.technique, AvoidableRectangle1 | AvoidableRectangle2))
    {
        let placed = build(f.grid, f.ops);
        let as_givens = Grid::parse(&placed.to_values_string()).unwrap();
        let mut given = as_givens.clone();
        // Keep the fixture's eliminations.
        for op in f.ops.split_whitespace().filter(|op| op.contains('-')) {
            apply_op(&mut given, op);
        }
        assert!(steps(f.technique, &placed).iter().any(|s| s.effect() == f.effect));
        let found = steps(f.technique, &given);
        assert!(
            found.iter().all(|s| corners(s).iter().all(|&c| !given.is_given(c))),
            "{found:?}"
        );
        assert!(
            !found.iter().any(|s| s.effect() == f.effect),
            "{:?}: {found:?}",
            f.technique
        );
    }
}

/// Chains: links join up and alternate, and each one follows from the grid.
/// A strong link needs its two nodes to be all the places of a digit in a
/// unit or both candidates of a cell; the nodes of a weak link exclude each
/// other. Only grouped chains have groups, which are complete.
#[test]
fn chain_links_follow_from_the_grid() {
    let (mut chains, mut loops) = (0, 0);
    for f in COLORING_CHAINS_ALS_FORCING
        .iter()
        .filter(|f| matches!(f.technique, XChain | XyChain | NiceLoop | GroupedNiceLoop))
    {
        let grid = build(f.grid, f.ops);
        for step in steps(f.technique, &grid) {
            for (i, l) in step.links.iter().enumerate() {
                let (a, b) = (l.from, l.to);
                assert_eq!(l.strong, i % 2 == 0, "{step}");
                assert!(i == 0 || step.links[i - 1].to == a, "{step}");
                let same_cell = a.cells == b.cells && a.cells.len() == 1;
                let cell = a.cells.first().unwrap();
                let valid = match (l.strong, a.digit == b.digit) {
                    (true, true) => {
                        !a.cells.intersects(b.cells)
                            && Unit::all().any(|u| grid.positions_in(a.digit, u) == a.cells | b.cells)
                    }
                    (true, false) => same_cell && grid.candidates(cell).len() == 2,
                    (false, true) => a.cells.iter().all(|x| b.cells.iter().all(|y| x != y && sees(x, y))),
                    (false, false) => same_cell,
                };
                assert!(valid, "{a} to {b}: {step}");
            }
            let mut groups = step
                .links
                .iter()
                .flat_map(|l| [l.from, l.to])
                .filter(|n| n.is_group())
                .peekable();
            assert_eq!(groups.peek().is_some(), f.technique == GroupedNiceLoop, "{step}");
            for g in groups {
                let segment = sudoku_core::common_units(g.cells)
                    .iter()
                    .fold(CellSet::ALL, |acc, u| acc & u.cells());
                assert_eq!(
                    g.cells,
                    segment & grid.positions(g.digit),
                    "incomplete group {g}: {step}"
                );
                assert!(sudoku_core::common_units(g.cells).len() == 2, "{g}: {step}");
            }
            chains += 1;
            loops += usize::from(step.links.last().unwrap().to == step.links[0].from);
        }
    }
    assert!(chains > 0 && loops > 0);
}

/// All candidates of a cell, or all places of a digit in a unit.
fn regions(grid: &Grid) -> Vec<Vec<Candidate>> {
    let cells = (0..81u8).map(|c| grid.candidates(c).iter().map(|d| Candidate::new(c, d)).collect());
    let units = Unit::all().flat_map(|u| (1..=9u8).map(move |d| (u, d)));
    let units = units.map(|(u, d)| grid.positions_in(d, u).iter().map(|c| Candidate::new(c, d)).collect());
    // One left is a single, which needs no forcing.
    cells.chain(units).filter(|r: &Vec<Candidate>| r.len() > 1).collect()
}

/// Follows a step's links from one assumption. Strong links lead from off to
/// on, weak links from on to off. A node is only turned on if the causes
/// drawn for it leave no other candidate in some cell or unit.
fn follow(step: &Step, regions: &[Vec<Candidate>], assumption: (Node, bool), single_cause: bool) -> Vec<(Node, bool)> {
    let mut known = vec![assumption];
    loop {
        let before = known.len();
        for l in &step.links {
            if known.contains(&(l.to, l.strong)) {
                continue;
            }
            let causes: Vec<Node> = step
                .links
                .iter()
                .filter(|o| (o.to, o.strong) == (l.to, l.strong) && known.contains(&(o.from, !l.strong)))
                .map(|o| o.from)
                .collect();
            let leaves_only = |off: &[Node]| {
                regions.iter().any(|r| {
                    let is_in = |n: &Node, c: &Candidate| n.digit == c.digit && n.cells.contains(c.cell);
                    l.to.candidates().all(|c| r.contains(&c))
                        && r.iter().all(|c| is_in(&l.to, c) || off.iter().any(|n| is_in(n, c)))
                })
            };
            let follows = if !l.strong {
                causes.iter().any(|on| {
                    let same_cell = on.cells == l.to.cells && on.cells.len() == 1 && on.digit != l.to.digit;
                    same_cell || (on.digit == l.to.digit && l.to.cells.is_subset_of(on.cells.common_peers()))
                })
            } else if single_cause {
                causes.iter().any(|&n| leaves_only(&[n]))
            } else {
                leaves_only(&causes)
            };
            if follows {
                known.push((l.to, l.strong));
            }
        }
        if known.len() == before {
            return known;
        }
    }
}

/// Forcing chains and nets: the links alone prove the result, by
/// contradiction or by covering every case. Chains need only one cause per
/// conclusion; no net can do with that, or it would be a chain.
#[test]
fn forcing_links_prove_the_result() {
    let mut checked = BTreeSet::new();
    for f in COLORING_CHAINS_ALS_FORCING
        .iter()
        .filter(|f| matches!(f.technique, ForcingChain | ForcingNet))
    {
        let grid = build(f.grid, f.ops);
        let regions = regions(&grid);
        for step in steps(f.technique, &grid) {
            let result = match (&step.placements[..], &step.eliminations[..]) {
                ([p], []) => (Node::from(*p), true),
                ([], [e]) => (Node::from(*e), false),
                _ => panic!("more than one result: {step}"),
            };
            let proves = |single_cause: bool| {
                let holds = |known: &[(Node, bool)], c: &Candidate, on: bool| known.contains(&((*c).into(), on));
                let known = follow(&step, &regions, (result.0, !result.1), single_cause);
                let conflict = known.iter().any(|&(n, on)| known.contains(&(n, !on)))
                    || regions.iter().any(|r| r.iter().all(|c| holds(&known, c, false)));
                let leads = |assumption| follow(&step, &regions, assumption, single_cause).contains(&result);
                conflict
                    || regions.iter().any(|r| r.iter().all(|&c| leads((c.into(), true))))
                    || step
                        .highlights
                        .iter()
                        .any(|&(c, _)| leads((c.into(), true)) && leads((c.into(), false)))
            };
            assert!(proves(false), "not proven: {step}");
            assert_eq!(proves(true), f.technique == ForcingChain, "{step}");
            checked.insert((f.technique, step.placements.is_empty()));
        }
    }
    assert_eq!(checked.len(), 4, "placements and eliminations of both");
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
