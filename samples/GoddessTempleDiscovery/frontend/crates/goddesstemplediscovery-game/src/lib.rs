//! # goddesstemplediscovery-game
//!
//! The GoddessTempleDiscovery game on the table, browser-free (host-tested): it mirrors the desktop game's
//! `GoddessTempleDiscovery.Game` library module by module, over the CodeBrix.WebPlatform game engine's draw lists
//! and the CardsAndDice crate's browser-free table model. It knows nothing of a browser: the frontend gives it the
//! fonts (as a [`text::GlyphSource`] and a [`hud::TextMeasure`]), the art (SVG text), the Deco pieces' drawing
//! ([`hud::DecoDrawer`]) and the storage ([`settings::KeyValueStore`]).
//!
//! ## The modules
//!
//! - [`session`]: the table session (`TableSession`): decks per rules deck with the rules card as card data, the
//!   areas, three dice forced to the rules engine's values, every engine event a queued table step ([`queue`]).
//! - [`driver`]: the host logic (`GoddessTempleGameHost` without the window): new game, the computer teams' pace,
//!   the human player's clicks, keys and HUD buttons, the events the panes show.
//! - [`controls`]: the human player's choices and the ticker's wire-service lines.
//! - [`composer`]: the card faces as SVG text, every letter a vector path ([`text`], [`svg`]).
//! - [`hud`]: the table's chrome painted into draw lists; [`layout`]: where everything sits.
//! - [`views`]: the newspaper pages; [`screens`]: the panes' texts, the heritage note verbatim; [`setup`]: the seats.
//! - [`settings`]: the settings and the last setup as key/value text (DESIGN.md section 14's keys).
//! - [`cards`]: the palette and the short labels.
#![warn(missing_docs)]
#![forbid(unsafe_code)]

pub mod cards;
pub mod composer;
pub mod controls;
pub mod driver;
pub mod hud;
pub mod layout;
pub mod queue;
pub mod screens;
pub mod session;
pub mod settings;
pub mod setup;
pub mod svg;
pub mod text;
pub mod views;
