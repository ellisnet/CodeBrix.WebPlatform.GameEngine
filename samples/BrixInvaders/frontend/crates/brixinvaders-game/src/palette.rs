//! The game's colours (ARGB, the desktop game's values), in one place so the screens stay
//! consistent.

use codebrix_gameengine::Color;

/// Body text.
pub const TEXT: u32 = 0xFFF1_F5FF;

/// Secondary text.
pub const DIM: u32 = 0xFF93_A4C3;

/// Headings and the selected menu item.
pub const ACCENT: u32 = 0xFF5C_E1FF;

/// Scores and rewards.
pub const GOLD: u32 = 0xFFFF_D35C;

/// Warnings and damage.
pub const DANGER: u32 = 0xFFFF_5C5C;

/// Good news (sector clear, extra life).
pub const GOOD: u32 = 0xFF7C_FF8B;

/// Panel fill behind menus and cards.
pub const PANEL: u32 = 0xD808_1226;

/// Panel outline.
pub const PANEL_EDGE: u32 = 0xFF2E_5A8C;

/// A dimming veil over the playfield (pause, game over).
pub const VEIL: u32 = 0xB000_0000;

/// The letterbox and clear colour.
pub const SPACE: u32 = 0xFF02_040C;

/// A highlighted panel fill (the selected letter, the selected tab).
pub const HIGHLIGHT: u32 = 0x602E_7DD6;

/// The faint fill behind a selected menu row.
pub const ROW_HIGHLIGHT: u32 = 0x402E_7DD6;

/// "Transparent": no outline.
pub const NONE: u32 = 0x0000_0000;

/// A palette value as an engine colour.
pub fn color(argb: u32) -> Color {
    Color::from_argb(argb)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_keep_their_alpha() {
        assert_eq!(color(VEIL).a, 0xB0);
        assert_eq!(color(SPACE).a, 0xFF);
        assert_eq!(color(NONE).a, 0);
        assert_eq!(color(ACCENT).r, 0x5C);
    }
}
