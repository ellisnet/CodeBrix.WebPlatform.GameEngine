//! Gesture recognisers: tap, swipe and pinch, with the .NET defaults - [`GestureRecognizers`],
//! [`TapOptions`], [`SwipeOptions`], [`PinchOptions`] and [`GestureEvent`].
//!
//! The rules (as the .NET recognisers document them): a second contact CANCELS a pending tap or
//! swipe candidate; a tap must end within `max_tap_duration_seconds` and stay within
//! `max_tap_movement_pixels` - tested on every move AND at the end position; a swipe needs BOTH
//! `minimum_swipe_speed_pixels_per_second` and `minimum_swipe_distance_pixels`, and a swipe that
//! qualifies wins over a tap; a pinch runs Began / Updated / Ended while exactly two contacts are
//! down. Times are the input clock's (the frame time when the event arrived), so a gesture is
//! measured to the frame. Contacts captured by the on-screen controls are not seen here.

use std::collections::HashMap;

use super::latch::Latched;
use super::touch::TouchPoint;
use crate::math::Vector2;

/// Tap options (the .NET defaults: 0.3 s, 20 px).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TapOptions {
    /// The longest a tap may last.
    pub max_tap_duration_seconds: f64,
    /// The furthest a tap may move from where it began.
    pub max_tap_movement_pixels: f32,
}

impl Default for TapOptions {
    fn default() -> Self {
        TapOptions { max_tap_duration_seconds: 0.3, max_tap_movement_pixels: 20.0 }
    }
}

/// Swipe options (the .NET defaults: 200 px/s and 30 px, both required).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SwipeOptions {
    /// The slowest average speed that is a swipe.
    pub minimum_swipe_speed_pixels_per_second: f32,
    /// The shortest distance that is a swipe.
    pub minimum_swipe_distance_pixels: f32,
}

impl Default for SwipeOptions {
    fn default() -> Self {
        SwipeOptions { minimum_swipe_speed_pixels_per_second: 200.0, minimum_swipe_distance_pixels: 30.0 }
    }
}

/// Pinch options (not in .NET).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PinchOptions {
    /// The least distance between the two contacts for a pinch to begin (below it the scale
    /// would be meaningless).
    pub minimum_start_distance_pixels: f32,
}

impl Default for PinchOptions {
    fn default() -> Self {
        PinchOptions { minimum_start_distance_pixels: 1.0 }
    }
}

/// A swipe's direction (screen directions: Down is towards the bottom).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SwipeDirection {
    /// Towards the right.
    Right,
    /// Towards the left.
    Left,
    /// Towards the top.
    Up,
    /// Towards the bottom.
    Down,
}

impl SwipeDirection {
    /// Every direction, in the order of [`GestureCounts::swipes`].
    pub const ALL: [SwipeDirection; 4] = [SwipeDirection::Right, SwipeDirection::Left, SwipeDirection::Up, SwipeDirection::Down];

    /// The direction's position in [`SwipeDirection::ALL`].
    pub fn index(self) -> usize {
        match self {
            SwipeDirection::Right => 0,
            SwipeDirection::Left => 1,
            SwipeDirection::Up => 2,
            SwipeDirection::Down => 3,
        }
    }

    /// The name ("Right", "Left", "Up", "Down").
    pub fn name(self) -> &'static str {
        match self {
            SwipeDirection::Right => "Right",
            SwipeDirection::Left => "Left",
            SwipeDirection::Up => "Up",
            SwipeDirection::Down => "Down",
        }
    }

    /// The direction of a name.
    pub fn from_name(name: &str) -> Option<SwipeDirection> {
        SwipeDirection::ALL.into_iter().find(|d| d.name() == name)
    }
}

/// Monotonic counts of the gestures recognised (see [`GestureRecognizers::counts`]). Not in .NET.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct GestureCounts {
    /// Taps.
    pub taps: u64,
    /// Swipes per direction, in the order of [`SwipeDirection::ALL`].
    pub swipes: [u64; 4],
    /// Pinches begun.
    pub pinches_began: u64,
    /// Pinches ended.
    pub pinches_ended: u64,
}

