/// What a dig would come to: the number to reach, the total, and every modifier that counts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DigPreview {
    /// The site's Dig Number after difficulty and the season.
    pub needed: i32,
    /// The die value or sum plus every modifier.
    pub total: i32,
    /// True when the dig is legal and [`total`](Self::total) reaches [`needed`](Self::needed).
    pub can_dig: bool,
    /// Readable lines such as "Architect +1" or "2 Workers +2".
    pub modifiers: Vec<String>,
}
