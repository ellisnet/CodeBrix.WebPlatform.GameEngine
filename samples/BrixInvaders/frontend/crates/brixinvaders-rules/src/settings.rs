//! The settings rows and the stored preferences, as pure data and functions.
//!
//! - [`SettingsMenu`]: what each row of the settings screen means (the screen machine only moves
//!   the cursor and reports left / right / confirm on a row).
//! - [`GameSettings`]: every preference and record the game keeps between visits, with the
//!   documented defaults and the clamping rules, and its conversion to and from stored text
//!   values under the `BrixInvaders.*` keys of [`storage_keys`].
//! - [`high_scores_to_json`] / [`high_scores_from_json`] and [`load_high_scores`] /
//!   [`high_score_values`]: the stored JSON form of the per-difficulty high-score tables.
//!
//! Reading and writing the browser's storage is the game's job: this module only turns values
//! into text and text back into values, and never fails on bad text.
//!
//! The desktop game's two music rows (music model and instrument library) do not exist here: the
//! browser game plays pre-rendered music, so there is nothing to choose.

use std::fmt;

use crate::difficulty::Difficulty;
use crate::scoring::{HighScoreEntry, HighScoreTable};
use crate::screens::NameEntry;
use crate::sectors::sector_rules;
use crate::simulation::GameSetup;

/// The two gamepad binding presets offered on the settings screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum GamepadProfile {
    /// A fires, B drops a bomb (the default).
    #[default]
    Classic = 0,
    /// The right shoulder fires, the left shoulder drops a bomb; A and B stay confirm and back.
    Shoulder = 1,
}

impl GamepadProfile {
    /// The stored name: "Classic" or "Shoulder".
    pub fn name(self) -> &'static str {
        match self {
            GamepadProfile::Classic => "Classic",
            GamepadProfile::Shoulder => "Shoulder",
        }
    }

    /// Parses a stored name in any letter case; anything else is `None`.
    pub fn parse(text: &str) -> Option<GamepadProfile> {
        let text = text.trim();
        [GamepadProfile::Classic, GamepadProfile::Shoulder]
            .into_iter()
            .find(|profile| profile.name().eq_ignore_ascii_case(text))
    }

    /// The other profile.
    pub fn toggled(self) -> GamepadProfile {
        match self {
            GamepadProfile::Classic => GamepadProfile::Shoulder,
            GamepadProfile::Shoulder => GamepadProfile::Classic,
        }
    }
}

impl fmt::Display for GamepadProfile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The kind of device that produced the last input (on-screen prompts follow it).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum InputDevice {
    /// Keyboard and mouse (the default).
    #[default]
    Keyboard = 0,
    /// A gamepad.
    Gamepad = 1,
    /// A touch screen (the on-screen controls).
    Touch = 2,
}

impl InputDevice {
    /// The stored name: "Keyboard", "Gamepad" or "Touch".
    pub fn name(self) -> &'static str {
        match self {
            InputDevice::Keyboard => "Keyboard",
            InputDevice::Gamepad => "Gamepad",
            InputDevice::Touch => "Touch",
        }
    }

    /// Reads a stored name in any letter case; anything unknown reads as
    /// [`InputDevice::Keyboard`].
    pub fn parse_or_keyboard(text: &str) -> InputDevice {
        let text = text.trim();
        [InputDevice::Gamepad, InputDevice::Touch]
            .into_iter()
            .find(|device| device.name().eq_ignore_ascii_case(text))
            .unwrap_or(InputDevice::Keyboard)
    }
}

impl fmt::Display for InputDevice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The stored keys. Every key is namespaced `BrixInvaders.*`.
pub mod storage_keys {
    use crate::difficulty::Difficulty;

    /// The application name the values are kept under.
    pub const APP_NAME: &str = "BrixInvaders";

    /// The prefix of every key.
    pub const KEY_PREFIX: &str = "BrixInvaders.";

    /// The chosen ship shape, 0..2.
    pub const SHIP_SHAPE: &str = "BrixInvaders.ShipShape";

