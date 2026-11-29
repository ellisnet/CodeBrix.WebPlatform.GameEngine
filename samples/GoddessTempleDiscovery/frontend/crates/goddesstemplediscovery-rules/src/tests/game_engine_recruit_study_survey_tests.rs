use super::support::fixtures::{self, specialist};
use super::support::harness::{self, act};
use crate::cards::{SeasonEffect, SpecialistRole};
use crate::engine::{DiceChoice, GameAction, GameEngine, GameEvent};
use crate::journal::JournalEntryKind;

fn rolled(a: i32, b: i32) -> GameEngine {
    rolled_in(a, b, SeasonEffect::None)
}

fn rolled_in(a: i32, b: i32, effect: SeasonEffect) -> GameEngine {
    let mut engine = fixtures::engine_in(effect);
    harness::roll(&mut engine, a, b);
    engine
}

#[test]
fn recruit_needs_a_die_at_least_the_cost() {
    let mut engine = rolled(3, 2);
    engine.state.expedition_row[0] = Some(specialist(SpecialistRole::Architect, 3));

    assert!(engine.is_legal(&GameAction::recruit(0, DiceChoice::DieA)));
    assert!(!engine.is_legal(&GameAction::recruit(0, DiceChoice::DieB)));
    assert!(engine.is_legal(&GameAction::recruit(0, DiceChoice::Both)));
}

#[test]
fn recruit_takes_the_specialist_refills_the_row_and_writes_the_journal() {
    let mut engine = rolled(6, 2);
    engine.state.expedition_row[0] = Some(specialist(SpecialistRole::Architect, 3));
    let next = engine.state.expedition_deck[0].clone();

    let events = act(&mut engine, GameAction::recruit(0, DiceChoice::DieA));

    let s = engine.state();
    assert_eq!(
        s.current_team()
            .specialists()
            .iter()
            .map(|c| c.role)
            .collect::<Vec<_>>(),
        [SpecialistRole::Architect]
    );
    assert_eq!(s.expedition_row()[0].as_ref(), Some(&next));
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(e, GameEvent::SpecialistRecruited { .. }))
            .count(),
        1
    );
    let refilled: Vec<_> = events
        .iter()
        .filter_map(|e| {
            if let GameEvent::ExpeditionRefilled { card, .. } = e {
                Some(card.clone())
            } else {
                None
            }
        })
        .collect();
    assert_eq!(refilled, [Some(next)]);
    assert_eq!(
        s.journal().last().unwrap().kind,
        JournalEntryKind::Specialist
    );
}

#[test]
fn an_empty_expedition_deck_leaves_the_slot_empty() {
    let mut engine = rolled(6, 2);
    engine.state.expedition_deck.clear();

    let events = act(&mut engine, GameAction::recruit(0, DiceChoice::DieA));

    assert!(engine.state().expedition_row()[0].is_none());
    let refilled: Vec<_> = events
        .iter()
        .filter_map(|e| {
            if let GameEvent::ExpeditionRefilled { card, .. } = e {
                Some(card.clone())
            } else {
                None
            }
        })
        .collect();
    assert_eq!(refilled, [None]);
    assert!(!engine.is_legal(&GameAction::recruit(0, DiceChoice::DieB)));
}

#[test]
fn a_team_holds_at_most_four_specialists() {
    let mut engine = rolled(6, 6);
    harness::give(&mut engine, SpecialistRole::Architect);
    harness::give(&mut engine, SpecialistRole::Epigrapher);
    harness::give(&mut engine, SpecialistRole::Foreman);
    harness::give(&mut engine, SpecialistRole::Photographer);
    engine.state.expedition_row[0] = Some(specialist(SpecialistRole::Surveyor, 2));

    assert!(!engine.is_legal(&GameAction::recruit(0, DiceChoice::DieA)));
    assert!(!engine
        .legal_actions()
        .iter()
        .any(|a| matches!(a, GameAction::Recruit { .. })));
}

#[test]
fn a_team_may_not_hold_two_of_one_role() {
    let mut engine = rolled(6, 6);
    harness::give(&mut engine, SpecialistRole::Surveyor);
    engine.state.expedition_row[0] = Some(specialist(SpecialistRole::Surveyor, 2));

    assert!(!engine.is_legal(&GameAction::recruit(0, DiceChoice::DieA)));
}

#[test]
fn the_recruit_cheaper_season_takes_one_off_the_cost() {
    let mut engine = rolled_in(2, 1, SeasonEffect::RecruitCheaper);
    engine.state.expedition_row[0] = Some(specialist(SpecialistRole::Architect, 3));
    engine.state.expedition_row[1] = Some(specialist(SpecialistRole::Surveyor, 2));

    assert_eq!(engine.recruit_cost(0), 2);
    assert!(engine.is_legal(&GameAction::recruit(0, DiceChoice::DieA)));
    assert_eq!(engine.recruit_cost(1), 1);
    assert!(engine.is_legal(&GameAction::recruit(1, DiceChoice::DieB)));
}

#[test]
fn a_recruit_discount_favor_takes_one_off_the_next_recruit_only() {
    let mut engine = rolled(4, 4);
    engine.state.expedition_row[0] = Some(specialist(SpecialistRole::Foreman, 5));
    engine.state.expedition_row[1] = Some(specialist(SpecialistRole::Architect, 5));
    engine.state.current_team_mut().recruit_discount_pending = true;

    act(&mut engine, GameAction::recruit(0, DiceChoice::DieA));

    assert!(!engine.state().current_team().recruit_discount_pending());
    assert!(!engine.is_legal(&GameAction::recruit(1, DiceChoice::DieB)));
}

