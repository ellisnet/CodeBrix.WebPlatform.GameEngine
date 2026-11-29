//! Seasons, turns and the decks (the desktop `GameEngine.Flow`).

use super::{game_rules, GameEngine, GameEvent, GamePhase};
use crate::cards::{DiscoveryCard, FavorEffect, SeasonEffect, SpecialistCard};
use crate::journal::JournalWriter;
use crate::random::{self, ShuffledDeck};

impl GameEngine {
    /// Flips a Season card and applies its effect. Decisions: FreeSurvey gives every team one free
    /// survey that lasts the season; RerollOnce gives every team one re-roll that lasts the season;
    /// GainWorker is paid at once.
    pub(crate) fn start_season(&mut self, index: usize) {
        self.state.season_index = index;
        self.state.turn_in_season = 0;
        self.state.turn_order_position = 0;
        let season = self.state.seasons[index].clone();
        self.raise(GameEvent::SeasonStarted {
            season: season.clone(),
        });
        self.write(
            JournalWriter::for_season(&season),
            Some(format!("season:{index}")),
        );
        match season.effect {
            SeasonEffect::FreeSurvey => {
                for team in &mut self.state.teams {
                    team.season_free_survey = true;
                }
            }
            SeasonEffect::GainWorker => {
                for i in 0..self.state.teams.len() {
                    self.state.teams[i].workers += 1;
                    let team_name = self.state.teams[i].name.clone();
                    self.raise(GameEvent::WorkerGained {
                        team_name,
                        count: 1,
                    });
                }
            }
            SeasonEffect::RerollOnce => {
                for team in &mut self.state.teams {
                    team.reroll_available = true;
                }
            }
            SeasonEffect::FinalSeason => self.bring_final_season_discovery(),
            _ => {}
        }

        self.begin_turn(GamePhase::SeasonStart);
    }

    fn begin_turn(&mut self, phase: GamePhase) {
        self.state.phase = phase;
        let team_name = self.state.current_team().name.clone();
        self.raise(GameEvent::TurnStarted { team_name });
    }

    /// Decision: the PlusTwoNextDig Favor lasts the rest of this turn and the team's next turn,
    /// then lapses.
    pub(crate) fn finish_turn(&mut self) {
        let team = self.state.current_team_mut();
        team.foreman_used_this_turn = false;
        team.surveyor_used_this_turn = false;
        team.no_hand_limit_this_turn = false;
        if team.plus_two_turns_left > 0 {
            team.plus_two_turns_left -= 1;
        }

        let team_name = team.name.clone();
        let s = &mut self.state;
        s.dice.clear();
        s.chosen.clear();
        s.die_a_used = false;
        s.die_b_used = false;
        s.favor_drawn_this_turn = false;
        self.raise(GameEvent::TurnEnded { team_name });

        let s = &mut self.state;
        s.turn_order_position += 1;
        if s.turn_order_position < s.teams.len() {
            self.begin_turn(GamePhase::AwaitRoll);
            return;
        }

        s.turn_order_position = 0;
        s.turn_in_season += 1;
        if s.turn_in_season < s.setup.turns_per_season {
            self.begin_turn(GamePhase::AwaitRoll);
            return;
        }

        self.end_season();
    }

    /// Ends the season: every team gains its Worker and the season's grants lapse. Nothing is
    /// published for a team automatically, not even in the final season: finds left in a hand at
    /// the end score half (DESIGN.md section 5), which is what keeps publishing worth doing.
    fn end_season(&mut self) {
        for i in 0..self.state.teams.len() {
            let team = &mut self.state.teams[i];
            team.workers += game_rules::SEASON_END_WORKERS;
            let team_name = team.name.clone();
            self.raise(GameEvent::WorkerGained {
                team_name,
                count: game_rules::SEASON_END_WORKERS,
            });
            let team = &mut self.state.teams[i];
            team.reroll_available = false;
            team.season_free_survey = false;
        }

        if self.state.season_index + 1 >= self.state.season_count() {
            self.state.phase = GamePhase::GameOver;
            let scores = self.final_scores();
            self.raise(GameEvent::GameEnded { scores });
            return;
        }

        self.start_season(self.state.season_index + 1);
    }

    /// Decision: if the Mask (the catalog's final-season discovery) is still in the Site deck, it
    /// takes the place of the shallowest card in the row (the leftmost on a tie), which goes to the
    /// bottom of the deck.
    fn bring_final_season_discovery(&mut self) {
        let Some(id) = self.final_season_discovery_id.clone() else {
            return;
        };

        let s = &mut self.state;
        let Some(index) = s.site_deck.iter().position(|c| c.id == id) else {
            return;
        };

        let mask = s.site_deck.remove(index);
        let mut slot: Option<usize> = None;
        for i in 0..game_rules::SITE_ROW_SIZE {
            let Some(card) = &s.site_row[i] else {
                slot = Some(i);
                break;
            };

            let shallower = match slot {
                None => true,
                Some(best) => card.tier < s.site_row[best].as_ref().map_or(i32::MAX, |c| c.tier),
            };
            if shallower {
                slot = Some(i);
            }
        }

        let slot = slot.unwrap_or(0);
        if let Some(old) = s.site_row[slot].take() {
            s.site_deck.push(old);
        }

        s.site_row[slot] = Some(mask.clone());
        self.raise(GameEvent::SiteRefilled {
            team_name: None,
            slot,
            card: Some(mask),
        });
    }

