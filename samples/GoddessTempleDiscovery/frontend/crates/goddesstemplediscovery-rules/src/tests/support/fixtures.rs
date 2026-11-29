//! Small catalogs of made-up cards, so the tests never depend on the content.

use crate::cards::{
    DiscoveryCard, DiscoveryKind, FavorCard, FavorEffect, Period, SeasonCard, SeasonEffect,
    SpecialistCard, SpecialistRole, TabletCard, TabletKind, TeamProfile,
};
use crate::engine::{
    CatalogSnapshot, Difficulty, GameEngine, GameSetup, SeatKind, SeatSetup, Temperament,
};

pub(crate) const MASK_ID: &str = "mask-of-warka";

pub(crate) const DESIGN_EFFECTS: [SeasonEffect; 12] = [
    SeasonEffect::FreeSurvey,
    SeasonEffect::GainWorker,
    SeasonEffect::KassiteCheaper,
    SeasonEffect::DeepCheaper,
    SeasonEffect::RerollOnce,
    SeasonEffect::StudyDrawsTwo,
    SeasonEffect::RecruitCheaper,
    SeasonEffect::WorkersCapped,
    SeasonEffect::None,
    SeasonEffect::PublishBonus,
    SeasonEffect::FreeSurvey,
    SeasonEffect::FinalSeason,
];

pub(crate) const YEARS: [&str; 12] = [
    "1912/13", "1928/29", "1929/30", "1930/31", "1931/32", "1932/33", "1933/34", "1934/35",
    "1935/36", "1936/37", "1937/38", "1938/39",
];

fn tier_periods(tier: i32) -> &'static [Period] {
    match tier {
        1 => &[Period::Seleucid, Period::Parthian],
        2 => &[Period::NeoBabylonian, Period::Achaemenid],
        3 => &[Period::Kassite, Period::OldBabylonian],
        4 => &[Period::UrIII],
        5 => &[Period::EarlyDynastic, Period::Akkadian],
        6 => &[Period::JemdetNasr],
        7 | 8 => &[Period::LateUruk],
        9 => &[Period::MiddleUruk, Period::EarlyUruk, Period::Ubaid],
        _ => &[],
    }
}

/// A discovery of a tier, a Stratum of the tier's first period unless told otherwise.
pub(crate) fn discovery(id: &str, tier: i32) -> DiscoveryCard {
    discovery_full(id, tier, DiscoveryKind::Stratum, None, false)
}

/// A discovery of a tier and a kind.
pub(crate) fn discovery_of_kind(id: &str, tier: i32, kind: DiscoveryKind) -> DiscoveryCard {
    discovery_full(id, tier, kind, None, false)
}

/// A discovery of a tier and a period.
pub(crate) fn discovery_in(id: &str, tier: i32, period: Period) -> DiscoveryCard {
    discovery_full(id, tier, DiscoveryKind::Stratum, Some(period), false)
}

/// A star-marked discovery of a tier.
pub(crate) fn starred(id: &str, tier: i32) -> DiscoveryCard {
    discovery_full(id, tier, DiscoveryKind::Stratum, None, true)
}

pub(crate) fn discovery_full(
    id: &str,
    tier: i32,
    kind: DiscoveryKind,
    period: Option<Period>,
    starred: bool,
) -> DiscoveryCard {
    DiscoveryCard {
        id: id.to_owned(),
        title: format!("Find {id}"),
        kind,
        period: period.unwrap_or(tier_periods(tier)[0]),
        level: format!("Level of {id}"),
        approximate_date: "about 3000 BCE".to_owned(),
        tier,
        is_starred: starred,
        art_key: format!("art-{id}"),
        cuneiform: String::new(),
        cuneiform_reading: String::new(),
        card_text: format!("Card text of {id}."),
        long_text: format!("Long text of {id}."),
        excavated_by: "The test excavators".to_owned(),
        season_found: "winter 1930/31".to_owned(),
        where_now: "Test museum".to_owned(),
        sources: format!("Source of {id}"),
        headline: String::new(),
        sub_head: String::new(),
    }
}

