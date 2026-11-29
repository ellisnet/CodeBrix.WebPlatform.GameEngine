use super::{game_rules, GameEvent, GamePhase, GameSetup, TeamState};
use crate::cards::{DiscoveryCard, FavorCard, SeasonCard, SpecialistCard, TabletCard};
use crate::journal::JournalEntry;

/// Everything on the table: a read-only view for the presentation, changed only by the
/// [`super::GameEngine`].
#[derive(Debug, Clone, PartialEq)]
pub struct GameState {
    pub(crate) setup: GameSetup,
    pub(crate) seed: i32,
    pub(crate) seasons: Vec<SeasonCard>,
    pub(crate) season_index: usize,
    pub(crate) turn_in_season: i32,
    pub(crate) turn_order_position: usize,
    pub(crate) teams: Vec<TeamState>,
    pub(crate) site_row: [Option<DiscoveryCard>; game_rules::SITE_ROW_SIZE],
    pub(crate) expedition_row: [Option<SpecialistCard>; game_rules::EXPEDITION_ROW_SIZE],
    pub(crate) site_deck: Vec<DiscoveryCard>,
    pub(crate) tablet_deck: Vec<TabletCard>,
    pub(crate) tablet_discard: Vec<TabletCard>,
    pub(crate) expedition_deck: Vec<SpecialistCard>,
    pub(crate) favor_deck: Vec<FavorCard>,
    pub(crate) favor_discard: Vec<FavorCard>,
    pub(crate) discarded_discoveries: Vec<DiscoveryCard>,
    pub(crate) dice: Vec<i32>,
    pub(crate) chosen: Vec<usize>,
    pub(crate) die_a_used: bool,
    pub(crate) die_b_used: bool,
    pub(crate) favor_drawn_this_turn: bool,
    pub(crate) phase: GamePhase,
    pub(crate) journal: Vec<JournalEntry>,
    pub(crate) events: Vec<GameEvent>,
    pub(crate) action_count: usize,
}

impl GameState {
    pub(crate) fn new(setup: GameSetup, seed: i32, seasons: Vec<SeasonCard>) -> GameState {
        GameState {
            setup,
            seed,
            seasons,
            season_index: 0,
            turn_in_season: 0,
            turn_order_position: 0,
            teams: Vec::new(),
            site_row: Default::default(),
            expedition_row: Default::default(),
            site_deck: Vec::new(),
            tablet_deck: Vec::new(),
            tablet_discard: Vec::new(),
            expedition_deck: Vec::new(),
            favor_deck: Vec::new(),
            favor_discard: Vec::new(),
            discarded_discoveries: Vec::new(),
            dice: Vec::new(),
            chosen: Vec::new(),
            die_a_used: false,
            die_b_used: false,
            favor_drawn_this_turn: false,
            phase: GamePhase::SeasonStart,
            journal: Vec::new(),
            events: Vec::new(),
            action_count: 0,
        }
    }

    /// The setup the game was started from.
    pub fn setup(&self) -> &GameSetup {
        &self.setup
    }

    /// The seed in use (the setup's, or the one chosen when it gave none).
    pub fn seed(&self) -> i32 {
        self.seed
    }

    /// The seasons of the game, in order.
    pub fn seasons(&self) -> &[SeasonCard] {
        &self.seasons
    }

    /// The number of seasons.
    pub fn season_count(&self) -> usize {
        self.seasons.len()
    }

    /// The current season.
    pub fn season(&self) -> Option<&SeasonCard> {
        self.seasons.get(self.season_index)
    }

    /// The current season's index, from 0.
    pub fn season_index(&self) -> usize {
        self.season_index
    }

    /// The round within the season, from 0 to the setup's turns per season less one.
    pub fn turn_in_season(&self) -> i32 {
        self.turn_in_season
    }

    /// How many teams have already played in this round (0 for the round's first team).
    pub fn turn_order_position(&self) -> usize {
        self.turn_order_position
    }

