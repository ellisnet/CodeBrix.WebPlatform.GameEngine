/// A short quotation for a loading line or a card flavor line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quotation {
    /// The words, at most about thirty-five.
    pub text: String,
    /// Who, in what work, when.
    pub attribution: String,
    /// True for an ancient author's or an excavator's own words; false for a modern scholar.
    pub is_primary: bool,
    /// The library file or publication.
    pub sources: String,
}
