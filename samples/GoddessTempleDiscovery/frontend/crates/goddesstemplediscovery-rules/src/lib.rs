//! # goddesstemplediscovery-rules
//!
//! The rules of Goddess Temple Discovery and every card's content, as plain Rust with no
//! dependency (the standard library only). Two to four fictional expeditions dig at Warka, the
//! ancient Uruk, through the twelve real pre-war campaigns of the German excavations; they spend
//! their dice to dig, recruit Specialists, study Tablets and survey the Site Row, and publish their
//! finds as Preliminary Reports. A Discovery marked as one of Her stars is one of Holy Inanna's own
//! finds.
//!
//! The crate holds the whole rule set: the concepts and their names, the numbers, the behaviour
//! and the data tables, with tests that pin each rule's cases and expected values.
//!
//! It knows nothing of a browser: no canvas, no storage, no PDF, no rendering, no threads, no
//! clock and no file access. It builds for the host (where its tests run) and for
//! `wasm32-unknown-unknown` (the game's frontend) alike.
//!
//! ## The modules
//!
//! - [`cards`]: the card types (Discovery, Tablet, Specialist, Season, Favor, team profile,
//!   person, period, glossary entry, quotation) and the nine depth tiers.
//! - [`content`]: every card and every text of the game, as data, with the
//!   newspaper headlines in their three editions and the paper's bylines.
//! - [`engine`]: the game itself - setup, seasons, turns, the legal actions, applying an action,
//!   the events the presentation animates, previews of a dig or a report, and the state hash.
//! - [`editions`]: which edition of a headline a game prints, chosen from its seed,
//!   with the few text helpers it rests on.
//! - [`brains`]: the computer teams' decision procedure and its three temperaments.
//! - [`scoring`]: how a Preliminary Report is classified and scored, and the final tally.
//! - [`journal`]: the Field Journal entries the engine writes, and [`journal::JournalRecord`],
//!   the plain data a backend turns into the Field Journal PDF (each season and discovery with its
//!   card and the headline edition the game printed, so the backend needs no copy of the content).
//! - [`random`]: the randomness, behind the [`random::RulesRandom`] trait.
//!
//! ## Randomness and replay
//!
//! Every shuffle and every die the engine uses comes from ONE [`random::RulesRandom`] it owns. The
//! default, [`random::GameRandom`], is a small seeded generator (xorshift64*, seeded through
//! SplitMix64), so a seed and an action sequence replay a game exactly, on any machine. Only
//! replay within one version of the crate is promised: a change to the generator, the order of
//! the draws or the deck building changes which game a seed plays, and the golden-game tests
//! catch it.
//!
//! The trait is shaped so that another source can be plugged in with
//! [`engine::GameEngine::with_random`]: a deck-and-dice library that decides each outcome up front
//! (a shuffled deck's order, a die's face) answers [`random::RulesRandom::shuffle_order`] and
//! [`random::RulesRandom::roll_die`] with the outcomes it decided, and the engine deals and scores
//! from them.
//!
//! The computer teams draw their small random jitter from a SEPARATE generator the caller passes to
//! [`brains::ComputerBrain::choose`]; [`random::SubtractiveRandom`] is the generator for it, seeded
//! from the game's seed.
//!
//! ## Errors
//!
//! A setup that cannot be played is refused with a [`engine::SetupError`]; an action that is not
//! legal now is refused with an [`engine::IllegalAction`] and changes nothing. A tier outside 1 to
//! 9 or a report number below 1 is a programming error and panics.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

#[macro_use]
mod named_enum;

pub mod brains;
pub mod cards;
pub mod content;
pub mod editions;
pub mod engine;
pub mod journal;
pub mod random;
pub mod scoring;

#[cfg(test)]
mod tests;
