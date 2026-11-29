//! The desktop game library's `EditionsTests` (all but the gallery one, which needs the art), and
//! checks of the text helpers the editions rest on.

use super::support::fixtures;
use crate::cards::SeasonEffect;
use crate::content;
use crate::editions;

#[test]
fn one_game_always_prints_the_same_edition_of_a_card() {
    for card in content::discoveries() {
        let first = editions::for_discovery(2718, card);
        let again = editions::for_discovery(2718, card);

        assert_eq!(again, first);
        assert!(editions::edition(2718, &card.id) < content::headline_variant_count(&card.id));
    }
}

#[test]
fn different_games_print_different_editions() {
    // Only cards that have more than one edition can differ.
    let cards: Vec<_> = content::discoveries()
        .iter()
        .filter(|c| content::headline_variant_count(&c.id) > 1)
        .collect();
    assert!(!cards.is_empty());

    let differing = (1..=20)
        .filter(|seed| {
            let a: Vec<usize> = cards
                .iter()
                .map(|c| editions::edition(*seed, &c.id))
                .collect();
            let b: Vec<usize> = cards
                .iter()
                .map(|c| editions::edition(seed + 1000, &c.id))
                .collect();
            a != b
        })
        .count();

    assert!(differing > 15);
}

#[test]
fn every_edition_has_a_headline_and_a_byline_line() {
    for seed in [1, 42, 2718] {
        for card in content::discoveries() {
            let pair = editions::for_discovery(seed, card);
            assert!(!pair.headline.trim().is_empty(), "{}", card.id);
            assert!(
                !pair.byline.as_deref().unwrap_or("").trim().is_empty(),
                "{}",
                card.id
            );
        }

        for season in content::seasons() {
            assert!(
                !editions::for_season(seed, season)
                    .byline
                    .as_deref()
                    .unwrap_or("")
                    .trim()
                    .is_empty(),
                "{}",
                season.year
            );
        }
    }
}

#[test]
fn a_byline_reads_as_a_byline() {
    assert_eq!(
        editions::byline_line("our correspondent"),
        "By our correspondent"
    );
    assert_eq!(
        editions::byline_line("From our Baghdad bureau"),
        "From our Baghdad bureau"
    );
    assert_eq!(editions::byline_line("By Gertrude"), "By Gertrude");
    assert_eq!(editions::byline_line("  "), "");
}

#[test]
fn the_hash_is_32_bit_fnv_1a_with_the_seed_mixed_in() {
    // FNV-1a of the empty string is the offset basis; with seed 0 the four seed bytes are zero.
    let mut expected: u32 = 2_166_136_261;
    for _ in 0..4 {
        expected = expected.wrapping_mul(16_777_619);
    }

    expected ^= expected >> 15;
    assert_eq!(editions::hash(0, ""), expected.wrapping_mul(16_777_619));
    assert_ne!(
        editions::hash(1, "deep-trench"),
        editions::hash(2, "deep-trench")
    );
}

#[test]
fn a_card_without_written_headlines_falls_back_on_its_title_and_first_sentence() {
    let card = fixtures::discovery("not-in-the-content", 3);

    let pair = editions::for_discovery(5, &card);

    assert_eq!(pair.headline, "FIND NOT-IN-THE-CONTENT FOUND AT WARKA");
    assert_eq!(pair.sub_head, "Card text of not-in-the-content.");
    assert_eq!(
        pair.byline,
        Some(editions::byline_line(editions::byline(5, &card.id)))
    );
}

#[test]
fn a_headline_on_the_card_itself_is_its_only_edition() {
    let mut card = fixtures::discovery("own", 2);
    card.headline = "A HEADLINE OF ITS OWN".to_owned();

    let pair = editions::for_discovery(9, &card);

    assert_eq!(pair.headline, "A HEADLINE OF ITS OWN");
    assert_eq!(pair.sub_head, "Card text of own.");
}

#[test]
fn the_text_helpers_read_as_the_desktop_ones() {
    assert_eq!(editions::first_sentence("  One. Two."), "One.");
    assert_eq!(
        editions::first_sentence("Dr.Who went home! Then"),
        "Dr.Who went home!"
    );
    assert_eq!(editions::first_sentence("No stop"), "No stop");
    assert_eq!(editions::first_sentence(""), "");
    assert_eq!(
        editions::short_title("The Deep Trench (Tiefschnitt)"),
        "The Deep Trench"
    );
    assert_eq!(editions::short_title("Plain"), "Plain");
    assert_eq!(
        editions::dateline("1930/31"),
        "WARKA, IRAQ — WINTER 1930/31"
    );
    assert_eq!(editions::dateline(""), "WARKA, IRAQ — WINTER 1912/13");
    let last = content::seasons()
        .iter()
        .find(|s| s.effect == SeasonEffect::FinalSeason)
        .unwrap();
    assert_eq!(
        editions::effect_line(last),
        editions::FINAL_SEASON_EFFECT_TEXT
    );
    assert_eq!(
        editions::effect_line(&content::seasons()[0]),
        content::seasons()[0].effect_text
    );
}
