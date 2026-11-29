//! Persistence as PLAIN DATA IN AND OUT: the settings, the game's own options and the
//! per-difficulty high-score tables become (key, text) pairs under the `BrixInvaders.*` keys,
//! through the rules crate's functions, and come back from them. The actual store is a tiny seam,
//! [`GameStorage`]: the frontend implements it over the browser's local storage, guarding every
//! access. The game runs with a storage that always fails ([`NoStorage`]): it then starts from
//! the defaults and keeps nothing between visits.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use brixinvaders_rules::settings::{high_score_values, load_high_scores};
use brixinvaders_rules::{Difficulty, GameSettings, HighScoreTable};

/// THE SEAM to a key / value store (the browser's local storage in the sample).
pub trait GameStorage {
    /// The stored text of a key, or `None` (nothing stored, or the store cannot be read).
    fn read(&self, key: &str) -> Option<String>;

    /// Stores the text of a key; `false` when the store refused (full, blocked, unavailable).
    fn write(&mut self, key: &str, value: &str) -> bool;
}

/// A store that is never there: reads give nothing, writes fail. The game must (and does) run
/// with it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NoStorage;

impl GameStorage for NoStorage {
    fn read(&self, _key: &str) -> Option<String> {
        None
    }

    fn write(&mut self, _key: &str, _value: &str) -> bool {
        false
    }
}

/// A store in memory, SHARED between its clones (a test keeps one clone and reads what the game
/// wrote through the other). Writes can be made to fail.
#[derive(Clone, Debug, Default)]
pub struct MemoryStorage {
    inner: Rc<RefCell<MemoryInner>>,
}

#[derive(Debug, Default)]
struct MemoryInner {
    values: BTreeMap<String, String>,
    writes: u64,
    failing: bool,
}

impl MemoryStorage {
    /// An empty store.
    pub fn new() -> MemoryStorage {
        MemoryStorage::default()
    }

    /// A store holding some values.
    pub fn with_values<'a>(values: impl IntoIterator<Item = (&'a str, &'a str)>) -> MemoryStorage {
        let storage = MemoryStorage::new();
        for (k, v) in values {
            storage.inner.borrow_mut().values.insert(k.to_string(), v.to_string());
        }
        storage
    }

    /// The stored text of a key.
    pub fn get(&self, key: &str) -> Option<String> {
        self.inner.borrow().values.get(key).cloned()
    }

    /// Every stored key, sorted.
    pub fn keys(&self) -> Vec<String> {
        self.inner.borrow().values.keys().cloned().collect()
    }

    /// How many writes succeeded.
    pub fn write_count(&self) -> u64 {
        self.inner.borrow().writes
    }

    /// Makes every later write fail (true) or succeed again.
    pub fn set_failing(&self, failing: bool) {
        self.inner.borrow_mut().failing = failing;
    }
}

impl GameStorage for MemoryStorage {
    fn read(&self, key: &str) -> Option<String> {
        self.get(key)
    }

    fn write(&mut self, key: &str, value: &str) -> bool {
        let mut inner = self.inner.borrow_mut();
        if inner.failing {
            return false;
        }
        inner.values.insert(key.to_string(), value.to_string());
        inner.writes += 1;
        true
    }
}

/// The options this game keeps beyond the rules crate's [`GameSettings`] (the browser game's
/// additions).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GameOptions {
    /// Whether the gamepad rumbles on hits, bombs and a defeated boss (default on).
    pub rumble: bool,
}

impl Default for GameOptions {
    fn default() -> Self {
        GameOptions { rumble: true }
    }
}

impl GameOptions {
    /// The rumble option's key.
    pub const RUMBLE_KEY: &'static str = "BrixInvaders.Rumble";

    /// The options as (key, text) pairs.
    pub fn to_stored_values(&self) -> Vec<(String, String)> {
        vec![(Self::RUMBLE_KEY.to_string(), if self.rumble { "On" } else { "Off" }.to_string())]
    }

