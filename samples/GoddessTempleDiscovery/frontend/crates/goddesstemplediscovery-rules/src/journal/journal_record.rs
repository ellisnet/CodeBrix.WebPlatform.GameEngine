use super::JournalEntry;
use crate::cards::{DiscoveryCard, SeasonCard};
use crate::content::HeadlinePair;
use crate::scoring::FinalScore;

/// What the Field Journal PDF is made from: plain data, for a frontend to send to the backend that
/// builds the PDF (the desktop game's `JournalPdfInput`, made self-sufficient). Make one with
/// [`crate::engine::GameEngine::journal_record`].
///
/// The PDF is the bound run of the game's editions of the Warka Herald: a cover; then, in the
/// order of [`pages`](Self::pages), a front page for each season and an EXTRA! page for each
/// discovery, with the Tablets, Favors, Specialists and reports as notices between them; the Final
/// Edition when [`scores`](Self::scores) is not empty; the Note on Cultural Heritage and History;
/// and the sources.
///
/// The desktop builder looks each season and discovery up in the game's catalog for its headline
/// edition and its record lines. Here each page carries them, so the backend needs no copy of the
/// content: only the art (by [`JournalEntry::art_key`]) and the fonts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalRecord {
    /// The engine's journal, in order, each entry with what the newspaper prints for it.
    pub pages: Vec<JournalPage>,
    /// The teams, in seat order.
    pub team_names: Vec<String>,
    /// The final scores, in seat order (empty when the game is not over).
    pub scores: Vec<FinalScore>,
    /// The date printed on the cover, as the frontend gives it (the desktop game uses `yyyy-MM-dd`).
    pub date: String,
    /// The game's seed, which chose each headline's edition.
    pub seed: i32,
}

/// One entry of the Field Journal with what the newspaper prints for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalPage {
    /// The journal entry.
    pub entry: JournalEntry,
    /// The edition this game prints, its byline filled ([`crate::editions`]), for a Season entry
    /// or a Discovery entry whose card is known; `None` for the other entries. (The desktop
    /// journal adds " · with " and the team's name to a discovery's byline when it prints it.)
    pub headline: Option<HeadlinePair>,
    /// The card of a Discovery entry (found by its title, as the desktop builder finds it), for
    /// the WHERE IT IS NOW and THE RECORD boxes and the columns; `None` for the other entries.
    pub discovery: Option<DiscoveryCard>,
    /// The card of a Season entry (found by its year), for the notice and the columns; `None` for
    /// the other entries.
    pub season: Option<SeasonCard>,
}

impl JournalRecord {
    /// The journal entries alone, in order.
    pub fn entries(&self) -> impl Iterator<Item = &JournalEntry> {
        self.pages.iter().map(|p| &p.entry)
    }

    /// The file name the journal is suggested to be saved under:
    /// `Goddess Temple Discovery - Field Journal <date>.pdf`.
    pub fn suggested_file_name(&self) -> String {
        format!("Goddess Temple Discovery - Field Journal {}.pdf", self.date)
    }
}