#[test]
fn study_draws_one_and_a_six_draws_two() {
    for (die, draws) in [(1, 1), (5, 1), (6, 2)] {
        let mut engine = rolled(die, 1);
        let before = engine.state().current_team().tablets().len();

        let events = act(&mut engine, GameAction::study(DiceChoice::DieA));

        assert_eq!(
            engine.state().current_team().tablets().len(),
            before + draws
        );
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(e, GameEvent::TabletDrawn { .. }))
                .count(),
            draws
        );
        assert_eq!(
            engine
                .state()
                .journal()
                .iter()
                .filter(|j| j.kind == JournalEntryKind::Tablet)
                .count(),
            2 + draws
        );
    }
}

#[test]
fn the_epigrapher_makes_study_draw_two() {
    let mut engine = rolled(1, 1);
    harness::give(&mut engine, SpecialistRole::Epigrapher);

    act(&mut engine, GameAction::study(DiceChoice::DieA));

    assert_eq!(engine.state().current_team().tablets().len(), 3);
}

#[test]
fn the_study_draws_two_season_draws_two() {
    let mut engine = rolled_in(1, 1, SeasonEffect::StudyDrawsTwo);

    act(&mut engine, GameAction::study(DiceChoice::DieA));

    assert_eq!(engine.state().current_team().tablets().len(), 3);
}

#[test]
fn study_never_draws_more_than_two() {
    let mut engine = rolled_in(6, 1, SeasonEffect::StudyDrawsTwo);
    harness::give(&mut engine, SpecialistRole::Epigrapher);

    act(&mut engine, GameAction::study(DiceChoice::DieA));

    assert_eq!(engine.state().current_team().tablets().len(), 3);
}

#[test]
fn study_reshuffles_spent_tablets_and_is_illegal_when_none_are_left() {
    let mut engine = rolled(1, 1);
    let spent = std::mem::take(&mut engine.state.tablet_deck);
    engine.state.tablet_discard.push(spent[0].clone());

    act(&mut engine, GameAction::study(DiceChoice::DieA));

    assert!(engine.state().current_team().tablets().contains(&spent[0]));
    assert_eq!(engine.state().tablet_discard_count(), 0);
    assert!(!engine.is_legal(&GameAction::study(DiceChoice::DieB)));
}

#[test]
fn a_paid_survey_spends_a_die_and_sends_the_card_to_the_bottom() {
    let mut engine = rolled(1, 2);
    let removed = engine.state().site_row()[2].clone().unwrap();
    let top = engine.state.site_deck[0].clone();

    let events = act(&mut engine, GameAction::survey(2, Some(DiceChoice::DieA)));

    assert!(engine.state().die_a_used());
    assert_eq!(engine.state().site_row()[2].as_ref(), Some(&top));
    assert_eq!(engine.state.site_deck.last(), Some(&removed));
    let surveyed: Vec<_> = events
        .iter()
        .filter_map(|e| {
            if let GameEvent::Surveyed { removed, added, .. } = e {
                Some((removed.clone(), added.clone()))
            } else {
                None
            }
        })
        .collect();
    assert_eq!(surveyed, [(removed, top)]);
}

#[test]
fn a_free_survey_needs_a_grant() {
    let engine = rolled(1, 2);

    assert!(!engine.free_survey_available());
    assert!(!engine.is_legal(&GameAction::survey(0, None)));
}

#[test]
fn the_surveyor_surveys_free_once_per_turn() {
    let mut engine = rolled(1, 2);
    harness::give(&mut engine, SpecialistRole::Surveyor);

    act(&mut engine, GameAction::survey(0, None));

    assert!(!engine.state().die_a_used());
    assert!(engine.state().current_team().surveyor_used_this_turn());
    assert!(!engine.is_legal(&GameAction::survey(1, None)));
}

#[test]
fn the_surveyor_free_use_returns_next_turn() {
    let mut engine = rolled(1, 2);
    harness::give(&mut engine, SpecialistRole::Surveyor);
    let team = engine.state().current_team_index();
    act(&mut engine, GameAction::survey(0, None));

    harness::pass_turn(&mut engine);
    harness::pass_turn(&mut engine);
    act(&mut engine, GameAction::Roll);

    assert_eq!(engine.state().current_team_index(), team);
    assert!(engine.is_legal(&GameAction::survey(0, None)));
}

#[test]
fn a_favor_free_survey_keeps_until_used() {
    let mut engine = rolled(1, 2);
    engine.state.current_team_mut().favor_free_surveys = 1;
    let team = engine.state().current_team_index();
    harness::pass_turn(&mut engine);
    harness::pass_turn(&mut engine);
    act(&mut engine, GameAction::Roll);

    act(&mut engine, GameAction::survey(0, None));

    assert!(!engine.state().teams()[team].free_survey_pending());
    assert!(!engine.is_legal(&GameAction::survey(0, None)));
}

#[test]
fn survey_is_illegal_when_the_site_deck_is_empty() {
    let mut engine = rolled(1, 2);
    engine.state.site_deck.clear();

    assert!(!engine.is_legal(&GameAction::survey(0, Some(DiceChoice::DieA))));
    assert!(!engine
        .legal_actions()
        .iter()
        .any(|a| matches!(a, GameAction::Survey { .. })));
}
