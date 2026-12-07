//! Tests of [`crate::PowerUpSystem`]: drops, weights, timers and collecting power-ups.

use std::collections::BTreeMap;

use super::support::{assert_near, DT};
use crate::{GameEventKind, GameEvents, GameRandom, PlayerShip, PowerUpKind, PowerUpSystem, Scoring};

struct Rig {
    system: PowerUpSystem,
    player: PlayerShip,
    scoring: Scoring,
    events: GameEvents,
}

impl Rig {
    fn new() -> Self {
        Self { system: PowerUpSystem::new(), player: PlayerShip::new(3, 0), scoring: Scoring::new(150), events: GameEvents::new() }
    }

    fn apply(&mut self, kind: PowerUpKind) {
        self.system.apply(kind, &mut self.player, &mut self.scoring, &mut self.events);
    }
}

#[test]
fn duration_of_pins_the_timed_power_ups() {
    for (kind, seconds) in [
        (PowerUpKind::SpreadShot, 12.0),
        (PowerUpKind::RapidFire, 12.0),
        (PowerUpKind::PiercingLaser, 10.0),
        (PowerUpKind::SpeedBoost, 10.0),
        (PowerUpKind::ShieldBubble, 0.0),
        (PowerUpKind::ExtraLife, 0.0),
        (PowerUpKind::Bomb, 0.0),
    ] {
        assert_eq!(PowerUpSystem::duration_of(kind), seconds, "{kind:?}");
        assert_eq!(PowerUpSystem::is_timed(kind), seconds > 0.0, "{kind:?}");
    }
}

#[test]
fn weight_of_adds_up_to_one_hundred() {
    assert_eq!(PowerUpKind::ALL.iter().map(|kind| PowerUpSystem::weight_of(*kind)).sum::<i32>(), 100);
}

#[test]
fn apply_starts_a_timer() {
    let mut rig = Rig::new();
    rig.apply(PowerUpKind::RapidFire);
    assert!(rig.system.is_active(PowerUpKind::RapidFire));
    assert_eq!(rig.system.time_left(PowerUpKind::RapidFire), 12.0);
}

#[test]
fn collecting_an_active_timed_power_up_refreshes_it_instead_of_adding() {
    let mut rig = Rig::new();
    rig.apply(PowerUpKind::SpreadShot);
    rig.system.update(5.0, &mut rig.events);
    rig.apply(PowerUpKind::SpreadShot);
    assert_eq!(rig.system.time_left(PowerUpKind::SpreadShot), 12.0);
}

#[test]
fn different_timed_power_ups_run_together() {
    let mut rig = Rig::new();
    rig.apply(PowerUpKind::SpreadShot);
    rig.apply(PowerUpKind::PiercingLaser);
    rig.system.update(1.0, &mut rig.events);
    let kinds: Vec<PowerUpKind> = rig.system.active_timers().iter().map(|(kind, _)| *kind).collect();
    assert_eq!(kinds, vec![PowerUpKind::SpreadShot, PowerUpKind::PiercingLaser]);
    assert_near(rig.system.time_left(PowerUpKind::SpreadShot), 11.0, 1e-9);
    assert_near(rig.system.time_left(PowerUpKind::PiercingLaser), 9.0, 1e-9);
}

#[test]
fn timers_expire_once_with_an_event() {
    let mut rig = Rig::new();
    rig.apply(PowerUpKind::SpeedBoost);
    let mut expired = 0;
    for _ in 0..60 * 12 {
        rig.events.clear();
        rig.system.update(DT, &mut rig.events);
        expired += rig.events.count_of(GameEventKind::PowerUpExpired);
    }
    assert_eq!(expired, 1);
    assert!(!rig.system.is_active(PowerUpKind::SpeedBoost));
}

#[test]
fn shield_stacks_to_three_then_pays_a_bonus() {
    let mut rig = Rig::new();
    for _ in 0..4 {
        rig.apply(PowerUpKind::ShieldBubble);
    }
    assert_eq!(rig.player.shield_strength(), 3);
    assert_eq!(rig.scoring.score(), i64::from(PowerUpSystem::SURPLUS_SHIELD_BONUS * 150 / 100));
}

#[test]
fn extra_lives_stack_to_nine_then_pay_a_bonus() {
    let mut rig = Rig::new();
    for _ in 0..7 {
        rig.apply(PowerUpKind::ExtraLife);
    }
    assert_eq!(rig.player.lives(), PlayerShip::MAX_LIVES);
    assert_eq!(rig.scoring.score(), i64::from(PowerUpSystem::SURPLUS_LIFE_BONUS * 150 / 100));
    assert_eq!(rig.events.count_of(GameEventKind::BonusAwarded), 1);
}

