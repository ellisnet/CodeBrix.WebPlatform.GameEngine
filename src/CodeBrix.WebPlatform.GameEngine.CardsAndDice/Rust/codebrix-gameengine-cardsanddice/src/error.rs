//! The crate's one error type.

use std::fmt;

/// What went wrong in a cards-and-dice call. Every call that can be refused returns this instead
/// of panicking, and a refused call changes nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CardsError {
    /// An argument is out of range, blank, not finite or otherwise unusable.
    InvalidArgument(String),
    /// An id or key names nothing (a removed pile, a card of another world, an unknown asset).
    NotFound(String),
    /// The call does not fit the present state (dealing into the deck's own draw pile, a pile that
    /// already has an area, ...).
    InvalidState(String),
    /// A document (the catalog) could not be read.
    Format {
        /// What was being read ("catalog.json", "JSON").
        format: String,
        /// What is wrong, with the line and column where there is one.
        message: String,
    },
}

impl CardsError {
    pub(crate) fn invalid(message: impl Into<String>) -> CardsError {
        CardsError::InvalidArgument(message.into())
    }

    pub(crate) fn not_found(message: impl Into<String>) -> CardsError {
        CardsError::NotFound(message.into())
    }

    pub(crate) fn state(message: impl Into<String>) -> CardsError {
        CardsError::InvalidState(message.into())
    }

    pub(crate) fn format(format: impl Into<String>, message: impl Into<String>) -> CardsError {
        CardsError::Format {
            format: format.into(),
            message: message.into(),
        }
    }
}

impl fmt::Display for CardsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CardsError::InvalidArgument(message) => write!(f, "Invalid argument: {message}"),
            CardsError::NotFound(message) => write!(f, "Not found: {message}"),
            CardsError::InvalidState(message) => write!(f, "Not possible now: {message}"),
            CardsError::Format { format, message } => {
                write!(f, "Could not read {format}: {message}")
            }
        }
    }
}

impl std::error::Error for CardsError {}

/// The crate's result type.
pub type CardsResult<T> = Result<T, CardsError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_says_what_kind_of_error_it_is() {
        assert_eq!(
            CardsError::invalid("count").to_string(),
            "Invalid argument: count"
        );
        assert_eq!(
            CardsError::not_found("pile 3").to_string(),
            "Not found: pile 3"
        );
        assert_eq!(
            CardsError::state("busy").to_string(),
            "Not possible now: busy"
        );
        assert_eq!(
            CardsError::format("JSON", "line 1").to_string(),
            "Could not read JSON: line 1"
        );
    }
}
