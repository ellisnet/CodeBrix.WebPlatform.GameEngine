//! The game's settings and the last setup (the desktop game's `SettingsService`, DESIGN.md section 14), as pure
//! key/value text behind a storage seam ([`KeyValueStore`]): the desktop keeps them in the AppSettings store; the web
//! sample keeps them in the browser's local storage under the same keys. A store that refuses (or holds nonsense)
//! gives the documented defaults: nothing here fails.

use codebrix_gameengine::json::{self, JsonValue};
use goddesstemplediscovery_rules::engine::{game_rules, Difficulty};

/// The application name the keys start with.
pub const APP_NAME: &str = "GoddessTempleDiscovery";
/// The prefix of every key.
pub const KEY_PREFIX: &str = "GoddessTempleDiscovery.";
/// The card and dice sounds and the paper rustle (bool, default true).
pub const SOUND_ENABLED_KEY: &str = "GoddessTempleDiscovery.SoundEnabled";
/// Animations complete at once (bool, default false).
pub const REDUCED_MOTION_KEY: &str = "GoddessTempleDiscovery.ReducedMotion";
/// The animation speed (double, default 1.0, clamped to 0.25 to 4, stored to two decimals).
pub const ANIMATION_SPEED_KEY: &str = "GoddessTempleDiscovery.AnimationSpeed";
/// The inspector opens for the computer teams' finds (bool, default true).
pub const REVEAL_COMPUTER_DISCOVERIES_KEY: &str = "GoddessTempleDiscovery.RevealComputerDiscoveries";
/// A human team's pages, and the season front pages, close by themselves (bool, default true).
pub const HUMAN_HEADLINES_AUTO_DISMISS_KEY: &str = "GoddessTempleDiscovery.HumanHeadlinesAutoDismiss";
/// Their seconds (int, default 30, clamped to 1 to 120).
pub const HUMAN_HEADLINES_SECONDS_KEY: &str = "GoddessTempleDiscovery.HumanHeadlinesSeconds";
/// A computer team's pages close by themselves (bool, default true).
pub const COMPUTER_HEADLINES_AUTO_DISMISS_KEY: &str = "GoddessTempleDiscovery.ComputerHeadlinesAutoDismiss";
/// Their seconds (int, default 10, clamped to 1 to 120).
pub const COMPUTER_HEADLINES_SECONDS_KEY: &str = "GoddessTempleDiscovery.ComputerHeadlinesSeconds";
/// Turns a season (int, default 2, clamped to 1 to 3; written when a game starts).
pub const TURNS_PER_SEASON_KEY: &str = "GoddessTempleDiscovery.TurnsPerSeason";
/// Difficulty (string Easy, Standard or Hard, default Standard; written when a game starts).
pub const DIFFICULTY_KEY: &str = "GoddessTempleDiscovery.Difficulty";
/// The last setup's seats (a JSON array of seat records; malformed data reads as none).
pub const LAST_SEATS_KEY: &str = "GoddessTempleDiscovery.LastSeats";

/// The slowest animation speed.
pub const MIN_ANIMATION_SPEED: f64 = 0.25;
/// The fastest animation speed.
pub const MAX_ANIMATION_SPEED: f64 = 4.0;
/// The default animation speed.
pub const DEFAULT_ANIMATION_SPEED: f64 = 1.0;
/// The fewest seconds a headline stays.
pub const MIN_HEADLINE_SECONDS: i32 = 1;
/// The most seconds a headline stays.
pub const MAX_HEADLINE_SECONDS: i32 = 120;
/// A human team's headlines' default seconds.
pub const DEFAULT_HUMAN_HEADLINE_SECONDS: i32 = 30;
/// A computer team's headlines' default seconds.
pub const DEFAULT_COMPUTER_HEADLINE_SECONDS: i32 = 10;
/// The default turns a season.
pub const DEFAULT_TURNS_PER_SEASON: i32 = 2;

/// Where the settings are kept: text by key. A refused read is `None`; a refused write answers false.
pub trait KeyValueStore {
    /// The text stored under a key.
    fn read(&self, key: &str) -> Option<String>;
    /// Stores text under a key; false when the store refused.
    fn write(&mut self, key: &str, value: &str) -> bool;
}

/// A store in memory (tests, and a page whose browser refuses local storage).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MemoryStore {
    /// The stored values.
    pub values: std::collections::BTreeMap<String, String>,
}

impl KeyValueStore for MemoryStore {
    fn read(&self, key: &str) -> Option<String> {
        self.values.get(key).cloned()
    }
    fn write(&mut self, key: &str, value: &str) -> bool {
        self.values.insert(key.to_string(), value.to_string());
        true
    }
}

