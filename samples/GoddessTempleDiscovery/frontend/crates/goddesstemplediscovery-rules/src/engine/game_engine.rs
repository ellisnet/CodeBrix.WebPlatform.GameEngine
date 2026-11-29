use std::collections::HashSet;

use super::{
    game_rules, CardCatalog, CatalogSnapshot, GameEvent, GameSetup, GameState, SetupError,
    TeamState,
};
use crate::cards::{SeasonEffect, TeamProfile};
use crate::content;
use crate::editions;
use crate::journal::{JournalEntry, JournalEntryKind, JournalPage, JournalRecord};
use crate::random::{self, GameRandom, RulesRandom, ShuffledDeck};
use crate::scoring::{FinalScore, FinalScoring};

const FALLBACK_COLOURS: [&str; 4] = ["#B5482E", "#2E6FB5", "#3E8E4F", "#8E3EA0"];

/// The rules of Goddess Temple Discovery: deals the decks, runs seasons and turns, checks and
/// applies every action, raises events for the presentation, keeps the Field Journal, and scores.
/// Deterministic for a seed (or a random source) and an action sequence.
pub struct GameEngine {
    pub(crate) final_season_discovery_id: Option<String>,
    pub(crate) random: Box<dyn RulesRandom>,
    pub(crate) state: GameState,
    pub(crate) apply_events: Vec<GameEvent>,
    pub(crate) journal_keys: HashSet<String>,
}

impl std::fmt::Debug for GameEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GameEngine")
            .field("state", &self.state)
            .finish_non_exhaustive()
    }
}

impl GameEngine {
    /// Starts a game on the game's own content ([`CatalogSnapshot::from_catalog`]) when `catalog`
    /// is `None`, or on the given decks: shuffles the seat order and the decks, deals the rows,
    /// and flips the first Season card. Every shuffle and die comes from a [`GameRandom`] seeded
    /// with the setup's seed (or, with none, [`random::fresh_seed`], reported in
    /// [`GameState::seed`]).
    ///
    /// Decisions: a seat whose profile id is not in the catalog gets a plain profile of its own. An
    /// empty team name takes the profile's name; a name already taken (ignoring case) gets " 2",
    /// " 3" appended. The starting Tablets are drawn before the first Season card flips, so their
    /// journal entries come first.
    pub fn new(
        setup: GameSetup,
        catalog: Option<&dyn CardCatalog>,
    ) -> Result<GameEngine, SetupError> {
        let seed = setup.seed.unwrap_or_else(random::fresh_seed);
        Self::start(setup, seed, catalog, Box::new(GameRandom::new(seed)))
    }

    /// Starts a game whose shuffles and dice come from `random` instead of a [`GameRandom`] (for
    /// one, a deck-and-dice library that decides each outcome up front). The setup's seed (or a
    /// fresh one) is still reported in [`GameState::seed`]: the presentation uses it to choose each
    /// headline's edition.
    pub fn with_random(
        setup: GameSetup,
        catalog: Option<&dyn CardCatalog>,
        random: Box<dyn RulesRandom>,
    ) -> Result<GameEngine, SetupError> {
        let seed = setup.seed.unwrap_or_else(random::fresh_seed);
        Self::start(setup, seed, catalog, random)
    }

    fn start(
        setup: GameSetup,
        seed: i32,
        catalog: Option<&dyn CardCatalog>,
        random: Box<dyn RulesRandom>,
    ) -> Result<GameEngine, SetupError> {
        if setup.seats.len() < game_rules::MIN_SEATS || setup.seats.len() > game_rules::MAX_SEATS {
            return Err(SetupError {
                message: "A game has two to four seats.",
            });
        }

        if setup.turns_per_season < game_rules::MIN_TURNS_PER_SEASON
            || setup.turns_per_season > game_rules::MAX_TURNS_PER_SEASON
        {
            return Err(SetupError {
                message: "Turns per season run from 1 to 3.",
            });
        }

        let own;
        let catalog: &dyn CardCatalog = match catalog {
            Some(catalog) => catalog,
            None => {
                own = CatalogSnapshot::from_catalog();
                &own
            }
        };

        if catalog.seasons().is_empty() {
            return Err(SetupError {
                message: "The catalog holds no seasons.",
            });
        }

        let mut engine = GameEngine {
            final_season_discovery_id: catalog.final_season_discovery_id().map(str::to_owned),
            random,
            state: GameState::new(setup, seed, catalog.seasons().to_vec()),
            apply_events: Vec::new(),
            journal_keys: HashSet::new(),
        };
        engine.set_up(catalog);
        Ok(engine)
    }

    /// The table, for the presentation to read.
    pub fn state(&self) -> &GameState {
        &self.state
    }

    /// Clears [`GameState::events`] once the presentation has shown them.
    pub fn clear_events(&mut self) {
        self.state.events.clear();
    }

    /// The scores as they stand (final once the game is over); valid at any time. One score per
    /// team, in seat order.
    pub fn final_scores(&self) -> Vec<FinalScore> {
        FinalScoring::compute(&self.state.teams)
    }

