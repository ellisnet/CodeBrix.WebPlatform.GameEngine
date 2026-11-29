//! Shared overlay furniture for the screens: panels, the veil, headings, menu rows, the prompt
//! footer and the transient message.

use brixinvaders_rules::playfield;
use codebrix_gameengine::draw::TextAlign;

use crate::palette;
use crate::rendering::frame::{Face, FrameLists, Layer};
use crate::rendering::sprite_catalog;
use crate::session::GameSession;

/// The centre x of the playfield.
pub const CENTER_X: f64 = playfield::WIDTH / 2.0;

/// Draws a panel centred on x, y.
pub fn panel(frame: &mut FrameLists, x: f64, y: f64, width: f64, height: f64, alpha: f64) {
    frame.rectangle(Layer::Overlay, x, y, width, height, palette::PANEL, palette::PANEL_EDGE, 2.0, 12.0, alpha);
}

/// Dims the whole playfield.
pub fn veil(frame: &mut FrameLists, alpha: f64) {
    frame.rectangle(Layer::Overlay, CENTER_X, playfield::HEIGHT / 2.0, playfield::WIDTH, playfield::HEIGHT, palette::VEIL, palette::NONE, 0.0, 0.0, alpha);
}

/// Draws a screen heading (with its shadow) centred at y.
pub fn heading(frame: &mut FrameLists, text: &str, y: f64, size: f64) {
    frame.text(text, CENTER_X + 2.0, y + 3.0, Face::Future, size, 0xC000_0000, TextAlign::Center, 1.0);
    frame.text(text, CENTER_X, y, Face::Future, size, palette::ACCENT, TextAlign::Center, 1.0);
}

/// Draws one menu row (28 px text), highlighted with the cursor when selected.
pub fn menu_row(frame: &mut FrameLists, text: &str, x: f64, y: f64, selected: bool, time: f64) {
    let size = 28.0;
    if selected {
        frame.rectangle(Layer::Overlay, x, y, 420.0, size + 20.0, palette::ROW_HIGHLIGHT, palette::ACCENT, 1.5, 8.0, 1.0);
        let bob = (time * 8.0).sin() * 4.0;
        frame.image(Layer::Overlay, &sprite_catalog::cursor(), x - 190.0 + bob, y, 26.0, 26.0, 0.0, 1.0);
    }
    frame.text(text, x, y, Face::Future, size, if selected { palette::TEXT } else { palette::DIM }, TextAlign::Center, 1.0);
}

/// Draws the control prompts along the bottom.
pub fn footer(frame: &mut FrameLists, text: &str) {
    frame.text(text, CENTER_X, playfield::HEIGHT - 24.0, Face::Thin, 15.0, palette::DIM, TextAlign::Center, 1.0);
}

/// Draws the transient message (a link that could not be opened), when there is one.
pub fn message(frame: &mut FrameLists, session: &GameSession) {
    let Some(text) = session.message() else { return };
    let alpha = session.message_time_left().min(1.0);
    frame.rectangle(Layer::Overlay, CENTER_X, 640.0, 520.0, 44.0, 0xE040_0A0A, palette::DANGER, 2.0, 8.0, alpha);
    frame.text(text, CENTER_X, 640.0, Face::Future, 18.0, palette::TEXT, TextAlign::Center, alpha);
}

/// Formats a score with thousands separators ("48,210").
pub fn format_score(score: i64) -> String {
    let digits: Vec<char> = score.unsigned_abs().to_string().chars().collect();
    let mut groups: Vec<String> = digits.rchunks(3).map(|g| g.iter().collect()).collect();
    groups.reverse();
    let out = groups.join(",");
    if score < 0 {
        format!("-{out}")
    } else {
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_score_groups_thousands() {
        assert_eq!(format_score(0), "0");
        assert_eq!(format_score(48210), "48,210");
        assert_eq!(format_score(1_234_567), "1,234,567");
        assert_eq!(format_score(-1500), "-1,500");
        assert_eq!(format_score(999), "999");
    }
}
