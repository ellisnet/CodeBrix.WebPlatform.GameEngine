//! THE START SPLASH: "Game loaded... click Continue to begin", shown while the engine waits for
//! its start action, BEFORE the game's own splash. A browser lets sound start only inside the
//! handler of a click, a tap or a key, and shows gamepads only after the page was used: so one
//! click or tap on Continue (or a key) starts the audio and the gamepads at once, and the title
//! that follows already has its music and its controller.
//!
//! The Continue button is a hit region whose id is [`CONTINUE_ID`]; the engine's start gate is
//! set to it ([`codebrix_gameengine::engine::StartGateOptions::hit_region`]), so only a press
//! on the button (or a key) starts the game.

use codebrix_gameengine::draw::TextAlign;

use super::ui::{self, CENTER_X};
use crate::assets::keys::SpaceBackground;
use crate::palette;
use crate::rendering::frame::{Face, FrameLists, Layer};
use crate::rendering::playfield_painter::PlayfieldPainter;
use crate::rendering::splash::GAME_TITLE;
use crate::rendering::sprite_catalog;

/// The Continue button's hit-region id.
pub const CONTINUE_ID: &str = "continue";

/// The first line.
pub const LOADED_LINE: &str = "Game loaded...";

/// The second line.
pub const CLICK_LINE: &str = "click Continue to begin";

/// The button's label.
pub const BUTTON_TEXT: &str = "CONTINUE";

/// The button's centre and size.
pub const BUTTON: (f64, f64, f64, f64) = (CENTER_X, 470.0, 360.0, 84.0);

/// Draws the start splash; `time` is seconds since the page began showing it.
pub fn paint(frame: &mut FrameLists, playfield: &mut PlayfieldPainter, time: f64) {
    playfield.star_speed = 0.35;
    playfield.paint_backdrop(frame, SpaceBackground::DarkPurple, Some(sprite_catalog::planet(7)), CENTER_X, 900.0, 1000.0, 0.95);
    frame.text(GAME_TITLE, CENTER_X + 4.0, 164.0, Face::Future, 84.0, 0xB000_0000, TextAlign::Center, 1.0);
    frame.text(GAME_TITLE, CENTER_X, 160.0, Face::Future, 84.0, palette::ACCENT, TextAlign::Center, 1.0);
    ui::panel(frame, CENTER_X, 400.0, 620.0, 300.0, 0.9);
    frame.centred(LOADED_LINE, CENTER_X, 300.0, Face::Future, 28.0, palette::TEXT);
    frame.centred(CLICK_LINE, CENTER_X, 345.0, Face::Thin, 22.0, palette::TEXT);
    let (x, y, w, h) = BUTTON;
    let pulse = 0.8 + (0.2 * (time * 3.0).sin());
    frame.rectangle(Layer::Overlay, x, y, w, h, palette::HIGHLIGHT, palette::ACCENT, 3.0, 14.0, 1.0);
    frame.text(BUTTON_TEXT, x, y, Face::Future, 34.0, palette::TEXT, TextAlign::Center, pulse);
    frame.hit_region(x, y, w, h, CONTINUE_ID);
    frame.centred("(or press any key)", CENTER_X, 535.0, Face::Thin, 15.0, palette::DIM);
    ui::footer(frame, "Sound and gamepads start with this click or tap");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::has_text;

    #[test]
    fn the_start_splash_has_its_lines_and_a_continue_hit_region() {
        let mut frame = FrameLists::default();
        let mut playfield = PlayfieldPainter::new();
        paint(&mut frame, &mut playfield, 0.5);
        assert!(has_text(&frame.overlay, LOADED_LINE));
        assert!(has_text(&frame.overlay, CLICK_LINE));
        assert!(has_text(&frame.overlay, GAME_TITLE));
        let snapshot = frame.overlay.publish();
        assert_eq!(snapshot.hit_test(BUTTON.0 as f32, BUTTON.1 as f32).map(|r| r.id.as_str()), Some(CONTINUE_ID));
        assert!(snapshot.hit_test(100.0, 100.0).is_none());
    }
}
