//! The fixed dimensions of the logical playfield and the fixed simulation step.
//!
//! Everything in this crate is in these world units: x grows to the right, y grows downwards, the
//! origin is the top-left corner. The game pins the engine's render resolution to the playfield
//! and the engine letterboxes it onto the canvas.

use crate::hit_box::HitBox;

/// Playfield width in world units.
pub const WIDTH: f64 = 1280.0;

/// Playfield height in world units.
pub const HEIGHT: f64 = 720.0;

/// Height of the HUD band at the top of the playfield (drawn over the play area; nothing spawns
/// in it).
pub const HUD_HEIGHT: f64 = 48.0;

/// Horizontal margin that formations, bosses and the player never cross.
pub const SIDE_MARGIN: f64 = 24.0;

/// The fixed simulation step, in seconds (60 steps per second).
pub const FIXED_STEP: f64 = 1.0 / 60.0;

/// Horizontal centre of the playfield.
pub const CENTER_X: f64 = WIDTH / 2.0;

/// The whole playfield as a box.
pub fn bounds() -> HitBox {
    HitBox::new(WIDTH / 2.0, HEIGHT / 2.0, WIDTH / 2.0, HEIGHT / 2.0)
}
