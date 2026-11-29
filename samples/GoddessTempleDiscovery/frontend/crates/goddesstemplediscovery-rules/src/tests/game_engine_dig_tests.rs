use super::support::fixtures::{self, discovery, discovery_of_kind, EngineOptions};
use super::support::harness::{self, act};
use crate::cards::{DiscoveryCard, DiscoveryKind, SeasonEffect, SpecialistRole};
use crate::engine::{DiceChoice, Difficulty, GameAction, GameEngine, GameEvent};
use crate::journal::JournalEntryKind;

fn ready(a: i32, b: i32, site: DiscoveryCard) -> GameEngine {
    ready_with(a, b, site, Difficulty::Standard, SeasonEffect::None)
}

fn ready_with(
    a: i32,
    b: i32,
    site: DiscoveryCard,
    difficulty: Difficulty,
    effect: SeasonEffect,
) -> GameEngine {
    let mut engine = fixtures::engine_with(EngineOptions {
        effects: fixtures::effects(&[effect]),
        difficulty,
        ..EngineOptions::default()
    });
    harness::roll(&mut engine, a, b);
    harness::put_site(&mut engine, 0, site);
    engine
}

#[test]
fn a_single_die_digs_when_it_reaches_the_dig_number() {
    let engine = ready(3, 1, discovery("s", 1));

    let preview = engine.preview_dig(0, DiceChoice::DieA, 0, None);

    assert_eq!(preview.needed, 3);
    assert_eq!(preview.total, 3);
    assert!(preview.can_dig);
    assert!(preview.modifiers.is_empty());
}

#[test]
fn a_short_die_cannot_dig_and_the_apply_is_refused() {
    let mut engine = ready(2, 1, discovery("s", 1));

    let result = engine.apply(GameAction::dig(0, DiceChoice::DieA, 0, None));

    assert!(!engine.preview_dig(0, DiceChoice::DieA, 0, None).can_dig);
    assert_eq!(
        result.err().map(|e| e.reason),
        Some("The total does not reach the Dig Number.")
    );
}

#[test]
fn both_dice_dig_as_one_sum() {
    let mut engine = ready(3, 4, discovery("s", 5));

    act(&mut engine, GameAction::dig(0, DiceChoice::Both, 0, None));

    assert!(engine.state().die_a_used());
    assert!(engine.state().die_b_used());
    let hand = engine.state().current_team().hand();
    assert_eq!(hand.len(), 1);
    assert_eq!(hand[0].id, "s");
}

