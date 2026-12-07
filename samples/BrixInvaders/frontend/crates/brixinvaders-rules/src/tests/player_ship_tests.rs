//! Tests of [`crate::PlayerShip`]: movement, hits and the shield, respawning, firing and the
//! ship's limits.

use super::support::{assert_near, collect};
use crate::{collision_resolver, playfield, GameEventKind, GameEvents, PlayerHitResult, PlayerShip};

#[test]
fn a_new_ship_is_intact_centred_and_present() {
    let ship = PlayerShip::new(3, 1);
    assert_eq!(ship.x(), playfield::CENTER_X);
    assert_eq!(ship.y(), PlayerShip::LINE_Y);
    assert_eq!(ship.hull(), PlayerShip::MAX_HULL);
    assert_eq!(ship.damage_tier(), 0);
    assert!(ship.is_present());
    assert_eq!(ship.lives(), 3);
    assert_eq!(ship.bombs(), 1);
}

#[test]
fn move_travels_at_ship_speed() {
    let mut ship = PlayerShip::new(3, 0);
    ship.move_ship(1.0, 0.1, false);
    assert_near(ship.x(), playfield::CENTER_X + 42.0, 1e-9);
}

#[test]
fn move_with_the_speed_boost_is_half_again_faster() {
    let mut ship = PlayerShip::new(3, 0);
    ship.move_ship(-1.0, 0.1, true);
    assert_near(ship.x(), playfield::CENTER_X - 63.0, 1e-9);
}

#[test]
fn move_clamps_to_the_playfield_on_both_sides() {
    let mut left = PlayerShip::new(3, 0);
    let mut right = PlayerShip::new(3, 0);
    left.move_ship(-1.0, 10.0, true);
    right.move_ship(5.0, 10.0, true);
    assert_eq!(left.x(), PlayerShip::MIN_X);
    assert_eq!(right.x(), PlayerShip::MAX_X);
    assert!(collision_resolver::is_inside_playfield(left.hit_box()));
    assert!(collision_resolver::is_inside_playfield(right.hit_box()));
}

#[test]
fn move_does_nothing_while_waiting_to_respawn() {
    let mut ship = PlayerShip::new(3, 0);
    ship.destroy(&mut GameEvents::new());
    ship.move_ship(1.0, 1.0, false);
    assert_eq!(ship.x(), playfield::CENTER_X);
}

#[test]
fn apply_hit_steps_through_the_damage_tiers_then_destroys() {
    let mut ship = PlayerShip::new(3, 0);
    let mut events = GameEvents::new();
    let first = ship.apply_hit(&mut events);
    let tier_after_first = ship.damage_tier();
    ship.invulnerable_time = 0.0;
    let second = ship.apply_hit(&mut events);
    let tier_after_second = ship.damage_tier();
    ship.invulnerable_time = 0.0;
    let third = ship.apply_hit(&mut events);
    assert_eq!(first, PlayerHitResult::Damaged);
    assert_eq!(tier_after_first, 1);
    assert_eq!(second, PlayerHitResult::Damaged);
    assert_eq!(tier_after_second, 2);
    assert_eq!(third, PlayerHitResult::Destroyed);
    assert_eq!(ship.lives(), 2);
    assert!(!ship.is_present());
    assert_eq!(events.count_of(GameEventKind::PlayerHit), 2);
    assert_eq!(events.count_of(GameEventKind::PlayerDestroyed), 1);
}

#[test]
fn apply_hit_is_ignored_during_the_hit_invulnerability_window() {
    let mut ship = PlayerShip::new(3, 0);
    let mut events = GameEvents::new();
    ship.apply_hit(&mut events);
    let during = ship.apply_hit(&mut events);
    ship.update(PlayerShip::HIT_INVULNERABILITY + 0.001, &mut events);
    let after = ship.apply_hit(&mut events);
    assert_eq!(during, PlayerHitResult::Ignored);
    assert_eq!(after, PlayerHitResult::Damaged);
    assert_eq!(ship.hull(), 1);
}

#[test]
fn apply_hit_uses_the_shield_first() {
    let mut ship = PlayerShip::new(3, 0);
    ship.shield_strength = 2;
    let mut events = GameEvents::new();
    let result = ship.apply_hit(&mut events);
    assert_eq!(result, PlayerHitResult::Absorbed);
    assert_eq!(ship.shield_strength(), 1);
    assert_eq!(ship.hull(), PlayerShip::MAX_HULL);
    assert_eq!(ship.invulnerable_time(), PlayerShip::SHIELD_INVULNERABILITY);
    assert_eq!(collect(&events, GameEventKind::ShieldAbsorbed)[0].value, 1);
}

