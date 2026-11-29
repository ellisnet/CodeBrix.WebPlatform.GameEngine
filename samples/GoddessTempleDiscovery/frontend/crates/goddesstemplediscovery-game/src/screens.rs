//! The texts of the panes (the desktop game's view models): How to Play, the people and the timeline, the Credits
//! with the Note on Cultural Heritage and History VERBATIM, the Field Journal's items, the Final Edition's rows, the
//! title's dateline and epigraph, and the inspector's countdown line. Every string the desktop has is copied from it
//! byte for byte (`screens_text.rs` is generated from the desktop sources); the few lines that must say something
//! else on the web are marked where they are.

use goddesstemplediscovery_rules::cards::TabletCard;
use goddesstemplediscovery_rules::content;
use goddesstemplediscovery_rules::editions;
use goddesstemplediscovery_rules::journal::{JournalEntry, JournalEntryKind};
use goddesstemplediscovery_rules::scoring::FinalScore;

/// One piece of a generated text: a literal, or literals with the game's own values between them.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Piece {
    S(&'static str),
    C(&'static [&'static str]),
}

use Piece::{C, S};

/// The points a Tablet is worth, as the How to Play text sets it.
const TABLET_POINTS: &str = if TabletCard::POINT_VALUE == 2 { "2" } else { "?" };
/// "point" or "points" after it.
const TABLET_PLURAL: &str = if TabletCard::POINT_VALUE == 1 { "point" } else { "points" };

/// The art's licence line (the desktop `ArtCatalog.LicenseText`, verbatim).
pub const ART_LICENSE_TEXT: &str = "The vector art of Goddess Temple Discovery (every picture under Art/) is original work made for this application and is licensed under the Apache License, Version 2.0, the license of the CodeBrix.Samples repository. Traced plates name their public-domain source in their header comment. You may use the art in your own projects under that license; keep the notice.";

include!("screens_text.rs");

impl Piece {
    fn text(self) -> String {
        match self {
            S(s) => s.to_string(),
            C(parts) => parts.concat(),
        }
    }
}

/// A heading, a line, a text and a small picture: How to Play, History, Credits, the Field Journal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextItem {
    /// The heading.
    pub heading: String,
    /// The line under it (may be empty).
    pub subheading: String,
    /// The text.
    pub text: String,
    /// The art key of its small picture (empty for none).
    pub art_key: String,
}

impl TextItem {
    /// An item.
    pub fn new(heading: impl Into<String>, subheading: impl Into<String>, text: impl Into<String>, art_key: impl Into<String>) -> TextItem {
        TextItem { heading: heading.into(), subheading: subheading.into(), text: text.into(), art_key: art_key.into() }
    }
}

fn items(rows: &[[Piece; 4]]) -> Vec<TextItem> {
    rows.iter().map(|r| TextItem::new(r[0].text(), r[1].text(), r[2].text(), r[3].text())).collect()
}

/// The How to Play items.
pub fn how_to_play_items() -> Vec<TextItem> {
    items(HELP)
}

/// The real people of the excavations (History, THE PEOPLE).
pub fn people_items() -> Vec<TextItem> {
    content::people()
        .iter()
        .map(|p| {
            let text = if p.ethics_note.trim().is_empty() { p.card_text.clone() } else { format!("{}\n\nThe record: {}", p.card_text, p.ethics_note) };
            TextItem::new(p.name.clone(), format!("{} · {}", p.dates, p.role), text, p.art_key.clone())
        })
        .collect()
}

/// The periods of Uruk (History, THE TIMELINE).
pub fn timeline_items() -> Vec<TextItem> {
    content::periods()
        .iter()
        .map(|p| {
            let line: Vec<&str> = [p.years.as_str(), p.levels.as_str()].into_iter().filter(|s| !s.trim().is_empty()).collect();
            TextItem::new(p.name.clone(), line.join(" · "), p.summary.clone(), p.art_key.clone())
        })
        .collect()
}

