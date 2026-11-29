//! [`Viewport`]: the screen rectangle a view draws into, and its zoom.

use crate::math::{Rectangle, SizeF, Vector2};
use crate::movement::easing::{ease, EasingKind};

/// The smallest zoom a view allows by default (the .NET `MinZoom`).
pub const DEFAULT_MIN_ZOOM: f32 = 0.1;
/// The largest zoom a view allows by default (the .NET `MaxZoom`).
pub const DEFAULT_MAX_ZOOM: f32 = 8.0;
/// At most this many events wait in one viewport; older ones are dropped when the game never
/// takes them.
pub const MAX_PENDING_VIEWPORT_EVENTS: usize = 256;

/// A zoom animation in progress (readable and settable, so a developer's save can restore one).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum ZoomAnimation {
    /// No animation.
    #[default]
    None,
    /// Ease towards a target: each second closes the gap by the factor `1 - e^-lerp_per_second`
    /// (the .NET `ZoomTo`); it lands on the target when within a hair of it.
    Lerp {
        /// The zoom aimed at.
        target: f32,
        /// How fast the gap closes.
        lerp_per_second: f32,
    },
    /// A fixed-duration eased tween that lands EXACTLY on the target (the .NET
    /// `ZoomToOverDuration`).
    Tween {
        /// The zoom when the tween started.
        from: f32,
        /// The zoom it ends on.
        to: f32,
        /// Its length in seconds.
        duration_seconds: f64,
        /// The seconds already run.
        elapsed_seconds: f64,
        /// The curve.
        easing: EasingKind,
    },
}

/// Something that changed on a viewport (the .NET `TargetRectChanged` and `ZoomChanged` events,
/// as a queue).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ViewportEvent {
    /// The screen rectangle changed.
    TargetRectChanged {
        /// Before.
        old: Rectangle,
        /// After.
        new: Rectangle,
    },
    /// The zoom changed.
    ZoomChanged {
        /// Before.
        old: f32,
        /// After.
        new: f32,
    },
}

/// The part of the playfield a view draws into and its zoom (the .NET `Viewport`). ZOOM > 1
/// MAGNIFIES (zooms in), < 1 zooms out: the world a view shows is `target_rect_px / zoom`
/// ([`visible_world_size_px`](Self::visible_world_size_px)). The zoom always stays within
/// `min_zoom..=max_zoom`.
#[derive(Clone, Debug, PartialEq)]
pub struct Viewport {
    target_rect_px: Rectangle,
    zoom: f32,
    min_zoom: f32,
    max_zoom: f32,
    screen_offset_px: Vector2,
    animation: ZoomAnimation,
    events: Vec<ViewportEvent>,
}

impl Default for Viewport {
    fn default() -> Self {
        Viewport::new(Rectangle::default(), 1.0)
    }
}

impl Viewport {
    /// A viewport over a screen rectangle (playfield pixels) at a zoom (clamped to the default
    /// limits; a zoom that is not a finite number above zero becomes 1).
    pub fn new(target_rect_px: Rectangle, zoom: f32) -> Viewport {
        let zoom = if zoom.is_finite() && zoom > 0.0 { zoom.clamp(DEFAULT_MIN_ZOOM, DEFAULT_MAX_ZOOM) } else { 1.0 };
        Viewport {
            target_rect_px,
            zoom,
            min_zoom: DEFAULT_MIN_ZOOM,
            max_zoom: DEFAULT_MAX_ZOOM,
            screen_offset_px: Vector2::ZERO,
            animation: ZoomAnimation::None,
            events: Vec::new(),
        }
    }

    fn push_event(&mut self, event: ViewportEvent) {
        if self.events.len() >= MAX_PENDING_VIEWPORT_EVENTS {
            self.events.remove(0);
        }
        self.events.push(event);
    }

    fn clamp_zoom(&self, zoom: f32) -> f32 {
        zoom.clamp(self.min_zoom, self.max_zoom)
    }

