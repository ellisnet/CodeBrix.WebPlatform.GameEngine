//! The Field Journal (the desktop `GoddessTempleDiscovery.Rules.Journal`): the entries the engine
//! writes as things are read, and the record a backend turns into the Field Journal PDF.

mod journal_entry;
mod journal_record;
mod journal_writer;

pub use journal_entry::{JournalEntry, JournalEntryKind};
pub use journal_record::{JournalPage, JournalRecord};
pub use journal_writer::JournalWriter;
