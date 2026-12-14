//! Command-line access to the solver and generator.
//!
//! ```text
//! cargo run --release -p sudoku-generator --example sudoku_cli -- generate hard
//! cargo run --release -p sudoku-generator --example sudoku_cli -- rate <puzzle>
//! cargo run --release -p sudoku-generator --example sudoku_cli -- path <puzzle>
//! ```

use std::sync::atomic::AtomicBool;
use sudoku_core::Grid;
use sudoku_generator::{GeneratorOptions, generate};
use sudoku_solver::{Difficulty, Solver};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("generate") => {
            let level = match args.get(1).map(|s| s.to_lowercase()).as_deref() {
                Some("easy") => Difficulty::Easy,
                Some("hard") => Difficulty::Hard,
                Some("unfair") => Difficulty::Unfair,
                Some("extreme") => Difficulty::Extreme,
                _ => Difficulty::Medium,
            };
            let mut rng = rand::rng();
            match generate(&GeneratorOptions::new(level), &mut rng, &AtomicBool::new(false)) {
                Some(g) => println!(
                    "{} {} {}",
                    g.puzzle.to_puzzle_string(),
                    g.rating.difficulty,
                    g.rating.score
                ),
                None => eprintln!("no puzzle found"),
            }
        }
        Some(cmd @ ("rate" | "path")) => {
            let Some(grid) = args.get(1).and_then(|p| Grid::parse(p).ok()) else {
                eprintln!("expected a puzzle");
                std::process::exit(1);
            };
            let result = Solver::default().solve(&grid);
            if cmd == "path" {
                for (i, step) in result.steps.iter().enumerate() {
                    println!("{:3}. {}", i + 1, step);
                }
            }
            println!(
                "{} (score {}, solved: {})",
                result.difficulty, result.score, result.solved
            );
        }
        _ => eprintln!("usage: sudoku_cli generate <level> | rate <puzzle> | path <puzzle>"),
    }
}
