//! [`CardWorld`]: every card, pile and deck of one game, and the operations that move cards.
//!
//! The .NET add-on's `Card`, `CardPile` and `Deck` are objects that point at each other (a card
//! knows its pile, a pile moves a card out of its previous pile). Here they live together in ONE
//! plain value, the world, and refer to each other by typed ids, so there is no web of shared
//! references and the whole state is readable, settable and cloneable. The rules are the .NET
//! rules: a card is in at most one pile at a time (or in none: "drawn and not placed"), every move
//! is atomic, piles are top-first, and a deck owns its cards wherever they are.
//!
//! Not in .NET: the world itself, and ids that are small numbers given out in order (the same
//! calls give the same ids, so a developer's own save can name cards by id).

use super::definition::CardDefinition;
use crate::error::{CardsError, CardsResult};
use crate::random::{apply_order, CardsRandom, SeededRandom};
use std::sync::Arc;

/// One physical card's identity in its [`CardWorld`] (.NET `Card.Id`). Ids are given out in
/// order from 0 and never reused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CardId(pub u32);

/// A pile's identity in its [`CardWorld`]. Given out in order from 0 and never reused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PileId(pub u32);

/// A deck's identity in its [`CardWorld`]. Given out in order from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DeckId(pub u32);

/// A physical card (.NET `Card`). Its definition can be shared; its identity and state cannot.
#[derive(Debug, Clone, PartialEq)]
pub struct Card {
    id: CardId,
    deck: DeckId,
    definition: Arc<CardDefinition>,
    pile: Option<PileId>,
    /// Whether the face is up (visible).
    pub face_up: bool,
    /// Rotation in degrees, clockwise, independent of facing.
    pub rotation: f32,
    /// Game selection, for keeping or replacing cards.
    pub selected: bool,
}

impl Card {
    /// The card's identity.
    pub fn id(&self) -> CardId {
        self.id
    }

    /// The deck that made it.
    pub fn deck(&self) -> DeckId {
        self.deck
    }

    /// Its shared definition.
    pub fn definition(&self) -> &CardDefinition {
        &self.definition
    }

    /// Its shared definition, as the shared handle.
    pub fn definition_shared(&self) -> &Arc<CardDefinition> {
        &self.definition
    }

    /// The pile it is in, or `None` while drawn and not placed. Changed only by the world's moves.
    pub fn pile(&self) -> Option<PileId> {
        self.pile
    }

    /// The artwork key showing now: the face when face up, else the back.
    pub fn visible_artwork(&self) -> &str {
        if self.face_up {
            &self.definition.face
        } else {
            &self.definition.back
        }
    }
}

/// An ordered hand, stack, discard pile or table pile (.NET `CardPile`). Index 0 is the TOP.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardPile {
    id: PileId,
    name: String,
    deck: Option<DeckId>,
    cards: Vec<CardId>,
}

impl CardPile {
    /// The pile's identity.
    pub fn id(&self) -> PileId {
        self.id
    }

    /// The pile's name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The deck whose draw or discard pile this is, if it is one.
    pub fn deck(&self) -> Option<DeckId> {
        self.deck
    }

    /// The cards, top first.
    pub fn cards(&self) -> &[CardId] {
        &self.cards
    }

    /// The number of cards.
    pub fn count(&self) -> usize {
        self.cards.len()
    }

    /// Whether the pile is empty.
    pub fn is_empty(&self) -> bool {
        self.cards.is_empty()
    }

    /// The top card, or `None` when empty.
    pub fn peek(&self) -> Option<CardId> {
        self.cards.first().copied()
    }

    /// The top `count` cards (fewer when the pile is shorter), top first.
    pub fn peek_many(&self, count: usize) -> &[CardId] {
        &self.cards[..count.min(self.cards.len())]
    }

    /// Where a card is in the pile (0 = top).
    pub fn position_of(&self, card: CardId) -> Option<usize> {
        self.cards.iter().position(|&c| c == card)
    }
}

/// How a deck is made (.NET `Deck` constructor arguments).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeckOptions {
    /// The deck's name; its draw pile has this name and its discard pile "`<name>` discards".
    /// Default "Deck".
    pub name: String,
    /// Copies of the definitions (repeated packs); at least 1. Default 1.
    pub copies: u32,
    /// The seed of the deck's own generator; `None` makes one up (the game then does not replay).
    pub seed: Option<u64>,
}

impl Default for DeckOptions {
    fn default() -> DeckOptions {
        DeckOptions {
            name: "Deck".to_string(),
            copies: 1,
            seed: None,
        }
    }
}

