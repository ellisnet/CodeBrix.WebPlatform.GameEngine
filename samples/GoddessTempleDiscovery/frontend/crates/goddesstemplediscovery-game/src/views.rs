//! What the inspector shows of a card: a page of the Warka Herald (the desktop game's `CardViews` and `CardView`).
//! The texts, the facts and the newspaper headline of the edition this game prints; the pictures are the page's
//! own business (the web page shows the art file the backend serves).

use goddesstemplediscovery_rules::cards::{depth_tiers, DiscoveryCard, FavorCard, PersonCard, SeasonCard, SpecialistCard, TabletCard};
use goddesstemplediscovery_rules::editions;

use crate::cards::{n, period_name, role_key, role_name, tablet_kind_name, year_of};
use crate::composer::{face_key, favor_face_key, season_face_key, specialist_face_key};

/// The kind of card a view shows; it chooses the page's layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CardKind {
    /// A discovery: an EXTRA! edition.
    #[default]
    Discovery,
    /// A season: the front page.
    Season,
    /// A tablet: a column of the Learned Society.
    Tablet,
    /// A favor: a small boxed notice.
    Favor,
    /// A specialist.
    Specialist,
    /// A real person of the excavations.
    Person,
}

/// One line of THE RECORD box.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactLine {
    /// The label.
    pub label: String,
    /// The value.
    pub value: String,
}

fn fact(label: &str, value: impl Into<String>) -> FactLine {
    FactLine { label: label.to_string(), value: value.into() }
}

/// Everything the inspector prints of a card.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CardView {
    /// The card's id.
    pub id: String,
    /// The title.
    pub title: String,
    /// The kind.
    pub kind: CardKind,
    /// The kind line, such as "Discovery · Building".
    pub kind_label: String,
    /// The period line.
    pub period: String,
    /// The art key.
    pub art_key: String,
    /// The face key of the card's composed face (empty for none).
    pub face_key: String,
    /// The cuneiform line.
    pub cuneiform: String,
    /// Its reading.
    pub cuneiform_reading: String,
    /// The first column.
    pub card_text: String,
    /// The second column.
    pub long_text: String,
    /// THE RECORD.
    pub facts: Vec<FactLine>,
    /// A quotation.
    pub quote: String,
    /// Its attribution.
    pub quote_attribution: String,
    /// SOURCES.
    pub sources: String,
    /// The banner headline.
    pub headline: String,
    /// The sub-head.
    pub sub_head: String,
    /// The dateline.
    pub dateline: String,
    /// The byline.
    pub byline: String,
    /// The photograph's caption.
    pub caption: String,
    /// WHERE IT IS NOW.
    pub where_now: String,
    /// One of Her stars.
    pub is_starred: bool,
    /// Seconds before the page closes itself; 0 to stay.
    pub auto_close_seconds: f64,
}

impl CardView {
    /// The edition line over the headline.
    pub fn edition_line(&self) -> &'static str {
        match self.kind {
            CardKind::Discovery => "EXTRA! · SPECIAL EDITION",
            CardKind::Season => "FRONT PAGE",
            CardKind::Tablet => "THE LEARNED SOCIETY · PROCEEDINGS",
            CardKind::Favor => "A NOTICE",
            _ => "THE ARCHIVE",
        }
    }

    /// The cuneiform line as the page prints it: the signs and the reading, or empty.
    pub fn cuneiform_line(&self) -> String {
        if self.cuneiform.trim().is_empty() {
            return String::new();
        }
        if self.cuneiform_reading.trim().is_empty() {
            self.cuneiform.clone()
        } else {
            format!("{}  —  {}", self.cuneiform, self.cuneiform_reading)
        }
    }

    /// The quotation as the page prints it, or empty.
    pub fn quote_line(&self) -> String {
        if self.quote.trim().is_empty() {
            return String::new();
        }
        let attribution = if self.quote_attribution.trim().is_empty() { String::new() } else { format!("  — {}", self.quote_attribution) };
        format!("“{}”{attribution}", self.quote)
    }

    /// The facts with a value.
    pub fn shown_facts(&self) -> Vec<&FactLine> {
        self.facts.iter().filter(|f| !f.value.trim().is_empty()).collect()
    }

    /// The masthead shows (every kind but a tablet's column, which has the Learned Society's).
    pub fn shows_masthead(&self) -> bool {
        self.kind != CardKind::Tablet
    }

    /// The notice wordmark shows (seasons and favors).
    pub fn shows_notice(&self) -> bool {
        matches!(self.kind, CardKind::Season | CardKind::Favor)
    }

    /// The WHERE IT IS NOW box shows (discoveries).
    pub fn shows_record(&self) -> bool {
        self.kind == CardKind::Discovery
    }

    /// The EXTRA! badge shows (Her starred discoveries).
    pub fn shows_extra(&self) -> bool {
        self.is_starred && self.kind == CardKind::Discovery
    }
}

