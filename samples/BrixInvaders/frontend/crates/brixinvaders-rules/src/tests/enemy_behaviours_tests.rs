//! Tests of [`crate::EnemyBehaviours`]: column fire, shooters, missile carriers and divers.

use std::collections::BTreeSet;

use super::support::{assert_near, formation, layout, DT};
use crate::{
    difficulty_table, playfield, Difficulty, Enemy, EnemyBehaviours, EnemyState, FormationController, GameEventKind,
    GameEvents, GameRandom, IdSource, PlayerShip, Projectile, Projectiles,
};

struct Rig {
    formation: FormationController,
    behaviours: EnemyBehaviours,
    random: GameRandom,
    player: PlayerShip,
    projectiles: Projectiles,
    events: GameEvents,
    ids: IdSource,
}

impl Rig {
    fn new(code: &str, columns: i32) -> Self {
        Self::with(code, columns, 1, Difficulty::Pilot, 3)
    }

    fn with(code: &str, columns: i32, sector: i32, level: Difficulty, seed: i32) -> Self {
        let mut formation = formation(layout(code, columns, sector), level);
        let mut behaviours = EnemyBehaviours::new(difficulty_table::for_level(level), sector);
        let mut random = GameRandom::new(seed);
        behaviours.start_wave(&mut formation.enemies, &mut random);
        Self {
            formation,
            behaviours,
            random,
            player: PlayerShip::new(3, 0),
            projectiles: Projectiles::new(),
            events: GameEvents::new(),
            ids: IdSource::new(),
        }
    }

    fn step(&mut self) {
        self.events.clear();
        self.behaviours.update(
            DT,
            &mut self.formation,
            &self.player,
            &mut self.projectiles,
            &mut self.ids,
            &mut self.events,
            &mut self.random,
        );
    }
}

#[test]
fn dive_point_starts_at_the_slot_and_ends_beside_the_target() {
    let start = EnemyBehaviours::dive_point(0.0, 400.0, 200.0, 640.0, 1);
    let end = EnemyBehaviours::dive_point(1.0, 400.0, 200.0, 640.0, 1);
    assert_near(start.0, 400.0, 1e-9);
    assert_near(start.1, 200.0, 1e-9);
    assert_near(end.0, 800.0, 1e-9);
    assert_near(end.1, 560.0, 1e-9);
}

#[test]
fn dive_point_never_leaves_the_playfield() {
    for side in [-1, 1] {
        for target in [PlayerShip::MIN_X, 640.0, PlayerShip::MAX_X] {
            for start_x in [60.0, 640.0, 1220.0] {
                let mut t = 0.0;
                while t <= 1.0 {
                    let (x, y) = EnemyBehaviours::dive_point(t, start_x, 150.0, target, side);
                    assert!(x - (Enemy::WIDTH / 2.0) >= playfield::SIDE_MARGIN);
                    assert!(x + (Enemy::WIDTH / 2.0) <= playfield::WIDTH - playfield::SIDE_MARGIN);
                    assert!(y <= playfield::HEIGHT - playfield::SIDE_MARGIN);
                    t += 0.01;
                }
            }
        }
    }
}

#[test]
fn dive_point_swoops_low_enough_to_threaten_the_player() {
    let lowest = (0..=100)
        .map(|i| EnemyBehaviours::dive_point(f64::from(i) / 100.0, 640.0, 150.0, 640.0, 1).1)
        .fold(f64::MIN, f64::max);
    assert!(lowest + (Enemy::HEIGHT / 2.0) > PlayerShip::LINE_Y - (PlayerShip::HEIGHT / 2.0));
}

#[test]
fn shooters_fire_aimed_bolts_exactly_once_per_shooter_interval() {
    let mut rig = Rig::new("S", 1);
    rig.player.x = PlayerShip::MIN_X;
    let mut fire_times = Vec::new();
    for step in 0..60 * 20 {
        rig.step();
        if rig.projectiles.enemy_bolts().iter().any(|b| b.vx() != 0.0) {
            fire_times.push(f64::from(step) * DT);
        }
        rig.projectiles.clear();
    }
    assert!(fire_times.len() > 4);
    let interval = rig.behaviours.shooter_interval();
    for gap in fire_times.windows(2).map(|pair| pair[1] - pair[0]) {
        assert!((gap - interval).abs() <= DT + 1e-9, "gap {gap}");
    }
}

