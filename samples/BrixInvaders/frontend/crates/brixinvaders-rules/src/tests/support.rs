//! Shared helpers for the tests (the desktop test project's `TestSupport`).

use std::panic::{catch_unwind, AssertUnwindSafe};

use crate::{
    difficulty_table, playfield, wave_script, Boss, BossState, Difficulty, FormationController, GameEvent, GameEventKind,
    GameEvents, GameInput, GameSetup, GameSimulation, IdSource, PlayerShip, Projectiles, StagePhase, WaveLayout,
};

/// One fixed step.
pub const DT: f64 = playfield::FIXED_STEP;

/// A wave layout from a row code (wave 1, not split, start y 120 unless given).
pub fn layout(code: &str, columns: i32, sector: i32) -> WaveLayout {
    layout_full(code, columns, sector, 1, false, 120)
}

/// A wave layout with every value given.
pub fn layout_full(code: &str, columns: i32, sector: i32, wave: i32, split: bool, start_y: i32) -> WaveLayout {
    let roles = code.chars().map(|letter| wave_script::role_of(letter).expect("known letter")).collect();
    WaveLayout::new(sector, wave, columns, roles, start_y, split)
}

/// A formation of a layout at a difficulty, with its own id source.
pub fn formation(layout: WaveLayout, difficulty: Difficulty) -> FormationController {
    FormationController::new(layout, difficulty_table::for_level(difficulty), &mut IdSource::new())
}

/// A new simulation (ship 0, colour 0).
pub fn simulation(difficulty: Difficulty, sector: i32, seed: i32) -> GameSimulation {
    GameSimulation::new(GameSetup::new(difficulty, sector, seed, 0, 0))
}

/// The desktop tests' default simulation: Pilot, sector 1, seed 7.
pub fn default_simulation() -> GameSimulation {
    simulation(Difficulty::Pilot, 1, 7)
}

/// Steps with `input` until `condition` holds (checked before each step); returns the steps taken.
///
/// # Panics
///
/// When the condition is not reached within `max_steps`.
pub fn step_until_with<F>(simulation: &mut GameSimulation, mut condition: F, input: GameInput, max_steps: usize) -> usize
where
    F: FnMut(&mut GameSimulation) -> bool,
{
    for i in 0..max_steps {
        if condition(simulation) {
            return i;
        }
        simulation.step(DT, input);
    }
    panic!("condition not reached within {max_steps} steps");
}

/// Steps with no input until `condition` holds (at most 200 000 steps).
pub fn step_until<F>(simulation: &mut GameSimulation, condition: F) -> usize
where
    F: FnMut(&mut GameSimulation) -> bool,
{
    step_until_with(simulation, condition, GameInput::NONE, 200_000)
}

/// Steps until an event of `kind` happens; false when it does not within `max_steps`.
pub fn step_until_event(simulation: &mut GameSimulation, kind: GameEventKind, input: GameInput, max_steps: usize) -> bool {
    for _ in 0..max_steps {
        simulation.step(DT, input);
        if simulation.events().contains(kind) {
            return true;
        }
    }
    false
}

/// Nine lives and a very long invulnerability.
pub fn make_safe(simulation: &mut GameSimulation) {
    simulation.player.lives = 9;
    simulation.player.invulnerable_time = 1000.0;
}

/// Steps until the wave is active.
pub fn advance_to_wave_active(simulation: &mut GameSimulation) {
    step_until(simulation, |s| s.phase() == StagePhase::WaveActive);
}

/// Clears every wave (by force) until the boss fight starts.
pub fn clear_waves_until_boss(simulation: &mut GameSimulation) {
    make_safe(simulation);
    step_until(simulation, |s| {
        if s.phase() == StagePhase::WaveActive || s.phase() == StagePhase::WaveIntro {
            s.force_wave_cleared();
        }
        s.phase() == StagePhase::BossFight
    });
}

/// Updates an entering boss until it fights.
pub fn bring_boss_to_fight(boss: &mut Boss, player: &PlayerShip, projectiles: &mut Projectiles, events: &mut GameEvents) {
    let mut ids = IdSource::new();
    for _ in 0..10_000 {
        if boss.state() != BossState::Entering {
            break;
        }
        boss.update(DT, player, projectiles, &mut ids, events);
    }
}

/// The events of one kind.
pub fn collect(events: &GameEvents, kind: GameEventKind) -> Vec<GameEvent> {
    events.iter().filter(|event| event.kind == kind).copied().collect()
}

/// True when `action` panics.
pub fn panics<F: FnOnce()>(action: F) -> bool {
    catch_unwind(AssertUnwindSafe(action)).is_err()
}

/// Asserts that two numbers are within `tolerance`.
pub fn assert_near(actual: f64, expected: f64, tolerance: f64) {
    assert!((actual - expected).abs() <= tolerance, "expected {expected} +/- {tolerance}, was {actual}");
}
