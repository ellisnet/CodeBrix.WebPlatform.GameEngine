//! The Kenney card on the briefing and sector-clear screens, as the desktop game draws it: the
//! three pack previews (straight out of the packs), the credit line, the "everything came from
//! the packs" line and Kenney's own bundle picture with its clickable link (a hit region whose id
//! is the address).

use codebrix_gameengine::draw::TextAlign;

use super::prompts;
use super::ui;
use crate::credits::{BUNDLE_URL, CREDIT_LINE};
use crate::palette;
use crate::rendering::frame::{Face, Layer};
use crate::rendering::sprite_catalog;
use crate::screens::PaintContext;

/// The line under the credit: the whole point of the showcase.
pub const PACKS_LINE: &str = "Everything on this screen came straight out of five Kenney packs.";

/// The caption of the bundle picture.
pub const BUNDLE_CAPTION: &str = "Get the bundle: kenney.itch.io/kenney-game-assets";

/// The card's width.
pub const WIDTH: f64 = 1000.0;

/// The card's height.
pub const HEIGHT: f64 = 230.0;

/// Draws the card centred on x, y and registers the bundle link as a hit region.
pub fn paint(context: &mut PaintContext<'_>, x: f64, y: f64) {
    let device = context.device;
    let frame = &mut *context.frame;
    ui::panel(frame, x, y, WIDTH, HEIGHT, 0.95);
    let left = x - (WIDTH / 2.0);
    let top = y - (HEIGHT / 2.0);
    let mut preview_x = left + 90.0;
    for preview in sprite_catalog::PACK_PREVIEWS {
        frame.image(Layer::Overlay, preview, preview_x, top + 70.0, 150.0, 100.0, 0.0, 1.0);
        preview_x += 160.0;
    }
    frame.text(CREDIT_LINE, left + 20.0, top + 150.0, Face::Future, 17.0, palette::TEXT, TextAlign::Left, 1.0);
    frame.text(PACKS_LINE, left + 20.0, top + 180.0, Face::Thin, 14.0, palette::DIM, TextAlign::Left, 1.0);

    let promo_x = x + (WIDTH / 2.0) - 170.0;
    let promo_y = top + 88.0;
    frame.image(Layer::Overlay, sprite_catalog::PROMO_CARD, promo_x, promo_y, 230.0, 153.0, 0.0, 1.0);
    frame.text(BUNDLE_CAPTION, promo_x, top + 186.0, Face::Future, 11.0, palette::ACCENT, TextAlign::Center, 1.0);
    let hint = format!("{} or click to open", prompts::link(device));
    frame.text(&hint, promo_x, top + 208.0, Face::Thin, 11.0, palette::DIM, TextAlign::Center, 1.0);
    frame.hit_region(promo_x, top + 110.0, 300.0, 210.0, BUNDLE_URL);
}
