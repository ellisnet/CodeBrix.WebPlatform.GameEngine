use std::cmp::Ordering;

use super::FinalScore;
use crate::cards::{TabletCard, TabletKind};
use crate::engine::{game_rules, TeamState};

/// The end-of-game tally, valid at any moment of the game: published points, half the printed
/// points still in the hand, 2 per Tablet, 3 per complete set of the four Tablet kinds, and 5 to the
/// teams with the most star-marked Discoveries.
#[derive(Debug, Clone, Copy)]
pub struct FinalScoring;

impl FinalScoring {
    /// Scores every team, returned in seat order with ranks.
    ///
    /// Decisions: unpublished Discoveries score half their summed points, rounded down once for the
    /// whole hand (not card by card). The Star bonus needs at least one star-marked Discovery; when
    /// nobody has one, nobody gains it. Teams still level after both tie-breaks (most Discoveries,
    /// then deepest Discovery) share the rank.
    pub fn compute(teams: &[TeamState]) -> Vec<FinalScore> {
        let most_stars = teams.iter().map(TeamState::star_count).max().unwrap_or(0);
        let raw: Vec<FinalScore> = teams
            .iter()
            .map(|team| {
                let published = team.published_points();
                let unpublished_half = team.hand().iter().map(|c| c.points()).sum::<i32>() / 2;
                let tablets = team.tablets().len() as i32 * TabletCard::POINT_VALUE;
                let sets = TabletKind::ALL
                    .iter()
                    .map(|k| team.tablets().iter().filter(|t| t.kind == *k).count())
                    .min()
                    .unwrap_or(0) as i32;
                let set_bonus = sets * game_rules::TABLET_SET_BONUS;
                let star_count = team.star_count();
                let star_bonus = if most_stars > 0 && star_count == most_stars {
                    game_rules::STAR_BONUS
                } else {
                    0
                };
                let all = team
                    .hand()
                    .iter()
                    .chain(team.reports().iter().flat_map(|r| r.cards.iter()));
                let (discovery_count, deepest_tier) =
                    all.fold((0usize, 0i32), |(n, d), c| (n + 1, d.max(c.tier)));
                FinalScore {
                    team_name: team.name().to_owned(),
                    team_index: team.index(),
                    published,
                    unpublished_half,
                    tablets,
                    set_bonus,
                    star_bonus,
                    total: published + unpublished_half + tablets + set_bonus + star_bonus,
                    discovery_count,
                    deepest_tier,
                    star_count,
                    rank: 0,
                }
            })
            .collect();

        raw.iter()
            .map(|s| FinalScore {
                rank: 1 + raw
                    .iter()
                    .filter(|o| Self::compare(o, s) == Ordering::Less)
                    .count(),
                ..s.clone()
            })
            .collect()
    }

    /// Orders two scores: [`Ordering::Less`] when `a` places ahead of `b` (the higher total, then
    /// the more Discoveries, then the deeper Discovery), [`Ordering::Equal`] when they are tied
    /// after both tie-breaks.
    pub fn compare(a: &FinalScore, b: &FinalScore) -> Ordering {
        b.total
            .cmp(&a.total)
            .then(b.discovery_count.cmp(&a.discovery_count))
            .then(b.deepest_tier.cmp(&a.deepest_tier))
    }
}
