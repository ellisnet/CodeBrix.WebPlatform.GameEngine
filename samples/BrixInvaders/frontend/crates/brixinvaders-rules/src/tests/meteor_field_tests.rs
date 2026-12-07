//! Tests of [`crate::MeteorField`]: meteor showers, falling, hits and clearing.

use std::collections::HashSet;

use super::support::DT;
use crate::{GameEventKind, GameEvents, GameRandom, IdSource, Meteor, MeteorField, MeteorSize};

#[test]
fn a_shower_spawns_meteors_then_stops_a_second_before_it_ends() {
    let mut field = MeteorField::new();
    let mut events = GameEvents::new();
    let mut random = GameRandom::new(2);
    let mut ids = IdSource::new();
    let mut spawn_times = Vec::new();
    let mut seen = HashSet::new();
    let mut ended = 0;
    field.start_shower(&mut events);
    for step in 0..60 * 7 {
        events.clear();
        field.update(DT, &mut random, 1.0, &mut ids, &mut events);
        ended += events.count_of(GameEventKind::MeteorShowerEnded);
        for meteor in field.meteors() {
            if seen.insert(meteor.id()) {
                spawn_times.push(f64::from(step) * DT);
            }
        }
    }
    assert!((12..=13).contains(&spawn_times.len()), "{} meteors", spawn_times.len());
    let latest = spawn_times.iter().copied().fold(f64::MIN, f64::max);
    assert!(latest < MeteorField::SHOWER_DURATION - MeteorField::QUIET_TAIL + DT);
    assert_eq!(ended, 1);
    assert!(!field.is_shower_active());
}

#[test]
fn meteors_fall_and_are_culled_below_the_playfield() {
    let mut field = MeteorField::new();
    let mut events = GameEvents::new();
    field.start_shower(&mut events);
    field.update(DT, &mut GameRandom::new(3), 1.0, &mut IdSource::new(), &mut events);
    let y = field.meteors()[0].y();
    field.update(0.5, &mut GameRandom::new(3), 1.0, &mut IdSource::new(), &mut events);
    let fell = field.meteors()[0].y() - y;
    for _ in 0..60 * 10 {
        field.update(DT, &mut GameRandom::new(3), 1.0, &mut IdSource::new(), &mut events);
    }
    assert!(fell > 0.0);
    assert!(field.meteors().is_empty());
}

#[test]
fn big_meteors_take_two_hits() {
    let big = Meteor::new(1, MeteorSize::Big, 0.0, 0.0, 0.0, 1.0, 0.0);
    let small = Meteor::new(2, MeteorSize::Small, 0.0, 0.0, 0.0, 1.0, 0.0);
    assert_eq!(big.health(), 2);
    assert_eq!(small.health(), 1);
    assert_eq!(big.hit_box().width(), Meteor::BIG_SIZE);
    assert_eq!(small.hit_box().width(), Meteor::SMALL_SIZE);
}

#[test]
fn clear_all_removes_every_meteor() {
    let mut field = MeteorField::new();
    let mut events = GameEvents::new();
    field.start_shower(&mut events);
    field.update(2.0, &mut GameRandom::new(3), 1.0, &mut IdSource::new(), &mut events);
    let removed = field.clear_all();
    assert!(removed > 0);
    assert!(field.meteors().is_empty());
}

#[test]
fn spawned_meteors_follow_the_design_ranges() {
    let mut field = MeteorField::new();
    let mut events = GameEvents::new();
    let mut random = GameRandom::new(17);
    let mut ids = IdSource::new();
    let mut seen = HashSet::new();
    let mut checked = 0;
    for _ in 0..50 {
        field.start_shower(&mut events);
        for _ in 0..30 {
            field.update(DT, &mut random, 1.5, &mut ids, &mut events);
            for meteor in field.meteors() {
                if seen.insert(meteor.id()) {
                    checked += 1;
                    // Spawned at x 40..1240, then moved by one step in the same update.
                    assert!((39.0..1241.0).contains(&meteor.x()));
                    assert!((-60.0..60.0).contains(&meteor.vx()));
                    assert!((180.0 * 1.5..300.0 * 1.5).contains(&meteor.vy()));
                }
            }
        }
        field.clear_all();
    }
    assert!(checked > 50);
}