impl GestureCounts {
    /// The swipes in one direction.
    pub fn swipes_toward(&self, direction: SwipeDirection) -> u64 {
        self.swipes[direction.index()]
    }
}

/// A pinch's phase.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PinchPhase {
    /// The second contact touched down.
    Began,
    /// The distance changed.
    Updated,
    /// One of the two lifted (or a third touched down).
    Ended,
}

/// A tap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TappedEvent {
    /// Where it was (the end position).
    pub position: Vector2,
    /// The contact's id.
    pub touch_id: i64,
}

/// A swipe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SwipedEvent {
    /// The direction of the longer axis of the movement.
    pub direction: SwipeDirection,
    /// Where it began.
    pub start_position: Vector2,
    /// Where it ended.
    pub end_position: Vector2,
    /// Its average speed.
    pub speed_pixels_per_second: f32,
}

/// A pinch step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PinchedEvent {
    /// The phase.
    pub phase: PinchPhase,
    /// The two contacts.
    pub touch_ids: [i64; 2],
    /// The midpoint of the two contacts.
    pub center: Vector2,
    /// Their distance when the pinch began.
    pub starting_distance: f32,
    /// Their distance at the previous step.
    pub previous_distance: f32,
    /// Their distance now.
    pub current_distance: f32,
    /// current / previous.
    pub scale_delta: f32,
    /// current / starting.
    pub total_scale: f32,
}

/// One recognised gesture (the .NET `GestureEventArgs`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GestureEvent {
    /// A tap.
    Tap(TappedEvent),
    /// A swipe.
    Swipe(SwipedEvent),
    /// A pinch step.
    Pinch(PinchedEvent),
}

#[derive(Clone, Copy, Debug)]
struct Candidate {
    start: Vector2,
    start_time: f64,
    max_movement: f32,
    cancelled: bool,
}

#[derive(Clone, Copy, Debug)]
struct PinchTrack {
    ids: [i64; 2],
    positions: [Vector2; 2],
    starting: f32,
    previous: f32,
}

/// The three recognisers, fed with contacts by the input layer.
#[derive(Clone, Debug, Default)]
pub struct GestureRecognizers {
    /// Tap options.
    pub tap: TapOptions,
    /// Swipe options.
    pub swipe: SwipeOptions,
    /// Pinch options.
    pub pinch: PinchOptions,
    candidates: HashMap<i64, Candidate>,
    down: Vec<(i64, Vector2)>,
    pinching: Option<PinchTrack>,
    events: Latched<GestureEvent>,
    counts: GestureCounts,
}

impl GestureRecognizers {
    /// Recognisers with the .NET defaults.
    pub fn new() -> GestureRecognizers {
        GestureRecognizers::default()
    }

    /// A contact touched down.
    pub fn touch_began(&mut self, point: &TouchPoint, now: f64) {
        self.down.retain(|(id, _)| *id != point.id);
        self.down.push((point.id, point.position));
        let others = self.down.len() > 1;
        self.candidates.insert(point.id, Candidate { start: point.position, start_time: now, max_movement: 0.0, cancelled: others });
        if others {
            for candidate in self.candidates.values_mut() {
                candidate.cancelled = true;
            }
        }
        match self.down.len() {
            2 => self.start_pinch(),
            n if n > 2 => self.end_pinch(),
            _ => {}
        }
    }