/// One seat of the last setup (the desktop's `SeatRecord`; written as JSON with its property names).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SeatRecord {
    /// A typed team name (empty for a team card).
    pub team_name: String,
    /// The team card's profile id (empty for a team of its own name).
    pub team_profile_id: String,
    /// The emblem's profile id of a team of its own name.
    pub emblem_profile_id: String,
    /// A computer seat.
    pub is_computer: bool,
    /// The temperament's name.
    pub temperament: String,
}

fn json_string(text: &str) -> String {
    JsonValue::String(text.to_string()).to_json_string()
}

/// The seats as a JSON array (the desktop's `ToJson`: System.Text.Json's names).
pub fn seats_to_json(seats: &[SeatRecord]) -> String {
    let items: Vec<String> = seats
        .iter()
        .map(|s| {
            format!(
                "{{\"TeamName\":{},\"TeamProfileId\":{},\"EmblemProfileId\":{},\"IsComputer\":{},\"Temperament\":{}}}",
                json_string(&s.team_name),
                json_string(&s.team_profile_id),
                json_string(&s.emblem_profile_id),
                s.is_computer,
                json_string(&s.temperament)
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

/// The seats of a JSON array; anything malformed reads as none.
pub fn seats_from_json(text: &str) -> Vec<SeatRecord> {
    if text.trim().is_empty() {
        return Vec::new();
    }
    let Ok(value) = json::parse(text) else { return Vec::new() };
    let Some(items) = value.as_array() else { return Vec::new() };
    let mut seats = Vec::new();
    for item in items {
        if item.as_object().is_none() {
            if item.is_null() {
                continue;
            }
            return Vec::new();
        }
        let text = |k: &str| item.get(k).and_then(|v| v.as_str()).unwrap_or_default().to_string();
        seats.push(SeatRecord {
            team_name: text("TeamName"),
            team_profile_id: text("TeamProfileId"),
            emblem_profile_id: text("EmblemProfileId"),
            is_computer: item.get("IsComputer").and_then(|v| v.as_bool()).unwrap_or(false),
            temperament: text("Temperament"),
        });
    }
    seats
}

/// Every setting, read from and written to a store.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    /// The card and dice sounds and the paper rustle.
    pub sound_enabled: bool,
    /// Animations complete at once.
    pub reduced_motion: bool,
    /// The animation speed.
    pub animation_speed: f64,
    /// The inspector opens for the computer teams' finds.
    pub reveal_computer_discoveries: bool,
    /// A human team's pages close by themselves.
    pub human_headlines_auto_dismiss: bool,
    /// Their seconds.
    pub human_headlines_seconds: i32,
    /// A computer team's pages close by themselves.
    pub computer_headlines_auto_dismiss: bool,
    /// Their seconds.
    pub computer_headlines_seconds: i32,
    /// Turns a season.
    pub turns_per_season: i32,
    /// The difficulty.
    pub difficulty: Difficulty,
    /// The last setup's seats as stored (JSON).
    pub last_seats_json: String,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            sound_enabled: true,
            reduced_motion: false,
            animation_speed: DEFAULT_ANIMATION_SPEED,
            reveal_computer_discoveries: true,
            human_headlines_auto_dismiss: true,
            human_headlines_seconds: DEFAULT_HUMAN_HEADLINE_SECONDS,
            computer_headlines_auto_dismiss: true,
            computer_headlines_seconds: DEFAULT_COMPUTER_HEADLINE_SECONDS,
            turns_per_season: DEFAULT_TURNS_PER_SEASON,
            difficulty: Difficulty::Standard,
            last_seats_json: String::new(),
        }
    }
}

/// A speed clamped to its range (NaN reads as the default).
pub fn clamp_speed(value: f64) -> f64 {
    if value.is_nan() {
        DEFAULT_ANIMATION_SPEED
    } else {
        value.clamp(MIN_ANIMATION_SPEED, MAX_ANIMATION_SPEED)
    }
}

/// Headline seconds clamped to their range.
pub fn clamp_headline_seconds(value: i32) -> i32 {
    value.clamp(MIN_HEADLINE_SECONDS, MAX_HEADLINE_SECONDS)
}

fn read_bool(store: &dyn KeyValueStore, key: &str, default: bool) -> bool {
    match store.read(key).as_deref().map(str::trim) {
        Some(t) if t.eq_ignore_ascii_case("true") => true,
        Some(t) if t.eq_ignore_ascii_case("false") => false,
        _ => default,
    }
}

fn read_int(store: &dyn KeyValueStore, key: &str, default: i32) -> i32 {
    store.read(key).and_then(|t| t.trim().parse().ok()).unwrap_or(default)
}

impl Settings {
    /// The settings in a store (defaults for what it lacks or refuses), clamped as the desktop clamps them.
    pub fn load(store: &dyn KeyValueStore) -> Settings {
        let d = Settings::default();
        Settings {
            sound_enabled: read_bool(store, SOUND_ENABLED_KEY, d.sound_enabled),
            reduced_motion: read_bool(store, REDUCED_MOTION_KEY, d.reduced_motion),
            animation_speed: clamp_speed(store.read(ANIMATION_SPEED_KEY).and_then(|t| t.trim().parse().ok()).unwrap_or(d.animation_speed)),
            reveal_computer_discoveries: read_bool(store, REVEAL_COMPUTER_DISCOVERIES_KEY, d.reveal_computer_discoveries),
            human_headlines_auto_dismiss: read_bool(store, HUMAN_HEADLINES_AUTO_DISMISS_KEY, d.human_headlines_auto_dismiss),
            human_headlines_seconds: clamp_headline_seconds(read_int(store, HUMAN_HEADLINES_SECONDS_KEY, d.human_headlines_seconds)),
            computer_headlines_auto_dismiss: read_bool(store, COMPUTER_HEADLINES_AUTO_DISMISS_KEY, d.computer_headlines_auto_dismiss),
            computer_headlines_seconds: clamp_headline_seconds(read_int(store, COMPUTER_HEADLINES_SECONDS_KEY, d.computer_headlines_seconds)),
            turns_per_season: read_int(store, TURNS_PER_SEASON_KEY, d.turns_per_season).clamp(game_rules::MIN_TURNS_PER_SEASON, game_rules::MAX_TURNS_PER_SEASON),
            difficulty: store
                .read(DIFFICULTY_KEY)
                .and_then(|t| Difficulty::ALL.iter().copied().find(|x| x.name().eq_ignore_ascii_case(t.trim())))
                .unwrap_or(Difficulty::Standard),
            last_seats_json: store.read(LAST_SEATS_KEY).unwrap_or_default(),
        }
    }

    /// Writes every setting (clamped; the speed to two decimals); false when the store refused any of them.
    pub fn save(&self, store: &mut dyn KeyValueStore) -> bool {
        let speed = (clamp_speed(self.animation_speed) * 100.0).round() / 100.0;
        let mut ok = true;
        ok &= store.write(SOUND_ENABLED_KEY, &self.sound_enabled.to_string());
        ok &= store.write(REDUCED_MOTION_KEY, &self.reduced_motion.to_string());
        ok &= store.write(ANIMATION_SPEED_KEY, &speed.to_string());
        ok &= store.write(REVEAL_COMPUTER_DISCOVERIES_KEY, &self.reveal_computer_discoveries.to_string());
        ok &= store.write(HUMAN_HEADLINES_AUTO_DISMISS_KEY, &self.human_headlines_auto_dismiss.to_string());
        ok &= store.write(HUMAN_HEADLINES_SECONDS_KEY, &clamp_headline_seconds(self.human_headlines_seconds).to_string());
        ok &= store.write(COMPUTER_HEADLINES_AUTO_DISMISS_KEY, &self.computer_headlines_auto_dismiss.to_string());
        ok &= store.write(COMPUTER_HEADLINES_SECONDS_KEY, &clamp_headline_seconds(self.computer_headlines_seconds).to_string());
        ok &= store.write(TURNS_PER_SEASON_KEY, &self.turns_per_season.clamp(game_rules::MIN_TURNS_PER_SEASON, game_rules::MAX_TURNS_PER_SEASON).to_string());
        ok &= store.write(DIFFICULTY_KEY, self.difficulty.name());
        ok &= store.write(LAST_SEATS_KEY, &self.last_seats_json);
        ok
    }

    /// The last setup's seats.
    pub fn last_seats(&self) -> Vec<SeatRecord> {
        seats_from_json(&self.last_seats_json)
    }

    /// Keeps the seats as the last setup.
    pub fn set_last_seats(&mut self, seats: &[SeatRecord]) {
        self.last_seats_json = seats_to_json(seats);
    }

    /// The seconds a human team's page (or a season's front page) stays before it closes itself; 0 keeps it open.
    pub fn human_auto_close(&self) -> f64 {
        if self.human_headlines_auto_dismiss {
            self.human_headlines_seconds as f64
        } else {
            0.0
        }
    }

    /// The seconds a computer team's page stays; 0 keeps it open.
    pub fn computer_auto_close(&self) -> f64 {
        if self.computer_headlines_auto_dismiss {
            self.computer_headlines_seconds as f64
        } else {
            0.0
        }
    }
}

/// The speeds the settings pane offers.
pub const SPEED_OPTIONS: [&str; 5] = ["0.5×", "1×", "1.5×", "2×", "3×"];

/// The speed of an option ("1.5×" is 1.5).
pub fn speed_of_option(option: &str) -> f64 {
    option.trim_end_matches('×').parse().unwrap_or(1.0)
}

/// The option nearest a speed.
pub fn option_of_speed(speed: f64) -> &'static str {
    SPEED_OPTIONS.iter().copied().min_by(|a, b| (speed_of_option(a) - speed).abs().total_cmp(&(speed_of_option(b) - speed).abs())).unwrap_or("1×")
}