    /// The chosen ship colour, 0..3.
    pub const SHIP_COLOUR: &str = "BrixInvaders.ShipColour";

    /// The default difficulty name.
    pub const DIFFICULTY: &str = "BrixInvaders.Difficulty";

    /// The master volume, 0..1.
    pub const MASTER_VOLUME: &str = "BrixInvaders.MasterVolume";

    /// The music volume, 0..1.
    pub const MUSIC_VOLUME: &str = "BrixInvaders.MusicVolume";

    /// The effects volume, 0..1.
    pub const EFFECTS_VOLUME: &str = "BrixInvaders.EffectsVolume";

    /// The gamepad binding profile name.
    pub const GAMEPAD_PROFILE: &str = "BrixInvaders.GamepadProfile";

    /// The device that produced the last input.
    pub const LAST_INPUT_DEVICE: &str = "BrixInvaders.LastInputDevice";

    /// The last name entered on a high-score table.
    pub const LAST_NAME: &str = "BrixInvaders.LastName";

    /// The prefix of the per-difficulty high-score tables (`BrixInvaders.HighScores.Pilot`).
    pub const HIGH_SCORES_PREFIX: &str = "BrixInvaders.HighScores.";

    /// The prefix of the per-difficulty highest sector cleared
    /// (`BrixInvaders.HighestSectorCleared.Ace`).
    pub const HIGHEST_SECTOR_CLEARED_PREFIX: &str = "BrixInvaders.HighestSectorCleared.";

    /// The key of one difficulty's high-score table.
    pub fn high_scores(difficulty: Difficulty) -> String {
        format!("{HIGH_SCORES_PREFIX}{}", difficulty.name())
    }

    /// The key of one difficulty's highest sector cleared.
    pub fn highest_sector_cleared(difficulty: Difficulty) -> String {
        format!("{HIGHEST_SECTOR_CLEARED_PREFIX}{}", difficulty.name())
    }
}

/// Every preference and record the game keeps between visits (except the high-score tables,
/// which are a [`HighScoreTable`]), with the documented defaults. The setters clamp and
/// normalise exactly as the stored values are read back, so a value is always valid.
#[derive(Clone, Debug, PartialEq)]
pub struct GameSettings {
    ship_shape: i32,
    ship_colour: i32,
    difficulty: Difficulty,
    master_volume: f64,
    music_volume: f64,
    effects_volume: f64,
    gamepad_profile: GamepadProfile,
    last_input_device: InputDevice,
    last_name: String,
    highest_sector_cleared: [i32; 4],
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            ship_shape: 0,
            ship_colour: 0,
            difficulty: Difficulty::Pilot,
            master_volume: Self::DEFAULT_MASTER_VOLUME,
            music_volume: Self::DEFAULT_MUSIC_VOLUME,
            effects_volume: Self::DEFAULT_EFFECTS_VOLUME,
            gamepad_profile: GamepadProfile::Classic,
            last_input_device: InputDevice::Keyboard,
            last_name: Self::DEFAULT_LAST_NAME.to_string(),
            highest_sector_cleared: [0; 4],
        }
    }
}

impl GameSettings {
    /// Default master volume.
    pub const DEFAULT_MASTER_VOLUME: f64 = 0.8;

    /// Default music volume.
    pub const DEFAULT_MUSIC_VOLUME: f64 = 0.6;

    /// Default effects volume.
    pub const DEFAULT_EFFECTS_VOLUME: f64 = 0.8;

    /// Default last name.
    pub const DEFAULT_LAST_NAME: &'static str = "AAA";

    /// Settings with every documented default.
    pub fn new() -> Self {
        Self::default()
    }

    /// The chosen ship shape, 0..2 (default 0).
    pub fn ship_shape(&self) -> i32 {
        self.ship_shape
    }

    /// Sets the ship shape (clamped to 0..2).
    pub fn set_ship_shape(&mut self, value: i32) {
        self.ship_shape = value.clamp(0, GameSetup::SHIP_SHAPE_COUNT - 1);
    }

