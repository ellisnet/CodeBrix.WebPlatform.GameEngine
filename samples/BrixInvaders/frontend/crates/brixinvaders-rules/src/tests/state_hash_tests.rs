//! The desktop `StateHashTests`. (Its `Compute_rejects_null` has no counterpart: a Rust
//! reference cannot be null.)

use super::support::{default_simulation, DT};
use crate::{state_hash, GameInput};

#[test]
fn compute_is_stable_for_an_unchanged_state() {
    let simulation = default_simulation();
    let first = state_hash::compute(&simulation);
    let second = simulation.compute_state_hash();
    assert_eq!(first, second);
}

#[test]
fn compute_changes_when_the_state_changes() {
    let mut simulation = default_simulation();
    let before = simulation.compute_state_hash();
    simulation.step(DT, GameInput::new(1.0, false, false));
    assert_ne!(simulation.compute_state_hash(), before);
}