    fn apply_zoom(&mut self, zoom: f32) {
        let zoom = self.clamp_zoom(zoom);
        if zoom != self.zoom {
            let old = self.zoom;
            self.zoom = zoom;
            self.push_event(ViewportEvent::ZoomChanged { old, new: zoom });
        }
    }

    /// The zoom (> 1 zoomed in).
    pub fn zoom(&self) -> f32 {
        self.zoom
    }

    /// Sets the zoom at once and stops any zoom animation (the .NET `SnapZoom`). Clamped to the
    /// limits; a value that is not finite and above zero is ignored.
    pub fn snap_zoom(&mut self, zoom: f32) {
        if !(zoom.is_finite() && zoom > 0.0) {
            return;
        }
        self.animation = ZoomAnimation::None;
        self.apply_zoom(zoom);
    }

    /// Eases the zoom towards a target (the .NET `ZoomTo`). A rate that is not finite and above
    /// zero snaps at once; a bad target is ignored.
    pub fn zoom_to(&mut self, target_zoom: f32, lerp_per_second: f32) {
        if !(target_zoom.is_finite() && target_zoom > 0.0) {
            return;
        }
        if !(lerp_per_second.is_finite() && lerp_per_second > 0.0) {
            self.snap_zoom(target_zoom);
            return;
        }
        self.animation = ZoomAnimation::Lerp { target: self.clamp_zoom(target_zoom), lerp_per_second };
    }

    /// Tweens the zoom to a target in exactly `duration_seconds`, landing exactly on it (the .NET
    /// `ZoomToOverDuration`; ease in-out). A duration of zero or less snaps.
    pub fn zoom_to_over_duration(&mut self, target_zoom: f32, duration_seconds: f64) {
        self.zoom_to_over_duration_with(target_zoom, duration_seconds, EasingKind::EaseInOutQuad);
    }

    /// The same with a curve of the game's choice. Not in .NET.
    pub fn zoom_to_over_duration_with(&mut self, target_zoom: f32, duration_seconds: f64, easing: EasingKind) {
        if !(target_zoom.is_finite() && target_zoom > 0.0) {
            return;
        }
        if !(duration_seconds.is_finite() && duration_seconds > 0.0) {
            self.snap_zoom(target_zoom);
            return;
        }
        self.animation = ZoomAnimation::Tween {
            from: self.zoom,
            to: self.clamp_zoom(target_zoom),
            duration_seconds,
            elapsed_seconds: 0.0,
            easing,
        };
    }

    /// The zoom animation in progress.
    pub fn zoom_animation(&self) -> ZoomAnimation {
        self.animation
    }

    /// Replaces the zoom animation (for a developer's own save).
    pub fn set_zoom_animation(&mut self, animation: ZoomAnimation) {
        self.animation = animation;
    }

    /// Whether a zoom animation is running.
    pub fn is_zooming(&self) -> bool {
        self.animation != ZoomAnimation::None
    }

    /// The zoom limits.
    pub fn min_zoom(&self) -> f32 {
        self.min_zoom
    }

    /// The upper zoom limit.
    pub fn max_zoom(&self) -> f32 {
        self.max_zoom
    }

    /// Sets the zoom limits (finite, above zero, `min <= max`; refused otherwise) and clamps the
    /// zoom into them.
    pub fn set_zoom_limits(&mut self, min_zoom: f32, max_zoom: f32) -> bool {
        if !(min_zoom.is_finite() && max_zoom.is_finite() && min_zoom > 0.0 && min_zoom <= max_zoom) {
            return false;
        }
        self.min_zoom = min_zoom;
        self.max_zoom = max_zoom;
        let z = self.zoom;
        self.apply_zoom(z);
        true
    }

    /// The screen rectangle the view draws into (playfield pixels).
    pub fn target_rect_px(&self) -> Rectangle {
        self.target_rect_px
    }

    /// Moves and resizes the screen rectangle.
    pub fn set_target_rect_px(&mut self, rect: Rectangle) {
        if rect != self.target_rect_px {
            let old = self.target_rect_px;
            self.target_rect_px = rect;
            self.push_event(ViewportEvent::TargetRectChanged { old, new: rect });
        }
    }