pub(crate) fn tablet(id: &str, kind: TabletKind) -> TabletCard {
    TabletCard {
        id: id.to_owned(),
        kind,
        title: format!("Tablet {id}"),
        art_key: format!("art-{id}"),
        cuneiform: String::new(),
        cuneiform_reading: String::new(),
        card_text: format!("Card text of {id}."),
        long_text: format!("Long text of {id}."),
        quote: String::new(),
        quote_attribution: String::new(),
        pronunciation: String::new(),
        sources: format!("Source of {id}"),
    }
}

pub(crate) fn specialist(role: SpecialistRole, cost: i32) -> SpecialistCard {
    SpecialistCard {
        role,
        title: format!("The {role}"),
        cost,
        art_key: format!("art-{role}"),
        card_text: format!("What the {role} does."),
        historical_note: "Who did it at Uruk.".to_owned(),
        sources: format!("Source of {role}"),
    }
}

pub(crate) fn favor(effect: FavorEffect) -> FavorCard {
    FavorCard {
        id: format!("favor-{effect}"),
        title: format!("Favor {effect}"),
        effect,
        effect_text: format!("Gift {effect}."),
        fact: format!("Fact {effect}."),
        art_key: "art-favor".to_owned(),
        sources: format!("Source of favor {effect}"),
    }
}

pub(crate) fn season(index: usize, effect: SeasonEffect) -> SeasonCard {
    SeasonCard {
        index,
        year: YEARS[index % YEARS.len()].to_owned(),
        title: format!("Season {index}"),
        director: format!("Director {index}"),
        story: format!("Story {index}."),
        long_story: format!("Long story {index}."),
        effect,
        effect_text: format!("Effect {effect}."),
        art_key: format!("art-season-{index}"),
        sources: format!("Source of season {index}"),
        headline: String::new(),
        sub_head: String::new(),
    }
}

/// 36 discoveries (four per tier, the kinds cycling, two starred, the Mask among tier 6).
pub(crate) fn discoveries() -> Vec<DiscoveryCard> {
    let kinds = DiscoveryKind::ALL;
    let mut list = Vec::new();
    let mut k = 0;
    for tier in 1..=9 {
        for n in 0..4usize {
            let periods = tier_periods(tier);
            if tier == 6 && n == 0 {
                list.push(discovery_full(
                    MASK_ID,
                    6,
                    DiscoveryKind::Object,
                    Some(Period::JemdetNasr),
                    true,
                ));
                continue;
            }

            list.push(discovery_full(
                &format!("d-{tier}-{n}"),
                tier,
                kinds[k % kinds.len()],
                Some(periods[n % periods.len()]),
                tier == 7 && n < 2,
            ));
            k += 1;
        }
    }

    list
}

/// Three tablets of each kind (12).
pub(crate) fn tablets() -> Vec<TabletCard> {
    tablets_per_kind(3)
}

pub(crate) fn tablets_per_kind(per_kind: usize) -> Vec<TabletCard> {
    TabletKind::ALL
        .iter()
        .flat_map(|kind| (0..per_kind).map(move |n| tablet(&format!("t-{kind}-{n}"), *kind)))
        .collect()
}

/// One specialist of each role, in the desktop fixture's order.
pub(crate) fn specialists() -> Vec<SpecialistCard> {
    vec![
        specialist(SpecialistRole::Architect, 4),
        specialist(SpecialistRole::Epigrapher, 4),
        specialist(SpecialistRole::SmallFindsKeeper, 3),
        specialist(SpecialistRole::Photographer, 3),
        specialist(SpecialistRole::Foreman, 5),
        specialist(SpecialistRole::Surveyor, 2),
    ]
}

pub(crate) fn teams() -> Vec<TeamProfile> {
    let team = |id: &str, name: &str, art: &str, colour: &str, motto: &str| TeamProfile {
        id: id.to_owned(),
        name: name.to_owned(),
        art_key: art.to_owned(),
        colour: colour.to_owned(),
        motto: motto.to_owned(),
    };
    vec![
        team(
            "team-reed",
            "Reed Gate Expedition",
            "art-reed",
            "#AA3322",
            "Motto one",
        ),
        team(
            "team-star",
            "Star of Evening Expedition",
            "art-star",
            "#2233AA",
            "Motto two",
        ),
        team(
            "team-lion",
            "Lion Expedition",
            "art-lion",
            "#22AA33",
            "Motto three",
        ),
        team(
            "team-boat",
            "Boat of Heaven Expedition",
            "art-boat",
            "#AA22AA",
            "Motto four",
        ),
    ]
}

