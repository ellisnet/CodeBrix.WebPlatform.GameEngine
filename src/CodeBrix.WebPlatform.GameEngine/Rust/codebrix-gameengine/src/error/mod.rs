//! [`EngineError`]: every failure of the engine, in plain words.

use std::fmt;

/// Every failure the engine reports. The message always says what is wrong and, where it can,
/// what to do about it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum EngineError {
    /// An argument was out of range or not usable (a zero length, a NaN, an empty name).
    InvalidArgument(String),
    /// Something asked for by name or id does not exist.
    NotFound(String),
    /// Data in a file format could not be read.
    Format {
        /// The format ("JSON", "XML", ".gts", "input profile", ...).
        format: String,
        /// What is wrong, with the place in the data where the reader knows it.
        message: String,
    },
    /// The engine does not do this (in this build, or ever).
    Unsupported(String),
    /// The call does not fit the engine's present state.
    InvalidState(String),
}

impl EngineError {
    /// A format error.
    pub fn format(format: impl Into<String>, message: impl Into<String>) -> EngineError {
        EngineError::Format { format: format.into(), message: message.into() }
    }

    /// An invalid-argument error.
    pub fn invalid(message: impl Into<String>) -> EngineError {
        EngineError::InvalidArgument(message.into())
    }

    /// A not-found error.
    pub fn not_found(message: impl Into<String>) -> EngineError {
        EngineError::NotFound(message.into())
    }
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EngineError::InvalidArgument(message) => write!(f, "invalid argument: {message}"),
            EngineError::NotFound(message) => write!(f, "not found: {message}"),
            EngineError::Format { format, message } => write!(f, "{format} could not be read: {message}"),
            EngineError::Unsupported(message) => write!(f, "not supported: {message}"),
            EngineError::InvalidState(message) => write!(f, "not possible now: {message}"),
        }
    }
}

impl std::error::Error for EngineError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_are_plain() {
        assert_eq!(EngineError::format("JSON", "line 1").to_string(), "JSON could not be read: line 1");
        assert_eq!(EngineError::invalid("x").to_string(), "invalid argument: x");
        assert_eq!(EngineError::not_found("y").to_string(), "not found: y");
        assert_eq!(EngineError::Unsupported("z".into()).to_string(), "not supported: z");
        assert_eq!(EngineError::InvalidState("w".into()).to_string(), "not possible now: w");
    }
}
