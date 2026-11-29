//! Time: [`FrameTime`] (one animation frame), and the fixed-step arithmetic - [`FixedStepClock`],
//! [`StepPlan`] and [`FixedUpdateStep`].
//!
//! THE FIXED STEP (as the .NET engine's fixed-step hook): the clock adds up each frame's delta and
//! gives the game whole steps of `1 / rate` seconds, at most `max_steps` in one frame. Whatever a
//! long frame leaves beyond that cap is DISCARDED, never replayed, so a stalled or hidden tab
//! cannot enter an unbounded catch-up burst. A NaN, infinite or negative delta counts as 0.
//! Changing the rate restarts the step clock (no backlog), and step numbers count every step ever
//! given, from 1.

use crate::math::finite_or_zero;

/// One animation frame, as the canvas clock gives it (`frame.info` of the canvas crate).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrameTime {
    /// The frame's number, from 1.
    pub number: u64,
    /// The clock's time, in seconds.
    pub time: f64,
    /// Seconds since the previous frame (0 for the first frame, after a seek and after a
    /// resume of the canvas clock).
    pub delta: f64,
}

impl FrameTime {
    /// A frame time.
    pub fn new(number: u64, time: f64, delta: f64) -> FrameTime {
        FrameTime { number, time, delta }
    }
}

/// One fixed simulation step (the .NET `FixedUpdateStep`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FixedUpdateStep {
    /// The step's number: every step ever given counts, from 1, and the count never resets.
    pub step_number: u64,
    /// The step's length in seconds (`1 / rate`).
    pub delta_seconds: f64,
    /// The animation frame the step belongs to (the frame's number).
    pub tick: u64,
    /// The step's place among this frame's steps, from 0.
    pub index_in_cycle: u32,
    /// How many steps this frame runs.
    pub steps_in_cycle: u32,
}

impl FixedUpdateStep {
    /// Whether this is the frame's last step (build the frame's picture after it).
    pub fn is_last_in_cycle(&self) -> bool {
        self.index_in_cycle + 1 == self.steps_in_cycle
    }
}

/// What one frame's [`FixedStepClock::advance`] gives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepPlan {
    /// How many fixed steps to run now.
    pub steps: u32,
    /// The length of each step in seconds.
    pub step_seconds: f64,
    /// Seconds thrown away by the catch-up cap in this frame (0 normally).
    pub discarded_seconds: f64,
    /// The number of the first of these steps (the next after the last ever given).
    pub first_step_number: u64,
}

/// The fixed-step accumulator.
#[derive(Clone, Debug, PartialEq)]
pub struct FixedStepClock {
    rate: f64,
    max_steps: u32,
    accumulator: f64,
    total_steps: u64,
    total_discarded: f64,
}

impl FixedStepClock {
    /// The .NET engine's default cap on steps in one cycle.
    pub const DEFAULT_MAX_STEPS: u32 = 5;

    /// A clock giving `rate` steps a second (0, or anything not a positive finite number, turns
    /// stepping OFF), at most `max_steps` (at least 1) in one frame.
    pub fn new(rate: f64, max_steps: u32) -> FixedStepClock {
        FixedStepClock {
            rate: sanitize_rate(rate),
            max_steps: max_steps.max(1),
            accumulator: 0.0,
            total_steps: 0,
            total_discarded: 0.0,
        }
    }

    /// Steps a second (0 = off).
    pub fn rate(&self) -> f64 {
        self.rate
    }

    /// Whether stepping is on.
    pub fn is_on(&self) -> bool {
        self.rate > 0.0
    }

    /// Changes the rate; the accumulated time is dropped (no backlog is carried over). A rate
    /// that is not a positive finite number turns stepping off.
    pub fn set_rate(&mut self, rate: f64) {
        let rate = sanitize_rate(rate);
        if rate != self.rate {
            self.rate = rate;
            self.accumulator = 0.0;
        }
    }

    /// The most steps in one frame.
    pub fn max_steps(&self) -> u32 {
        self.max_steps
    }

    /// Changes the most steps in one frame (at least 1).
    pub fn set_max_steps(&mut self, max_steps: u32) {
        self.max_steps = max_steps.max(1);
    }

    /// The length of one step in seconds (0 when off).
    pub fn step_seconds(&self) -> f64 {
        if self.rate > 0.0 {
            1.0 / self.rate
        } else {
            0.0
        }
    }

    /// The time carried over towards the next step, in seconds.
    pub fn accumulator(&self) -> f64 {
        self.accumulator
    }

    /// Sets the carried-over time (clamped to 0 ..= one step; for a developer's own restore).
    pub fn set_accumulator(&mut self, seconds: f64) {
        self.accumulator = finite_or_zero(seconds).clamp(0.0, self.step_seconds());
    }

    /// Every step given so far (the last step's number).
    pub fn total_steps(&self) -> u64 {
        self.total_steps
    }

    /// Sets the step count (for a developer's own restore): the next step is `total + 1`.
    pub fn set_total_steps(&mut self, total: u64) {
        self.total_steps = total;
    }

    /// Every second the cap has thrown away so far.
    pub fn total_discarded_seconds(&self) -> f64 {
        self.total_discarded
    }