/// The view of a discovery: an EXTRA! edition.
pub fn discovery(card: &DiscoveryCard, season_year: &str, team_name: Option<&str>, where_now: Option<&str>, auto_close: f64, seed: i32) -> CardView {
    let headline = editions::for_discovery(seed, card);
    let mut facts = vec![
        fact("Excavated by", card.excavated_by.clone()),
        fact("Season found", card.season_found.clone()),
        fact("Level", card.level.clone()),
        fact("Date", card.approximate_date.clone()),
        fact("Dig Number", n(card.dig_number())),
        fact("Points", n(card.points())),
        fact("Layer", depth_tiers::name(card.tier)),
    ];
    if let Some(team) = team_name.filter(|t| !t.trim().is_empty()) {
        facts.push(fact("In this game", format!("{team}{}", if season_year.trim().is_empty() { String::new() } else { format!(", winter {season_year}") })));
    }
    if let Some(w) = where_now.filter(|w| !w.trim().is_empty()) {
        facts.push(fact("On the table", w));
    }
    if card.is_starred {
        facts.push(fact("Her star", "One of Holy Inanna's own finds"));
    }
    let year = if season_year.trim().is_empty() { year_of(&card.season_found) } else { season_year.to_string() };
    CardView {
        id: card.id.clone(),
        title: card.title.clone(),
        kind: CardKind::Discovery,
        kind_label: format!("Discovery · {}", card.kind.name()),
        period: format!("{}, {}", period_name(card.period), card.approximate_date),
        art_key: card.art_key.clone(),
        face_key: face_key(&card.id),
        cuneiform: card.cuneiform.clone(),
        cuneiform_reading: card.cuneiform_reading.clone(),
        card_text: card.card_text.clone(),
        long_text: card.long_text.clone(),
        facts,
        sources: card.sources.clone(),
        headline: headline.headline,
        sub_head: headline.sub_head,
        dateline: editions::dateline(&year),
        byline: headline.byline.unwrap_or_default(),
        caption: format!("{}. {}; {}.", editions::short_title(&card.title), card.level, card.approximate_date),
        where_now: card.where_now.clone(),
        is_starred: card.is_starred,
        auto_close_seconds: auto_close,
        ..CardView::default()
    }
}

/// The view of a season: the front page.
pub fn season(card: &SeasonCard, auto_close: f64, seed: i32) -> CardView {
    let headline = editions::for_season(seed, card);
    CardView {
        id: card.year.clone(),
        title: card.title.clone(),
        kind: CardKind::Season,
        kind_label: format!("Season {}", card.year),
        period: format!("Winter {}", card.year),
        art_key: card.art_key.clone(),
        face_key: season_face_key(card),
        card_text: card.story.clone(),
        long_text: card.long_story.clone(),
        facts: vec![fact("Director", card.director.clone()), fact("Season", card.year.clone()), fact("Effect", editions::effect_line(card))],
        sources: card.sources.clone(),
        headline: headline.headline,
        sub_head: headline.sub_head,
        dateline: editions::dateline(&card.year),
        byline: headline.byline.unwrap_or_default(),
        caption: format!("{}, winter {}.", card.title, card.year),
        where_now: editions::effect_line(card),
        auto_close_seconds: auto_close,
        ..CardView::default()
    }
}

/// The view of a tablet: a column of the Learned Society.
pub fn tablet(card: &TabletCard, season_year: &str, auto_close: f64) -> CardView {
    let mut facts = vec![
        fact("Kind", tablet_kind_name(card.kind)),
        fact("Worth", format!("{} points at the end; +{} on one dig when spent", n(TabletCard::POINT_VALUE), n(TabletCard::DIG_BONUS))),
    ];
    if !card.pronunciation.trim().is_empty() {
        facts.push(fact("Say it", card.pronunciation.clone()));
    }
    CardView {
        id: card.id.clone(),
        title: card.title.clone(),
        kind: CardKind::Tablet,
        kind_label: format!("Tablet · {}", tablet_kind_name(card.kind)),
        art_key: card.art_key.clone(),
        face_key: face_key(&card.id),
        cuneiform: card.cuneiform.clone(),
        cuneiform_reading: card.cuneiform_reading.clone(),
        card_text: card.card_text.clone(),
        long_text: card.long_text.clone(),
        facts,
        quote: card.quote.clone(),
        quote_attribution: card.quote_attribution.clone(),
        sources: card.sources.clone(),
        headline: card.title.to_uppercase(),
        sub_head: editions::first_sentence(&card.card_text),
        dateline: editions::dateline(season_year),
        byline: "A paper read before the Learned Society".to_string(),
        caption: format!("{}.", card.title),
        auto_close_seconds: auto_close,
        ..CardView::default()
    }
}

