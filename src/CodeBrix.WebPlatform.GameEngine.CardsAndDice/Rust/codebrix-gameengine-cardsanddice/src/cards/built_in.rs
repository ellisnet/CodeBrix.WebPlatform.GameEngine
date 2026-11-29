//! [`BuiltInDecks`]: the bundled decks, asked for by artwork key.

use super::definition::CardDefinition;
use super::world::{CardWorld, DeckId, DeckOptions};
use crate::catalog::{AssetCatalog, CATEGORY_TAROT};
use crate::error::{CardsError, CardsResult};

/// The artwork theme of the bundled playing cards.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PlayingCardTheme {
    /// The traditional faces (`playing/traditional/*`). The default.
    #[default]
    Traditional,
    /// The minimal faces (`playing/simple/*`).
    Simple,
}

impl PlayingCardTheme {
    /// The theme's folder name: "traditional" or "simple" (the .NET `theme` strings).
    pub fn name(self) -> &'static str {
        match self {
            PlayingCardTheme::Traditional => "traditional",
            PlayingCardTheme::Simple => "simple",
        }
    }

    /// The theme for a .NET `theme` string; `None` for anything else.
    pub fn from_name(name: &str) -> Option<PlayingCardTheme> {
        match name {
            "traditional" => Some(PlayingCardTheme::Traditional),
            "simple" => Some(PlayingCardTheme::Simple),
            _ => None,
        }
    }
}

/// A playing card's suit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Suit {
    /// Spades ("S").
    Spades,
    /// Hearts ("H").
    Hearts,
    /// Diamonds ("D").
    Diamonds,
    /// Clubs ("C").
    Clubs,
}

impl Suit {
    /// The four suits in the order the bundled deck is built: Spades, Hearts, Diamonds, Clubs.
    pub const ALL: [Suit; 4] = [Suit::Spades, Suit::Hearts, Suit::Diamonds, Suit::Clubs];

    /// The letter used in keys and file names: "S", "H", "D", "C".
    pub fn letter(self) -> &'static str {
        match self {
            Suit::Spades => "S",
            Suit::Hearts => "H",
            Suit::Diamonds => "D",
            Suit::Clubs => "C",
        }
    }

    /// The English name: "Spades", ...
    pub fn name(self) -> &'static str {
        match self {
            Suit::Spades => "Spades",
            Suit::Hearts => "Hearts",
            Suit::Diamonds => "Diamonds",
            Suit::Clubs => "Clubs",
        }
    }

    /// Whether the suit is red (Hearts, Diamonds).
    pub fn is_red(self) -> bool {
        matches!(self, Suit::Hearts | Suit::Diamonds)
    }
}

/// The game data every bundled playing card carries (read with
/// `definition.data_as::<PlayingCardData>()`). Not in .NET.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PlayingCardData {
    /// The suit; `None` for a joker.
    pub suit: Option<Suit>,
    /// The rank: 1 (ace) to 13 (king); 0 for a joker.
    pub rank: u8,
}

/// How the bundled playing cards are made (.NET `BuiltInDecks.PlayingCards` arguments).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayingCardsOptions {
    /// Add the two jokers (`playing/simple/joker1.svg`, `joker2.svg`, value 0). Default false.
    pub jokers: bool,
    /// Repeated packs. Default 1.
    pub copies: u32,
    /// The deck's seed. Default `None`.
    pub seed: Option<u64>,
    /// The face artwork. Default traditional.
    pub theme: PlayingCardTheme,
    /// The back artwork key. Default `"backs/royal.svg"`.
    pub back: String,
}

impl Default for PlayingCardsOptions {
    fn default() -> PlayingCardsOptions {
        PlayingCardsOptions {
            jokers: false,
            copies: 1,
            seed: None,
            theme: PlayingCardTheme::Traditional,
            back: CardDefinition::DEFAULT_BACK.to_string(),
        }
    }
}

/// How the bundled tarot deck is made (.NET `BuiltInDecks.Tarot` arguments).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TarotOptions {
    /// The deck's seed. Default `None`.
    pub seed: Option<u64>,
    /// The back artwork key. Default `"backs/celestial.svg"`.
    pub back: String,
}

impl Default for TarotOptions {
    fn default() -> TarotOptions {
        TarotOptions {
            seed: None,
            back: BuiltInDecks::TAROT_BACK.to_string(),
        }
    }
}

