use super::ReportKind;

/// What a report of some cards from the hand would score if published now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReportPreview {
    /// The report kind.
    pub kind: ReportKind,
    /// The points it would score, bonuses included.
    pub points: i32,
    /// True when the report is legal now.
    pub can_publish: bool,
}
