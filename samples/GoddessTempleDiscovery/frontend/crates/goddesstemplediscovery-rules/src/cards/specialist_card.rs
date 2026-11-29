named_enum! {
    /// The six fictional roles a team can recruit.
    pub enum SpecialistRole {
        /// +1 on building sites.
        Architect,
        /// +1 on inscription sites; Study draws two.
        Epigrapher,
        /// +1 on object and deposit sites.
        SmallFindsKeeper,
        /// +1 to every report published.
        Photographer,
        /// +1 on any one dig per turn.
        Foreman,
        /// Survey is free once per turn.
        Surveyor,
    }
}

/// One Specialist card of the Expedition deck. The roles are fictional; the note names the real
/// person who did that work at Uruk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpecialistCard {
    /// The role.
    pub role: SpecialistRole,
    /// The title printed on the card.
    pub title: String,
    /// The die value needed to recruit, 2 to 5.
    pub cost: i32,
    /// The key of the vector art drawn on the card face.
    pub art_key: String,
    /// What the specialist does for the team, in plain words.
    pub card_text: String,
    /// Who really did this work at Uruk, with the season.
    pub historical_note: String,
    /// The sources the note rests on.
    pub sources: String,
}
