//! Tests of [`crate::FormationController`]: placing a formation, its roles and colours, its march
//! and drops.

use std::collections::HashSet;

use super::support::{assert_near, collect, formation, layout_full};
use crate::{
    difficulty_table, playfield, wave_script, Difficulty, EnemyColour, EnemyRole, FormationController, GameEventKind,
    GameEvents,
};

fn pilot_formation(sector: i32, wave: i32) -> FormationController {
    formation(wave_script::layout_for(sector, wave), Difficulty::Pilot)
}

fn step_until_first_drop(formation: &mut FormationController, events: &mut GameEvents) -> i32 {
    let mut steps = 0;
    while formation.drop_count() == 0 {
        formation.step(events);
        steps += 1;
        assert!(steps <= 10_000, "no drop");
    }
    steps
}

#[test]
fn constructor_centres_a_normal_formation() {
    let formation = pilot_formation(1, 4);
    assert_eq!(formation.groups().len(), 1);
    assert_eq!(formation.groups()[0].origin_x(), 640 - (5 * 72));
    assert_eq!(formation.groups()[0].origin_y(), 156);
    assert_eq!(formation.groups()[0].direction(), 1);
    assert_eq!(formation.total_count(), 55);
    assert_eq!(formation.alive_count(), 55);
    assert_eq!(formation.enemies()[0].x(), 280.0);
    assert_eq!(formation.enemies()[0].y(), 156.0);
    assert_eq!(formation.enemies()[54].x(), 1000.0);
    assert_eq!(formation.enemies()[54].y(), f64::from(156 + (4 * 56)));
}

#[test]
fn constructor_assigns_roles_and_colours_by_row() {
    let formation = pilot_formation(2, 2);
    let enemies = formation.enemies();
    assert!(enemies.iter().filter(|e| e.row() == 0).all(|e| e.role() == EnemyRole::Shooter && e.colour() == EnemyColour::Red));
    assert!(enemies.iter().filter(|e| e.row() == 1).all(|e| e.role() == EnemyRole::Diver && e.colour() == EnemyColour::Green));
    assert!(enemies.iter().filter(|e| e.row() == 4).all(|e| e.role() == EnemyRole::Grunt && e.colour() == EnemyColour::Black));
    let ids: HashSet<i32> = enemies.iter().map(|e| e.id()).collect();
    assert_eq!(ids.len() as i32, formation.total_count());
}

#[test]
fn constructor_splits_design_five_into_two_mirrored_groups() {
    let formation = pilot_formation(5, 6);
    let groups = formation.groups();
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0].first_column(), 0);
    assert_eq!(groups[0].last_column(), 5);
    assert_eq!(groups[1].first_column(), 6);
    assert_eq!(groups[1].last_column(), 10);
    assert_eq!(groups[0].direction(), -1);
    assert_eq!(groups[1].direction(), 1);
    assert!(groups[0].max_x() < groups[1].min_x());
    assert_eq!(groups[0].origin_x(), 146);
    assert_eq!(groups[1].origin_x(), 810);
}

#[test]
fn formation_never_leaves_its_bounds_and_each_edge_hit_drops_exactly_one_row() {
    for level in difficulty_table::LEVELS {
        for sector in 1..=6 {
            for wave in 1..=6 {
                let mut formation = formation(wave_script::layout_for(sector, wave), level);
                let mut events = GameEvents::new();
                let drop = difficulty_table::for_level(level).drop_height;
                let mut violations = Vec::new();
                for step in 0..600 {
                    let before: Vec<(i32, i32, i32)> =
                        formation.groups().iter().map(|g| (g.origin_x(), g.origin_y(), g.direction())).collect();
                    events.clear();
                    formation.step(&mut events);
                    for (i, previous) in before.iter().enumerate() {
                        let group = &formation.groups()[i];
                        let Some((left, right)) = formation.try_get_extents(i) else {
                            continue;
                        };
                        if left < f64::from(group.min_x())
                            || right > f64::from(group.max_x())
                            || left < playfield::SIDE_MARGIN
                            || right > playfield::WIDTH - playfield::SIDE_MARGIN
                        {
                            violations.push(format!("step {step} group {i} out of bounds: {left}..{right}"));
                        }
                        let dy = group.origin_y() - previous.1;
                        let dx = group.origin_x() - previous.0;
                        let dropped = dy != 0;
                        if dropped && (dy != drop || dx != 0 || group.direction() != -previous.2) {
                            violations.push(format!("step {step} group {i} bad drop dy={dy} dx={dx}"));
                        }
                        if !dropped && (dx.abs() != FormationController::STEP_X || group.direction() != previous.2) {
                            violations.push(format!("step {step} group {i} bad sideways step dx={dx}"));
                        }
                    }
                    let drops = formation.groups().iter().zip(&before).filter(|(g, b)| g.origin_y() != b.1).count();
                    if events.count_of(GameEventKind::FormationDropped) != drops {
                        violations.push(format!(
                            "step {step} drop events {} != {drops}",
                            events.count_of(GameEventKind::FormationDropped)
                        ));
                    }
                }
                assert!(violations.is_empty(), "{level:?} sector {sector} wave {wave}: {violations:?}");
                assert!(formation.drop_count() > 0, "{level:?} sector {sector} wave {wave}");
            }
        }
    }
}