/// A developer-defined pack and all its cards, wherever they are (.NET `Deck`).
#[derive(Debug, Clone, PartialEq)]
pub struct Deck {
    id: DeckId,
    name: String,
    definitions: Vec<Arc<CardDefinition>>,
    cards: Vec<CardId>,
    draw_pile: PileId,
    discard_pile: PileId,
    /// The deck's own generator, used only by its logical operations
    /// ([`CardWorld::shuffle_deck`], [`CardWorld::reset_deck`]). Readable and settable.
    pub random: SeededRandom,
}

impl Deck {
    /// The deck's identity.
    pub fn id(&self) -> DeckId {
        self.id
    }

    /// The deck's name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The definitions it was made from, in the order given (one copy).
    pub fn definitions(&self) -> &[Arc<CardDefinition>] {
        &self.definitions
    }

    /// Every physical card the deck owns, in the order they were made.
    pub fn cards(&self) -> &[CardId] {
        &self.cards
    }

    /// The pile of available cards.
    pub fn draw_pile(&self) -> PileId {
        self.draw_pile
    }

    /// The pile of discarded cards.
    pub fn discard_pile(&self) -> PileId {
        self.discard_pile
    }
}

/// Every card, pile and deck of one game. Usable without a table, an engine or a display; the
/// [`crate::CardsAndDiceTable`] holds one as its pub `cards` field. Not in .NET (see the module
/// documentation).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CardWorld {
    cards: Vec<Card>,
    piles: Vec<Option<CardPile>>,
    decks: Vec<Deck>,
}

impl CardWorld {
    /// An empty world.
    pub fn new() -> CardWorld {
        CardWorld::default()
    }

    // ----- reading -----

    /// A card.
    pub fn card(&self, id: CardId) -> Option<&Card> {
        self.cards.get(id.0 as usize)
    }

    /// A card, to change its facing, rotation or selection (its pile changes only through moves).
    pub fn card_mut(&mut self, id: CardId) -> Option<&mut Card> {
        self.cards.get_mut(id.0 as usize)
    }

    /// Every card of every deck, in id order.
    pub fn cards(&self) -> &[Card] {
        &self.cards
    }

    /// A pile (`None` once removed).
    pub fn pile(&self, id: PileId) -> Option<&CardPile> {
        self.piles.get(id.0 as usize).and_then(|p| p.as_ref())
    }

    /// Every pile still in the world, in id order.
    pub fn piles(&self) -> impl Iterator<Item = &CardPile> {
        self.piles.iter().flatten()
    }

    /// The first pile with this name.
    pub fn pile_named(&self, name: &str) -> Option<&CardPile> {
        self.piles().find(|p| p.name == name)
    }

    /// A deck.
    pub fn deck(&self, id: DeckId) -> Option<&Deck> {
        self.decks.get(id.0 as usize)
    }

    /// A deck, to read or set its generator.
    pub fn deck_mut(&mut self, id: DeckId) -> Option<&mut Deck> {
        self.decks.get_mut(id.0 as usize)
    }

    /// Every deck, in id order.
    pub fn decks(&self) -> &[Deck] {
        &self.decks
    }

