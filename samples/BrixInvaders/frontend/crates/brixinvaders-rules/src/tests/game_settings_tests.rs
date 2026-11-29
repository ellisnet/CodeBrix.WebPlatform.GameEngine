//! The desktop `SettingsServiceTests` (the Game project's), for the parts that are pure data:
//! defaults, clamping, the stored form and the unlock rule. Opening and closing the desktop
//! settings store, and the music choices, have no counterpart here (storage is the game's; the
//! browser game has no music choices).

use std::collections::HashMap;

use crate::settings::{high_score_values, load_high_scores, storage_keys};
use crate::{Difficulty, GameSettings, GamepadProfile, HighScoreTable, InputDevice};

/// A stand-in for the game's storage.
#[derive(Default)]
struct Store(HashMap<String, String>);

impl Store {
    fn save(&mut self, values: Vec<(String, String)>) {
        self.0.extend(values);
    }

    fn read(&self) -> impl Fn(&str) -> Option<String> + '_ {
        |key| self.0.get(key).cloned()
    }
}

#[test]
fn the_storage_keys_are_namespaced() {
    assert_eq!(storage_keys::APP_NAME, "BrixInvaders");
    assert_eq!(storage_keys::high_scores(Difficulty::Pilot), "BrixInvaders.HighScores.Pilot");
    assert_eq!(storage_keys::highest_sector_cleared(Difficulty::Ace), "BrixInvaders.HighestSectorCleared.Ace");
    let settings = GameSettings::new();
    assert!(settings.to_stored_values().iter().all(|(key, _)| key.starts_with(storage_keys::KEY_PREFIX)));
}

#[test]
fn every_value_has_its_documented_default() {
    let settings = GameSettings::from_stored_values(|_| None);
    assert_eq!(settings, GameSettings::default());
    assert_eq!(settings.ship_shape(), 0);
    assert_eq!(settings.ship_colour(), 0);
    assert_eq!(settings.difficulty(), Difficulty::Pilot);
    assert_eq!(settings.master_volume(), 0.8);
    assert_eq!(settings.music_volume(), 0.6);
    assert_eq!(settings.effects_volume(), 0.8);
    assert_eq!(settings.gamepad_profile(), GamepadProfile::Classic);
    assert_eq!(settings.last_input_device(), InputDevice::Keyboard);
    assert_eq!(settings.last_name(), "AAA");
    assert_eq!(settings.highest_sector_cleared(Difficulty::Ace), 0);
    assert!(load_high_scores(|_| None).entries_for(Difficulty::Pilot).is_empty());
}

#[test]
fn every_value_round_trips_through_the_store() {
    let mut settings = GameSettings::new();
    settings.set_ship_shape(2);
    settings.set_ship_colour(3);
    settings.set_difficulty(Difficulty::Legend);
    settings.set_master_volume(0.3);
    settings.set_music_volume(0.1);
    settings.set_effects_volume(1.0);
    settings.set_gamepad_profile(GamepadProfile::Shoulder);
    settings.set_last_input_device(InputDevice::Gamepad);
    settings.set_last_name("jer");
    let mut store = Store::default();
    store.save(settings.to_stored_values());
    let loaded = GameSettings::from_stored_values(store.read());
    assert_eq!(loaded.ship_shape(), 2);
    assert_eq!(loaded.ship_colour(), 3);
    assert_eq!(loaded.difficulty(), Difficulty::Legend);
    assert_eq!(loaded.master_volume(), 0.3);
    assert_eq!(loaded.music_volume(), 0.1);
    assert_eq!(loaded.effects_volume(), 1.0);
    assert_eq!(loaded.gamepad_profile(), GamepadProfile::Shoulder);
    assert_eq!(loaded.last_input_device(), InputDevice::Gamepad);
    assert_eq!(loaded.last_name(), "JER");
    assert_eq!(loaded, settings);
}

#[test]
fn out_of_range_values_are_clamped() {
    let mut settings = GameSettings::new();
    settings.set_ship_shape(9);
    settings.set_ship_colour(-4);
    settings.set_master_volume(1.7);
    settings.set_music_volume(-2.0);
    assert_eq!(settings.ship_shape(), 2);
    assert_eq!(settings.ship_colour(), 0);
    assert_eq!(settings.master_volume(), 1.0);
    assert_eq!(settings.music_volume(), 0.0);
}

#[test]
fn high_scores_round_trip_per_difficulty_as_json() {
    let mut table = HighScoreTable::new();
    table.insert(Difficulty::Pilot, "JER", 48210, 4);
    table.insert(Difficulty::Pilot, "BOB", 900, 1);
    table.insert(Difficulty::Ace, "ACE", 12000, 2);
    let (key, json) = high_score_values(&table, Difficulty::Pilot);
    let mut store = Store::default();
    store.save(vec![(key.clone(), json.clone()), high_score_values(&table, Difficulty::Ace)]);
    let loaded = load_high_scores(store.read());
    assert_eq!(key, "BrixInvaders.HighScores.Pilot");
    assert_eq!(json, "[{\"Name\":\"JER\",\"Score\":48210,\"Sector\":4},{\"Name\":\"BOB\",\"Score\":900,\"Sector\":1}]");
    let pilot = loaded.entries_for(Difficulty::Pilot);
    assert_eq!(pilot.len(), 2);
    assert_eq!((pilot[0].name(), pilot[0].score(), pilot[0].sector()), ("JER", 48210, 4));
    assert_eq!(loaded.entries_for(Difficulty::Ace)[0].name(), "ACE");
    assert!(loaded.entries_for(Difficulty::Cadet).is_empty());
}

