//! Tests of [`crate::GameInput`]: the move axis and the no-input check.

use crate::GameInput;

#[test]
fn move_axis_is_clamped() {
    for (raw, expected) in [(-3.0, -1.0), (0.4, 0.4), (2.0, 1.0), (f64::NAN, 0.0)] {
        assert_eq!(GameInput::new(raw, false, false).move_axis(), expected, "raw {raw}");
    }
}

#[test]
fn has_any_input_is_false_only_for_no_input() {
    assert!(!GameInput::NONE.has_any_input());
    assert!(GameInput::new(0.0, true, false).has_any_input());
    assert!(GameInput::new(0.0, false, true).has_any_input());
    assert!(GameInput::new(-0.2, false, false).has_any_input());
}