    /// The chosen ship colour, 0..3 (default 0).
    pub fn ship_colour(&self) -> i32 {
        self.ship_colour
    }

    /// Sets the ship colour (clamped to 0..3).
    pub fn set_ship_colour(&mut self, value: i32) {
        self.ship_colour = value.clamp(0, GameSetup::SHIP_COLOUR_COUNT - 1);
    }

    /// The default difficulty (default Pilot).
    pub fn difficulty(&self) -> Difficulty {
        self.difficulty
    }

    /// Sets the default difficulty.
    pub fn set_difficulty(&mut self, value: Difficulty) {
        self.difficulty = value;
    }

    /// The master volume, 0..1 (default 0.8).
    pub fn master_volume(&self) -> f64 {
        self.master_volume
    }

    /// Sets the master volume (clamped to 0..1, NaN reads as 0, rounded to two decimals).
    pub fn set_master_volume(&mut self, value: f64) {
        self.master_volume = round_volume(value);
    }

    /// The music volume, 0..1 (default 0.6).
    pub fn music_volume(&self) -> f64 {
        self.music_volume
    }

    /// Sets the music volume (clamped to 0..1, NaN reads as 0, rounded to two decimals).
    pub fn set_music_volume(&mut self, value: f64) {
        self.music_volume = round_volume(value);
    }

    /// The effects volume, 0..1 (default 0.8).
    pub fn effects_volume(&self) -> f64 {
        self.effects_volume
    }

    /// Sets the effects volume (clamped to 0..1, NaN reads as 0, rounded to two decimals).
    pub fn set_effects_volume(&mut self, value: f64) {
        self.effects_volume = round_volume(value);
    }

    /// The gamepad binding profile (default Classic).
    pub fn gamepad_profile(&self) -> GamepadProfile {
        self.gamepad_profile
    }

    /// Sets the gamepad binding profile.
    pub fn set_gamepad_profile(&mut self, value: GamepadProfile) {
        self.gamepad_profile = value;
    }

    /// The device that produced the last input (default Keyboard).
    pub fn last_input_device(&self) -> InputDevice {
        self.last_input_device
    }

    /// Sets the device that produced the last input.
    pub fn set_last_input_device(&mut self, value: InputDevice) {
        self.last_input_device = value;
    }

    /// The last name entered on a high-score table (default "AAA").
    pub fn last_name(&self) -> &str {
        &self.last_name
    }

    /// Sets the last name (normalised by [`NameEntry::normalize`]).
    pub fn set_last_name(&mut self, value: &str) {
        self.last_name = NameEntry::normalize(value);
    }

    /// The highest sector cleared on a difficulty (0 = none).
    pub fn highest_sector_cleared(&self, difficulty: Difficulty) -> i32 {
        self.highest_sector_cleared[difficulty.index()]
    }

    /// Records a cleared sector; the value only ever grows.
    pub fn record_sector_cleared(&mut self, difficulty: Difficulty, sector: i32) {
        let slot = &mut self.highest_sector_cleared[difficulty.index()];
        *slot = (*slot).max(sector);
    }

    /// The start sector unlocked on a difficulty: min(highest cleared + 1, 5). This is the value
    /// to hand to [`crate::ScreenStateMachine::set_unlocked_sector`].
    pub fn unlocked_start_sector(&self, difficulty: Difficulty) -> i32 {
        (self.highest_sector_cleared(difficulty) + 1).min(sector_rules::SECTORS_PER_LOOP)
    }

