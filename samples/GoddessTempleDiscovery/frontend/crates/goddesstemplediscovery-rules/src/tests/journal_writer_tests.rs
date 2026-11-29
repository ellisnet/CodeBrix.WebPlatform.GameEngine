use super::support::fixtures::{discovery, discovery_full, favor, season, specialist, tablet};
use crate::cards::{DiscoveryKind, FavorEffect, Period, SeasonEffect, SpecialistRole, TabletKind};
use crate::engine::{Report, ReportKind};
use crate::journal::{JournalEntryKind, JournalRecord, JournalWriter};

#[test]
fn a_discovery_entry_carries_every_text_and_the_sources() {
    let entry = JournalWriter::for_discovery(
        &discovery_full(
            "vase",
            7,
            DiscoveryKind::Object,
            Some(Period::LateUruk),
            true,
        ),
        "1933/34",
        Some("Team A"),
    );

    assert_eq!(entry.kind, JournalEntryKind::Discovery);
    assert_eq!(entry.title, "Find vase");
    assert!(entry.text.contains("Card text of vase."));
    assert!(entry.text.contains("Long text of vase."));
    assert!(entry.text.contains("Excavated by: The test excavators"));
    assert!(entry.text.contains("Where it is now: Test museum"));
    assert!(entry.text.contains("one of Her stars"));
    assert_eq!(entry.art_key, "art-vase");
    assert_eq!(entry.season_year, "1933/34");
    assert_eq!(entry.team_name.as_deref(), Some("Team A"));
    assert_eq!(entry.sources, "Source of vase");
}

#[test]
fn a_season_entry_carries_the_story_the_director_and_the_effect() {
    let entry = JournalWriter::for_season(&season(3, SeasonEffect::DeepCheaper));

    assert_eq!(entry.title, "1930/31 - Season 3");
    assert!(entry.text.contains("Story 3."));
    assert!(entry.text.contains("Long story 3."));
    assert!(entry.text.contains("Director: Director 3"));
    assert!(entry.text.contains("Effect: Effect DeepCheaper."));
    assert_eq!(entry.team_name, None);
    assert_eq!(entry.sources, "Source of season 3");
}

#[test]
fn tablet_favor_and_specialist_entries_carry_their_texts() {
    let tablet = JournalWriter::for_tablet(&tablet("t", TabletKind::Goddess), "y", Some("A"));
    let favor = JournalWriter::for_favor(&favor(FavorEffect::OnePoint), "y", Some("A"));
    let specialist =
        JournalWriter::for_specialist(&specialist(SpecialistRole::Epigrapher, 4), "y", Some("A"));

    assert!(tablet.text.contains("Long text of t."));
    assert_eq!(tablet.sources, "Source of t");
    assert!(favor.text.contains("Fact OnePoint."));
    assert!(favor.text.contains("Gift OnePoint."));
    assert!(specialist.text.contains("Who did it at Uruk."));
    assert_eq!(specialist.kind, JournalEntryKind::Specialist);
}

#[test]
fn a_report_entry_names_the_report_and_its_finds() {
    let report = Report {
        number: 2,
        cards: vec![discovery("a", 1), discovery("b", 1), discovery("c", 1)],
        kind: ReportKind::Stratigraphy,
        points: 6,
        season_year: "1936/37".to_owned(),
    };

    let entry = JournalWriter::for_report(&report, Some("Team A"));

    assert_eq!(entry.title, "Team A: Second Preliminary Report");
    assert!(entry
        .text
        .contains("A stratigraphy report of 3 finds: Find a, Find b, Find c. It scored 6 points."));
    assert_eq!(entry.sources, "Source of a; Source of b; Source of c");
}

#[test]
fn a_tablet_entry_joins_the_quote_and_its_attribution_and_the_paragraphs_skip_blanks() {
    let mut card = tablet("q", TabletKind::Culture);
    card.quote = "A line.".to_owned();
    card.quote_attribution = "Someone, somewhere".to_owned();
    card.pronunciation = "  ".to_owned();

    let entry = JournalWriter::for_tablet(&card, "y", None);

    assert_eq!(
        entry.text,
        "Kind: Culture\n\nCard text of q.\n\nLong text of q.\n\nA line. - Someone, somewhere"
    );
    assert_eq!(entry.team_name, None);
}

#[test]
fn the_record_suggests_the_desktop_file_name() {
    let record = JournalRecord {
        pages: Vec::new(),
        team_names: Vec::new(),
        scores: Vec::new(),
        date: "2026-11-28".to_owned(),
        seed: 0,
    };

    assert_eq!(
        record.suggested_file_name(),
        "Goddess Temple Discovery - Field Journal 2026-11-28.pdf"
    );
}

#[test]
fn a_discovery_entry_states_its_depth_as_the_desktop_writes_it() {
    let entry = JournalWriter::for_discovery(
        &discovery_full(
            "vase",
            7,
            DiscoveryKind::Object,
            Some(Period::LateUruk),
            true,
        ),
        "1933/34",
        None,
    );
    let plain = JournalWriter::for_discovery(&discovery("floor", 9), "1930/31", None);

    assert!(entry.text.contains("\n\nLevel of vase, about 3000 BCE\n\nTier 7 (Uruk IV), Dig Number 9, 4 points, one of Her stars.\n\n"));
    assert!(plain
        .text
        .contains("Tier 9 (The deep sounding), Dig Number 11, 6 points.\n\n"));
}
