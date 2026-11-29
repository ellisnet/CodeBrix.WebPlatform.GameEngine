//! The desktop `GameSimulationTests`. (Its `constructor_rejects_null` has no counterpart: a
//! Rust value cannot be null.)

use super::support::{
    advance_to_wave_active, assert_near, clear_waves_until_boss, default_simulation, make_safe, simulation, step_until,
    step_until_event, DT,
};
use crate::{
    sector_rules, wave_script, AttractPilot, Boss, BossState, Difficulty, EnemyRole, EnemyState, GameEvent, GameEventKind,
    GameEvents, GameInput, GameRandom, GameSetup, GameSimulation, MeteorField, PlayerShip, PowerUpKind,
    SectorNotCompleteError, Scoring, StagePhase,
};

fn fire() -> GameInput {
    GameInput::new(0.0, true, false)
}

fn bomb() -> GameInput {
    GameInput::new(0.0, false, true)
}

fn apply(simulation: &mut GameSimulation, kind: PowerUpKind) {
    simulation.power_ups.apply(kind, &mut simulation.player, &mut simulation.scoring, &mut simulation.events);
}

fn add_player_bolt(simulation: &mut GameSimulation, x: f64, y: f64, piercing: bool) {
    let id = simulation.next_id();
    simulation.projectiles.add_player_bolt(id, x, y, 0.0, -900.0, piercing);
}

fn add_enemy_bolt(simulation: &mut GameSimulation, x: f64, y: f64, vy: f64) {
    let id = simulation.next_id();
    simulation.projectiles.add_enemy_bolt(id, x, y, 0.0, vy);
}

fn damage_boss(simulation: &mut GameSimulation, section: usize) {
    let boss = simulation.boss.as_mut().expect("the boss");
    boss.apply_damage(section, 1, &mut simulation.events);
}

fn boss_fighting(simulation: &mut GameSimulation) -> bool {
    simulation.boss().is_some_and(|boss| boss.state() == BossState::Fighting)
}

fn single(events: &GameEvents, kind: GameEventKind) -> GameEvent {
    let found: Vec<&GameEvent> = events.iter().filter(|e| e.kind == kind).collect();
    assert_eq!(found.len(), 1, "{kind:?}");
    *found[0]
}

#[test]
fn a_new_game_starts_with_the_wave_one_intro() {
    let simulation = simulation(Difficulty::Cadet, 3, 7);
    assert_eq!(simulation.sector(), 3);
    assert_eq!(simulation.wave(), 1);
    assert_eq!(simulation.phase(), StagePhase::WaveIntro);
    assert_eq!(simulation.phase_time_left(), GameSimulation::<GameRandom>::WAVE_INTRO_DURATION);
    assert_eq!(simulation.player().lives(), 5);
    assert_eq!(simulation.player().bombs(), 2);
    assert_eq!(simulation.enemies().len(), 32);
    assert!(simulation.events().iter().any(|e| e.kind == GameEventKind::WaveStarted && e.value == 1));
    assert_eq!(simulation.features(), sector_rules::features_of(3));
}

#[test]
fn the_formation_stays_put_during_the_intro_then_starts_stepping() {
    let mut simulation = default_simulation();
    let x = simulation.enemies()[0].x();
    let intro_steps = step_until(&mut simulation, |s| s.phase() == StagePhase::WaveActive);
    let x_after_intro = simulation.enemies()[0].x();
    super::support::step_until_with(&mut simulation, |s| s.enemies()[0].x() != x, GameInput::NONE, 120);
    assert_eq!(x_after_intro, x);
    assert_near(intro_steps as f64 * DT, GameSimulation::<GameRandom>::WAVE_INTRO_DURATION, DT * 1.5);
}

#[test]
fn step_ignores_a_non_positive_step() {
    let mut simulation = default_simulation();
    simulation.step(0.0, fire());
    simulation.step(-1.0, fire());
    assert_eq!(simulation.step_count(), 0);
    assert!(simulation.projectiles().player_bolts().is_empty());
}

#[test]
fn holding_fire_sends_bolts_at_the_fire_interval() {
    let mut simulation = default_simulation();
    let mut shots = 0;
    for _ in 0..60 {
        simulation.step(DT, fire());
        shots += simulation.events().count_of(GameEventKind::PlayerFired);
    }
    assert_eq!(shots, 4);
}