/// The bundled decks (.NET `BuiltInDecks`). Each call makes new, independent physical cards.
pub struct BuiltInDecks;

impl BuiltInDecks {
    /// The number of tarot cards the catalog must hold.
    pub const TAROT_CARD_COUNT: usize = 78;

    /// The tarot deck's default back.
    pub const TAROT_BACK: &'static str = "backs/celestial.svg";

    /// The 52 standard definitions (and the two jokers with `jokers`), in the order Spades,
    /// Hearts, Diamonds, Clubs, ace to king: key `"AS"`, name `"A of Spades"`, face
    /// `"playing/<theme>/AS.svg"`, value 1 to 13, with [`PlayingCardData`].
    pub fn playing_card_definitions(
        theme: PlayingCardTheme,
        jokers: bool,
        back: &str,
    ) -> Vec<CardDefinition> {
        let mut cards = Vec::with_capacity(54);
        for suit in Suit::ALL {
            for value in 1..=13u8 {
                let rank = rank_label(value);
                let key = format!("{rank}{}", suit.letter());
                cards.push(
                    CardDefinition {
                        face: format!("playing/{}/{key}.svg", theme.name()),
                        name: format!("{rank} of {}", suit.name()),
                        key,
                        back: back.to_string(),
                        value: value as i32,
                        data: None,
                    }
                    .with_data(PlayingCardData {
                        suit: Some(suit),
                        rank: value,
                    }),
                );
            }
        }

        if jokers {
            for i in 1..=2 {
                cards.push(
                    CardDefinition {
                        key: format!("joker{i}"),
                        name: "Joker".to_string(),
                        face: format!("playing/simple/joker{i}.svg"),
                        back: back.to_string(),
                        value: 0,
                        data: None,
                    }
                    .with_data(PlayingCardData {
                        suit: None,
                        rank: 0,
                    }),
                );
            }
        }

        cards
    }

    /// A standard deck named "Playing cards" (.NET `BuiltInDecks.PlayingCards`). Not shuffled.
    pub fn playing_cards(
        world: &mut CardWorld,
        options: PlayingCardsOptions,
    ) -> CardsResult<DeckId> {
        let definitions =
            BuiltInDecks::playing_card_definitions(options.theme, options.jokers, &options.back);
        world.create_deck(
            definitions,
            DeckOptions {
                name: "Playing cards".to_string(),
                copies: options.copies,
                seed: options.seed,
            },
        )
    }

    /// The 78 tarot definitions, in catalog order: key and face = the catalog key, name = the
    /// catalog name, value = an illustrative 1..13 cycling through that order (not traditional
    /// meanings). Refused unless the catalog holds exactly 78 tarot entries.
    pub fn tarot_definitions(
        catalog: &AssetCatalog,
        back: &str,
    ) -> CardsResult<Vec<CardDefinition>> {
        let entries: Vec<_> = catalog.in_category(CATEGORY_TAROT).collect();
        if entries.len() != BuiltInDecks::TAROT_CARD_COUNT {
            return Err(CardsError::state(format!(
                "the catalog holds {} tarot cards; the tarot deck needs {}",
                entries.len(),
                BuiltInDecks::TAROT_CARD_COUNT
            )));
        }

        Ok(entries
            .iter()
            .enumerate()
            .map(|(i, e)| CardDefinition {
                key: e.key.clone(),
                name: e.name.clone(),
                face: e.key.clone(),
                back: back.to_string(),
                value: (i % 13) as i32 + 1,
                data: None,
            })
            .collect())
    }

    /// The tarot deck, named "Tarot" (.NET `BuiltInDecks.Tarot`). Not shuffled.
    pub fn tarot(
        world: &mut CardWorld,
        catalog: &AssetCatalog,
        options: TarotOptions,
    ) -> CardsResult<DeckId> {
        let definitions = BuiltInDecks::tarot_definitions(catalog, &options.back)?;
        world.create_deck(
            definitions,
            DeckOptions {
                name: "Tarot".to_string(),
                copies: 1,
                seed: options.seed,
            },
        )
    }
}

