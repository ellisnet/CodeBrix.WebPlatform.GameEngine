//! [`Camera`]: where a view looks in the world - instant moves, smooth pans, following a target,
//! a dead zone, and limits to the world's bounds (wrap-aware).

use crate::ids::SpriteId;
use crate::math::{Rectangle, RectangleF, SizeF, Vector2};
use crate::movement::easing::{ease, EasingKind};
use crate::scene::{SceneLayer, WrapPeriods};

/// How fast a camera follows by default (the .NET `FollowLerpPerSecond`, 8).
pub const DEFAULT_FOLLOW_LERP_PER_SECOND: f32 = 8.0;

/// What a camera follows. A sprite is found each step through the view manager's
/// [`FollowTargetSource`](super::FollowTargetSource); a point is moved by the game itself
/// ([`Camera::set_follow_point`]) - the closure-free form of the .NET `Follow(func)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FollowTarget {
    /// A world point (on a parallax-1 layer).
    Point(Vector2),
    /// A sprite (its centre, on its own layer).
    Sprite(SpriteId),
}

/// Which axes a follow moves (the .NET `FollowCentered`, `FollowCenteredX`, `FollowCenteredY`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FollowAxes {
    /// Both axes.
    #[default]
    Both,
    /// Only x (the camera's y stays where it is).
    XOnly,
    /// Only y.
    YOnly,
}

/// A follow in force (readable and settable).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraFollow {
    /// What is followed.
    pub target: FollowTarget,
    /// How fast the gap closes per second (soft follow); ignored by a hard follow.
    pub lerp_per_second: f32,
    /// A hard follow keeps the target exactly in place; a soft one eases.
    pub hard: bool,
    /// Which axes move.
    pub axes: FollowAxes,
}

/// A smooth camera move in progress (readable and settable).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum CameraMotion {
    /// None.
    #[default]
    None,
    /// Moving the position towards a target at a constant speed (the .NET `PanTo(speed)`).
    PanAtSpeed {
        /// The position (top-left) aimed at.
        target: Vector2,
        /// World pixels per second.
        speed_px_per_second: f32,
    },
    /// A fixed-duration eased move (the .NET `PanToOverDuration`), landing exactly.
    PanTween {
        /// The position when it started.
        from: Vector2,
        /// The position it ends on.
        to: Vector2,
        /// Its length in seconds.
        duration_seconds: f64,
        /// The seconds already run.
        elapsed_seconds: f64,
        /// The curve.
        easing: EasingKind,
    },
}

/// Where a followed target is this step: a world point and the parallax of the layer it is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FollowPosition {
    /// The target's centre in its layer's world pixels.
    pub world_px: Vector2,
    /// Its layer's parallax (1 for a plain point).
    pub parallax: f32,
}

/// Where a view looks (the .NET `Camera`). Its POSITION is the world point (on a parallax-1
/// layer) at the view's TOP-LEFT corner; a layer with parallax `p` sees it at `position * p`.
///
/// Every move is clamped to [`world_bounds_px`](Self::world_bounds_px) unless that is `None`
/// (the .NET `Empty`): the visible world stays inside the bounds, and is centred on them when it
/// is larger. On a periodic layer the clamping happens in the PERIOD-VECTOR basis: a wrapped axis
/// is free, a non-wrapped one still clamps, and the camera moves continuously across seams.
///
/// What cancels what: a smooth pan stops a follow and a follow stops a smooth pan; an instant
/// move (`snap_to`, `center_on`, `pan_by`) stops a smooth pan but keeps a follow.
#[derive(Clone, Debug, PartialEq)]
pub struct Camera {
    position_px: Vector2,
    world_bounds_px: Option<RectangleF>,
    motion: CameraMotion,
    follow: Option<CameraFollow>,
    follow_lerp_per_second: f32,
    dead_zone_px: Option<Rectangle>,
    view_size_px: SizeF,
    visible_size_px: SizeF,
    wrap: WrapPeriods,
}

