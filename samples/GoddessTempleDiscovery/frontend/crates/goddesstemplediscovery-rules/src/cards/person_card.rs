/// A real person of the excavations, for the history screens and the Field Journal. The players
/// never play these people.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonCard {
    /// A stable kebab-case identifier.
    pub id: String,
    /// The name, with diacritics.
    pub name: String,
    /// Birth and death years where known.
    pub dates: String,
    /// The role at Uruk and the seasons present.
    pub role: String,
    /// Two to four plain sentences.
    pub card_text: String,
    /// The fuller account.
    pub long_text: String,
    /// What the record documents about Nazi-era ties, plainly and briefly, or empty.
    pub ethics_note: String,
    /// The key of the vector art (a scene, never a portrait).
    pub art_key: String,
    /// The sources the texts rest on.
    pub sources: String,
}
