//! Applying an action (the desktop `GameEngine.Apply`).

use super::{
    game_rules, ApplyResult, DiceChoice, GameAction, GameEngine, GameEvent, GamePhase,
    IllegalAction, Report,
};
use crate::cards::{DiscoveryCard, SeasonEffect, SpecialistRole};
use crate::journal::JournalWriter;
use crate::random::DieRoll;
use crate::scoring::ReportScoring;

impl GameEngine {
    /// Applies one action of the current team and returns it with the events it raised, in
    /// order. An action that is not legal now is refused with the reason
    /// [`why_illegal`](Self::why_illegal) gives, and the game is unchanged.
    pub fn apply(&mut self, action: GameAction) -> Result<ApplyResult, IllegalAction> {
        if let Some(reason) = self.validate(&action) {
            return Err(IllegalAction { reason });
        }

        self.apply_events.clear();
        match &action {
            GameAction::Roll => self.apply_roll(),
            GameAction::Reroll { die_index } => self.apply_reroll(*die_index),
            GameAction::Dig {
                slot,
                dice,
                workers,
                tablet_id,
            } => self.apply_dig(*slot, *dice, *workers, tablet_id.as_deref()),
            GameAction::Recruit { slot, dice } => self.apply_recruit(*slot, *dice),
            GameAction::Study { dice } => self.apply_study(*dice),
            GameAction::Survey { slot, dice } => self.apply_survey(*slot, *dice),
            GameAction::Publish { card_ids } => self.apply_publish(card_ids),
            GameAction::Discard { card_id } => self.apply_discard(card_id),
            GameAction::EndTurn => self.apply_end_turn(),
        }

        self.state.action_count += 1;
        Ok(ApplyResult {
            action,
            events: std::mem::take(&mut self.apply_events),
        })
    }

    /// Decision: with an extra die the three dice stay visible and the best two are kept
    /// automatically (on equal values the earlier die); Die A is the kept die with the lower index.
    fn apply_roll(&mut self) {
        let team = self.state.current_team_index();
        self.state.dice.clear();
        self.state.chosen.clear();
        let count = if self.state.teams[team].extra_die_next_turn {
            3
        } else {
            2
        };
        self.state.teams[team].extra_die_next_turn = false;
        for die_index in 0..count {
            let value = self.random.roll_die(DieRoll {
                die_index,
                is_reroll: false,
            });
            self.state.dice.push(value);
        }

        let dice = &self.state.dice;
        let mut by_value: Vec<usize> = (0..count).collect();
        by_value.sort_by(|&a, &b| dice[b].cmp(&dice[a]).then(a.cmp(&b)));
        let mut kept: Vec<usize> = by_value.into_iter().take(2).collect();
        kept.sort_unstable();
        let s = &mut self.state;
        s.chosen = kept;
        s.die_a_used = false;
        s.die_b_used = false;
        s.favor_drawn_this_turn = false;
        s.phase = GamePhase::Spend;
        let team_name = s.teams[team].name.clone();
        let values = s.dice.clone();
        self.raise(GameEvent::DiceRolled { team_name, values });
    }

    /// Decision: a re-rolled die stays kept even when an unkept third die now shows more.
    fn apply_reroll(&mut self, die_index: usize) {
        let value = self.random.roll_die(DieRoll {
            die_index,
            is_reroll: true,
        });
        self.state.dice[die_index] = value;
        let team = self.state.current_team_mut();
        team.reroll_available = false;
        let team_name = team.name.clone();
        self.raise(GameEvent::DieRerolled {
            team_name,
            index: die_index,
            value,
        });
    }

    fn apply_dig(&mut self, slot: usize, dice: DiceChoice, workers: i32, tablet_id: Option<&str>) {
        let team = self.state.current_team_index();
        let eval = self.evaluate_dig(team, slot, dice, workers, tablet_id);
        self.spend_dice(dice);
        let team_name = self.state.teams[team].name.clone();
        if workers > 0 && self.effect() != SeasonEffect::WorkersCapped {
            self.state.teams[team].workers -= workers;
            self.raise(GameEvent::WorkersSpent {
                team_name: team_name.clone(),
                count: workers,
            });
        }

        if let Some(index) = eval.tablet_index {
            let tablet = self.state.teams[team].tablets.remove(index);
            self.state.tablet_discard.push(tablet.clone());
            self.raise(GameEvent::TabletSpent {
                team_name: team_name.clone(),
                card: tablet,
            });
        }

        if eval.plus_two_used {
            self.state.teams[team].plus_two_turns_left = 0;
        }

        if eval.foreman_used {
            self.state.teams[team].foreman_used_this_turn = true;
        }

        let card = self.state.site_row[slot]
            .take()
            .expect("a legal dig has a site");
        self.state.teams[team].hand.push(card.clone());
        let year = self.season_year();
        self.raise(GameEvent::SiteExcavated {
            team_name: team_name.clone(),
            slot,
            card: card.clone(),
            preview: eval.preview,
        });
        self.write(
            JournalWriter::for_discovery(&card, &year, Some(&team_name)),
            None,
        );
        let next = self.draw_site();
        self.state.site_row[slot] = next.clone();
        self.raise(GameEvent::SiteRefilled {
            team_name: Some(team_name),
            slot,
            card: next,
        });
        self.after_dice_spent(team);
    }

