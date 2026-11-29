//! Lines of text over a game (the demo's read-outs inside the canvas), in the font every host gets as "ui".

use codebrix_gameengine::draw::{DrawList, TextAlign, TextOptions};
use codebrix_gameengine::ids::FontKey;
use codebrix_gameengine::math::Color;

/// The key every demo host's font is added under.
pub const UI: &str = "ui";

/// The demo's font key.
pub fn ui() -> FontKey {
    FontKey::new(UI)
}

/// A line of text, left-aligned, its middle at `y`.
pub fn line(list: &mut DrawList, text: &str, x: f32, y: f32, size: f32, color: Color) {
    list.text(text, x, y, &ui(), size, color, TextOptions { align: TextAlign::Left, ..TextOptions::default() });
}

/// Read-out lines from the top left, 11 px apart, 9 px high.
pub fn lines(list: &mut DrawList, lines: &[String]) {
    for (i, l) in lines.iter().enumerate() {
        line(list, l, 6.0, 8.0 + i as f32 * 11.0, 9.0, Color::rgb(220, 230, 255));
    }
}
