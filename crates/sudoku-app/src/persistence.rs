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

/// The directory holding the saved games. The app uses the platform config
/// directory; tests point it at a temporary one.
struct Store {
    root: PathBuf,
}

impl Store {
    fn platform() -> Option<Self> {
        Some(Self {
            root: dirs::config_dir()?.join("sudoku"),
        })
    }

    fn current_path(&self) -> PathBuf {
        self.root.join("current-game.txt")
    }

    fn history_dir(&self) -> PathBuf {
        self.root.join("history")
    }

    fn legacy_path(&self) -> PathBuf {
        self.root.join("previous-game.txt")
    }

    fn save_current(&self, game: Option<&Game>) {
        match game {
            Some(game) => write(self.current_path(), game),
            None => {
                let _ = std::fs::remove_file(self.current_path());
            }
        }
    }

    fn load_current(&self) -> Option<Game> {
        Game::from_save(&std::fs::read_to_string(self.current_path()).ok()?)
    }

    fn save_history_entry(&self, game: &Game) {
        write(self.history_dir().join(format!("{}.txt", game.id)), game);
    }

    fn remove_history_entry(&self, id: u64) {
        let _ = std::fs::remove_file(self.history_dir().join(format!("{id}.txt")));
    }

    fn load_history(&self, migrate: bool) -> Vec<Game> {
        let mut games: Vec<Game> = std::fs::read_dir(self.history_dir())
            .into_iter()
            .flatten()
            .filter_map(|entry| std::fs::read_to_string(entry.ok()?.path()).ok())
            .filter_map(|text| Game::from_save(&text))
            .collect();
        let old = self.legacy_path();
        if let Some(game) = std::fs::read_to_string(&old).ok().and_then(|t| Game::from_save(&t)) {
            if migrate {
                self.save_history_entry(&game);
                let _ = std::fs::remove_file(old);
            }
            games.push(game);
        }
        games.sort_by_key(|g| std::cmp::Reverse(g.last_played));
        games
    }
}

fn write(path: PathBuf, game: &Game) {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(path, game.to_save());
}

/// Saves the game being played, or removes the file when there is none.
pub fn save_current(game: Option<&Game>) {
    if let Some(store) = Store::platform() {
        store.save_current(game);
    }
}

pub fn load_current() -> Option<Game> {
    Store::platform()?.load_current()
}

/// Saves one game of the history.
pub fn save_history_entry(game: &Game) {
    if let Some(store) = Store::platform() {
        store.save_history_entry(game);
    }
}

/// Deletes one game of the history.
pub fn remove_history_entry(id: u64) {
    if let Some(store) = Store::platform() {
        store.remove_history_entry(id);
    }
}