#[test]
fn the_rapid_fire_doubles_the_rate() {
    let mut simulation = default_simulation();
    apply(&mut simulation, PowerUpKind::RapidFire);
    let mut shots = 0;
    for _ in 0..60 {
        simulation.step(DT, fire());
        shots += simulation.events().count_of(GameEventKind::PlayerFired);
    }
    assert_eq!(shots, 7);
}

#[test]
fn the_spread_shot_fires_a_three_bolt_fan_and_piercing_marks_the_bolts() {
    let mut simulation = default_simulation();
    apply(&mut simulation, PowerUpKind::SpreadShot);
    apply(&mut simulation, PowerUpKind::PiercingLaser);
    simulation.step(DT, fire());
    let bolts = simulation.projectiles().player_bolts();
    assert_eq!(bolts.len(), 3);
    assert!(bolts.iter().all(|b| b.is_piercing() && b.vy() < 0.0));
    let signs: Vec<i32> = bolts.iter().map(|b| if b.vx() > 1e-9 { 1 } else if b.vx() < -1e-9 { -1 } else { 0 }).collect();
    assert_eq!(signs, vec![-1, 0, 1]);
}

#[test]
fn a_bolt_destroys_an_enemy_scores_it_and_grows_the_chain() {
    let mut simulation = simulation(Difficulty::Pilot, 1, 7);
    advance_to_wave_active(&mut simulation);
    let target = simulation.enemies().iter().position(|e| e.row() == 3).expect("row 3");
    let (x, y) = (simulation.enemies()[target].x(), simulation.enemies()[target].y());
    add_player_bolt(&mut simulation, x, y + 30.0, false);
    simulation.step(DT, GameInput::NONE);
    assert!(!simulation.enemies()[target].is_alive());
    let destroyed = single(simulation.events(), GameEventKind::EnemyDestroyed);
    assert_eq!(destroyed.points, 10 * 150 / 100);
    assert_eq!(destroyed.role, EnemyRole::Grunt);
    assert_eq!(simulation.scoring().chain_count(), 1);
    assert_eq!(simulation.score(), 15);
}

#[test]
fn a_piercing_bolt_passes_through_a_whole_column() {
    let mut simulation = default_simulation();
    advance_to_wave_active(&mut simulation);
    let column: Vec<usize> =
        simulation.enemies().iter().enumerate().filter(|(_, e)| e.column() == 2).map(|(i, _)| i).collect();
    let x = simulation.enemies()[column[0]].x();
    let lowest = column.iter().map(|i| simulation.enemies()[*i].y()).fold(f64::MIN, f64::max);
    add_player_bolt(&mut simulation, x, lowest + 30.0, true);
    for _ in 0..30 {
        simulation.step(DT, GameInput::NONE);
    }
    assert!(column.iter().all(|i| !simulation.enemies()[*i].is_alive()));
    assert_eq!(simulation.scoring().chain_count() as usize, column.len());
}

#[test]
fn a_missed_bolt_breaks_the_chain() {
    let mut simulation = default_simulation();
    let mut events = GameEvents::new();
    for _ in 0..5 {
        simulation.scoring.register_hit(&mut events);
    }
    add_player_bolt(&mut simulation, 20.0, 30.0, false);
    let broken = step_until_event(&mut simulation, GameEventKind::ChainBroken, GameInput::NONE, 10);
    assert!(broken);
    assert_eq!(simulation.scoring().chain_count(), 0);
}

#[test]
fn a_shielded_enemy_needs_two_hits() {
    let mut simulation = simulation(Difficulty::Pilot, 3, 7);
    advance_to_wave_active(&mut simulation);
    let shielded = simulation.enemies().iter().position(|e| e.role() == EnemyRole::Shielded).expect("shielded");
    let (x, y) = (simulation.enemies()[shielded].x(), simulation.enemies()[shielded].y());
    add_player_bolt(&mut simulation, x, y + 22.0, false);
    simulation.step(DT, GameInput::NONE);
    let broken_first = simulation.events().contains(GameEventKind::EnemyShieldBroken);
    let alive_after_first = simulation.enemies()[shielded].is_alive();
    let (x, y) = (simulation.enemies()[shielded].x(), simulation.enemies()[shielded].y());
    add_player_bolt(&mut simulation, x, y + 22.0, false);
    simulation.step(DT, GameInput::NONE);
    assert!(broken_first);
    assert!(alive_after_first);
    assert!(!simulation.enemies()[shielded].is_alive());
}

