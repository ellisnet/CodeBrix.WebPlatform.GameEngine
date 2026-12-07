use super::{Difficulty, SeatSetup};

/// The options of one game: two to four seats, each a human or a computer, played through the
/// twelve seasons.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameSetup {
    /// Two to four seats, in the order the setup screen lists them; the engine shuffles the seat order.
    pub seats: Vec<SeatSetup>,
    /// Turns per team per season, 1 to 3.
    pub turns_per_season: i32,
    /// Shifts every Dig Number by -1, 0 or +1.
    pub difficulty: Difficulty,
    /// A seed for a repeatable game, or `None` for a fresh one (see [`crate::random::fresh_seed`]).
    pub seed: Option<i32>,
}

impl GameSetup {
    /// A setup with the defaults: two turns per season, Standard, no seed.
    pub fn new(seats: Vec<SeatSetup>) -> GameSetup {
        GameSetup {
            seats,
            turns_per_season: 2,
            difficulty: Difficulty::Standard,
            seed: None,
        }
    }
}