    /// The cards that are in no pile ("drawn and not placed").
    pub fn unplaced_cards(&self) -> impl Iterator<Item = CardId> + '_ {
        self.cards.iter().filter(|c| c.pile.is_none()).map(|c| c.id)
    }

    // ----- making -----

    /// A new empty pile. Refused when the name is blank.
    pub fn create_pile(&mut self, name: impl Into<String>) -> CardsResult<PileId> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(CardsError::invalid("a pile's name must not be blank"));
        }

        Ok(self.push_pile(name, None))
    }

    /// Removes a pile; its cards become unplaced and are returned (top first). A deck's draw or
    /// discard pile cannot be removed. Not in .NET.
    pub fn remove_pile(&mut self, id: PileId) -> CardsResult<Vec<CardId>> {
        let pile = self.pile_ref(id)?;
        if pile.deck.is_some() {
            return Err(CardsError::state(format!(
                "pile '{}' belongs to a deck and cannot be removed",
                pile.name
            )));
        }

        let pile = self.piles[id.0 as usize].take().expect("checked above");
        for &card in &pile.cards {
            self.cards[card.0 as usize].pile = None;
        }

        Ok(pile.cards)
    }

    /// A new deck: physical copies of the definitions, in the order given, repeated `copies`
    /// times, all face down in a new draw pile (not shuffled), with an empty discard pile. An empty
    /// list makes a valid empty deck. Refused when a definition is invalid or `copies` is 0.
    pub fn create_deck(
        &mut self,
        definitions: impl IntoIterator<Item = CardDefinition>,
        options: DeckOptions,
    ) -> CardsResult<DeckId> {
        let definitions: Vec<Arc<CardDefinition>> = definitions.into_iter().map(Arc::new).collect();
        for d in &definitions {
            d.validate()?;
        }

        if options.copies < 1 {
            return Err(CardsError::invalid("a deck needs at least one copy"));
        }

        if options.name.trim().is_empty() {
            return Err(CardsError::invalid("a deck's name must not be blank"));
        }

        let id = DeckId(self.decks.len() as u32);
        let draw_pile = self.push_pile(options.name.clone(), Some(id));
        let discard_pile = self.push_pile(format!("{} discards", options.name), Some(id));
        let mut cards = Vec::new();
        for _ in 0..options.copies {
            for definition in &definitions {
                let card = CardId(self.cards.len() as u32);
                self.cards.push(Card {
                    id: card,
                    deck: id,
                    definition: definition.clone(),
                    pile: Some(draw_pile),
                    face_up: false,
                    rotation: 0.0,
                    selected: false,
                });
                cards.push(card);
            }
        }

        self.pile_slot(draw_pile).cards = cards.clone();
        self.decks.push(Deck {
            id,
            name: options.name,
            definitions,
            cards,
            draw_pile,
            discard_pile,
            random: SeededRandom::from_seed(options.seed),
        });
        Ok(id)
    }

    // ----- moving one card -----

    /// Moves a card into a pile atomically, out of wherever it was: at the bottom, or on top with
    /// `on_top` (.NET `CardPile.Add`). Moving a card into the pile it is in moves it to that end.
    pub fn add_to_pile(&mut self, card: CardId, pile: PileId, on_top: bool) -> CardsResult<()> {
        let index = if on_top { 0 } else { usize::MAX };
        self.insert_into_pile(card, pile, index)
    }

    /// Moves a card into a pile at `index` (0 = top; an index past the end puts it at the bottom),
    /// out of wherever it was. Not in .NET.
    pub fn insert_into_pile(
        &mut self,
        card: CardId,
        pile: PileId,
        index: usize,
    ) -> CardsResult<()> {
        self.card_ref(card)?;
        self.pile_ref(pile)?;
        self.detach(card);
        let target = self.pile_slot(pile);
        let index = index.min(target.cards.len());
        target.cards.insert(index, card);
        self.cards[card.0 as usize].pile = Some(pile);
        Ok(())
    }

    /// Takes a card out of its pile; it becomes unplaced. Not in .NET.
    pub fn take_card(&mut self, card: CardId) -> CardsResult<()> {
        self.card_ref(card)?;
        self.detach(card);
        Ok(())
    }

    /// Removes and returns the top card, which becomes unplaced (.NET `CardPile.Draw`); `None`
    /// when the pile is empty.
    pub fn draw(&mut self, pile: PileId) -> CardsResult<Option<CardId>> {
        let Some(card) = self.pile_ref(pile)?.peek() else {
            return Ok(None);
        };

        self.detach(card);
        Ok(Some(card))
    }

    // ----- whole piles -----

    /// Shuffles a pile with `random` (Fisher-Yates through [`CardsRandom::shuffle_order`]) and
    /// returns the order applied, as a permutation (entry `k` = the old index of the card now at
    /// `k`).
    pub fn shuffle_pile(
        &mut self,
        pile: PileId,
        random: &mut dyn CardsRandom,
    ) -> CardsResult<Vec<usize>> {
        let len = self.pile_ref(pile)?.count();
        let order = random.shuffle_order(len);
        self.apply_pile_order(pile, &order)?;
        Ok(order)
    }

    /// Puts a pile into an order decided elsewhere (a rules engine's shuffle, a replay): entry `k`
    /// is the index, in the present order, of the card that goes to position `k`. Refused, with
    /// nothing changed, when it is not a permutation of the pile. Not in .NET.
    pub fn apply_pile_order(&mut self, pile: PileId, order: &[usize]) -> CardsResult<()> {
        self.pile_ref(pile)?;
        apply_order(&mut self.pile_slot(pile).cards, order)
    }

    /// Moves the top `count` cards under the rest, keeping both groups' order (.NET
    /// `CardPile.Cut`). Refused when `count` is more than the pile holds.
    pub fn cut_pile(&mut self, pile: PileId, count: usize) -> CardsResult<()> {
        let len = self.pile_ref(pile)?.count();
        if count > len {
            return Err(CardsError::invalid(format!(
                "cannot cut {count} cards from a pile of {len}"
            )));
        }

        self.pile_slot(pile).cards.rotate_left(count);
        Ok(())
    }

    /// Moves every card of `source` to the bottom of `target`, keeping their order (.NET
    /// `CardPile.Collect`). Collecting a pile into itself changes nothing.
    pub fn collect(&mut self, target: PileId, source: PileId) -> CardsResult<Vec<CardId>> {
        self.pile_ref(target)?;
        let moving = self.pile_ref(source)?.cards.clone();
        if target == source {
            return Ok(Vec::new());
        }

        for &card in &moving {
            self.add_to_pile(card, target, false)?;
        }

        Ok(moving)
    }

    /// Puts a pile's own cards into a new order, given as the cards themselves (top first).
    /// Refused unless `cards` is exactly the pile's cards in some order. Not in .NET.
    pub fn set_pile_order(&mut self, pile: PileId, cards: &[CardId]) -> CardsResult<()> {
        let present = &self.pile_ref(pile)?.cards;
        let mut a = present.clone();
        let mut b = cards.to_vec();
        a.sort();
        b.sort();
        if a != b {
            return Err(CardsError::invalid(
                "the new order must hold exactly the pile's own cards",
            ));
        }

        self.pile_slot(pile).cards = cards.to_vec();
        Ok(())
    }

    /// Makes a pile hold exactly `cards`, top first: each is moved in from wherever it is, and any
    /// card the pile held that is not listed becomes unplaced. For a developer's own restore of a
    /// saved game. Refused, with nothing changed, when a card is unknown or listed twice. Not in .NET.
    pub fn set_pile_contents(&mut self, pile: PileId, cards: &[CardId]) -> CardsResult<()> {
        self.pile_ref(pile)?;
        let mut seen = std::collections::HashSet::new();
        for &card in cards {
            self.card_ref(card)?;
            if !seen.insert(card) {
                return Err(CardsError::invalid(format!(
                    "card {} is listed twice",
                    card.0
                )));
            }
        }

        for card in std::mem::take(&mut self.pile_slot(pile).cards) {
            self.cards[card.0 as usize].pile = None;
        }

        for &card in cards {
            self.detach(card);
            self.cards[card.0 as usize].pile = Some(pile);
        }

        self.pile_slot(pile).cards = cards.to_vec();
        Ok(())
    }

    /// Sorts a pile by a key (stable: equal keys keep their order), top first. Not in .NET.
    pub fn sort_pile_by_key<K: Ord>(
        &mut self,
        pile: PileId,
        mut key: impl FnMut(&Card) -> K,
    ) -> CardsResult<()> {
        self.pile_ref(pile)?;
        let mut order = self.pile_slot(pile).cards.clone();
        order.sort_by_key(|&c| key(&self.cards[c.0 as usize]));
        self.pile_slot(pile).cards = order;
        Ok(())
    }

    /// Turns a pile over: the bottom card becomes the top. Not in .NET.
    pub fn reverse_pile(&mut self, pile: PileId) -> CardsResult<()> {
        self.pile_ref(pile)?;
        self.pile_slot(pile).cards.reverse();
        Ok(())
    }

    /// Sets every card of a pile face up or face down (logical state only). Not in .NET.
    pub fn set_pile_face_up(&mut self, pile: PileId, face_up: bool) -> CardsResult<()> {
        for card in self.pile_ref(pile)?.cards.clone() {
            self.cards[card.0 as usize].face_up = face_up;
        }

        Ok(())
    }

    // ----- decks -----

    /// Shuffles only the deck's draw pile, with the deck's own generator (.NET `Deck.Shuffle`),
    /// and returns the order applied.
    pub fn shuffle_deck(&mut self, deck: DeckId) -> CardsResult<Vec<usize>> {
        let d = self.deck_ref(deck)?;
        let pile = d.draw_pile;
        let mut random = d.random.clone();
        let order = self.shuffle_pile(pile, &mut random)?;
        self.decks[deck.0 as usize].random = random;
        Ok(order)
    }

    /// Draws the top card of the deck's draw pile, sets its facing and puts it at the bottom of
    /// `hand` when one is given (else it stays unplaced) (.NET `Deck.Draw`). `None` when the deck
    /// is empty.
    pub fn draw_from_deck(
        &mut self,
        deck: DeckId,
        hand: Option<PileId>,
        face_up: bool,
    ) -> CardsResult<Option<CardId>> {
        let draw_pile = self.deck_ref(deck)?.draw_pile;
        if let Some(hand) = hand {
            self.pile_ref(hand)?;
        }

        let Some(card) = self.draw(draw_pile)? else {
            return Ok(None);
        };

        self.cards[card.0 as usize].face_up = face_up;
        if let Some(hand) = hand {
            self.add_to_pile(card, hand, false)?;
        }

        Ok(Some(card))
    }

    /// Deals up to `count` cards into `hand`, never repeating a physical card and never recycling
    /// discards: fewer are dealt when the deck runs out (.NET `Deck.Deal`). Refused when `hand` is
    /// the deck's own draw pile.
    pub fn deal_from_deck(
        &mut self,
        deck: DeckId,
        count: usize,
        hand: PileId,
        face_up: bool,
    ) -> CardsResult<Vec<CardId>> {
        if self.deck_ref(deck)?.draw_pile == hand {
            return Err(CardsError::state("cannot deal back into the draw pile"));
        }

        self.pile_ref(hand)?;
        let mut dealt = Vec::new();
        while dealt.len() < count {
            match self.draw_from_deck(deck, Some(hand), face_up)? {
                Some(card) => dealt.push(card),
                None => break,
            }
        }

        Ok(dealt)
    }

    /// Returns every card the deck owns, from wherever it is, to its draw pile, face down,
    /// unselected and unrotated, in the order the cards were made; cards of other decks in the
    /// same piles are left alone. Then shuffles with the deck's generator when `shuffle` is true
    /// (.NET `Deck.Reset`).
    pub fn reset_deck(&mut self, deck: DeckId, shuffle: bool) -> CardsResult<()> {
        let d = self.deck_ref(deck)?;
        let draw_pile = d.draw_pile;
        for card in d.cards.clone() {
            self.add_to_pile(card, draw_pile, false)?;
            let c = &mut self.cards[card.0 as usize];
            c.face_up = false;
            c.selected = false;
            c.rotation = 0.0;
        }

        if shuffle {
            self.shuffle_deck(deck)?;
        }

        Ok(())
    }

    /// Puts one of the deck's cards on its discard pile (at the bottom, as .NET `Deck.Discard`).
    /// Refused for a card of another deck.
    pub fn discard(&mut self, deck: DeckId, card: CardId) -> CardsResult<()> {
        let discard = self.deck_ref(deck)?.discard_pile;
        if self.card_ref(card)?.deck != deck {
            return Err(CardsError::invalid(format!(
                "card {} belongs to another deck",
                card.0
            )));
        }

        self.add_to_pile(card, discard, false)
    }

    // ----- inner helpers -----

    fn push_pile(&mut self, name: String, deck: Option<DeckId>) -> PileId {
        let id = PileId(self.piles.len() as u32);
        self.piles.push(Some(CardPile {
            id,
            name,
            deck,
            cards: Vec::new(),
        }));
        id
    }

    pub(crate) fn card_ref(&self, id: CardId) -> CardsResult<&Card> {
        self.card(id)
            .ok_or_else(|| CardsError::not_found(format!("card {}", id.0)))
    }

    pub(crate) fn pile_ref(&self, id: PileId) -> CardsResult<&CardPile> {
        self.pile(id)
            .ok_or_else(|| CardsError::not_found(format!("pile {}", id.0)))
    }

    pub(crate) fn deck_ref(&self, id: DeckId) -> CardsResult<&Deck> {
        self.deck(id)
            .ok_or_else(|| CardsError::not_found(format!("deck {}", id.0)))
    }

    fn pile_slot(&mut self, id: PileId) -> &mut CardPile {
        self.piles[id.0 as usize]
            .as_mut()
            .expect("the pile was checked")
    }

    fn detach(&mut self, card: CardId) {
        if let Some(pile) = self.cards[card.0 as usize].pile.take() {
            if let Some(Some(p)) = self.piles.get_mut(pile.0 as usize) {
                p.cards.retain(|&c| c != card);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn defs(n: usize) -> Vec<CardDefinition> {
        (0..n)
            .map(|i| {
                CardDefinition::new(format!("c{i}"), format!("Card {i}"), format!("f/{i}.svg"))
                    .unwrap()
                    .with_value(i as i32)
            })
            .collect()
    }

    fn deck(world: &mut CardWorld, n: usize, seed: u64) -> DeckId {
        world
            .create_deck(
                defs(n),
                DeckOptions {
                    seed: Some(seed),
                    ..DeckOptions::default()
                },
            )
            .unwrap()
    }

    fn keys(world: &CardWorld, pile: PileId) -> Vec<String> {
        world
            .pile(pile)
            .unwrap()
            .cards()
            .iter()
            .map(|&c| world.card(c).unwrap().definition().key.clone())
            .collect()
    }

    #[test]
    fn a_deck_makes_face_down_copies_in_order_in_its_draw_pile() {
        let mut world = CardWorld::new();
        let d = world
            .create_deck(
                defs(3),
                DeckOptions {
                    name: "Pack".into(),
                    copies: 2,
                    seed: Some(1),
                },
            )
            .unwrap();
        let deck = world.deck(d).unwrap();
        assert_eq!(deck.cards().len(), 6);
        assert_eq!(world.pile(deck.draw_pile()).unwrap().name(), "Pack");
        assert_eq!(
            world.pile(deck.discard_pile()).unwrap().name(),
            "Pack discards"
        );
        assert_eq!(
            keys(&world, deck.draw_pile()),
            vec!["c0", "c1", "c2", "c0", "c1", "c2"]
        );
        assert!(world
            .cards()
            .iter()
            .all(|c| !c.face_up && c.pile().is_some()));
        let ids: Vec<u32> = world.cards().iter().map(|c| c.id().0).collect();
        assert_eq!(ids, vec![0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn empty_decks_are_valid_and_zero_copies_are_refused() {
        let mut world = CardWorld::new();
        let d = world
            .create_deck(Vec::new(), DeckOptions::default())
            .unwrap();
        assert!(world.deck(d).unwrap().cards().is_empty());
        assert!(world
            .create_deck(
                defs(1),
                DeckOptions {
                    copies: 0,
                    ..DeckOptions::default()
                }
            )
            .is_err());
        let mut bad = defs(1);
        bad[0].face = String::new();
        assert!(world.create_deck(bad, DeckOptions::default()).is_err());
        assert_eq!(world.decks().len(), 1, "a refused deck adds nothing");
    }

    #[test]
    fn add_moves_atomically_and_draw_leaves_the_card_unplaced() {
        let mut world = CardWorld::new();
        let d = deck(&mut world, 5, 1);
        let draw = world.deck(d).unwrap().draw_pile();
        let hand = world.create_pile("Hand").unwrap();
        let other = world.create_pile("Other").unwrap();
        let top = world.draw(draw).unwrap().unwrap();
        assert_eq!(world.card(top).unwrap().pile(), None);
        assert_eq!(world.unplaced_cards().collect::<Vec<_>>(), vec![top]);
        world.add_to_pile(top, hand, false).unwrap();
        world.add_to_pile(top, other, true).unwrap();
        assert!(world.pile(hand).unwrap().is_empty());
        assert_eq!(world.pile(other).unwrap().cards(), &[top]);
        assert_eq!(world.card(top).unwrap().pile(), Some(other));
        let second = world.pile(draw).unwrap().peek().unwrap();
        world.add_to_pile(second, other, true).unwrap();
        assert_eq!(world.pile(other).unwrap().cards(), &[second, top]);
        world.insert_into_pile(top, other, 0).unwrap();
        assert_eq!(world.pile(other).unwrap().cards(), &[top, second]);
        world.insert_into_pile(top, other, 99).unwrap();
        assert_eq!(world.pile(other).unwrap().cards(), &[second, top]);
        world.take_card(top).unwrap();
        assert_eq!(world.pile(other).unwrap().cards(), &[second]);
        let empty = world.create_pile("Empty").unwrap();
        assert_eq!(world.draw(empty).unwrap(), None);
    }

    #[test]
    fn unknown_ids_are_refused_with_nothing_changed() {
        let mut world = CardWorld::new();
        let d = deck(&mut world, 2, 1);
        let draw = world.deck(d).unwrap().draw_pile();
        let before = world.clone();
        assert!(matches!(
            world.add_to_pile(CardId(99), draw, false),
            Err(CardsError::NotFound(_))
        ));
        assert!(world.add_to_pile(CardId(0), PileId(99), false).is_err());
        assert!(world.draw(PileId(77)).is_err());
        assert!(world.shuffle_deck(DeckId(5)).is_err());
        assert_eq!(world, before);
        assert!(world.create_pile("  ").is_err());
    }

    #[test]
    fn cut_rotates_the_top_under_and_checks_the_count() {
        let mut world = CardWorld::new();
        let d = deck(&mut world, 5, 1);
        let draw = world.deck(d).unwrap().draw_pile();
        world.cut_pile(draw, 2).unwrap();
        assert_eq!(keys(&world, draw), vec!["c2", "c3", "c4", "c0", "c1"]);
        world.cut_pile(draw, 0).unwrap();
        world.cut_pile(draw, 5).unwrap();
        assert_eq!(keys(&world, draw), vec!["c2", "c3", "c4", "c0", "c1"]);
        assert!(world.cut_pile(draw, 6).is_err());
    }

    #[test]
    fn collect_keeps_order_and_ignores_itself() {
        let mut world = CardWorld::new();
        let d = deck(&mut world, 4, 1);
        let draw = world.deck(d).unwrap().draw_pile();
        let hand = world.create_pile("Hand").unwrap();
        world.deal_from_deck(d, 2, hand, true).unwrap();
        let moved = world.collect(draw, hand).unwrap();
        assert_eq!(moved.len(), 2);
        assert_eq!(keys(&world, draw), vec!["c2", "c3", "c0", "c1"]);
        assert!(world.collect(draw, draw).unwrap().is_empty());
        assert_eq!(world.pile(draw).unwrap().count(), 4);
    }

    #[test]
    fn seeded_shuffles_replay_and_return_the_order_applied() {
        let mut a = CardWorld::new();
        let mut b = CardWorld::new();
        let da = deck(&mut a, 52, 77);
        let db = deck(&mut b, 52, 77);
        let before = a
            .pile(a.deck(da).unwrap().draw_pile())
            .unwrap()
            .cards()
            .to_vec();
        let order = a.shuffle_deck(da).unwrap();
        assert_eq!(order, b.shuffle_deck(db).unwrap());
        let after = a
            .pile(a.deck(da).unwrap().draw_pile())
            .unwrap()
            .cards()
            .to_vec();
        for (k, &i) in order.iter().enumerate() {
            assert_eq!(after[k], before[i]);
        }

        assert_eq!(a, b);
        assert_ne!(after, before);
        assert_eq!(a.shuffle_deck(da).unwrap(), b.shuffle_deck(db).unwrap());
    }

    #[test]
    fn shuffle_pile_with_an_outside_generator() {
        let mut world = CardWorld::new();
        let d = deck(&mut world, 10, 1);
        let draw = world.deck(d).unwrap().draw_pile();
        let mut random = SeededRandom::new(3);
        let mut expected = SeededRandom::new(3);
        let order = world.shuffle_pile(draw, &mut random).unwrap();
        assert_eq!(order, expected.shuffle_order(10));
    }

    #[test]
    fn a_decided_order_is_applied_or_refused_whole() {
        let mut world = CardWorld::new();
        let d = deck(&mut world, 3, 1);
        let draw = world.deck(d).unwrap().draw_pile();
        world.apply_pile_order(draw, &[2, 0, 1]).unwrap();
        assert_eq!(keys(&world, draw), vec!["c2", "c0", "c1"]);
        assert!(world.apply_pile_order(draw, &[0, 0, 1]).is_err());
        assert_eq!(keys(&world, draw), vec!["c2", "c0", "c1"]);
    }

    #[test]
    fn deal_stops_when_the_deck_runs_out_and_refuses_its_own_pile() {
        let mut world = CardWorld::new();
        let d = deck(&mut world, 3, 1);
        let draw = world.deck(d).unwrap().draw_pile();
        let hand = world.create_pile("Hand").unwrap();
        let dealt = world.deal_from_deck(d, 5, hand, true).unwrap();
        assert_eq!(dealt.len(), 3);
        assert!(dealt.iter().all(|&c| world.card(c).unwrap().face_up));
        assert_eq!(world.pile(hand).unwrap().cards(), dealt.as_slice());
        assert!(world.deal_from_deck(d, 1, hand, true).unwrap().is_empty());
        assert!(matches!(
            world.deal_from_deck(d, 1, draw, true),
            Err(CardsError::InvalidState(_))
        ));
        assert_eq!(world.draw_from_deck(d, None, true).unwrap(), None);
    }

    #[test]
    fn reset_gathers_only_its_own_cards_from_mixed_piles() {
        let mut world = CardWorld::new();
        let red = deck(&mut world, 3, 1);
        let blue = deck(&mut world, 3, 2);
        let hand = world.create_pile("Mixed").unwrap();
        world.deal_from_deck(red, 2, hand, true).unwrap();
        world.deal_from_deck(blue, 2, hand, true).unwrap();
        let held = world.draw_from_deck(red, None, true).unwrap().unwrap();
        world.card_mut(held).unwrap().rotation = 90.0;
        world.card_mut(held).unwrap().selected = true;
        world.reset_deck(red, false).unwrap();
        let red_pile = world.deck(red).unwrap().draw_pile();
        assert_eq!(keys(&world, red_pile), vec!["c0", "c1", "c2"]);
        assert_eq!(world.pile(hand).unwrap().count(), 2);
        assert!(world
            .pile(hand)
            .unwrap()
            .cards()
            .iter()
            .all(|&c| world.card(c).unwrap().deck() == blue));
        let c = world.card(held).unwrap();
        assert!(!c.face_up && !c.selected && c.rotation == 0.0);
        world.reset_deck(red, true).unwrap();
        assert_eq!(world.pile(red_pile).unwrap().count(), 3);
    }

    #[test]
    fn discard_checks_ownership() {
        let mut world = CardWorld::new();
        let red = deck(&mut world, 2, 1);
        let blue = deck(&mut world, 2, 2);
        let blue_card = world.deck(blue).unwrap().cards()[0];
        assert!(world.discard(red, blue_card).is_err());
        let red_card = world.deck(red).unwrap().cards()[1];
        world.discard(red, red_card).unwrap();
        let discards = world.deck(red).unwrap().discard_pile();
        assert_eq!(world.pile(discards).unwrap().cards(), &[red_card]);
    }

    #[test]
    fn piles_can_be_reordered_sorted_reversed_and_turned() {
        let mut world = CardWorld::new();
        let d = deck(&mut world, 4, 1);
        let draw = world.deck(d).unwrap().draw_pile();
        world.reverse_pile(draw).unwrap();
        assert_eq!(keys(&world, draw), vec!["c3", "c2", "c1", "c0"]);
        world
            .sort_pile_by_key(draw, |c| c.definition().value)
            .unwrap();
        assert_eq!(keys(&world, draw), vec!["c0", "c1", "c2", "c3"]);
        let cards = world.pile(draw).unwrap().cards().to_vec();
        world
            .set_pile_order(draw, &[cards[1], cards[0], cards[3], cards[2]])
            .unwrap();
        assert_eq!(keys(&world, draw), vec!["c1", "c0", "c3", "c2"]);
        assert!(world.set_pile_order(draw, &[cards[0]]).is_err());
        world.set_pile_face_up(draw, true).unwrap();
        assert!(world.cards().iter().all(|c| c.face_up));
        assert_eq!(world.pile(draw).unwrap().position_of(cards[3]), Some(2));
        assert_eq!(
            world.pile(draw).unwrap().peek_many(2),
            &[cards[1], cards[0]]
        );
        assert_eq!(world.pile(draw).unwrap().peek_many(9).len(), 4);
    }

    #[test]
    fn removing_a_pile_unplaces_its_cards_but_deck_piles_stay() {
        let mut world = CardWorld::new();
        let d = deck(&mut world, 3, 1);
        let hand = world.create_pile("Hand").unwrap();
        let dealt = world.deal_from_deck(d, 2, hand, false).unwrap();
        assert_eq!(world.remove_pile(hand).unwrap(), dealt);
        assert!(world.pile(hand).is_none());
        assert!(dealt
            .iter()
            .all(|&c| world.card(c).unwrap().pile().is_none()));
        assert!(world
            .remove_pile(world.deck(d).unwrap().draw_pile())
            .is_err());
        assert!(world.pile_named("Hand").is_none());
        assert!(world.pile_named("Deck").is_some());
    }

    #[test]
    fn a_whole_world_is_rebuilt_through_the_public_api() {
        // A developer's own save: read everything, build a fresh world with the same calls, set
        // everything back, compare.
        let mut world = CardWorld::new();
        let d = deck(&mut world, 6, 9);
        let hand = world.create_pile("Hand").unwrap();
        world.shuffle_deck(d).unwrap();
        world.deal_from_deck(d, 3, hand, true).unwrap();
        let loose = world.draw_from_deck(d, None, false).unwrap().unwrap();
        world.card_mut(loose).unwrap().rotation = 45.0;
        let saved_piles: Vec<(PileId, Vec<CardId>)> = world
            .piles()
            .map(|p| (p.id(), p.cards().to_vec()))
            .collect();
        let saved_cards: Vec<(bool, f32, bool)> = world
            .cards()
            .iter()
            .map(|c| (c.face_up, c.rotation, c.selected))
            .collect();
        let saved_random = world.deck(d).unwrap().random.state();

        let mut restored = CardWorld::new();
        let d2 = deck(&mut restored, 6, 0);
        restored.create_pile("Hand").unwrap();
        for (pile, cards) in &saved_piles {
            restored.set_pile_contents(*pile, cards).unwrap();
        }

        for (i, (face_up, rotation, selected)) in saved_cards.iter().enumerate() {
            let c = restored.card_mut(CardId(i as u32)).unwrap();
            c.face_up = *face_up;
            c.rotation = *rotation;
            c.selected = *selected;
        }

        restored
            .deck_mut(d2)
            .unwrap()
            .random
            .set_state(saved_random);
        assert_eq!(restored, world);
        assert!(restored.card(loose).unwrap().pile().is_none());
        assert!(restored
            .set_pile_contents(hand, &[CardId(0), CardId(0)])
            .is_err());
    }
}