    /// Every value as (key, text) pairs, ready to store (the high-score tables are separate:
    /// [`high_score_values`]).
    pub fn to_stored_values(&self) -> Vec<(String, String)> {
        let mut values = vec![
            (storage_keys::SHIP_SHAPE.to_string(), self.ship_shape.to_string()),
            (storage_keys::SHIP_COLOUR.to_string(), self.ship_colour.to_string()),
            (storage_keys::DIFFICULTY.to_string(), self.difficulty.name().to_string()),
            (storage_keys::MASTER_VOLUME.to_string(), self.master_volume.to_string()),
            (storage_keys::MUSIC_VOLUME.to_string(), self.music_volume.to_string()),
            (storage_keys::EFFECTS_VOLUME.to_string(), self.effects_volume.to_string()),
            (storage_keys::GAMEPAD_PROFILE.to_string(), self.gamepad_profile.name().to_string()),
            (storage_keys::LAST_INPUT_DEVICE.to_string(), self.last_input_device.name().to_string()),
            (storage_keys::LAST_NAME.to_string(), self.last_name.clone()),
        ];
        for level in Difficulty::ALL {
            values.push((storage_keys::highest_sector_cleared(level), self.highest_sector_cleared(level).to_string()));
        }
        values
    }

    /// Reads every value through `read` (key -> stored text, or `None` when nothing is stored).
    /// A missing or unreadable value reads as its default; out-of-range values are clamped as
    /// the setters clamp.
    pub fn from_stored_values<F>(read: F) -> GameSettings
    where
        F: Fn(&str) -> Option<String>,
    {
        let mut settings = GameSettings::default();
        let int = |key: &str| read(key).and_then(|text| text.trim().parse::<i32>().ok());
        let real = |key: &str| read(key).and_then(|text| text.trim().parse::<f64>().ok());
        if let Some(value) = int(storage_keys::SHIP_SHAPE) {
            settings.set_ship_shape(value);
        }
        if let Some(value) = int(storage_keys::SHIP_COLOUR) {
            settings.set_ship_colour(value);
        }
        if let Some(value) = read(storage_keys::DIFFICULTY).and_then(|text| Difficulty::parse_ignore_case(&text)) {
            settings.set_difficulty(value);
        }
        if let Some(value) = real(storage_keys::MASTER_VOLUME) {
            settings.set_master_volume(value);
        }
        if let Some(value) = real(storage_keys::MUSIC_VOLUME) {
            settings.set_music_volume(value);
        }
        if let Some(value) = real(storage_keys::EFFECTS_VOLUME) {
            settings.set_effects_volume(value);
        }
        if let Some(value) = read(storage_keys::GAMEPAD_PROFILE).and_then(|text| GamepadProfile::parse(&text)) {
            settings.set_gamepad_profile(value);
        }
        if let Some(text) = read(storage_keys::LAST_INPUT_DEVICE) {
            settings.set_last_input_device(InputDevice::parse_or_keyboard(&text));
        }
        if let Some(text) = read(storage_keys::LAST_NAME) {
            settings.set_last_name(&text);
        }
        for level in Difficulty::ALL {
            if let Some(value) = int(&storage_keys::highest_sector_cleared(level)) {
                settings.highest_sector_cleared[level.index()] = value.max(0);
            }
        }
        settings
    }
}

fn round_volume(value: f64) -> f64 {
    let clamped = if value.is_nan() { 0.0 } else { value.clamp(0.0, 1.0) };
    (clamped * 100.0).round_ties_even() / 100.0
}

/// What a settings-screen action changed, so the game knows what to apply again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SettingsChange {
    /// Nothing changed.
    None = 0,
    /// A volume changed.
    Volumes = 1,
    /// The gamepad profile changed.
    GamepadProfile = 3,
    /// The default ship or difficulty changed.
    Defaults = 4,
    /// "Reset high scores" is armed: the next confirm clears them.
    ResetArmed = 5,
    /// The high-score tables were cleared.
    HighScoresReset = 6,
}

const LABELS: [&str; 7] = [
    "Master volume",
    "Music volume",
    "Effects volume",
    "Gamepad buttons",
    "Default ship",
    "Default difficulty",
    "Reset high scores",
];

/// The ship colour names, as the Kenney player-ship frames spell them.
const SHIP_COLOURS: [&str; 4] = ["blue", "green", "orange", "red"];

/// The meaning of the settings screen's rows: the screen machine only moves the cursor and
/// reports left / right / confirm on a row; this changes the value and says what changed. It
/// keeps only the two-step "reset high scores" state of its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SettingsMenu {
    reset_armed: bool,
    reset_done: bool,
}

