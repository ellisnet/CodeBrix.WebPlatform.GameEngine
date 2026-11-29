//! The game itself (the desktop `GoddessTempleDiscovery.Rules.Engine`): [`GameEngine`] deals the
//! decks, runs seasons and turns, checks and applies every action, raises events for the
//! presentation, keeps the Field Journal, and scores.
//!
//! A presentation drives it in a loop: read [`GameEngine::state`], offer the actions in
//! [`GameEngine::legal_actions`] (a computer team asks [`crate::brains::ComputerBrain`]), call
//! [`GameEngine::apply`], animate the [`GameEvent`]s it returns, and repeat until
//! [`GameState::is_game_over`]. Actions are plain data, so a setup and the list of actions applied
//! is enough to rebuild a game exactly.

mod apply_result;
mod card_catalog;
mod catalog_snapshot;
mod dice_choice;
mod difficulty;
mod dig_preview;
mod errors;
mod game_actions;
mod game_engine;
mod game_engine_apply;
mod game_engine_flow;
mod game_engine_hash;
mod game_engine_legal;
mod game_events;
mod game_phase;
pub mod game_rules;
mod game_setup;
mod game_state;
mod report;
mod report_kind;
mod report_preview;
mod seat_kind;
mod seat_setup;
pub(crate) mod site_deck_builder;
mod team_state;
mod temperament;

pub use apply_result::ApplyResult;
pub use card_catalog::CardCatalog;
pub use catalog_snapshot::CatalogSnapshot;
pub use dice_choice::DiceChoice;
pub use difficulty::Difficulty;
pub use dig_preview::DigPreview;
pub use errors::{IllegalAction, SetupError};
pub use game_actions::GameAction;
pub use game_engine::GameEngine;
pub use game_events::GameEvent;
pub use game_phase::GamePhase;
pub use game_setup::GameSetup;
pub use game_state::GameState;
pub use report::Report;
pub use report_kind::ReportKind;
pub use report_preview::ReportPreview;
pub use seat_kind::SeatKind;
pub use seat_setup::SeatSetup;
pub use team_state::TeamState;
pub use temperament::Temperament;