/// What the settings pane says about a pair of headline settings.
pub fn headline_text(auto_dismiss: bool, seconds: i32) -> String {
    if !auto_dismiss {
        return "Stays open until closed".to_string();
    }
    format!("Closes by itself after {seconds} second{}", if seconds == 1 { "" } else { "s" })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_starts_with_the_application_name() {
        assert_eq!(APP_NAME, "GoddessTempleDiscovery");
        for key in [SOUND_ENABLED_KEY, LAST_SEATS_KEY, DIFFICULTY_KEY, ANIMATION_SPEED_KEY] {
            assert!(key.starts_with(KEY_PREFIX));
        }
    }

    #[test]
    fn every_value_has_its_documented_default() {
        let s = Settings::load(&MemoryStore::default());

        assert!(s.sound_enabled);
        assert!(!s.reduced_motion);
        assert_eq!(s.animation_speed, 1.0);
        assert!(s.reveal_computer_discoveries);
        assert!(s.human_headlines_auto_dismiss);
        assert_eq!(s.human_headlines_seconds, 30);
        assert!(s.computer_headlines_auto_dismiss);
        assert_eq!(s.computer_headlines_seconds, 10);
        assert_eq!(s.turns_per_season, 2);
        assert_eq!(s.difficulty, Difficulty::Standard);
        assert!(s.last_seats_json.is_empty());
        assert!(s.last_seats().is_empty());
    }

    #[test]
    fn every_value_round_trips_through_the_store() {
        let mut store = MemoryStore::default();
        let mut s = Settings {
            sound_enabled: false,
            reduced_motion: true,
            animation_speed: 2.5,
            reveal_computer_discoveries: false,
            human_headlines_auto_dismiss: false,
            human_headlines_seconds: 75,
            computer_headlines_auto_dismiss: false,
            computer_headlines_seconds: 4,
            turns_per_season: 3,
            difficulty: Difficulty::Hard,
            last_seats_json: String::new(),
        };
        s.set_last_seats(&[
            SeatRecord { team_name: "Ishtar's Own".into(), is_computer: false, temperament: "Scholar".into(), ..Default::default() },
            SeatRecord { team_profile_id: "lapis-road-society".into(), is_computer: true, temperament: "DeepDigger".into(), ..Default::default() },
        ]);

        assert!(s.save(&mut store));
        let back = Settings::load(&store);

        assert_eq!(back, s);
        let seats = back.last_seats();
        assert_eq!(seats.len(), 2);
        assert_eq!(seats[0].team_name, "Ishtar's Own");
        assert_eq!(seats[1].team_profile_id, "lapis-road-society");
        assert!(seats[1].is_computer);
        assert_eq!(seats[1].temperament, "DeepDigger");
    }

    #[test]
    fn out_of_range_values_are_clamped() {
        let mut store = MemoryStore::default();
        store.write(ANIMATION_SPEED_KEY, "99");
        store.write(TURNS_PER_SEASON_KEY, "9");
        store.write(HUMAN_HEADLINES_SECONDS_KEY, "500");
        store.write(COMPUTER_HEADLINES_SECONDS_KEY, "0");

        let s = Settings::load(&store);

        assert_eq!(s.animation_speed, MAX_ANIMATION_SPEED);
        assert_eq!(s.turns_per_season, game_rules::MAX_TURNS_PER_SEASON);
        assert_eq!(s.human_headlines_seconds, 120);
        assert_eq!(s.computer_headlines_seconds, 1);
    }

    #[test]
    fn malformed_last_seats_read_as_none() {
        assert!(seats_from_json("{not json").is_empty());
        assert!(seats_from_json("[1,2]").is_empty());
    }

    #[test]
    fn a_refusing_store_gives_the_defaults() {
        struct Refusing;
        impl KeyValueStore for Refusing {
            fn read(&self, _: &str) -> Option<String> {
                None
            }
            fn write(&mut self, _: &str, _: &str) -> bool {
                false
            }
        }
        assert_eq!(Settings::load(&Refusing), Settings::default());
        assert!(!Settings::default().save(&mut Refusing));
    }

    #[test]
    fn the_speed_options_are_the_desktop_ones() {
        assert_eq!(option_of_speed(1.4), "1.5×");
        assert_eq!(speed_of_option("0.5×"), 0.5);
        assert_eq!(headline_text(true, 1), "Closes by itself after 1 second");
        assert_eq!(headline_text(false, 9), "Stays open until closed");
    }
}
