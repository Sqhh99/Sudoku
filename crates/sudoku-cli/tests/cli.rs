//! Runs the program the way a user does.

use std::io::Write;
use std::process::{Command, Output, Stdio};

const EASY: &str = "53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79";
const HARD: &str = "4.....8.5.3..........7......2.....6.....8.4......1.......6.3.7.5..2.....1.4......";

fn run_with_input(args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_sudoku-cli"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Programs that fail early do not read their input.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    child.wait_with_output().unwrap()
}

/// The output of a successful run.
fn output(args: &[&str], input: &str) -> String {
    let out = run_with_input(args, input);
    let error = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{args:?}: {error}");
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn solves_and_rates() {
    let out = output(&["solve", "--solution", "--stats", EASY], "");
    assert!(out.starts_with(&format!("{EASY} # Easy (")), "{out}");
    assert!(out.contains("534678912672195348198342567859761423426853791713924856961537284287419635345286179"));
    assert!(out.contains("Puzzles: 1, solved: 1"), "{out}");
}

#[test]
fn prints_chosen_steps_with_their_position() {
    let args = ["solve", "--technique", "naked-single", "--grids", "library", EASY];
    let out = output(&args, "");
    assert!(out.contains("\n:0003:"), "{out}");
    assert!(!out.contains("Full House:"), "{out}");
}

#[test]
fn collections_are_filtered_and_sorted() {
    let collection = format!("# two puzzles\n{HARD} # second\n{EASY} # first\n");
    let sorted = output(&["sort"], &collection);
    assert_eq!(sorted, format!("{EASY} # first\n{HARD} # second\n"));
    let easy = output(&["filter", "--level", "easy", "-f", "-"], &collection);
    assert_eq!(easy, format!("{EASY} # first\n"));
    let without = output(
        &["filter", "--with", "nakedsingle=1..", "--max-score", "300"],
        &collection,
    );
    assert_eq!(without, format!("{EASY} # first\n"));
}

#[test]
fn generates_what_was_asked_for() {
    let out = output(
        &["generate", "medium", "-n", "2", "--with", "lockedcandidatespointing"],
        "",
    );
    assert_eq!(out.lines().filter(|l| l.contains(" # Medium (")).count(), 2, "{out}");
}

#[test]
fn generates_layouts_and_training_puzzles() {
    let pattern = "x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x.x";
    let out = output(&["generate", "easy", "--pattern", pattern], "");
    let marks: String = out.chars().take(81).map(|c| if c == '.' { '.' } else { 'x' }).collect();
    assert_eq!(marks, pattern);
    let out = output(&["generate", "--train", "x-wing", "--symmetry", "diagonal"], "");
    let path = output(&["solve", "--path", &out[..81]], "");
    assert!(path.contains("X-Wing:"), "{path}");
    assert!(
        !run_with_input(&["generate", "--pattern", &"x".repeat(12)], "")
            .status
            .success()
    );
}

#[test]
fn finds_backdoors() {
    assert!(output(&["backdoors", HARD], "").contains("r1c6=9, r2c7=9"));
}

#[test]
fn converts() {
    let library = output(&["convert", "--to", "library", EASY], "");
    assert_eq!(library, format!(":0000:x:{EASY}:::\n"));
    assert_eq!(output(&["convert"], &library), format!("{EASY}\n"));
}

#[test]
fn checks_a_library_of_steps() {
    // A full house, the same as a step that must not be found, and garbage.
    let grid = ".34678912672195348198342567859761423426853791713924856961537284287419635345286179";
    let pass = format!(":0000:5:{grid}:::511:\n");
    assert!(output(&["test", "-"], &pass).starts_with("1 passed, 0 failed, 0 ignored"));
    let fail = format!("{pass}:0000-x:5:{grid}:::511:\nnonsense\n");
    let out = run_with_input(&["test", "-"], &fail);
    assert!(!out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("line 2") && text.contains("1 passed, 1 failed, 1 ignored"),
        "{text}"
    );
}

#[test]
fn a_profile_changes_the_rating() {
    let path = std::env::temp_dir().join(format!("sudoku-cli-test-{}.txt", std::process::id()));
    std::fs::write(&path, "solver.technique.NakedSingle=solve+list,extreme,14\n").unwrap();
    let out = output(&["--config", path.to_str().unwrap(), "solve", EASY], "");
    std::fs::remove_file(&path).unwrap();
    assert!(out.contains("# Extreme ("), "{out}");
}

#[test]
fn errors_are_reported() {
    for args in [
        &["solve", "12"][..],
        &["solve", "-f", "/does/not/exist"],
        &["filter", "--with", "wing"],
    ] {
        let out = run_with_input(args, "");
        assert!(!out.status.success() && !out.stderr.is_empty(), "{args:?}");
    }
}

#[test]
fn writes_pictures_and_documents() {
    let folder = std::env::temp_dir().join(format!("sudoku-cli-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = |name: &str| folder.join(name).to_str().unwrap().to_string();

    let (png, pdf) = (path("board.png"), path("booklet.pdf"));
    output(&["picture", "--step", "--size", "200", "-o", &png, HARD], "");
    assert!(std::fs::read(&png).unwrap().starts_with(b"\x89PNG"));
    output(&["print", "--fold", "-o", &pdf, EASY, HARD], "");
    assert!(std::fs::read(&pdf).unwrap().starts_with(b"%PDF-"));
    assert!(
        !run_with_input(&["picture", "-o", &png, EASY, HARD], "")
            .status
            .success()
    );
    std::fs::remove_dir_all(&folder).unwrap();
}
