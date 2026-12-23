//! Command line tool to generate, solve and search Sudoku puzzles.

mod input;
mod parallel;
mod print;
mod query;

use clap::{Args, Parser, Subcommand, ValueEnum};
use input::{Input, Puzzle, read_bytes, read_profile};
use query::{Level, Query, parse_technique};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write as _;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, mpsc};
use std::time::{Duration, Instant};
use sudoku_core::{Candidate, CellSet, brute_force};
use sudoku_formats::library::{self, Case};
use sudoku_formats::text::{self, Format};
use sudoku_generator::{GeneratorOptions, MIN_GIVENS, Symmetry, generate, generate_training, is_possible_pattern};
use sudoku_solver::{
    BackdoorKind, Difficulty, MAX_BACKDOOR_SIZE, SolveResult, Solver, SolverConfig, Technique, find_backdoors,
};

/// Generate, solve and search Sudoku puzzles.
#[derive(Parser)]
#[command(name = "sudoku-cli", version)]
struct Cli {
    /// Solver profile: settings exported from the app or a `.hcfg` file
    #[arg(short, long, global = true, value_name = "PATH")]
    config: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Generate puzzles, optionally only those that need certain techniques
    Generate(Generate),
    /// Solve and rate puzzles
    Solve(Solve),
    /// List the steps that are possible in a position
    Steps(Steps),
    /// Print the puzzles of a collection that meet all conditions
    Filter(Filter),
    /// Print the puzzles of a collection from the easiest to the hardest
    Sort {
        #[command(flatten)]
        input: Input,
    },
    /// Find digits or eliminations after which singles solve the puzzle
    Backdoors(Backdoors),
    /// Convert puzzles to another format
    Convert {
        #[command(flatten)]
        input: Input,
        #[arg(short, long, value_enum, default_value = "givens")]
        to: TextFormat,
    },
    /// Save a picture of a puzzle as a PNG file
    Picture(print::Picture),
    /// Make a PDF file with puzzles and their solutions
    Print(print::Print),
    /// Check the solver against a library of steps in HoDoKu's format
    Test {
        /// File with one case per line; `-` for standard input
        file: PathBuf,
    },
    /// List all techniques in the order of the profile
    Techniques,
}

#[derive(Args)]
struct Generate {
    #[arg(value_enum, default_value = "medium")]
    level: Level,
    /// Number of puzzles
    #[arg(short, long, default_value_t = 1)]
    number: usize,
    /// Give up after this many seconds
    #[arg(long, value_name = "SECONDS")]
    timeout: Option<u64>,
    /// Arrangement of the givens: none, half-turn, quarter-turn, horizontal,
    /// vertical, both-mirrors, diagonal or full
    #[arg(short, long, default_value = "half-turn", value_parser = parse_symmetry)]
    symmetry: Symmetry,
    /// Put givens into exactly the cells with a digit in this puzzle
    #[arg(short, long, value_name = "PUZZLE", conflicts_with = "symmetry", value_parser = parse_pattern)]
    pattern: Option<CellSet>,
    /// Only puzzles for training this technique, with nothing harder in them;
    /// replaces the level. Repeat for any of several
    #[arg(short, long, value_name = "TECHNIQUE", value_parser = parse_technique)]
    train: Vec<Technique>,
    #[command(flatten)]
    query: Query,
}

#[derive(Args)]
struct Solve {
    #[command(flatten)]
    input: Input,
    /// Print every step
    #[arg(short, long)]
    path: bool,
    /// Print the position before every step in this format
    #[arg(short, long, value_enum, value_name = "FORMAT")]
    grids: Option<TextFormat>,
    /// Only print steps with this technique; repeat for several
    #[arg(short, long, value_name = "TECHNIQUE", value_parser = parse_technique)]
    technique: Vec<Technique>,
    /// Print the solution
    #[arg(short, long)]
    solution: bool,
    /// Print totals and times at the end
    #[arg(long)]
    stats: bool,
}

#[derive(Args)]
struct Steps {
    #[command(flatten)]
    input: Input,
    /// Only search for this technique, even if it is off; repeat for several
    #[arg(short, long, value_name = "TECHNIQUE", value_parser = parse_technique)]
    technique: Vec<Technique>,
}

