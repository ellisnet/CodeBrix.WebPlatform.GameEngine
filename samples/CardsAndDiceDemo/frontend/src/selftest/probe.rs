//! What the walkthrough reads off the page: where a playfield point of the game canvas is on the page (for the
//! driver's real clicks, drags and touches).

use codebrix_gameengine::browser::GameHost;
use codebrix_gameengine::math::Vector2;
use wasm_bindgen::JsCast;
use web_sys::HtmlCanvasElement;

use crate::web;

/// The canvas inside the element of an id (the page wraps the game canvas in an element of its own).
pub fn canvas_in(box_id: &str) -> Option<HtmlCanvasElement> {
    web::element(box_id)?.query_selector("canvas").ok()??.dyn_into::<HtmlCanvasElement>().ok()
}

/// The page (client) coordinates of a playfield point of the game in the element `box_id`. The canvas is scrolled
/// into view first when the point is outside the window (a person would scroll to it too).
pub fn client_point(host: &GameHost, box_id: &str, x: f32, y: f32) -> Option<(f64, f64)> {
    let canvas = canvas_in(box_id)?;
    let rect = canvas.get_bounding_client_rect();
    let height = web::window().inner_height().ok().and_then(|h| h.as_f64()).unwrap_or(0.0);
    if rect.top() < 0.0 || rect.bottom() > height {
        canvas.scroll_into_view();
    }
    let rect = canvas.get_bounding_client_rect();
    let p = host.with_engine(|e| e.presentation().css_transform().buffer_to_surface(Vector2::new(x, y)))?;
    Some((rect.left() + p.x as f64, rect.top() + p.y as f64))
}
