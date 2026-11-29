//! Cards, piles and decks: [`CardDefinition`], [`Card`], [`CardPile`], [`Deck`], the
//! [`CardWorld`] that holds them, and [`BuiltInDecks`].
//!
//! ```
//! use codebrix_gameengine_cardsanddice::cards::{BuiltInDecks, CardWorld, PlayingCardsOptions};
//!
//! let mut world = CardWorld::new();
//! let deck = BuiltInDecks::playing_cards(
//!     &mut world,
//!     PlayingCardsOptions { seed: Some(7), ..Default::default() },
//! )
//! .unwrap();
//! let hand = world.create_pile("Hand").unwrap();
//! world.shuffle_deck(deck).unwrap();
//! let dealt = world.deal_from_deck(deck, 5, hand, true).unwrap();
//! assert_eq!(dealt.len(), 5);
//! assert_eq!(world.pile(hand).unwrap().count(), 5);
//! ```

mod built_in;
mod definition;
mod world;

pub use built_in::{
    BuiltInDecks, PlayingCardData, PlayingCardTheme, PlayingCardsOptions, Suit, TarotOptions,
};
pub use definition::CardDefinition;
pub use world::{Card, CardId, CardPile, CardWorld, Deck, DeckId, DeckOptions, PileId};
