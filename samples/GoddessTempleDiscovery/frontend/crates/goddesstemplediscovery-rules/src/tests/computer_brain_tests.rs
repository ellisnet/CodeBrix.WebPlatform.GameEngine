use super::support::fixtures::{self, discovery, EngineOptions, SetupOptions};
use super::support::harness::{self, act};
use crate::brains::ComputerBrain;
use crate::engine::{DiceChoice, GameAction, GameEngine, GameEvent, GamePhase, Temperament};
use crate::random::{RulesRandom, SubtractiveRandom};

#[test]
fn the_brain_never_returns_an_illegal_action_across_two_hundred_turns() {
    for temperament in Temperament::ALL.iter().copied() {
        let mut turns = 0;
        let mut seed = 100;
        let mut chooser = SubtractiveRandom::new(4242);

        while turns < 200 {
            let setup = fixtures::setup_with(&SetupOptions {
                seats: 4,
                seed,
                temperaments: Some(vec![temperament]),
                ..SetupOptions::default()
            });
            seed += 1;
            let mut engine = GameEngine::new(setup, Some(&fixtures::catalog())).unwrap();
            let mut brain_random = SubtractiveRandom::new(seed);
            while !engine.state().is_game_over() && turns < 200 {
                let action =
                    if engine.state().phase() == GamePhase::Spend && chooser.next_below(4) == 0 {
                        // Wander off the brain's path now and then so it meets states it would not make itself.
                        let legal = engine.legal_actions();
                        legal[chooser.next_below(legal.len())].clone()
                    } else {
                        let action =
                            ComputerBrain::choose(&engine, temperament, &mut brain_random).unwrap();
                        assert_eq!(engine.why_illegal(&action), None);
                        action
                    };

                turns += act(&mut engine, action)
                    .iter()
                    .filter(|e| matches!(e, GameEvent::TurnEnded { .. }))
                    .count();
            }
        }

        assert_eq!(turns, 200, "{temperament}");
    }
}

#[test]
fn the_brain_always_rolls_when_the_dice_wait() {
    let engine = fixtures::engine();

    let action = ComputerBrain::choose(
        &engine,
        Temperament::Scholar,
        &mut SubtractiveRandom::new(1),
    );

    assert_eq!(action, Some(GameAction::Roll));
}

#[test]
fn the_brain_discards_at_the_hand_limit() {
    let mut engine = fixtures::engine();
    harness::roll(&mut engine, 1, 2);
    for i in 0..8 {
        harness::give_discovery(
            &mut engine,
            discovery(&format!("h{i}"), if i < 4 { 1 } else { 9 }),
        );
    }

    act(&mut engine, GameAction::EndTurn);

    let action = ComputerBrain::choose(
        &engine,
        Temperament::DeepDigger,
        &mut SubtractiveRandom::new(1),
    );

    let Some(GameAction::Discard { card_id }) = action else {
        panic!("expected a discard, got {action:?}");
    };
    assert!(["h0", "h1", "h2", "h3"].contains(&card_id.as_str()));
}

#[test]
fn the_brain_digs_a_reachable_site_rather_than_end_the_turn() {
    let mut engine = fixtures::engine();
    harness::roll(&mut engine, 5, 1);
    harness::put_site(&mut engine, 0, discovery("kassite", 3));
    engine.state.expedition_deck.clear();
    engine.state.expedition_row = Default::default();

    let action = ComputerBrain::choose(
        &engine,
        Temperament::Surveyor,
        &mut SubtractiveRandom::new(3),
    );

    assert_eq!(action, Some(GameAction::dig(0, DiceChoice::DieA, 0, None)));
}

#[test]
fn the_brain_ends_the_turn_when_nothing_useful_remains() {
    let mut engine = fixtures::engine();
    harness::roll(&mut engine, 1, 2);
    act(&mut engine, GameAction::study(DiceChoice::Both));

    let action = ComputerBrain::choose(
        &engine,
        Temperament::Scholar,
        &mut SubtractiveRandom::new(3),
    );

    assert_eq!(action, Some(GameAction::EndTurn));
}

#[test]
fn the_brain_has_nothing_to_choose_once_the_game_is_over() {
    let mut engine = fixtures::engine_with(EngineOptions {
        turns_per_season: 1,
        ..EngineOptions::default()
    });
    harness::play_out(&mut engine, &mut SubtractiveRandom::new(5), 20_000);

    let action = ComputerBrain::choose(
        &engine,
        Temperament::Scholar,
        &mut SubtractiveRandom::new(1),
    );

    assert_eq!(action, None);
}

#[test]
fn a_computer_only_game_ends_within_a_bounded_number_of_actions() {
    for (seats, turns_per_season) in [(2usize, 1i32), (3, 2), (4, 3)] {
        let setup = fixtures::setup_with(&SetupOptions {
            seats,
            seed: 77,
            turns_per_season,
            ..SetupOptions::default()
        });
        let mut engine = GameEngine::new(setup, Some(&fixtures::catalog())).unwrap();
        let bound = 12 * turns_per_season as usize * seats * 20;

        let actions = harness::play_out(&mut engine, &mut SubtractiveRandom::new(77), bound);

        assert!(engine.state().is_game_over());
        assert!(actions < bound);
    }
}

#[test]
fn temperaments_play_differently() {
    let hashes: Vec<String> = Temperament::ALL
        .iter()
        .map(|t| {
            let setup = fixtures::setup_with(&SetupOptions {
                seats: 2,
                seed: 11,
                temperaments: Some(vec![*t]),
                ..SetupOptions::default()
            });
            let mut engine = GameEngine::new(setup, Some(&fixtures::catalog())).unwrap();
            harness::play_out(&mut engine, &mut SubtractiveRandom::new(11), 20_000);
            engine.state_hash()
        })
        .collect();

    let distinct: std::collections::HashSet<&String> = hashes.iter().collect();
    assert_eq!(distinct.len(), 3);
}

#[test]
fn a_game_on_the_real_content_plays_to_the_end() {
    let profiles = crate::content::teams();
    let mut setup = crate::engine::GameSetup::new(
        (0..4)
            .map(|i| {
                crate::engine::SeatSetup::new(
                    "",
                    Some(profiles[i].id.clone()),
                    crate::engine::SeatKind::Computer,
                    MIXED[i],
                )
            })
            .collect(),
    );
    setup.seed = Some(2718);
    let mut engine = GameEngine::new(setup, None).unwrap();

    let actions = harness::play_out(&mut engine, &mut SubtractiveRandom::new(2718), 20_000);

    assert!(engine.state().is_game_over());
    assert!(actions < 20_000);
    assert!(engine.final_scores().iter().any(|s| s.rank == 1));
    assert_eq!(
        engine
            .state()
            .journal()
            .iter()
            .filter(|j| j.kind == crate::journal::JournalEntryKind::Season)
            .count(),
        12
    );
}

const MIXED: [Temperament; 4] = [
    Temperament::Surveyor,
    Temperament::DeepDigger,
    Temperament::Scholar,
    Temperament::Surveyor,
];
