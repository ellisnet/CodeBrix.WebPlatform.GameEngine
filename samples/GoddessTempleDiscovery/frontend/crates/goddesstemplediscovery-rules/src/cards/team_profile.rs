/// A fictional expedition team a player may choose (or a computer takes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamProfile {
    /// A stable kebab-case identifier.
    pub id: String,
    /// The team's name.
    pub name: String,
    /// The key of the team's emblem.
    pub art_key: String,
    /// The team's colour as a CSS hex value.
    pub colour: String,
    /// A short motto.
    pub motto: String,
}