#[test]
fn reset_high_scores_clears_every_table() {
    let mut table = HighScoreTable::new();
    table.insert(Difficulty::Cadet, "ONE", 10, 1);
    table.insert(Difficulty::Legend, "TWO", 20, 1);
    let mut store = Store::default();
    store.save(Difficulty::ALL.iter().map(|level| high_score_values(&table, *level)).collect());
    table.clear_all();
    store.save(Difficulty::ALL.iter().map(|level| high_score_values(&table, *level)).collect());
    let loaded = load_high_scores(store.read());
    assert!(loaded.entries_for(Difficulty::Cadet).is_empty());
    assert!(loaded.entries_for(Difficulty::Legend).is_empty());
    assert_eq!(store.0[&storage_keys::high_scores(Difficulty::Cadet)], "[]");
}

#[test]
fn record_sector_cleared_only_ever_grows() {
    let mut settings = GameSettings::new();
    settings.record_sector_cleared(Difficulty::Ace, 3);
    settings.record_sector_cleared(Difficulty::Ace, 2);
    assert_eq!(settings.highest_sector_cleared(Difficulty::Ace), 3);
    assert_eq!(settings.highest_sector_cleared(Difficulty::Pilot), 0);
}

#[test]
fn unlocked_start_sector_is_one_past_the_best_cleared_up_to_five() {
    for (cleared, expected) in [(0, 1), (1, 2), (4, 5), (9, 5)] {
        let mut settings = GameSettings::new();
        settings.record_sector_cleared(Difficulty::Cadet, cleared);
        assert_eq!(settings.unlocked_start_sector(Difficulty::Cadet), expected, "cleared {cleared}");
    }
}

// Added.

#[test]
fn unreadable_stored_values_read_as_defaults_and_names_ignore_case() {
    let mut store = Store::default();
    store.save(vec![
        (storage_keys::SHIP_SHAPE.to_string(), "two".to_string()),
        (storage_keys::SHIP_COLOUR.to_string(), " 7 ".to_string()),
        (storage_keys::DIFFICULTY.to_string(), "ace".to_string()),
        (storage_keys::MASTER_VOLUME.to_string(), "loud".to_string()),
        (storage_keys::MUSIC_VOLUME.to_string(), "NaN".to_string()),
        (storage_keys::EFFECTS_VOLUME.to_string(), "0.456".to_string()),
        (storage_keys::GAMEPAD_PROFILE.to_string(), "SHOULDER".to_string()),
        (storage_keys::LAST_INPUT_DEVICE.to_string(), "touch".to_string()),
        (storage_keys::LAST_NAME.to_string(), "x".to_string()),
        (storage_keys::highest_sector_cleared(Difficulty::Legend), "-3".to_string()),
        (storage_keys::highest_sector_cleared(Difficulty::Ace), "4".to_string()),
    ]);
    let settings = GameSettings::from_stored_values(store.read());
    assert_eq!(settings.ship_shape(), 0);
    assert_eq!(settings.ship_colour(), 3);
    assert_eq!(settings.difficulty(), Difficulty::Ace);
    assert_eq!(settings.master_volume(), 0.8);
    assert_eq!(settings.music_volume(), 0.0);
    assert_eq!(settings.effects_volume(), 0.46);
    assert_eq!(settings.gamepad_profile(), GamepadProfile::Shoulder);
    assert_eq!(settings.last_input_device(), InputDevice::Touch);
    assert_eq!(settings.last_name(), "XAA");
    assert_eq!(settings.highest_sector_cleared(Difficulty::Legend), 0);
    assert_eq!(settings.unlocked_start_sector(Difficulty::Ace), 5);
}

#[test]
fn an_unknown_input_device_reads_as_the_keyboard() {
    assert_eq!(InputDevice::parse_or_keyboard("Joystick"), InputDevice::Keyboard);
    assert_eq!(InputDevice::parse_or_keyboard("GAMEPAD"), InputDevice::Gamepad);
    assert_eq!(GamepadProfile::parse("classic"), Some(GamepadProfile::Classic));
    assert_eq!(GamepadProfile::parse("Fancy"), None);
    assert_eq!(GamepadProfile::Classic.toggled(), GamepadProfile::Shoulder);
}

#[test]
fn malformed_stored_tables_read_as_empty_tables_for_that_difficulty_only() {
    let mut store = Store::default();
    store.save(vec![
        (storage_keys::high_scores(Difficulty::Cadet), "not json".to_string()),
        (storage_keys::high_scores(Difficulty::Pilot), "[{\"Name\":\"ok\",\"Score\":5,\"Sector\":1}]".to_string()),
    ]);
    let loaded = load_high_scores(store.read());
    assert!(loaded.entries_for(Difficulty::Cadet).is_empty());
    assert_eq!(loaded.entries_for(Difficulty::Pilot)[0].name(), "OKA");
}
