//! [`ViewManager`] and [`View`]: the views a scene is drawn through (one full view, a split
//! screen, or the game's own rectangles), with world <-> screen conversions.

use super::camera::{Camera, FollowPosition, FollowTarget};
use super::viewport::{Viewport, ViewportEvent};
use crate::handle::HandleArena;
use crate::ids::{LayerId, SpriteId, ViewId, ViewMarker};
use crate::math::{Point, Rectangle, RectangleF, Size, Transform2D, Vector2};
use crate::scene::wrapping::layer_world_to_view;
use crate::scene::{SceneLayer, SceneManager, WrapPeriods};

/// How a view's screen rectangle is chosen. The manager re-lays the first three whenever the
/// playfield size changes ([`ViewManager::set_surface_size`]); a `Custom` one is the game's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ViewLayout {
    /// The whole playfield.
    Full,
    /// The left half (split screen).
    LeftHalf,
    /// The right half (split screen).
    RightHalf,
    /// A rectangle the game gave.
    #[default]
    Custom,
}

/// The anchor of a map-style zoom ([`View::zoom_around_screen_point`]): the world point that
/// stays under the screen point while the zoom animates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZoomAnchor {
    /// The world point (on the anchor layer).
    pub world_px: Vector2,
    /// The screen point (playfield pixels).
    pub screen_px: Vector2,
    /// The anchor layer's parallax.
    pub parallax: f32,
}

/// Where a followed sprite is: its world centre and its layer. The sprite manager answers
/// this (see [`FollowTargetSource`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FollowTargetPosition {
    /// The layer the sprite is on (gives the parallax and the wrap topology).
    pub layer: Option<LayerId>,
    /// The sprite's centre in the layer's world pixels.
    pub world_px: Vector2,
}

/// Finds a followed sprite each step (the sprite manager implements it; the view module asks
/// through it so that cameras need nothing else from sprites).
pub trait FollowTargetSource {
    /// Where the sprite is now, or `None` when it no longer exists.
    fn follow_target_position(&self, sprite: SpriteId, scenes: &SceneManager) -> Option<FollowTargetPosition>;
}

/// A source that knows no sprites (cameras then follow points only).
#[derive(Clone, Copy, Debug, Default)]
pub struct NoFollowTargets;

impl FollowTargetSource for NoFollowTargets {
    fn follow_target_position(&self, _sprite: SpriteId, _scenes: &SceneManager) -> Option<FollowTargetPosition> {
        None
    }
}

/// Something that changed on one view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewEvent {
    /// The view.
    pub view: ViewId,
    /// What changed.
    pub event: ViewportEvent,
}

/// One view (the .NET `View`): a [`Viewport`] (screen rectangle + zoom) and a [`Camera`] (world
/// position), drawn in z order. Its conversions are PARALLAX-AWARE: pass the layer the point
/// belongs to.
///
/// SCREEN PX are playfield (render-resolution) pixels, as everywhere in the engine. Display
/// effects (slides, shakes, zoom effects) change only how the view is DRAWN, never these
/// conversions, so picking stays steady under an earthquake.
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    camera: Camera,
    viewport: Viewport,
    z_order: i32,
    layout: ViewLayout,
    zoom_anchor: Option<ZoomAnchor>,
    name: Option<String>,
}

impl View {
    /// A view over a screen rectangle at a zoom, camera at the origin.
    pub fn new(target_rect_px: Rectangle, zoom: f32, z_order: i32) -> View {
        let mut v = View { camera: Camera::new(), viewport: Viewport::new(target_rect_px, zoom), z_order, layout: ViewLayout::Custom, zoom_anchor: None, name: None };
        v.sync_camera();
        v
    }

    fn sync_camera(&mut self) {
        self.camera.set_view_metrics(self.viewport.size_px(), self.viewport.visible_world_size_px());
    }

    /// The camera.
    pub fn camera(&self) -> &Camera {
        &self.camera
    }

    /// The camera, to move (it is told the view's present size first).
    pub fn camera_mut(&mut self) -> &mut Camera {
        self.sync_camera();
        &mut self.camera
    }

    /// Replaces the camera (for a developer's own save).
    pub fn set_camera(&mut self, camera: Camera) {
        self.camera = camera;
        self.sync_camera();
    }

    /// The viewport.
    pub fn viewport(&self) -> &Viewport {
        &self.viewport
    }

    /// The viewport, to change.
    pub fn viewport_mut(&mut self) -> &mut Viewport {
        &mut self.viewport
    }

