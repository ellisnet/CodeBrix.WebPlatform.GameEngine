//! Id numbering for the objects of one simulation.

/// Hands out ids 1, 2, 3, ... Every enemy, bolt, missile, meteor, drop, UFO and boss section of a
/// simulation takes its id from the simulation's one source, so ids are unique within a game and
/// the same in every replay of it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IdSource {
    last: i32,
}

impl IdSource {
    /// Creates a source whose first id is 1.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the next id.
    pub fn next_id(&mut self) -> i32 {
        self.last += 1;
        self.last
    }

    /// The id handed out last (0 before the first).
    pub fn last(&self) -> i32 {
        self.last
    }
}