    /// How far the carried-over time is towards the next step, 0..1 (for drawing between steps).
    pub fn interpolation_alpha(&self) -> f64 {
        let step = self.step_seconds();
        if step > 0.0 {
            (self.accumulator / step).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// Drops the carried-over time (after a pause: the paused interval is never replayed).
    pub fn reset(&mut self) {
        self.accumulator = 0.0;
    }

    /// Adds a frame's delta and says how many steps to run now.
    pub fn advance(&mut self, delta_seconds: f64) -> StepPlan {
        let step = self.step_seconds();
        let first_step_number = self.total_steps + 1;
        if step <= 0.0 {
            return StepPlan { steps: 0, step_seconds: 0.0, discarded_seconds: 0.0, first_step_number };
        }
        let delta = finite_or_zero(delta_seconds).max(0.0);
        self.accumulator += delta;
        // A tiny tolerance so that a 1/60 delta at rate 60 gives exactly one step despite rounding.
        let epsilon = step * 1e-9;
        let mut steps = ((self.accumulator + epsilon) / step).floor();
        let mut discarded = 0.0;
        if steps > self.max_steps as f64 {
            // Keep only the fraction of a step the whole backlog leaves; every whole step beyond
            // the cap is thrown away.
            let carry = (self.accumulator - steps * step).clamp(0.0, step);
            steps = self.max_steps as f64;
            let kept = self.accumulator - steps * step;
            discarded = (kept - carry).max(0.0);
            self.accumulator = steps * step + carry;
        }
        let steps = steps as u32;
        self.accumulator = (self.accumulator - steps as f64 * step).max(0.0);
        if self.accumulator < epsilon {
            self.accumulator = 0.0;
        }
        self.total_steps += steps as u64;
        self.total_discarded += discarded;
        StepPlan { steps, step_seconds: step, discarded_seconds: discarded, first_step_number }
    }

    /// The steps of a plan as [`FixedUpdateStep`] values for the frame `tick`.
    pub fn steps_of(plan: &StepPlan, tick: u64) -> impl Iterator<Item = FixedUpdateStep> {
        let plan = *plan;
        (0..plan.steps).map(move |i| FixedUpdateStep {
            step_number: plan.first_step_number + i as u64,
            delta_seconds: plan.step_seconds,
            tick,
            index_in_cycle: i,
            steps_in_cycle: plan.steps,
        })
    }
}

fn sanitize_rate(rate: f64) -> f64 {
    if rate.is_finite() && rate > 0.0 {
        rate
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_frame_at_the_rate_gives_one_step() {
        let mut clock = FixedStepClock::new(60.0, 5);
        for _ in 0..600 {
            assert_eq!(clock.advance(1.0 / 60.0).steps, 1);
        }
        assert_eq!(clock.total_steps(), 600);
    }

    #[test]
    fn a_slower_display_accumulates_and_a_faster_one_skips() {
        let mut clock = FixedStepClock::new(60.0, 5);
        let total: u32 = (0..30).map(|_| clock.advance(1.0 / 30.0).steps).sum();
        assert_eq!(total, 60);
        let mut fast = FixedStepClock::new(60.0, 5);
        let steps: Vec<u32> = (0..4).map(|_| fast.advance(1.0 / 120.0).steps).collect();
        assert_eq!(steps, [0, 1, 0, 1]);
        assert!((fast.interpolation_alpha() - 0.0).abs() < 1e-9);
    }

    #[test]
    fn the_cap_discards_and_never_replays() {
        let mut clock = FixedStepClock::new(60.0, 5);
        let plan = clock.advance(10.0);
        assert_eq!(plan.steps, 5);
        assert!(plan.discarded_seconds > 9.8);
        assert!(clock.accumulator() < clock.step_seconds());
        assert!(clock.advance(0.0).steps == 0);
        assert!(clock.total_discarded_seconds() > 9.8);
    }

    #[test]
    fn bad_deltas_count_as_zero() {
        let mut clock = FixedStepClock::new(60.0, 5);
        for delta in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0] {
            assert_eq!(clock.advance(delta).steps, 0);
        }
        assert_eq!(clock.accumulator(), 0.0);
    }

    #[test]
    fn rate_zero_is_off_and_a_rate_change_drops_the_backlog() {
        let mut clock = FixedStepClock::new(0.0, 5);
        assert!(!clock.is_on());
        assert_eq!(clock.advance(1.0).steps, 0);
        clock.set_rate(f64::NAN);
        assert_eq!(clock.rate(), 0.0);
        clock.set_rate(10.0);
        clock.advance(0.05);
        assert!(clock.accumulator() > 0.0);
        clock.set_rate(20.0);
        assert_eq!(clock.accumulator(), 0.0);
        clock.set_rate(20.0);
        assert_eq!(clock.step_seconds(), 0.05);
    }

    #[test]
    fn step_numbers_continue_and_steps_of_labels_them() {
        let mut clock = FixedStepClock::new(10.0, 8);
        clock.advance(0.1);
        let plan = clock.advance(0.3);
        assert_eq!(plan.first_step_number, 2);
        let steps: Vec<FixedUpdateStep> = FixedStepClock::steps_of(&plan, 7).collect();
        assert_eq!(steps.len(), 3);
        assert_eq!(steps[0].step_number, 2);
        assert_eq!(steps[2].step_number, 4);
        assert!(steps[2].is_last_in_cycle());
        assert!(!steps[0].is_last_in_cycle());
        assert_eq!(steps[1].tick, 7);
        assert_eq!(steps[1].steps_in_cycle, 3);
    }

    #[test]
    fn state_is_settable() {
        let mut clock = FixedStepClock::new(50.0, 3);
        clock.set_accumulator(0.5);
        assert_eq!(clock.accumulator(), 0.02);
        clock.set_accumulator(f64::NAN);
        assert_eq!(clock.accumulator(), 0.0);
        clock.set_total_steps(41);
        assert_eq!(clock.advance(0.02).first_step_number, 42);
        clock.set_max_steps(0);
        assert_eq!(clock.max_steps(), 1);
        clock.reset();
        assert_eq!(clock.accumulator(), 0.0);
        let f = FrameTime::new(1, 0.5, 0.016);
        assert_eq!(f.number, 1);
    }
}