    /// Resizes the screen rectangle, keeping its top-left corner (the .NET `Resize`). Negative
    /// sizes become zero.
    pub fn resize(&mut self, width: i32, height: i32) {
        let r = self.target_rect_px;
        self.set_target_rect_px(Rectangle::new(r.x, r.y, width.max(0), height.max(0)));
    }

    /// An extra offset of the view's drawing on screen, in pixels (the .NET `ScreenOffsetPx`).
    pub fn screen_offset_px(&self) -> Vector2 {
        self.screen_offset_px
    }

    /// Sets the screen offset (a non-finite value is ignored).
    pub fn set_screen_offset_px(&mut self, offset: Vector2) {
        if offset.is_finite() {
            self.screen_offset_px = offset;
        }
    }

    /// The size of the screen rectangle.
    pub fn size_px(&self) -> SizeF {
        SizeF::new(self.target_rect_px.width as f32, self.target_rect_px.height as f32)
    }

    /// The size of the world the view shows: the screen rectangle divided by the zoom (the .NET
    /// `VisibleWorldSizePx`).
    pub fn visible_world_size_px(&self) -> SizeF {
        let s = self.size_px();
        SizeF::new(s.width / self.zoom, s.height / self.zoom)
    }

    /// Advances the zoom animation; true when the zoom changed.
    pub fn update(&mut self, delta_seconds: f64) -> bool {
        let dt = crate::math::finite_or_zero(delta_seconds).max(0.0);
        let before = self.zoom;
        match self.animation {
            ZoomAnimation::None => {}
            ZoomAnimation::Lerp { target, lerp_per_second } => {
                let target = self.clamp_zoom(target);
                let k = 1.0 - (-(lerp_per_second as f64) * dt).exp();
                let next = self.zoom + (target - self.zoom) * k as f32;
                if (target - next).abs() <= 1e-4 * target.max(1.0) {
                    self.animation = ZoomAnimation::None;
                    self.apply_zoom(target);
                } else {
                    self.apply_zoom(next);
                }
            }
            ZoomAnimation::Tween { from, to, duration_seconds, elapsed_seconds, easing } => {
                let elapsed = elapsed_seconds + dt;
                if elapsed >= duration_seconds {
                    self.animation = ZoomAnimation::None;
                    self.apply_zoom(to);
                } else {
                    let t = ease(easing, elapsed / duration_seconds) as f32;
                    self.animation = ZoomAnimation::Tween { from, to, duration_seconds, elapsed_seconds: elapsed, easing };
                    self.apply_zoom(from + (to - from) * t);
                }
            }
        }
        self.zoom != before
    }

