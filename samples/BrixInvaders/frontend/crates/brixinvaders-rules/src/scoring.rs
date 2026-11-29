//! Score keeping ([`Scoring`]) and the per-difficulty high-score tables ([`HighScoreTable`]).

use std::fmt;

use crate::difficulty::Difficulty;
use crate::enemies::{EnemyColour, EnemyRole};
use crate::screens::NameEntry;
use crate::sectors::sector_rules;
use crate::simulation::{GameEvent, GameEventKind, GameEvents};

const UFO_VALUES: [i32; 4] = [50, 100, 150, 300];

/// Score keeping: point values, the chain multiplier (consecutive hits without a miss) and the
/// difficulty multiplier. Awarded points = base points x chain multiplier x difficulty percent /
/// 100 (whole numbers, rounded down). Bonuses (sector clear, surplus power-ups) skip the chain
/// multiplier.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scoring {
    score: i64,
    chain_count: i32,
    best_chain: i32,
    difficulty_percent: i32,
}

impl Scoring {
    /// Chain length per multiplier step: every 10 consecutive hits add x1.
    pub const CHAIN_STEP: i32 = 10;

    /// Highest chain multiplier.
    pub const MAX_CHAIN_MULTIPLIER: i32 = 5;

    /// Base points of a big meteor.
    pub const BIG_METEOR_POINTS: i32 = 20;

    /// Base points of a small meteor.
    pub const SMALL_METEOR_POINTS: i32 = 10;

    /// Base points of a shot-down homing missile.
    pub const MISSILE_POINTS: i32 = 25;

    /// Base points of a destroyed boss section (other than the core).
    pub const BOSS_SECTION_POINTS: i32 = 250;

    /// Number of distinct UFO values.
    pub const UFO_VALUE_COUNT: i32 = UFO_VALUES.len() as i32;

    /// Creates a score keeper with a difficulty score multiplier in percent (100, 150, 200 or
    /// 300).
    ///
    /// # Panics
    ///
    /// When the percent is not positive.
    pub fn new(difficulty_percent: i32) -> Self {
        assert!(difficulty_percent > 0, "Scoring: the difficulty percent must be positive, was {difficulty_percent}");
        Self { score: 0, chain_count: 0, best_chain: 0, difficulty_percent }
    }

    /// Current score.
    pub fn score(&self) -> i64 {
        self.score
    }

    /// Consecutive hits without a miss.
    pub fn chain_count(&self) -> i32 {
        self.chain_count
    }

    /// Longest chain of the game.
    pub fn best_chain(&self) -> i32 {
        self.best_chain
    }

    /// The chain multiplier: 1 + chain / 10, capped at 5.
    pub fn chain_multiplier(&self) -> i32 {
        Self::multiplier_for(self.chain_count)
    }

    /// The difficulty score multiplier in percent.
    pub fn difficulty_percent(&self) -> i32 {
        self.difficulty_percent
    }

    /// The chain multiplier for a chain length: 1..5.
    pub fn multiplier_for(chain: i32) -> i32 {
        1 + (chain.max(0) / Self::CHAIN_STEP).min(Self::MAX_CHAIN_MULTIPLIER - 1)
    }

    /// Base points of an enemy colour in a sector: 10 x (tier + 1) + 5 x (sector - 1).
    pub fn colour_points(colour: EnemyColour, sector: i32) -> i32 {
        (10 * (colour.tier() + 1)) + (5 * (sector.max(1) - 1))
    }

    /// Extra base points by role: grunt 0, shooter 10, shielded 20, diver 30, missile carrier
    /// 40.
    pub fn role_bonus(role: EnemyRole) -> i32 {
        match role {
            EnemyRole::Grunt => 0,
            EnemyRole::Shooter => 10,
            EnemyRole::Shielded => 20,
            EnemyRole::Diver => 30,
            EnemyRole::MissileCarrier => 40,
        }
    }

    /// Base points of an enemy: colour points + role bonus, doubled when it is shot out of
    /// formation (diving or returning).
    pub fn enemy_base_points(role: EnemyRole, colour: EnemyColour, sector: i32, out_of_formation: bool) -> i32 {
        let points = Self::colour_points(colour, sector) + Self::role_bonus(role);
        if out_of_formation {
            points * 2
        } else {
            points
        }
    }

    /// The UFO's base points: one of 50, 100, 150, 300 (`index` 0..3, clamped), times the loop
    /// number + 1.
    ///
    /// # Panics
    ///
    /// When `sector` is below 1.
    pub fn ufo_points(index: i32, sector: i32) -> i32 {
        UFO_VALUES[index.clamp(0, Self::UFO_VALUE_COUNT - 1) as usize] * (sector_rules::loop_of(sector) + 1)
    }

    /// Base points for defeating a sector's boss: 2500 + 500 x (sector - 1).
    pub fn boss_defeat_points(sector: i32) -> i32 {
        2500 + (500 * (sector - 1))
    }

    /// Sector-clear bonus before the difficulty multiplier: 1000 x sector.
    pub fn sector_clear_bonus(sector: i32) -> i32 {
        1000 * sector
    }

    /// Counts a hit: the chain grows by one (`ChainMultiplierChanged` when the multiplier steps
    /// up).
    pub(crate) fn register_hit(&mut self, events: &mut GameEvents) {
        let before = self.chain_multiplier();
        self.chain_count += 1;
        self.best_chain = self.best_chain.max(self.chain_count);
        if self.chain_multiplier() != before {
            events.add(GameEvent::new(GameEventKind::ChainMultiplierChanged).with_value(self.chain_multiplier()));
        }
    }