#[test]
fn respawn_happens_after_the_delay_with_the_invulnerability_window() {
    let mut ship = PlayerShip::new(2, 0);
    let mut events = GameEvents::new();
    ship.move_ship(1.0, 1.0, false);
    ship.destroy(&mut events);
    ship.update(PlayerShip::RESPAWN_DELAY - 0.01, &mut events);
    let present_early = ship.is_present();
    ship.update(0.02, &mut events);
    assert!(!present_early);
    assert!(ship.is_present());
    assert_eq!(ship.x(), playfield::CENTER_X);
    assert_eq!(ship.hull(), PlayerShip::MAX_HULL);
    assert!(ship.is_invulnerable());
    assert_eq!(ship.invulnerable_time(), PlayerShip::RESPAWN_INVULNERABILITY);
    assert!(events.contains(GameEventKind::PlayerRespawned));
}

#[test]
fn the_respawn_invulnerability_window_ignores_hits_until_it_ends() {
    let mut ship = PlayerShip::new(2, 0);
    let mut events = GameEvents::new();
    ship.destroy(&mut events);
    ship.update(PlayerShip::RESPAWN_DELAY + 0.001, &mut events);
    ship.update(PlayerShip::RESPAWN_INVULNERABILITY - 0.1, &mut events);
    let during = ship.apply_hit(&mut events);
    ship.update(0.2, &mut events);
    let after = ship.apply_hit(&mut events);
    assert_eq!(during, PlayerHitResult::Ignored);
    assert_eq!(after, PlayerHitResult::Damaged);
}

#[test]
fn no_respawn_after_the_last_life() {
    let mut ship = PlayerShip::new(1, 0);
    let mut events = GameEvents::new();
    ship.destroy(&mut events);
    ship.update(10.0, &mut events);
    assert_eq!(ship.lives(), 0);
    assert!(!ship.is_present());
}

#[test]
fn destroy_ignores_shield_and_invulnerability() {
    let mut ship = PlayerShip::new(3, 0);
    ship.shield_strength = 3;
    ship.invulnerable_time = 5.0;
    let destroyed = ship.destroy(&mut GameEvents::new());
    assert!(destroyed);
    assert_eq!(ship.lives(), 2);
    assert_eq!(ship.shield_strength(), 0);
}

#[test]
fn destroy_does_nothing_while_already_destroyed() {
    let mut ship = PlayerShip::new(3, 0);
    ship.destroy(&mut GameEvents::new());
    let again = ship.destroy(&mut GameEvents::new());
    assert!(!again);
    assert_eq!(ship.lives(), 2);
}

#[test]
fn can_fire_waits_for_the_cooldown() {
    let mut ship = PlayerShip::new(3, 0);
    ship.fire_cooldown = PlayerShip::FIRE_INTERVAL;
    let before = ship.can_fire();
    ship.update(PlayerShip::FIRE_INTERVAL, &mut GameEvents::new());
    assert!(!before);
    assert!(ship.can_fire());
}

#[test]
fn starting_bombs_are_capped_at_three() {
    assert_eq!(PlayerShip::new(3, 7).bombs(), PlayerShip::MAX_BOMBS);
}

#[test]
fn count_down_snaps_floating_point_residue_to_zero() {
    let mut value = PlayerShip::RAPID_FIRE_INTERVAL;
    for _ in 0..9 {
        value = PlayerShip::count_down(value, 1.0 / 60.0);
    }
    assert_eq!(value, 0.0);
}

#[test]
fn count_down_never_goes_negative() {
    assert_eq!(PlayerShip::count_down(0.01, 1.0), 0.0);
}

#[test]
fn the_ship_limits_match_the_design() {
    assert_eq!((PlayerShip::MIN_X, PlayerShip::MAX_X), (56.0, 1224.0));
    assert_eq!(PlayerShip::LINE_Y - (PlayerShip::HEIGHT / 2.0), 636.0);
    assert_eq!((PlayerShip::FIRE_INTERVAL, PlayerShip::RAPID_FIRE_INTERVAL), (0.30, 0.15));
    assert_eq!((PlayerShip::MAX_LIVES, PlayerShip::MAX_BOMBS, PlayerShip::MAX_SHIELD), (9, 3, 3));
}

#[test]
fn a_destroyed_ship_shows_the_last_damage_tier() {
    let mut ship = PlayerShip::new(1, 0);
    ship.destroy(&mut GameEvents::new());
    assert_eq!(ship.hull(), 0);
    assert_eq!(ship.damage_tier(), 2);
}
