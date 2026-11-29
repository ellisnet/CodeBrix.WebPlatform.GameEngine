//! What is legal now, and the previews (the desktop `GameEngine.Legal`).

use std::collections::HashSet;

use super::{
    game_rules, DiceChoice, DigPreview, GameAction, GameEngine, GamePhase, ReportKind,
    ReportPreview, TeamState,
};
use crate::cards::{
    depth_tiers, DiscoveryCard, DiscoveryKind, SeasonEffect, SpecialistCard, SpecialistRole,
    TabletCard,
};
use crate::scoring::ReportScoring;

const ALL_CHOICES: [DiceChoice; 3] = [DiceChoice::DieA, DiceChoice::DieB, DiceChoice::Both];

/// What a dig comes to, with what it would use up.
pub(crate) struct DigEvaluation {
    pub(crate) preview: DigPreview,
    pub(crate) reason: Option<&'static str>,
    pub(crate) tablet_index: Option<usize>,
    pub(crate) foreman_used: bool,
    pub(crate) plus_two_used: bool,
}

impl GameEngine {
    /// Every action the current team may take now, in a stable order.
    ///
    /// The roll in [`GamePhase::SeasonStart`] and [`GamePhase::AwaitRoll`]; one discard per card
    /// (the Discoveries, then the Tablets) in [`GamePhase::TurnEnd`]; in [`GamePhase::Spend`]:
    /// re-rolls, every successful dig (each die choice, each Tablet or none, each Worker count),
    /// recruits, studies, surveys, every publishable subset of the hand (smallest first), and
    /// ending the turn, last. Nothing once the game is over.
    pub fn legal_actions(&self) -> Vec<GameAction> {
        let mut list = Vec::new();
        let s = &self.state;
        match s.phase {
            GamePhase::SeasonStart | GamePhase::AwaitRoll => list.push(GameAction::Roll),
            GamePhase::TurnEnd => {
                let team = s.current_team();
                list.extend(team.hand.iter().map(|c| GameAction::discard(&c.id)));
                list.extend(team.tablets.iter().map(|t| GameAction::discard(&t.id)));
            }
            GamePhase::Spend => self.add_spend_actions(&mut list, s.current_team_index()),
            GamePhase::GameOver => {}
        }

        list
    }

    /// True when `action` may be applied now.
    pub fn is_legal(&self, action: &GameAction) -> bool {
        self.validate(action).is_none()
    }