/// The Credits items. The art and the sources are the desktop's items verbatim. The fonts item is the desktop's
/// wording, saying that on the web the application's backend serves the fonts (`has_cuneiform_font` says whether the
/// Noto Sans Cuneiform font is among the backend's files; the sample carries it, so a missing file only means a broken
/// copy). The table item names the CardsAndDice package the web sample uses (the desktop's names the desktop add-on).
pub fn credit_items(has_cuneiform_font: bool) -> Vec<TextItem> {
    let desktop = items(CREDITS);
    let mut out = Vec::new();
    out.push(desktop[0].clone());
    out.push(TextItem::new(
        "The fonts",
        "SIL Open Font License 1.1",
        if has_cuneiform_font {
            "Merriweather (Regular, Bold, Italic) sets every title and every line of text; Noto Sans Cuneiform sets the cuneiform. Both travel inside the application (its backend serves them) under the SIL Open Font License 1.1, whose texts travel beside them."
        } else {
            "Merriweather (Regular, Bold, Italic) sets every title and every line of text. It travels inside the application (its backend serves it) under the SIL Open Font License 1.1, whose text travels beside it. The Noto Sans Cuneiform file is missing from this copy of the backend, so the cuneiform signs are left off the card faces; their readings are still printed."
        },
        "",
    ));
    out.push(TextItem::new(
        "The table",
        "CodeBrix.WebPlatform.GameEngine.CardsAndDice (Apache License 2.0)",
        "The cards and dice, the deals and flips and rolls, the celestial Star of Ishtar card back and the card and dice sounds come from the CardsAndDice package of CodeBrix.WebPlatform.GameEngine, under the Apache License 2.0; its bundled artwork is CC0, public domain, or the package's own.",
        "icon-dice-pair",
    ));
    out.push(desktop[3].clone());
    out
}

/// The desktop's Credits items exactly as the desktop prints them (for comparison).
pub fn desktop_credit_items() -> Vec<TextItem> {
    items(CREDITS)
}

/// Both paragraphs of the heritage note, separated by a blank line (the desktop `HeritageNote.Text`).
pub fn heritage_text() -> String {
    format!("{HERITAGE_FIRST_PARAGRAPH}\n\n{HERITAGE_SECOND_PARAGRAPH}")
}

/// The title's dateline.
pub const TITLE_DATELINE: &str = "WARKA, IRAQ — WINTER 1912/13 — TWO TO FOUR EXPEDITIONS";

/// The title's wordmark.
pub const WORDMARK: &str = "Goddess Temple Discovery!";

/// The Final Edition's headline.
pub const SCORES_HEADLINE: &str = "Goddess Temple Discovery! — Final Edition";

/// The ticker's first line of a new game (the view model's).
pub const NEW_GAME_TICKER: &str = "WARKA — The expeditions arrive.";

/// The epigraph: the first quotation (Julius Jordan's descent passage), its text and attribution.
pub fn epigraph() -> (String, String) {
    content::quotations().first().map(|q| (q.text.clone(), q.attribution.clone())).unwrap_or_default()
}

/// The prologue's title and paragraphs.
pub fn prologue() -> (String, Vec<String>) {
    let p = content::prologue();
    (p.first().map(|s| s.to_string()).unwrap_or_default(), p.iter().skip(1).map(|s| s.to_string()).collect())
}

/// The epilogue's title and paragraphs.
pub fn epilogue() -> (String, Vec<String>) {
    let p = content::epilogue();
    (p.first().map(|s| s.to_string()).unwrap_or_default(), p.iter().skip(1).map(|s| s.to_string()).collect())
}

/// One row of the Final Edition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScoreRow {
    /// RANK.
    pub rank: String,
    /// EXPEDITION.
    pub team: String,
    /// PUBLISHED.
    pub published: String,
    /// IN CRATES.
    pub unpublished: String,
    /// TABLETS.
    pub tablets: String,
    /// SETS.
    pub sets: String,
    /// STAR.
    pub star: String,
    /// TOTAL.
    pub total: String,
}

/// The Final Edition's rows, by rank then seat.
pub fn score_rows(scores: &[FinalScore]) -> Vec<ScoreRow> {
    let mut sorted: Vec<&FinalScore> = scores.iter().collect();
    sorted.sort_by_key(|s| (s.rank, s.team_index));
    sorted
        .into_iter()
        .map(|s| ScoreRow {
            rank: s.rank.to_string(),
            team: s.team_name.clone(),
            published: s.published.to_string(),
            unpublished: s.unpublished_half.to_string(),
            tablets: s.tablets.to_string(),
            sets: s.set_bonus.to_string(),
            star: s.star_bonus.to_string(),
            total: s.total.to_string(),
        })
        .collect()
}

/// The line under the Final Edition's headline.
pub fn winner_text(scores: &[FinalScore]) -> String {
    let winners: Vec<&str> = scores.iter().filter(|s| s.rank == 1).map(|s| s.team_name.as_str()).collect();
    match winners.len() {
        0 => String::new(),
        1 => format!("{} has made the greatest discoveries.", winners[0]),
        _ => format!("{} share the honours.", winners.join(" and ")),
    }
}

/// One entry of the Field Journal pane: the text item with the byline of the edition this game printed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalItem {
    /// The item.
    pub item: TextItem,
    /// The byline (empty for none).
    pub byline: String,
    /// The entry's kind.
    pub kind: JournalEntryKind,
}

