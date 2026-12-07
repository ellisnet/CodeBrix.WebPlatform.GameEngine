//! Tests of [`crate::Projectiles`]: moving, culling and counting misses.

use std::f64::consts::PI;

use super::support::{assert_near, DT};
use crate::{playfield, GameEventKind, GameEvents, Projectile, Projectiles};

#[test]
fn update_moves_projectiles_by_their_velocity() {
    let mut projectiles = Projectiles::new();
    projectiles.add_player_bolt(1, 100.0, 600.0, 0.0, -900.0, false);
    projectiles.update(0.1, 0.0, 0.0, &mut GameEvents::new());
    let bolt = &projectiles.player_bolts()[0];
    assert_near(bolt.y(), 510.0, 1e-9);
    assert_near(bolt.age(), 0.1, 1e-12);
}

#[test]
fn update_counts_a_bolt_leaving_the_top_without_a_hit_as_a_miss() {
    let mut projectiles = Projectiles::new();
    projectiles.add_player_bolt(1, 100.0, 10.0, 0.0, -900.0, false);
    let misses = projectiles.update(0.1, 0.0, 0.0, &mut GameEvents::new());
    assert_eq!(misses, 1);
    assert!(projectiles.player_bolts().is_empty());
}

#[test]
fn update_does_not_count_a_piercing_bolt_that_hit_something_as_a_miss() {
    let mut projectiles = Projectiles::new();
    projectiles.add_player_bolt(1, 100.0, 10.0, 0.0, -900.0, true).record_hit(77);
    let misses = projectiles.update(0.1, 0.0, 0.0, &mut GameEvents::new());
    assert_eq!(misses, 0);
    assert!(projectiles.player_bolts().is_empty());
}

#[test]
fn update_culls_enemy_bolts_below_the_playfield() {
    let mut projectiles = Projectiles::new();
    projectiles.add_enemy_bolt(1, 100.0, playfield::HEIGHT + 40.0, 0.0, 300.0);
    projectiles.add_enemy_bolt(2, 100.0, 400.0, 0.0, 300.0);
    projectiles.update(0.01, 0.0, 0.0, &mut GameEvents::new());
    assert_eq!(projectiles.enemy_bolts().len(), 1);
    assert_eq!(projectiles.enemy_bolts()[0].id(), 2);
}

#[test]
fn steer_turns_at_most_the_turn_rate_and_keeps_the_speed() {
    let mut projectiles = Projectiles::new();
    let missile = projectiles.add_missile(1, 640.0, 100.0, 220.0);
    let before = missile.heading();
    Projectiles::steer(missile, 0.1, 0.0, 100.0);
    assert_near(Projectiles::normalize_angle(missile.heading() - before).abs(), Projectiles::MISSILE_TURN_RATE * 0.1, 1e-9);
    assert_near(((missile.vx() * missile.vx()) + (missile.vy() * missile.vy())).sqrt(), 220.0, 1e-9);
}

#[test]
fn steer_locks_on_when_the_target_is_within_one_turn() {
    let mut projectiles = Projectiles::new();
    let missile = projectiles.add_missile(1, 640.0, 100.0, 220.0);
    Projectiles::steer(missile, 0.1, 641.0, 600.0);
    assert_near(missile.heading(), 500.0_f64.atan2(1.0), 1e-9);
}

#[test]
fn missiles_expire_after_their_lifetime() {
    let mut projectiles = Projectiles::new();
    projectiles.add_missile(1, 640.0, 100.0, 1.0);
    let mut events = GameEvents::new();
    let mut expired = 0;
    for _ in 0..60 * 7 {
        events.clear();
        projectiles.update(DT, 640.0, 90.0, &mut events);
        expired += events.count_of(GameEventKind::MissileExpired);
    }
    assert_eq!(expired, 1);
    assert!(projectiles.missiles().is_empty());
}

#[test]
fn normalize_angle_wraps_into_minus_pi_to_pi() {
    for (angle, expected) in [(4.0, 4.0 - (2.0 * PI)), (-4.0, -4.0 + (2.0 * PI)), (PI, PI), (-PI, PI), (0.5, 0.5)] {
        assert_near(Projectiles::normalize_angle(angle), expected, 1e-12);
    }
}

#[test]
fn clear_enemy_fire_removes_bolts_and_missiles_but_not_player_bolts() {
    let mut projectiles = Projectiles::new();
    projectiles.add_enemy_bolt(1, 0.0, 0.0, 0.0, 1.0);
    projectiles.add_missile(2, 0.0, 0.0, 1.0);
    projectiles.add_player_bolt(3, 0.0, 0.0, 0.0, -1.0, false);
    let removed = projectiles.clear_enemy_fire();
    assert_eq!(removed, 2);
    assert!(projectiles.enemy_bolts().is_empty());
    assert!(projectiles.missiles().is_empty());
    assert_eq!(projectiles.player_bolts().len(), 1);
}

#[test]
fn box_depends_on_the_kind() {
    let mut projectiles = Projectiles::new();
    let player = projectiles.add_player_bolt(1, 0.0, 0.0, 0.0, -1.0, false).hit_box();
    let enemy = projectiles.add_enemy_bolt(2, 0.0, 0.0, 0.0, 1.0).hit_box();
    let missile = projectiles.add_missile(3, 0.0, 0.0, 1.0).hit_box();
    assert_eq!(player.height(), Projectile::PLAYER_BOLT_HEIGHT);
    assert_eq!(enemy.height(), Projectile::ENEMY_BOLT_HEIGHT);
    assert_eq!(missile.width(), Projectile::MISSILE_SIZE);
}

#[test]
fn a_bolt_records_each_target_once() {
    let mut projectiles = Projectiles::new();
    let bolt = projectiles.add_player_bolt(1, 0.0, 300.0, 0.0, -1.0, true);
    assert!(!bolt.has_hit());
    bolt.record_hit(5);
    bolt.record_hit(5);
    assert!(bolt.has_hit());
    assert!(bolt.has_hit_target(5));
    assert!(!bolt.has_hit_target(6));
    assert!(bolt.is_piercing());
}

#[test]
fn missiles_and_bolts_leaving_the_sides_are_culled_past_the_margin() {
    let mut projectiles = Projectiles::new();
    projectiles.add_enemy_bolt(1, -Projectiles::CULL_MARGIN - 5.0, 300.0, -10.0, 0.0);
    projectiles.add_enemy_bolt(2, -Projectiles::CULL_MARGIN + 5.0, 300.0, 0.0, 0.0);
    projectiles.update(DT, 0.0, 0.0, &mut GameEvents::new());
    assert_eq!(projectiles.enemy_bolts().iter().map(Projectile::id).collect::<Vec<_>>(), vec![2]);
}
