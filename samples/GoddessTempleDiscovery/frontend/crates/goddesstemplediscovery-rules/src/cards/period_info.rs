use super::Period;

/// One period of the timeline, for the timeline screen and the period band on cards.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeriodInfo {
    /// The period.
    pub period: Period,
    /// The display name.
    pub name: String,
    /// The years, such as "about 3500 to 3300 BCE".
    pub years: String,
    /// The Eanna levels, or empty.
    pub levels: String,
    /// The key of the period icon.
    pub art_key: String,
    /// Two to four plain sentences on what happened at Uruk then.
    pub summary: String,
    /// The sources.
    pub sources: String,
}
