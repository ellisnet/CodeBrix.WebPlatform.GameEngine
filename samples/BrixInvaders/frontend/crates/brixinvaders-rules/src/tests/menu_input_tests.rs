//! Tests of [`crate::MenuInput`]: what counts as input.

use crate::MenuInput;

#[test]
fn none_has_no_input() {
    assert!(!MenuInput::NONE.has_any_input());
    assert!(!MenuInput::default().has_any_input());
}

#[test]
fn every_action_counts_as_input() {
    for which in 0..10 {
        let input = MenuInput {
            up: which == 0,
            down: which == 1,
            left: which == 2,
            right: which == 3,
            confirm: which == 4,
            back: which == 5,
            pause: which == 6,
            start: which == 7,
            kenney_link: which == 8,
            other: which == 9,
        };
        assert!(input.has_any_input(), "action {which}");
    }
}
