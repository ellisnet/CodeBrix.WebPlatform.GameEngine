//! THE FIELD JOURNAL, EXPORT PDF: the rules crate's `JournalRecord` (every entry read this game, each Season and
//! Discovery with its card and the headline edition this game printed, the teams, the scores, the seed and the date)
//! converted into the backend's wire contract (the GENERATED types), sent with the generated `journal::build`, and
//! the PDF the backend made downloaded from `journal::download_url` (the backend answers it as an attachment, so the
//! page stays where it is). The byline goes WITHOUT " · with <team>": the backend adds it, as the desktop does.

use goddesstemplediscovery_rules::engine::GameEngine;
use goddesstemplediscovery_rules::journal::JournalRecord;

use crate::generated::api::journal;
use crate::generated::models::{
    FieldJournalDiscovery, FieldJournalEntry, FieldJournalEntryKind, FieldJournalHeadline, FieldJournalPage, FieldJournalRecord, FieldJournalScore, FieldJournalSeason, FieldJournalSeasonEffect,
    FieldJournalTicket,
};

fn entry_kind(name: &str) -> FieldJournalEntryKind {
    FieldJournalEntryKind::ALL.iter().copied().find(|k| k.as_str() == name).unwrap_or(FieldJournalEntryKind::Note)
}

fn season_effect(name: &str) -> FieldJournalSeasonEffect {
    FieldJournalSeasonEffect::ALL.iter().copied().find(|k| k.as_str() == name).unwrap_or(FieldJournalSeasonEffect::None)
}

/// The record in the backend's contract.
pub fn to_wire(record: &JournalRecord) -> FieldJournalRecord {
    FieldJournalRecord {
        pages: record
            .pages
            .iter()
            .map(|p| FieldJournalPage {
                entry: FieldJournalEntry {
                    kind: entry_kind(p.entry.kind.name()),
                    title: p.entry.title.clone(),
                    text: p.entry.text.clone(),
                    art_key: p.entry.art_key.clone(),
                    season_year: p.entry.season_year.clone(),
                    team_name: p.entry.team_name.clone(),
                    sources: p.entry.sources.clone(),
                },
                headline: p.headline.as_ref().map(|h| FieldJournalHeadline { headline: h.headline.clone(), sub_head: h.sub_head.clone(), byline: h.byline.clone() }),
                discovery: p.discovery.as_ref().map(|d| FieldJournalDiscovery {
                    id: d.id.clone(),
                    title: d.title.clone(),
                    level: d.level.clone(),
                    approximate_date: d.approximate_date.clone(),
                    is_starred: d.is_starred,
                    dig_number: d.dig_number(),
                    points: d.points(),
                    cuneiform: d.cuneiform.clone(),
                    cuneiform_reading: d.cuneiform_reading.clone(),
                    card_text: d.card_text.clone(),
                    long_text: d.long_text.clone(),
                    excavated_by: d.excavated_by.clone(),
                    season_found: d.season_found.clone(),
                    where_now: d.where_now.clone(),
                    sources: d.sources.clone(),
                    art_key: d.art_key.clone(),
                }),
                season: p.season.as_ref().map(|s| FieldJournalSeason {
                    index: s.index as i32,
                    year: s.year.clone(),
                    title: s.title.clone(),
                    director: s.director.clone(),
                    story: s.story.clone(),
                    long_story: s.long_story.clone(),
                    effect: season_effect(s.effect.name()),
                    effect_text: s.effect_text.clone(),
                    art_key: s.art_key.clone(),
                    sources: s.sources.clone(),
                }),
            })
            .collect(),
        team_names: record.team_names.clone(),
        scores: record
            .scores
            .iter()
            .map(|s| FieldJournalScore {
                team_name: s.team_name.clone(),
                team_index: s.team_index as i32,
                published: s.published,
                unpublished_half: s.unpublished_half,
                tablets: s.tablets,
                set_bonus: s.set_bonus,
                star_bonus: s.star_bonus,
                total: s.total,
                discovery_count: s.discovery_count as i32,
                deepest_tier: s.deepest_tier,
                star_count: s.star_count as i32,
                rank: s.rank as i32,
            })
            .collect(),
        date: record.date.clone(),
        seed: record.seed,
    }
}

/// Today's date as the cover prints it (yyyy-MM-dd, the browser's local calendar).
pub fn today() -> String {
    let d = js_sys::Date::new_0();
    format!("{:04}-{:02}-{:02}", d.get_full_year(), d.get_month() + 1, d.get_date())
}

/// Builds the PDF of a game's journal on the backend: the ticket (its id, file name and page count), or the error's
/// message.
pub async fn build(engine_record: FieldJournalRecord) -> Result<FieldJournalTicket, String> {
    journal::build(&engine_record).await.map_err(|e| e.message())
}

/// The record of a game as it stands, dated today.
pub fn record_of(engine: &GameEngine) -> FieldJournalRecord {
    to_wire(&engine.journal_record(&today()))
}

/// Downloads a built journal (the browser saves the attachment; the page stays).
pub fn download(ticket: &FieldJournalTicket) {
    codebrix_webplatform::browser::navigate(&journal::download_url(&ticket.id));
}

/// The built journal's bytes (the self-test reads them back).
pub async fn bytes(ticket: &FieldJournalTicket) -> Result<Vec<u8>, String> {
    journal::download_bytes(&ticket.id).await.map_err(|e| e.message())
}
