//! The session: the whole game without the engine ([`GameSession`]), and the unattended
//! [`AutoPilot`].

pub mod auto_pilot;
pub mod game_session;

pub use auto_pilot::AutoPilot;
pub use game_session::{GameSession, MusicMoment, SessionRequest, VolumeLevels};

#[cfg(test)]
mod tests;
