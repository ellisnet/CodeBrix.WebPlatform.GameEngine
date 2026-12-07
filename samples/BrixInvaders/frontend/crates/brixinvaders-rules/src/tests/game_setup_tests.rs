//! Tests of [`crate::GameSetup`]: its defaults and the values it refuses.

use super::support::panics;
use crate::{Difficulty, GameSetup};

#[test]
fn defaults_start_at_sector_one() {
    let setup = GameSetup::for_difficulty(Difficulty::Ace);
    assert_eq!(setup.difficulty(), Difficulty::Ace);
    assert_eq!(setup.start_sector(), 1);
    assert_eq!(setup.ship_shape(), 0);
    assert_eq!(setup.ship_colour(), 0);
    assert_eq!(setup.seed(), 1);
}

#[test]
fn invalid_values_are_rejected() {
    for (sector, shape, colour) in [(0, 0, 0), (1, 3, 0), (1, -1, 0), (1, 0, 4)] {
        assert!(
            panics(|| {
                GameSetup::new(Difficulty::Pilot, sector, 1, shape, colour);
            }),
            "sector {sector}, shape {shape}, colour {colour}"
        );
    }
}