#[test]
fn an_enemy_bolt_damages_the_player() {
    let mut simulation = default_simulation();
    let (x, y) = (simulation.player().x(), simulation.player().y());
    add_enemy_bolt(&mut simulation, x, y - 30.0, 300.0);
    simulation.step(DT, GameInput::NONE);
    assert_eq!(simulation.player().hull(), 2);
    assert!(simulation.projectiles().enemy_bolts().is_empty());
    assert!(simulation.events().contains(GameEventKind::PlayerHit));
}

#[test]
fn an_invulnerable_player_lets_bolts_pass() {
    let mut simulation = default_simulation();
    simulation.player.invulnerable_time = 1.0;
    let (x, y) = (simulation.player().x(), simulation.player().y());
    add_enemy_bolt(&mut simulation, x, y - 30.0, 300.0);
    simulation.step(DT, GameInput::NONE);
    assert_eq!(simulation.player().hull(), PlayerShip::MAX_HULL);
    assert_eq!(simulation.projectiles().enemy_bolts().len(), 1);
}

#[test]
fn a_bomb_clears_enemy_bolts_and_hits_every_enemy_once() {
    let mut simulation = simulation(Difficulty::Cadet, 3, 7);
    advance_to_wave_active(&mut simulation);
    add_enemy_bolt(&mut simulation, 100.0, 300.0, 1.0);
    let id = simulation.next_id();
    simulation.projectiles.add_missile(id, 200.0, 300.0, 1.0);
    let shielded: Vec<usize> =
        simulation.enemies().iter().enumerate().filter(|(_, e)| e.role() == EnemyRole::Shielded).map(|(i, _)| i).collect();
    let others: Vec<usize> =
        simulation.enemies().iter().enumerate().filter(|(_, e)| e.role() != EnemyRole::Shielded).map(|(i, _)| i).collect();
    let chain = simulation.scoring().chain_count();
    simulation.step(DT, bomb());
    assert_eq!(simulation.player().bombs(), 1);
    assert!(simulation.projectiles().enemy_bolts().is_empty());
    assert!(simulation.projectiles().missiles().is_empty());
    assert!(others.iter().all(|i| !simulation.enemies()[*i].is_alive()));
    assert!(shielded.iter().all(|i| simulation.enemies()[*i].is_alive() && !simulation.enemies()[*i].has_shield()));
    assert!(simulation.events().contains(GameEventKind::BombDetonated));
    assert_eq!(simulation.scoring().chain_count(), chain);
}

#[test]
fn holding_bomb_uses_only_one() {
    let mut simulation = simulation(Difficulty::Cadet, 1, 7);
    for _ in 0..30 {
        simulation.step(DT, bomb());
    }
    assert_eq!(simulation.player().bombs(), 1);
}

#[test]
fn no_bombs_means_no_bomb() {
    let mut simulation = simulation(Difficulty::Legend, 1, 7);
    simulation.step(DT, bomb());
    assert!(!simulation.events().contains(GameEventKind::BombDetonated));
    assert!(simulation.enemies().iter().all(|e| e.is_alive()));
}

#[test]
fn a_bomb_damages_the_fighting_boss() {
    let mut simulation = simulation(Difficulty::Cadet, 1, 7);
    clear_waves_until_boss(&mut simulation);
    step_until(&mut simulation, boss_fighting);
    simulation.step(DT, bomb());
    let boss = simulation.boss().expect("the boss");
    let turret = &boss.sections()[1];
    assert_eq!(turret.health(), turret.max_health() - Boss::BOMB_DAMAGE);
    assert_eq!(boss.sections()[0].health(), boss.sections()[0].max_health());
}

