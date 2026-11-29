//! The desktop `GoldenSeedRuns`: determinism fences. Each run plays 10 000 fixed steps (about 2
//! minutes 47 seconds of game time) from a fixed seed with a scripted input (the attract pilot
//! plus a bomb every 20 seconds, and the next sector started as soon as one is complete), then
//! compares the score and the state hash with pinned values.
//!
//! The pinned values are the desktop game's own: this crate's generator, draw order and
//! arithmetic follow the desktop rules exactly, so on the host the same seeds reach the same
//! states. A changed number means the RULES changed (a tuning value, an event order, the order of
//! the random draws ...). If that change was deliberate, change the pinned values here and in the
//! desktop tests together and say so; if it was not, it is a bug.

use crate::{playfield, AttractPilot, Difficulty, GameInput, GameSetup, GameSimulation, StagePhase};

const STEPS: i32 = 10_000;

fn play(difficulty: Difficulty, start_sector: i32, seed: i32) -> (i64, u64, i32, i32, StagePhase) {
    let mut simulation = GameSimulation::new(GameSetup::new(difficulty, start_sector, seed, 0, 0));
    let pilot = AttractPilot::new();
    for i in 0..STEPS {
        let decided = pilot.decide(&simulation);
        let input = GameInput::new(decided.move_axis(), decided.fire(), i % 1200 == 600);
        simulation.step(playfield::FIXED_STEP, input);
        if simulation.phase() == StagePhase::SectorComplete {
            simulation.begin_next_sector().expect("the sector is complete");
        }
    }
    (simulation.score(), simulation.compute_state_hash(), simulation.sector(), simulation.wave(), simulation.phase())
}

#[test]
fn golden_seed_pilot_run() {
    assert_eq!(play(Difficulty::Pilot, 1, 20_260_923), (7740, 17_892_244_461_283_368_371, 1, 4, StagePhase::WaveActive));
}

#[test]
fn golden_seed_cadet_run() {
    assert_eq!(play(Difficulty::Cadet, 1, 1977), (6420, 15_005_897_562_857_968_365, 1, 5, StagePhase::WaveActive));
}

#[test]
fn golden_seed_sector_five_cadet_run() {
    assert_eq!(play(Difficulty::Cadet, 5, 5555), (13795, 463_141_285_040_697_274, 5, 5, StagePhase::WaveActive));
}

#[test]
fn a_golden_run_repeats_exactly() {
    let first = play(Difficulty::Legend, 1, 42);
    let second = play(Difficulty::Legend, 1, 42);
    assert_eq!(second, first);
}
