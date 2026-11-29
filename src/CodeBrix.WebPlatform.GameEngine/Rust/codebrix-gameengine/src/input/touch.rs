//! Touch: [`TouchPoint`], [`TouchPhase`] and [`TouchState`] - the active contacts by id, in
//! playfield pixels. A pen counts as touch; the mouse does too when the configuration's
//! `emulate_mouse_as_touch` is on.

use super::latch::Latched;
use crate::math::Vector2;

/// Where a contact is in its life (the .NET `TouchPhase`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TouchPhase {
    /// It touched down this frame.
    Began,
    /// It moved this frame.
    Moved,
    /// It is down and did not move this frame.
    Stationary,
    /// It lifted this frame.
    Ended,
    /// The browser cancelled it this frame.
    Cancelled,
}

/// One contact.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TouchPoint {
    /// The pointer id the browser gave it.
    pub id: i64,
    /// Where it is now (playfield pixels).
    pub position: Vector2,
    /// Its phase.
    pub phase: TouchPhase,
    /// Where it touched down.
    pub start_position: Vector2,
    /// The input clock's time when it touched down (seconds).
    pub start_time: f64,
}

/// The active contacts and this frame's beginnings and endings.
#[derive(Clone, Debug, Default)]
pub struct TouchState {
    active: Vec<TouchPoint>,
    began: Latched<TouchPoint>,
    ended: Latched<TouchPoint>,
}

impl TouchState {
    /// No contacts.
    pub fn new() -> TouchState {
        TouchState::default()
    }

    /// A contact touched down (a known id touching down again is first ended).
    pub fn begin(&mut self, id: i64, position: Vector2, now: f64) -> TouchPoint {
        if self.touch(id).is_some() {
            self.end(id, position);
        }
        let point = TouchPoint { id, position, phase: TouchPhase::Began, start_position: position, start_time: now };
        self.active.push(point);
        self.began.push(point);
        point
    }

    /// A contact moved. A contact first seen moving is treated as touching down there (the .NET
    /// normalisation). Returns the contact and whether it began here.
    pub fn move_to(&mut self, id: i64, position: Vector2, now: f64) -> (TouchPoint, bool) {
        match self.active.iter_mut().find(|t| t.id == id) {
            Some(point) => {
                if point.position != position {
                    point.position = position;
                    if point.phase != TouchPhase::Began {
                        point.phase = TouchPhase::Moved;
                    }
                }
                (*point, false)
            }
            None => (self.begin(id, position, now), true),
        }
    }

    /// A contact lifted; returns it (with phase Ended) when it was active.
    pub fn end(&mut self, id: i64, position: Vector2) -> Option<TouchPoint> {
        self.finish(id, Some(position), TouchPhase::Ended)
    }

    /// The browser cancelled a contact.
    pub fn cancel(&mut self, id: i64) -> Option<TouchPoint> {
        self.finish(id, None, TouchPhase::Cancelled)
    }

    fn finish(&mut self, id: i64, position: Option<Vector2>, phase: TouchPhase) -> Option<TouchPoint> {
        let index = self.active.iter().position(|t| t.id == id)?;
        let mut point = self.active.remove(index);
        if let Some(p) = position {
            point.position = p;
        }
        point.phase = phase;
        self.ended.push(point);
        Some(point)
    }

    /// Cancels every contact (focus lost, page hidden); returns them.
    pub fn cancel_all(&mut self) -> Vec<TouchPoint> {
        let ids: Vec<i64> = self.active.iter().map(|t| t.id).collect();
        ids.into_iter().filter_map(|id| self.cancel(id)).collect()
    }

    /// The contacts that are down, in the order they touched down.
    pub fn active_touches(&self) -> &[TouchPoint] {
        &self.active
    }

    /// One active contact.
    pub fn touch(&self, id: i64) -> Option<&TouchPoint> {
        self.active.iter().find(|t| t.id == id)
    }

    /// The contacts that touched down: inside a fixed step since the previous step, outside a
    /// step this frame (THE INPUT LATCH, [`crate::input::latch`]).
    pub fn began_this_frame(&self) -> &[TouchPoint] {
        self.began.view()
    }

    /// The contacts that lifted or were cancelled: inside a fixed step since the previous step,
    /// outside a step this frame (THE INPUT LATCH).
    pub fn ended_this_frame(&self) -> &[TouchPoint] {
        self.ended.view()
    }

    /// Ends the frame: this frame's lists are cleared (what no fixed step has seen yet keeps
    /// waiting for one) and the active contacts become Stationary (the PHASE of an active contact
    /// is per frame).
    pub fn end_frame(&mut self) {
        self.began.end_frame();
        self.ended.end_frame();
        for point in &mut self.active {
            point.phase = TouchPhase::Stationary;
        }
    }

    /// A fixed step begins (the engine calls it).
    pub fn begin_step(&mut self) {
        self.began.begin_step();
        self.ended.begin_step();
    }

    /// The fixed step ended (the engine calls it).
    pub fn end_step(&mut self) {
        self.began.end_step();
        self.ended.end_step();
    }

    /// Drops what waits for a step (the engine calls it after a frame that did not step).
    pub fn discard_step_events(&mut self) {
        self.began.discard_pending();
        self.ended.discard_pending();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_contact_lives_and_ends() {
        let mut t = TouchState::new();
        t.begin(1, Vector2::new(1.0, 1.0), 0.5);
        assert_eq!(t.active_touches().len(), 1);
        t.move_to(1, Vector2::new(2.0, 1.0), 0.6);
        assert_eq!(t.touch(1).unwrap().phase, TouchPhase::Began, "a contact stays Began in its first frame");
        t.end_frame();
        assert_eq!(t.touch(1).unwrap().phase, TouchPhase::Stationary);
        t.move_to(1, Vector2::new(3.0, 1.0), 0.7);
        assert_eq!(t.touch(1).unwrap().phase, TouchPhase::Moved);
        let ended = t.end(1, Vector2::new(4.0, 1.0)).unwrap();
        assert_eq!(ended.phase, TouchPhase::Ended);
        assert_eq!(ended.start_position, Vector2::new(1.0, 1.0));
        assert_eq!(ended.start_time, 0.5);
        assert!(t.active_touches().is_empty());
        assert_eq!(t.ended_this_frame().len(), 1);
        assert!(t.end(1, Vector2::ZERO).is_none());
    }

    #[test]
    fn a_contact_first_seen_moving_begins_there() {
        let mut t = TouchState::new();
        let (point, began) = t.move_to(9, Vector2::new(5.0, 5.0), 1.0);
        assert!(began);
        assert_eq!(point.phase, TouchPhase::Began);
        assert_eq!(t.began_this_frame().len(), 1);
    }

    #[test]
    fn cancel_all_and_a_repeated_begin() {
        let mut t = TouchState::new();
        t.begin(1, Vector2::ZERO, 0.0);
        t.begin(1, Vector2::ONE, 0.1);
        assert_eq!(t.active_touches().len(), 1);
        assert_eq!(t.ended_this_frame().len(), 1);
        t.begin(2, Vector2::ZERO, 0.0);
        let cancelled = t.cancel_all();
        assert_eq!(cancelled.len(), 2);
        assert!(cancelled.iter().all(|p| p.phase == TouchPhase::Cancelled));
        assert!(t.cancel(3).is_none());
        t.end_frame();
        assert!(t.began_this_frame().is_empty() && t.ended_this_frame().is_empty());
    }
}