    /// The team that plays first this season (the first team rotates each season).
    pub fn first_team_index(&self) -> usize {
        if self.teams.is_empty() {
            0
        } else {
            self.season_index % self.teams.len()
        }
    }

    /// The index in [`teams`](Self::teams) of the team whose turn it is.
    pub fn current_team_index(&self) -> usize {
        if self.teams.is_empty() {
            0
        } else {
            (self.first_team_index() + self.turn_order_position) % self.teams.len()
        }
    }

    /// The team whose turn it is.
    pub fn current_team(&self) -> &TeamState {
        &self.teams[self.current_team_index()]
    }

    pub(crate) fn current_team_mut(&mut self) -> &mut TeamState {
        let index = self.current_team_index();
        &mut self.teams[index]
    }

    /// The teams, in seat order.
    pub fn teams(&self) -> &[TeamState] {
        &self.teams
    }

    /// The five Site Row slots; a slot is `None` only when the Site deck is empty.
    pub fn site_row(&self) -> &[Option<DiscoveryCard>] {
        &self.site_row
    }

    /// The four Expedition Row slots; a slot is `None` only when the Expedition deck is empty.
    pub fn expedition_row(&self) -> &[Option<SpecialistCard>] {
        &self.expedition_row
    }

    /// Cards left in the Site deck.
    pub fn site_deck_count(&self) -> usize {
        self.site_deck.len()
    }

    /// Cards left in the Tablet deck (the spent Tablets are reshuffled into it when it runs out).
    pub fn tablet_deck_count(&self) -> usize {
        self.tablet_deck.len()
    }

    /// Spent and discarded Tablets waiting to be reshuffled.
    pub fn tablet_discard_count(&self) -> usize {
        self.tablet_discard.len()
    }

    /// Cards left in the Expedition deck.
    pub fn expedition_deck_count(&self) -> usize {
        self.expedition_deck.len()
    }

    /// Cards left in the Favor deck (drawn Favors are reshuffled into it when it runs out).
    pub fn favor_deck_count(&self) -> usize {
        self.favor_deck.len()
    }

    /// The dice values: empty before the roll, two values, or three when an extra die was rolled.
    pub fn dice(&self) -> &[i32] {
        &self.dice
    }

    /// The indices in [`dice`](Self::dice) of the two kept dice: Die A first, then Die B (empty
    /// before the roll).
    pub fn chosen_dice(&self) -> &[usize] {
        &self.chosen
    }

    /// The value of Die A, or 0 before the roll.
    pub fn die_a(&self) -> i32 {
        if self.chosen.len() == 2 {
            self.dice[self.chosen[0]]
        } else {
            0
        }
    }

    /// The value of Die B, or 0 before the roll.
    pub fn die_b(&self) -> i32 {
        if self.chosen.len() == 2 {
            self.dice[self.chosen[1]]
        } else {
            0
        }
    }

    /// True once Die A has been spent this turn.
    pub fn die_a_used(&self) -> bool {
        self.die_a_used
    }

    /// True once Die B has been spent this turn.
    pub fn die_b_used(&self) -> bool {
        self.die_b_used
    }

    /// True when the two kept dice show the same value.
    pub fn is_doubles(&self) -> bool {
        self.chosen.len() == 2 && self.die_a() == self.die_b()
    }

    /// True once this turn's doubles have drawn their Favor.
    pub fn favor_drawn_this_turn(&self) -> bool {
        self.favor_drawn_this_turn
    }

    /// The phase of the current turn.
    pub fn phase(&self) -> GamePhase {
        self.phase
    }

    /// True when the game has ended.
    pub fn is_game_over(&self) -> bool {
        self.phase == GamePhase::GameOver
    }

    /// The Field Journal, in the order things were read.
    pub fn journal(&self) -> &[JournalEntry] {
        &self.journal
    }

    /// The events raised since the presentation last called [`super::GameEngine::clear_events`].
    pub fn events(&self) -> &[GameEvent] {
        &self.events
    }

    /// The number of actions applied so far.
    pub fn action_count(&self) -> usize {
        self.action_count
    }
}