#[test]
fn shooter_bolts_lean_toward_the_player_with_a_capped_speed() {
    let mut rig = Rig::new("S", 1);
    rig.player.x = PlayerShip::MAX_X;
    for _ in 0..60 * 5 {
        if rig.projectiles.enemy_bolts().iter().any(|b| b.vx() != 0.0) {
            break;
        }
        rig.step();
    }
    let bolt = rig.projectiles.enemy_bolts().iter().find(|b| b.vx() != 0.0).expect("an aimed bolt");
    assert_eq!(bolt.vx(), EnemyBehaviours::MAX_AIMED_BOLT_VX);
}

#[test]
fn column_bolts_come_only_from_the_lowest_enemy_of_a_column() {
    let mut rig = Rig::new("GGG", 4);
    for enemy in rig.formation.enemies.iter_mut() {
        if enemy.column == 1 && enemy.row == 2 {
            enemy.health = 0;
        }
    }
    let offset = (Enemy::HEIGHT / 2.0) + (Projectile::ENEMY_BOLT_HEIGHT / 2.0);
    let bottom = rig.formation.enemies().iter().find(|e| e.row() == 2).expect("row 2").y() + offset;
    let middle = rig.formation.enemies().iter().find(|e| e.row() == 1).expect("row 1").y() + offset;
    let mut bolts = Vec::new();
    for _ in 0..60 * 60 {
        rig.step();
        bolts.extend(rig.projectiles.enemy_bolts().iter().map(|b| (b.x(), b.y())));
        rig.projectiles.clear();
    }
    let column_1 = rig.formation.enemies().iter().find(|e| e.column() == 1).expect("column 1");
    let column_1_x = f64::from(rig.formation.home_x(column_1));
    assert!(!bolts.is_empty());
    assert!(bolts.iter().filter(|b| b.0 == column_1_x).all(|b| b.1 == middle));
    assert!(bolts.iter().filter(|b| b.0 != column_1_x).all(|b| b.1 == bottom));
    let columns: BTreeSet<u64> = bolts.iter().map(|b| b.0.to_bits()).collect();
    assert_eq!(columns.len(), 4);
}

#[test]
fn enemy_bolts_never_exceed_the_on_screen_cap() {
    let mut rig = Rig::with("SSSSS", 11, 1, Difficulty::Legend, 3);
    let mut most = 0;
    for _ in 0..60 * 30 {
        rig.step();
        most = most.max(rig.projectiles.enemy_bolts().len() as i32);
    }
    assert_eq!(most, rig.behaviours.max_bolts());
}

#[test]
fn homing_missiles_never_exceed_the_cap() {
    let mut rig = Rig::with("MMM", 11, 4, Difficulty::Pilot, 3);
    let mut most = 0;
    let mut launches = 0;
    for _ in 0..60 * 30 {
        rig.step();
        let (x, y) = (rig.player.x(), rig.player.y());
        rig.projectiles.update(DT, x, y, &mut rig.events);
        launches += rig.events.count_of(GameEventKind::MissileLaunched) as i32;
        most = most.max(rig.projectiles.missiles().len() as i32);
    }
    assert!(launches > rig.behaviours.missile_cap());
    assert_eq!(most, rig.behaviours.missile_cap());
}