impl Default for Camera {
    fn default() -> Self {
        Camera {
            position_px: Vector2::ZERO,
            world_bounds_px: None,
            motion: CameraMotion::None,
            follow: None,
            follow_lerp_per_second: DEFAULT_FOLLOW_LERP_PER_SECOND,
            dead_zone_px: None,
            view_size_px: SizeF::new(0.0, 0.0),
            visible_size_px: SizeF::new(0.0, 0.0),
            wrap: WrapPeriods::NONE,
        }
    }
}

fn clamp_axis(value: f32, min: f32, size: f32, visible: f32) -> f32 {
    if visible >= size {
        min + (size - visible) / 2.0
    } else {
        value.clamp(min, min + size - visible)
    }
}

impl Camera {
    /// A camera at the world origin with no bounds.
    pub fn new() -> Camera {
        Camera::default()
    }

    /// The world point at the view's top-left (the .NET read-only `PositionPx`; move the camera
    /// with the methods).
    pub fn position_px(&self) -> Vector2 {
        self.position_px
    }

    /// Sets the position EXACTLY, without clamping or cancelling anything - for a developer's own
    /// save. Game code moves the camera with [`snap_to`](Self::snap_to) and the others.
    pub fn set_position_px(&mut self, position: Vector2) {
        if position.is_finite() {
            self.position_px = position;
        }
    }

    /// The world point at the view's centre.
    pub fn center_px(&self) -> Vector2 {
        self.position_px + self.visible_size_px.to_vector2() / 2.0
    }

    /// The world bounds the camera keeps inside, or `None` for no limit.
    pub fn world_bounds_px(&self) -> Option<RectangleF> {
        self.world_bounds_px
    }

    /// Sets the world bounds (an empty rectangle means no limit) and clamps at once.
    pub fn set_world_bounds_px(&mut self, bounds: Option<RectangleF>) {
        self.world_bounds_px = bounds.filter(|b| !b.is_empty());
        self.position_px = self.clamp_position(self.position_px);
    }

    /// The smooth move in progress.
    pub fn motion(&self) -> CameraMotion {
        self.motion
    }

    /// Replaces the smooth move (for a developer's own save).
    pub fn set_motion(&mut self, motion: CameraMotion) {
        self.motion = motion;
    }

    /// Stops a smooth move where it is.
    pub fn cancel_motion(&mut self) {
        self.motion = CameraMotion::None;
    }

    /// Whether a smooth move is running.
    pub fn is_moving(&self) -> bool {
        self.motion != CameraMotion::None
    }

    /// The follow in force.
    pub fn follow(&self) -> Option<CameraFollow> {
        self.follow
    }

    /// Replaces the follow (for a developer's own save).
    pub fn set_follow(&mut self, follow: Option<CameraFollow>) {
        self.follow = follow;
    }

    /// Whether the camera follows something.
    pub fn is_following(&self) -> bool {
        self.follow.is_some()
    }

    /// How fast a soft follow closes the gap by default (8).
    pub fn follow_lerp_per_second(&self) -> f32 {
        self.follow_lerp_per_second
    }

    /// Sets the default follow speed (finite and above zero; others are ignored).
    pub fn set_follow_lerp_per_second(&mut self, lerp_per_second: f32) {
        if lerp_per_second.is_finite() && lerp_per_second > 0.0 {
            self.follow_lerp_per_second = lerp_per_second;
        }
    }

    /// The dead zone: a rectangle in VIEW pixels (0, 0 = the view's top-left) inside which a
    /// followed target moves without moving the camera (the .NET `DeadZonePx`). `None` keeps the
    /// target centred.
    pub fn dead_zone_px(&self) -> Option<Rectangle> {
        self.dead_zone_px
    }

    /// Sets the dead zone.
    pub fn set_dead_zone_px(&mut self, dead_zone: Option<Rectangle>) {
        self.dead_zone_px = dead_zone;
    }

