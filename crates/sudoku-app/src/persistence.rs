//! Saving the current and previous game between launches.
//!
//! Files live next to the settings (see [`crate::settings`]); a missing or
//! unreadable file simply means "no saved game".

use crate::game::Game;
use std::path::PathBuf;

#[derive(Clone, Copy)]
pub enum Slot {
    /// The game being played.
    Current,
    /// The game set aside when a new one was started.
    Previous,
}

fn path(slot: Slot) -> Option<PathBuf> {
    let name = match slot {
        Slot::Current => "current-game.txt",
        Slot::Previous => "previous-game.txt",
    };
    Some(dirs::config_dir()?.join("sudoku").join(name))
}

pub fn save(slot: Slot, game: Option<&Game>) {
    let Some(path) = path(slot) else { return };
    match game {
        Some(game) => {
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(path, game.to_save());
        }
        None => {
            let _ = std::fs::remove_file(path);
        }
    }
}

pub fn load(slot: Slot) -> Option<Game> {
    let text = std::fs::read_to_string(path(slot)?).ok()?;
    Game::from_save(&text)
}
