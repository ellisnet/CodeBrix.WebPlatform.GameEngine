use super::support::fixtures::{self, discovery};
use super::support::harness::{self, act, count};
use crate::engine::{GameAction, GameEvent, GamePhase};

#[test]
fn seven_cards_need_no_discard() {
    let mut engine = fixtures::engine();
    harness::roll(&mut engine, 1, 2);
    for i in 0..6 {
        harness::give_discovery(&mut engine, discovery(&format!("h{i}"), 1));
    }

    act(&mut engine, GameAction::EndTurn);

    assert_eq!(engine.state().phase(), GamePhase::AwaitRoll);
}

#[test]
fn over_the_limit_the_team_discards_down_to_seven_then_the_turn_passes() {
    let mut engine = fixtures::engine();
    let team = engine.state().current_team_index();
    harness::roll(&mut engine, 1, 2);
    for i in 0..8 {
        harness::give_discovery(&mut engine, discovery(&format!("h{i}"), 1));
    }

    act(&mut engine, GameAction::EndTurn);
    let phase_after_end = engine.state().phase();
    let first = act(&mut engine, GameAction::discard("h0"));
    let still_discarding = engine.state().phase();
    let tablet = engine.state().teams()[team].tablets()[0].id.clone();
    let second = act(&mut engine, GameAction::discard(&tablet));

    assert_eq!(phase_after_end, GamePhase::TurnEnd);
    assert_eq!(still_discarding, GamePhase::TurnEnd);
    let discarded: Vec<&str> = first
        .iter()
        .filter_map(|e| {
            if let GameEvent::HandLimitDiscard { card_id, .. } = e {
                Some(card_id.as_str())
            } else {
                None
            }
        })
        .collect();
    assert_eq!(discarded, ["h0"]);
    assert_eq!(
        count(&second, |e| matches!(e, GameEvent::TurnEnded { .. })),
        1
    );
    let t = &engine.state().teams()[team];
    assert_eq!(t.hand_count(), 7);
    assert!(t.tablets().is_empty());
    assert_eq!(engine.state().tablet_discard_count(), 1);
    assert_ne!(engine.state().current_team_index(), team);
}
