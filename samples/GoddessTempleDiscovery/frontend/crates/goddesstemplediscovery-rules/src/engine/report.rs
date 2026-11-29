use super::{game_rules, ReportKind};
use crate::cards::DiscoveryCard;

/// A published Preliminary Report: safe points, numbered per team like the real ones.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// 1 for the First Preliminary Report, 2 for the Second, and so on.
    pub number: usize,
    /// The Discoveries laid down.
    pub cards: Vec<DiscoveryCard>,
    /// The report kind.
    pub kind: ReportKind,
    /// The points it scored, bonuses included.
    pub points: i32,
    /// The season it was published in, such as "1930/31".
    pub season_year: String,
}

impl Report {
    /// The report's title, such as "Second Preliminary Report".
    pub fn title(&self) -> String {
        game_rules::report_title(self.number)
    }
}
