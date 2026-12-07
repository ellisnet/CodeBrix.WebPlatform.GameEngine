//! Tests of [`crate::Ufo`]: where it enters, flies and escapes.

use crate::{playfield, Ufo};

#[test]
fn a_right_flying_ufo_starts_off_the_left_edge() {
    let ufo = Ufo::new(1, 1, 100);
    assert!(ufo.x() < 0.0);
    assert_eq!(ufo.y(), Ufo::LANE_Y);
    assert!(!ufo.has_escaped());
}

#[test]
fn a_left_flying_ufo_escapes_past_the_left_edge() {
    let mut ufo = Ufo::new(1, -1, 100);
    ufo.x = -Ufo::WIDTH - 1.0;
    assert!(ufo.has_escaped());
}

#[test]
fn the_ufo_lane_is_below_the_hud() {
    const { assert!(Ufo::LANE_Y - (Ufo::HEIGHT / 2.0) >= playfield::HUD_HEIGHT) };
}