#[test]
fn clearing_a_wave_leads_through_the_intermission_to_the_next_wave() {
    let mut simulation = default_simulation();
    advance_to_wave_active(&mut simulation);
    simulation.force_wave_cleared();
    simulation.step(DT, GameInput::NONE);
    let cleared = simulation.events().contains(GameEventKind::WaveCleared);
    let phase = simulation.phase();
    let waited = step_until(&mut simulation, |s| s.wave() == 2);
    assert!(cleared);
    assert_eq!(phase, StagePhase::WaveIntermission);
    assert_near(waited as f64 * DT, GameSimulation::<GameRandom>::INTERMISSION_DURATION, DT * 1.5);
    assert_eq!(simulation.phase(), StagePhase::WaveIntro);
    assert_eq!(simulation.enemies().len() as i32, wave_script::layout_for(1, 2).enemy_count());
}

#[test]
fn sector_three_intermissions_are_meteor_showers() {
    let mut simulation = simulation(Difficulty::Pilot, 3, 7);
    advance_to_wave_active(&mut simulation);
    simulation.force_wave_cleared();
    simulation.step(DT, GameInput::NONE);
    assert!(simulation.events().contains(GameEventKind::MeteorShowerStarted));
    assert_eq!(simulation.phase_time_left(), MeteorField::SHOWER_DURATION);
    assert!(simulation.meteors().is_shower_active());
}

#[test]
fn after_wave_six_comes_the_boss_warning_then_the_boss() {
    let mut simulation = default_simulation();
    let mut incoming = false;
    make_safe(&mut simulation);
    step_until(&mut simulation, |s| {
        incoming |= s.events().contains(GameEventKind::BossIncoming);
        if s.phase() == StagePhase::WaveActive {
            s.force_wave_cleared();
        }
        s.phase() == StagePhase::BossFight
    });
    assert!(incoming);
    assert_eq!(simulation.wave(), 6);
    assert!(simulation.boss().is_some());
    assert!(simulation.events().contains(GameEventKind::BossAppeared));
    assert!(simulation.formation().is_none());
    assert!(simulation.enemies().is_empty());
}

#[test]
fn defeating_the_boss_completes_the_sector_with_a_bonus() {
    let mut simulation = simulation(Difficulty::Ace, 1, 7);
    clear_waves_until_boss(&mut simulation);
    step_until(&mut simulation, boss_fighting);
    let count = simulation.boss().expect("the boss").sections().len();
    for section in (1..count).chain([0]) {
        while !simulation.boss().expect("the boss").sections()[section].is_destroyed() {
            damage_boss(&mut simulation, section);
        }
    }
    let score = simulation.score();
    step_until(&mut simulation, |s| s.phase() == StagePhase::SectorComplete);
    assert!(simulation.boss().is_none());
    assert!(simulation.events().contains(GameEventKind::SectorCleared));
    assert_eq!(simulation.score(), score + i64::from(Scoring::sector_clear_bonus(1) * 2));
}

#[test]
fn hitting_the_boss_core_awards_the_defeat_points() {
    let mut simulation = simulation(Difficulty::Cadet, 1, 7);
    clear_waves_until_boss(&mut simulation);
    step_until(&mut simulation, boss_fighting);
    let count = simulation.boss().expect("the boss").sections().len();
    for section in 1..count {
        while !simulation.boss().expect("the boss").sections()[section].is_destroyed() {
            damage_boss(&mut simulation, section);
        }
    }
    simulation.boss.as_mut().expect("the boss").sections[0].health = 1;
    let boss = simulation.boss().expect("the boss");
    let core_box = boss.box_of(&boss.sections()[0]);
    add_player_bolt(&mut simulation, core_box.center_x, core_box.bottom() + 5.0, false);
    let defeated = step_until_event(&mut simulation, GameEventKind::BossDefeated, GameInput::NONE, 5);
    assert!(defeated);
    assert_eq!(single(simulation.events(), GameEventKind::BossDefeated).points, i64::from(Scoring::boss_defeat_points(1)));
}

#[test]
fn begin_next_sector_moves_on_and_resets_the_waves() {
    let mut simulation = default_simulation();
    clear_waves_until_boss(&mut simulation);
    for section in &mut simulation.boss.as_mut().expect("the boss").sections {
        section.health = 0;
    }
    simulation.boss.as_mut().expect("the boss").sections[0].health = 1;
    step_until(&mut simulation, boss_fighting);
    damage_boss(&mut simulation, 0);
    step_until(&mut simulation, |s| s.phase() == StagePhase::SectorComplete);
    assert_eq!(simulation.begin_next_sector(), Ok(()));
    assert_eq!(simulation.sector(), 2);
    assert_eq!(simulation.wave(), 1);
    assert_eq!(simulation.phase(), StagePhase::WaveIntro);
}

