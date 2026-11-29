//! Views, cameras and viewports: [`ViewManager`], [`View`], [`Camera`], [`Viewport`] - zoom,
//! split views, following, world <-> screen pixels.
//!
//! Each [`View`] pairs a [`Viewport`] (a screen rectangle in playfield pixels, and a zoom where
//! more than 1 MAGNIFIES) with a [`Camera`] (the world point at the view's top-left). The engine
//! owns one [`ViewManager`] (`engine.managers.views`), which starts with ONE FULL VIEW:
//!
//! ```
//! use codebrix_gameengine::math::{Rectangle, Size, Vector2};
//! use codebrix_gameengine::view::ViewManager;
//!
//! let mut views = ViewManager::new();          // one full view
//! views.set_surface_size(Size::new(1280, 720)); // the engine does this
//! let (left, right) = views.configure_vertical_split(1.0, 1.0); // split screen
//! views.view_mut(left).unwrap().camera_mut().center_on(Vector2::new(640.0, 360.0));
//! let minimap = views.add_view(Rectangle::new(1080, 20, 180, 120), 0.25, 10, None);
//! # let _ = (right, minimap);
//! ```
//!
//! The engine calls [`cycle_step`] once per fixed step (after collisions): zoom animations, zoom
//! anchors, pans and follows advance there. Viewport changes are queued as events
//! ([`ViewManager::take_events`]), not callbacks.

pub mod camera;
pub mod view_manager;
pub mod viewport;

pub use camera::{Camera, CameraFollow, CameraMotion, FollowAxes, FollowPosition, FollowTarget, DEFAULT_FOLLOW_LERP_PER_SECOND};
pub use view_manager::{FollowTargetPosition, FollowTargetSource, NoFollowTargets, View, ViewEvent, ViewLayout, ViewManager, ZoomAnchor};
pub use viewport::{Viewport, ViewportEvent, ZoomAnimation, DEFAULT_MAX_ZOOM, DEFAULT_MIN_ZOOM};

use crate::engine::{CycleContext, Managers};

/// Advances cameras (follow, pans) and zoom animations by one step (the engine
/// calls it once per fixed step, after collisions). It also records the step's time for scene
/// rendering.
///
/// Followed SPRITES are found through the sprite manager (its [`FollowTargetSource`]: the
/// sprite's centre in its layer's world pixels). The display effects then take the views'
/// rectangles (slides and wipes measure on them).
pub fn cycle_step(m: &mut Managers, ctx: &CycleContext) {
    m.views.set_time(ctx.time);
    m.views.update(ctx.delta_seconds, &m.scenes, &m.sprites);
    m.effects.sync_view_rects(&m.views);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::{Size, Vector2};

    #[test]
    fn cycle_step_moves_cameras_and_records_time() {
        let mut m = Managers::default();
        m.views.set_surface_size(Size::new(100, 100));
        let id = m.views.first_view().unwrap();
        m.views.view_mut(id).unwrap().camera_mut().pan_to(Vector2::new(60.0, 0.0), 60.0);
        let ctx = CycleContext { delta_seconds: 0.5, time: 2.0, frame_number: 3, step: None };
        cycle_step(&mut m, &ctx);
        assert_eq!(m.views.view(id).unwrap().camera().position_px(), Vector2::new(30.0, 0.0));
        assert_eq!(m.views.time(), 2.0);
    }
}