    /// The view's size in screen pixels, as the view last told the camera.
    pub fn view_size_px(&self) -> SizeF {
        self.view_size_px
    }

    /// The world size the view shows (screen size / zoom), as the view last told the camera.
    pub fn visible_size_px(&self) -> SizeF {
        self.visible_size_px
    }

    /// Tells the camera its view's screen size and visible world size (the view does this every
    /// step and whenever it hands out the camera to change).
    pub fn set_view_metrics(&mut self, view_size_px: SizeF, visible_size_px: SizeF) {
        self.view_size_px = view_size_px;
        self.visible_size_px = visible_size_px;
    }

    /// The period vectors of the layer the camera's topology comes from (set by the view each
    /// step: the followed sprite's layer, else the scene's first visible layer).
    pub fn wrap_periods(&self) -> WrapPeriods {
        self.wrap
    }

    /// Sets the wrap topology.
    pub fn set_wrap_periods(&mut self, periods: WrapPeriods) {
        self.wrap = periods;
    }

    // ---- instant moves ------------------------------------------------------------------

    /// Moves at once so the view's top-left is `position` (clamped); stops a smooth pan.
    pub fn snap_to(&mut self, position: Vector2) {
        if !position.is_finite() {
            return;
        }
        self.motion = CameraMotion::None;
        self.position_px = self.clamp_position(position);
    }

    /// Moves at once so the view's centre is `world` (clamped).
    pub fn center_on(&mut self, world: Vector2) {
        self.snap_to(world - self.visible_size_px.to_vector2() / 2.0);
    }

    /// Centres on a grid position of a layer (its cell's centre), parallax included.
    pub fn center_on_grid(&mut self, layer: &SceneLayer, grid: Vector2) {
        let world = layer.grid_to_world_px(grid) + layer.tile_size().to_vector2() / 2.0;
        self.snap_to(self.position_for_center(world, layer.parallax()));
    }

    /// Moves by an offset at once.
    pub fn pan_by(&mut self, delta: Vector2) {
        self.snap_to(self.position_px + delta);
    }

    // ---- smooth moves -------------------------------------------------------------------

    /// Pans the top-left towards `position` at `speed_px_per_second`; stops a follow. A speed
    /// that is not finite and above zero snaps.
    pub fn pan_to(&mut self, position: Vector2, speed_px_per_second: f32) {
        if !position.is_finite() {
            return;
        }
        self.follow = None;
        if !(speed_px_per_second.is_finite() && speed_px_per_second > 0.0) {
            self.snap_to(position);
            return;
        }
        self.motion = CameraMotion::PanAtSpeed { target: position, speed_px_per_second };
    }

    /// Pans the centre towards `world` at a speed.
    pub fn pan_center_to(&mut self, world: Vector2, speed_px_per_second: f32) {
        self.pan_to(world - self.visible_size_px.to_vector2() / 2.0, speed_px_per_second);
    }

    /// Pans the top-left to `position` in exactly `seconds` (eased in and out, landing exactly);
    /// stops a follow. Zero or fewer seconds snaps.
    pub fn pan_to_over_duration(&mut self, position: Vector2, seconds: f64) {
        if !position.is_finite() {
            return;
        }
        self.follow = None;
        if !(seconds.is_finite() && seconds > 0.0) {
            self.snap_to(position);
            return;
        }
        self.motion = CameraMotion::PanTween {
            from: self.position_px,
            to: position,
            duration_seconds: seconds,
            elapsed_seconds: 0.0,
            easing: EasingKind::EaseInOutQuad,
        };
    }

    /// Pans the centre to `world` in exactly `seconds`.
    pub fn pan_center_to_over_duration(&mut self, world: Vector2, seconds: f64) {
        self.pan_to_over_duration(world - self.visible_size_px.to_vector2() / 2.0, seconds);
    }

