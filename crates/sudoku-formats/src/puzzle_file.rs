//! Puzzle files: HoDoKu's `.hsol`, SimpleSudoku's `.ss` and plain text.

use crate::java::{changed_flag, elements, number, property};
use crate::text::{self, Format, assemble, boxed};
use roxmltree::{Document, Node};
use std::fmt::Write as _;
use std::io::{Cursor, Read, Write as _};
use sudoku_core::{DigitSet, Grid};
use sudoku_solver::Step;
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

/// Puzzle files are small; anything larger is something else.
const MAX_SIZE: u64 = 16 * 1024 * 1024;

/// The kinds of files that can be written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    Hodoku,
    SimpleSudoku,
    /// Text with the candidates and optionally a step.
    Text,
}

impl FileKind {
    pub const ALL: [FileKind; 3] = [Self::Hodoku, Self::SimpleSudoku, Self::Text];

    pub fn extension(self) -> &'static str {
        match self {
            Self::Hodoku => "hsol",
            Self::SimpleSudoku => "ss",
            Self::Text => "txt",
        }
    }
}

/// Reads a puzzle file of any kind; the content decides, not the name.
pub fn read(bytes: &[u8]) -> Option<Grid> {
    if bytes.starts_with(b"PK") {
        return read_hsol(bytes);
    }
    let text = String::from_utf8_lossy(bytes);
    if text.lines().any(is_change) {
        read_ss(&text)
    } else {
        text::read(&text).ok()
    }
}

pub fn write(grid: &Grid, kind: FileKind, step: Option<&Step>) -> Vec<u8> {
    match kind {
        FileKind::Hodoku => write_hsol(grid),
        FileKind::SimpleSudoku => write_ss(grid).into_bytes(),
        FileKind::Text => (text::write(grid, Format::PencilMarksWithStep, step) + "\n").into_bytes(),
    }
}

// ------------------------------------------------------------------ .ss

/// Whether a line of a `.ss` file changes a cell: `I023` sets the cell 2 to 3
/// and `E02003` rules the 3 out there. Cells count from 0.
fn is_change(line: &str) -> bool {
    let line = line.trim();
    let digits = line.get(1..).unwrap_or_default();
    let length = match line.chars().next() {
        Some('I') => 3,
        Some('E') => 5,
        _ => return false,
    };
    digits.len() == length && digits.bytes().all(|b| b.is_ascii_digit())
}

/// The givens as a grid, then a line per change.
fn read_ss(text: &str) -> Option<Grid> {
    let (changes, givens): (Vec<&str>, Vec<&str>) = text.lines().map(str::trim).partition(|line| is_change(line));
    let mut placed = *text::read(&givens.join("\n")).ok()?.values();
    let givens = placed;
    let mut allowed = [DigitSet::ALL; 81];
    for change in changes {
        let cell: usize = change[1..3].parse().ok().filter(|c| *c < 81)?;
        let digit: u8 = change[3..].parse().ok().filter(|d| (1..=9).contains(d))?;
        if change.starts_with('I') {
            placed[cell] = digit;
        } else {
            allowed[cell].remove(digit);
        }
    }
    assemble(&givens, &placed, Some(&allowed)).ok()
}

fn write_ss(grid: &Grid) -> String {
    let mut out = boxed(&grid.to_puzzle_string()) + "\n\n";
    for c in (0..81u8).filter(|&c| grid.value(c) != 0 && !grid.is_given(c)) {
        let _ = writeln!(out, "I{c:02}{}", grid.value(c));
    }
    for c in (0..81u8).filter(|&c| grid.value(c) == 0) {
        for d in grid.allowed_digits(c).iter().filter(|&d| !grid.has_candidate(c, d)) {
            let _ = writeln!(out, "E{c:02}{d:03}");
        }
    }
    out
}

// ---------------------------------------------------------------- .hsol

/// Name of the only entry of the zip.
const ENTRY: &str = "SudokuData";
/// The class of the position in the XML.
const POSITION: &str = "sudoku.Sudoku2";