fn rank_label(value: u8) -> String {
    match value {
        1 => "A".to_string(),
        11 => "J".to_string(),
        12 => "Q".to_string(),
        13 => "K".to_string(),
        v => v.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::AssetEntry;

    #[test]
    fn the_standard_deck_has_52_cards_in_suit_then_rank_order() {
        let mut world = CardWorld::new();
        let d = BuiltInDecks::playing_cards(&mut world, PlayingCardsOptions::default()).unwrap();
        let deck = world.deck(d).unwrap();
        assert_eq!(deck.name(), "Playing cards");
        assert_eq!(deck.cards().len(), 52);
        let first = world.card(deck.cards()[0]).unwrap().definition();
        assert_eq!(first.key, "AS");
        assert_eq!(first.name, "A of Spades");
        assert_eq!(first.face, "playing/traditional/AS.svg");
        assert_eq!(first.back, "backs/royal.svg");
        assert_eq!(first.value, 1);
        let tenth = world.card(deck.cards()[9]).unwrap().definition();
        assert_eq!((tenth.key.as_str(), tenth.value), ("10S", 10));
        let last = world.card(deck.cards()[51]).unwrap().definition();
        assert_eq!(last.key, "KC");
        assert_eq!(
            last.data_as::<PlayingCardData>(),
            Some(&PlayingCardData {
                suit: Some(Suit::Clubs),
                rank: 13
            })
        );
        let keys: std::collections::HashSet<_> = deck
            .cards()
            .iter()
            .map(|&c| world.card(c).unwrap().definition().key.clone())
            .collect();
        assert_eq!(keys.len(), 52);
    }

    #[test]
    fn jokers_copies_theme_and_back_are_honoured() {
        let mut world = CardWorld::new();
        let d = BuiltInDecks::playing_cards(
            &mut world,
            PlayingCardsOptions {
                jokers: true,
                copies: 2,
                theme: PlayingCardTheme::Simple,
                back: "my/back".into(),
                seed: Some(1),
            },
        )
        .unwrap();
        let deck = world.deck(d).unwrap();
        assert_eq!(deck.cards().len(), 108);
        let joker = world.card(deck.cards()[53]).unwrap().definition();
        assert_eq!(joker.key, "joker2");
        assert_eq!(joker.face, "playing/simple/joker2.svg");
        assert_eq!(joker.value, 0);
        assert_eq!(joker.back, "my/back");
        assert_eq!(
            world.card(deck.cards()[0]).unwrap().definition().face,
            "playing/simple/AS.svg"
        );
        assert!(Suit::Hearts.is_red() && !Suit::Spades.is_red());
        assert_eq!(
            PlayingCardTheme::from_name("simple"),
            Some(PlayingCardTheme::Simple)
        );
        assert_eq!(PlayingCardTheme::from_name("fancy"), None);
    }

    fn entry(key: &str, category: &str) -> AssetEntry {
        AssetEntry {
            key: key.to_string(),
            name: key.to_string(),
            category: category.to_string(),
            source: "test".to_string(),
            license: "CC0-1.0".to_string(),
            sha256: "0".repeat(64),
            source_sha256: "0".repeat(64),
        }
    }

    #[test]
    fn tarot_takes_78_catalog_entries_with_cycling_values() {
        let mut entries: Vec<AssetEntry> = (0..78)
            .map(|i| entry(&format!("tarot/t{i:02}.svg"), "tarot"))
            .collect();
        entries.push(entry("backs/celestial.svg", "backs"));
        let catalog = AssetCatalog::from_entries(entries).unwrap();
        let mut world = CardWorld::new();
        let d = BuiltInDecks::tarot(&mut world, &catalog, TarotOptions::default()).unwrap();
        let deck = world.deck(d).unwrap();
        assert_eq!(deck.cards().len(), 78);
        let values: Vec<i32> = deck
            .cards()
            .iter()
            .map(|&c| world.card(c).unwrap().definition().value)
            .collect();
        assert_eq!(
            &values[..14],
            &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 1]
        );
        let first = world.card(deck.cards()[0]).unwrap().definition();
        assert_eq!(first.face, "tarot/t00.svg");
        assert_eq!(first.back, "backs/celestial.svg");
    }

    #[test]
    fn tarot_refuses_a_catalog_without_78_cards() {
        let catalog = AssetCatalog::from_entries(vec![entry("tarot/only.svg", "tarot")]).unwrap();
        let mut world = CardWorld::new();
        assert!(BuiltInDecks::tarot(&mut world, &catalog, TarotOptions::default()).is_err());
        assert!(world.decks().is_empty());
    }
}