    /// Pans so a grid position's cell is centred, in exactly `seconds` (parallax included).
    pub fn pan_to_grid_over_duration(&mut self, layer: &SceneLayer, grid: Vector2, seconds: f64) {
        let world = layer.grid_to_world_px(grid) + layer.tile_size().to_vector2() / 2.0;
        self.pan_to_over_duration(self.position_for_center(world, layer.parallax()), seconds);
    }

    // ---- following ----------------------------------------------------------------------

    fn start_follow(&mut self, target: FollowTarget, lerp_per_second: Option<f32>, hard: bool, axes: FollowAxes) {
        let lerp = lerp_per_second.filter(|s| s.is_finite() && *s > 0.0).unwrap_or(self.follow_lerp_per_second);
        self.motion = CameraMotion::None;
        self.follow = Some(CameraFollow { target, lerp_per_second: lerp, hard, axes });
    }

    /// Follows a target, keeping it centred (or inside the dead zone) (the .NET
    /// `FollowCentered(movable, speed, hard)`): `lerp_per_second` `None` uses the default speed.
    pub fn follow_centered(&mut self, target: FollowTarget, lerp_per_second: Option<f32>, hard: bool) {
        self.start_follow(target, lerp_per_second, hard, FollowAxes::Both);
    }

    /// Follows on x only (the .NET `FollowCenteredX`).
    pub fn follow_centered_x(&mut self, target: FollowTarget, lerp_per_second: Option<f32>, hard: bool) {
        self.start_follow(target, lerp_per_second, hard, FollowAxes::XOnly);
    }

    /// Follows on y only (the .NET `FollowCenteredY`).
    pub fn follow_centered_y(&mut self, target: FollowTarget, lerp_per_second: Option<f32>, hard: bool) {
        self.start_follow(target, lerp_per_second, hard, FollowAxes::YOnly);
    }

    /// Moves a followed POINT (false when the camera follows no point).
    pub fn set_follow_point(&mut self, world: Vector2) -> bool {
        match &mut self.follow {
            Some(CameraFollow { target: FollowTarget::Point(p), .. }) => {
                *p = world;
                true
            }
            _ => false,
        }
    }

    /// Stops following (the .NET `ClearFollow`).
    pub fn clear_follow(&mut self) {
        self.follow = None;
    }

    // ---- arithmetic ---------------------------------------------------------------------

    /// The position that puts a world point of a layer with this parallax at the view's centre.
    pub fn position_for_center(&self, world: Vector2, parallax: f32) -> Vector2 {
        let p = if parallax.is_finite() && parallax.abs() > 1e-6 { parallax } else { 1.0 };
        (world - self.visible_size_px.to_vector2() / 2.0) / p
    }

    /// A position clamped to the world bounds (see the type's documentation).
    pub fn clamp_position(&self, position: Vector2) -> Vector2 {
        let Some(b) = self.world_bounds_px else {
            return position;
        };
        let v = self.visible_size_px;
        match (self.wrap.column, self.wrap.row) {
            (None, None) => Vector2::new(clamp_axis(position.x, b.x, b.width, v.width), clamp_axis(position.y, b.y, b.height, v.height)),
            (Some(_), Some(_)) => position,
            (Some(period), None) | (None, Some(period)) => {
                // Clamp the centre along the normal of the one free (wrapped) direction.
                let n = Vector2::new(-period.y, period.x).normalized();
                if n == Vector2::ZERO {
                    return position;
                }
                let half = v.to_vector2() / 2.0;
                let c = position + half;
                let (cx0, cx1) = if v.width >= b.width { (b.center().x, b.center().x) } else { (b.left() + half.x, b.right() - half.x) };
                let (cy0, cy1) = if v.height >= b.height { (b.center().y, b.center().y) } else { (b.top() + half.y, b.bottom() - half.y) };
                let along = [cx0 * n.x + cy0 * n.y, cx1 * n.x + cy0 * n.y, cx0 * n.x + cy1 * n.y, cx1 * n.x + cy1 * n.y];
                let lo = along.iter().copied().fold(f32::INFINITY, f32::min);
                let hi = along.iter().copied().fold(f32::NEG_INFINITY, f32::max);
                let s = c.dot(n);
                let clamped = s.clamp(lo, hi);
                c + n * (clamped - s) - half
            }
        }
    }

