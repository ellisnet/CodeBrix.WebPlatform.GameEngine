/// One team's score, part by part, as the end-of-game tally counts it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FinalScore {
    /// The team.
    pub team_name: String,
    /// The team's seat-order index.
    pub team_index: usize,
    /// Points of every published report (bonuses included) plus points scored by Favors.
    pub published: i32,
    /// Half the printed points of the unpublished Discoveries, rounded down.
    pub unpublished_half: i32,
    /// Two points per Tablet in hand.
    pub tablets: i32,
    /// Three points per complete set of the four Tablet kinds.
    pub set_bonus: i32,
    /// The Star of Holy Inanna: five points for the most star-marked Discoveries (ties share).
    pub star_bonus: i32,
    /// The sum.
    pub total: i32,
    /// Discoveries held, published and unpublished (the first tie-break).
    pub discovery_count: usize,
    /// The deepest tier among them, 0 for none (the second tie-break).
    pub deepest_tier: i32,
    /// Star-marked Discoveries held, published and unpublished.
    pub star_count: usize,
    /// 1 for the winner; teams still tied after both tie-breaks share a rank.
    pub rank: usize,
}
