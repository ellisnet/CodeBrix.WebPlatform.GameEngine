//! Puts an engine into the exact position a test needs (through the crate's internals).

use super::fixtures;
use crate::brains::ComputerBrain;
use crate::cards::{DiscoveryCard, SpecialistRole};
use crate::engine::{GameAction, GameEngine, GameEvent, GamePhase};
use crate::random::RulesRandom;

/// Rolls, then sets the two kept dice to the given values.
pub(crate) fn roll(engine: &mut GameEngine, a: i32, b: i32) {
    engine.apply(GameAction::Roll).expect("the roll is legal");
    let s = &mut engine.state;
    let (ia, ib) = (s.chosen[0], s.chosen[1]);
    s.dice[ia] = a;
    s.dice[ib] = b;
}

pub(crate) fn put_site(engine: &mut GameEngine, slot: usize, card: DiscoveryCard) {
    engine.state.site_row[slot] = Some(card);
}

pub(crate) fn give(engine: &mut GameEngine, role: SpecialistRole) {
    engine
        .state
        .current_team_mut()
        .specialists
        .push(fixtures::specialist(role, 3));
}

pub(crate) fn give_discovery(engine: &mut GameEngine, card: DiscoveryCard) {
    engine.state.current_team_mut().hand.push(card);
}

/// Applies an action that must be legal.
pub(crate) fn act(engine: &mut GameEngine, action: GameAction) -> Vec<GameEvent> {
    match engine.apply(action.clone()) {
        Ok(result) => result.events,
        Err(e) => panic!("{action:?} should be legal: {e}"),
    }
}

/// Rolls (if needed) and ends the turn, discarding the first cards at the hand limit.
pub(crate) fn pass_turn(engine: &mut GameEngine) {
    let phase = engine.state().phase();
    if phase == GamePhase::SeasonStart || phase == GamePhase::AwaitRoll {
        act(engine, GameAction::Roll);
    }

    act(engine, GameAction::EndTurn);
    while engine.state().phase() == GamePhase::TurnEnd {
        let first = engine.legal_actions()[0].clone();
        act(engine, first);
    }
}

/// Passes turns until the season index changes or the game ends.
pub(crate) fn pass_season(engine: &mut GameEngine) {
    let season = engine.state().season_index();
    while !engine.state().is_game_over() && engine.state().season_index() == season {
        pass_turn(engine);
    }
}

/// Plays the game out with the computer brain, checking every choice is legal; returns the
/// action count.
pub(crate) fn play_out(
    engine: &mut GameEngine,
    random: &mut dyn RulesRandom,
    max_actions: usize,
) -> usize {
    let mut count = 0;
    while !engine.state().is_game_over() && count < max_actions {
        let action = ComputerBrain::choose_for_current_team(engine, random)
            .expect("an action while the game runs");
        assert_eq!(engine.why_illegal(&action), None);
        act(engine, action);
        engine.clear_events();
        count += 1;
    }

    count
}

/// The events of a kind in a list.
pub(crate) fn count<F: Fn(&GameEvent) -> bool>(events: &[GameEvent], f: F) -> usize {
    events.iter().filter(|e| f(e)).count()
}