    /// Replaces the viewport (for a developer's own save).
    pub fn set_viewport(&mut self, viewport: Viewport) {
        self.viewport = viewport;
        self.sync_camera();
    }

    /// The z order among views (lower draws first, behind).
    pub fn z_order(&self) -> i32 {
        self.z_order
    }

    /// Sets the z order.
    pub fn set_z_order(&mut self, z_order: i32) {
        self.z_order = z_order;
    }

    /// The smallest zoom (default 0.1).
    pub fn min_zoom(&self) -> f32 {
        self.viewport.min_zoom()
    }

    /// The largest zoom (default 8).
    pub fn max_zoom(&self) -> f32 {
        self.viewport.max_zoom()
    }

    /// Sets the zoom limits (see [`Viewport::set_zoom_limits`]).
    pub fn set_zoom_limits(&mut self, min_zoom: f32, max_zoom: f32) -> bool {
        self.viewport.set_zoom_limits(min_zoom, max_zoom)
    }

    /// How the screen rectangle is chosen.
    pub fn layout(&self) -> ViewLayout {
        self.layout
    }

    /// Sets how the screen rectangle is chosen (applied at the next
    /// [`ViewManager::set_surface_size`]).
    pub fn set_layout(&mut self, layout: ViewLayout) {
        self.layout = layout;
    }

    /// The map-style zoom anchor in force, if any.
    pub fn zoom_anchor(&self) -> Option<ZoomAnchor> {
        self.zoom_anchor
    }

    /// Replaces the zoom anchor (for a developer's own save).
    pub fn set_zoom_anchor(&mut self, anchor: Option<ZoomAnchor>) {
        self.zoom_anchor = anchor;
    }

    /// The game's name for the view, if any. Not in .NET.
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// Names the view (or clears the name).
    pub fn set_name(&mut self, name: Option<&str>) {
        self.name = name.map(str::to_string);
    }

    // ---- conversions --------------------------------------------------------------------

    fn screen_origin(&self) -> Vector2 {
        let r = self.viewport.target_rect_px();
        Vector2::new(r.x as f32, r.y as f32) + self.viewport.screen_offset_px()
    }

    /// World pixels of a layer with this parallax to screen pixels (camera, parallax, zoom, the
    /// view's place on screen).
    pub fn world_to_screen_transform(&self, parallax: f32) -> Transform2D {
        layer_world_to_view(self.camera.position_px(), parallax, self.viewport.zoom()).then(Transform2D::translation(self.screen_origin()))
    }

    /// Screen pixels to world pixels of a layer with this parallax.
    pub fn screen_to_world_transform(&self, parallax: f32) -> Transform2D {
        self.world_to_screen_transform(parallax).inverse().unwrap_or(Transform2D::IDENTITY)
    }

    /// A screen point to a world point of `layer` (the .NET `ScreenPxToWorldPx`).
    pub fn screen_px_to_world_px(&self, layer: &SceneLayer, screen: Vector2) -> Vector2 {
        self.screen_px_to_world_px_with_parallax(layer.parallax(), screen)
    }

    /// A screen point to a world point of a layer with this parallax.
    pub fn screen_px_to_world_px_with_parallax(&self, parallax: f32, screen: Vector2) -> Vector2 {
        let local = screen - self.screen_origin();
        local / self.viewport.zoom() + self.camera.position_px() * parallax
    }

    /// A world point of `layer` to a screen point (the .NET `WorldPxToScreenPx`).
    pub fn world_px_to_screen_px(&self, layer: &SceneLayer, world: Vector2) -> Vector2 {
        self.world_px_to_screen_px_with_parallax(layer.parallax(), world)
    }

    /// A world point of a layer with this parallax to a screen point.
    pub fn world_px_to_screen_px_with_parallax(&self, parallax: f32, world: Vector2) -> Vector2 {
        (world - self.camera.position_px() * parallax) * self.viewport.zoom() + self.screen_origin()
    }

    /// The cell of `layer` under a screen point (the .NET `ScreenPxToGrid`) - the cell whose
    /// footprint holds it, not bounds-checked and not wrapped (index the layer with it, or use
    /// [`screen_px_to_tile_cell`](Self::screen_px_to_tile_cell)).
    pub fn screen_px_to_grid(&self, layer: &SceneLayer, screen: Vector2) -> Point {
        layer.world_px_to_cell(self.screen_px_to_world_px(layer, screen))
    }

    /// The canonical cell of `layer` under a screen point inside its grid (wrapped on a periodic
    /// layer), or `None`. Not in .NET.
    pub fn screen_px_to_tile_cell(&self, layer: &SceneLayer, screen: Vector2) -> Option<Point> {
        layer.cell_at_world_px(self.screen_px_to_world_px(layer, screen))
    }

