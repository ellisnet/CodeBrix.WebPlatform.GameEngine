use crate::random::{DieRoll, GameRandom, RulesRandom, ShuffledDeck, SubtractiveRandom};

#[test]
fn the_game_generator_replays_a_seed() {
    let mut a = GameRandom::new(2718);
    let mut b = GameRandom::new(2718);
    let draws: Vec<u64> = (0..16).map(|_| a.next_u64()).collect();
    assert_eq!(draws, (0..16).map(|_| b.next_u64()).collect::<Vec<_>>());
    assert_ne!(GameRandom::new(1).next_u64(), GameRandom::new(2).next_u64());
}

#[test]
fn dice_run_from_one_to_six() {
    let mut random = GameRandom::new(5);
    let roll = DieRoll {
        die_index: 0,
        is_reroll: false,
    };
    let faces: Vec<i32> = (0..600).map(|_| random.roll_die(roll)).collect();
    assert!(faces.iter().all(|f| (1..=6).contains(f)));
    for face in 1..=6 {
        assert!(faces.contains(&face));
    }
}

#[test]
fn a_shuffle_order_holds_every_index_once() {
    let mut random = GameRandom::new(9);
    let mut order = random.shuffle_order(40, ShuffledDeck::TabletDeck);
    order.sort_unstable();
    assert_eq!(order, (0..40).collect::<Vec<_>>());
    assert!(random.shuffle_order(0, ShuffledDeck::FavorDeck).is_empty());
    assert_eq!(random.shuffle_order(1, ShuffledDeck::FavorDeck), [0]);
}

#[test]
fn the_subtractive_generator_draws_in_range_and_replays_a_seed() {
    let mut a = SubtractiveRandom::new(2718);
    let mut b = SubtractiveRandom::new(2718);
    for _ in 0..1000 {
        let x = a.next_f64();
        assert!((0.0..1.0).contains(&x));
        assert_eq!(x, b.next_f64());
        assert!(a.next_below(7) < 7);
        b.next_below(7);
    }

    assert_eq!(a.state_fingerprint(), b.state_fingerprint());
    assert_ne!(
        SubtractiveRandom::new(1).next_f64(),
        SubtractiveRandom::new(2).next_f64()
    );
}

/// A source that decides every outcome up front, as a deck-and-dice library would: the decks keep
/// their order and every die shows a six.
struct Decided {
    draws: u64,
}

impl RulesRandom for Decided {
    fn next_u64(&mut self) -> u64 {
        self.draws += 1;
        self.draws
    }

    fn state_fingerprint(&self) -> u64 {
        self.draws
    }

    fn roll_die(&mut self, _roll: DieRoll) -> i32 {
        self.draws += 1;
        6
    }

    fn shuffle_order(&mut self, len: usize, _deck: ShuffledDeck) -> Vec<usize> {
        self.draws += 1;
        (0..len).collect()
    }
}

#[test]
fn a_source_that_decides_its_outcomes_up_front_drives_the_engine() {
    use super::support::fixtures;
    use crate::engine::{GameAction, GameEngine};

    let mut engine = GameEngine::with_random(
        fixtures::setup(),
        Some(&fixtures::catalog()),
        Box::new(Decided { draws: 0 }),
    )
    .unwrap();

    // The seat order is kept, and the decks are dealt in catalog order (the Site deck by tier).
    assert_eq!(
        engine
            .state()
            .teams()
            .iter()
            .map(|t| t.setup_index())
            .collect::<Vec<_>>(),
        [0, 1]
    );
    assert_eq!(
        engine.state().teams()[0].tablets()[0].id,
        fixtures::tablets()[0].id
    );
    assert!(engine
        .state()
        .site_row()
        .iter()
        .flatten()
        .all(|c| c.tier == 1 || c.tier == 2));
    engine.apply(GameAction::Roll).unwrap();
    assert_eq!(engine.state().dice(), [6, 6]);
    assert_eq!(engine.state().seed(), 7);
}

#[test]
#[should_panic(expected = "permutation")]
fn a_source_that_returns_no_permutation_is_refused() {
    struct Broken;
    impl RulesRandom for Broken {
        fn next_u64(&mut self) -> u64 {
            1
        }

        fn state_fingerprint(&self) -> u64 {
            0
        }

        fn shuffle_order(&mut self, len: usize, _deck: ShuffledDeck) -> Vec<usize> {
            vec![0; len]
        }
    }

    let _ = crate::engine::GameEngine::with_random(
        super::support::fixtures::setup(),
        Some(&super::support::fixtures::catalog()),
        Box::new(Broken),
    );
}
