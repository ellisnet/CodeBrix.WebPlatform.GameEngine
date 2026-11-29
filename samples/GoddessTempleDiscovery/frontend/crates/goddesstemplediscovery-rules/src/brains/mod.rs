//! The computer teams (the desktop `GoddessTempleDiscovery.Rules.Brains`): one decision procedure,
//! three weightings (DESIGN.md section 10).

mod computer_brain;
mod temperament_weights;

pub use computer_brain::ComputerBrain;
pub use temperament_weights::TemperamentWeights;