#[test]
fn begin_next_sector_before_the_sector_is_complete_throws() {
    let mut simulation = default_simulation();
    assert_eq!(simulation.begin_next_sector(), Err(SectorNotCompleteError));
    assert_eq!(simulation.sector(), 1);
}

#[test]
fn the_ufo_appears_during_a_wave_and_escapes() {
    let mut simulation = default_simulation();
    make_safe(&mut simulation);
    let appeared = step_until_event(&mut simulation, GameEventKind::UfoAppeared, GameInput::NONE, 60 * 30);
    let escaped = step_until_event(&mut simulation, GameEventKind::UfoEscaped, GameInput::NONE, 60 * 10);
    assert!(appeared);
    assert!(escaped);
    assert!(simulation.ufo().is_none());
}

#[test]
fn hitting_the_ufo_scores_and_always_drops_a_power_up() {
    let mut simulation = default_simulation();
    make_safe(&mut simulation);
    step_until_event(&mut simulation, GameEventKind::UfoAppeared, GameInput::NONE, 60 * 30);
    step_until(&mut simulation, |s| s.ufo().is_some_and(|ufo| ufo.x() > 100.0 && ufo.x() < 1180.0));
    let ufo = simulation.ufo().expect("the UFO");
    let (x, y) = (ufo.x() + (f64::from(ufo.direction()) * 3.0), ufo.y() + 20.0);
    add_player_bolt(&mut simulation, x, y, false);
    simulation.step(DT, GameInput::NONE);
    assert!(simulation.ufo().is_none());
    assert!(simulation.events().contains(GameEventKind::UfoDestroyed));
    assert!(simulation.events().contains(GameEventKind::PowerUpDropped));
}

#[test]
fn the_formation_landing_costs_a_life_and_pushes_the_formation_back_up() {
    let mut simulation = default_simulation();
    advance_to_wave_active(&mut simulation);
    simulation.player.invulnerable_time = 100.0;
    simulation.formation.as_mut().expect("a formation").groups[0].origin_y = 500;
    simulation.step(DT, GameInput::NONE);
    assert!(simulation.events().contains(GameEventKind::FormationLanded));
    assert_eq!(simulation.player().lives(), 2);
    let formation = simulation.formation().expect("a formation");
    assert_eq!(formation.groups()[0].origin_y(), formation.start_y());
}

#[test]
fn losing_the_last_life_ends_the_game_and_freezes_the_simulation() {
    let mut simulation = default_simulation();
    simulation.player.lives = 1;
    simulation.player.hull = 1;
    let (x, y) = (simulation.player().x(), simulation.player().y());
    add_enemy_bolt(&mut simulation, x, y - 30.0, 300.0);
    simulation.step(DT, GameInput::NONE);
    let game_over = single(simulation.events(), GameEventKind::GameOver);
    let steps = simulation.step_count();
    simulation.step(DT, fire());
    assert!(simulation.is_game_over());
    assert_eq!(game_over.points, simulation.score());
    assert_eq!(simulation.step_count(), steps);
    assert!(simulation.events().is_empty());
}

#[test]
fn power_ups_are_collected_by_flying_into_them() {
    let mut simulation = default_simulation();
    let (x, y) = (simulation.player().x(), simulation.player().y());
    let id = simulation.next_id();
    simulation.power_ups.spawn(PowerUpKind::SpeedBoost, x, y - 20.0, id, &mut simulation.events);
    simulation.step(DT, GameInput::NONE);
    assert!(simulation.power_ups().is_active(PowerUpKind::SpeedBoost));
    assert!(simulation.events().contains(GameEventKind::PowerUpCollected));
}

