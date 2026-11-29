use super::{SeatKind, Temperament};

/// One seat at the table, as the setup screen fills it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeatSetup {
    /// The name typed or chosen; when empty (or only spaces) the team profile's name is used.
    pub team_name: String,
    /// The id of a [`crate::cards::TeamProfile`] in the catalog, or `None`.
    pub team_profile_id: Option<String>,
    /// Human or computer.
    pub kind: SeatKind,
    /// The computer temperament (kept but unused for a human seat).
    pub temperament: Temperament,
}

impl SeatSetup {
    /// A seat.
    pub fn new(
        team_name: impl Into<String>,
        team_profile_id: Option<String>,
        kind: SeatKind,
        temperament: Temperament,
    ) -> SeatSetup {
        SeatSetup {
            team_name: team_name.into(),
            team_profile_id,
            kind,
            temperament,
        }
    }
}