    /// Advances a smooth move and a follow by one step, then clamps. `follow_target` is where the
    /// followed target is now (`None`: it could not be found this step - the camera holds).
    pub fn update(&mut self, delta_seconds: f64, follow_target: Option<FollowPosition>) {
        let dt = crate::math::finite_or_zero(delta_seconds).max(0.0);
        match self.motion {
            CameraMotion::None => {}
            CameraMotion::PanAtSpeed { target, speed_px_per_second } => {
                let target = self.clamp_position(target);
                let to_go = target - self.position_px;
                let step = speed_px_per_second * dt as f32;
                if to_go.length() <= step {
                    self.position_px = target;
                    self.motion = CameraMotion::None;
                } else {
                    self.position_px += to_go.normalized() * step;
                }
            }
            CameraMotion::PanTween { from, to, duration_seconds, elapsed_seconds, easing } => {
                let elapsed = elapsed_seconds + dt;
                if elapsed >= duration_seconds {
                    self.position_px = to;
                    self.motion = CameraMotion::None;
                } else {
                    let t = ease(easing, elapsed / duration_seconds) as f32;
                    self.position_px = from.lerp(to, t);
                    self.motion = CameraMotion::PanTween { from, to, duration_seconds, elapsed_seconds: elapsed, easing };
                }
            }
        }
        if let (Some(follow), Some(target)) = (self.follow, follow_target) {
            if target.world_px.is_finite() {
                self.apply_follow(follow, target, dt);
            }
        }
        self.position_px = self.clamp_position(self.position_px);
    }