    /// The fractional grid position of `layer` under a screen point (anchor-based, as
    /// [`SceneLayer::world_px_to_grid`]). Not in .NET.
    pub fn screen_px_to_grid_position(&self, layer: &SceneLayer, screen: Vector2) -> Vector2 {
        layer.world_px_to_grid(self.screen_px_to_world_px(layer, screen))
    }

    /// A world rectangle of `layer` to screen pixels (the .NET `WorldRectToScreenRect`).
    pub fn world_rect_to_screen_rect(&self, layer: &SceneLayer, world: RectangleF) -> RectangleF {
        let a = self.world_px_to_screen_px(layer, world.location());
        let z = self.viewport.zoom();
        RectangleF::new(a.x, a.y, world.width * z, world.height * z)
    }

    /// A screen rectangle to world pixels of `layer` (the .NET `ScreenRectToWorldRect`).
    pub fn screen_rect_to_world_rect(&self, layer: &SceneLayer, screen: RectangleF) -> RectangleF {
        let a = self.screen_px_to_world_px(layer, screen.location());
        let z = self.viewport.zoom();
        RectangleF::new(a.x, a.y, screen.width / z, screen.height / z)
    }

    /// The world rectangle a layer with this parallax shows through the view.
    pub fn visible_world_rect_px(&self, parallax: f32) -> RectangleF {
        let a = self.screen_px_to_world_px_with_parallax(parallax, self.screen_origin());
        let s = self.viewport.visible_world_size_px();
        RectangleF::new(a.x, a.y, s.width, s.height)
    }

    /// Whether a screen point is inside the view's screen rectangle.
    pub fn contains_screen_px(&self, screen: Vector2) -> bool {
        self.viewport.target_rect_px().to_rectangle_f().contains(screen)
    }

    // ---- zoom ---------------------------------------------------------------------------

    /// Map-style zoom (the .NET `ZoomAroundScreenPoint`): zooms to `target_zoom` over `seconds`
    /// while the world point of `layer` under `screen` stays under it for the whole animation.
    /// It stops a smooth camera pan; a follow is kept and resumes when the zoom ends. Zero or
    /// fewer seconds zooms at once.
    pub fn zoom_around_screen_point(&mut self, layer: &SceneLayer, screen: Vector2, target_zoom: f32, seconds: f64) {
        if !screen.is_finite() || !(target_zoom.is_finite() && target_zoom > 0.0) {
            return;
        }
        let anchor = ZoomAnchor { world_px: self.screen_px_to_world_px(layer, screen), screen_px: screen, parallax: layer.parallax() };
        self.camera.cancel_motion();
        self.viewport.zoom_to_over_duration(target_zoom, seconds);
        self.zoom_anchor = Some(anchor);
        self.apply_zoom_anchor();
        if !self.viewport.is_zooming() {
            self.zoom_anchor = None;
        }
    }

    fn apply_zoom_anchor(&mut self) {
        let Some(a) = self.zoom_anchor else {
            return;
        };
        self.sync_camera();
        let p = if a.parallax.is_finite() && a.parallax.abs() > 1e-6 { a.parallax } else { 1.0 };
        let local = a.screen_px - self.screen_origin();
        let position = (a.world_px - local / self.viewport.zoom()) / p;
        let clamped = self.camera.clamp_position(position);
        self.camera.set_position_px(clamped);
    }

    /// Advances the view by one step: the zoom animation, then the zoom anchor or the camera's
    /// move and follow. `follow` is where the followed target is (`None`: not found).
    pub fn update(&mut self, delta_seconds: f64, wrap: WrapPeriods, follow: Option<FollowPosition>) {
        self.viewport.update(delta_seconds);
        self.sync_camera();
        self.camera.set_wrap_periods(wrap);
        if self.zoom_anchor.is_some() {
            self.apply_zoom_anchor();
            if !self.viewport.is_zooming() {
                self.zoom_anchor = None;
            }
        } else {
            self.camera.update(delta_seconds, follow);
        }
    }
}

/// The views of the engine (`engine.managers.views`; the .NET `ViewManager`). It STARTS WITH ONE
/// FULL VIEW (the .NET host makes one when a scene is bound), sized by
/// [`set_surface_size`](Self::set_surface_size), which the engine calls when the playfield size
/// is known or changes. Views are drawn in z order (lower first; equal z keeps the order added).
#[derive(Clone, Debug)]
pub struct ViewManager {
    views: HandleArena<View, ViewMarker>,
    order: Vec<ViewId>,
    surface_size: Size,
    time: f64,
}