fn read_hsol(bytes: &[u8]) -> Option<Grid> {
    let mut archive = ZipArchive::new(Cursor::new(bytes)).ok()?;
    let mut xml = String::new();
    let entry = archive.by_index(0).ok()?;
    entry.take(MAX_SIZE).read_to_string(&mut xml).ok()?;
    let document = Document::parse(&xml).ok()?;
    let is_position = |n: &Node| n.has_tag_name("object") && n.attribute("class") == Some(POSITION);
    let position = document.descendants().find(is_position)?;

    // As written by `write_hsol`.
    let is_call = |n: &Node| n.attribute("method") == Some("setSudoku");
    if let Some(call) = position.children().find(is_call) {
        let text = call.children().find(|n| n.has_tag_name("string"))?.text()?;
        return text::read(text).ok();
    }
    let mut placed = [0; 81];
    for (cell, element) in property(position, "values").into_iter().flat_map(elements) {
        *placed.get_mut(cell)? = number(element).and_then(|v| u8::try_from(v).ok()).filter(|v| *v <= 9)?;
    }
    let mut givens = [0; 81];
    if let Some(fixed) = property(position, "fixed") {
        for (cell, element) in elements(fixed) {
            if changed_flag(element, false) {
                *givens.get_mut(cell)? = placed[cell];
            }
        }
    }
    let mut allowed = [DigitSet::ALL; 81];
    for (cell, element) in property(position, "cells").into_iter().flat_map(elements) {
        let mask = number(element)?;
        *allowed.get_mut(cell)? = (1..=9).filter(|d| mask & (1 << (d - 1)) != 0).collect();
    }
    assemble(&givens, &placed, Some(&allowed)).ok()
}

/// Java builds the objects by running the XML, so the position can be set
/// with a call instead of writing out all internal fields. The solution
/// steps, tabs and savepoints that follow are empty.
fn write_hsol(grid: &Grid) -> Vec<u8> {
    let library = text::write(grid, Format::Library, None);
    let xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<java version="1.6.0" class="java.beans.XMLDecoder">
 <object class="{POSITION}">
  <void method="setSudoku">
   <string>{library}</string>
   <boolean>false</boolean>
  </void>
 </object>
 <array class="int" length="92"/>
 <object class="java.util.ArrayList"/>
 <object class="java.util.ArrayList"/>
 <object class="java.util.ArrayList"/>
 <object class="java.util.ArrayList"/>
</java>
"#
    );
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let written = zip
        .start_file(ENTRY, SimpleFileOptions::default())
        .and_then(|()| Ok(zip.write_all(xml.as_bytes())?))
        .and_then(|()| zip.finish());
    written.expect("writing to memory cannot fail").into_inner()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Grid {
        text::read(include_str!("../tests/data/library.txt")).unwrap()
    }

    /// The files were written by HoDoKu for the same position.
    #[test]
    fn reads_the_files_of_hodoku() {
        assert_eq!(read(include_bytes!("../tests/data/puzzle.hsol")), Some(sample()));
        assert_eq!(read(include_bytes!("../tests/data/puzzle.ss")), Some(sample()));
        assert_eq!(read(include_bytes!("../tests/data/library.txt")), Some(sample()));
    }

    #[test]
    fn files_roundtrip() {
        let grid = sample();
        for kind in [FileKind::Hodoku, FileKind::SimpleSudoku] {
            assert_eq!(read(&write(&grid, kind, None)).as_ref(), Some(&grid), "{kind:?}");
        }
        assert_eq!(write_ss(&grid), include_str!("../tests/data/puzzle.ss"));
        // Text files do not tell givens from other digits.
        let text = read(&write(&grid, FileKind::Text, None)).unwrap();
        assert_eq!(text.values(), grid.values());
    }

    #[test]
    fn broken_files_are_refused() {
        let hsol = include_bytes!("../tests/data/puzzle.hsol");
        let ss = include_str!("../tests/data/puzzle.ss");
        assert_eq!(read(&hsol[..hsol.len() / 2]), None);
        assert_eq!(read(b"PK"), None);
        assert_eq!(read(&[0xff; 200]), None);
        assert_eq!(read(ss.replace("I019", "I999").as_bytes()), None);
        assert_eq!(read(ss.replace("I019", "I010").as_bytes()), None);
    }
}