    /// A contact moved.
    pub fn touch_moved(&mut self, point: &TouchPoint) {
        if let Some(entry) = self.down.iter_mut().find(|(id, _)| *id == point.id) {
            entry.1 = point.position;
        } else {
            return;
        }
        if let Some(candidate) = self.candidates.get_mut(&point.id) {
            candidate.max_movement = candidate.max_movement.max(point.position.distance(candidate.start));
        }
        if self.pinching.is_none() && self.down.len() == 2 {
            self.start_pinch();
            return;
        }
        if let Some(mut track) = self.pinching {
            if let Some(slot) = track.ids.iter().position(|id| *id == point.id) {
                track.positions[slot] = point.position;
                let current = track.positions[0].distance(track.positions[1]);
                if current != track.previous && current > 0.0 {
                    self.push(GestureEvent::Pinch(pinch_event(&track, PinchPhase::Updated, current)));
                    track.previous = current;
                }
                self.pinching = Some(track);
            }
        }
    }

    /// A contact lifted (`point.position` is the end position).
    pub fn touch_ended(&mut self, point: &TouchPoint, now: f64) {
        self.down.retain(|(id, _)| *id != point.id);
        if self.pinching.map(|t| t.ids.contains(&point.id)).unwrap_or(false) {
            self.end_pinch();
        }
        let Some(candidate) = self.candidates.remove(&point.id) else { return };
        if candidate.cancelled {
            return;
        }
        let movement = candidate.max_movement.max(point.position.distance(candidate.start));
        let duration = (now - candidate.start_time).max(0.0);
        let travelled = point.position - candidate.start;
        let distance = travelled.length();
        let speed = if duration > 0.0 { distance / duration as f32 } else { f32::INFINITY };
        if distance >= self.swipe.minimum_swipe_distance_pixels && speed >= self.swipe.minimum_swipe_speed_pixels_per_second {
            let direction = if travelled.x.abs() >= travelled.y.abs() {
                if travelled.x >= 0.0 {
                    SwipeDirection::Right
                } else {
                    SwipeDirection::Left
                }
            } else if travelled.y >= 0.0 {
                SwipeDirection::Down
            } else {
                SwipeDirection::Up
            };
            self.push(GestureEvent::Swipe(SwipedEvent {
                direction,
                start_position: candidate.start,
                end_position: point.position,
                speed_pixels_per_second: speed,
            }));
        } else if duration <= self.tap.max_tap_duration_seconds && movement <= self.tap.max_tap_movement_pixels {
            self.push(GestureEvent::Tap(TappedEvent { position: point.position, touch_id: point.id }));
        }
    }

    /// A contact was cancelled: nothing it did counts.
    pub fn touch_cancelled(&mut self, id: i64) {
        self.down.retain(|(d, _)| *d != id);
        self.candidates.remove(&id);
        if self.pinching.map(|t| t.ids.contains(&id)).unwrap_or(false) {
            self.end_pinch();
        }
    }

    /// Forgets every contact and candidate (a pinch under way is ended).
    pub fn reset(&mut self) {
        self.end_pinch();
        self.down.clear();
        self.candidates.clear();
    }

    /// The gestures, in order: inside a fixed step those since the previous step, outside a step
    /// this frame's (THE INPUT LATCH, [`crate::input::latch`]).
    pub fn events(&self) -> &[GestureEvent] {
        self.events.view()
    }

    /// Monotonic counts of every gesture recognised, ever (the action map's gesture bindings
    /// compare them with the counts read at its previous update, so a gesture is never lost or
    /// counted twice, whatever the display rate). Settable for a developer's own restore.
    pub fn counts(&self) -> GestureCounts {
        self.counts
    }

    /// Sets the counts (restoring a saved value).
    pub fn set_counts(&mut self, counts: GestureCounts) {
        self.counts = counts;
    }

    fn push(&mut self, event: GestureEvent) {
        match &event {
            GestureEvent::Tap(_) => self.counts.taps += 1,
            GestureEvent::Swipe(s) => self.counts.swipes[s.direction.index()] += 1,
            GestureEvent::Pinch(p) => match p.phase {
                PinchPhase::Began => self.counts.pinches_began += 1,
                PinchPhase::Ended => self.counts.pinches_ended += 1,
                PinchPhase::Updated => {}
            },
        }
        self.events.push(event);
    }

