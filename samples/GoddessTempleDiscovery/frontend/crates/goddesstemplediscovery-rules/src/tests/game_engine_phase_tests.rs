use super::support::fixtures::{self, discovery, EngineOptions};
use super::support::harness::{self, act};
use crate::engine::{DiceChoice, GameAction, GameEvent, GamePhase};

fn spend_actions() -> Vec<GameAction> {
    vec![
        GameAction::dig(0, DiceChoice::DieA, 0, None),
        GameAction::recruit(0, DiceChoice::Both),
        GameAction::study(DiceChoice::DieA),
        GameAction::survey(0, Some(DiceChoice::DieA)),
        GameAction::publish(&["a", "b", "c"]),
        GameAction::EndTurn,
        GameAction::reroll(0),
    ]
}

#[test]
fn season_start_allows_only_the_roll() {
    let engine = fixtures::engine();

    let legal = engine.legal_actions();

    assert_eq!(legal, [GameAction::Roll]);
    assert!(!spend_actions().iter().any(|a| engine.is_legal(a)));
    let tablet = engine.state().current_team().tablets()[0].id.clone();
    assert!(!engine.is_legal(&GameAction::discard(&tablet)));
}

#[test]
fn await_roll_allows_only_the_roll() {
    let mut engine = fixtures::engine();
    harness::pass_turn(&mut engine);

    let legal = engine.legal_actions();

    assert_eq!(engine.state().phase(), GamePhase::AwaitRoll);
    assert_eq!(legal, [GameAction::Roll]);
    assert!(!spend_actions().iter().any(|a| engine.is_legal(a)));
}

#[test]
fn rolling_moves_to_spend_with_two_dice() {
    let mut engine = fixtures::engine();

    let events = act(&mut engine, GameAction::Roll);

    let s = engine.state();
    assert_eq!(s.phase(), GamePhase::Spend);
    assert_eq!(s.dice().len(), 2);
    assert!(s.dice().iter().all(|d| (1..=6).contains(d)));
    assert_eq!(s.chosen_dice(), [0, 1]);
    let rolled: Vec<&Vec<i32>> = events
        .iter()
        .filter_map(|e| {
            if let GameEvent::DiceRolled { values, .. } = e {
                Some(values)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(rolled, [&s.dice().to_vec()]);
}

#[test]
fn spend_forbids_a_second_roll_and_discards() {
    let mut engine = fixtures::engine();
    harness::roll(&mut engine, 3, 4);

    let tablet = engine.state().current_team().tablets()[0].id.clone();
    assert!(!engine.is_legal(&GameAction::Roll));
    assert!(!engine.is_legal(&GameAction::discard(&tablet)));
    assert!(engine.is_legal(&GameAction::EndTurn));
    assert!(engine.is_legal(&GameAction::study(DiceChoice::Both)));
}

#[test]
fn every_listed_spend_action_is_legal() {
    let mut engine = fixtures::engine();
    harness::roll(&mut engine, 5, 6);
    engine.state.current_team_mut().workers = 3;
    harness::give_discovery(&mut engine, discovery("x1", 1));
    harness::give_discovery(&mut engine, discovery("x2", 1));
    harness::give_discovery(&mut engine, discovery("x3", 2));

    let legal = engine.legal_actions();

    assert!(legal.iter().all(|a| engine.is_legal(a)));
    assert!(legal.iter().any(|a| matches!(a, GameAction::Dig { .. })));
    assert!(legal
        .iter()
        .any(|a| matches!(a, GameAction::Recruit { .. })));
    assert_eq!(
        legal
            .iter()
            .filter(|a| matches!(a, GameAction::Study { .. }))
            .count(),
        3
    );
    assert_eq!(
        legal
            .iter()
            .filter(|a| matches!(a, GameAction::Publish { .. }))
            .count(),
        1
    );
    assert_eq!(legal.last(), Some(&GameAction::EndTurn));
}

#[test]
fn a_spent_die_cannot_be_spent_again_and_both_needs_both() {
    let mut engine = fixtures::engine();
    harness::roll(&mut engine, 2, 2);

    act(&mut engine, GameAction::study(DiceChoice::DieA));

    assert!(engine.state().die_a_used());
    assert!(!engine.is_legal(&GameAction::study(DiceChoice::DieA)));
    assert!(!engine.is_legal(&GameAction::study(DiceChoice::Both)));
    assert!(engine.is_legal(&GameAction::study(DiceChoice::DieB)));
}

#[test]
fn turn_end_allows_only_discards() {
    let mut engine = fixtures::engine();
    harness::roll(&mut engine, 1, 2);
    for i in 0..7 {
        harness::give_discovery(&mut engine, discovery(&format!("h{i}"), 1));
    }

    act(&mut engine, GameAction::EndTurn);

    assert_eq!(engine.state().phase(), GamePhase::TurnEnd);
    assert!(engine
        .legal_actions()
        .iter()
        .all(|a| matches!(a, GameAction::Discard { .. })));
    assert_eq!(engine.legal_actions().len(), 8);
    assert!(!engine.is_legal(&GameAction::EndTurn));
    assert!(!engine.is_legal(&GameAction::Roll));
    assert!(!engine.is_legal(&GameAction::publish(&["h0", "h1", "h2"])));
}

#[test]
fn game_over_allows_nothing() {
    let mut engine = fixtures::engine_with(EngineOptions {
        turns_per_season: 1,
        ..EngineOptions::default()
    });
    while !engine.state().is_game_over() {
        harness::pass_turn(&mut engine);
    }

    let result = engine.apply(GameAction::Roll);

    assert!(engine.legal_actions().is_empty());
    assert_eq!(result.err().map(|e| e.reason), Some("The game is over."));
}

#[test]
fn an_illegal_action_is_refused_and_changes_nothing() {
    let mut engine = fixtures::engine();
    harness::roll(&mut engine, 1, 1);
    let before = engine.state_hash();
    let events = engine.state().events().len();

    let result = engine.apply(GameAction::dig(0, DiceChoice::DieA, 0, None));
    // The desktop test also applies a null action; a Rust action cannot be missing, so an empty
    // report stands in for it.
    let nothing = engine.apply(GameAction::Publish {
        card_ids: Vec::new(),
    });

    assert!(result.is_err());
    assert!(nothing.is_err());
    assert_eq!(engine.state_hash(), before);
    assert_eq!(engine.state().events().len(), events);
}

#[test]
fn apply_returns_the_events_it_raised_and_clear_events_empties_the_list() {
    let mut engine = fixtures::engine();

    let result = engine.apply(GameAction::Roll).unwrap();

    assert_eq!(result.action, GameAction::Roll);
    assert_eq!(result.events.len(), 1);
    assert_eq!(engine.state().events().last(), Some(&result.events[0]));
    engine.clear_events();
    assert!(engine.state().events().is_empty());
}

#[test]
fn publish_action_equality_compares_the_ids() {
    assert_eq!(
        GameAction::publish(&["a", "b", "c"]),
        GameAction::publish(&["a", "b", "c"])
    );
    assert_ne!(
        GameAction::publish(&["a", "b", "c"]),
        GameAction::publish(&["a", "c", "b"])
    );
}
