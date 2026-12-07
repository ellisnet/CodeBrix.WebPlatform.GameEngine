use super::TemperamentWeights;
use crate::cards::{DiscoveryCard, SeasonEffect};
use crate::engine::{
    game_rules, DiceChoice, GameAction, GameEngine, GamePhase, GameState, ReportKind, TeamState,
    Temperament,
};
use crate::random::RulesRandom;

const SINGLE_DIE_COST: f64 = 0.15;
const BOTH_DICE_COST: f64 = 0.8;

/// The computer teams' decision procedure: one procedure, three weightings (one per
/// [`Temperament`](crate::engine::Temperament)). Each call returns one action taken from
/// [`GameEngine::legal_actions`], so it is always legal.
///
/// The jitter comes from the random source the caller passes, NOT from the engine's own: the
/// caller seeds a separate generator with the game's seed, so a seeded game also plays its
/// computer turns the same way ([`crate::random::SubtractiveRandom`] is that generator).
#[derive(Debug, Clone, Copy)]
pub struct ComputerBrain;

impl ComputerBrain {
    /// The largest random jitter added to a candidate's score so games differ.
    pub const JITTER: f64 = 0.25;

    /// Chooses the current team's next action with the given temperament, or `None` when the game
    /// is over and nothing is legal.
    ///
    /// Rolls when the dice wait; at the hand limit discards the card it values least (keep value
    /// plus up to 0.1 of jitter); in the Spend phase scores every legal action except ending the
    /// turn (points now plus the temperament's weights, minus what it spends, plus up to
    /// [`JITTER`](Self::JITTER)), takes the best, and ends the turn when no candidate scores above
    /// zero.
    pub fn choose(
        engine: &GameEngine,
        temperament: Temperament,
        random: &mut dyn RulesRandom,
    ) -> Option<GameAction> {
        let legal = engine.legal_actions();
        if legal.is_empty() {
            return None;
        }

        let state = engine.state();
        let weights = TemperamentWeights::for_temperament(temperament);
        match state.phase() {
            GamePhase::SeasonStart | GamePhase::AwaitRoll => {
                return Some(
                    legal
                        .iter()
                        .find(|a| **a == GameAction::Roll)
                        .unwrap_or(&legal[0])
                        .clone(),
                );
            }
            GamePhase::TurnEnd => {
                let team = state.current_team();
                let mut best: Option<(f64, &GameAction)> = None;
                for action in &legal {
                    let GameAction::Discard { card_id } = action else {
                        continue;
                    };

                    let score = keep_value(team, weights, card_id) + (random.next_f64() * 0.1);
                    if best.is_none_or(|(b, _)| score < b) {
                        best = Some((score, action));
                    }
                }

                return best
                    .map(|(_, a)| a.clone())
                    .or_else(|| Some(legal[0].clone()));
            }
            _ => {}
        }

        let mut best: Option<&GameAction> = None;
        let mut best_score = 0.0;
        for action in &legal {
            if *action == GameAction::EndTurn {
                continue;
            }

            let score = score_with(engine, weights, action) + (random.next_f64() * Self::JITTER);
            if score > best_score {
                best = Some(action);
                best_score = score;
            }
        }

        Some(
            best.or_else(|| legal.iter().find(|a| **a == GameAction::EndTurn))
                .unwrap_or(&legal[0])
                .clone(),
        )
    }

    /// Chooses the current team's next action with the team's own temperament, or `None` when the
    /// game is over.
    pub fn choose_for_current_team(
        engine: &GameEngine,
        random: &mut dyn RulesRandom,
    ) -> Option<GameAction> {
        Self::choose(engine, engine.state().current_team().temperament(), random)
    }

    /// The score of one Spend-phase action without jitter (0 is the score of ending the turn).
    pub fn score(engine: &GameEngine, temperament: Temperament, action: &GameAction) -> f64 {
        score_with(
            engine,
            TemperamentWeights::for_temperament(temperament),
            action,
        )
    }
}

