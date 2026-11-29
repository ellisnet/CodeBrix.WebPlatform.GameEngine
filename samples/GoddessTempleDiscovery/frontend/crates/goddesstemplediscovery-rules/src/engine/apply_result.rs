use super::{GameAction, GameEvent};

/// The outcome of [`super::GameEngine::apply`].
#[derive(Debug, Clone, PartialEq)]
pub struct ApplyResult {
    /// The action applied.
    pub action: GameAction,
    /// The events the action raised, in order.
    pub events: Vec<GameEvent>,
}
