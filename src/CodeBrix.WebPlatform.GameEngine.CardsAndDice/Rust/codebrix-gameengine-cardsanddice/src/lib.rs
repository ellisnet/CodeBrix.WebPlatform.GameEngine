//! Cards, decks, piles, dice and an animated tabletop for the Rust frontend of a
//! CodeBrix.WebPlatform application, on the game engine `codebrix-gameengine`.
//!
//! Every module but `browser` is plain Rust that builds and tests on the host and for
//! `wasm32-unknown-unknown`: no browser, no clock, no file system, no network. `browser` (wasm32
//! only) puts the table on the engine: the artwork drawn once into textures through the Animation
//! package's SVG reader, and the table attached to a running engine.
//!
//! - [`cards`]: [`CardDefinition`], [`Card`], [`CardPile`], [`Deck`] and the [`CardWorld`] that
//!   holds them (every card is in exactly one pile, or held by nobody), plus [`BuiltInDecks`]
//!   (the standard 52 with jokers, the tarot, and custom decks from definitions carrying game data).
//! - [`dice`]: [`Die`] and [`DieFace`] (numbered, traditional pips, custom faces, percentile pairs).
//! - [`random`]: the small [`CardsRandom`] trait and the seeded [`SeededRandom`]. EVERY outcome is
//!   decided ONCE, up front, by a generator: a seeded game replays identically, and animation never
//!   draws a random number.
//! - [`layout`]: [`CardLayout`] (Stack, Row, Fan, Grid, Circle, Manual) as pure geometry, and hit
//!   testing of cards in a layout.
//! - [`table`]: the [`CardsAndDiceTable`] - areas, dice, shuffle, deals, flips, rolls, gathers,
//!   selection, drag and drop, free placement and a queue of steps, advanced by
//!   [`CardsAndDiceTable::update`]. Each frame it yields plain draw items
//!   ([`table::TableFrame`]) that an engine-backed renderer turns into sprites, and it reports what
//!   happened through event QUEUES the game drains EVERY UPDATE (never callbacks): the queue of
//!   steps holds after each event until the game has taken them, so a game reacting to events
//!   replays identically at any frame step.
//! - [`pointer_feed`]: the engine's mouse and touch of a frame turned into the table's pointer
//!   calls (long press on the input clock, cancelled contacts, pauses), browser-free.
//! - [`artwork`]: the texture seam ([`artwork::ArtworkTextures`]: "a texture for this artwork key
//!   at this pixel size") and the browser-free cache policy ([`artwork::ArtworkCache`]: a budget in
//!   bytes, least-recently-used eviction, redraw larger for an inspected card).
//! - [`catalog`]: the artwork catalog ([`AssetCatalog`] read from `catalog.json`), so that the crate
//!   asks for cards by name, and the fit rule for artwork that states no size.
//! - [`compose`]: TEXT ON CARDS - [`CardComposer`] (the .NET composer: a framed card with a
//!   title, a symbol, a value and a description) and [`compose_text_svg`] (a wrapped, aligned text
//!   box for any artwork of the game's own), every letter written as an OUTLINE (no `<text>`) in a
//!   font the game supplies, laid out with word wrap and left / right / centre alignment, shrunk to
//!   fit or cut with a flag; the font seam [`compose::CardFont`] (in the browser
//!   `browser::WebCardFont`, over the font's bytes).
//! - [`geometry`]: the engine's maths types, re-exported (`codebrix_gameengine::math`).
//! - `browser` (wasm32 only): `CardsArtwork` (SVG documents by key, handed in by the game - the
//!   crate never fetches - drawn once each into a texture the engine draws as a sprite) and
//!   `CardsAndDice` (the table attached to the engine: its time, pointer, sounds and draw lists).
//!
//! No font is bundled: the game supplies the font's bytes for composed cards and for the table's
//! labels (no system font).

#![warn(missing_docs)]
#![forbid(unsafe_code)]

pub mod artwork;
pub mod cards;
pub mod catalog;
pub mod compose;
pub mod dice;
pub mod error;
pub mod geometry;
pub mod layout;
pub mod pointer_feed;
pub mod random;
pub mod table;

#[cfg(target_arch = "wasm32")]
pub mod browser;

/// The game engine this crate builds on, re-exported, so that a frontend that names only this
/// crate reaches the engine's types: the same crate, not a copy.
pub use codebrix_gameengine;

pub use cards::{
    BuiltInDecks, Card, CardDefinition, CardId, CardPile, CardWorld, Deck, DeckId, DeckOptions,
    PileId,
};
pub use catalog::{AssetCatalog, AssetEntry};
pub use compose::{
    compose_text_svg, CardComposer, CardFace, CardTextAlign, CardTextBox, ComposedCard,
    TextOverflow, TextSvg,
};
pub use dice::{Die, DieFace};
pub use error::CardsError;
pub use geometry::{Color, RectangleF, SizeF, Vector2};
pub use layout::{CardLayout, CardPose, OccupiedDropRule};
pub use random::{CardsRandom, SeededRandom};
pub use table::CardsAndDiceTable;
