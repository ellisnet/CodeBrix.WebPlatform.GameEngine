//! The fixed numbers of the rules (DESIGN.md sections 1 to 6; the desktop `GameRules`).

use super::Difficulty;

/// The fewest seats.
pub const MIN_SEATS: usize = 2;

/// The most seats.
pub const MAX_SEATS: usize = 4;

/// The fewest turns per team per season.
pub const MIN_TURNS_PER_SEASON: i32 = 1;

/// The most turns per team per season.
pub const MAX_TURNS_PER_SEASON: i32 = 3;

/// The slots of the Site Row.
pub const SITE_ROW_SIZE: usize = 5;

/// The slots of the Expedition Row.
pub const EXPEDITION_ROW_SIZE: usize = 4;

/// The Workers each team starts with.
pub const STARTING_WORKERS: i32 = 2;

/// The Tablets each team starts with.
pub const STARTING_TABLETS: usize = 1;

/// The most Specialists a team may hold.
pub const MAX_SPECIALISTS: usize = 4;

/// The hand limit (Discoveries and Tablets together) checked at the end of a turn.
pub const HAND_LIMIT: usize = 7;

/// The fewest Discoveries in a report published during play.
pub const MIN_REPORT_CARDS: usize = 3;

/// The fewest consecutive periods in a sequence report.
pub const MIN_SEQUENCE_PERIODS: usize = 3;

/// The bonus per card of a stratigraphy report.
pub const STRATIGRAPHY_BONUS_PER_CARD: i32 = 1;

/// The bonus per card of a sequence report.
pub const SEQUENCE_BONUS_PER_CARD: i32 = 2;

/// The Photographer's bonus on every report.
pub const PHOTOGRAPHER_BONUS: i32 = 1;

/// The PublishBonus season's bonus on every report.
pub const SEASON_PUBLISH_BONUS: i32 = 1;

/// The most Tablets a single Study draws.
pub const MAX_STUDY_DRAW: usize = 2;

/// The die value (or sum) at which Study draws two.
pub const STUDY_DRAWS_TWO_AT: i32 = 6;

/// The most Workers a dig may use in the WorkersCapped season.
pub const CAPPED_WORKERS_PER_DIG: i32 = 2;

/// The bonus of a pending PlusTwoNextDig Favor.
pub const FAVOR_DIG_BONUS: i32 = 2;

/// The bonus for each complete set of the four Tablet kinds.
pub const TABLET_SET_BONUS: i32 = 3;

/// The Star of Holy Inanna bonus for the most star-marked Discoveries.
pub const STAR_BONUS: i32 = 5;

/// The Worker each team gains at the end of every season.
pub const SEASON_END_WORKERS: i32 = 1;

const ORDINALS: [&str; 20] = [
    "First",
    "Second",
    "Third",
    "Fourth",
    "Fifth",
    "Sixth",
    "Seventh",
    "Eighth",
    "Ninth",
    "Tenth",
    "Eleventh",
    "Twelfth",
    "Thirteenth",
    "Fourteenth",
    "Fifteenth",
    "Sixteenth",
    "Seventeenth",
    "Eighteenth",
    "Nineteenth",
    "Twentieth",
];

/// The Dig Number shift of a difficulty: -1, 0 or +1.
pub fn difficulty_shift(difficulty: Difficulty) -> i32 {
    match difficulty {
        Difficulty::Easy => -1,
        Difficulty::Standard => 0,
        Difficulty::Hard => 1,
    }
}

/// The title of a report number, such as "Third Preliminary Report" (numerals past the
/// twentieth: "Preliminary Report 21").
///
/// # Panics
///
/// When `number` is 0: reports are numbered from 1.
pub fn report_title(number: usize) -> String {
    assert!(number >= 1, "Reports are numbered from 1.");
    if number <= ORDINALS.len() {
        format!("{} Preliminary Report", ORDINALS[number - 1])
    } else {
        format!("Preliminary Report {number}")
    }
}

/// The turns per season the setup pane preselects for a seat count, so the Site deck lasts the
/// twelve seasons and a game runs about an hour: two seats 3, three or four seats 2.
pub fn default_turns_per_season(seats: usize) -> i32 {
    if seats <= 2 {
        3
    } else {
        2
    }
}