fn score_with(engine: &GameEngine, w: &TemperamentWeights, action: &GameAction) -> f64 {
    let state = engine.state();
    match action {
        GameAction::Reroll { die_index } => {
            let value = state.dice()[*die_index];
            if value <= 2 {
                (3.5 - f64::from(value)) * 0.5
            } else {
                -1.0
            }
        }
        GameAction::Dig {
            slot,
            dice,
            workers,
            tablet_id,
        } => score_dig(engine, w, *slot, *dice, *workers, tablet_id.as_deref()),
        GameAction::Recruit { slot, dice } => score_recruit(engine, w, *slot, *dice),
        GameAction::Study { dice } => score_study(engine, w, *dice),
        GameAction::Survey { slot, dice } => score_survey(engine, w, *slot, *dice),
        GameAction::Publish { card_ids } => score_publish(engine, w, card_ids),
        _ => -1.0,
    }
}

fn score_dig(
    engine: &GameEngine,
    w: &TemperamentWeights,
    slot: usize,
    dice: DiceChoice,
    workers: i32,
    tablet_id: Option<&str>,
) -> f64 {
    let state = engine.state();
    let team = state.current_team();
    let card = state.site_row()[slot]
        .as_ref()
        .expect("a legal dig has a site");
    let preview = engine.preview_dig(slot, dice, workers, tablet_id);
    let deep = card.tier >= 7;
    let mut worker_cost = if state.season().map(|s| s.effect) == Some(SeasonEffect::WorkersCapped) {
        0.05
    } else if deep {
        w.worker_deep
    } else {
        w.worker_shallow
    };

    // Workers score nothing at the end, so they grow cheaper as the game runs on and as they pile up.
    worker_cost *= f64::max(0.1, 1.0 - progress(state)) * 4.0 / (4.0 + f64::from(team.workers()));
    let cost = (f64::from(workers) * worker_cost)
        + (if tablet_id.is_some() {
            w.tablet_cost
        } else {
            0.0
        })
        + dice_cost(dice)
        + (0.12 * f64::from((preview.total - preview.needed).max(0)));
    let pressure = if team.hand_count() >= game_rules::HAND_LIMIT {
        0.4
    } else {
        0.0
    };
    desirability(team, w, card) - cost - pressure
}

fn score_recruit(
    engine: &GameEngine,
    w: &TemperamentWeights,
    slot: usize,
    dice: DiceChoice,
) -> f64 {
    let state = engine.state();
    let card = state.expedition_row()[slot]
        .as_ref()
        .expect("a legal recruit has a Specialist");
    let value = w.role(card.role) * (1.0 - (0.8 * progress(state)));
    let waste = die_value(state, dice) - engine.recruit_cost(slot);
    value - dice_cost(dice) - (0.08 * f64::from(waste))
}

fn score_study(engine: &GameEngine, w: &TemperamentWeights, dice: DiceChoice) -> f64 {
    let state = engine.state();
    let team = state.current_team();
    let value = die_value(state, dice);
    let draws = engine
        .study_draws(value)
        .min(state.tablet_deck_count() + state.tablet_discard_count());
    let pressure = if team.hand_count() + draws > game_rules::HAND_LIMIT {
        0.6
    } else {
        0.0
    };
    // A drawn Tablet is valued below its two end-game points: it may be discarded to the hand
    // limit or spent, and its set may never complete. The temperament's taste for study is added
    // on top.
    (draws as f64 * (1.1 + w.study)) - dice_cost(dice) - (0.1 * f64::from(value)) - pressure
}