#[derive(Args)]
struct Filter {
    #[command(flatten)]
    input: Input,
    /// Only puzzles of this level; repeat for several
    #[arg(short, long, value_enum)]
    level: Vec<Level>,
    #[command(flatten)]
    query: Query,
}

#[derive(Args)]
struct Backdoors {
    #[command(flatten)]
    input: Input,
    /// Search for candidates to eliminate instead of digits to place
    #[arg(short = 'e', long)]
    eliminations: bool,
    /// Largest number of digits or eliminations
    #[arg(short, long, default_value_t = MAX_BACKDOOR_SIZE as u8, value_parser = clap::value_parser!(u8).range(1..=MAX_BACKDOOR_SIZE as i64))]
    max_size: u8,
}

#[derive(Clone, Copy, ValueEnum)]
enum TextFormat {
    /// Givens in one line
    Givens,
    /// All digits in one line
    Values,
    /// Grid with candidates
    Candidates,
    /// Grid with candidates and the step marked
    Step,
    /// HoDoKu's library format
    Library,
    /// Three grids for SimpleSudoku
    Simplesudoku,
}

impl From<TextFormat> for Format {
    fn from(format: TextFormat) -> Self {
        match format {
            TextFormat::Givens => Self::Givens,
            TextFormat::Values => Self::Values,
            TextFormat::Candidates => Self::PencilMarks,
            TextFormat::Step => Self::PencilMarksWithStep,
            TextFormat::Library => Self::Library,
            TextFormat::Simplesudoku => Self::SimpleSudoku,
        }
    }
}

