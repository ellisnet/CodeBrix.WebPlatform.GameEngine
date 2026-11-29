named_enum! {
    /// What a Field Journal entry records.
    pub enum JournalEntryKind {
        /// A Season card.
        Season,
        /// An excavated Discovery.
        Discovery,
        /// A Tablet drawn.
        Tablet,
        /// A Favor drawn.
        Favor,
        /// A Specialist recruited.
        Specialist,
        /// A published report.
        Report,
        /// A real person of the excavations.
        Person,
        /// Any other note.
        Note,
    }
}

/// One entry of the Field Journal: everything read this game, in order, printable at the end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalEntry {
    /// What the entry records.
    pub kind: JournalEntryKind,
    /// The heading.
    pub title: String,
    /// The full text, paragraphs separated by blank lines.
    pub text: String,
    /// The key of the card's art (may be empty).
    pub art_key: String,
    /// The season it was read in, such as "1930/31".
    pub season_year: String,
    /// The team that turned it up, or `None` for the whole table.
    pub team_name: Option<String>,
    /// The sources the texts rest on (may be empty).
    pub sources: String,
}