fn score_survey(
    engine: &GameEngine,
    w: &TemperamentWeights,
    slot: usize,
    dice: Option<DiceChoice>,
) -> f64 {
    let state = engine.state();
    let team = state.current_team();
    let card = state.site_row()[slot]
        .as_ref()
        .expect("a legal survey has a site");
    let reach = 12 + team.workers() + (2 * team.tablets().len() as i32) + 2;
    let unreachable =
        card.dig_number() + game_rules::difficulty_shift(state.setup().difficulty) > reach;
    let desirability = desirability(team, w, card);
    match dice {
        None => (if unreachable { 0.5 } else { 0.25 }) - (0.1 * desirability),
        Some(dice) => {
            0.15 + (if unreachable { 0.3 } else { 0.0 })
                - dice_cost(dice)
                - (0.05 * f64::from(die_value(state, dice)))
                - (0.1 * desirability)
        }
    }
}

fn score_publish(engine: &GameEngine, w: &TemperamentWeights, card_ids: &[String]) -> f64 {
    let state = engine.state();
    let team = state.current_team();
    let preview = engine.preview_report(card_ids);
    let printed: i32 = card_ids
        .iter()
        .map(|id| {
            team.hand()
                .iter()
                .find(|c| &c.id == id)
                .map_or(0, DiscoveryCard::points)
        })
        .sum();
    let gain = f64::from(preview.points) - (f64::from(printed) / 2.0);
    let last_chance = state.season_index() + 1 == state.season_count()
        && state.turn_in_season() == state.setup().turns_per_season - 1;
    let wait = if last_chance {
        0.0
    } else if preview.kind == ReportKind::Plain {
        2.0
    } else {
        0.6
    };
    let kind = match preview.kind {
        ReportKind::Stratigraphy => w.publish_stratigraphy,
        ReportKind::Sequence => w.publish_sequence,
        ReportKind::Plain => 0.0,
    };
    let pressure = team.hand_count().saturating_sub(game_rules::HAND_LIMIT) as f64 * 0.8;
    (gain * 0.5) + kind + pressure - wait + (0.05 * card_ids.len() as f64)
}

fn desirability(team: &TeamState, w: &TemperamentWeights, card: &DiscoveryCard) -> f64 {
    let mut value = f64::from(card.points());
    if card.is_starred {
        value += w.star;
    }

    if card.tier >= 7 {
        value += w.deep_tier;
    }

    if card.tier <= 4 {
        value += w.shallow_tier;
    }

    if team.hand().iter().any(|c| c.period == card.period) {
        value += w.same_period;
    }

    if team
        .hand()
        .iter()
        .any(|c| (c.period.index() as i64 - card.period.index() as i64).abs() == 1)
    {
        value += w.adjacent_period;
    }

    value
}

fn keep_value(team: &TeamState, w: &TemperamentWeights, card_id: &str) -> f64 {
    if let Some(tablet) = team.tablets().iter().find(|t| t.id == card_id) {
        let only_of_kind = team
            .tablets()
            .iter()
            .filter(|t| t.kind == tablet.kind)
            .count()
            == 1;
        return 1.0 + (if only_of_kind { 0.8 } else { 0.0 }) + (w.tablet_cost * 0.2);
    }

    let card = team
        .hand()
        .iter()
        .find(|c| c.id == card_id)
        .expect("a discard names a card in the hand");
    let same_period = team
        .hand()
        .iter()
        .filter(|c| c.period == card.period)
        .count()
        > 1;
    (f64::from(card.points()) * 0.75)
        + (if card.is_starred { w.star } else { 0.0 })
        + (if same_period { w.same_period } else { 0.0 })
}

fn progress(state: &GameState) -> f64 {
    if state.season_count() == 0 {
        1.0
    } else {
        (state.season_index() as f64
            + (f64::from(state.turn_in_season()) / f64::from(state.setup().turns_per_season)))
            / state.season_count() as f64
    }
}

fn dice_cost(choice: DiceChoice) -> f64 {
    if choice == DiceChoice::Both {
        BOTH_DICE_COST
    } else {
        SINGLE_DIE_COST
    }
}

fn die_value(state: &GameState, choice: DiceChoice) -> i32 {
    match choice {
        DiceChoice::DieA => state.die_a(),
        DiceChoice::DieB => state.die_b(),
        DiceChoice::Both => state.die_a() + state.die_b(),
    }
}
