//! The content checks of the desktop game's `CatalogIntegrityTests` (all but the one that needs the
//! art catalog, which is not part of the rules), and a few of this crate's own.

use std::collections::HashSet;

use crate::cards::{depth_tiers, FavorEffect, Period, SeasonEffect, SpecialistRole};
use crate::content::{self, upper_invariant};
use crate::engine::CatalogSnapshot;

#[test]
fn decks_have_the_sizes_the_design_asks_for() {
    assert!(content::discoveries().len() > 59);
    assert_eq!(content::seasons().len(), 12);
    assert_eq!(content::favors().len(), 16);
    assert_eq!(content::specialists().len(), 18);
    assert_eq!(content::teams().len(), 8);
    assert_eq!(content::periods().len(), Period::ALL.len());
    assert!(content::prologue().len() > 3);
    assert!(content::epilogue().len() > 3);
}

#[test]
fn discovery_ids_are_unique_and_every_tier_has_four_cards() {
    let ids: Vec<&str> = content::discoveries()
        .iter()
        .map(|c| c.id.as_str())
        .collect();
    assert_eq!(ids.iter().collect::<HashSet<_>>().len(), ids.len());
    for tier in depth_tiers::SHALLOWEST..=depth_tiers::DEEPEST {
        assert!(
            content::discoveries()
                .iter()
                .filter(|c| c.tier == tier)
                .count()
                > 3,
            "tier {tier}"
        );
    }

    assert!(
        content::discoveries()
            .iter()
            .filter(|c| c.is_starred)
            .count()
            > 5
    );
}

#[test]
fn every_discovery_carries_its_texts_and_sources() {
    for card in content::discoveries() {
        assert!(!card.title.trim().is_empty(), "{}", card.id);
        assert!(card.card_text.encode_utf16().count() > 80, "{}", card.id);
        assert!(
            card.long_text.encode_utf16().count() > card.card_text.encode_utf16().count(),
            "{}",
            card.id
        );
        assert!(!card.sources.trim().is_empty(), "{}", card.id);
        assert!(!card.excavated_by.trim().is_empty(), "{}", card.id);
        assert!(!card.season_found.trim().is_empty(), "{}", card.id);
        assert!(!card.where_now.trim().is_empty(), "{}", card.id);
        assert!(!card.approximate_date.trim().is_empty(), "{}", card.id);
        assert!(
            card.cuneiform.is_empty() || !card.cuneiform_reading.is_empty(),
            "{}",
            card.id
        );
        assert!(
            !card.cuneiform.is_empty() || card.cuneiform_reading.is_empty(),
            "{}",
            card.id
        );
    }
}

#[test]
fn cuneiform_fields_hold_only_cuneiform_signs() {
    let fields = content::discoveries()
        .iter()
        .map(|c| (c.id.as_str(), c.cuneiform.as_str()))
        .chain(
            content::tablets()
                .iter()
                .map(|c| (c.id.as_str(), c.cuneiform.as_str())),
        )
        .chain(
            content::glossary()
                .iter()
                .map(|g| (g.word.as_str(), g.cuneiform.as_str())),
        );
    for (id, cuneiform) in fields {
        for c in cuneiform.chars() {
            let v = c as u32;
            let in_block = (0x12000..=0x1254F).contains(&v) || c == ' ' || v == 0x1D48;
            assert!(in_block, "{id}: U+{v:X}");
        }
    }
}

#[test]
fn seasons_run_in_order_from_1912_to_1939() {
    let seasons = content::seasons();
    assert_eq!(
        seasons.iter().map(|s| s.index).collect::<Vec<_>>(),
        (0..12).collect::<Vec<_>>()
    );
    assert_eq!(seasons[0].year, "1912/13");
    assert_eq!(seasons[1].year, "1928/29");
    assert_eq!(seasons[11].year, "1938/39");
    assert_eq!(seasons[11].effect, SeasonEffect::FinalSeason);
    assert_eq!(
        seasons
            .iter()
            .map(|s| s.art_key.as_str())
            .collect::<HashSet<_>>()
            .len(),
        12
    );
    for season in seasons {
        assert!(season.story.encode_utf16().count() > 60, "{}", season.year);
        assert!(!season.director.trim().is_empty(), "{}", season.year);
        assert!(!season.sources.trim().is_empty(), "{}", season.year);
    }
}