    /// Counts a miss: the chain resets to zero (`ChainBroken`, and `ChainMultiplierChanged` when
    /// the multiplier drops).
    pub(crate) fn register_miss(&mut self, events: &mut GameEvents) {
        if self.chain_count == 0 {
            return;
        }
        let before = self.chain_multiplier();
        events.add(GameEvent::new(GameEventKind::ChainBroken).with_value(self.chain_count));
        self.chain_count = 0;
        if before != self.chain_multiplier() {
            events.add(GameEvent::new(GameEventKind::ChainMultiplierChanged).with_value(self.chain_multiplier()));
        }
    }

    /// Awards base points with the chain and difficulty multipliers; returns the points added.
    pub(crate) fn award(&mut self, base_points: i32) -> i64 {
        let points = i64::from(base_points) * i64::from(self.chain_multiplier()) * i64::from(self.difficulty_percent) / 100;
        self.score += points;
        points
    }

    /// Awards a bonus with the difficulty multiplier only; returns the points added.
    pub(crate) fn award_bonus(&mut self, base_points: i32) -> i64 {
        let points = i64::from(base_points) * i64::from(self.difficulty_percent) / 100;
        self.score += points;
        points
    }
}

/// One high-score table row.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct HighScoreEntry {
    name: String,
    score: i64,
    sector: i32,
}

impl HighScoreEntry {
    /// Creates an entry; the name is normalised by [`NameEntry::normalize`].
    pub fn new(name: &str, score: i64, sector: i32) -> Self {
        Self { name: NameEntry::normalize(name), score, sector }
    }

    /// Three-character name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Score.
    pub fn score(&self) -> i64 {
        self.score
    }

    /// Sector reached.
    pub fn sector(&self) -> i32 {
        self.sector
    }
}

impl fmt::Display for HighScoreEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {} (sector {})", self.name, self.score, self.sector)
    }
}

/// The top-10 high scores of each difficulty, highest first; a new score equal to an existing one
/// goes below it (the earlier score keeps its rank). It converts to and from plain text lines
/// (`Difficulty|Name|Score|Sector`); the stored JSON form is in [`crate::settings`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HighScoreTable {
    tables: [Vec<HighScoreEntry>; 4],
}

impl HighScoreTable {
    /// Entries kept per difficulty.
    pub const MAX_ENTRIES: usize = 10;

    /// Creates an empty table.
    pub fn new() -> Self {
        Self::default()
    }

    /// The entries of a difficulty, highest first (up to 10).
    pub fn entries_for(&self, difficulty: Difficulty) -> &[HighScoreEntry] {
        &self.tables[difficulty.index()]
    }

    /// The best score of a difficulty, or 0.
    pub fn best_score(&self, difficulty: Difficulty) -> i64 {
        self.tables[difficulty.index()].first().map_or(0, |entry| entry.score)
    }

    /// The 0-based rank a score would take, or `None` when it does not make the table (a score of
    /// 0 or less never does).
    pub fn rank_for(&self, difficulty: Difficulty, score: i64) -> Option<usize> {
        if score <= 0 {
            return None;
        }
        let table = &self.tables[difficulty.index()];
        let rank = table.iter().take_while(|entry| entry.score >= score).count();
        (rank < Self::MAX_ENTRIES).then_some(rank)
    }

    /// True when the score makes the table.
    pub fn qualifies(&self, difficulty: Difficulty, score: i64) -> bool {
        self.rank_for(difficulty, score).is_some()
    }

    /// Inserts a score, dropping the 11th entry. Returns the 0-based rank taken, or `None` when
    /// the score did not qualify.
    pub fn insert(&mut self, difficulty: Difficulty, name: &str, score: i64, sector: i32) -> Option<usize> {
        let rank = self.rank_for(difficulty, score)?;
        let table = &mut self.tables[difficulty.index()];
        table.insert(rank, HighScoreEntry::new(name, score, sector));
        table.truncate(Self::MAX_ENTRIES);
        Some(rank)
    }

    /// Removes every entry of one difficulty.
    pub fn clear(&mut self, difficulty: Difficulty) {
        self.tables[difficulty.index()].clear();
    }

    /// Removes every entry of every difficulty.
    pub fn clear_all(&mut self) {
        for table in &mut self.tables {
            table.clear();
        }
    }

    /// The table as text: one `Difficulty|Name|Score|Sector` line per entry, easiest difficulty
    /// first, e.g. `Pilot|JER|48210|4`.
    pub fn to_lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for level in Difficulty::ALL {
            for entry in self.entries_for(level) {
                lines.push(format!("{}|{}|{}|{}", level.name(), entry.name, entry.score, entry.sector));
            }
        }
        lines
    }

    /// Rebuilds a table from [`Self::to_lines`] output. Blank and malformed lines are skipped,
    /// names are normalised, a sector below 1 reads as 1, entries are re-sorted and each
    /// difficulty is cut to 10.
    pub fn from_lines<I, S>(lines: I) -> HighScoreTable
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut table = HighScoreTable::new();
        for line in lines {
            let line = line.as_ref();
            if line.trim().is_empty() {
                continue;
            }
            let parts: Vec<&str> = line.split('|').collect();
            if parts.len() != 4 {
                continue;
            }
            let (Some(level), Ok(score), Ok(sector)) =
                (Difficulty::parse(parts[0]), parts[2].trim().parse::<i64>(), parts[3].trim().parse::<i32>())
            else {
                continue;
            };
            table.insert(level, parts[1], score, sector.max(1));
        }
        table
    }
}