#[test]
fn bombs_stack_to_three_then_pay_a_bonus() {
    let mut rig = Rig::new();
    for _ in 0..5 {
        rig.apply(PowerUpKind::Bomb);
    }
    assert_eq!(rig.player.bombs(), PlayerShip::MAX_BOMBS);
    assert_eq!(rig.scoring.score(), i64::from(2 * PowerUpSystem::SURPLUS_BOMB_BONUS * 150 / 100));
}

#[test]
fn drops_drift_down_and_time_out() {
    let mut rig = Rig::new();
    rig.system.spawn(PowerUpKind::RapidFire, 100.0, 100.0, 1, &mut rig.events);
    let mut lost = 0;
    rig.system.update(1.0, &mut rig.events);
    let y_after_one_second = rig.system.drops()[0].y();
    for _ in 0..60 * 8 {
        rig.events.clear();
        rig.system.update(DT, &mut rig.events);
        lost += rig.events.count_of(GameEventKind::PowerUpLost);
    }
    assert_eq!(y_after_one_second, 100.0 + PowerUpSystem::DRIFT_SPEED);
    assert_eq!(lost, 1);
    assert!(rig.system.drops().is_empty());
}

#[test]
fn collect_touching_applies_and_reports_only_touching_drops() {
    let mut rig = Rig::new();
    let (x, y) = (rig.player.x(), rig.player.y());
    rig.system.spawn(PowerUpKind::Bomb, x, y, 1, &mut rig.events);
    rig.system.spawn(PowerUpKind::Bomb, x + 300.0, y, 2, &mut rig.events);
    rig.system.collect_touching(&mut rig.player, &mut rig.scoring, &mut rig.events);
    assert_eq!(rig.player.bombs(), 1);
    assert_eq!(rig.system.drops().len(), 1);
    assert_eq!(rig.system.drops()[0].id(), 2);
    assert_eq!(rig.events.count_of(GameEventKind::PowerUpCollected), 1);
}

#[test]
fn collect_touching_ignores_an_absent_ship() {
    let mut rig = Rig::new();
    let (x, y) = (rig.player.x(), rig.player.y());
    rig.system.spawn(PowerUpKind::Bomb, x, y, 1, &mut rig.events);
    rig.player.destroy(&mut rig.events);
    rig.system.collect_touching(&mut rig.player, &mut rig.scoring, &mut rig.events);
    assert_eq!(rig.system.drops().len(), 1);
}

#[test]
fn try_drop_respects_the_chance() {
    let mut rig = Rig::new();
    let mut random = GameRandom::new(4);
    let never: Vec<bool> =
        (0..200).map(|i| rig.system.try_drop(0.0, 0.0, 0.0, &mut random, i, &mut rig.events).is_some()).collect();
    let always = rig.system.try_drop(0.0, 0.0, 100.0, &mut random, 999, &mut rig.events).is_some();
    assert!(never.iter().all(|dropped| !dropped));
    assert!(always);
}

#[test]
fn choose_kind_follows_the_weights() {
    let mut random = GameRandom::new(11);
    let mut counts: BTreeMap<PowerUpKind, i32> = BTreeMap::new();
    for _ in 0..100_000 {
        *counts.entry(PowerUpSystem::choose_kind(&mut random)).or_default() += 1;
    }
    assert_eq!(counts.len(), 7);
    for (kind, count) in counts {
        assert!(
            ((f64::from(count) / 1000.0) - f64::from(PowerUpSystem::weight_of(kind))).abs() < 1.0,
            "{kind:?}: {count}"
        );
    }
}

#[test]
fn the_weights_match_the_design_table() {
    let weights: Vec<i32> = PowerUpKind::ALL.iter().map(|kind| PowerUpSystem::weight_of(*kind)).collect();
    assert_eq!(weights, vec![20, 20, 15, 15, 15, 5, 10]);
    assert_eq!((PowerUpSystem::DRIFT_SPEED, PowerUpSystem::DROP_LIFETIME), (120.0, 8.0));
}

#[test]
fn a_drop_falling_off_the_bottom_is_lost_before_it_times_out() {
    let mut rig = Rig::new();
    rig.system.spawn(PowerUpKind::Bomb, 100.0, 700.0, 1, &mut rig.events);
    rig.events.clear();
    rig.system.update(0.5, &mut rig.events);
    assert_eq!(rig.events.count_of(GameEventKind::PowerUpLost), 1);
    assert!(rig.system.drops().is_empty());
}