impl SettingsMenu {
    /// Row: master volume.
    pub const MASTER_VOLUME_ROW: i32 = 0;
    /// Row: music volume.
    pub const MUSIC_VOLUME_ROW: i32 = 1;
    /// Row: effects volume.
    pub const EFFECTS_VOLUME_ROW: i32 = 2;
    /// Row: gamepad profile.
    pub const GAMEPAD_PROFILE_ROW: i32 = 3;
    /// Row: default ship.
    pub const DEFAULT_SHIP_ROW: i32 = 4;
    /// Row: default difficulty.
    pub const DEFAULT_DIFFICULTY_ROW: i32 = 5;
    /// Row: reset high scores.
    pub const RESET_HIGH_SCORES_ROW: i32 = 6;
    /// The number of rows.
    pub const ROW_COUNT: i32 = 7;
    /// One volume step.
    pub const VOLUME_STEP: f64 = 0.1;

    /// A menu with the reset disarmed.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether "reset high scores" is armed (the next confirm on that row clears the tables).
    pub fn reset_armed(&self) -> bool {
        self.reset_armed
    }

    /// Whether the tables were cleared since the settings screen opened.
    pub fn reset_done(&self) -> bool {
        self.reset_done
    }

    /// The label of a row (clamped to the rows).
    pub fn label_of(row: i32) -> &'static str {
        LABELS[row.clamp(0, Self::ROW_COUNT - 1) as usize]
    }

    /// The name of a ship choice ("Ship 2 - orange").
    pub fn ship_name(shape: i32, colour: i32) -> String {
        format!("Ship {} - {}", shape + 1, SHIP_COLOURS[colour.clamp(0, 3) as usize])
    }

    /// The binding summary of a gamepad profile.
    pub fn profile_name(profile: GamepadProfile) -> &'static str {
        match profile {
            GamepadProfile::Classic => "Classic - A fire, B bomb",
            GamepadProfile::Shoulder => "Shoulder - RB fire, LB bomb",
        }
    }

    /// The value shown on a row.
    pub fn value_of(&self, row: i32, settings: &GameSettings) -> String {
        match row {
            Self::MASTER_VOLUME_ROW => percent(settings.master_volume),
            Self::MUSIC_VOLUME_ROW => percent(settings.music_volume),
            Self::EFFECTS_VOLUME_ROW => percent(settings.effects_volume),
            Self::GAMEPAD_PROFILE_ROW => Self::profile_name(settings.gamepad_profile).to_string(),
            Self::DEFAULT_SHIP_ROW => Self::ship_name(settings.ship_shape, settings.ship_colour),
            Self::DEFAULT_DIFFICULTY_ROW => settings.difficulty.name().to_string(),
            Self::RESET_HIGH_SCORES_ROW => {
                let text = if self.reset_done {
                    "Cleared"
                } else if self.reset_armed {
                    "Confirm again to clear"
                } else {
                    "Confirm to clear"
                };
                text.to_string()
            }
            _ => String::new(),
        }
    }

    /// Called when the settings screen opens: disarms the reset.
    pub fn open(&mut self) {
        self.reset_armed = false;
        self.reset_done = false;
    }

    /// Left (`delta` < 0) or right (`delta` > 0) on a row.
    pub fn adjust(&mut self, row: i32, delta: i32, settings: &mut GameSettings) -> SettingsChange {
        let step = delta.signum();
        if step == 0 {
            return SettingsChange::None;
        }
        self.reset_armed = false;
        match row {
            Self::MASTER_VOLUME_ROW => {
                settings.set_master_volume(step_volume(settings.master_volume, step));
                SettingsChange::Volumes
            }
            Self::MUSIC_VOLUME_ROW => {
                settings.set_music_volume(step_volume(settings.music_volume, step));
                SettingsChange::Volumes
            }
            Self::EFFECTS_VOLUME_ROW => {
                settings.set_effects_volume(step_volume(settings.effects_volume, step));
                SettingsChange::Volumes
            }
            Self::GAMEPAD_PROFILE_ROW => {
                settings.set_gamepad_profile(settings.gamepad_profile.toggled());
                SettingsChange::GamepadProfile
            }
            Self::DEFAULT_SHIP_ROW => {
                let count = GameSetup::SHIP_SHAPE_COUNT * GameSetup::SHIP_COLOUR_COUNT;
                let index = (settings.ship_shape * GameSetup::SHIP_COLOUR_COUNT) + settings.ship_colour;
                let index = (index + step).rem_euclid(count);
                settings.set_ship_shape(index / GameSetup::SHIP_COLOUR_COUNT);
                settings.set_ship_colour(index % GameSetup::SHIP_COLOUR_COUNT);
                SettingsChange::Defaults
            }
            Self::DEFAULT_DIFFICULTY_ROW => {
                settings.set_difficulty(settings.difficulty.wrapped(step));
                SettingsChange::Defaults
            }
            _ => SettingsChange::None,
        }
    }

    /// Confirm on a row. Only "reset high scores" reacts: the first confirm arms it, the second
    /// clears every table of `high_scores` (the game then stores the empty tables).
    pub fn activate(&mut self, row: i32, high_scores: &mut HighScoreTable) -> SettingsChange {
        if row != Self::RESET_HIGH_SCORES_ROW {
            self.reset_armed = false;
            return SettingsChange::None;
        }
        if !self.reset_armed {
            self.reset_armed = true;
            self.reset_done = false;
            return SettingsChange::ResetArmed;
        }
        self.reset_armed = false;
        self.reset_done = true;
        high_scores.clear_all();
        SettingsChange::HighScoresReset
    }
}

