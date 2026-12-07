use std::borrow::Borrow;

use crate::cards::DiscoveryCard;
use crate::engine::{game_rules, ReportKind};

/// How a Preliminary Report is classified and scored: three or more cards, worth their printed
/// points plus the kind's bonus.
#[derive(Debug, Clone, Copy)]
pub struct ReportScoring;

impl ReportScoring {
    /// The kind of a report of these cards (given as cards or as references to them).
    ///
    /// Decisions: a report of fewer than three cards (the engine never makes one; the rule is kept
    /// for safety) is always [`ReportKind::Plain`]. A sequence report needs every card from a
    /// different period and those periods consecutive in [`crate::cards::Period`] order, three or
    /// more of them; a mixed report with repeated periods is plain.
    pub fn classify<C: Borrow<DiscoveryCard>>(cards: &[C]) -> ReportKind {
        if cards.len() < game_rules::MIN_REPORT_CARDS {
            return ReportKind::Plain;
        }

        let mut periods: Vec<usize> = cards.iter().map(|c| c.borrow().period.index()).collect();
        periods.sort_unstable();
        let mut distinct = periods.clone();
        distinct.dedup();
        if distinct.len() == 1 {
            return ReportKind::Stratigraphy;
        }

        if distinct.len() == periods.len()
            && periods.len() >= game_rules::MIN_SEQUENCE_PERIODS
            && periods.windows(2).all(|w| w[1] == w[0] + 1)
        {
            return ReportKind::Sequence;
        }

        ReportKind::Plain
    }

    /// The kind and the points a report of these cards scores: the printed points of every card,
    /// the kind's bonus per card, +1 with a Photographer and +1 in the publishing season.
    pub fn score<C: Borrow<DiscoveryCard>>(
        cards: &[C],
        has_photographer: bool,
        publish_bonus_season: bool,
    ) -> (ReportKind, i32) {
        let kind = Self::classify(cards);
        let count = cards.len() as i32;
        let mut points: i32 = cards.iter().map(|c| c.borrow().points()).sum();
        points += match kind {
            ReportKind::Stratigraphy => game_rules::STRATIGRAPHY_BONUS_PER_CARD * count,
            ReportKind::Sequence => game_rules::SEQUENCE_BONUS_PER_CARD * count,
            ReportKind::Plain => 0,
        };
        if has_photographer {
            points += game_rules::PHOTOGRAPHER_BONUS;
        }

        if publish_bonus_season {
            points += game_rules::SEASON_PUBLISH_BONUS;
        }

        (kind, points)
    }
}
