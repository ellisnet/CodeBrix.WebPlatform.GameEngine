//! The four difficulty levels and their tuning numbers ([`difficulty_table`]).

use std::fmt;

/// The four difficulty levels, easiest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub enum Difficulty {
    /// Easiest level: more lives, slower fire, x1 score.
    Cadet = 0,
    /// The default level: x1.5 score.
    #[default]
    Pilot = 1,
    /// Hard: x2 score.
    Ace = 2,
    /// Hardest: x3 score.
    Legend = 3,
}

impl Difficulty {
    /// All levels, easiest first.
    pub const ALL: [Difficulty; 4] = [Difficulty::Cadet, Difficulty::Pilot, Difficulty::Ace, Difficulty::Legend];

    /// The level's index, 0 (Cadet) .. 3 (Legend).
    pub fn index(self) -> usize {
        self as usize
    }

    /// The level with an index 0..3, or `None`.
    pub fn from_index(index: i32) -> Option<Difficulty> {
        usize::try_from(index).ok().and_then(|i| Self::ALL.get(i).copied())
    }

    /// The display (and stored) name: "Cadet", "Pilot", "Ace" or "Legend".
    pub fn name(self) -> &'static str {
        match self {
            Difficulty::Cadet => "Cadet",
            Difficulty::Pilot => "Pilot",
            Difficulty::Ace => "Ace",
            Difficulty::Legend => "Legend",
        }
    }

    /// Parses a level name exactly as [`Difficulty::name`] writes it (surrounding white space
    /// allowed), or the level's index as a number; anything else is `None`.
    pub fn parse(text: &str) -> Option<Difficulty> {
        let text = text.trim();
        Self::ALL.iter().copied().find(|level| level.name() == text).or_else(|| {
            text.parse::<i32>().ok().and_then(Self::from_index)
        })
    }

    /// Parses a level name in any letter case (surrounding white space allowed); anything else is
    /// `None`.
    pub fn parse_ignore_case(text: &str) -> Option<Difficulty> {
        let text = text.trim();
        Self::ALL.iter().copied().find(|level| level.name().eq_ignore_ascii_case(text)).or_else(|| {
            text.parse::<i32>().ok().and_then(Self::from_index)
        })
    }

    /// The next level in the given direction, wrapping (Legend + 1 = Cadet, Cadet - 1 = Legend).
    pub fn wrapped(self, delta: i32) -> Difficulty {
        Self::ALL[(self as i32 + delta).rem_euclid(4) as usize]
    }
}

impl fmt::Display for Difficulty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The tuning numbers for one difficulty level (see [`difficulty_table`]). Intervals are in
/// seconds, speeds in world units per second. These are the first-loop values; the
/// [`sector_rules`](crate::sector_rules) scales tighten them on every loop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DifficultySettings {
    /// The level these settings belong to.
    pub level: Difficulty,
    /// Lives at the start of a game.
    pub lives: i32,
    /// Bombs in stock at the start of a game.
    pub starting_bombs: i32,
    /// Seconds between "lowest enemy in a random column fires" shots.
    pub column_fire_interval: f64,
    /// Seconds between aimed shots of each shooter enemy.
    pub shooter_interval: f64,
    /// Most enemy bolts on screen (missiles are capped separately).
    pub max_enemy_bolts: i32,
    /// Enemy bolt speed.
    pub enemy_bolt_speed: f64,
    /// World units a formation drops at each edge (the "descent speed").
    pub drop_height: i32,
    /// Seconds between formation steps while the whole formation is alive.
    pub formation_base_interval: f64,
    /// Seconds between dive launches.
    pub dive_interval: f64,
    /// Most divers out of formation at once.
    pub max_divers: i32,
    /// Seconds between the missile launches of each missile carrier.
    pub missile_interval: f64,
    /// Most homing missiles on screen.
    pub missile_cap: i32,
    /// Boss health as a percentage of the base values.
    pub boss_health_percent: i32,
    /// Multiplier on the boss's attack intervals (smaller fires faster).
    pub boss_fire_scale: f64,
    /// Chance, in percent, that a destroyed formation enemy drops a power-up.
    pub power_up_drop_percent: f64,
    /// Score multiplier in percent: 100, 150, 200 or 300.
    pub score_multiplier_percent: i32,
}

