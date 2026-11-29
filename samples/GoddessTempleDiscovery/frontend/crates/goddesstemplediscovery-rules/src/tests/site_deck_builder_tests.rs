use super::support::fixtures;
use crate::cards::depth_tiers;
use crate::engine::site_deck_builder;
use crate::random::GameRandom;

fn build(seed: i32) -> Vec<crate::cards::DiscoveryCard> {
    site_deck_builder::build(&fixtures::discoveries(), &mut GameRandom::new(seed))
}

#[test]
fn deck_is_dealt_in_three_bands_that_deepen() {
    for seed in [1, 2718, 31415] {
        let deck = build(seed);

        let third = deck.len() / 3;
        let tiers = |range: std::ops::Range<usize>| {
            deck[range].iter().map(|c| c.tier).collect::<Vec<i32>>()
        };
        assert!(tiers(0..third).into_iter().max().unwrap() <= 4);
        assert!(tiers(third..2 * third).into_iter().min().unwrap() >= 3);
        assert!(tiers(third..2 * third).into_iter().max().unwrap() <= 7);
        assert!(tiers(2 * third..deck.len()).into_iter().min().unwrap() >= 5);
    }
}

#[test]
fn deep_sounding_cards_come_last() {
    let deck = build(5);

    let deep = deck
        .iter()
        .filter(|c| c.tier == depth_tiers::DEEPEST)
        .count();
    assert!(deck[deck.len() - deep..]
        .iter()
        .all(|c| c.tier == depth_tiers::DEEPEST));
}

#[test]
fn deck_holds_every_card_exactly_once() {
    let cards = fixtures::discoveries();

    let deck = site_deck_builder::build(&cards, &mut GameRandom::new(9));

    let mut a: Vec<&str> = deck.iter().map(|c| c.id.as_str()).collect();
    let mut b: Vec<&str> = cards.iter().map(|c| c.id.as_str()).collect();
    a.sort_unstable();
    b.sort_unstable();
    assert_eq!(a, b);
}

#[test]
fn order_within_a_band_depends_on_the_seed() {
    let ids = |seed| {
        build(seed)
            .into_iter()
            .map(|c| c.id)
            .collect::<Vec<String>>()
    };

    let a = ids(1);
    let b = ids(2);
    let again = ids(1);

    assert_ne!(a, b);
    assert_eq!(a, again);
}
