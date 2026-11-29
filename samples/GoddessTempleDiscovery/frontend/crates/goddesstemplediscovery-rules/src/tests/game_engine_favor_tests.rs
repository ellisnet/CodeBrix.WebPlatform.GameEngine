use super::support::fixtures::{self, discovery, EngineOptions};
use super::support::harness::{self, act, count};
use crate::cards::FavorEffect;
use crate::engine::{DiceChoice, GameAction, GameEngine, GameEvent, GamePhase};
use crate::journal::JournalEntryKind;

fn with_favor(effect: FavorEffect) -> GameEngine {
    fixtures::engine_with(EngineOptions {
        catalog: Some(fixtures::catalog_with(
            &fixtures::effects(&[]),
            vec![fixtures::favor(effect)],
        )),
        ..EngineOptions::default()
    })
}

fn favors_drawn(events: &[GameEvent]) -> Vec<FavorEffect> {
    events
        .iter()
        .filter_map(|e| {
            if let GameEvent::FavorDrawn { card, .. } = e {
                Some(card.effect)
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn doubles_draw_a_favor_once_both_dice_are_spent() {
    let mut engine = with_favor(FavorEffect::OnePoint);
    harness::roll(&mut engine, 2, 2);

    let first = act(&mut engine, GameAction::study(DiceChoice::DieA));
    let second = act(&mut engine, GameAction::study(DiceChoice::DieB));

    assert!(favors_drawn(&first).is_empty());
    assert_eq!(favors_drawn(&second), [FavorEffect::OnePoint]);
    assert!(engine.state().favor_drawn_this_turn());
    assert_eq!(
        engine.state().journal().last().unwrap().kind,
        JournalEntryKind::Favor
    );
    assert!(favors_drawn(&act(&mut engine, GameAction::EndTurn)).is_empty());
}

#[test]
fn unspent_doubles_draw_their_favor_at_the_end_of_the_turn() {
    let mut engine = with_favor(FavorEffect::OnePoint);
    harness::roll(&mut engine, 5, 5);

    let events = act(&mut engine, GameAction::EndTurn);

    assert_eq!(favors_drawn(&events).len(), 1);
}

#[test]
fn a_die_spent_as_a_sum_counts_as_both() {
    let mut engine = with_favor(FavorEffect::OnePoint);
    harness::roll(&mut engine, 3, 3);

    let events = act(&mut engine, GameAction::study(DiceChoice::Both));

    assert_eq!(favors_drawn(&events).len(), 1);
}

#[test]
fn non_doubles_draw_no_favor() {
    let mut engine = with_favor(FavorEffect::OnePoint);
    harness::roll(&mut engine, 3, 4);

    act(&mut engine, GameAction::study(DiceChoice::Both));
    let events = act(&mut engine, GameAction::EndTurn);

    assert!(favors_drawn(engine.state().events()).is_empty());
    assert_eq!(
        count(&events, |e| matches!(e, GameEvent::TurnEnded { .. })),
        1
    );
}

#[test]
fn one_point_scores_at_once() {
    let mut engine = with_favor(FavorEffect::OnePoint);
    let team = engine.state().current_team_index();
    harness::roll(&mut engine, 1, 1);

    act(&mut engine, GameAction::EndTurn);

    assert_eq!(engine.state().teams()[team].published_points(), 1);
}

#[test]
fn free_tablet_draws_a_tablet_at_once() {
    let mut engine = with_favor(FavorEffect::FreeTablet);
    harness::roll(&mut engine, 1, 1);

    act(&mut engine, GameAction::study(DiceChoice::Both));

    assert_eq!(engine.state().current_team().tablets().len(), 1 + 1 + 1);
}

#[test]
fn free_worker_gains_a_worker_at_once() {
    let mut engine = with_favor(FavorEffect::FreeWorker);
    harness::roll(&mut engine, 1, 1);

    let events = act(&mut engine, GameAction::study(DiceChoice::Both));

    assert_eq!(engine.state().current_team().workers(), 3);
    let gained: Vec<i32> = events
        .iter()
        .filter_map(|e| {
            if let GameEvent::WorkerGained { count, .. } = e {
                Some(*count)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(gained, [1]);
}

#[test]
fn free_survey_can_be_used_the_same_turn() {
    let mut engine = with_favor(FavorEffect::FreeSurvey);
    harness::roll(&mut engine, 1, 1);

    act(&mut engine, GameAction::study(DiceChoice::Both));

    assert!(engine.state().current_team().free_survey_pending());
    assert!(engine.is_legal(&GameAction::survey(0, None)));
}

#[test]
fn plus_two_lasts_this_turn_and_next_then_lapses() {
    let mut engine = with_favor(FavorEffect::PlusTwoNextDig);
    let team = engine.state().current_team_index();
    harness::roll(&mut engine, 1, 1);
    act(&mut engine, GameAction::study(DiceChoice::Both));
    engine.state.favor_deck.clear();
    engine.state.favor_discard.clear();

    let pending = |engine: &GameEngine| engine.state().teams()[team].plus_two_pending();
    let this_turn = pending(&engine);
    harness::pass_turn(&mut engine);
    let other_teams_turn = pending(&engine);
    harness::pass_turn(&mut engine);
    let next_turn = pending(&engine);
    harness::pass_turn(&mut engine);

    assert!(this_turn);
    assert!(other_teams_turn);
    assert!(next_turn);
    assert!(!pending(&engine));
}

#[test]
fn recruit_discount_sets_the_pending_flag() {
    let mut engine = with_favor(FavorEffect::RecruitDiscount);
    harness::roll(&mut engine, 1, 1);

    act(&mut engine, GameAction::study(DiceChoice::Both));

    assert!(engine.state().current_team().recruit_discount_pending());
}

#[test]
fn extra_die_rolls_three_next_turn_and_keeps_the_best_two() {
    let mut engine = with_favor(FavorEffect::ExtraDieNextTurn);
    let team = engine.state().current_team_index();
    harness::roll(&mut engine, 1, 1);
    act(&mut engine, GameAction::EndTurn);
    harness::pass_turn(&mut engine);

    act(&mut engine, GameAction::Roll);

    let s = engine.state();
    assert_eq!(s.current_team_index(), team);
    assert!(!s.teams()[team].extra_die_next_turn());
    assert_eq!(s.dice().len(), 3);
    let unkept = (0..3).find(|i| !s.chosen_dice().contains(i)).unwrap();
    assert_eq!((0..3).filter(|i| !s.chosen_dice().contains(i)).count(), 1);
    assert!(s.dice()[unkept] <= s.die_a().min(s.die_b()));
}

#[test]
fn no_hand_limit_skips_the_discard_this_turn() {
    let mut engine = with_favor(FavorEffect::NoHandLimit);
    harness::roll(&mut engine, 4, 4);
    for i in 0..8 {
        harness::give_discovery(&mut engine, discovery(&format!("h{i}"), 1));
    }

    act(&mut engine, GameAction::EndTurn);

    assert_eq!(engine.state().phase(), GamePhase::AwaitRoll);
    assert_eq!(
        engine
            .state()
            .teams()
            .iter()
            .map(|t| t.hand().len())
            .sum::<usize>(),
        8
    );
}

#[test]
fn the_favor_deck_reshuffles_when_it_runs_out() {
    let mut engine = with_favor(FavorEffect::OnePoint);
    let team = engine.state().current_team_index();
    harness::roll(&mut engine, 1, 1);
    act(&mut engine, GameAction::EndTurn);
    harness::pass_turn(&mut engine);
    harness::roll(&mut engine, 2, 2);

    act(&mut engine, GameAction::EndTurn);

    assert_eq!(engine.state().teams()[team].published_points(), 2);
    assert_eq!(
        engine
            .state()
            .journal()
            .iter()
            .filter(|j| j.kind == JournalEntryKind::Favor)
            .count(),
        1
    );
}