/// The difficulty table: one [`DifficultySettings`] per [`Difficulty`].
pub mod difficulty_table {
    use super::{Difficulty, DifficultySettings};

    static CADET: DifficultySettings = DifficultySettings {
        level: Difficulty::Cadet,
        lives: 5,
        starting_bombs: 2,
        column_fire_interval: 1.4,
        shooter_interval: 4.0,
        max_enemy_bolts: 4,
        enemy_bolt_speed: 260.0,
        drop_height: 16,
        formation_base_interval: 0.60,
        dive_interval: 3.5,
        max_divers: 1,
        missile_interval: 5.0,
        missile_cap: 1,
        boss_health_percent: 75,
        boss_fire_scale: 1.25,
        power_up_drop_percent: 12.0,
        score_multiplier_percent: 100,
    };

    static PILOT: DifficultySettings = DifficultySettings {
        level: Difficulty::Pilot,
        lives: 3,
        starting_bombs: 1,
        column_fire_interval: 1.0,
        shooter_interval: 3.2,
        max_enemy_bolts: 6,
        enemy_bolt_speed: 300.0,
        drop_height: 20,
        formation_base_interval: 0.50,
        dive_interval: 3.0,
        max_divers: 2,
        missile_interval: 4.2,
        missile_cap: 2,
        boss_health_percent: 100,
        boss_fire_scale: 1.0,
        power_up_drop_percent: 9.0,
        score_multiplier_percent: 150,
    };

    static ACE: DifficultySettings = DifficultySettings {
        level: Difficulty::Ace,
        lives: 3,
        starting_bombs: 1,
        column_fire_interval: 0.75,
        shooter_interval: 2.6,
        max_enemy_bolts: 8,
        enemy_bolt_speed: 340.0,
        drop_height: 24,
        formation_base_interval: 0.42,
        dive_interval: 2.5,
        max_divers: 3,
        missile_interval: 3.5,
        missile_cap: 3,
        boss_health_percent: 130,
        boss_fire_scale: 0.85,
        power_up_drop_percent: 7.0,
        score_multiplier_percent: 200,
    };

    static LEGEND: DifficultySettings = DifficultySettings {
        level: Difficulty::Legend,
        lives: 2,
        starting_bombs: 0,
        column_fire_interval: 0.55,
        shooter_interval: 2.0,
        max_enemy_bolts: 10,
        enemy_bolt_speed: 380.0,
        drop_height: 28,
        formation_base_interval: 0.35,
        dive_interval: 2.0,
        max_divers: 4,
        missile_interval: 2.8,
        missile_cap: 4,
        boss_health_percent: 170,
        boss_fire_scale: 0.7,
        power_up_drop_percent: 5.0,
        score_multiplier_percent: 300,
    };

    /// All levels, easiest first.
    pub const LEVELS: [Difficulty; 4] = Difficulty::ALL;

    /// The settings of a level.
    pub fn for_level(level: Difficulty) -> &'static DifficultySettings {
        match level {
            Difficulty::Cadet => &CADET,
            Difficulty::Pilot => &PILOT,
            Difficulty::Ace => &ACE,
            Difficulty::Legend => &LEGEND,
        }
    }

    /// The display name of a level ("Cadet", "Pilot", "Ace", "Legend").
    pub fn name_of(level: Difficulty) -> &'static str {
        level.name()
    }

    /// The HUD text of a level's score multiplier ("x1", "x1.5", "x2", "x3").
    pub fn multiplier_text(level: Difficulty) -> String {
        match for_level(level).score_multiplier_percent {
            100 => "x1".to_string(),
            150 => "x1.5".to_string(),
            200 => "x2".to_string(),
            300 => "x3".to_string(),
            other => format!("x{}", f64::from(other) / 100.0),
        }
    }
}
