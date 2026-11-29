use super::{Difficulty, SeatSetup};

/// The options of one game (DESIGN.md sections 1 and 2).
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
    /// A setup with the desktop game's defaults: two turns per season, Standard, no seed.
    pub fn new(seats: Vec<SeatSetup>) -> GameSetup {
        GameSetup {
            seats,
            turns_per_season: 2,
            difficulty: Difficulty::Standard,
            seed: None,
        }
    }
}
