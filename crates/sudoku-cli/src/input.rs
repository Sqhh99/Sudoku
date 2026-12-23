//! Reading puzzles, collections of puzzles and solver profiles.

use clap::Args;
use std::io::Read;
use std::path::{Path, PathBuf};
use sudoku_core::Grid;
use sudoku_formats::{hcfg, puzzle_file, text};
use sudoku_solver::SolverConfig;

/// Files above this size are not collections of puzzles.
const MAX_SIZE: u64 = 1024 * 1024 * 1024;

#[derive(Args)]
pub struct Input {
    /// Puzzles in any known format, for example 81 characters
    puzzles: Vec<String>,
    /// File with a puzzle or with one puzzle per line; `-` for standard input
    #[arg(short, long, value_name = "PATH")]
    file: Vec<PathBuf>,
}

/// A puzzle and the text it was read from, if that is a single line.
pub struct Puzzle {
    pub grid: Grid,
    pub source: Option<String>,
}

impl Puzzle {
    /// The line to repeat for this puzzle in a collection.
    pub fn line(&self) -> String {
        self.source.clone().unwrap_or_else(|| self.grid.to_puzzle_string())
    }
}

impl Input {
    /// Reads all puzzles; from standard input if nothing was named.
    pub fn read(&self) -> Result<Vec<Puzzle>, String> {
        let mut out = Vec::new();
        for puzzle in &self.puzzles {
            let grid = text::read(puzzle).map_err(|e| format!("{puzzle}: {e}"))?;
            out.push(Puzzle { grid, source: None });
        }
        let stdin = [PathBuf::from("-")];
        let files = if self.puzzles.is_empty() && self.file.is_empty() {
            &stdin[..]
        } else {
            &self.file[..]
        };
        for path in files {
            out.extend(read_collection(path)?);
        }
        Ok(out)
    }
}

pub fn read_bytes(path: &Path) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    let result = if path == Path::new("-") {
        std::io::stdin().lock().take(MAX_SIZE).read_to_end(&mut bytes)
    } else {
        std::fs::File::open(path).and_then(|f| f.take(MAX_SIZE).read_to_end(&mut bytes))
    };
    result.map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(bytes)
}

fn read_collection(path: &Path) -> Result<Vec<Puzzle>, String> {
    let bytes = read_bytes(path)?;
    let content = String::from_utf8_lossy(&bytes);
    let puzzles: Vec<Puzzle> = content.lines().filter_map(read_line).collect();
    if !puzzles.is_empty() {
        return Ok(puzzles);
    }
    let grid = puzzle_file::read(&bytes).ok_or_else(|| format!("{}: no puzzle found", path.display()))?;
    Ok(vec![Puzzle { grid, source: None }])
}

fn read_line(line: &str) -> Option<Puzzle> {
    let line = line.trim();
    // Shorter lines cannot hold a puzzle, but may be part of one.
    if line.len() < 81 || line.starts_with('#') {
        return None;
    }
    let grid = text::read(line).ok()?;
    let source = Some(line.to_string());
    Some(Puzzle { grid, source })
}

/// Reads a solver profile: a `.hcfg` file of HoDoKu or exported settings.
pub fn read_profile(path: &Path) -> Result<SolverConfig, String> {
    let bytes = read_bytes(path)?;
    let content = String::from_utf8_lossy(&bytes);
    if let Some(config) = hcfg::read(&content) {
        return Ok(config);
    }
    let mut config = SolverConfig::default();
    let entries = content.lines().filter_map(|l| l.split_once('='));
    let known = entries.filter(|(key, value)| config.apply_entry(key.trim(), value.trim()));
    if known.count() == 0 {
        return Err(format!("{}: no solver settings found", path.display()));
    }
    Ok(config)
}
