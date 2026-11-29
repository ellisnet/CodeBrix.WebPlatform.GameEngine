//! THE GAME'S STORAGE: the game crate's `GameStorage` seam over the browser's LOCAL STORAGE (the settings, the
//! game's own options and the per-difficulty high-score tables, under the `BrixInvaders.*` keys). The engine keeps
//! nothing; this sample keeps these in the browser.
//!
//! EVERY ACCESS IS GUARDED: a browser can refuse local storage (a private window, blocked site data, a full quota),
//! and reaching it then throws. A refused read is "nothing stored" (`None`), a refused write is `false`; the game
//! then starts from its defaults and keeps nothing between visits, and it says so once in its log. Nothing here
//! panics.

use brixinvaders_game::persistence::GameStorage;

/// The prefix of every key the game stores.
pub const KEY_PREFIX: &str = "BrixInvaders.";

/// The browser's local storage, reached afresh at every access.
#[derive(Clone, Copy, Debug, Default)]
pub struct LocalStorage;

impl LocalStorage {
    /// The page's local storage, or None when the browser refuses it (the call throws or answers null).
    fn storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok().flatten()
    }

    /// Whether the browser lets the page use local storage at all.
    pub fn is_available() -> bool {
        LocalStorage::storage().is_some()
    }

    /// The stored text of a key, read straight from the browser (the self-test's check).
    pub fn raw(key: &str) -> Option<String> {
        LocalStorage::storage()?.get_item(key).ok().flatten()
    }

    /// Every stored key that starts with [`KEY_PREFIX`].
    pub fn game_keys() -> Vec<String> {
        let Some(storage) = LocalStorage::storage() else { return Vec::new() };
        let count = storage.length().unwrap_or(0);
        let mut keys: Vec<String> = (0..count).filter_map(|i| storage.key(i).ok().flatten()).filter(|k| k.starts_with(KEY_PREFIX)).collect();
        keys.sort();
        keys
    }

    /// Removes every key of the game (the self-test starts from an empty store); returns how many went.
    pub fn clear_game_keys() -> usize {
        let Some(storage) = LocalStorage::storage() else { return 0 };
        LocalStorage::game_keys().into_iter().filter(|k| storage.remove_item(k).is_ok()).count()
    }
}

impl GameStorage for LocalStorage {
    fn read(&self, key: &str) -> Option<String> {
        LocalStorage::raw(key)
    }

    fn write(&mut self, key: &str, value: &str) -> bool {
        LocalStorage::storage().map(|s| s.set_item(key, value).is_ok()).unwrap_or(false)
    }
}