#[test]
fn workers_add_one_each_and_are_spent() {
    let mut engine = ready(4, 1, discovery("s", 4));

    let preview = engine.preview_dig(0, DiceChoice::DieA, 2, None);
    let events = act(&mut engine, GameAction::dig(0, DiceChoice::DieA, 2, None));

    assert_eq!(preview.total, 6);
    assert!(preview.modifiers.contains(&"2 Workers +2".to_owned()));
    assert_eq!(engine.state().current_team().workers(), 0);
    let spent: Vec<i32> = events
        .iter()
        .filter_map(|e| {
            if let GameEvent::WorkersSpent { count, .. } = e {
                Some(*count)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(spent, [2]);
}

#[test]
fn a_team_cannot_add_more_workers_than_it_has() {
    let engine = ready(6, 1, discovery("s", 9));

    assert!(!engine.preview_dig(0, DiceChoice::DieA, 3, None).can_dig);
    assert!(!engine.preview_dig(0, DiceChoice::DieA, -1, None).can_dig);
}

#[test]
fn a_tablet_adds_two_and_is_discarded() {
    let mut engine = ready(4, 1, discovery("s", 4));
    let tablet = engine.state().current_team().tablets()[0].clone();

    let events = act(
        &mut engine,
        GameAction::dig(0, DiceChoice::DieA, 0, Some(&tablet.id)),
    );

    let modifiers: Vec<&Vec<String>> = events
        .iter()
        .filter_map(|e| {
            if let GameEvent::SiteExcavated { preview, .. } = e {
                Some(&preview.modifiers)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(modifiers.len(), 1);
    assert!(modifiers[0].contains(&"Tablet +2".to_owned()));
    assert!(engine.state().current_team().tablets().is_empty());
    assert_eq!(engine.state().tablet_discard_count(), 1);
    let spent: Vec<_> = events
        .iter()
        .filter_map(|e| {
            if let GameEvent::TabletSpent { card, .. } = e {
                Some(card)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(spent, [&tablet]);
}

#[test]
fn a_tablet_not_in_the_hand_cannot_be_spent() {
    let engine = ready(6, 1, discovery("s", 1));

    assert!(
        !engine
            .preview_dig(0, DiceChoice::DieA, 0, Some("no-such-tablet"))
            .can_dig
    );
}

#[test]
fn specialists_add_one_on_their_own_kind_of_site() {
    for (role, kind, bonus) in [
        (SpecialistRole::Architect, DiscoveryKind::Building, 1),
        (SpecialistRole::Architect, DiscoveryKind::Object, 0),
        (SpecialistRole::Epigrapher, DiscoveryKind::Inscription, 1),
        (SpecialistRole::Epigrapher, DiscoveryKind::Building, 0),
        (SpecialistRole::SmallFindsKeeper, DiscoveryKind::Object, 1),
        (SpecialistRole::SmallFindsKeeper, DiscoveryKind::Deposit, 1),
        (SpecialistRole::SmallFindsKeeper, DiscoveryKind::Stratum, 0),
        (SpecialistRole::Photographer, DiscoveryKind::Building, 0),
        (SpecialistRole::Surveyor, DiscoveryKind::Stratum, 0),
    ] {
        let mut engine = ready(5, 1, discovery_of_kind("s", 4, kind));
        harness::give(&mut engine, role);

        let preview = engine.preview_dig(0, DiceChoice::DieA, 0, None);

        assert_eq!(preview.total, 5 + bonus, "{role} on {kind}");
    }
}

#[test]
fn the_foreman_adds_one_once_per_turn_and_only_when_needed() {
    let mut engine = ready(5, 5, discovery("s", 4));
    harness::put_site(&mut engine, 1, discovery("t", 4));
    harness::put_site(&mut engine, 2, discovery("u", 3));
    harness::give(&mut engine, SpecialistRole::Foreman);

    let reachable = engine.preview_dig(2, DiceChoice::DieA, 0, None);
    act(&mut engine, GameAction::dig(0, DiceChoice::DieA, 0, None));
    let second = engine.preview_dig(1, DiceChoice::DieB, 0, None);

    assert!(!reachable.modifiers.contains(&"Foreman +1".to_owned()));
    assert!(engine.state().current_team().foreman_used_this_turn());
    assert_eq!(second.total, 5);
    assert!(!second.can_dig);
}

#[test]
fn a_pending_favor_adds_two_and_is_used_up() {
    let mut engine = ready(4, 4, discovery("s", 4));
    harness::put_site(&mut engine, 1, discovery("t", 4));
    engine.state.current_team_mut().plus_two_turns_left = 2;

    let preview = engine.preview_dig(0, DiceChoice::DieA, 0, None);
    act(&mut engine, GameAction::dig(0, DiceChoice::DieA, 0, None));

    assert_eq!(preview.total, 6);
    assert!(preview.modifiers.contains(&"Favor +2".to_owned()));
    assert!(!engine.state().current_team().plus_two_pending());
    assert_eq!(engine.preview_dig(1, DiceChoice::DieB, 0, None).total, 4);
}

#[test]
fn difficulty_shifts_the_dig_number() {
    for (difficulty, needed) in [
        (Difficulty::Easy, 2),
        (Difficulty::Standard, 3),
        (Difficulty::Hard, 4),
    ] {
        let engine = ready_with(1, 1, discovery("s", 1), difficulty, SeasonEffect::None);

        let preview = engine.preview_dig(0, DiceChoice::DieA, 0, None);

        assert_eq!(preview.needed, needed, "{difficulty}");
    }
}

#[test]
fn every_modifier_adds_up_together() {
    let mut engine = ready_with(
        6,
        5,
        discovery_of_kind("s", 9, DiscoveryKind::Building),
        Difficulty::Hard,
        SeasonEffect::None,
    );
    engine.state.current_team_mut().workers = 3;
    harness::give(&mut engine, SpecialistRole::Architect);
    harness::give(&mut engine, SpecialistRole::Foreman);
    engine.state.current_team_mut().plus_two_turns_left = 1;
    let tablet = engine.state().current_team().tablets()[0].id.clone();

    let exact = engine.preview_dig(0, DiceChoice::Both, 0, None);
    let all = engine.preview_dig(0, DiceChoice::Both, 3, Some(&tablet));

    assert_eq!(exact.needed, 12);
    assert_eq!(exact.total, 11 + 1 + 2);
    assert_eq!(all.total, 11 + 3 + 2 + 1 + 2);
    assert_eq!(
        all.modifiers,
        [
            "3 Workers +3",
            "Tablet +2",
            "Dig Number +1 (Hard)",
            "Architect +1",
            "Favor +2"
        ]
    );
}

#[test]
fn the_easy_difficulty_and_a_capped_worker_read_as_the_desktop_writes_them() {
    let engine = ready_with(
        1,
        1,
        discovery("s", 1),
        Difficulty::Easy,
        SeasonEffect::WorkersCapped,
    );

    let preview = engine.preview_dig(0, DiceChoice::DieA, 1, None);

    assert_eq!(
        preview.modifiers,
        ["1 Worker +1 (free this season)", "Dig Number -1 (Easy)"]
    );
}

#[test]
fn a_dig_takes_the_card_refills_the_slot_and_writes_the_journal() {
    let mut engine = ready(3, 1, discovery("s", 1));
    let next_in_deck = engine.state.site_deck[0].clone();

    let events = act(&mut engine, GameAction::dig(0, DiceChoice::DieA, 0, None));

    let s = engine.state();
    assert_eq!(s.current_team().hand().len(), 1);
    assert_eq!(s.current_team().hand()[0].id, "s");
    assert_eq!(s.site_row()[0].as_ref(), Some(&next_in_deck));
    let excavated: Vec<&str> = events
        .iter()
        .filter_map(|e| {
            if let GameEvent::SiteExcavated { card, .. } = e {
                Some(card.id.as_str())
            } else {
                None
            }
        })
        .collect();
    assert_eq!(excavated, ["s"]);
    let refilled: Vec<_> = events
        .iter()
        .filter_map(|e| {
            if let GameEvent::SiteRefilled { card, .. } = e {
                Some(card.clone())
            } else {
                None
            }
        })
        .collect();
    assert_eq!(refilled, [Some(next_in_deck)]);
    let entry = s.journal().last().unwrap();
    assert_eq!(entry.kind, JournalEntryKind::Discovery);
    assert_eq!(entry.team_name.as_deref(), Some(s.current_team().name()));
    assert_eq!(entry.sources, "Source of s");
}

#[test]
fn an_empty_site_deck_leaves_the_slot_empty() {
    let mut engine = ready(3, 1, discovery("s", 1));
    engine.state.site_deck.clear();

    let events = act(&mut engine, GameAction::dig(0, DiceChoice::DieA, 0, None));

    assert!(engine.state().site_row()[0].is_none());
    let refilled: Vec<_> = events
        .iter()
        .filter_map(|e| {
            if let GameEvent::SiteRefilled { card, .. } = e {
                Some(card.clone())
            } else {
                None
            }
        })
        .collect();
    assert_eq!(refilled, [None]);
    assert!(!engine.preview_dig(0, DiceChoice::DieB, 0, None).can_dig);
    assert!(!engine
        .legal_actions()
        .iter()
        .any(|a| matches!(a, GameAction::Dig { slot: 0, .. })));
}