#[test]
fn the_seasons_carry_the_design_table() {
    let expected = [
        (
            "1912/13",
            "The Ottoman Permit",
            "Julius Jordan and Conrad Preusser",
            SeasonEffect::FreeSurvey,
        ),
        (
            "1928/29",
            "Back to Uruk",
            "Julius Jordan",
            SeasonEffect::GainWorker,
        ),
        (
            "1929/30",
            "Christmas in the Dig House",
            "Julius Jordan",
            SeasonEffect::KassiteCheaper,
        ),
        (
            "1930/31",
            "The Deep Trench",
            "Julius Jordan",
            SeasonEffect::DeepCheaper,
        ),
        (
            "1931/32",
            "The Mudbrick Lads",
            "Arnold Nöldeke",
            SeasonEffect::RerollOnce,
        ),
        (
            "1932/33",
            "Andrae's Wish",
            "Arnold Nöldeke",
            SeasonEffect::StudyDrawsTwo,
        ),
        (
            "1933/34",
            "Heinrich's Winter",
            "Ernst Heinrich",
            SeasonEffect::RecruitCheaper,
        ),
        (
            "1934/35",
            "Money Grows Short",
            "Arnold Nöldeke",
            SeasonEffect::WorkersCapped,
        ),
        (
            "1935/36",
            "Unrest Near Samawa",
            "Arnold Nöldeke",
            SeasonEffect::None,
        ),
        (
            "1936/37",
            "The Money Fights",
            "Arnold Nöldeke",
            SeasonEffect::PublishBonus,
        ),
        (
            "1937/38",
            "The Dating Trench",
            "Arnold Nöldeke",
            SeasonEffect::FreeSurvey,
        ),
        (
            "1938/39",
            "The Last Permit",
            "Arnold Nöldeke",
            SeasonEffect::FinalSeason,
        ),
    ];
    for (season, (year, title, director, effect)) in content::seasons().iter().zip(expected) {
        assert_eq!(
            (
                season.year.as_str(),
                season.title.as_str(),
                season.director.as_str(),
                season.effect
            ),
            (year, title, director, effect)
        );
    }
}

#[test]
fn favors_cycle_every_effect_twice_with_a_fact_each() {
    for effect in FavorEffect::ALL {
        assert_eq!(
            content::favors()
                .iter()
                .filter(|f| f.effect == *effect)
                .count(),
            2,
            "{effect}"
        );
    }

    assert_eq!(
        content::favors()
            .iter()
            .map(|f| f.fact.as_str())
            .collect::<HashSet<_>>()
            .len(),
        16
    );
}

#[test]
fn specialists_cover_every_role_three_times_with_distinct_notes() {
    for role in SpecialistRole::ALL {
        let cards: Vec<_> = content::specialists()
            .iter()
            .filter(|s| s.role == *role)
            .collect();
        assert_eq!(cards.len(), 3, "{role}");
        assert_eq!(
            cards
                .iter()
                .map(|c| c.historical_note.as_str())
                .collect::<HashSet<_>>()
                .len(),
            3,
            "{role}"
        );
        assert_eq!(
            cards.iter().map(|c| c.cost).collect::<HashSet<_>>().len(),
            1,
            "{role}"
        );
    }
}

#[test]
fn the_specialists_cost_what_the_design_says() {
    let cost = |role: SpecialistRole| {
        content::specialists()
            .iter()
            .find(|s| s.role == role)
            .unwrap()
            .cost
    };
    assert_eq!(cost(SpecialistRole::Foreman), 2);
    assert_eq!(cost(SpecialistRole::SmallFindsKeeper), 3);
    assert_eq!(cost(SpecialistRole::Surveyor), 3);
    assert_eq!(cost(SpecialistRole::Architect), 4);
    assert_eq!(cost(SpecialistRole::Photographer), 4);
    assert_eq!(cost(SpecialistRole::Epigrapher), 5);
}