/// The journal pane's item of an entry.
pub fn journal_item(entry: &JournalEntry, seed: i32) -> JournalItem {
    let line: Vec<&str> = [entry.season_year.as_str(), entry.kind.name(), entry.team_name.as_deref().unwrap_or("")].into_iter().filter(|s| !s.trim().is_empty()).collect();
    let first = match entry.text.find("\n\n") {
        Some(end) => entry.text[..end].to_string(),
        None => entry.text.clone(),
    };
    let byline = match entry.kind {
        JournalEntryKind::Discovery => content::discoveries().iter().find(|d| d.title == entry.title).and_then(|d| editions::for_discovery(seed, d).byline).unwrap_or_default(),
        JournalEntryKind::Season => content::seasons().iter().find(|s| s.year == entry.season_year).and_then(|s| editions::for_season(seed, s).byline).unwrap_or_default(),
        _ => String::new(),
    };
    JournalItem { item: TextItem::new(entry.title.clone(), line.join(" · "), first, entry.art_key.clone()), byline, kind: entry.kind }
}

/// The journal filter's options: "Everything", then every kind.
pub fn journal_filter_options() -> Vec<String> {
    std::iter::once("Everything".to_string()).chain(JournalEntryKind::ALL.iter().map(|k| k.name().to_string())).collect()
}

/// "n entries read this game".
pub fn journal_count_text(count: usize) -> String {
    format!("{count} entries read this game")
}

/// The inspector's countdown line.
pub fn countdown_text(seconds_left: f64) -> String {
    let whole = seconds_left.ceil() as i64;
    if whole <= 0 {
        "Closes when the pointer leaves the page".to_string()
    } else {
        format!("Closes by itself in {whole} second{}", if whole == 1 { "" } else { "s" })
    }
}

/// The setup's hint under the season length.
pub fn turns_hint(seats: usize) -> String {
    let n = goddesstemplediscovery_rules::engine::game_rules::default_turns_per_season(seats);
    format!("With {seats} seats the game suggests {n} turn{} per team per season; any of 1, 2 or 3 may be chosen.", if n == 1 { "" } else { "s" })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_heritage_note_is_the_desktop_text() {
        assert_eq!(HERITAGE_TITLE, "Note on Cultural Heritage and History");
        assert!(HERITAGE_FIRST_PARAGRAPH.starts_with("In exploring the sacred history of ancient Mesopotamia"));
        assert!(HERITAGE_FIRST_PARAGRAPH.ends_with("their own cultural and historical birthright."));
        assert!(HERITAGE_SECOND_PARAGRAPH.contains("\"") || !HERITAGE_SECOND_PARAGRAPH.is_empty());
        assert!(HERITAGE_FIRST_PARAGRAPH.contains("\"heritage-looting\""));
        assert_eq!(heritage_text(), format!("{HERITAGE_FIRST_PARAGRAPH}\n\n{HERITAGE_SECOND_PARAGRAPH}"));
    }

    #[test]
    fn how_to_play_has_every_desktop_item() {
        let items = how_to_play_items();
        assert_eq!(items.len(), 13);
        assert_eq!(items[0].heading, "The premise");
        let study = items.iter().find(|i| i.heading == "Study").unwrap();
        assert!(study.text.contains("A Tablet is worth 2 points at the end"), "{}", study.text);
        assert!(items.iter().all(|i| !i.text.is_empty() && !i.art_key.is_empty()));
    }

    #[test]
    fn the_credits_keep_the_art_and_sources_items_verbatim() {
        let desktop = desktop_credit_items();
        let web = credit_items(false);
        assert_eq!(web[0], desktop[0]);
        assert_eq!(web[3], desktop[3]);
        assert_eq!(web[0].text, ART_LICENSE_TEXT);
        assert!(credit_items(true)[1].text.contains("Noto Sans Cuneiform"));
        assert_eq!(
            credit_items(true)[1].text,
            desktop[1].text.replace("Both travel inside the application", "Both travel inside the application (its backend serves them)"),
            "the fonts item is the desktop's, plus where the web application keeps them"
        );
    }

    #[test]
    fn the_epigraph_is_jordans_descent_passage() {
        let (text, attribution) = epigraph();
        assert!(!text.is_empty());
        assert!(attribution.contains("Jordan"), "{attribution}");
    }

    #[test]
    fn the_countdown_counts_whole_seconds() {
        assert_eq!(countdown_text(2.2), "Closes by itself in 3 seconds");
        assert_eq!(countdown_text(0.5), "Closes by itself in 1 second");
        assert_eq!(countdown_text(0.0), "Closes when the pointer leaves the page");
    }

    #[test]
    fn the_turns_hint_follows_the_seat_count() {
        assert_eq!(turns_hint(2), "With 2 seats the game suggests 3 turns per team per season; any of 1, 2 or 3 may be chosen.");
        assert_eq!(turns_hint(4), "With 4 seats the game suggests 2 turns per team per season; any of 1, 2 or 3 may be chosen.");
    }
}
