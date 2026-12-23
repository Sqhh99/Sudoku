//! Pictures and documents of puzzles.

use crate::input::Input;
use crate::rating;
use clap::{Args, ValueEnum};
use std::path::{Path, PathBuf};
use sudoku_print::{BookletOptions, Entry, PER_PAGE, Palette, Paper, Position, Renderer, booklet, solution_path};
use sudoku_solver::{Solver, SolverConfig};

#[derive(Args)]
pub struct Picture {
    #[command(flatten)]
    input: Input,
    /// PNG file to write
    #[arg(short, long, value_name = "PATH")]
    output: PathBuf,
    /// Width and height in pixels
    #[arg(short, long, default_value_t = 1000, value_parser = clap::value_parser!(u32).range(50..=10_000))]
    size: u32,
    /// Show the candidates
    #[arg(short = 'n', long)]
    candidates: bool,
    /// Show the candidates and the next step
    #[arg(long)]
    step: bool,
}

#[derive(Args)]
pub struct Print {
    #[command(flatten)]
    input: Input,
    /// PDF file to write
    #[arg(short, long, value_name = "PATH")]
    output: PathBuf,
    #[arg(long, value_enum, default_value = "a4")]
    paper: PaperSize,
    /// Puzzles on a page: 1, 2, 4 or 6
    #[arg(short, long, default_value_t = 4, value_parser = parse_per_page)]
    per_page: usize,
    /// Print the candidates into the empty cells
    #[arg(short = 'n', long)]
    candidates: bool,
    /// Leave out the solutions at the end
    #[arg(long)]
    no_solutions: bool,
    /// Pages of half the size, arranged on sheets to print on both sides and
    /// fold
    #[arg(long)]
    fold: bool,
    /// Explain how to solve each puzzle instead
    #[arg(long, conflicts_with_all = ["per_page", "candidates", "no_solutions", "fold"])]
    path: bool,
}

#[derive(Clone, Copy, ValueEnum)]
enum PaperSize {
    A4,
    Letter,
}

impl From<PaperSize> for Paper {
    fn from(size: PaperSize) -> Self {
        match size {
            PaperSize::A4 => Self::A4,
            PaperSize::Letter => Self::Letter,
        }
    }
}

fn parse_per_page(text: &str) -> Result<usize, String> {
    let number = text.parse().ok().filter(|n| PER_PAGE.contains(n));
    number.ok_or_else(|| "must be 1, 2, 4 or 6".into())
}

fn write(path: &Path, bytes: &[u8]) -> Result<bool, String> {
    std::fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(true)
}

pub fn run_picture(args: &Picture, config: SolverConfig) -> Result<bool, String> {
    let puzzles = args.input.read()?;
    let [puzzle] = &puzzles[..] else {
        return Err("a picture shows one puzzle".into());
    };
    let step = args.step.then(|| Solver::new(config).next_step(&puzzle.grid)).flatten();
    let mut position = Position::new(&puzzle.grid);
    if args.candidates || args.step {
        position = position.with_candidates(step.as_ref());
    }
    let png = Renderer::default().png(&position, &Palette::default(), args.size);
    write(&args.output, &png)
}

pub fn run_print(args: &Print, config: SolverConfig) -> Result<bool, String> {
    let solver = Solver::new(config.clone());
    let paper = args.paper.into();
    let mut entries = Vec::new();
    let mut pages = Vec::new();
    for (i, puzzle) in args.input.read()?.into_iter().enumerate() {
        let result = solver.solve(&puzzle.grid);
        let label = format!("{}. {}", i + 1, rating(&result, &config));
        if args.path {
            let name = |step: &sudoku_solver::Step| step.technique.name().to_string();
            let singles = |n: usize| format!("{n} single{}", if n == 1 { "" } else { "s" });
            pages.extend(solution_path(&label, &puzzle.grid, &result.steps, paper, name, singles));
        } else {
            entries.push(Entry {
                grid: puzzle.grid,
                label,
            });
        }
    }
    if !args.path {
        let options = BookletOptions {
            paper,
            per_page: args.per_page,
            candidates: args.candidates,
            solutions: (!args.no_solutions).then(|| "Solutions".into()),
            fold: args.fold,
        };
        pages = booklet(&entries, &options);
    }
    write(&args.output, &Renderer::default().pdf(&pages))
}