    /// Reads the options; anything missing or unreadable is the default.
    pub fn from_stored_values<F: Fn(&str) -> Option<String>>(read: F) -> GameOptions {
        let mut options = GameOptions::default();
        if let Some(text) = read(Self::RUMBLE_KEY) {
            match text.trim().to_ascii_lowercase().as_str() {
                "on" | "true" => options.rumble = true,
                "off" | "false" => options.rumble = false,
                _ => {}
            }
        }
        options
    }
}

/// Everything the game reads at start-up.
#[derive(Clone, Debug, PartialEq)]
pub struct StoredState {
    /// The settings.
    pub settings: GameSettings,
    /// The game's own options.
    pub options: GameOptions,
    /// The high-score tables.
    pub high_scores: HighScoreTable,
}

/// Reads the settings, options and high-score tables (defaults where nothing readable is stored).
pub fn load(storage: &dyn GameStorage) -> StoredState {
    StoredState {
        settings: GameSettings::from_stored_values(|k| storage.read(k)),
        options: GameOptions::from_stored_values(|k| storage.read(k)),
        high_scores: load_high_scores(|k| storage.read(k)),
    }
}

/// Stores the settings and options; returns how many writes failed.
pub fn save_settings(storage: &mut dyn GameStorage, settings: &GameSettings, options: &GameOptions) -> usize {
    settings
        .to_stored_values()
        .into_iter()
        .chain(options.to_stored_values())
        .filter(|(k, v)| !storage.write(k, v))
        .count()
}

/// Stores one difficulty's high-score table; `false` when the write failed.
pub fn save_high_scores(storage: &mut dyn GameStorage, table: &HighScoreTable, difficulty: Difficulty) -> bool {
    let (key, value) = high_score_values(table, difficulty);
    storage.write(&key, &value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use brixinvaders_rules::settings::storage_keys;

    #[test]
    fn nothing_stored_reads_as_the_defaults_and_no_storage_never_panics() {
        let mut none = NoStorage;
        let state = load(&none);
        assert_eq!(state.settings, GameSettings::default());
        assert_eq!(state.options, GameOptions::default());
        assert!(state.high_scores.entries_for(Difficulty::Pilot).is_empty());
        assert!(save_settings(&mut none, &state.settings, &state.options) > 0);
        assert!(!save_high_scores(&mut none, &state.high_scores, Difficulty::Ace));
    }

    #[test]
    fn settings_options_and_tables_round_trip_through_a_store() {
        let storage = MemoryStorage::new();
        let mut settings = GameSettings::default();
        settings.set_ship_shape(2);
        settings.set_music_volume(0.3);
        settings.record_sector_cleared(Difficulty::Ace, 4);
        let options = GameOptions { rumble: false };
        let mut table = HighScoreTable::new();
        table.insert(Difficulty::Ace, "JER", 48210, 4);
        let mut writer = storage.clone();
        assert_eq!(save_settings(&mut writer, &settings, &options), 0);
        assert!(save_high_scores(&mut writer, &table, Difficulty::Ace));
        let state = load(&storage);
        assert_eq!(state.settings, settings);
        assert_eq!(state.options, options);
        assert_eq!(state.high_scores.entries_for(Difficulty::Ace)[0].name(), "JER");
        assert_eq!(storage.get(GameOptions::RUMBLE_KEY).as_deref(), Some("Off"));
        assert_eq!(storage.get(&storage_keys::high_scores(Difficulty::Ace)).as_deref(), Some("[{\"Name\":\"JER\",\"Score\":48210,\"Sector\":4}]"));
    }

    #[test]
    fn bad_stored_text_reads_as_defaults_and_failing_writes_are_counted() {
        let storage = MemoryStorage::with_values([(GameOptions::RUMBLE_KEY, "maybe"), (storage_keys::SHIP_SHAPE, "x")]);
        let state = load(&storage);
        assert!(state.options.rumble);
        assert_eq!(state.settings.ship_shape(), 0);
        storage.set_failing(true);
        let mut writer = storage.clone();
        let failures = save_settings(&mut writer, &state.settings, &state.options);
        assert_eq!(failures, state.settings.to_stored_values().len() + 1);
        assert_eq!(storage.write_count(), 0);
    }
}
