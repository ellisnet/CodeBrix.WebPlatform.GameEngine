/// An ancient word the cards use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlossaryEntry {
    /// The word as the cards print it.
    pub word: String,
    /// Sumerian, Akkadian, Arabic, German or Greek.
    pub language: String,
    /// What it means.
    pub meaning: String,
    /// How to say it.
    pub pronunciation: String,
    /// The cuneiform spelling, or empty.
    pub cuneiform: String,
    /// The sources.
    pub sources: String,
}