fn step_volume(value: f64, step: i32) -> f64 {
    round_volume(value + (f64::from(step) * SettingsMenu::VOLUME_STEP))
}

fn percent(value: f64) -> String {
    format!("{}%", (value * 100.0).round_ties_even() as i64)
}

/// One stored high-score row: the JSON shape of the per-difficulty tables,
/// `{ "Name": ..., "Score": ..., "Sector": ... }`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct HighScoreRecord {
    /// The three-character name (empty when the stored name was null).
    pub name: String,
    /// The final score.
    pub score: i64,
    /// The sector the game ended in.
    pub sector: i32,
}

/// The stored JSON form of high-score entries: an array of
/// `{"Name":"JER","Score":48210,"Sector":4}` objects, no white space.
pub fn high_scores_to_json(entries: &[HighScoreEntry]) -> String {
    let records: Vec<String> = entries
        .iter()
        .map(|entry| {
            format!("{{\"Name\":{},\"Score\":{},\"Sector\":{}}}", json::quote(entry.name()), entry.score(), entry.sector())
        })
        .collect();
    format!("[{}]", records.join(","))
}

/// Reads the stored JSON form. Anything malformed (not JSON, not an array, a property of the
/// wrong type, a number that is not a whole number in range) yields no records at all; null
/// elements and records with a score of 0 or less are left out.
pub fn high_scores_from_json(text: &str) -> Vec<HighScoreRecord> {
    if text.trim().is_empty() {
        return Vec::new();
    }
    json::parse(text).and_then(|value| records_of(&value)).unwrap_or_default()
}

fn records_of(value: &json::Value) -> Option<Vec<HighScoreRecord>> {
    let items = match value {
        json::Value::Null => return Some(Vec::new()),
        json::Value::Array(items) => items,
        _ => return None,
    };
    let mut records = Vec::new();
    for item in items {
        let properties = match item {
            json::Value::Null => continue,
            json::Value::Object(properties) => properties,
            _ => return None,
        };
        let mut record = HighScoreRecord::default();
        for (key, property) in properties {
            match key.as_str() {
                "Name" => match property {
                    json::Value::String(text) => record.name = text.clone(),
                    json::Value::Null => record.name = String::new(),
                    _ => return None,
                },
                "Score" => record.score = json::whole_number::<i64>(property)?,
                "Sector" => record.sector = json::whole_number::<i32>(property)?,
                _ => {}
            }
        }
        if record.score > 0 {
            records.push(record);
        }
    }
    Some(records)
}

