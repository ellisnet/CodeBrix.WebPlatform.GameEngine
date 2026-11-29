use super::support::fixtures::{self, discovery, discovery_in, EngineOptions};
use super::support::harness::{self, act};
use crate::cards::{Period, SeasonEffect};
use crate::engine::{DiceChoice, GameAction, GameEvent, GamePhase};

#[test]
fn the_free_survey_season_gives_every_team_one_free_survey_that_lapses_at_season_end() {
    let mut engine = fixtures::engine_in(SeasonEffect::FreeSurvey);

    act(&mut engine, GameAction::Roll);
    let granted = engine
        .state()
        .teams()
        .iter()
        .all(|t| t.free_survey_pending());
    act(&mut engine, GameAction::survey(0, None));
    let used_once = engine.is_legal(&GameAction::survey(0, None));
    harness::pass_season(&mut engine);

    assert!(granted);
    assert!(!used_once);
    assert!(!engine
        .state()
        .teams()
        .iter()
        .any(|t| t.free_survey_pending()));
}

#[test]
fn the_gain_worker_season_pays_every_team_at_once() {
    let engine = fixtures::engine_with(EngineOptions {
        effects: fixtures::effects(&[SeasonEffect::GainWorker]),
        seats: 3,
        ..EngineOptions::default()
    });

    assert!(engine.state().teams().iter().all(|t| t.workers() == 3));
    assert_eq!(
        engine
            .state()
            .events()
            .iter()
            .filter(|e| matches!(e, GameEvent::WorkerGained { .. }))
            .count(),
        3
    );
}

#[test]
fn the_kassite_season_makes_tier_three_one_cheaper() {
    let mut engine = fixtures::engine_in(SeasonEffect::KassiteCheaper);
    harness::roll(&mut engine, 4, 1);
    harness::put_site(&mut engine, 0, discovery_in("k", 3, Period::Kassite));
    harness::put_site(&mut engine, 1, discovery_in("u", 4, Period::UrIII));

    assert_eq!(engine.preview_dig(0, DiceChoice::DieA, 0, None).needed, 4);
    assert!(engine
        .preview_dig(0, DiceChoice::DieA, 0, None)
        .modifiers
        .contains(&"Dig Number -1 (season)".to_owned()));
    assert_eq!(engine.preview_dig(1, DiceChoice::DieA, 0, None).needed, 6);
}

#[test]
fn the_deep_season_makes_tier_nine_one_cheaper() {
    let mut engine = fixtures::engine_in(SeasonEffect::DeepCheaper);
    harness::roll(&mut engine, 5, 5);
    harness::put_site(&mut engine, 0, discovery("deep", 9));
    harness::put_site(&mut engine, 1, discovery("uruk-v", 8));

    assert_eq!(engine.preview_dig(0, DiceChoice::Both, 0, None).needed, 10);
    assert!(engine.preview_dig(0, DiceChoice::Both, 0, None).can_dig);
    assert_eq!(engine.preview_dig(1, DiceChoice::Both, 0, None).needed, 10);
}