impl Default for ViewManager {
    fn default() -> Self {
        let mut m = ViewManager::empty();
        m.configure_single_full_view(1.0, 0);
        m
    }
}

impl ViewManager {
    /// A manager with one full view (the default).
    pub fn new() -> ViewManager {
        ViewManager::default()
    }

    /// A manager with no views (nothing is drawn until one is added).
    pub fn empty() -> ViewManager {
        ViewManager { views: HandleArena::new(), order: Vec::new(), surface_size: Size::new(0, 0), time: 0.0 }
    }

    fn rect_for(&self, layout: ViewLayout, current: Rectangle) -> Rectangle {
        let (w, h) = (self.surface_size.width.max(0), self.surface_size.height.max(0));
        match layout {
            ViewLayout::Full => Rectangle::new(0, 0, w, h),
            ViewLayout::LeftHalf => Rectangle::new(0, 0, w / 2, h),
            ViewLayout::RightHalf => Rectangle::new(w / 2, 0, w - w / 2, h),
            ViewLayout::Custom => current,
        }
    }

    fn push(&mut self, view: View) -> ViewId {
        let id = self.views.insert(view);
        self.order.push(id);
        id
    }

    /// Replaces every view with one view over the whole playfield (the .NET
    /// `ConfigureSingleFullView(zoom = 1, zOrder = 0)`).
    pub fn configure_single_full_view(&mut self, zoom: f32, z_order: i32) -> ViewId {
        self.clear_views();
        let mut v = View::new(self.rect_for(ViewLayout::Full, Rectangle::default()), zoom, z_order);
        v.layout = ViewLayout::Full;
        self.push(v)
    }

    /// Replaces every view with a left and a right half (the .NET
    /// `ConfigureVerticalSplit(leftZoom = 1, rightZoom = 1)`): split screen.
    pub fn configure_vertical_split(&mut self, left_zoom: f32, right_zoom: f32) -> (ViewId, ViewId) {
        self.clear_views();
        let mut left = View::new(self.rect_for(ViewLayout::LeftHalf, Rectangle::default()), left_zoom, 0);
        left.layout = ViewLayout::LeftHalf;
        let mut right = View::new(self.rect_for(ViewLayout::RightHalf, Rectangle::default()), right_zoom, 0);
        right.layout = ViewLayout::RightHalf;
        (self.push(left), self.push(right))
    }

    /// Adds a view over a screen rectangle (the .NET `AddView(targetRectPx, zoom = 1, zOrder = 0,
    /// worldBoundsPx = null)`); `world_bounds_px` limits its camera.
    pub fn add_view(&mut self, target_rect_px: Rectangle, zoom: f32, z_order: i32, world_bounds_px: Option<RectangleF>) -> ViewId {
        let mut v = View::new(target_rect_px, zoom, z_order);
        v.camera.set_world_bounds_px(world_bounds_px);
        self.push(v)
    }

    /// Puts a view back under a known id (for a developer's own save); replaces any view with
    /// that id and gives the old one back.
    pub fn insert_view_at(&mut self, id: ViewId, view: View) -> Option<View> {
        let old = self.views.insert_at(id, view);
        if !self.order.contains(&id) {
            self.order.push(id);
        }
        old
    }

    /// Removes a view and gives it back.
    pub fn remove_view(&mut self, id: ViewId) -> Option<View> {
        let v = self.views.remove(id)?;
        self.order.retain(|x| *x != id);
        Some(v)
    }

    /// Removes every view (the .NET `ClearViews`).
    pub fn clear_views(&mut self) {
        self.views.clear();
        self.order.clear();
    }

    /// Every view in the order added (the .NET `Views`).
    pub fn views(&self) -> Vec<(ViewId, &View)> {
        self.order.iter().filter_map(|id| self.views.get(*id).map(|v| (*id, v))).collect()
    }

    /// Every view in DRAWING order (by z order, lower first; equal z keeps the order added).
    pub fn views_by_z(&self) -> Vec<(ViewId, &View)> {
        let mut v = self.views();
        v.sort_by_key(|(_, view)| view.z_order());
        v
    }

    /// The view ids in the order added.
    pub fn view_ids(&self) -> Vec<ViewId> {
        self.order.clone()
    }

    /// The view at a position in the order added (the .NET `Views[index]`).
    pub fn view_at(&self, index: usize) -> Option<ViewId> {
        self.order.get(index).copied()
    }

