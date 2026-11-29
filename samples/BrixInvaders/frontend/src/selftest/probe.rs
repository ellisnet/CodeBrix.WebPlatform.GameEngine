//! What the self-test reads off the page: where a playfield point of the game is on the page (for the driver's real
//! clicks and taps), and what the canvas shows (its pixels copied through a 2D canvas: never judged as a look, only
//! as "something is drawn" and "it changed").

use codebrix_gameengine::browser::GameHost;
use codebrix_gameengine::math::Vector2;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

use crate::web;

/// The game's canvas (the page has one).
pub fn canvas() -> Option<HtmlCanvasElement> {
    web::window().document()?.query_selector("canvas").ok()??.dyn_into::<HtmlCanvasElement>().ok()
}

/// The page (client) coordinates, in CSS pixels, of a playfield point of the game.
pub fn client_point(host: &GameHost, x: f32, y: f32) -> Option<(f64, f64)> {
    let rect = canvas()?.get_bounding_client_rect();
    let p = host.with_engine(|e| e.presentation().css_transform().buffer_to_surface(Vector2::new(x, y)))?;
    Some((rect.left() + p.x as f64, rect.top() + p.y as f64))
}

/// What the canvas shows, summed up.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pixels {
    /// The canvas's size in pixels.
    pub width: u32,
    /// Its height.
    pub height: u32,
    /// The share of pixels brighter than the background (sum of r, g, b above 120).
    pub lit_share: f64,
    /// How many different colours (quantised to 4 bits a channel) were seen.
    pub colours: usize,
    /// A hash of the pixels (changes when the picture does).
    pub hash: u32,
}

/// Copies the canvas's picture into a 2D canvas and sums it up (None when it cannot be read).
pub fn pixels(canvas: &HtmlCanvasElement) -> Option<Pixels> {
    let (w, h) = (canvas.width(), canvas.height());
    if w == 0 || h == 0 {
        return None;
    }
    let document = web::window().document()?;
    let copy = document.create_element("canvas").ok()?.dyn_into::<HtmlCanvasElement>().ok()?;
    copy.set_width(w);
    copy.set_height(h);
    let context = copy.get_context("2d").ok()??.dyn_into::<CanvasRenderingContext2d>().ok()?;
    context.draw_image_with_html_canvas_element(canvas, 0.0, 0.0).ok()?;
    let data = context.get_image_data(0.0, 0.0, w as f64, h as f64).ok()?.data();
    let mut lit = 0usize;
    let mut hash = 0u32;
    let mut seen = std::collections::HashSet::new();
    for px in data.as_chunks::<4>().0 {
        let (r, g, b) = (px[0] as u32, px[1] as u32, px[2] as u32);
        if r + g + b > 120 {
            lit += 1;
        }
        hash = hash.wrapping_mul(31).wrapping_add(r + g * 3 + b * 7);
        seen.insert((r >> 4, g >> 4, b >> 4));
    }
    let count = (data.len() / 4).max(1);
    Some(Pixels { width: w, height: h, lit_share: lit as f64 / count as f64, colours: seen.len(), hash })
}

/// The canvas's pixels right after the next animation frame.
pub async fn pixels_after_frame() -> Option<Pixels> {
    web::next_frame().await;
    pixels(&canvas()?)
}