    /// Whether a pinch is under way.
    pub fn is_pinching(&self) -> bool {
        self.pinching.is_some()
    }

    /// Clears this frame's gestures (the engine calls it; what no fixed step has seen yet keeps
    /// waiting for one).
    pub fn end_frame(&mut self) {
        self.events.end_frame();
    }

    /// A fixed step begins (the engine calls it).
    pub fn begin_step(&mut self) {
        self.events.begin_step();
    }

    /// The fixed step ended (the engine calls it).
    pub fn end_step(&mut self) {
        self.events.end_step();
    }

    /// Drops what waits for a step (the engine calls it after a frame that did not step).
    pub fn discard_step_events(&mut self) {
        self.events.discard_pending();
    }

    fn start_pinch(&mut self) {
        if self.pinching.is_some() || self.down.len() != 2 {
            return;
        }
        let (a, b) = (self.down[0], self.down[1]);
        let distance = a.1.distance(b.1);
        if distance < self.pinch.minimum_start_distance_pixels.max(f32::MIN_POSITIVE) {
            return;
        }
        let track = PinchTrack { ids: [a.0, b.0], positions: [a.1, b.1], starting: distance, previous: distance };
        self.push(GestureEvent::Pinch(pinch_event(&track, PinchPhase::Began, distance)));
        self.pinching = Some(track);
    }

    fn end_pinch(&mut self) {
        if let Some(track) = self.pinching.take() {
            self.push(GestureEvent::Pinch(pinch_event(&track, PinchPhase::Ended, track.previous)));
        }
    }
}