    /// Decision: the Favor deck is reshuffled from the drawn Favors when it runs out; an empty
    /// Favor deck draws nothing.
    pub(crate) fn draw_favor(&mut self, team: usize) {
        let s = &mut self.state;
        s.favor_drawn_this_turn = true;
        if s.favor_deck.is_empty() && !s.favor_discard.is_empty() {
            s.favor_deck.append(&mut s.favor_discard);
            random::shuffle_with(
                self.random.as_mut(),
                &mut self.state.favor_deck,
                ShuffledDeck::FavorReshuffle,
            );
        }

        let s = &mut self.state;
        if s.favor_deck.is_empty() {
            return;
        }

        let card = s.favor_deck.remove(0);
        s.favor_discard.push(card.clone());
        let team_name = s.teams[team].name.clone();
        let year = self.season_year();
        self.raise(GameEvent::FavorDrawn {
            team_name: team_name.clone(),
            card: card.clone(),
        });
        self.write(
            JournalWriter::for_favor(&card, &year, Some(&team_name)),
            Some(format!("favor:{}", card.id)),
        );
        self.apply_favor(team, card.effect);
    }

    /// Decisions: RecruitDiscount makes the team's next recruit (this turn or later) one cheaper,
    /// since the dice that drew it are spent; OnePoint is added to the published points; a Favor
    /// FreeSurvey keeps until used.
    fn apply_favor(&mut self, team: usize, effect: FavorEffect) {
        match effect {
            FavorEffect::ExtraDieNextTurn => self.state.teams[team].extra_die_next_turn = true,
            FavorEffect::FreeTablet => {
                let year = self.season_year();
                self.give_tablet(team, &year);
            }
            FavorEffect::FreeWorker => {
                self.state.teams[team].workers += 1;
                let team_name = self.state.teams[team].name.clone();
                self.raise(GameEvent::WorkerGained {
                    team_name,
                    count: 1,
                });
            }
            FavorEffect::FreeSurvey => self.state.teams[team].favor_free_surveys += 1,
            FavorEffect::PlusTwoNextDig => self.state.teams[team].plus_two_turns_left = 2,
            FavorEffect::RecruitDiscount => self.state.teams[team].recruit_discount_pending = true,
            FavorEffect::OnePoint => self.state.teams[team].published_points += 1,
            FavorEffect::NoHandLimit => self.state.teams[team].no_hand_limit_this_turn = true,
        }
    }

    pub(crate) fn draw_site(&mut self) -> Option<DiscoveryCard> {
        if self.state.site_deck.is_empty() {
            None
        } else {
            Some(self.state.site_deck.remove(0))
        }
    }

    pub(crate) fn draw_specialist(&mut self) -> Option<SpecialistCard> {
        if self.state.expedition_deck.is_empty() {
            None
        } else {
            Some(self.state.expedition_deck.remove(0))
        }
    }

    /// Decisions: spent and discarded Tablets are reshuffled into a new Tablet deck when it runs
    /// out; a Tablet, Favor or Specialist is written to the Journal the first time it is read, so
    /// the printed journal has no repeats.
    pub(crate) fn give_tablet(&mut self, team: usize, season_year: &str) -> bool {
        let s = &mut self.state;
        if s.tablet_deck.is_empty() && !s.tablet_discard.is_empty() {
            s.tablet_deck.append(&mut s.tablet_discard);
            random::shuffle_with(
                self.random.as_mut(),
                &mut self.state.tablet_deck,
                ShuffledDeck::TabletReshuffle,
            );
        }

        let s = &mut self.state;
        if s.tablet_deck.is_empty() {
            return false;
        }

        let card = s.tablet_deck.remove(0);
        s.teams[team].tablets.push(card.clone());
        let team_name = s.teams[team].name.clone();
        self.raise(GameEvent::TabletDrawn {
            team_name: team_name.clone(),
            card: card.clone(),
        });
        self.write(
            JournalWriter::for_tablet(&card, season_year, Some(&team_name)),
            Some(format!("tablet:{}", card.id)),
        );
        true
    }

    /// The current season's year, such as "1930/31".
    pub(crate) fn season_year(&self) -> String {
        self.state
            .season()
            .map(|s| s.year.clone())
            .unwrap_or_default()
    }
}
