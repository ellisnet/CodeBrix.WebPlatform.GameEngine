//! The computer teams: one decision procedure, three weightings (one per temperament). Every
//! action it chooses is one of the engine's legal actions, so a computer team never makes an
//! illegal move.

mod computer_brain;
mod temperament_weights;

pub use computer_brain::ComputerBrain;
pub use temperament_weights::TemperamentWeights;