#[test]
fn a_diving_enemy_that_rams_the_player_is_destroyed_without_points() {
    let mut simulation = simulation(Difficulty::Pilot, 2, 7);
    advance_to_wave_active(&mut simulation);
    let diver = simulation.enemies().iter().position(|e| e.role() == EnemyRole::Diver).expect("a diver");
    let (x, y) = (simulation.player().x(), simulation.player().y());
    {
        let enemy = &mut simulation.formation.as_mut().expect("a formation").enemies[diver];
        enemy.state = EnemyState::Returning;
        enemy.x = x;
        enemy.y = y;
    }
    let score = simulation.score();
    simulation.step(DT, GameInput::NONE);
    assert!(!simulation.enemies()[diver].is_alive());
    assert_eq!(simulation.player().hull(), 2);
    assert_eq!(simulation.score(), score);
}

#[test]
fn the_same_seed_and_inputs_give_the_same_game() {
    let mut a = simulation(Difficulty::Ace, 1, 123);
    let mut b = simulation(Difficulty::Ace, 1, 123);
    let pilot = AttractPilot::new();
    let mut mismatches = 0;
    for _ in 0..3000 {
        let input_a = pilot.decide(&a);
        a.step(DT, input_a);
        let input_b = pilot.decide(&b);
        b.step(DT, input_b);
        if a.compute_state_hash() != b.compute_state_hash() {
            mismatches += 1;
        }
    }
    assert_eq!(mismatches, 0);
}

#[test]
fn different_seeds_give_different_games() {
    let mut a = simulation(Difficulty::Pilot, 1, 1);
    let mut b = simulation(Difficulty::Pilot, 1, 2);
    let pilot = AttractPilot::new();
    for _ in 0..1200 {
        let input_a = pilot.decide(&a);
        a.step(DT, input_a);
        let input_b = pilot.decide(&b);
        b.step(DT, input_b);
    }
    assert_ne!(a.compute_state_hash(), b.compute_state_hash());
}

// Added.

#[test]
fn a_cloned_simulation_is_a_saved_copy_that_replays_identically() {
    let mut original = simulation(Difficulty::Pilot, 2, 99);
    let pilot = AttractPilot::new();
    for _ in 0..600 {
        let input = pilot.decide(&original);
        original.step(DT, input);
    }
    let mut copy = original.clone();
    for _ in 0..2400 {
        let input = pilot.decide(&original);
        original.step(DT, input);
        let input = pilot.decide(&copy);
        copy.step(DT, input);
        assert_eq!(original.compute_state_hash(), copy.compute_state_hash());
    }
}

/// A random source of the caller's: every draw is the middle of the range.
#[derive(Clone, Debug)]
struct Middle;

impl crate::RandomSource for Middle {
    fn next_u64(&mut self) -> u64 {
        1 << 63
    }
}

#[test]
fn a_simulation_runs_on_a_random_source_of_the_callers() {
    let mut simulation = GameSimulation::with_random(GameSetup::for_difficulty(Difficulty::Pilot), Middle);
    let pilot = AttractPilot::new();
    for _ in 0..1200 {
        let input = pilot.decide(&simulation);
        simulation.step(DT, input);
    }
    assert!(simulation.step_count() == 1200 && simulation.score() > 0);
    let mut again = GameSimulation::with_random(GameSetup::for_difficulty(Difficulty::Pilot), Middle);
    for _ in 0..1200 {
        let input = pilot.decide(&again);
        again.step(DT, input);
    }
    assert_eq!(simulation.compute_state_hash(), again.compute_state_hash());
}

#[test]
fn the_sector_clear_steps_the_screen_flow_events_in_order() {
    let mut simulation = default_simulation();
    clear_waves_until_boss(&mut simulation);
    for section in &mut simulation.boss.as_mut().expect("the boss").sections {
        section.health = 0;
    }
    simulation.boss.as_mut().expect("the boss").sections[0].health = 1;
    step_until(&mut simulation, boss_fighting);
    damage_boss(&mut simulation, 0);
    step_until(&mut simulation, |s| s.phase() == StagePhase::SectorComplete);
    let kinds: Vec<GameEventKind> = simulation.events().iter().map(|e| e.kind).collect();
    let bonus = kinds.iter().position(|k| *k == GameEventKind::BonusAwarded).expect("bonus");
    let cleared = kinds.iter().position(|k| *k == GameEventKind::SectorCleared).expect("cleared");
    assert!(bonus < cleared);
    assert_eq!(single(simulation.events(), GameEventKind::SectorCleared).value, 1);
    assert_eq!(simulation.behaviours().max_bolts(), 6);
}
