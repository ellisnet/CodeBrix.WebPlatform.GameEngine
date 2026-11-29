//! THE INPUT LATCH: how a per-frame input list (key events, mouse events, the wheel, touch
//! beginnings and endings, gestures, gamepad connections) is seen by the fixed steps and by the
//! per-frame callbacks.
//!
//! Input events arrive BETWEEN animation frames; a frame runs 0, 1 or several fixed steps. Every
//! list therefore has two views:
//! - THE FRAME VIEW (outside a step: `on_frame`, `on_paused_frame`, `on_waiting_frame`,
//!   `on_render`): everything that arrived since the previous frame, cleared at the frame's end.
//! - THE STEP VIEW (inside a fixed step: the world's step and `on_fixed_update`): everything that
//!   arrived since the previous step ran. The FIRST step of a frame sees it; the frame's later
//!   steps see empty lists. When a frame runs no step (a display faster than the step rate), the
//!   events wait for the first step of a later frame.
//!
//! So an event is seen by EXACTLY ONE fixed step (when steps run) and by the per-frame callbacks
//! of the frame it arrived in, at any display rate. Events that arrive while the simulation does
//! not step (paused, stopped, waiting for the start action, or the fixed step switched off) are
//! seen only through the frame view: the first step after a pause does not see the key that
//! lifted the pause.

use crate::math::Vector2;

/// The most events one list keeps waiting for a step (the oldest go first). A game that never
/// steps for a long time while events keep arriving does not grow without end.
pub const MAX_LATCHED_EVENTS: usize = 1024;

/// One per-frame list with its step view.
#[derive(Clone, Debug)]
pub(crate) struct Latched<T> {
    frame: Vec<T>,
    pending: Vec<T>,
    step: Vec<T>,
    in_step: bool,
}

impl<T> Default for Latched<T> {
    fn default() -> Self {
        Latched { frame: Vec::new(), pending: Vec::new(), step: Vec::new(), in_step: false }
    }
}

impl<T: Clone> Latched<T> {
    /// Adds an event to both views.
    pub(crate) fn push(&mut self, event: T) {
        if self.frame.len() >= MAX_LATCHED_EVENTS {
            self.frame.remove(0);
        }
        self.frame.push(event.clone());
        if self.pending.len() >= MAX_LATCHED_EVENTS {
            self.pending.remove(0);
        }
        self.pending.push(event);
    }

    /// The view in force: the step's inside a fixed step, the frame's outside.
    pub(crate) fn view(&self) -> &[T] {
        if self.in_step {
            &self.step
        } else {
            &self.frame
        }
    }

    /// A fixed step begins: it sees what arrived since the previous step.
    pub(crate) fn begin_step(&mut self) {
        self.step.clear();
        std::mem::swap(&mut self.step, &mut self.pending);
        self.in_step = true;
    }

    /// The fixed step ended.
    pub(crate) fn end_step(&mut self) {
        self.step.clear();
        self.in_step = false;
    }

    /// The frame ended: the frame view is cleared (the events still waiting for a step stay).
    pub(crate) fn end_frame(&mut self) {
        self.frame.clear();
    }

    /// Drops the events waiting for a step (the frame did not step the simulation).
    pub(crate) fn discard_pending(&mut self) {
        self.pending.clear();
    }

}

/// A per-frame sum (the wheel, the locked pointer's movement) with its step view.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct LatchedSum {
    frame: Vector2,
    pending: Vector2,
    step: Vector2,
    in_step: bool,
}

impl LatchedSum {
    pub(crate) fn add(&mut self, delta: Vector2) {
        self.frame += delta;
        self.pending += delta;
    }

    pub(crate) fn view(&self) -> Vector2 {
        if self.in_step {
            self.step
        } else {
            self.frame
        }
    }

    pub(crate) fn begin_step(&mut self) {
        self.step = std::mem::take(&mut self.pending);
        self.in_step = true;
    }

    pub(crate) fn end_step(&mut self) {
        self.step = Vector2::ZERO;
        self.in_step = false;
    }

    pub(crate) fn end_frame(&mut self) {
        self.frame = Vector2::ZERO;
    }

    pub(crate) fn discard_pending(&mut self) {
        self.pending = Vector2::ZERO;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_event_is_seen_by_one_step_and_by_its_frame() {
        let mut l: Latched<u32> = Latched::default();
        l.push(1);
        assert_eq!(l.view(), &[1]);
        l.begin_step();
        assert_eq!(l.view(), &[1], "the first step sees it");
        l.end_step();
        l.begin_step();
        assert!(l.view().is_empty(), "a second step in the same frame does not");
        l.end_step();
        assert_eq!(l.view(), &[1], "the frame view still has it");
        l.end_frame();
        assert!(l.view().is_empty());
    }

    #[test]
    fn a_frame_without_a_step_hands_its_events_to_the_next_step() {
        let mut l: Latched<u32> = Latched::default();
        l.push(1);
        l.end_frame();
        l.push(2);
        assert_eq!(l.view(), &[2], "the frame view holds only this frame's");
        l.begin_step();
        assert_eq!(l.view(), &[1, 2]);
        l.end_step();
        l.discard_pending();
        l.push(3);
        l.discard_pending();
        l.begin_step();
        assert!(l.view().is_empty(), "discarded events never reach a step");
    }

    #[test]
    fn the_lists_are_bounded() {
        let mut l: Latched<usize> = Latched::default();
        for i in 0..(MAX_LATCHED_EVENTS + 10) {
            l.push(i);
        }
        assert_eq!(l.view().len(), MAX_LATCHED_EVENTS);
        assert_eq!(l.view()[0], 10, "the oldest went first");
    }

    #[test]
    fn sums_have_the_same_two_views() {
        let mut s = LatchedSum::default();
        s.add(Vector2::new(1.0, 0.0));
        s.end_frame();
        s.add(Vector2::new(2.0, 0.0));
        assert_eq!(s.view().x, 2.0);
        s.begin_step();
        assert_eq!(s.view().x, 3.0);
        s.end_step();
        s.begin_step();
        assert_eq!(s.view().x, 0.0);
        s.end_step();
        s.discard_pending();
    }
}
