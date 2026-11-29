use std::fmt;

/// Why a game could not be set up: the seats, the turns per season or the catalog are not playable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetupError {
    /// The reason, in plain words (the desktop game's message).
    pub message: &'static str,
}

impl fmt::Display for SetupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.message)
    }
}

impl std::error::Error for SetupError {}

/// Why an action was refused: it is not legal now. The game is unchanged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IllegalAction {
    /// The reason, in plain words (the same text as [`super::GameEngine::why_illegal`]).
    pub reason: &'static str,
}

impl fmt::Display for IllegalAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.reason)
    }
}

impl std::error::Error for IllegalAction {}
