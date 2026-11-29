//! # brixinvaders-game
//!
//! The BrixInvaders sample game on the CodeBrix.WebPlatform game engine, everything of it that
//! is not the browser. It mirrors the desktop game's Game project - its structure, numbers and
//! behaviour - over the browser engine's equivalents, and is tested on the host the same way: the
//! session without an engine, the painters by reading their draw lists, and an unattended full
//! game through the real [`codebrix_gameengine::Engine`].
//!
//! - [`session`]: [`session::GameSession`], the whole game without the engine (the screen flow,
//!   the running game, the attract demo, the high scores, the settings and their storage), and
//!   the unattended [`session::AutoPilot`].
//! - [`screens`]: a painter per screen, the screen director and the start splash; [`hud`]; the
//!   drawing helpers in [`rendering`] (draw lists, sprite catalog, star field, playfield, ship
//!   parts, particle bursts, the composed splash).
//! - [`input`]: the action map's bindings (keyboard, the Classic and Shoulder gamepad profiles)
//!   and the on-screen touch controls.
//! - [`audio`]: the sound table, the music table (which track when - the one table to change)
//!   and the music director over the engine's.
//! - [`rumble`], [`credits`], [`palette`], [`log`].
//! - [`persistence`]: settings, options and high-score tables as key / value text through the
//!   [`persistence::GameStorage`] seam.
//! - [`assets`]: the asset manifest the frontend's loader and the backend share, the keys, and
//!   the registration of loaded assets.
//! - [`BrixInvadersGame`]: the engine `Game` that ties it together.
//!
//! The vocabulary is the desktop game's (and the rules crate's): the player FIRES bolts, the
//! boss has TURRETS and a CANNON. The title on screen is "BRIXINVADERS".

#![warn(missing_docs)]
#![forbid(unsafe_code)]

pub mod assets;
pub mod audio;
pub mod credits;
pub mod game;
pub mod hud;
pub mod input;
pub mod log;
pub mod palette;
pub mod persistence;
pub mod rendering;
pub mod rumble;
pub mod screens;
pub mod session;

pub use game::BrixInvadersGame;

#[cfg(test)]
mod test_support;

#[cfg(test)]
mod full_game_tests;
