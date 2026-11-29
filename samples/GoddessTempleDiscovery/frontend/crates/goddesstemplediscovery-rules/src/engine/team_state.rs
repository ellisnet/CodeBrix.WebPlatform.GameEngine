use super::{Report, SeatKind, Temperament};
use crate::cards::{DiscoveryCard, SpecialistCard, SpecialistRole, TabletCard, TeamProfile};

/// One team at the table: a read-only view for the presentation, changed only by the
/// [`super::GameEngine`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamState {
    pub(crate) profile: TeamProfile,
    pub(crate) name: String,
    pub(crate) kind: SeatKind,
    pub(crate) temperament: Temperament,
    pub(crate) index: usize,
    pub(crate) setup_index: usize,
    pub(crate) workers: i32,
    pub(crate) hand: Vec<DiscoveryCard>,
    pub(crate) tablets: Vec<TabletCard>,
    pub(crate) specialists: Vec<SpecialistCard>,
    pub(crate) reports: Vec<Report>,
    pub(crate) published_points: i32,
    pub(crate) reroll_available: bool,
    pub(crate) extra_die_next_turn: bool,
    pub(crate) recruit_discount_pending: bool,
    pub(crate) no_hand_limit_this_turn: bool,
    pub(crate) foreman_used_this_turn: bool,
    pub(crate) surveyor_used_this_turn: bool,
    pub(crate) season_free_survey: bool,
    pub(crate) favor_free_surveys: i32,
    pub(crate) plus_two_turns_left: i32,
}

impl TeamState {
    pub(crate) fn new(
        profile: TeamProfile,
        name: String,
        kind: SeatKind,
        temperament: Temperament,
        index: usize,
        setup_index: usize,
    ) -> TeamState {
        TeamState {
            profile,
            name,
            kind,
            temperament,
            index,
            setup_index,
            workers: 0,
            hand: Vec::new(),
            tablets: Vec::new(),
            specialists: Vec::new(),
            reports: Vec::new(),
            published_points: 0,
            reroll_available: false,
            extra_die_next_turn: false,
            recruit_discount_pending: false,
            no_hand_limit_this_turn: false,
            foreman_used_this_turn: false,
            surveyor_used_this_turn: false,
            season_free_survey: false,
            favor_free_surveys: 0,
            plus_two_turns_left: 0,
        }
    }

    /// The team profile (colour, emblem, motto).
    pub fn profile(&self) -> &TeamProfile {
        &self.profile
    }

    /// The team's name, unique at the table.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Human or computer.
    pub fn kind(&self) -> SeatKind {
        self.kind
    }

    /// The computer temperament.
    pub fn temperament(&self) -> Temperament {
        self.temperament
    }

    /// The team's place in the (shuffled) seat order, from 0.
    pub fn index(&self) -> usize {
        self.index
    }

    /// The index of the seat in [`super::GameSetup::seats`] this team came from.
    pub fn setup_index(&self) -> usize {
        self.setup_index
    }

    /// The Workers the team holds.
    pub fn workers(&self) -> i32 {
        self.workers
    }

    /// The unpublished Discoveries, in the order they were excavated.
    pub fn hand(&self) -> &[DiscoveryCard] {
        &self.hand
    }

    /// The Tablets held.
    pub fn tablets(&self) -> &[TabletCard] {
        &self.tablets
    }

    /// The Specialists recruited (at most four).
    pub fn specialists(&self) -> &[SpecialistCard] {
        &self.specialists
    }

    /// The published reports, in order.
    pub fn reports(&self) -> &[Report] {
        &self.reports
    }

    /// Points of every published report plus points scored by Favors.
    pub fn published_points(&self) -> i32 {
        self.published_points
    }

    /// Star-marked Discoveries held, published and unpublished.
    pub fn star_count(&self) -> usize {
        self.hand.iter().filter(|c| c.is_starred).count()
            + self
                .reports
                .iter()
                .map(|r| r.cards.iter().filter(|c| c.is_starred).count())
                .sum::<usize>()
    }

    /// The cards counted against the hand limit: Discoveries and Tablets.
    pub fn hand_count(&self) -> usize {
        self.hand.len() + self.tablets.len()
    }

    /// True while the RerollOnce season's re-roll is unused.
    pub fn reroll_available(&self) -> bool {
        self.reroll_available
    }

    /// True while a PlusTwoNextDig Favor waits for the next dig.
    pub fn plus_two_pending(&self) -> bool {
        self.plus_two_turns_left > 0
    }

    /// True when the next roll uses three dice and keeps the best two.
    pub fn extra_die_next_turn(&self) -> bool {
        self.extra_die_next_turn
    }

    /// True when a free survey (the season's or a Favor's) is waiting; the Surveyor's own use is
    /// not counted here.
    pub fn free_survey_pending(&self) -> bool {
        self.season_free_survey || self.favor_free_surveys > 0
    }

    /// True when the next recruit costs one less (a RecruitDiscount Favor).
    pub fn recruit_discount_pending(&self) -> bool {
        self.recruit_discount_pending
    }

    /// True when the hand limit does not apply at the end of this turn.
    pub fn no_hand_limit_this_turn(&self) -> bool {
        self.no_hand_limit_this_turn
    }

    /// True once the Foreman's +1 has been used this turn.
    pub fn foreman_used_this_turn(&self) -> bool {
        self.foreman_used_this_turn
    }

    /// True once the Surveyor's free survey has been used this turn.
    pub fn surveyor_used_this_turn(&self) -> bool {
        self.surveyor_used_this_turn
    }

    /// True when the team holds a Specialist of this role.
    pub fn has_role(&self, role: SpecialistRole) -> bool {
        self.specialists.iter().any(|s| s.role == role)
    }
}
