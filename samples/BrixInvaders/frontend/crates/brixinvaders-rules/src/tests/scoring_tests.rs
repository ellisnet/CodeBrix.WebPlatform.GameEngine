//! Tests of [`crate::Scoring`]: points, the hit chain and its multiplier.

use super::support::{collect, panics};
use crate::{EnemyColour, EnemyRole, GameEventKind, GameEvents, Scoring};

#[test]
fn multiplier_for_steps_every_ten_hits_up_to_five() {
    for (chain, multiplier) in [(0, 1), (9, 1), (10, 2), (19, 2), (20, 3), (39, 4), (40, 5), (1000, 5), (-5, 1)] {
        assert_eq!(Scoring::multiplier_for(chain), multiplier, "chain {chain}");
    }
}

#[test]
fn colour_points_grow_with_tier_and_sector() {
    for (colour, sector, points) in [
        (EnemyColour::Black, 1, 10),
        (EnemyColour::Blue, 1, 20),
        (EnemyColour::Green, 1, 30),
        (EnemyColour::Red, 1, 40),
        (EnemyColour::Black, 3, 20),
        (EnemyColour::Red, 6, 65),
    ] {
        assert_eq!(Scoring::colour_points(colour, sector), points);
    }
}

#[test]
fn role_bonus_pins_each_role() {
    for (role, bonus) in [
        (EnemyRole::Grunt, 0),
        (EnemyRole::Shooter, 10),
        (EnemyRole::Shielded, 20),
        (EnemyRole::Diver, 30),
        (EnemyRole::MissileCarrier, 40),
    ] {
        assert_eq!(Scoring::role_bonus(role), bonus);
    }
}

#[test]
fn enemy_base_points_doubles_out_of_formation() {
    let in_formation = Scoring::enemy_base_points(EnemyRole::Diver, EnemyColour::Green, 2, false);
    let diving = Scoring::enemy_base_points(EnemyRole::Diver, EnemyColour::Green, 2, true);
    assert_eq!(in_formation, 35 + 30);
    assert_eq!(diving, 130);
}

#[test]
fn award_applies_chain_and_difficulty_multipliers_rounding_down() {
    let mut scoring = Scoring::new(150);
    let mut events = GameEvents::new();
    for _ in 0..10 {
        scoring.register_hit(&mut events);
    }
    let awarded = scoring.award(25);
    assert_eq!(awarded, 75);
    assert_eq!(scoring.score(), 75);
    assert_eq!(Scoring::new(150).award(25), 37);
}

#[test]
fn award_bonus_skips_the_chain_multiplier() {
    let mut scoring = Scoring::new(300);
    let mut events = GameEvents::new();
    for _ in 0..40 {
        scoring.register_hit(&mut events);
    }
    assert_eq!(scoring.award_bonus(1000), 3000);
}

#[test]
fn register_hit_reports_each_multiplier_step() {
    let mut scoring = Scoring::new(100);
    let mut events = GameEvents::new();
    for _ in 0..45 {
        scoring.register_hit(&mut events);
    }
    let values: Vec<i32> = collect(&events, GameEventKind::ChainMultiplierChanged).iter().map(|e| e.value).collect();
    assert_eq!(values, vec![2, 3, 4, 5]);
    assert_eq!(scoring.chain_count(), 45);
    assert_eq!(scoring.best_chain(), 45);
}

#[test]
fn register_miss_resets_the_chain_and_reports_what_was_lost() {
    let mut scoring = Scoring::new(100);
    let mut events = GameEvents::new();
    for _ in 0..12 {
        scoring.register_hit(&mut events);
    }
    events.clear();
    scoring.register_miss(&mut events);
    assert_eq!(scoring.chain_count(), 0);
    assert_eq!(scoring.chain_multiplier(), 1);
    assert_eq!(scoring.best_chain(), 12);
    assert_eq!(collect(&events, GameEventKind::ChainBroken)[0].value, 12);
    assert_eq!(collect(&events, GameEventKind::ChainMultiplierChanged)[0].value, 1);
}

#[test]
fn register_miss_without_a_chain_is_silent() {
    let mut scoring = Scoring::new(100);
    let mut events = GameEvents::new();
    scoring.register_miss(&mut events);
    assert_eq!(events.len(), 0);
}

#[test]
fn ufo_points_pick_a_value_and_scale_by_loop() {
    for (index, sector, points) in [(0, 1, 50), (3, 1, 300), (1, 6, 200), (9, 1, 300)] {
        assert_eq!(Scoring::ufo_points(index, sector), points);
    }
}

#[test]
fn boss_and_sector_values_are_pinned() {
    assert_eq!(Scoring::boss_defeat_points(1), 2500);
    assert_eq!(Scoring::boss_defeat_points(5), 4500);
    assert_eq!(Scoring::sector_clear_bonus(3), 3000);
}

#[test]
fn constructor_rejects_a_non_positive_percent() {
    assert!(panics(|| {
        Scoring::new(0);
    }));
}

#[test]
fn a_miss_below_ten_hits_breaks_the_chain_without_a_multiplier_change() {
    let mut scoring = Scoring::new(100);
    let mut events = GameEvents::new();
    for _ in 0..5 {
        scoring.register_hit(&mut events);
    }
    assert!(events.is_empty());
    scoring.register_miss(&mut events);
    assert_eq!(events.count_of(GameEventKind::ChainBroken), 1);
    assert_eq!(events.count_of(GameEventKind::ChainMultiplierChanged), 0);
}

#[test]
fn the_fixed_point_values_match_the_design() {
    assert_eq!(
        (Scoring::BIG_METEOR_POINTS, Scoring::SMALL_METEOR_POINTS, Scoring::MISSILE_POINTS, Scoring::BOSS_SECTION_POINTS),
        (20, 10, 25, 250)
    );
    assert_eq!(Scoring::UFO_VALUE_COUNT, 4);
    assert_eq!(Scoring::colour_points(EnemyColour::Red, 0), 40);
}