    /// The first view (usually the only one).
    pub fn first_view(&self) -> Option<ViewId> {
        self.view_at(0)
    }

    /// A view.
    pub fn view(&self, id: ViewId) -> Option<&View> {
        self.views.get(id)
    }

    /// A view, to change.
    pub fn view_mut(&mut self, id: ViewId) -> Option<&mut View> {
        self.views.get_mut(id)
    }

    /// The number of views.
    pub fn len(&self) -> usize {
        self.views.len()
    }

    /// Whether there are no views.
    pub fn is_empty(&self) -> bool {
        self.views.is_empty()
    }

    /// The topmost view (highest z order; the last added among equals) whose screen rectangle
    /// holds a point - the view a pointer is over. Not in .NET.
    pub fn view_at_screen_px(&self, screen: Vector2) -> Option<ViewId> {
        self.views_by_z().into_iter().rev().find(|(_, v)| v.contains_screen_px(screen)).map(|(id, _)| id)
    }

    /// The playfield size the layouts are taken from.
    pub fn surface_size(&self) -> Size {
        self.surface_size
    }

    /// Tells the manager the playfield (render-resolution) size: every view whose layout is not
    /// `Custom` is laid out again.
    pub fn set_surface_size(&mut self, size: Size) {
        self.surface_size = Size::new(size.width.max(0), size.height.max(0));
        for id in self.order.clone() {
            let rect = match self.views.get(id) {
                Some(v) => self.rect_for(v.layout, v.viewport.target_rect_px()),
                None => continue,
            };
            if let Some(v) = self.views.get_mut(id) {
                v.viewport.set_target_rect_px(rect);
                v.sync_camera();
            }
        }
    }

    /// Limits every camera to world bounds (or lifts the limit). Not in .NET (where it is per
    /// camera, or the host's bind flag).
    pub fn limit_cameras_to_world_bounds(&mut self, bounds: Option<RectangleF>) {
        for (_, v) in self.views.iter_mut() {
            v.sync_camera();
            v.camera.set_world_bounds_px(bounds);
        }
    }

    /// The engine's simulated time at the last step (handed to layer contributors while drawing).
    pub fn time(&self) -> f64 {
        self.time
    }

    /// Sets the time (the engine's cycle step does this).
    pub fn set_time(&mut self, time: f64) {
        if time.is_finite() {
            self.time = time;
        }
    }

    /// Takes every view's events since the last call, view by view in the order added.
    pub fn take_events(&mut self) -> Vec<ViewEvent> {
        let mut out = Vec::new();
        for id in self.order.clone() {
            if let Some(v) = self.views.get_mut(id) {
                out.extend(v.viewport.take_events().into_iter().map(|event| ViewEvent { view: id, event }));
            }
        }
        out
    }