/// Every Favor effect once.
pub(crate) fn all_favors() -> Vec<FavorCard> {
    FavorEffect::ALL.iter().map(|e| favor(*e)).collect()
}

/// A catalog with the given season effects and Favors, and the standard decks.
pub(crate) fn catalog_with(effects: &[SeasonEffect], favors: Vec<FavorCard>) -> CatalogSnapshot {
    CatalogSnapshot::new(
        discoveries(),
        tablets(),
        specialists(),
        effects
            .iter()
            .enumerate()
            .map(|(i, e)| season(i, *e))
            .collect(),
        favors,
        teams(),
        Some(MASK_ID.to_owned()),
    )
}

/// The design's twelve seasons and every Favor.
pub(crate) fn catalog() -> CatalogSnapshot {
    catalog_with(&DESIGN_EFFECTS, all_favors())
}

/// Twelve seasons, the first ones as given, the rest without effect.
pub(crate) fn effects(first: &[SeasonEffect]) -> [SeasonEffect; 12] {
    let mut list = [SeasonEffect::None; 12];
    list[..first.len()].copy_from_slice(first);
    list
}

/// The options a test sets up a game with.
#[derive(Clone)]
pub(crate) struct SetupOptions {
    pub(crate) seats: usize,
    pub(crate) seed: i32,
    pub(crate) turns_per_season: i32,
    pub(crate) difficulty: Difficulty,
    pub(crate) kind: SeatKind,
    pub(crate) temperaments: Option<Vec<Temperament>>,
}

impl Default for SetupOptions {
    fn default() -> SetupOptions {
        SetupOptions {
            seats: 2,
            seed: 7,
            turns_per_season: 2,
            difficulty: Difficulty::Standard,
            kind: SeatKind::Computer,
            temperaments: None,
        }
    }
}

pub(crate) fn setup_with(o: &SetupOptions) -> GameSetup {
    let teams = teams();
    let seats = (0..o.seats)
        .map(|i| {
            let temperament = match &o.temperaments {
                None => Temperament::ALL[i % 3],
                Some(t) => t[i % t.len()],
            };
            SeatSetup::new(
                "",
                Some(teams[i % teams.len()].id.clone()),
                o.kind,
                temperament,
            )
        })
        .collect();
    GameSetup {
        seats,
        turns_per_season: o.turns_per_season,
        difficulty: o.difficulty,
        seed: Some(o.seed),
    }
}

/// The default setup: two computer seats, seed 7, two turns a season, Standard.
pub(crate) fn setup() -> GameSetup {
    setup_with(&SetupOptions::default())
}

/// The options an engine is made with.
#[derive(Clone)]
pub(crate) struct EngineOptions {
    pub(crate) effects: [SeasonEffect; 12],
    pub(crate) seats: usize,
    pub(crate) seed: i32,
    pub(crate) difficulty: Difficulty,
    pub(crate) turns_per_season: i32,
    pub(crate) catalog: Option<CatalogSnapshot>,
}

impl Default for EngineOptions {
    fn default() -> EngineOptions {
        EngineOptions {
            effects: effects(&[]),
            seats: 2,
            seed: 7,
            difficulty: Difficulty::Standard,
            turns_per_season: 2,
            catalog: None,
        }
    }
}

/// An engine on a catalog whose seasons have no effect unless given, and with no Favors (so
/// doubles change nothing).
pub(crate) fn engine_with(o: EngineOptions) -> GameEngine {
    let setup = setup_with(&SetupOptions {
        seats: o.seats,
        seed: o.seed,
        turns_per_season: o.turns_per_season,
        difficulty: o.difficulty,
        ..SetupOptions::default()
    });
    let catalog = o
        .catalog
        .unwrap_or_else(|| catalog_with(&o.effects, Vec::new()));
    GameEngine::new(setup, Some(&catalog)).expect("a playable setup")
}

/// The default engine.
pub(crate) fn engine() -> GameEngine {
    engine_with(EngineOptions::default())
}

/// An engine whose first season has the given effect.
pub(crate) fn engine_in(effect: SeasonEffect) -> GameEngine {
    engine_with(EngineOptions {
        effects: effects(&[effect]),
        ..EngineOptions::default()
    })
}