    /// Why `action` may not be applied now, in plain words, or `None` when it may.
    pub fn why_illegal(&self, action: &GameAction) -> Option<&'static str> {
        self.validate(action)
    }

    /// What a dig by the current team would come to; [`DigPreview::can_dig`] says whether it is
    /// legal.
    ///
    /// Decisions: the Foreman's +1 is added only when the dig would fall short without it, so it is
    /// never wasted, and it then counts as this turn's use. A pending Favor +2 is always used by
    /// the next dig. In the WorkersCapped season a team still needs the Workers it adds, but they
    /// are not spent.
    pub fn preview_dig(
        &self,
        slot: usize,
        dice: DiceChoice,
        workers: i32,
        tablet_id: Option<&str>,
    ) -> DigPreview {
        self.evaluate_dig(
            self.state.current_team_index(),
            slot,
            dice,
            workers,
            tablet_id,
        )
        .preview
    }

    /// What publishing these Discoveries from the current team's hand would score now;
    /// [`ReportPreview::can_publish`] says whether it is legal.
    pub fn preview_report<S: AsRef<str>>(&self, card_ids: &[S]) -> ReportPreview {
        let team = self.state.current_team();
        let mut cards: Vec<&DiscoveryCard> = Vec::with_capacity(card_ids.len());
        for id in card_ids {
            match team.hand.iter().find(|c| c.id == id.as_ref()) {
                Some(card) => cards.push(card),
                None => {
                    return ReportPreview {
                        kind: ReportKind::Plain,
                        points: 0,
                        can_publish: false,
                    }
                }
            }
        }

        let (kind, points) = ReportScoring::score(
            &cards,
            team.has_role(SpecialistRole::Photographer),
            self.effect() == SeasonEffect::PublishBonus,
        );
        ReportPreview {
            kind,
            points,
            can_publish: self.validate(&GameAction::publish(card_ids)).is_none(),
        }
    }

    /// The die value the current team needs to recruit the Specialist in an Expedition Row slot
    /// (after the season and any Favor discount, never below 1), or 0 for an empty slot.
    pub fn recruit_cost(&self, slot: usize) -> i32 {
        match self.state.expedition_row.get(slot) {
            Some(Some(card)) => self.recruit_cost_for(self.state.current_team(), card),
            _ => 0,
        }
    }

    /// How many Tablets a Study by the current team would draw with the given die value or sum
    /// (before the deck runs out): 1 or 2.
    pub fn study_draws(&self, value: i32) -> usize {
        self.study_draws_for(self.state.current_team_index(), value)
    }

    /// True when the current team has a free survey to use (the Surveyor's, the season's, or a
    /// Favor's).
    pub fn free_survey_available(&self) -> bool {
        !self.state.teams.is_empty() && has_free_survey(self.state.current_team())
    }

    fn add_spend_actions(&self, list: &mut Vec<GameAction>, team_index: usize) {
        let s = &self.state;
        let team = &s.teams[team_index];
        if team.reroll_available {
            if !s.die_a_used {
                list.push(GameAction::reroll(s.chosen[0]));
            }

            if !s.die_b_used {
                list.push(GameAction::reroll(s.chosen[1]));
            }
        }

        let choices: Vec<DiceChoice> = ALL_CHOICES
            .iter()
            .copied()
            .filter(|c| self.dice_available(*c))
            .collect();
        let max_workers = if self.effect() == SeasonEffect::WorkersCapped {
            team.workers.min(game_rules::CAPPED_WORKERS_PER_DIG)
        } else {
            team.workers
        };
        let mut tablets: Vec<Option<&str>> = vec![None];
        tablets.extend(team.tablets.iter().map(|t| Some(t.id.as_str())));
        for (slot, site) in s.site_row.iter().enumerate() {
            if site.is_none() {
                continue;
            }

            for &choice in &choices {
                for &tablet in &tablets {
                    for w in 0..=max_workers {
                        if self
                            .evaluate_dig(team_index, slot, choice, w, tablet)
                            .preview
                            .can_dig
                        {
                            list.push(GameAction::dig(slot, choice, w, tablet));
                        }
                    }
                }
            }
        }

        for slot in 0..game_rules::EXPEDITION_ROW_SIZE {
            for &choice in &choices {
                let recruit = GameAction::recruit(slot, choice);
                if self.validate(&recruit).is_none() {
                    list.push(recruit);
                }
            }
        }

        if self.tablets_left() > 0 {
            list.extend(choices.iter().map(|&c| GameAction::study(c)));
        }

        if !s.site_deck.is_empty() {
            let free = has_free_survey(team);
            for (slot, site) in s.site_row.iter().enumerate() {
                if site.is_none() {
                    continue;
                }

                if free {
                    list.push(GameAction::survey(slot, None));
                }

                list.extend(choices.iter().map(|&c| GameAction::survey(slot, Some(c))));
            }
        }

        let hand = &team.hand;
        if hand.len() >= game_rules::MIN_REPORT_CARDS && hand.len() < 31 {
            let mut subsets: Vec<u32> = (1u32..(1u32 << hand.len()))
                .filter(|m| m.count_ones() as usize >= game_rules::MIN_REPORT_CARDS)
                .collect();
            subsets.sort_by_key(|m| (m.count_ones(), *m));
            for mask in subsets {
                let ids: Vec<&str> = (0..hand.len())
                    .filter(|i| mask & (1 << i) != 0)
                    .map(|i| hand[i].id.as_str())
                    .collect();
                let distinct: HashSet<&str> = ids.iter().copied().collect();
                if distinct.len() == ids.len() {
                    list.push(GameAction::publish(&ids));
                }
            }
        }

        list.push(GameAction::EndTurn);
    }

    fn tablets_left(&self) -> usize {
        self.state.tablet_deck.len() + self.state.tablet_discard.len()
    }

    pub(crate) fn validate(&self, action: &GameAction) -> Option<&'static str> {
        let s = &self.state;
        if s.is_game_over() {
            return Some("The game is over.");
        }

        let team = s.current_team();
        match action {
            GameAction::Roll => {
                return if s.phase == GamePhase::SeasonStart || s.phase == GamePhase::AwaitRoll {
                    None
                } else {
                    Some("The dice are already rolled this turn.")
                };
            }
            GameAction::Discard { card_id } => {
                if s.phase != GamePhase::TurnEnd {
                    return Some(
                        "Cards are discarded only at the hand limit, at the end of a turn.",
                    );
                }

                return if team.hand.iter().any(|c| &c.id == card_id)
                    || team.tablets.iter().any(|t| &t.id == card_id)
                {
                    None
                } else {
                    Some("That card is not in the hand.")
                };
            }
            _ => {}
        }

        if s.phase != GamePhase::Spend {
            return Some(if s.phase == GamePhase::TurnEnd {
                "The team must discard down to the hand limit."
            } else {
                "Roll the dice first."
            });
        }

        match action {
            GameAction::EndTurn => None,
            GameAction::Reroll { die_index } => {
                if !team.reroll_available {
                    return Some("No re-roll is available.");
                }

                if *die_index == s.chosen[0] {
                    return if s.die_a_used {
                        Some("That die is already spent.")
                    } else {
                        None
                    };
                }

                if *die_index == s.chosen[1] {
                    return if s.die_b_used {
                        Some("That die is already spent.")
                    } else {
                        None
                    };
                }

                Some("Only a kept, unspent die may be re-rolled.")
            }
            GameAction::Dig {
                slot,
                dice,
                workers,
                tablet_id,
            } => {
                let eval = self.evaluate_dig(
                    s.current_team_index(),
                    *slot,
                    *dice,
                    *workers,
                    tablet_id.as_deref(),
                );
                if eval.preview.can_dig {
                    None
                } else {
                    eval.reason
                }
            }
            GameAction::Recruit { slot, dice } => {
                if !self.dice_available(*dice) {
                    return Some("That die is already spent.");
                }

                let Some(Some(card)) = s.expedition_row.get(*slot) else {
                    return Some("There is no Specialist in that slot.");
                };

                if team.specialists.len() >= game_rules::MAX_SPECIALISTS {
                    return Some("A team holds at most four Specialists.");
                }

                if team.has_role(card.role) {
                    return Some("The team already has that Specialist.");
                }

                if self.dice_value(*dice) >= self.recruit_cost_for(team, card) {
                    None
                } else {
                    Some("The die is lower than the Specialist's cost.")
                }
            }
            GameAction::Study { dice } => {
                if !self.dice_available(*dice) {
                    return Some("That die is already spent.");
                }

                if self.tablets_left() > 0 {
                    None
                } else {
                    Some("No Tablets are left to draw.")
                }
            }
            GameAction::Survey { slot, dice } => {
                if !matches!(s.site_row.get(*slot), Some(Some(_))) {
                    return Some("There is no site in that slot.");
                }

                if s.site_deck.is_empty() {
                    return Some(
                        "The Site deck is empty, so there is nothing to survey into the row.",
                    );
                }

                match dice {
                    None => {
                        if has_free_survey(team) {
                            None
                        } else {
                            Some("No free survey is available.")
                        }
                    }
                    Some(dice) => {
                        if self.dice_available(*dice) {
                            None
                        } else {
                            Some("That die is already spent.")
                        }
                    }
                }
            }
            GameAction::Publish { card_ids } => {
                if card_ids.len() < game_rules::MIN_REPORT_CARDS {
                    return Some("A report needs three or more Discoveries.");
                }

                let distinct: HashSet<&str> = card_ids.iter().map(String::as_str).collect();
                if distinct.len() != card_ids.len() {
                    return Some("A card is named twice.");
                }

                if card_ids
                    .iter()
                    .all(|id| team.hand.iter().any(|c| &c.id == id))
                {
                    None
                } else {
                    Some("A card is not an unpublished Discovery in the hand.")
                }
            }
            GameAction::Roll | GameAction::Discard { .. } => unreachable!("handled above"),
        }
    }

    fn dice_available(&self, choice: DiceChoice) -> bool {
        let s = &self.state;
        if s.phase != GamePhase::Spend || s.chosen.len() != 2 {
            return false;
        }

        match choice {
            DiceChoice::DieA => !s.die_a_used,
            DiceChoice::DieB => !s.die_b_used,
            DiceChoice::Both => !s.die_a_used && !s.die_b_used,
        }
    }

    pub(crate) fn dice_value(&self, choice: DiceChoice) -> i32 {
        match choice {
            DiceChoice::DieA => self.state.die_a(),
            DiceChoice::DieB => self.state.die_b(),
            DiceChoice::Both => self.state.die_a() + self.state.die_b(),
        }
    }

    /// Decision: the RecruitCheaper season and a RecruitDiscount Favor each take one off, never
    /// below 1.
    fn recruit_cost_for(&self, team: &TeamState, card: &SpecialistCard) -> i32 {
        let mut cost = card.cost;
        if self.effect() == SeasonEffect::RecruitCheaper {
            cost -= 1;
        }

        if team.recruit_discount_pending {
            cost -= 1;
        }

        cost.max(1)
    }

    /// Decision: Study draws two when the value spent is 6 or more (a single 6, or a sum of 6 or
    /// more), with the Epigrapher, or in the StudyDrawsTwo season; never more than two.
    pub(crate) fn study_draws_for(&self, team: usize, value: i32) -> usize {
        if value >= game_rules::STUDY_DRAWS_TWO_AT
            || self.state.teams[team].has_role(SpecialistRole::Epigrapher)
            || self.effect() == SeasonEffect::StudyDrawsTwo
        {
            game_rules::MAX_STUDY_DRAW
        } else {
            1
        }
    }

    pub(crate) fn evaluate_dig(
        &self,
        team_index: usize,
        slot: usize,
        dice: DiceChoice,
        workers: i32,
        tablet_id: Option<&str>,
    ) -> DigEvaluation {
        let s = &self.state;
        let team = &s.teams[team_index];
        let mut modifiers: Vec<String> = Vec::new();
        let mut reason: Option<&'static str> = None;
        let card = s.site_row.get(slot).and_then(Option::as_ref);
        if card.is_none() {
            reason = Some("There is no site in that slot.");
        }

        let mut total = 0;
        if !self.dice_available(dice) {
            reason = reason.or(Some(if s.phase == GamePhase::Spend {
                "That die is already spent."
            } else {
                "Roll the dice first."
            }));
        } else {
            total = self.dice_value(dice);
        }

        let capped = self.effect() == SeasonEffect::WorkersCapped;
        if workers < 0 {
            reason = reason.or(Some("Workers cannot be negative."));
        } else if workers > team.workers {
            reason = reason.or(Some("The team does not have that many Workers."));
        } else if capped && workers > game_rules::CAPPED_WORKERS_PER_DIG {
            reason = reason.or(Some(
                "At most two Workers may be used on one dig this season.",
            ));
        } else if workers > 0 {
            total += workers;
            modifiers.push(format!(
                "{workers} Worker{} +{workers}{}",
                if workers == 1 { "" } else { "s" },
                if capped { " (free this season)" } else { "" }
            ));
        }

        let mut tablet_index = None;
        if let Some(id) = tablet_id {
            tablet_index = team.tablets.iter().position(|t| t.id == id);
            if tablet_index.is_none() {
                reason = reason.or(Some("That Tablet is not in the hand."));
            } else {
                total += TabletCard::DIG_BONUS;
                modifiers.push("Tablet +2".to_owned());
            }
        }

        let Some(card) = card else {
            return DigEvaluation {
                preview: DigPreview {
                    needed: 0,
                    total,
                    can_dig: false,
                    modifiers,
                },
                reason,
                tablet_index: None,
                foreman_used: false,
                plus_two_used: false,
            };
        };

        let mut needed = card.dig_number();
        let shift = game_rules::difficulty_shift(s.setup.difficulty);
        if shift != 0 {
            needed += shift;
            modifiers.push(format!(
                "Dig Number {}{} ({})",
                if shift > 0 { "+" } else { "-" },
                shift.abs(),
                s.setup.difficulty.name()
            ));
        }

        let effect = self.effect();
        if (effect == SeasonEffect::KassiteCheaper && card.tier == 3)
            || (effect == SeasonEffect::DeepCheaper && card.tier == depth_tiers::DEEPEST)
        {
            needed -= 1;
            modifiers.push("Dig Number -1 (season)".to_owned());
        }

        if team.has_role(SpecialistRole::Architect) && card.kind == DiscoveryKind::Building {
            total += 1;
            modifiers.push("Architect +1".to_owned());
        }

        if team.has_role(SpecialistRole::Epigrapher) && card.kind == DiscoveryKind::Inscription {
            total += 1;
            modifiers.push("Epigrapher +1".to_owned());
        }

        if team.has_role(SpecialistRole::SmallFindsKeeper)
            && (card.kind == DiscoveryKind::Object || card.kind == DiscoveryKind::Deposit)
        {
            total += 1;
            modifiers.push("Small-Finds Keeper +1".to_owned());
        }

        let plus_two = team.plus_two_pending();
        if plus_two {
            total += game_rules::FAVOR_DIG_BONUS;
            modifiers.push("Favor +2".to_owned());
        }

        let mut foreman = false;
        if total < needed && team.has_role(SpecialistRole::Foreman) && !team.foreman_used_this_turn
        {
            total += 1;
            foreman = true;
            modifiers.push("Foreman +1".to_owned());
        }

        let can_dig = reason.is_none() && total >= needed;
        if reason.is_none() && !can_dig {
            reason = Some("The total does not reach the Dig Number.");
        }

        DigEvaluation {
            preview: DigPreview {
                needed,
                total,
                can_dig,
                modifiers,
            },
            reason,
            tablet_index,
            foreman_used: foreman,
            plus_two_used: plus_two,
        }
    }
}

fn has_free_survey(team: &TeamState) -> bool {
    (team.has_role(SpecialistRole::Surveyor) && !team.surveyor_used_this_turn)
        || team.season_free_survey
        || team.favor_free_surveys > 0
}