fn pinch_event(track: &PinchTrack, phase: PinchPhase, current: f32) -> PinchedEvent {
    PinchedEvent {
        phase,
        touch_ids: track.ids,
        center: (track.positions[0] + track.positions[1]) / 2.0,
        starting_distance: track.starting,
        previous_distance: track.previous,
        current_distance: current,
        scale_delta: if track.previous > 0.0 { current / track.previous } else { 1.0 },
        total_scale: if track.starting > 0.0 { current / track.starting } else { 1.0 },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::touch::TouchState;

    struct Rig {
        touches: TouchState,
        gestures: GestureRecognizers,
    }

    impl Rig {
        fn new() -> Rig {
            Rig { touches: TouchState::new(), gestures: GestureRecognizers::new() }
        }
        fn down(&mut self, id: i64, x: f32, y: f32, now: f64) {
            let p = self.touches.begin(id, Vector2::new(x, y), now);
            self.gestures.touch_began(&p, now);
        }
        fn moved(&mut self, id: i64, x: f32, y: f32, now: f64) {
            let (p, _) = self.touches.move_to(id, Vector2::new(x, y), now);
            self.gestures.touch_moved(&p);
        }
        fn up(&mut self, id: i64, x: f32, y: f32, now: f64) {
            let p = self.touches.end(id, Vector2::new(x, y)).unwrap();
            self.gestures.touch_ended(&p, now);
        }
    }

    #[test]
    fn a_short_still_touch_is_a_tap() {
        let mut r = Rig::new();
        r.down(1, 100.0, 100.0, 0.0);
        r.up(1, 105.0, 100.0, 0.2);
        assert_eq!(r.gestures.events(), &[GestureEvent::Tap(TappedEvent { position: Vector2::new(105.0, 100.0), touch_id: 1 })]);
    }

    #[test]
    fn too_long_or_too_far_is_no_tap() {
        let mut r = Rig::new();
        r.down(1, 0.0, 0.0, 0.0);
        r.up(1, 0.0, 0.0, 0.31);
        r.down(2, 0.0, 0.0, 1.0);
        r.moved(2, 25.0, 0.0, 1.05);
        r.up(2, 0.0, 0.0, 1.1);
        r.down(3, 0.0, 0.0, 2.0);
        r.up(3, 21.0, 0.0, 2.5);
        assert!(r.gestures.events().is_empty(), "{:?}", r.gestures.events());
    }

    #[test]
    fn a_fast_long_movement_is_a_swipe_and_wins_over_a_tap() {
        let mut r = Rig::new();
        r.down(1, 100.0, 100.0, 0.0);
        r.up(1, 100.0, 40.0, 0.1);
        match r.gestures.events() {
            [GestureEvent::Swipe(s)] => {
                assert_eq!(s.direction, SwipeDirection::Up);
                assert!((s.speed_pixels_per_second - 600.0).abs() < 0.01);
            }
            other => panic!("{other:?}"),
        }
        r.gestures.end_frame();
        r.down(2, 0.0, 0.0, 1.0);
        r.up(2, 35.0, 0.0, 1.0);
        assert!(matches!(r.gestures.events(), [GestureEvent::Swipe(SwipedEvent { direction: SwipeDirection::Right, .. })]));
    }

    #[test]
    fn a_slow_or_short_movement_is_no_swipe() {
        let mut r = Rig::new();
        r.down(1, 0.0, 0.0, 0.0);
        r.up(1, 0.0, 100.0, 1.0);
        r.down(2, 0.0, 0.0, 2.0);
        r.up(2, 0.0, 25.0, 2.01);
        assert!(r.gestures.events().is_empty(), "{:?}", r.gestures.events());
    }

    #[test]
    fn a_second_contact_cancels_taps_and_starts_a_pinch() {
        let mut r = Rig::new();
        r.down(1, 100.0, 100.0, 0.0);
        r.down(2, 200.0, 100.0, 0.05);
        r.moved(2, 300.0, 100.0, 0.1);
        r.up(2, 300.0, 100.0, 0.15);
        r.up(1, 100.0, 100.0, 0.2);
        let events = r.gestures.events();
        assert_eq!(events.len(), 3, "{events:?}");
        match events[1] {
            GestureEvent::Pinch(p) => {
                assert_eq!(p.phase, PinchPhase::Updated);
                assert_eq!(p.starting_distance, 100.0);
                assert_eq!(p.current_distance, 200.0);
                assert_eq!(p.total_scale, 2.0);
                assert_eq!(p.scale_delta, 2.0);
                assert_eq!(p.center, Vector2::new(200.0, 100.0));
            }
            _ => panic!(),
        }
        assert!(matches!(events[0], GestureEvent::Pinch(PinchedEvent { phase: PinchPhase::Began, .. })));
        assert!(matches!(events[2], GestureEvent::Pinch(PinchedEvent { phase: PinchPhase::Ended, .. })));
        assert!(!r.gestures.is_pinching());
    }

    #[test]
    fn a_third_contact_ends_the_pinch_and_cancel_drops_a_tap() {
        let mut r = Rig::new();
        r.down(1, 0.0, 0.0, 0.0);
        r.down(2, 10.0, 0.0, 0.0);
        assert!(r.gestures.is_pinching());
        r.down(3, 20.0, 0.0, 0.0);
        assert!(!r.gestures.is_pinching());
        r.gestures.reset();
        r.gestures.end_frame();
        r.down(4, 0.0, 0.0, 1.0);
        r.gestures.touch_cancelled(4);
        let p = TouchPoint { id: 4, position: Vector2::ZERO, phase: crate::input::touch::TouchPhase::Ended, start_position: Vector2::ZERO, start_time: 1.0 };
        r.gestures.touch_ended(&p, 1.1);
        assert!(r.gestures.events().is_empty());
    }

    #[test]
    fn two_contacts_on_the_same_spot_wait_to_pinch() {
        let mut r = Rig::new();
        r.down(1, 5.0, 5.0, 0.0);
        r.down(2, 5.0, 5.0, 0.0);
        assert!(!r.gestures.is_pinching());
        r.moved(2, 50.0, 5.0, 0.1);
        assert!(r.gestures.is_pinching());
    }
}