/// Every saved past game, most recently played first. The single
/// "previous game" of older versions joins the history (moved into it on
/// disk when `migrate` is set).
pub fn load_history(migrate: bool) -> Vec<Game> {
    Store::platform().map(|s| s.load_history(migrate)).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use sudoku_core::Grid;

    const PUZZLE: &str = "53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79";

    /// A store in a fresh temporary directory, removed afterwards.
    struct TempStore(Store);

    impl TempStore {
        fn new() -> Self {
            use std::sync::atomic::{AtomicU32, Ordering};
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let root = std::env::temp_dir().join(format!(
                "sudoku-persistence-test-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            let _ = std::fs::remove_dir_all(&root);
            Self(Store { root })
        }
    }

    impl Drop for TempStore {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0.root);
        }
    }

    fn game(played: u64) -> Game {
        let mut g = Game::new(Grid::parse(PUZZLE).unwrap());
        g.set_value(2, 4);
        g.last_played = played;
        g
    }

    /// A save written before ids and play times existed.
    fn legacy_save(game: &Game) -> String {
        game.to_save()
            .lines()
            .filter(|l| !l.starts_with("id=") && !l.starts_with("played="))
            .map(|l| format!("{l}\n"))
            .collect()
    }

    fn history_files(store: &Store) -> usize {
        std::fs::read_dir(store.history_dir()).map_or(0, |d| d.count())
    }

    #[test]
    fn current_game_roundtrip_and_removal() {
        let store = TempStore::new();
        let store = &store.0;
        assert!(store.load_current().is_none(), "nothing saved yet");
        let g = game(10);
        store.save_current(Some(&g));
        let loaded = store.load_current().expect("saved game loads");
        assert_eq!(loaded.to_save(), g.to_save());
        store.save_current(None);
        assert!(!store.current_path().exists());
        assert!(store.load_current().is_none());
        // Removing twice is harmless.
        store.save_current(None);
    }

    #[test]
    fn history_entries_sort_by_last_played_and_can_be_removed() {
        let store = TempStore::new();
        let store = &store.0;
        assert!(store.load_history(false).is_empty());
        let (old, new, mid) = (game(100), game(300), game(200));
        for g in [&old, &new, &mid] {
            store.save_history_entry(g);
        }
        let ids: Vec<u64> = store.load_history(false).iter().map(|g| g.id).collect();
        assert_eq!(ids, vec![new.id, mid.id, old.id]);
        // Saving again replaces the entry instead of duplicating it.
        store.save_history_entry(&mid);
        assert_eq!(store.load_history(false).len(), 3);
        store.remove_history_entry(mid.id);
        let ids: Vec<u64> = store.load_history(false).iter().map(|g| g.id).collect();
        assert_eq!(ids, vec![new.id, old.id]);
    }

    #[test]
    fn legacy_previous_game_is_read_without_migration() {
        let store = TempStore::new();
        let store = &store.0;
        std::fs::create_dir_all(&store.root).unwrap();
        std::fs::write(store.legacy_path(), legacy_save(&game(0))).unwrap();
        let games = store.load_history(false);
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].grid().value(2), 4);
        assert!(store.legacy_path().exists(), "read-only load keeps the old file");
        assert_eq!(history_files(store), 0, "and writes nothing");
    }

    #[test]
    fn legacy_previous_game_migrates_into_history() {
        let store = TempStore::new();
        let store = &store.0;
        store.save_history_entry(&game(500));
        std::fs::write(store.legacy_path(), legacy_save(&game(0))).unwrap();
        let games = store.load_history(true);
        assert_eq!(games.len(), 2);
        assert!(!store.legacy_path().exists(), "old file removed");
        assert_eq!(history_files(store), 2, "moved into history/");
        // The next launch finds it once, with the same id.
        let again = store.load_history(true);
        let mut ids: Vec<u64> = again.iter().map(|g| g.id).collect();
        let mut first: Vec<u64> = games.iter().map(|g| g.id).collect();
        ids.sort_unstable();
        first.sort_unstable();
        assert_eq!(ids, first);
    }

    #[test]
    fn unreadable_files_are_skipped() {
        let store = TempStore::new();
        let store = &store.0;
        let good = game(42);
        store.save_history_entry(&good);
        let dir = store.history_dir();
        std::fs::write(dir.join("garbage.txt"), "not a game").unwrap();
        std::fs::write(dir.join("empty.txt"), "").unwrap();
        // Cut off before the values line: unusable.
        let save = good.to_save();
        let cut = save.find("values=").unwrap();
        std::fs::write(dir.join("truncated.txt"), &save[..cut]).unwrap();
        // Not UTF-8.
        std::fs::write(dir.join("binary.txt"), [0xff, 0xfe, 0x00]).unwrap();
        let games = store.load_history(false);
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].id, good.id);

        std::fs::write(store.current_path(), "puzzle=123").unwrap();
        assert!(store.load_current().is_none());
        std::fs::write(store.legacy_path(), "garbage").unwrap();
        assert_eq!(store.load_history(true).len(), 1);
        assert!(store.legacy_path().exists(), "an unreadable old file is left alone");
    }

    /// A save cut off inside the candidate list still restores the puzzle
    /// and the placed values; candidates fall back to the logical ones.
    #[test]
    fn truncated_candidates_fall_back_to_logical_candidates() {
        let g = game(1);
        let save = g.to_save();
        let start = save.find("candidates=").unwrap();
        let truncated = format!("{}\n", &save[..start + 40]);
        let restored = Game::from_save(&truncated).expect("still loads");
        assert_eq!(restored.grid().values(), g.grid().values());
        assert_eq!(restored.grid().candidates(3), g.grid().candidates(3));
    }
}
