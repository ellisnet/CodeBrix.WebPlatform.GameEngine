//! Builds the Site deck in three bands so the row starts shallow and deepens (DESIGN.md section 4).

use crate::cards::{depth_tiers, DiscoveryCard};
use crate::random::{shuffle_with, RulesRandom, ShuffledDeck};

/// Returns the deck, top card first.
///
/// Decision: the cards are ordered by tier (equal tiers in a random order: one
/// [`RulesRandom::order_key`] per card, drawn in catalog order), cut into three bands of a third
/// each, and each band is shuffled on its own; in the bottom band the deep-sounding cards (tier 9)
/// are moved to the end. With the design's spread of tiers the top band then holds tiers 1 to 4,
/// the middle 4 to 7 and the bottom 7 to 9; a lopsided catalog still deals shallowest first.
pub(crate) fn build(cards: &[DiscoveryCard], random: &mut dyn RulesRandom) -> Vec<DiscoveryCard> {
    let mut keyed: Vec<(u64, &DiscoveryCard)> =
        cards.iter().map(|c| (random.order_key(), c)).collect();
    keyed.sort_by(|a, b| a.1.tier.cmp(&b.1.tier).then(a.0.cmp(&b.0)));
    let sorted: Vec<DiscoveryCard> = keyed.into_iter().map(|(_, c)| c.clone()).collect();
    let n = sorted.len();
    let a = n / 3;
    let b = 2 * n / 3;
    let mut rest = sorted;
    let mut bottom = rest.split_off(b);
    let mut middle = rest.split_off(a);
    let mut top = rest;
    shuffle_with(random, &mut top, ShuffledDeck::SiteDeckTopBand);
    shuffle_with(random, &mut middle, ShuffledDeck::SiteDeckMiddleBand);
    shuffle_with(random, &mut bottom, ShuffledDeck::SiteDeckBottomBand);
    let mut deck = Vec::with_capacity(n);
    deck.extend(top);
    deck.extend(middle);
    let (deepest, others): (Vec<DiscoveryCard>, Vec<DiscoveryCard>) = bottom
        .into_iter()
        .partition(|c| c.tier == depth_tiers::DEEPEST);
    deck.extend(others);
    deck.extend(deepest);
    deck
}
