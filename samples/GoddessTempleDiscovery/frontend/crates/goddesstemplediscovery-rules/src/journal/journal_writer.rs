use super::{JournalEntry, JournalEntryKind};
use crate::cards::{depth_tiers, DiscoveryCard, FavorCard, SeasonCard, SpecialistCard, TabletCard};
use crate::engine::{Report, ReportKind};

/// Turns cards into Field Journal entries, carrying every text of the card and its sources.
#[derive(Debug, Clone, Copy)]
pub struct JournalWriter;

impl JournalWriter {
    /// The entry for a Season card.
    pub fn for_season(season: &SeasonCard) -> JournalEntry {
        JournalEntry {
            kind: JournalEntryKind::Season,
            title: join(" - ", &[&season.year, &season.title]),
            text: paragraphs(&[
                &season.story,
                &season.long_story,
                &labelled("Director", &season.director),
                &labelled("Effect", &season.effect_text),
            ]),
            art_key: season.art_key.clone(),
            season_year: season.year.clone(),
            team_name: None,
            sources: season.sources.clone(),
        }
    }

    /// The entry for an excavated Discovery, in the season it was excavated in, by the team that
    /// excavated it.
    pub fn for_discovery(
        card: &DiscoveryCard,
        season_year: &str,
        team_name: Option<&str>,
    ) -> JournalEntry {
        let depth = if depth_tiers::is_tier(card.tier) {
            format!(
                "Tier {} ({}), Dig Number {}, {} points{}.",
                card.tier,
                depth_tiers::name(card.tier),
                card.dig_number(),
                card.points(),
                if card.is_starred {
                    ", one of Her stars"
                } else {
                    ""
                }
            )
        } else {
            String::new()
        };
        JournalEntry {
            kind: JournalEntryKind::Discovery,
            title: or_id(&card.title, &card.id),
            text: paragraphs(&[
                &card.card_text,
                &card.long_text,
                &cuneiform(&card.cuneiform, &card.cuneiform_reading),
                &join(", ", &[&card.level, &card.approximate_date]),
                &depth,
                &labelled("Excavated by", &card.excavated_by),
                &labelled("Season found", &card.season_found),
                &labelled("Where it is now", &card.where_now),
            ]),
            art_key: card.art_key.clone(),
            season_year: season_year.to_owned(),
            team_name: team_name.map(str::to_owned),
            sources: card.sources.clone(),
        }
    }

    /// The entry for a Tablet drawn, in the season it was drawn in, by the team that drew it.
    pub fn for_tablet(
        card: &TabletCard,
        season_year: &str,
        team_name: Option<&str>,
    ) -> JournalEntry {
        let quote = if is_blank(&card.quote) {
            String::new()
        } else if is_blank(&card.quote_attribution) {
            card.quote.clone()
        } else {
            format!("{} - {}", card.quote, card.quote_attribution)
        };
        JournalEntry {
            kind: JournalEntryKind::Tablet,
            title: or_id(&card.title, &card.id),
            text: paragraphs(&[
                &labelled("Kind", card.kind.name()),
                &card.card_text,
                &card.long_text,
                &cuneiform(&card.cuneiform, &card.cuneiform_reading),
                &quote,
                &labelled("Say it", &card.pronunciation),
            ]),
            art_key: card.art_key.clone(),
            season_year: season_year.to_owned(),
            team_name: team_name.map(str::to_owned),
            sources: card.sources.clone(),
        }
    }

    /// The entry for a Favor drawn, in the season it was drawn in, by the team that drew it.
    pub fn for_favor(card: &FavorCard, season_year: &str, team_name: Option<&str>) -> JournalEntry {
        JournalEntry {
            kind: JournalEntryKind::Favor,
            title: or_id(&card.title, &card.id),
            text: paragraphs(&[&card.fact, &labelled("The gift", &card.effect_text)]),
            art_key: card.art_key.clone(),
            season_year: season_year.to_owned(),
            team_name: team_name.map(str::to_owned),
            sources: card.sources.clone(),
        }
    }

    /// The entry for a Specialist recruited, in the season it was recruited in, by the team that
    /// recruited it.
    pub fn for_specialist(
        card: &SpecialistCard,
        season_year: &str,
        team_name: Option<&str>,
    ) -> JournalEntry {
        JournalEntry {
            kind: JournalEntryKind::Specialist,
            title: or_id(&card.title, card.role.name()),
            text: paragraphs(&[&card.card_text, &card.historical_note]),
            art_key: card.art_key.clone(),
            season_year: season_year.to_owned(),
            team_name: team_name.map(str::to_owned),
            sources: card.sources.clone(),
        }
    }

    /// The entry for a published report, by the team that published it.
    pub fn for_report(report: &Report, team_name: Option<&str>) -> JournalEntry {
        let kind = match report.kind {
            ReportKind::Stratigraphy => "A stratigraphy report",
            ReportKind::Sequence => "A sequence report",
            ReportKind::Plain => "A report",
        };
        let titles: Vec<String> = report
            .cards
            .iter()
            .map(|c| or_id(&c.title, &c.id))
            .collect();
        let summary = format!(
            "{kind} of {} {}: {}. It scored {} points.",
            report.cards.len(),
            if report.cards.len() == 1 {
                "find"
            } else {
                "finds"
            },
            titles.join(", "),
            report.points
        );
        let mut sources: Vec<&str> = Vec::new();
        for card in &report.cards {
            if !is_blank(&card.sources) && !sources.contains(&card.sources.as_str()) {
                sources.push(&card.sources);
            }
        }

        JournalEntry {
            kind: JournalEntryKind::Report,
            title: match team_name {
                Some(team) => format!("{team}: {}", report.title()),
                None => report.title(),
            },
            text: summary,
            art_key: String::new(),
            season_year: report.season_year.clone(),
            team_name: team_name.map(str::to_owned),
            sources: sources.join("; "),
        }
    }
}

fn is_blank(text: &str) -> bool {
    text.trim().is_empty()
}

fn or_id(title: &str, id: &str) -> String {
    if title.is_empty() {
        id.to_owned()
    } else {
        title.to_owned()
    }
}

fn cuneiform(signs: &str, reading: &str) -> String {
    if is_blank(signs) {
        String::new()
    } else {
        join(" - ", &[signs, reading])
    }
}

fn labelled(label: &str, value: &str) -> String {
    if is_blank(value) {
        String::new()
    } else {
        format!("{label}: {value}")
    }
}

fn join(separator: &str, parts: &[&str]) -> String {
    parts
        .iter()
        .filter(|p| !is_blank(p))
        .copied()
        .collect::<Vec<&str>>()
        .join(separator)
}

fn paragraphs(parts: &[&str]) -> String {
    join("\n\n", parts)
}