#[test]
fn a_drop_is_followed_by_a_sideways_step_in_the_new_direction() {
    let mut formation = pilot_formation(1, 6);
    let mut events = GameEvents::new();
    step_until_first_drop(&mut formation, &mut events);
    let x = formation.groups()[0].origin_x();
    formation.step(&mut events);
    let group = &formation.groups()[0];
    assert_eq!(group.origin_x(), x + (group.direction() * FormationController::STEP_X));
    assert_eq!(formation.drop_count(), 1);
}

#[test]
fn dead_edge_columns_let_the_formation_travel_further() {
    let mut full = pilot_formation(1, 6);
    let mut thinned = pilot_formation(1, 6);
    for enemy in thinned.enemies.iter_mut() {
        if enemy.column == 10 {
            enemy.health = 0;
        }
    }
    let full_steps = step_until_first_drop(&mut full, &mut GameEvents::new());
    let thinned_steps = step_until_first_drop(&mut thinned, &mut GameEvents::new());
    assert!(thinned_steps > full_steps);
}

#[test]
fn interval_for_never_increases_as_enemies_die() {
    let intervals: Vec<f64> = (1..=55).rev().map(|alive| FormationController::interval_for(alive, 55, 0.5)).collect();
    assert_eq!(intervals[0], 0.5);
    assert_eq!(*intervals.last().expect("intervals"), FormationController::MIN_STEP_INTERVAL);
    assert!(intervals.windows(2).all(|pair| pair[1] < pair[0]));
}

#[test]
fn current_interval_speeds_up_as_the_formation_thins() {
    let mut formation = pilot_formation(1, 1);
    let mut readings = vec![formation.current_interval()];
    for index in 0..formation.enemies().len() {
        formation.enemies[index].health = 0;
        if formation.alive_count() > 0 {
            readings.push(formation.current_interval());
        }
    }
    assert!(readings.windows(2).all(|pair| pair[1] < pair[0]));
}

#[test]
fn base_interval_is_faster_on_later_waves_and_loops() {
    assert_near(pilot_formation(1, 1).base_interval(), 0.5, 1e-9);
    assert_near(pilot_formation(1, 6).base_interval(), 0.5 * 0.85, 1e-9);
    assert_near(pilot_formation(6, 1).base_interval(), 0.5 * 0.85, 1e-9);
}

#[test]
fn update_takes_one_step_per_elapsed_interval() {
    let mut formation = pilot_formation(1, 1);
    let mut events = GameEvents::new();
    let interval = formation.current_interval();
    formation.update(interval * 3.5, &mut events);
    assert_eq!(formation.step_count() + formation.drop_count(), 3);
    assert_eq!(events.count_of(GameEventKind::FormationStepped) as i32, formation.step_count());
}

#[test]
fn formation_stepped_cycles_four_march_notes() {
    let mut formation = pilot_formation(1, 1);
    let mut events = GameEvents::new();
    let mut notes = Vec::new();
    for _ in 0..6 {
        events.clear();
        formation.step(&mut events);
        notes.extend(collect(&events, GameEventKind::FormationStepped).iter().map(|e| e.value));
    }
    assert_eq!(notes, vec![0, 1, 2, 3, 0, 1]);
}

#[test]
fn has_landed_when_the_lowest_row_reaches_the_landing_line_and_reset_height_undoes_it() {
    let mut formation = pilot_formation(1, 1);
    formation.groups[0].origin_y = (FormationController::LANDING_LINE - (3.0 * 56.0) - 20.0) as i32;
    formation.place_in_formation();
    let landed = formation.has_landed();
    formation.reset_height();
    assert!(landed);
    assert!(!formation.has_landed());
    assert_eq!(formation.groups()[0].origin_y(), formation.start_y());
    assert_eq!(formation.enemies()[0].y(), f64::from(formation.start_y()));
}

#[test]
fn home_x_and_home_y_follow_the_group_origin() {
    let mut formation = pilot_formation(1, 1);
    let index = formation.enemies().iter().position(|e| e.column() == 3 && e.row() == 2).expect("enemy");
    formation.groups[0].origin_x += 12;
    formation.groups[0].origin_y += 20;
    let enemy = &formation.enemies()[index];
    assert_eq!(formation.home_x(enemy), formation.groups()[0].origin_x() + (3 * 72));
    assert_eq!(formation.home_y(enemy), formation.groups()[0].origin_y() + (2 * 56));
}

#[test]
fn a_split_wave_keeps_each_group_in_its_half() {
    let mut formation = formation(layout_full("MSHDG", 11, 5, 2, true, 132), Difficulty::Legend);
    let mut events = GameEvents::new();
    for _ in 0..2000 {
        formation.step(&mut events);
        let (left_a, right_a) = formation.try_get_extents(0).expect("group A alive");
        let (left_b, right_b) = formation.try_get_extents(1).expect("group B alive");
        assert!(left_a >= 24.0 && right_a <= 628.0, "{left_a}..{right_a}");
        assert!(left_b >= 652.0 && right_b <= 1256.0, "{left_b}..{right_b}");
    }
}

#[test]
fn lowest_formation_bottom_ignores_divers_and_the_dead() {
    let mut formation = pilot_formation(1, 1);
    let start_bottom = formation.lowest_formation_bottom();
    assert_eq!(start_bottom, f64::from(120 + (3 * 56)) + 20.0);
    for enemy in formation.enemies.iter_mut() {
        if enemy.row == 3 {
            enemy.health = 0;
        }
    }
    assert_eq!(formation.lowest_formation_bottom(), f64::from(120 + (2 * 56)) + 20.0);
    for enemy in formation.enemies.iter_mut() {
        enemy.health = 0;
    }
    assert_eq!(formation.lowest_formation_bottom(), 0.0);
}
