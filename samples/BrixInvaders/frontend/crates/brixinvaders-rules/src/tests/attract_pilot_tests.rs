//! The desktop `AttractPilotTests`. (Its `Decide_rejects_null` has no counterpart: a Rust
//! reference cannot be null.)

use super::support::{assert_near, clear_waves_until_boss, default_simulation, simulation, step_until, DT};
use crate::{AttractPilot, BossState, Difficulty, PlayerShip};

#[test]
fn decide_dodges_a_bolt_falling_onto_the_ship() {
    let mut simulation = default_simulation();
    let id = simulation.next_id();
    let (x, y) = (simulation.player().x(), simulation.player().y());
    simulation.projectiles.add_enemy_bolt(id, x + 10.0, y - 150.0, 0.0, 300.0);
    assert_eq!(AttractPilot::new().decide(&simulation).move_axis(), -1.0);
}

#[test]
fn decide_dodges_away_from_the_wall_when_cornered() {
    let mut simulation = default_simulation();
    simulation.player.x = PlayerShip::MIN_X;
    let id = simulation.next_id();
    let y = simulation.player().y();
    simulation.projectiles.add_enemy_bolt(id, PlayerShip::MIN_X + 10.0, y - 150.0, 0.0, 300.0);
    assert_eq!(AttractPilot::new().decide(&simulation).move_axis(), 1.0);
}

#[test]
fn decide_ignores_a_bolt_that_will_miss() {
    let mut simulation = default_simulation();
    let id = simulation.next_id();
    let (x, y) = (simulation.player().x(), simulation.player().y());
    simulation.projectiles.add_enemy_bolt(id, x + 300.0, y - 150.0, 0.0, 300.0);
    assert_eq!(AttractPilot::try_find_threat(&simulation), None);
}

#[test]
fn decide_predicts_an_aimed_bolt() {
    let mut simulation = default_simulation();
    let id = simulation.next_id();
    let (x, y) = (simulation.player().x(), simulation.player().y());
    simulation.projectiles.add_enemy_bolt(id, x - 100.0, y - 150.0, 200.0, 300.0);
    let found = AttractPilot::try_find_threat(&simulation).expect("a threat");
    assert_near(found, simulation.player().x(), 1e-9);
}

#[test]
fn decide_lines_up_under_the_nearest_enemy_and_fires_when_aligned() {
    let mut simulation = default_simulation();
    let player_x = simulation.player().x();
    let mut nearest_x = f64::MAX;
    for enemy in simulation.enemies() {
        if (enemy.x() - player_x).abs() < (nearest_x - player_x).abs() {
            nearest_x = enemy.x();
        }
    }
    let pilot = AttractPilot::new();
    simulation.player.x = nearest_x + 30.0;
    let far = pilot.decide(&simulation);
    simulation.player.x = nearest_x + 5.0;
    let close = pilot.decide(&simulation);
    assert!(far.move_axis() < 0.0);
    assert!(!far.fire());
    assert!(close.fire());
    assert!(!close.bomb());
}

#[test]
fn decide_does_nothing_while_the_ship_is_away() {
    let mut simulation = default_simulation();
    simulation.player.destroy(&mut simulation.events);
    assert!(!AttractPilot::new().decide(&simulation).has_any_input());
}

#[test]
fn decide_targets_an_unarmoured_boss_section() {
    let mut simulation = default_simulation();
    clear_waves_until_boss(&mut simulation);
    step_until(&mut simulation, |s| s.boss().is_some_and(|boss| boss.state() == BossState::Fighting));
    let x = AttractPilot::try_find_target(&simulation).expect("a target");
    let boss = simulation.boss().expect("the boss");
    let section_xs: Vec<f64> = boss.sections().iter().skip(1).map(|section| boss.box_of(section).center_x).collect();
    assert!(section_xs.contains(&x), "{x} not in {section_xs:?}");
}

#[test]
fn the_pilot_plays_a_convincing_demo_wave() {
    let mut simulation = simulation(Difficulty::Cadet, 1, 2026);
    let pilot = AttractPilot::new();
    for _ in 0..60 * 45 {
        if simulation.is_game_over() {
            break;
        }
        let input = pilot.decide(&simulation);
        simulation.step(DT, input);
    }
    assert!(!simulation.is_game_over());
    assert!(simulation.score() > 500, "score {}", simulation.score());
}

// Added.

#[test]
fn with_nothing_to_do_the_pilot_heads_home_to_the_centre() {
    let mut simulation = default_simulation();
    simulation.force_wave_cleared();
    simulation.player.x = 300.0;
    let input = AttractPilot::new().decide(&simulation);
    assert_eq!(input.move_axis(), 1.0);
    assert!(!input.fire());
    simulation.player.x = 641.0;
    assert_eq!(AttractPilot::new().decide(&simulation).move_axis(), 0.0);
}