    fn apply_follow(&mut self, follow: CameraFollow, target: FollowPosition, dt: f64) {
        let p = if target.parallax.is_finite() && target.parallax.abs() > 1e-6 { target.parallax } else { 1.0 };
        let half = self.visible_size_px.to_vector2() / 2.0;
        // The image of the target nearest the view's centre (no backwards scroll across a seam).
        let centre_on_layer = self.position_px * p + half;
        let w = self.wrap.nearest_image(target.world_px, centre_on_layer);
        let current = self.position_px;
        let mut desired = self.position_for_center(w, p);
        if let Some(dz) = self.dead_zone_px {
            let zoom = if self.visible_size_px.width > 0.0 { self.view_size_px.width / self.visible_size_px.width } else { 1.0 };
            let zoom = if zoom.is_finite() && zoom > 0.0 { zoom } else { 1.0 };
            let rel = w - current * p;
            let (l, r) = (dz.x as f32 / zoom, (dz.x + dz.width) as f32 / zoom);
            let (t, b) = (dz.y as f32 / zoom, (dz.y + dz.height) as f32 / zoom);
            desired.x = if rel.x < l { (w.x - l) / p } else if rel.x > r { (w.x - r) / p } else { current.x };
            desired.y = if rel.y < t { (w.y - t) / p } else if rel.y > b { (w.y - b) / p } else { current.y };
        }
        match follow.axes {
            FollowAxes::Both => {}
            FollowAxes::XOnly => desired.y = current.y,
            FollowAxes::YOnly => desired.x = current.x,
        }
        self.position_px = if follow.hard {
            desired
        } else {
            let k = (1.0 - (-(follow.lerp_per_second as f64) * dt).exp()) as f32;
            current + (desired - current) * k
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handle::Handle;
    use crate::scene::LayerOptions;

    fn camera(view: f32) -> Camera {
        let mut c = Camera::new();
        c.set_view_metrics(SizeF::new(view, view), SizeF::new(view, view));
        c
    }

    #[test]
    fn instant_moves_and_centering() {
        let mut c = camera(100.0);
        c.snap_to(Vector2::new(-800.0, -100.0));
        assert_eq!(c.position_px(), Vector2::new(-800.0, -100.0));
        c.center_on(Vector2::new(50.0, 50.0));
        assert_eq!(c.position_px(), Vector2::ZERO);
        assert_eq!(c.center_px(), Vector2::new(50.0, 50.0));
        c.pan_by(Vector2::new(10.0, -5.0));
        assert_eq!(c.position_px(), Vector2::new(10.0, -5.0));
        c.snap_to(Vector2::new(f32::NAN, 0.0));
        assert_eq!(c.position_px(), Vector2::new(10.0, -5.0));
        let layer = SceneLayer::new(10, 10, LayerOptions { tile_width: 20.0, tile_height: 20.0, ..LayerOptions::default() });
        c.center_on_grid(&layer, Vector2::new(2.0, 3.0));
        assert_eq!(c.center_px(), Vector2::new(50.0, 70.0));
    }

    #[test]
    fn bounds_clamp_and_centre_when_too_small() {
        let mut c = camera(100.0);
        c.set_world_bounds_px(Some(RectangleF::new(0.0, 0.0, 1000.0, 50.0)));
        c.snap_to(Vector2::new(-50.0, 0.0));
        assert_eq!(c.position_px(), Vector2::new(0.0, -25.0));
        c.snap_to(Vector2::new(5000.0, 0.0));
        assert_eq!(c.position_px().x, 900.0);
        c.set_world_bounds_px(Some(RectangleF::default()));
        assert_eq!(c.world_bounds_px(), None);
        c.snap_to(Vector2::new(5000.0, 0.0));
        assert_eq!(c.position_px().x, 5000.0);
    }

    #[test]
    fn wrapped_axes_are_free_and_others_still_clamp() {
        let mut c = camera(100.0);
        c.set_world_bounds_px(Some(RectangleF::new(0.0, 0.0, 1000.0, 500.0)));
        c.set_wrap_periods(WrapPeriods { column: Some(Vector2::new(1000.0, 0.0)), row: None });
        c.snap_to(Vector2::new(-3000.0, 900.0));
        assert_eq!(c.position_px(), Vector2::new(-3000.0, 400.0));
        c.set_wrap_periods(WrapPeriods { column: Some(Vector2::new(1000.0, 0.0)), row: Some(Vector2::new(0.0, 500.0)) });
        c.snap_to(Vector2::new(-3000.0, 9000.0));
        assert_eq!(c.position_px(), Vector2::new(-3000.0, 9000.0));
        // A diagonal period: motion along it is free, across it clamps.
        c.set_wrap_periods(WrapPeriods { column: Some(Vector2::new(100.0, 100.0)), row: None });
        c.snap_to(Vector2::new(5150.0, 5150.0));
        let centre = c.center_px();
        assert!((centre.x - 5200.0).abs() < 1e-2 && (centre.y - 5200.0).abs() < 1e-2, "{centre:?}");
        // Centre (0, 2000) is too far across the period: it is pulled back to y - x = 400.
        c.snap_to(Vector2::new(-50.0, 1950.0));
        let centre = c.center_px();
        assert!((centre.y - centre.x - 400.0).abs() < 1e-2, "{centre:?}");
        assert!((centre - Vector2::new(800.0, 1200.0)).length() < 1e-2, "{centre:?}");
    }

    #[test]
    fn pans_land_and_stop_a_follow() {
        let mut c = camera(100.0);
        c.follow_centered(FollowTarget::Point(Vector2::ZERO), None, false);
        c.pan_to(Vector2::new(100.0, 0.0), 50.0);
        assert!(!c.is_following());
        c.update(1.0, None);
        assert_eq!(c.position_px(), Vector2::new(50.0, 0.0));
        c.update(1.5, None);
        assert_eq!(c.position_px(), Vector2::new(100.0, 0.0));
        assert!(!c.is_moving());
        c.pan_to_over_duration(Vector2::new(0.0, 0.0), 1.0);
        c.update(0.5, None);
        assert_eq!(c.position_px(), Vector2::new(50.0, 0.0));
        c.update(0.5, None);
        assert_eq!(c.position_px(), Vector2::ZERO);
        c.pan_center_to(Vector2::new(50.0, 50.0), 0.0);
        assert_eq!(c.position_px(), Vector2::ZERO);
        c.pan_center_to_over_duration(Vector2::new(150.0, 50.0), -1.0);
        assert_eq!(c.position_px(), Vector2::new(100.0, 0.0));
        let layer = SceneLayer::new(10, 10, LayerOptions::default());
        c.pan_to_grid_over_duration(&layer, Vector2::new(0.0, 0.0), 0.25);
        c.update(0.25, None);
        assert_eq!(c.center_px(), Vector2::new(16.0, 16.0));
        // An instant move stops a pan but keeps a follow.
        c.pan_to(Vector2::new(500.0, 0.0), 1.0);
        c.snap_to(Vector2::ZERO);
        assert!(!c.is_moving());
        c.follow_centered(FollowTarget::Point(Vector2::ZERO), None, true);
        c.snap_to(Vector2::new(3.0, 3.0));
        assert!(c.is_following());
    }

    #[test]
    fn follows_hard_soft_and_by_axis() {
        let mut c = camera(100.0);
        c.follow_centered(FollowTarget::Point(Vector2::new(500.0, 300.0)), None, true);
        c.update(1.0 / 60.0, Some(FollowPosition { world_px: Vector2::new(500.0, 300.0), parallax: 1.0 }));
        assert_eq!(c.center_px(), Vector2::new(500.0, 300.0));
        c.follow_centered(FollowTarget::Point(Vector2::ZERO), Some(8.0), false);
        assert_eq!(c.follow().unwrap().lerp_per_second, 8.0);
        c.update(1.0 / 60.0, Some(FollowPosition { world_px: Vector2::new(50.0, 50.0), parallax: 1.0 }));
        assert!(c.center_px().x < 500.0 && c.center_px().x > 50.0);
        for _ in 0..600 {
            c.update(1.0 / 60.0, Some(FollowPosition { world_px: Vector2::new(50.0, 50.0), parallax: 1.0 }));
        }
        assert!((c.center_px() - Vector2::new(50.0, 50.0)).length() < 0.01);
        c.snap_to(Vector2::ZERO);
        c.follow_centered_x(FollowTarget::Point(Vector2::ZERO), None, true);
        c.update(0.1, Some(FollowPosition { world_px: Vector2::new(200.0, 900.0), parallax: 1.0 }));
        assert_eq!(c.position_px(), Vector2::new(150.0, 0.0));
        c.follow_centered_y(FollowTarget::Point(Vector2::ZERO), None, true);
        c.update(0.1, Some(FollowPosition { world_px: Vector2::new(-200.0, 900.0), parallax: 1.0 }));
        assert_eq!(c.position_px(), Vector2::new(150.0, 850.0));
        // A lost target holds the camera; a non-finite one is ignored.
        c.update(0.1, None);
        c.update(0.1, Some(FollowPosition { world_px: Vector2::new(f32::NAN, 0.0), parallax: 1.0 }));
        assert_eq!(c.position_px(), Vector2::new(150.0, 850.0));
        assert!(c.set_follow_point(Vector2::ONE));
        c.clear_follow();
        assert!(!c.set_follow_point(Vector2::ONE));
        // Following a sprite needs the view's source; the target kind is kept.
        c.follow_centered(FollowTarget::Sprite(Handle::from_parts(3, 0)), Some(f32::NAN), false);
        assert_eq!(c.follow().unwrap().lerp_per_second, DEFAULT_FOLLOW_LERP_PER_SECOND);
    }

    #[test]
    fn dead_zone_and_parallax() {
        let mut c = Camera::new();
        // A 200 px view at zoom 2 shows 100 world px.
        c.set_view_metrics(SizeF::new(200.0, 200.0), SizeF::new(100.0, 100.0));
        c.set_dead_zone_px(Some(Rectangle::new(60, 0, 80, 200)));
        c.follow_centered(FollowTarget::Point(Vector2::ZERO), None, true);
        // Target at world x 50: view px 100, inside 60..140: no move.
        c.update(0.1, Some(FollowPosition { world_px: Vector2::new(50.0, 50.0), parallax: 1.0 }));
        assert_eq!(c.position_px(), Vector2::ZERO);
        // Target at world 90 -> view px 180 > 140: the camera moves so it sits at 140 px (70 world).
        c.update(0.1, Some(FollowPosition { world_px: Vector2::new(90.0, 50.0), parallax: 1.0 }));
        assert_eq!(c.position_px(), Vector2::new(20.0, 0.0));
        c.update(0.1, Some(FollowPosition { world_px: Vector2::new(0.0, 50.0), parallax: 1.0 }));
        assert_eq!(c.position_px(), Vector2::new(-30.0, 0.0));
        // Parallax: a target on a half-speed layer is centred through position * 0.5.
        let mut c = camera(100.0);
        c.follow_centered(FollowTarget::Point(Vector2::ZERO), None, true);
        c.update(0.1, Some(FollowPosition { world_px: Vector2::new(150.0, 50.0), parallax: 0.5 }));
        assert_eq!(c.position_px(), Vector2::new(200.0, 0.0));
        assert_eq!(c.position_for_center(Vector2::new(150.0, 50.0), 0.0), Vector2::new(100.0, 0.0));
    }

    #[test]
    fn follow_picks_the_nearest_image_across_a_seam() {
        let mut c = camera(100.0);
        c.set_wrap_periods(WrapPeriods { column: Some(Vector2::new(1000.0, 0.0)), row: None });
        c.snap_to(Vector2::new(900.0, 0.0)); // centre at 950
        c.follow_centered(FollowTarget::Point(Vector2::ZERO), None, true);
        // The target was normalized from 1010 to 10: the camera keeps going forward.
        c.update(0.1, Some(FollowPosition { world_px: Vector2::new(10.0, 50.0), parallax: 1.0 }));
        assert_eq!(c.center_px(), Vector2::new(1010.0, 50.0));
    }

    #[test]
    fn state_round_trips_through_the_public_api() {
        let mut a = camera(120.0);
        a.set_world_bounds_px(Some(RectangleF::new(-500.0, -500.0, 5000.0, 5000.0)));
        a.set_follow_lerp_per_second(3.0);
        a.set_dead_zone_px(Some(Rectangle::new(1, 2, 3, 4)));
        a.set_wrap_periods(WrapPeriods { column: Some(Vector2::new(640.0, 0.0)), row: None });
        a.snap_to(Vector2::new(40.0, 30.0));
        a.pan_to_over_duration(Vector2::new(400.0, 300.0), 2.0);
        a.update(0.5, None);

        let mut b = Camera::new();
        b.set_view_metrics(a.view_size_px(), a.visible_size_px());
        b.set_world_bounds_px(a.world_bounds_px());
        b.set_follow_lerp_per_second(a.follow_lerp_per_second());
        b.set_dead_zone_px(a.dead_zone_px());
        b.set_wrap_periods(a.wrap_periods());
        b.set_position_px(a.position_px());
        b.set_motion(a.motion());
        b.set_follow(a.follow());
        assert_eq!(b, a);
        a.update(0.5, None);
        b.update(0.5, None);
        assert_eq!(b.position_px(), a.position_px());
    }
}