/// The view of a favor: a small boxed notice.
pub fn favor(card: &FavorCard, season_year: &str, team_name: Option<&str>, auto_close: f64) -> CardView {
    CardView {
        id: card.id.clone(),
        title: card.title.clone(),
        kind: CardKind::Favor,
        kind_label: "Favor of the Goddess".to_string(),
        art_key: card.art_key.clone(),
        face_key: favor_face_key(card),
        card_text: card.effect_text.clone(),
        long_text: card.fact.clone(),
        facts: vec![fact("The gift", card.effect_text.clone()), fact("Favored", team_name.unwrap_or(""))],
        sources: card.sources.clone(),
        headline: format!("THE GODDESS FAVORS {}", team_name.unwrap_or("AN EXPEDITION").to_uppercase()),
        sub_head: card.title.clone(),
        dateline: editions::dateline(season_year),
        byline: "A notice to all expeditions".to_string(),
        caption: format!("{}.", card.title),
        auto_close_seconds: auto_close,
        ..CardView::default()
    }
}

/// The view of a specialist.
pub fn specialist(card: &SpecialistCard) -> CardView {
    CardView {
        id: role_key(card.role),
        title: card.title.clone(),
        kind: CardKind::Specialist,
        kind_label: format!("Specialist · {}", role_name(card.role)),
        art_key: card.art_key.clone(),
        face_key: specialist_face_key(card.role),
        card_text: card.card_text.clone(),
        long_text: card.historical_note.clone(),
        facts: vec![fact("Cost", n(card.cost)), fact("Role", role_name(card.role))],
        sources: card.sources.clone(),
        headline: format!("{} JOINS THE DIG", card.title.to_uppercase()),
        sub_head: card.card_text.clone(),
        dateline: editions::dateline(""),
        byline: "From the expedition's staff list".to_string(),
        caption: format!("{}.", card.title),
        ..CardView::default()
    }
}

/// The view of a real person of the excavations.
pub fn person(card: &PersonCard) -> CardView {
    let mut facts = vec![fact("Dates", card.dates.clone()), fact("Role", card.role.clone())];
    if !card.ethics_note.trim().is_empty() {
        facts.push(fact("The record", card.ethics_note.clone()));
    }
    CardView {
        id: card.id.clone(),
        title: card.name.clone(),
        kind: CardKind::Person,
        kind_label: "Person of the excavations".to_string(),
        art_key: card.art_key.clone(),
        card_text: card.card_text.clone(),
        long_text: card.long_text.clone(),
        facts,
        sources: card.sources.clone(),
        headline: card.name.to_uppercase(),
        sub_head: card.role.clone(),
        dateline: editions::dateline(""),
        byline: "From the Warka Herald's archive".to_string(),
        caption: format!("{}.", card.name),
        ..CardView::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use goddesstemplediscovery_rules::cards::SeasonEffect;
    use goddesstemplediscovery_rules::content;

    #[test]
    fn a_discovery_view_is_a_newspaper_page() {
        let card = content::discoveries().iter().find(|d| d.is_starred).unwrap();

        let view = discovery(card, "1930/31", Some("The Lapis Road Society"), None, 6.0, 2718);

        assert_eq!(view.kind, CardKind::Discovery);
        assert_eq!(view.headline, editions::for_discovery(2718, card).headline);
        assert_eq!(Some(view.byline.clone()), editions::for_discovery(2718, card).byline);
        assert_eq!(view.dateline, "WARKA, IRAQ — WINTER 1930/31");
        assert!(view.is_starred && view.shows_extra());
        for label in ["Excavated by", "Dig Number", "Points"] {
            assert!(view.facts.iter().any(|f| f.label == label));
        }
        assert_eq!(view.auto_close_seconds, 6.0);
        assert_eq!(view.edition_line(), "EXTRA! · SPECIAL EDITION");
    }

    #[test]
    fn the_final_season_says_what_stays_in_the_crates_scores_half() {
        let s = content::seasons().iter().find(|s| s.effect == SeasonEffect::FinalSeason).unwrap();

        let view = season(s, 0.0, 0);

        assert!(view.facts.iter().find(|f| f.label == "Effect").unwrap().value.contains("publish what you can; what stays in the crates scores half"));
    }

    #[test]
    fn a_tablet_view_prints_its_point_value_from_the_rules() {
        let t = &content::tablets()[0];

        let view = tablet(t, "1912/13", 0.0);

        assert!(view.facts.iter().find(|f| f.label == "Worth").unwrap().value.starts_with(&format!("{} points", TabletCard::POINT_VALUE)));
        assert!(!view.shows_masthead());
    }

    #[test]
    fn a_favor_view_is_a_notice_naming_the_team() {
        let view = favor(&content::favors()[0], "1912/13", Some("Beta"), 0.0);
        assert_eq!(view.headline, "THE GODDESS FAVORS BETA");
        assert!(view.shows_notice());
    }
}