    /// What the Field Journal PDF is made from, as it stands now: every journal entry in order
    /// (each Season and Discovery entry with its card and the headline edition this game prints),
    /// the teams in seat order, the scores once the game is over (empty before), the seed (which
    /// chooses each headline's edition) and the date to print on the cover, as the caller gives it
    /// (the desktop game prints `yyyy-MM-dd`; there is no clock here).
    pub fn journal_record(&self, date: &str) -> JournalRecord {
        JournalRecord {
            pages: self
                .state
                .journal
                .iter()
                .map(|entry| self.journal_page(entry))
                .collect(),
            team_names: self.state.teams.iter().map(|t| t.name.clone()).collect(),
            scores: if self.state.is_game_over() {
                self.final_scores()
            } else {
                Vec::new()
            },
            date: date.to_owned(),
            seed: self.state.seed,
        }
    }

    fn journal_page(&self, entry: &JournalEntry) -> JournalPage {
        let s = &self.state;
        let mut page = JournalPage {
            entry: entry.clone(),
            headline: None,
            discovery: None,
            season: None,
        };
        match entry.kind {
            JournalEntryKind::Season => {
                if let Some(season) = s.seasons.iter().find(|c| c.year == entry.season_year) {
                    page.headline = Some(editions::for_season(s.seed, season));
                    page.season = Some(season.clone());
                }
            }
            JournalEntryKind::Discovery => {
                let everywhere = s
                    .site_row
                    .iter()
                    .flatten()
                    .chain(s.site_deck.iter())
                    .chain(s.teams.iter().flat_map(|t| {
                        t.hand
                            .iter()
                            .chain(t.reports.iter().flat_map(|r| r.cards.iter()))
                    }))
                    .chain(s.discarded_discoveries.iter());
                if let Some(card) = everywhere.into_iter().find(|c| c.title == entry.title) {
                    page.headline = Some(editions::for_discovery(s.seed, card));
                    page.discovery = Some(card.clone());
                }
            }
            _ => {}
        }

        page
    }

    pub(crate) fn effect(&self) -> SeasonEffect {
        self.state.season().map_or(SeasonEffect::None, |s| s.effect)
    }

    fn set_up(&mut self, catalog: &dyn CardCatalog) {
        let seats = self.state.setup.seats.clone();
        let mut order: Vec<usize> = (0..seats.len()).collect();
        random::shuffle_with(self.random.as_mut(), &mut order, ShuffledDeck::SeatOrder);
        let mut names: HashSet<String> = HashSet::new();
        for (i, &setup_index) in order.iter().enumerate() {
            let seat = &seats[setup_index];
            let profile = seat
                .team_profile_id
                .as_deref()
                .and_then(|id| catalog.teams().iter().find(|t| t.id == id))
                .cloned();
            let name = if !seat.team_name.trim().is_empty() {
                seat.team_name.trim().to_owned()
            } else {
                match &profile {
                    Some(p) if !p.name.trim().is_empty() => p.name.clone(),
                    _ => format!("Team {}", setup_index + 1),
                }
            };
            let mut unique = name.clone();
            let mut n = 2;
            while !names.insert(content::upper_invariant(&unique)) {
                unique = format!("{name} {n}");
                n += 1;
            }

            let profile = profile.unwrap_or_else(|| TeamProfile {
                id: seat
                    .team_profile_id
                    .clone()
                    .unwrap_or_else(|| format!("team-{}", setup_index + 1)),
                name: unique.clone(),
                art_key: String::new(),
                colour: FALLBACK_COLOURS[setup_index % FALLBACK_COLOURS.len()].to_owned(),
                motto: String::new(),
            });
            let mut team =
                TeamState::new(profile, unique, seat.kind, seat.temperament, i, setup_index);
            team.workers = game_rules::STARTING_WORKERS;
            self.state.teams.push(team);
        }

        self.state.site_deck =
            super::site_deck_builder::build(catalog.discoveries(), self.random.as_mut());
        self.state.tablet_deck = catalog.tablets().to_vec();
        random::shuffle_with(
            self.random.as_mut(),
            &mut self.state.tablet_deck,
            ShuffledDeck::TabletDeck,
        );
        self.state.expedition_deck = catalog.specialists().to_vec();
        random::shuffle_with(
            self.random.as_mut(),
            &mut self.state.expedition_deck,
            ShuffledDeck::ExpeditionDeck,
        );
        self.state.favor_deck = catalog.favors().to_vec();
        random::shuffle_with(
            self.random.as_mut(),
            &mut self.state.favor_deck,
            ShuffledDeck::FavorDeck,
        );

        for slot in 0..game_rules::SITE_ROW_SIZE {
            self.state.site_row[slot] = self.draw_site();
        }

        for slot in 0..game_rules::EXPEDITION_ROW_SIZE {
            self.state.expedition_row[slot] = self.draw_specialist();
        }

        let first_year = self.state.seasons[0].year.clone();
        for team in 0..self.state.teams.len() {
            for _ in 0..game_rules::STARTING_TABLETS {
                self.give_tablet(team, &first_year);
            }
        }

        self.start_season(0);
    }

    pub(crate) fn raise(&mut self, event: GameEvent) {
        self.apply_events.push(event.clone());
        self.state.events.push(event);
    }

    pub(crate) fn write(&mut self, entry: JournalEntry, once_key: Option<String>) {
        if let Some(key) = once_key {
            if !self.journal_keys.insert(key) {
                return;
            }
        }

        self.state.journal.push(entry.clone());
        self.raise(GameEvent::JournalEntryAdded { entry });
    }
}
