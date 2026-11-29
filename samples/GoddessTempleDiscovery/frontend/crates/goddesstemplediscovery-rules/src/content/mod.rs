//! Every card and every text in the game, as data (the desktop `GoddessTempleDiscovery.Rules.Content.Catalog`).
//!
//! The files beside this one each hold one deck or one table, converted once from the desktop
//! game's catalog with every string copied byte for byte; this file holds the doorway. The content
//! is documented: every entry carries its sources. The tables are built the first time any of them
//! is read and then kept for the life of the program.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::cards::{
    DiscoveryCard, FavorCard, GlossaryEntry, PeriodInfo, PersonCard, Quotation, SeasonCard,
    SpecialistCard, TabletCard, TeamProfile,
};

mod discoveries;
mod discoveries2;
mod favors;
mod glossary;
mod headline_variants;
mod headlines;
mod headlines2;
mod people;
mod periods;
mod prologue;
mod quotations;
mod seasons;
mod specialists;
mod tablets;
mod teams;

/// A headline and its sub-head, as a newspaper would print them, with the writer's byline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeadlinePair {
    /// The banner, in capitals.
    pub headline: String,
    /// One sentence under the banner.
    pub sub_head: String,
    /// The byline, such as "From our correspondent at the dig"; `None` means the paper's default.
    pub byline: Option<String>,
}

impl HeadlinePair {
    /// A headline pair.
    pub fn new(
        headline: impl Into<String>,
        sub_head: impl Into<String>,
        byline: Option<String>,
    ) -> HeadlinePair {
        HeadlinePair {
            headline: headline.into(),
            sub_head: sub_head.into(),
            byline,
        }
    }
}

fn s(text: &str) -> String {
    text.to_owned()
}

fn hp(headline: &str, sub_head: &str, byline: Option<&str>) -> HeadlinePair {
    HeadlinePair::new(headline, sub_head, byline.map(s))
}

struct CatalogData {
    discoveries: Vec<DiscoveryCard>,
    tablets: Vec<TabletCard>,
    specialists: Vec<SpecialistCard>,
    seasons: Vec<SeasonCard>,
    favors: Vec<FavorCard>,
    teams: Vec<TeamProfile>,
    people: Vec<PersonCard>,
    periods: Vec<PeriodInfo>,
    glossary: Vec<GlossaryEntry>,
    quotations: Vec<Quotation>,
    headline_table: HashMap<String, HeadlinePair>,
    headline_variants: HashMap<String, Vec<HeadlinePair>>,
    bylines: Vec<String>,
}

fn data() -> &'static CatalogData {
    static DATA: OnceLock<CatalogData> = OnceLock::new();
    DATA.get_or_init(|| {
        let mut discoveries = discoveries::discovery_cards();
        discoveries.extend(discoveries2::more_discovery_cards());
        let mut headline_table: HashMap<String, HeadlinePair> = headlines::first_pass_headlines()
            .into_iter()
            .map(|(id, pair)| (s(id), pair))
            .collect();
        let mut headline_variants = HashMap::new();
        let mut bylines = vec![s("From our correspondent with the expedition")];
        headline_variants::add_first_pass_headline_variants(&mut headline_variants, &mut bylines);
        headlines2::add_second_pass_headlines(&mut headline_table, &mut headline_variants);
        CatalogData {
            discoveries,
            tablets: tablets::tablet_cards(),
            specialists: specialists::specialist_cards(),
            seasons: seasons::season_cards(),
            favors: favors::favor_cards(),
            teams: teams::team_profiles(),
            people: people::person_cards(),
            periods: periods::period_infos(),
            glossary: glossary::glossary_entries(),
            quotations: quotations::quotation_list(),
            headline_table,
            headline_variants,
            bylines,
        }
    })
}

/// The Site deck: one card per real discovery, from both content passes.
pub fn discoveries() -> &'static [DiscoveryCard] {
    &data().discoveries
}

/// The Tablet deck.
pub fn tablets() -> &'static [TabletCard] {
    &data().tablets
}

/// The Expedition deck: the six roles, each repeated as the design says.
pub fn specialists() -> &'static [SpecialistCard] {
    &data().specialists
}

/// The twelve seasons, in order.
pub fn seasons() -> &'static [SeasonCard] {
    &data().seasons
}

/// The Favor deck.
pub fn favors() -> &'static [FavorCard] {
    &data().favors
}

/// The fictional teams.
pub fn teams() -> &'static [TeamProfile] {
    &data().teams
}

/// The real people of the excavations.
pub fn people() -> &'static [PersonCard] {
    &data().people
}

/// The periods of the timeline, in order.
pub fn periods() -> &'static [PeriodInfo] {
    &data().periods
}

/// The glossary.
pub fn glossary() -> &'static [GlossaryEntry] {
    &data().glossary
}

/// Quotations for loading lines.
pub fn quotations() -> &'static [Quotation] {
    &data().quotations
}

/// The prologue shown before the first season (the title, then the paragraphs).
pub fn prologue() -> &'static [&'static str] {
    prologue::PROLOGUE_PARAGRAPHS
}

/// The epilogue shown after the last season (the title, then the paragraphs).
pub fn epilogue() -> &'static [&'static str] {
    prologue::EPILOGUE_PARAGRAPHS
}

/// The bylines the paper uses when a headline carries none.
pub fn bylines() -> &'static [String] {
    &data().bylines
}

/// How many editions of a headline exist for an id: the first-pass pair plus the variants, or 1
/// for the fallback.
///
/// `id` is a discovery id or a season year such as "1930/31".
pub fn headline_variant_count(id: &str) -> usize {
    let data = data();
    if data.headline_table.contains_key(id) {
        1 + data.headline_variants.get(id).map_or(0, Vec::len)
    } else {
        1
    }
}

/// One edition of the headline for a discovery or a season: edition 0 is the first-pass pair,
/// further editions are the variants written as if by other editors; the index wraps (modulo
/// [`headline_variant_count`]), so any number is a valid choice.
///
/// `id` is a discovery id or a season year; `title` is the title to fall back on.
pub fn headline_for_edition(id: &str, title: &str, edition: i32) -> HeadlinePair {
    let count = headline_variant_count(id) as i64;
    let index = i64::from(edition).rem_euclid(count);
    if index == 0 {
        return headline_for(id, title);
    }

    match data().headline_variants.get(id) {
        Some(variants) => variants[(index - 1) as usize].clone(),
        None => headline_for(id, title),
    }
}

/// The newspaper headline for a discovery or a season: the written one when the content supplies
/// it, otherwise one made from the title ("THE LIMESTONE TEMPLE FOUND AT WARKA"), or "A DISCOVERY
/// AT WARKA" for an empty title.
///
/// `id` is a discovery id or a season year such as "1930/31"; `title` is the title to fall back on.
pub fn headline_for(id: &str, title: &str) -> HeadlinePair {
    if let Some(pair) = data().headline_table.get(id) {
        return pair.clone();
    }

    let banner = upper_invariant(title);
    if banner.is_empty() {
        HeadlinePair::new("A DISCOVERY AT WARKA", "", None)
    } else {
        HeadlinePair::new(banner + " FOUND AT WARKA", "", None)
    }
}

/// Capitals the way the desktop game makes them (.NET's invariant `ToUpper`: one character for one
/// character, so a letter whose capital is two letters, such as "ß", is kept as it is).
pub(crate) fn upper_invariant(text: &str) -> String {
    text.chars()
        .map(|c| {
            let mut upper = c.to_uppercase();
            match (upper.next(), upper.next()) {
                (Some(u), None) => u,
                _ => c,
            }
        })
        .collect()
}
