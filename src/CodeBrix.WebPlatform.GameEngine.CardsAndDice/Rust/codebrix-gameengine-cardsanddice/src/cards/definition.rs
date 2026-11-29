//! [`CardDefinition`]: the shared, unchanging description of a kind of card.

use crate::error::{CardsError, CardsResult};
use std::any::Any;
use std::fmt;
use std::sync::Arc;

/// The artwork and game data shared by any number of physical cards (.NET `CardDefinition`).
///
/// Artwork keys name catalog entries (`"playing/traditional/AS.svg"`, `"backs/royal.svg"`) or
/// artwork the game registers with its renderer under a key of its own. Several definitions may
/// share a `key`: physical identity is never inferred from a definition (see [`crate::Card`]).
#[derive(Clone)]
pub struct CardDefinition {
    /// Definition key; cards stay distinct even when they share it.
    pub key: String,
    /// Display name.
    pub name: String,
    /// Face artwork key.
    pub face: String,
    /// Back artwork key (default [`CardDefinition::DEFAULT_BACK`]).
    pub back: String,
    /// Game-defined number (default 0).
    pub value: i32,
    /// Optional game data of any type, shared by every card of this definition. Read it with
    /// [`data_as`](CardDefinition::data_as).
    pub data: Option<Arc<dyn Any + Send + Sync>>,
}

impl CardDefinition {
    /// The back a definition gets when none is named: `"backs/royal.svg"` (the .NET default).
    pub const DEFAULT_BACK: &'static str = "backs/royal.svg";

    /// A definition with the default back and value 0. Refused when a key, the name or the face is
    /// blank.
    pub fn new(
        key: impl Into<String>,
        name: impl Into<String>,
        face: impl Into<String>,
    ) -> CardsResult<CardDefinition> {
        let definition = CardDefinition {
            key: key.into(),
            name: name.into(),
            face: face.into(),
            back: CardDefinition::DEFAULT_BACK.to_string(),
            value: 0,
            data: None,
        };
        definition.validate()?;
        Ok(definition)
    }

    /// The same definition with another back artwork key.
    pub fn with_back(mut self, back: impl Into<String>) -> CardDefinition {
        self.back = back.into();
        self
    }

    /// The same definition with another value.
    pub fn with_value(mut self, value: i32) -> CardDefinition {
        self.value = value;
        self
    }

    /// The same definition carrying game data (any type).
    pub fn with_data<T: Any + Send + Sync>(mut self, data: T) -> CardDefinition {
        self.data = Some(Arc::new(data));
        self
    }

    /// The game data, when there is some of type `T`.
    pub fn data_as<T: Any>(&self) -> Option<&T> {
        self.data.as_deref().and_then(|d| d.downcast_ref::<T>())
    }

    /// Refused when the key, name, face or back is blank (the fields are public, so a deck checks
    /// every definition again when it is made).
    pub fn validate(&self) -> CardsResult<()> {
        for (what, value) in [
            ("key", &self.key),
            ("name", &self.name),
            ("face", &self.face),
            ("back", &self.back),
        ] {
            if value.trim().is_empty() {
                return Err(CardsError::invalid(format!(
                    "a card definition's {what} must not be blank"
                )));
            }
        }

        Ok(())
    }
}

impl fmt::Debug for CardDefinition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CardDefinition")
            .field("key", &self.key)
            .field("name", &self.name)
            .field("face", &self.face)
            .field("back", &self.back)
            .field("value", &self.value)
            .field("data", &self.data.as_ref().map(|_| "..."))
            .finish()
    }
}

impl PartialEq for CardDefinition {
    /// Equal when every field is equal; data is compared by identity (the same shared value).
    fn eq(&self, other: &CardDefinition) -> bool {
        self.key == other.key
            && self.name == other.name
            && self.face == other.face
            && self.back == other.back
            && self.value == other.value
            && match (&self.data, &other.data) {
                (None, None) => true,
                (Some(a), Some(b)) => Arc::ptr_eq(a, b),
                _ => false,
            }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq)]
    struct Element {
        power: u8,
    }

    #[test]
    fn new_uses_the_royal_back_and_value_zero() {
        let d = CardDefinition::new("fire", "Fire", "my/fire").unwrap();
        assert_eq!(d.back, "backs/royal.svg");
        assert_eq!(d.value, 0);
        assert!(d.data.is_none());
        let d = d.with_back("my/back").with_value(6);
        assert_eq!((d.back.as_str(), d.value), ("my/back", 6));
    }

    #[test]
    fn blank_fields_are_refused() {
        assert!(CardDefinition::new(" ", "n", "f").is_err());
        assert!(CardDefinition::new("k", "", "f").is_err());
        assert!(CardDefinition::new("k", "n", "\t").is_err());
        let d = CardDefinition::new("k", "n", "f").unwrap().with_back("");
        assert!(d.validate().is_err());
    }

    #[test]
    fn game_data_is_read_back_by_type() {
        let d = CardDefinition::new("k", "n", "f")
            .unwrap()
            .with_data(Element { power: 3 });
        assert_eq!(d.data_as::<Element>(), Some(&Element { power: 3 }));
        assert_eq!(d.data_as::<String>(), None);
        let copy = d.clone();
        assert_eq!(copy, d);
        let other = CardDefinition::new("k", "n", "f")
            .unwrap()
            .with_data(Element { power: 3 });
        assert_ne!(other, d, "data compares by identity");
        assert!(format!("{d:?}").contains("\"k\""));
    }
}