/// Reads every difficulty's table through `read` (key -> stored JSON, or `None`). Malformed
/// stored data reads as an empty table for that difficulty.
pub fn load_high_scores<F>(read: F) -> HighScoreTable
where
    F: Fn(&str) -> Option<String>,
{
    let mut table = HighScoreTable::new();
    for level in Difficulty::ALL {
        let stored = read(&storage_keys::high_scores(level)).unwrap_or_else(|| "[]".to_string());
        for record in high_scores_from_json(&stored) {
            table.insert(level, &record.name, record.score, record.sector);
        }
    }
    table
}

/// One difficulty's table as its (key, JSON) pair, ready to store.
pub fn high_score_values(table: &HighScoreTable, difficulty: Difficulty) -> (String, String) {
    (storage_keys::high_scores(difficulty), high_scores_to_json(table.entries_for(difficulty)))
}

/// A small JSON reader and string quoting, enough for the stored high-score tables.
mod json {
    /// A parsed JSON value. Numbers keep their text, so a whole-number reading can be strict.
    #[derive(Clone, Debug, PartialEq)]
    pub(super) enum Value {
        Null,
        Bool(bool),
        Number(String),
        String(String),
        Array(Vec<Value>),
        Object(Vec<(String, Value)>),
    }

    /// Parses a whole document (white space around it allowed, nothing else after it).
    pub(super) fn parse(text: &str) -> Option<Value> {
        let mut parser = Parser { bytes: text.as_bytes(), pos: 0, depth: 0 };
        let value = parser.value()?;
        parser.skip_white_space();
        (parser.pos == parser.bytes.len()).then_some(value)
    }

    /// A number property read as a whole number: integer text only (no fraction, no exponent)
    /// that fits the type.
    pub(super) fn whole_number<T: std::str::FromStr>(value: &Value) -> Option<T> {
        match value {
            Value::Number(text) if !text.contains(['.', 'e', 'E']) => text.parse::<T>().ok(),
            _ => None,
        }
    }

    /// A string as a JSON string literal.
    pub(super) fn quote(text: &str) -> String {
        let mut quoted = String::with_capacity(text.len() + 2);
        quoted.push('"');
        for c in text.chars() {
            match c {
                '"' => quoted.push_str("\\\""),
                '\\' => quoted.push_str("\\\\"),
                '\n' => quoted.push_str("\\n"),
                '\r' => quoted.push_str("\\r"),
                '\t' => quoted.push_str("\\t"),
                c if u32::from(c) < 0x20 => quoted.push_str(&format!("\\u{:04X}", u32::from(c))),
                c => quoted.push(c),
            }
        }
        quoted.push('"');
        quoted
    }

    const MAX_DEPTH: usize = 64;