    /// Advances every view by one step: zoom animations, zoom anchors, smooth pans and follows.
    /// A camera's wrap TOPOLOGY comes from its followed sprite's layer, else from the active
    /// scene's first VISIBLE layer in insertion order (z order does not matter), as .NET.
    pub fn update(&mut self, delta_seconds: f64, scenes: &SceneManager, sprites: &dyn FollowTargetSource) {
        let default_layer = scenes.active().and_then(|s| s.layers().iter().find(|l| l.visible()));
        for id in self.order.clone() {
            let Some(view) = self.views.get_mut(id) else {
                continue;
            };
            let mut topology_layer = default_layer;
            let mut follow = None;
            if let Some(f) = view.camera.follow() {
                match f.target {
                    FollowTarget::Point(p) => follow = Some(FollowPosition { world_px: p, parallax: 1.0 }),
                    FollowTarget::Sprite(sprite) => {
                        if let Some(pos) = sprites.follow_target_position(sprite, scenes) {
                            let layer = pos.layer.and_then(|l| scenes.layer(l));
                            if layer.is_some() {
                                topology_layer = layer;
                            }
                            follow = Some(FollowPosition { world_px: pos.world_px, parallax: layer.map_or(1.0, |l| l.parallax()) });
                        }
                    }
                }
            }
            let wrap = match topology_layer.map(|l| l.wrap_periods()) {
                Some(Ok(p)) => p,
                Some(Err(e)) => {
                    crate::logging::warn_once(&format!("camera-wrap-topology:{:?}", topology_layer.map(|l| l.id())), &format!("A camera ignores its layer's wrapping: {e}"));
                    WrapPeriods::NONE
                }
                None => WrapPeriods::NONE,
            };
            view.update(delta_seconds, wrap, follow);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handle::Handle;
    use crate::scene::{CoordinateSystemType, LayerOptions};

    fn layer(parallax: f32) -> SceneLayer {
        SceneLayer::new(10, 10, LayerOptions { parallax, ..LayerOptions::default() })
    }

    #[test]
    fn starts_with_one_full_view_that_follows_the_surface() {
        let mut m = ViewManager::new();
        assert_eq!(m.len(), 1);
        let id = m.first_view().unwrap();
        assert_eq!(m.view(id).unwrap().layout(), ViewLayout::Full);
        m.set_surface_size(Size::new(1280, 720));
        assert_eq!(m.view(id).unwrap().viewport().target_rect_px(), Rectangle::new(0, 0, 1280, 720));
        assert_eq!(m.view(id).unwrap().camera().visible_size_px().width, 1280.0);
        m.set_surface_size(Size::new(-5, 10));
        assert_eq!(m.surface_size(), Size::new(0, 10));
        assert!(ViewManager::empty().is_empty());
    }

    #[test]
    fn split_and_custom_views() {
        let mut m = ViewManager::new();
        m.set_surface_size(Size::new(1601, 300));
        let (l, r) = m.configure_vertical_split(1.0, 2.0);
        assert_eq!(m.len(), 2);
        assert_eq!(m.view(l).unwrap().viewport().target_rect_px(), Rectangle::new(0, 0, 800, 300));
        assert_eq!(m.view(r).unwrap().viewport().target_rect_px(), Rectangle::new(800, 0, 801, 300));
        assert_eq!(m.view(r).unwrap().viewport().zoom(), 2.0);
        let c = m.add_view(Rectangle::new(800, 0, 800, 300), 1.0, 10, Some(RectangleF::new(0.0, 0.0, 5000.0, 5000.0)));
        assert_eq!(m.view(c).unwrap().camera().world_bounds_px(), Some(RectangleF::new(0.0, 0.0, 5000.0, 5000.0)));
        m.set_surface_size(Size::new(100, 100));
        assert_eq!(m.view(c).unwrap().viewport().target_rect_px(), Rectangle::new(800, 0, 800, 300));
        assert_eq!(m.views_by_z().last().unwrap().0, c);
        assert_eq!(m.view_at_screen_px(Vector2::new(850.0, 10.0)), Some(c));
        assert_eq!(m.view_at_screen_px(Vector2::new(10.0, 10.0)), Some(l));
        assert_eq!(m.view_at_screen_px(Vector2::new(10.0, 1000.0)), None);
        assert_eq!(m.view_at(2), Some(c));
        assert!(m.remove_view(c).is_some());
        assert!(m.remove_view(c).is_none());
        let only = m.configure_single_full_view(2.0, 3);
        assert_eq!(m.view_ids(), vec![only]);
        assert_eq!(m.view(only).unwrap().z_order(), 3);
        m.clear_views();
        assert!(m.is_empty());
    }

    #[test]
    fn conversions_round_trip_with_parallax_and_zoom() {
        let mut v = View::new(Rectangle::new(100, 50, 400, 300), 2.0, 0);
        v.camera_mut().snap_to(Vector2::new(30.0, -20.0));
        v.viewport_mut().set_screen_offset_px(Vector2::new(4.0, 6.0));
        for parallax in [1.0, 0.5, 0.0, 2.0] {
            let l = layer(parallax);
            for s in [Vector2::new(100.0, 50.0), Vector2::new(333.0, 123.0), Vector2::new(-50.0, 900.0)] {
                let w = v.screen_px_to_world_px(&l, s);
                assert!((v.world_px_to_screen_px(&l, w) - s).length() < 1e-3);
                assert!((v.world_to_screen_transform(parallax).transform_point(w) - s).length() < 1e-3);
                assert!((v.screen_to_world_transform(parallax).transform_point(s) - w).length() < 1e-3);
            }
        }
        let l = layer(1.0);
        // The view's top-left (plus offset) shows the camera position.
        assert_eq!(v.screen_px_to_world_px(&l, Vector2::new(104.0, 56.0)), Vector2::new(30.0, -20.0));
        let wr = RectangleF::new(30.0, -20.0, 10.0, 10.0);
        let sr = v.world_rect_to_screen_rect(&l, wr);
        assert_eq!(sr, RectangleF::new(104.0, 56.0, 20.0, 20.0));
        assert_eq!(v.screen_rect_to_world_rect(&l, sr), wr);
        assert_eq!(v.visible_world_rect_px(1.0), RectangleF::new(30.0, -20.0, 200.0, 150.0));
        assert_eq!(v.visible_world_rect_px(0.0), RectangleF::new(0.0, 0.0, 200.0, 150.0));
        // Picking a cell: world (30 + 32, -20 + 0) is in cell (1, -1).
        assert_eq!(v.screen_px_to_grid(&l, Vector2::new(104.0 + 64.0, 56.0)), Point::new(1, -1));
        assert_eq!(v.screen_px_to_tile_cell(&l, Vector2::new(104.0 + 64.0, 56.0)), None);
        assert_eq!(v.screen_px_to_tile_cell(&l, Vector2::new(104.0 + 64.0, 56.0 + 60.0)), Some(Point::new(1, 0)));
        assert!((v.screen_px_to_grid_position(&l, Vector2::new(104.0, 56.0)) - Vector2::new(30.0 / 32.0, -20.0 / 32.0)).length() < 1e-5);
        assert!(v.contains_screen_px(Vector2::new(100.0, 50.0)));
        assert!(!v.contains_screen_px(Vector2::new(500.0, 50.0)));
    }

    #[test]
    fn zoom_around_a_screen_point_keeps_the_world_point_under_it() {
        let l = layer(1.0);
        let mut v = View::new(Rectangle::new(0, 0, 800, 600), 1.0, 0);
        v.camera_mut().snap_to(Vector2::new(100.0, 100.0));
        let screen = Vector2::new(600.0, 150.0);
        let world = v.screen_px_to_world_px(&l, screen);
        v.camera_mut().pan_to(Vector2::new(9999.0, 0.0), 10.0);
        v.camera_mut().follow_centered(FollowTarget::Point(Vector2::ZERO), None, false);
        v.camera_mut().pan_to(Vector2::new(9999.0, 0.0), 10.0);
        v.camera_mut().follow_centered(FollowTarget::Point(Vector2::new(5.0, 5.0)), None, false);
        v.zoom_around_screen_point(&l, screen, 4.0, 0.75);
        assert!(v.zoom_anchor().is_some());
        let mut steps = 0;
        while v.viewport().is_zooming() {
            v.update(1.0 / 60.0, WrapPeriods::NONE, Some(FollowPosition { world_px: Vector2::new(5.0, 5.0), parallax: 1.0 }));
            assert!((v.screen_px_to_world_px(&l, screen) - world).length() < 1e-2, "step {steps}");
            steps += 1;
        }
        assert_eq!(v.viewport().zoom(), 4.0);
        assert!(v.zoom_anchor().is_none());
        assert!(v.camera().is_following());
        // Instant, clamped to the limits.
        v.zoom_around_screen_point(&l, screen, 100.0, 0.0);
        assert_eq!(v.viewport().zoom(), 8.0);
        assert!((v.screen_px_to_world_px(&l, screen) - world).length() < 1e-2);
        assert!(v.zoom_anchor().is_none());
        v.zoom_around_screen_point(&l, Vector2::new(f32::NAN, 0.0), 2.0, 0.0);
        assert_eq!(v.viewport().zoom(), 8.0);
    }

    struct OneSprite(SpriteId, LayerId, Vector2);

    impl FollowTargetSource for OneSprite {
        fn follow_target_position(&self, sprite: SpriteId, _scenes: &SceneManager) -> Option<FollowTargetPosition> {
            (sprite == self.0).then_some(FollowTargetPosition { layer: Some(self.1), world_px: self.2 })
        }
    }

    #[test]
    fn update_follows_sprites_and_takes_the_wrap_topology() {
        let mut scenes = SceneManager::new();
        let s = scenes.create_scene();
        let hidden = scenes.scene_mut(s).unwrap().add_layer(4, 4, 100.0, 100.0, 0, 1.0, CoordinateSystemType::Orthogonal);
        scenes.layer_mut(hidden).unwrap().set_visible(false);
        let ground = scenes.scene_mut(s).unwrap().add_layer(10, 10, 100.0, 100.0, 5, 1.0, CoordinateSystemType::Orthogonal);
        scenes.layer_mut(ground).unwrap().set_wrap_horizontally(true);
        let mut m = ViewManager::new();
        m.set_surface_size(Size::new(200, 200));
        let id = m.first_view().unwrap();
        m.update(0.1, &scenes, &NoFollowTargets);
        // The first VISIBLE layer gives the topology.
        assert_eq!(m.view(id).unwrap().camera().wrap_periods().column, Some(Vector2::new(1000.0, 0.0)));

        let sprite: SpriteId = Handle::from_parts(4, 0);
        m.view_mut(id).unwrap().camera_mut().follow_centered(FollowTarget::Sprite(sprite), None, true);
        m.update(0.1, &scenes, &OneSprite(sprite, ground, Vector2::new(500.0, 300.0)));
        assert_eq!(m.view(id).unwrap().camera().center_px(), Vector2::new(500.0, 300.0));
        // An unknown sprite: the camera holds.
        m.update(0.1, &scenes, &NoFollowTargets);
        assert_eq!(m.view(id).unwrap().camera().center_px(), Vector2::new(500.0, 300.0));
        // A bad topology (odd flat-top hex columns) is ignored, with a warning.
        let hex = scenes.scene_mut(s).unwrap().add_layer(5, 4, 32.0, 32.0, 0, 1.0, CoordinateSystemType::HexAxialFlatTop);
        scenes.layer_mut(hex).unwrap().set_wrap_horizontally(true);
        m.update(0.1, &scenes, &OneSprite(sprite, hex, Vector2::ZERO));
        assert_eq!(m.view(id).unwrap().camera().wrap_periods(), WrapPeriods::NONE);
        // A point follow needs no source.
        m.view_mut(id).unwrap().camera_mut().follow_centered(FollowTarget::Point(Vector2::new(10.0, 10.0)), None, true);
        m.update(0.1, &scenes, &NoFollowTargets);
        assert_eq!(m.view(id).unwrap().camera().center_px(), Vector2::new(10.0, 10.0));
    }

    #[test]
    fn events_are_collected_per_view() {
        let mut m = ViewManager::empty();
        let a = m.add_view(Rectangle::new(0, 0, 10, 10), 1.0, 0, None);
        let b = m.add_view(Rectangle::new(0, 0, 10, 10), 1.0, 0, None);
        m.view_mut(b).unwrap().viewport_mut().snap_zoom(2.0);
        m.view_mut(a).unwrap().viewport_mut().resize(20, 20);
        let events = m.take_events();
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].view, a);
        assert_eq!(events[1], ViewEvent { view: b, event: ViewportEvent::ZoomChanged { old: 1.0, new: 2.0 } });
        assert!(m.take_events().is_empty());
        m.set_time(f64::NAN);
        m.set_time(3.5);
        assert_eq!(m.time(), 3.5);
    }