    /// Takes the events that happened since the last call (oldest first).
    pub fn take_events(&mut self) -> Vec<ViewportEvent> {
        std::mem::take(&mut self.events)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_direction_and_visible_size() {
        let mut v = Viewport::new(Rectangle::new(0, 0, 800, 600), 1.0);
        assert_eq!(v.visible_world_size_px(), SizeF::new(800.0, 600.0));
        v.snap_zoom(2.0);
        assert_eq!(v.visible_world_size_px(), SizeF::new(400.0, 300.0));
        v.snap_zoom(0.5);
        assert_eq!(v.visible_world_size_px(), SizeF::new(1600.0, 1200.0));
    }

    #[test]
    fn zoom_is_clamped_and_bad_values_ignored() {
        let mut v = Viewport::new(Rectangle::new(0, 0, 100, 100), 50.0);
        assert_eq!(v.zoom(), 8.0);
        assert_eq!(Viewport::new(Rectangle::default(), f32::NAN).zoom(), 1.0);
        assert_eq!(Viewport::new(Rectangle::default(), -2.0).zoom(), 1.0);
        v.snap_zoom(0.01);
        assert_eq!(v.zoom(), 0.1);
        v.snap_zoom(f32::NAN);
        v.snap_zoom(0.0);
        v.snap_zoom(-1.0);
        assert_eq!(v.zoom(), 0.1);
        assert!(!v.set_zoom_limits(2.0, 1.0));
        assert!(!v.set_zoom_limits(0.0, 1.0));
        assert!(v.set_zoom_limits(0.5, 2.0));
        assert_eq!(v.zoom(), 0.5);
        v.zoom_to(100.0, 4.0);
        for _ in 0..1000 {
            v.update(1.0 / 60.0);
        }
        assert_eq!(v.zoom(), 2.0);
    }

    #[test]
    fn duration_tween_lands_exactly_on_time() {
        let mut v = Viewport::new(Rectangle::new(0, 0, 100, 100), 1.0);
        v.zoom_to_over_duration(3.0, 0.5);
        let mut steps = 0;
        while v.is_zooming() {
            v.update(0.1);
            steps += 1;
            assert!(v.zoom() >= 1.0 && v.zoom() <= 3.0);
        }
        assert_eq!(steps, 5);
        assert_eq!(v.zoom(), 3.0);
        // Halfway through an ease in-out, halfway between.
        v.zoom_to_over_duration_with(1.0, 1.0, EasingKind::EaseInOutQuad);
        v.update(0.5);
        assert!((v.zoom() - 2.0).abs() < 1e-5);
        v.zoom_to_over_duration(4.0, 0.0);
        assert_eq!(v.zoom(), 4.0);
        assert!(!v.is_zooming());
    }

    #[test]
    fn lerp_approaches_and_then_lands() {
        let mut v = Viewport::new(Rectangle::new(0, 0, 100, 100), 1.0);
        v.zoom_to(2.0, 8.0);
        v.update(1.0 / 60.0);
        assert!(v.zoom() > 1.0 && v.zoom() < 2.0);
        for _ in 0..600 {
            v.update(1.0 / 60.0);
        }
        assert_eq!(v.zoom(), 2.0);
        assert!(!v.is_zooming());
        v.zoom_to(3.0, 0.0);
        assert_eq!(v.zoom(), 3.0);
        // A bad delta changes nothing.
        v.zoom_to(1.0, 2.0);
        assert!(!v.update(f64::NAN));
        assert!(!v.update(-1.0));
        assert_eq!(v.zoom(), 3.0);
    }

    #[test]
    fn events_are_queued_and_capped() {
        let mut v = Viewport::new(Rectangle::new(0, 0, 100, 100), 1.0);
        v.resize(200, -5);
        v.snap_zoom(2.0);
        v.snap_zoom(2.0);
        let e = v.take_events();
        assert_eq!(
            e,
            vec![
                ViewportEvent::TargetRectChanged { old: Rectangle::new(0, 0, 100, 100), new: Rectangle::new(0, 0, 200, 0) },
                ViewportEvent::ZoomChanged { old: 1.0, new: 2.0 },
            ]
        );
        assert!(v.take_events().is_empty());
        for i in 0..(MAX_PENDING_VIEWPORT_EVENTS + 10) {
            v.snap_zoom(1.0 + (i % 2) as f32);
        }
        assert_eq!(v.take_events().len(), MAX_PENDING_VIEWPORT_EVENTS);
    }

    #[test]
    fn state_round_trips_through_the_public_api() {
        let mut a = Viewport::new(Rectangle::new(10, 20, 300, 200), 1.5);
        a.set_zoom_limits(0.25, 4.0);
        a.set_screen_offset_px(Vector2::new(3.0, -4.0));
        a.zoom_to_over_duration(3.0, 2.0);
        a.update(0.5);
        a.take_events();

        let mut b = Viewport::default();
        b.set_target_rect_px(a.target_rect_px());
        b.set_zoom_limits(a.min_zoom(), a.max_zoom());
        b.snap_zoom(a.zoom());
        b.set_screen_offset_px(a.screen_offset_px());
        b.set_zoom_animation(a.zoom_animation());
        b.take_events();
        assert_eq!(b, a);
        a.update(0.5);
        b.update(0.5);
        assert_eq!(b.zoom(), a.zoom());
    }
}
