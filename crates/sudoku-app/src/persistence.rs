//! Saving games between launches: the game being played and the history
//! of earlier games.
//!
//! Files live next to the settings (see [`crate::settings`]): the current
//! game in `current-game.txt`, each past game in `history/<id>.txt`. A
//! missing or unreadable file simply means "no saved game".

use crate::game::Game;
use std::path::PathBuf;

/// How many past games are kept.
pub const HISTORY_LIMIT: usize = 40;

fn dir() -> Option<PathBuf> {
    Some(dirs::config_dir()?.join("sudoku"))
}

fn current_path() -> Option<PathBuf> {
    Some(dir()?.join("current-game.txt"))
}

fn history_dir() -> Option<PathBuf> {
    Some(dir()?.join("history"))
}

fn write(path: PathBuf, game: &Game) {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(path, game.to_save());
}

/// Saves the game being played, or removes the file when there is none.
pub fn save_current(game: Option<&Game>) {
    let Some(path) = current_path() else { return };
    match game {
        Some(game) => write(path, game),
        None => {
            let _ = std::fs::remove_file(path);
        }
    }
}

pub fn load_current() -> Option<Game> {
    Game::from_save(&std::fs::read_to_string(current_path()?).ok()?)
}

/// Saves one game of the history.
pub fn save_history_entry(game: &Game) {
    if let Some(dir) = history_dir() {
        write(dir.join(format!("{}.txt", game.id)), game);
    }
}

/// Deletes one game of the history.
pub fn remove_history_entry(id: u64) {
    if let Some(dir) = history_dir() {
        let _ = std::fs::remove_file(dir.join(format!("{id}.txt")));
    }
}

/// Every saved past game, most recently played first. The single
/// "previous game" of older versions joins the history (moved into it on
/// disk when `migrate` is set).
pub fn load_history(migrate: bool) -> Vec<Game> {
    let mut games: Vec<Game> = history_dir()
        .and_then(|dir| std::fs::read_dir(dir).ok())
        .into_iter()
        .flatten()
        .filter_map(|entry| std::fs::read_to_string(entry.ok()?.path()).ok())
        .filter_map(|text| Game::from_save(&text))
        .collect();
    if let Some(old) = dir().map(|d| d.join("previous-game.txt"))
        && let Some(game) = std::fs::read_to_string(&old).ok().and_then(|t| Game::from_save(&t))
    {
        if migrate {
            save_history_entry(&game);
            let _ = std::fs::remove_file(old);
        }
        games.push(game);
    }
    games.sort_by_key(|g| std::cmp::Reverse(g.last_played));
    games
}