#[test]
fn divers_leave_swoop_and_return_to_their_slot() {
    let mut rig = Rig::new("D", 3);
    let mut diver = None;
    for _ in 0..60 * 10 {
        if diver.is_some() {
            break;
        }
        rig.step();
        if rig.events.contains(GameEventKind::DiverLaunched) {
            diver = rig.formation.enemies().iter().position(|e| e.state() == EnemyState::Diving);
        }
    }
    let diver = diver.expect("a diver launched");
    let mut states = Vec::new();
    for _ in 0..60 * 10 {
        if !states.is_empty() && rig.formation.enemies()[diver].state() == EnemyState::InFormation {
            break;
        }
        rig.step();
        states.push(rig.formation.enemies()[diver].state());
    }
    let enemy = &rig.formation.enemies()[diver];
    assert!(states.contains(&EnemyState::Diving));
    assert!(states.contains(&EnemyState::Returning));
    assert_eq!(enemy.state(), EnemyState::InFormation);
    assert_eq!(enemy.x(), f64::from(rig.formation.home_x(enemy)));
    assert_eq!(enemy.y(), f64::from(rig.formation.home_y(enemy)));
}

#[test]
fn a_diver_fires_once_per_dive() {
    let mut rig = Rig::with("D", 1, 1, Difficulty::Cadet, 3);
    let mut dive_shots = 0;
    let mut dived = false;
    for _ in 0..60 * 10 {
        if dived && rig.formation.enemies()[0].state() == EnemyState::InFormation {
            break;
        }
        rig.step();
        if rig.formation.enemies()[0].state() != EnemyState::InFormation {
            dived = true;
            dive_shots += rig.events.count_of(GameEventKind::EnemyFired);
        }
        rig.projectiles.clear();
    }
    assert!(dived);
    assert_eq!(dive_shots, 1);
}

#[test]
fn no_more_divers_than_the_cap_are_out_at_once() {
    let mut rig = Rig::with("DDD", 11, 1, Difficulty::Cadet, 3);
    let mut most = 0;
    for _ in 0..60 * 60 {
        rig.step();
        most = most.max(rig.behaviours.diving_count(&rig.formation));
    }
    assert_eq!(most, rig.behaviours.max_divers());
    assert_eq!(rig.behaviours.max_divers(), 1);
}

#[test]
fn loop_sectors_scale_intervals_speed_and_caps() {
    let first = EnemyBehaviours::new(difficulty_table::for_level(Difficulty::Pilot), 1);
    let looped = EnemyBehaviours::new(difficulty_table::for_level(Difficulty::Pilot), 6);
    assert_near(looped.column_fire_interval(), first.column_fire_interval() * 0.85, 1e-9);
    assert_near(looped.bolt_speed(), first.bolt_speed() * 1.1, 1e-9);
    assert_eq!(looped.max_bolts(), first.max_bolts() + 2);
    assert_eq!(looped.max_divers(), first.max_divers() + 1);
    assert_eq!(looped.missile_cap(), first.missile_cap() + 1);
}

#[test]
fn the_first_shots_come_after_half_to_all_of_an_interval() {
    let mut rig = Rig::with("SM", 6, 4, Difficulty::Pilot, 9);
    let shooter_interval = rig.behaviours.shooter_interval();
    let missile_interval = rig.behaviours.missile_interval();
    for enemy in rig.formation.enemies() {
        let interval = if enemy.row() == 0 { shooter_interval } else { missile_interval };
        assert!(enemy.fire_timer >= interval * 0.5 && enemy.fire_timer < interval, "{}", enemy.fire_timer);
    }
    rig.step();
    assert_eq!(rig.behaviours.column_fire_interval(), difficulty_table::for_level(Difficulty::Pilot).column_fire_interval);
}

#[test]
fn a_diver_dives_from_its_side_of_the_playfield() {
    let mut rig = Rig::new("D", 11);
    for _ in 0..60 * 10 {
        rig.step();
        if rig.events.contains(GameEventKind::DiverLaunched) {
            break;
        }
    }
    let diver = rig.formation.enemies().iter().find(|e| e.state() == EnemyState::Diving).expect("a diver");
    let expected_side = if diver.dive_start_x < playfield::CENTER_X { -1 } else { 1 };
    assert_eq!(diver.dive_side, expected_side);
    assert_eq!(diver.dive_target_x, rig.player.x());
}