    fn apply_recruit(&mut self, slot: usize, dice: DiceChoice) {
        let team = self.state.current_team_index();
        self.spend_dice(dice);
        let card = self.state.expedition_row[slot]
            .take()
            .expect("a legal recruit has a Specialist");
        self.state.teams[team].specialists.push(card.clone());
        self.state.teams[team].recruit_discount_pending = false;
        let team_name = self.state.teams[team].name.clone();
        let year = self.season_year();
        self.raise(GameEvent::SpecialistRecruited {
            team_name: team_name.clone(),
            slot,
            card: card.clone(),
        });
        self.write(
            JournalWriter::for_specialist(&card, &year, Some(&team_name)),
            Some(format!("specialist:{}", card.role.name())),
        );
        let next = self.draw_specialist();
        self.state.expedition_row[slot] = next.clone();
        self.raise(GameEvent::ExpeditionRefilled {
            team_name,
            slot,
            card: next,
        });
        self.after_dice_spent(team);
    }

    fn apply_study(&mut self, dice: DiceChoice) {
        let team = self.state.current_team_index();
        let draws = self.study_draws_for(team, self.dice_value(dice));
        self.spend_dice(dice);
        let year = self.season_year();
        for _ in 0..draws {
            self.give_tablet(team, &year);
        }

        self.after_dice_spent(team);
    }

    /// Decision: a free survey uses the grant that expires soonest: the Surveyor's
    /// once-per-turn use, then the season's, then a Favor's (Favor surveys keep until used).
    fn apply_survey(&mut self, slot: usize, dice: Option<DiceChoice>) {
        let team_index = self.state.current_team_index();
        match dice {
            None => {
                let team = &mut self.state.teams[team_index];
                if team.has_role(SpecialistRole::Surveyor) && !team.surveyor_used_this_turn {
                    team.surveyor_used_this_turn = true;
                } else if team.season_free_survey {
                    team.season_free_survey = false;
                } else {
                    team.favor_free_surveys -= 1;
                }
            }
            Some(dice) => self.spend_dice(dice),
        }

        let s = &mut self.state;
        let removed = s.site_row[slot].take().expect("a legal survey has a site");
        s.site_deck.push(removed.clone());
        let added = s.site_deck.remove(0);
        s.site_row[slot] = Some(added.clone());
        let team_name = s.teams[team_index].name.clone();
        self.raise(GameEvent::Surveyed {
            team_name,
            slot,
            removed,
            added,
        });
        if dice.is_some() {
            self.after_dice_spent(team_index);
        }
    }

    fn apply_publish(&mut self, card_ids: &[String]) {
        let team = self.state.current_team_index();
        let hand = &self.state.teams[team].hand;
        let cards: Vec<DiscoveryCard> = card_ids
            .iter()
            .map(|id| {
                hand.iter()
                    .find(|c| &c.id == id)
                    .expect("a legal report names cards in the hand")
                    .clone()
            })
            .collect();
        self.publish_cards(team, cards);
    }

    /// Decision: discarded Discoveries leave the game; discarded Tablets go to the Tablet discard
    /// pile.
    fn apply_discard(&mut self, card_id: &str) {
        let team = self.state.current_team_index();
        let s = &mut self.state;
        if let Some(index) = s.teams[team].hand.iter().position(|c| c.id == card_id) {
            let card = s.teams[team].hand.remove(index);
            s.discarded_discoveries.push(card);
        } else {
            let index = s.teams[team]
                .tablets
                .iter()
                .position(|t| t.id == card_id)
                .expect("a legal discard names a card in the hand");
            let tablet = s.teams[team].tablets.remove(index);
            s.tablet_discard.push(tablet);
        }

        let team_name = s.teams[team].name.clone();
        let within = s.teams[team].hand_count() <= game_rules::HAND_LIMIT;
        self.raise(GameEvent::HandLimitDiscard {
            team_name,
            card_id: card_id.to_owned(),
        });
        if within {
            self.finish_turn();
        }
    }

    /// Decision: doubles left unspent still draw their Favor when the turn ends (before the hand
    /// limit is checked, so a NoHandLimit Favor counts at once).
    fn apply_end_turn(&mut self) {
        let team = self.state.current_team_index();
        if self.state.is_doubles() && !self.state.favor_drawn_this_turn {
            self.draw_favor(team);
        }

        let t = &self.state.teams[team];
        if t.hand_count() > game_rules::HAND_LIMIT && !t.no_hand_limit_this_turn {
            self.state.phase = GamePhase::TurnEnd;
            return;
        }

        self.finish_turn();
    }

    fn spend_dice(&mut self, choice: DiceChoice) {
        if choice != DiceChoice::DieB {
            self.state.die_a_used = true;
        }

        if choice != DiceChoice::DieA {
            self.state.die_b_used = true;
        }
    }

    fn after_dice_spent(&mut self, team: usize) {
        let s = &self.state;
        if s.die_a_used && s.die_b_used && s.is_doubles() && !s.favor_drawn_this_turn {
            self.draw_favor(team);
        }
    }

    fn publish_cards(&mut self, team: usize, cards: Vec<DiscoveryCard>) {
        let has_photographer = self.state.teams[team].has_role(SpecialistRole::Photographer);
        let (kind, points) = ReportScoring::score(
            &cards,
            has_photographer,
            self.effect() == SeasonEffect::PublishBonus,
        );
        let year = self.season_year();
        let t = &mut self.state.teams[team];
        for card in &cards {
            if let Some(index) = t.hand.iter().position(|c| c == card) {
                t.hand.remove(index);
            }
        }

        let report = Report {
            number: t.reports.len() + 1,
            cards,
            kind,
            points,
            season_year: year,
        };
        t.reports.push(report.clone());
        t.published_points += points;
        let team_name = t.name.clone();
        self.raise(GameEvent::ReportPublished {
            team_name: team_name.clone(),
            report: report.clone(),
        });
        self.write(JournalWriter::for_report(&report, Some(&team_name)), None);
    }
}