/// Prints a line. The program ends quietly when nobody reads its output any
/// more, as in `sudoku-cli … | head`.
fn print(line: &str) {
    if writeln!(std::io::stdout(), "{line}").is_err() {
        std::process::exit(0);
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

/// Runs the command; `false` if it did not find what it was asked for.
fn run(cli: Cli) -> Result<bool, String> {
    let config = match &cli.config {
        Some(path) => read_profile(path)?,
        None => SolverConfig::default(),
    };
    match cli.command {
        Command::Generate(args) => Ok(run_generate(&args, config)),
        Command::Solve(args) => run_solve(&args, config),
        Command::Steps(args) => run_steps(&args, config),
        Command::Filter(args) => run_filter(&args, config),
        Command::Sort { input } => run_sort(&input, config),
        Command::Backdoors(args) => run_backdoors(&args),
        Command::Convert { input, to } => {
            for puzzle in input.read()? {
                print(text::write(&puzzle.grid, to.into(), None).trim_end());
            }
            Ok(true)
        }
        Command::Picture(args) => print::run_picture(&args, config),
        Command::Print(args) => print::run_print(&args, config),
        Command::Test { file } => run_test(&file, config),
        Command::Techniques => {
            list_techniques(&config);
            Ok(true)
        }
    }
}

fn rating(result: &SolveResult, config: &SolverConfig) -> String {
    let hardest = result
        .steps
        .iter()
        .map(|s| s.technique)
        .max_by_key(|t| config.score(*t));
    let hardest = hardest.map_or("-", Technique::name);
    let unsolved = if result.solved { "" } else { ", not solved" };
    format!("{} ({}, {hardest}{unsolved})", result.difficulty, result.score)
}

fn parse_symmetry(code: &str) -> Result<Symmetry, String> {
    Symmetry::from_code(code).ok_or_else(|| "unknown arrangement".into())
}

/// Marks the givens with any digit; the marks need not form a puzzle.
fn parse_pattern(text: &str) -> Result<CellSet, String> {
    let marks: Vec<char> = text.chars().filter(|c| !c.is_whitespace()).collect();
    if marks.len() != 81 {
        return Err(format!("expected 81 cells, found {}", marks.len()));
    }
    let pattern = (0..81).filter(|&c| !".0*".contains(marks[usize::from(c)])).collect();
    if !is_possible_pattern(pattern) {
        return Err(format!(
            "a unique puzzle needs {MIN_GIVENS} givens and no two empty rows or columns through the same box"
        ));
    }
    Ok(pattern)
}

fn run_generate(args: &Generate, config: SolverConfig) -> bool {
    let options = GeneratorOptions {
        symmetry: args.symmetry,
        pattern: args.pattern,
        solver: config.clone(),
        ..GeneratorOptions::new(args.level.into())
    };
    let deadline = args.timeout.map(|s| Instant::now() + Duration::from_secs(s));
    let cancel = AtomicBool::new(false);
    let mut found = 0;
    std::thread::scope(|scope| {
        let (sender, receiver) = mpsc::channel();
        for _ in 0..parallel::threads() {
            let sender = sender.clone();
            let (options, cancel) = (&options, &cancel);
            scope.spawn(move || {
                let mut rng = rand::rng();
                while !cancel.load(Ordering::Relaxed) {
                    let generated = if args.train.is_empty() {
                        generate(options, &mut rng, cancel)
                    } else {
                        generate_training(options, &args.train, &mut rng, cancel)
                    };
                    if let Some(g) = generated
                        && args.query.matches(&g.rating)
                        && sender.send(g).is_err()
                    {
                        return;
                    }
                }
            });
        }
        drop(sender);
        while found < args.number {
            let next = match deadline {
                Some(end) => receiver
                    .recv_timeout(end.saturating_duration_since(Instant::now()))
                    .ok(),
                None => receiver.recv().ok(),
            };
            let Some(g) = next else { break };
            print(&format!(
                "{} # {}",
                g.puzzle.to_puzzle_string(),
                rating(&g.rating, &config)
            ));
            found += 1;
        }
        cancel.store(true, Ordering::Relaxed);
    });
    if found < args.number {
        eprintln!("found {found} of {} puzzles in time", args.number);
    }
    found == args.number
}

/// Solves all puzzles on all cores and hands over the results in order.
fn solve_all(puzzles: &[Puzzle], config: &SolverConfig, mut done: impl FnMut(&Puzzle, SolveResult, Duration) + Send) {
    let solver = Solver::new(config.clone());
    let solve = |puzzle: &Puzzle| {
        let start = Instant::now();
        (solver.solve(&puzzle.grid), start.elapsed())
    };
    parallel::for_each(puzzles, solve, |puzzle, (result, time)| done(puzzle, result, time));
}

/// Reports puzzles without a unique solution, which cannot be rated.
fn is_valid(puzzle: &Puzzle) -> bool {
    let valid = brute_force::count_solutions(puzzle.grid.values()).is_unique();
    if !valid {
        eprintln!("{}: no unique solution", puzzle.grid.to_values_string());
    }
    valid
}

/// Reads puzzles and drops those that are not valid. The second result tells
/// whether all were.
fn read_valid(input: &Input) -> Result<(Vec<Puzzle>, bool), String> {
    let mut puzzles = input.read()?;
    let count = puzzles.len();
    puzzles.retain(is_valid);
    let all = puzzles.len() == count;
    Ok((puzzles, all))
}

fn run_solve(args: &Solve, config: SolverConfig) -> Result<bool, String> {
    let (puzzles, all_valid) = read_valid(&args.input)?;
    let mut stats = Stats::default();
    let start = Instant::now();
    solve_all(&puzzles, &config, |puzzle, result, time| {
        let line = puzzle.grid.to_values_string();
        print(&format!("{line} # {}", rating(&result, &config)));
        if args.solution {
            print(&result.grid.to_values_string());
        }
        let shown = |t: Technique| args.technique.is_empty() || args.technique.contains(&t);
        if args.path || args.grids.is_some() || !args.technique.is_empty() {
            let mut grid = puzzle.grid.clone();
            for (i, step) in result.steps.iter().enumerate() {
                if shown(step.technique) {
                    if let Some(format) = args.grids {
                        print(text::write(&grid, format.into(), Some(step)).trim_end());
                    }
                    // This format ends with the step.
                    if !matches!(args.grids, Some(TextFormat::Step)) {
                        print(&format!("{:4}. {step}", i + 1));
                    }
                }
                step.apply(&mut grid);
            }
        }
        stats.add(&result, time);
    });
    if args.stats {
        stats.print(start.elapsed());
    }
    Ok(all_valid)
}

/// Totals over a collection.
#[derive(Default)]
struct Stats {
    puzzles: usize,
    solved: usize,
    /// Time spent on all puzzles, and on the slowest one.
    time: Duration,
    longest: Duration,
    levels: BTreeMap<Difficulty, usize>,
    /// Uses and puzzles by technique.
    techniques: BTreeMap<usize, (usize, usize)>,
}

impl Stats {
    fn add(&mut self, result: &SolveResult, time: Duration) {
        self.puzzles += 1;
        self.solved += usize::from(result.solved);
        self.time += time;
        self.longest = self.longest.max(time);
        *self.levels.entry(result.difficulty).or_default() += 1;
        for (technique, uses) in result.technique_counts() {
            let index = Technique::ALL.iter().position(|t| *t == technique).unwrap_or_default();
            let total = self.techniques.entry(index).or_default();
            total.0 += uses;
            total.1 += 1;
        }
    }

    fn print(&self, elapsed: Duration) {
        print("");
        print(&format!("Puzzles: {}, solved: {}", self.puzzles, self.solved));
        let average = self.time / u32::try_from(self.puzzles.max(1)).unwrap_or(u32::MAX);
        print(&format!(
            "Time: {elapsed:.1?}, {average:.1?} per puzzle, at most {:.1?}",
            self.longest
        ));
        for (level, count) in &self.levels {
            print(&format!("  {:<32} {count:>8}", level.name()));
        }
        print(&format!("  {:<32} {:>8} {:>8}", "Technique", "Steps", "Puzzles"));
        for (index, (uses, puzzles)) in &self.techniques {
            print(&format!(
                "  {:<32} {uses:>8} {puzzles:>8}",
                Technique::ALL[*index].name()
            ));
        }
    }
}

fn run_steps(args: &Steps, config: SolverConfig) -> Result<bool, String> {
    let solver = Solver::new(with_only(config, &args.technique));
    let mut found = false;
    for puzzle in read_valid(&args.input)?.0 {
        print(&puzzle.grid.to_values_string());
        for step in solver.all_steps(&puzzle.grid) {
            print(&format!("  {step}"));
            found = true;
        }
    }
    Ok(found)
}

/// The profile with only these techniques in use, or unchanged without any.
fn with_only(mut config: SolverConfig, techniques: &[Technique]) -> SolverConfig {
    if !techniques.is_empty() {
        for &technique in Technique::ALL {
            if let Some(rule) = config.rule_mut(technique) {
                rule.solve = techniques.contains(&technique);
                rule.list = rule.solve;
            }
        }
    }
    config
}

fn run_filter(args: &Filter, config: SolverConfig) -> Result<bool, String> {
    let (puzzles, _) = read_valid(&args.input)?;
    let levels: Vec<Difficulty> = args.level.iter().map(|&l| l.into()).collect();
    let mut found = false;
    solve_all(&puzzles, &config, |puzzle, result, _| {
        if (levels.is_empty() || levels.contains(&result.difficulty)) && args.query.matches(&result) {
            print(&puzzle.line());
            found = true;
        }
    });
    Ok(found)
}

fn run_sort(input: &Input, config: SolverConfig) -> Result<bool, String> {
    let (puzzles, all_valid) = read_valid(input)?;
    let mut rated = Vec::new();
    solve_all(&puzzles, &config, |puzzle, result, _| {
        rated.push(((result.difficulty, result.score), puzzle.line()));
    });
    rated.sort_by_key(|(rating, _)| *rating);
    for (_, line) in rated {
        print(&line);
    }
    Ok(all_valid)
}

fn run_backdoors(args: &Backdoors) -> Result<bool, String> {
    let kind = if args.eliminations {
        BackdoorKind::Candidates
    } else {
        BackdoorKind::Cells
    };
    let sign = if args.eliminations { "<>" } else { "=" };
    let mut found = false;
    for puzzle in args.input.read()? {
        print(&puzzle.grid.to_values_string());
        match find_backdoors(&puzzle.grid, kind, usize::from(args.max_size), &AtomicBool::new(false)) {
            None => eprintln!("  no unique solution"),
            Some(sets) if sets.is_empty() => print("  none"),
            Some(sets) if sets[0].is_empty() => print("  singles are enough"),
            Some(sets) => {
                found = true;
                for set in sets {
                    let name = |c: &Candidate| format!("{}{sign}{}", sudoku_core::cell_name(c.cell), c.digit);
                    print(&format!("  {}", set.iter().map(name).collect::<Vec<_>>().join(", ")));
                }
            }
        }
    }
    Ok(found)
}

/// Checks that the solver finds the step of every case, or none that has the
/// same effect if the case says so.
fn run_test(path: &std::path::Path, config: SolverConfig) -> Result<bool, String> {
    let bytes = read_bytes(path)?;
    let content = String::from_utf8_lossy(&bytes);
    let lines: Vec<(usize, &str)> = content
        .lines()
        .enumerate()
        .map(|(i, line)| (i + 1, line.trim()))
        .filter(|(_, line)| !line.is_empty() && !line.starts_with('#'))
        .collect();
    let failed = Mutex::new(BTreeMap::<&str, usize>::new());
    let ignored = AtomicUsize::new(0);
    parallel::for_each(
        &lines,
        |(_, line)| check_case(line, &config),
        |(number, line), result| match result {
            Ok(None) => {}
            Ok(Some(technique)) => {
                print(&format!("line {number}: {line}"));
                *failed
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .entry(technique.name())
                    .or_default() += 1;
            }
            Err(reason) => {
                eprintln!("line {number}: ignored, {reason}");
                ignored.fetch_add(1, Ordering::Relaxed);
            }
        },
    );
    let failed = failed.into_inner().unwrap_or_else(|e| e.into_inner());
    let ignored = ignored.into_inner();
    let failures: usize = failed.values().sum();
    print(&format!(
        "{} passed, {failures} failed, {ignored} ignored",
        lines.len() - failures - ignored
    ));
    for (technique, count) in &failed {
        print(&format!("  {technique:<32} {count:>6}"));
    }
    Ok(failures == 0)
}

/// Returns the technique if the case fails.
fn check_case(line: &str, config: &SolverConfig) -> Result<Option<Technique>, String> {
    let case = match library::read(line) {
        Some(Ok(case)) => case,
        Some(Err(error)) => return Err(error.to_string()),
        None => return Err("not in the library format".into()),
    };
    let technique = case.technique.ok_or("no known technique")?;
    let wanted = effect(&case, &case.eliminations, &case.placements);
    if wanted.is_empty() {
        return Err("the case has no eliminations or placements".into());
    }
    let solver = Solver::new(with_only(config.clone(), &[technique]));
    let steps = solver.all_steps(&case.grid);
    // Some steps are split differently than in HoDoKu, so what counts is
    // what they achieve together.
    let effects = steps.iter().flat_map(|s| effect(&case, &s.eliminations, &s.placements));
    let found = wanted.is_subset(&effects.collect());
    Ok((found == case.fails).then_some(technique))
}

/// The candidates that a step rules out, and with `true` those it places.
fn effect(case: &Case, eliminations: &[Candidate], placements: &[Candidate]) -> BTreeSet<(usize, bool)> {
    let mut out: BTreeSet<(usize, bool)> = eliminations.iter().map(|c| (c.index(), false)).collect();
    for p in placements {
        out.insert((p.index(), true));
        let others = case.grid.candidates(p.cell).iter().filter(|d| *d != p.digit);
        out.extend(others.map(|d| (Candidate::new(p.cell, d).index(), false)));
    }
    out
}

fn list_techniques(config: &SolverConfig) {
    print(&format!(
        "{:<28} {:<32} {:<6} {:<8} {:>6}  Use",
        "Code", "Name", "HoDoKu", "Level", "Score"
    ));
    let solving = config.techniques();
    let listed = config.listed();
    for technique in config.rules.iter().map(|r| r.technique) {
        let uses = match (solving.contains(&technique), listed.contains(&technique)) {
            (true, true) => "solve, list",
            (true, false) => "solve",
            (false, true) => "list",
            (false, false) => "off",
        };
        print(&format!(
            "{:<28} {:<32} {:<6} {:<8} {:>6}  {uses}",
            technique.code(),
            technique.name(),
            library::code(technique).unwrap_or("-"),
            config.difficulty(technique).name(),
            config.score(technique),
        ));
    }
}