#[test]
fn the_reroll_season_allows_one_reroll_of_an_unspent_die() {
    let mut engine = fixtures::engine_in(SeasonEffect::RerollOnce);
    harness::roll(&mut engine, 1, 6);

    let rerolls: Vec<usize> = engine
        .legal_actions()
        .iter()
        .filter_map(|a| {
            if let GameAction::Reroll { die_index } = a {
                Some(*die_index)
            } else {
                None
            }
        })
        .collect();
    let events = act(&mut engine, GameAction::reroll(0));

    assert_eq!(rerolls, [0, 1]);
    let rolled: Vec<i32> = events
        .iter()
        .filter_map(|e| {
            if let GameEvent::DieRerolled { value, .. } = e {
                Some(*value)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(rolled.len(), 1);
    assert_eq!(engine.state().dice()[0], rolled[0]);
    assert!(!engine.state().current_team().reroll_available());
    assert!(!engine.is_legal(&GameAction::reroll(1)));
}

#[test]
fn the_reroll_lapses_at_season_end() {
    let mut engine = fixtures::engine_in(SeasonEffect::RerollOnce);

    harness::pass_season(&mut engine);

    assert!(!engine.state().teams().iter().any(|t| t.reroll_available()));
}

#[test]
fn a_spent_die_cannot_be_rerolled() {
    let mut engine = fixtures::engine_in(SeasonEffect::RerollOnce);
    harness::roll(&mut engine, 1, 6);
    act(&mut engine, GameAction::study(DiceChoice::DieA));

    assert!(!engine.is_legal(&GameAction::reroll(0)));
    assert!(engine.is_legal(&GameAction::reroll(1)));
    assert!(!engine.is_legal(&GameAction::reroll(5)));
}

#[test]
fn the_workers_capped_season_allows_two_free_workers_per_dig() {
    let mut engine = fixtures::engine_in(SeasonEffect::WorkersCapped);
    engine.state.current_team_mut().workers = 4;
    harness::roll(&mut engine, 4, 1);
    harness::put_site(&mut engine, 0, discovery("s", 4));

    let three = engine.preview_dig(0, DiceChoice::DieA, 3, None);
    let events = act(&mut engine, GameAction::dig(0, DiceChoice::DieA, 2, None));

    assert!(!three.can_dig);
    assert_eq!(engine.state().current_team().workers(), 4);
    assert!(!events
        .iter()
        .any(|e| matches!(e, GameEvent::WorkersSpent { .. })));
    assert!(engine
        .legal_actions()
        .iter()
        .all(|a| !matches!(a, GameAction::Dig { workers, .. } if *workers > 2)));
}

#[test]
fn the_first_team_rotates_each_season() {
    let mut engine = fixtures::engine_with(EngineOptions {
        seats: 3,
        ..EngineOptions::default()
    });
    let mut firsts = Vec::new();

    for _ in 0..4 {
        firsts.push(engine.state().current_team().index());
        harness::pass_season(&mut engine);
    }

    assert_eq!(firsts, [0, 1, 2, 0]);
}

#[test]
fn each_team_takes_its_turns_in_rounds_each_season() {
    for turns_per_season in 1..=3 {
        let mut engine = fixtures::engine_with(EngineOptions {
            seats: 3,
            turns_per_season,
            ..EngineOptions::default()
        });
        engine.clear_events();

        harness::pass_season(&mut engine);

        let order: Vec<String> = engine
            .state()
            .events()
            .iter()
            .filter_map(|e| {
                if let GameEvent::TurnEnded { team_name } = e {
                    Some(team_name.clone())
                } else {
                    None
                }
            })
            .collect();
        let teams: Vec<&str> = engine.state().teams().iter().map(|t| t.name()).collect();
        let n = 3 * turns_per_season as usize;
        assert_eq!(order.len(), n);
        assert_eq!(
            order,
            (0..n).map(|i| teams[i % 3].to_owned()).collect::<Vec<_>>()
        );
    }
}

#[test]
fn every_team_gains_one_worker_at_season_end() {
    let mut engine = fixtures::engine_with(EngineOptions {
        seats: 4,
        ..EngineOptions::default()
    });

    harness::pass_season(&mut engine);

    assert_eq!(engine.state().season_index(), 1);
    assert!(engine.state().teams().iter().all(|t| t.workers() == 3));
    assert_eq!(engine.state().phase(), GamePhase::SeasonStart);
}

#[test]
fn the_final_season_brings_the_mask_into_the_row() {
    let engine = fixtures::engine_in(SeasonEffect::FinalSeason);

    let s = engine.state();
    assert_eq!(
        s.site_row()
            .iter()
            .flatten()
            .filter(|c| c.id == fixtures::MASK_ID)
            .count(),
        1
    );
    assert!(!s.site_deck.iter().any(|c| c.id == fixtures::MASK_ID));
    assert_eq!(s.site_deck_count(), 36 - 5);
}

#[test]
fn the_final_season_leaves_unpublished_finds_in_the_hand_to_score_half() {
    let mut engine = fixtures::engine_in(SeasonEffect::FinalSeason);
    let team = engine.state().current_team_index();
    harness::give_discovery(&mut engine, discovery("a", 9));
    harness::give_discovery(&mut engine, discovery("b", 4));

    harness::pass_season(&mut engine);

    // Nothing is published for the team; the crates score half at the end (DESIGN.md section 5).
    let t = &engine.state().teams()[team];
    assert_eq!(t.hand().len(), 2);
    assert!(t.reports().is_empty());
    let scores = engine.final_scores();
    let score = scores.iter().find(|f| f.team_name == t.name()).unwrap();
    assert_eq!(score.published, 0);
    assert_eq!(score.unpublished_half, (6 + 2) / 2);
}

#[test]
fn the_game_ends_after_the_last_season() {
    let mut engine = fixtures::engine_with(EngineOptions {
        turns_per_season: 1,
        ..EngineOptions::default()
    });

    for _ in 0..12 {
        harness::pass_season(&mut engine);
    }

    let s = engine.state();
    assert!(s.is_game_over());
    assert_eq!(
        s.events()
            .iter()
            .filter(|e| matches!(e, GameEvent::SeasonStarted { .. }))
            .count(),
        12
    );
    let ended: Vec<usize> = s
        .events()
        .iter()
        .filter_map(|e| {
            if let GameEvent::GameEnded { scores } = e {
                Some(scores.len())
            } else {
                None
            }
        })
        .collect();
    assert_eq!(ended, [2]);
}