    struct Parser<'a> {
        bytes: &'a [u8],
        pos: usize,
        depth: usize,
    }

    impl Parser<'_> {
        fn peek(&self) -> Option<u8> {
            self.bytes.get(self.pos).copied()
        }

        fn skip_white_space(&mut self) {
            while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
                self.pos += 1;
            }
        }

        fn literal(&mut self, word: &str, value: Value) -> Option<Value> {
            if self.bytes[self.pos..].starts_with(word.as_bytes()) {
                self.pos += word.len();
                Some(value)
            } else {
                None
            }
        }

        fn value(&mut self) -> Option<Value> {
            self.skip_white_space();
            match self.peek()? {
                b'n' => self.literal("null", Value::Null),
                b't' => self.literal("true", Value::Bool(true)),
                b'f' => self.literal("false", Value::Bool(false)),
                b'"' => self.string().map(Value::String),
                b'[' => self.array(),
                b'{' => self.object(),
                b'-' | b'0'..=b'9' => self.number(),
                _ => None,
            }
        }

        fn enter(&mut self) -> Option<()> {
            self.depth += 1;
            (self.depth <= MAX_DEPTH).then_some(())
        }

        fn array(&mut self) -> Option<Value> {
            self.enter()?;
            self.pos += 1;
            let mut items = Vec::new();
            self.skip_white_space();
            if self.peek()? == b']' {
                self.pos += 1;
                self.depth -= 1;
                return Some(Value::Array(items));
            }
            loop {
                items.push(self.value()?);
                self.skip_white_space();
                match self.peek()? {
                    b',' => self.pos += 1,
                    b']' => {
                        self.pos += 1;
                        self.depth -= 1;
                        return Some(Value::Array(items));
                    }
                    _ => return None,
                }
            }
        }

        fn object(&mut self) -> Option<Value> {
            self.enter()?;
            self.pos += 1;
            let mut properties = Vec::new();
            self.skip_white_space();
            if self.peek()? == b'}' {
                self.pos += 1;
                self.depth -= 1;
                return Some(Value::Object(properties));
            }
            loop {
                self.skip_white_space();
                if self.peek()? != b'"' {
                    return None;
                }
                let key = self.string()?;
                self.skip_white_space();
                if self.peek()? != b':' {
                    return None;
                }
                self.pos += 1;
                let value = self.value()?;
                properties.push((key, value));
                self.skip_white_space();
                match self.peek()? {
                    b',' => self.pos += 1,
                    b'}' => {
                        self.pos += 1;
                        self.depth -= 1;
                        return Some(Value::Object(properties));
                    }
                    _ => return None,
                }
            }
        }

        fn digits(&mut self) -> usize {
            let start = self.pos;
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
            self.pos - start
        }

        fn number(&mut self) -> Option<Value> {
            let start = self.pos;
            if self.peek() == Some(b'-') {
                self.pos += 1;
            }
            match self.peek()? {
                b'0' => self.pos += 1,
                b'1'..=b'9' => {
                    self.digits();
                }
                _ => return None,
            }
            if self.peek() == Some(b'.') {
                self.pos += 1;
                if self.digits() == 0 {
                    return None;
                }
            }
            if matches!(self.peek(), Some(b'e' | b'E')) {
                self.pos += 1;
                if matches!(self.peek(), Some(b'+' | b'-')) {
                    self.pos += 1;
                }
                if self.digits() == 0 {
                    return None;
                }
            }
            let text = std::str::from_utf8(&self.bytes[start..self.pos]).ok()?;
            Some(Value::Number(text.to_string()))
        }

        fn hex4(&mut self) -> Option<u32> {
            let digits = self.bytes.get(self.pos..self.pos + 4)?;
            let text = std::str::from_utf8(digits).ok()?;
            let value = u32::from_str_radix(text, 16).ok()?;
            self.pos += 4;
            Some(value)
        }

        fn string(&mut self) -> Option<String> {
            self.pos += 1;
            let mut bytes: Vec<u8> = Vec::new();
            loop {
                let byte = self.peek()?;
                self.pos += 1;
                match byte {
                    b'"' => return String::from_utf8(bytes).ok(),
                    b'\\' => {
                        let escape = self.peek()?;
                        self.pos += 1;
                        let c = match escape {
                            b'"' => '"',
                            b'\\' => '\\',
                            b'/' => '/',
                            b'b' => '\u{8}',
                            b'f' => '\u{c}',
                            b'n' => '\n',
                            b'r' => '\r',
                            b't' => '\t',
                            b'u' => {
                                let first = self.hex4()?;
                                if (0xD800..0xDC00).contains(&first) {
                                    if self.peek()? != b'\\' || self.bytes.get(self.pos + 1) != Some(&b'u') {
                                        return None;
                                    }
                                    self.pos += 2;
                                    let second = self.hex4()?;
                                    if !(0xDC00..0xE000).contains(&second) {
                                        return None;
                                    }
                                    char::from_u32(0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00))?
                                } else {
                                    char::from_u32(first)?
                                }
                            }
                            _ => return None,
                        };
                        let mut buffer = [0u8; 4];
                        bytes.extend_from_slice(c.encode_utf8(&mut buffer).as_bytes());
                    }
                    0x00..=0x1F => return None,
                    other => bytes.push(other),
                }
            }
        }
    }
}