#[test]
fn people_carry_ethics_notes_only_where_documented() {
    let noted: Vec<&str> = content::people()
        .iter()
        .filter(|p| !p.ethics_note.is_empty())
        .map(|p| p.id.as_str())
        .collect();
    assert!(noted.iter().any(|id| id.contains("jordan")));
    assert!(noted.iter().any(|id| id.contains("falkenstein")));
    assert!(noted.len() < 4);
}

#[test]
fn headlines_fall_back_to_the_title_in_capitals() {
    let pair = content::headline_for("no-such-id", "The Limestone Temple");
    assert_eq!(pair.headline, "THE LIMESTONE TEMPLE FOUND AT WARKA");
    assert_eq!(
        content::headline_for("", "").headline,
        "A DISCOVERY AT WARKA"
    );
}

#[test]
fn quotations_include_jordans_descent_passage() {
    assert!(content::quotations().iter().any(|q| q
        .text
        .contains("could scarcely have found a more dignified or more beautiful")));
    assert!(
        content::quotations()
            .iter()
            .filter(|q| q.is_primary)
            .count()
            > 20
    );
}

#[test]
fn every_discovery_and_season_has_three_distinct_headline_editions_and_the_paper_has_bylines() {
    let ids: Vec<(&str, &str)> = content::discoveries()
        .iter()
        .map(|c| (c.id.as_str(), c.title.as_str()))
        .chain(
            content::seasons()
                .iter()
                .map(|s| (s.year.as_str(), s.title.as_str())),
        )
        .collect();
    let mut banners: Vec<String> = Vec::new();
    for (id, title) in ids {
        let count = content::headline_variant_count(id);
        assert!(count > 2, "{id}");
        for edition in 0..count as i32 {
            let pair = content::headline_for_edition(id, title, edition);
            assert!(!pair.headline.trim().is_empty(), "{id}");
            assert_eq!(pair.headline, upper_invariant(&pair.headline), "{id}");
            assert!(!pair.sub_head.trim().is_empty(), "{id}");
            banners.push(pair.headline);
        }

        // The edition index wraps, so any edition is a valid pick.
        assert_eq!(
            content::headline_for_edition(id, title, count as i32),
            content::headline_for_edition(id, title, 0)
        );
        assert_eq!(
            content::headline_for_edition(id, title, -1),
            content::headline_for_edition(id, title, count as i32 - 1)
        );
    }

    assert_eq!(banners.iter().collect::<HashSet<_>>().len(), banners.len());
    assert!(content::bylines().len() > 7);
    assert_eq!(
        content::bylines()[0],
        "From our correspondent with the expedition"
    );
}

#[test]
fn the_snapshot_finds_the_mask_of_warka_and_orders_the_seasons() {
    use crate::engine::CardCatalog;

    let snapshot = CatalogSnapshot::from_catalog();

    assert_eq!(
        snapshot.final_season_discovery_id(),
        Some(CatalogSnapshot::MASK_OF_WARKA_KEY)
    );
    assert_eq!(snapshot.discoveries().len(), content::discoveries().len());
    assert!(snapshot
        .seasons()
        .windows(2)
        .all(|w| w[0].index < w[1].index));
    let mask = snapshot
        .discoveries()
        .iter()
        .find(|d| d.id == "mask-of-warka")
        .unwrap();
    assert!(mask.is_starred);
}

#[test]
fn names_keep_their_diacritics_and_her_capitals() {
    assert!(content::people().iter().any(|p| p.name == "Arnold Nöldeke"));
    assert!(content::prologue()[1].contains("Loftus Façade"));
    assert!(content::glossary()
        .iter()
        .any(|g| g.word == "Eanna (é-anna)"));
    assert!(content::favors()
        .iter()
        .any(|f| f.fact.contains("She has half of it, 15.")));
    assert!(content::discoveries()
        .iter()
        .any(|d| d.card_text.contains("Holy Inanna's first great temple")));
}