    #[test]
    fn limits_apply_to_every_camera() {
        let mut m = ViewManager::new();
        m.set_surface_size(Size::new(100, 100));
        let id = m.first_view().unwrap();
        m.view_mut(id).unwrap().camera_mut().snap_to(Vector2::new(-500.0, -500.0));
        m.limit_cameras_to_world_bounds(Some(RectangleF::new(0.0, 0.0, 1000.0, 1000.0)));
        assert_eq!(m.view(id).unwrap().camera().position_px(), Vector2::ZERO);
        m.limit_cameras_to_world_bounds(None);
        assert_eq!(m.view(id).unwrap().camera().world_bounds_px(), None);
    }

    #[test]
    fn state_round_trips_through_the_public_api() {
        let mut m = ViewManager::new();
        m.set_surface_size(Size::new(640, 480));
        let (l, r) = m.configure_vertical_split(1.0, 1.5);
        m.add_view(Rectangle::new(10, 10, 100, 100), 3.0, 9, None);
        m.view_mut(l).unwrap().camera_mut().snap_to(Vector2::new(12.0, 34.0));
        m.view_mut(r).unwrap().set_name(Some("player two"));
        m.view_mut(r).unwrap().camera_mut().follow_centered(FollowTarget::Point(Vector2::new(1.0, 2.0)), Some(2.0), false);
        m.view_mut(r).unwrap().set_zoom_anchor(Some(ZoomAnchor { world_px: Vector2::ONE, screen_px: Vector2::ONE, parallax: 1.0 }));
        m.set_time(7.25);
        m.take_events();

        let mut copy = ViewManager::empty();
        copy.set_surface_size(m.surface_size());
        copy.set_time(m.time());
        for (id, view) in m.views() {
            let mut v = View::new(view.viewport().target_rect_px(), 1.0, 0);
            v.set_viewport(view.viewport().clone());
            v.set_camera(view.camera().clone());
            v.set_z_order(view.z_order());
            v.set_layout(view.layout());
            v.set_zoom_anchor(view.zoom_anchor());
            v.set_name(view.name());
            copy.insert_view_at(id, v);
        }
        copy.take_events();
        assert_eq!(copy.view_ids(), m.view_ids());
        assert_eq!(copy.time(), 7.25);
        for id in m.view_ids() {
            assert_eq!(copy.view(id), m.view(id));
        }
    }
}
