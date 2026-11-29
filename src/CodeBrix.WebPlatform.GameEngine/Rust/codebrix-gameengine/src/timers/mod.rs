//! Timers: [`Timer`] and [`TimerManager`] (the .NET `Timer.Add` family) - PreCycle and PostCycle,
//! Once and Repeating, schedule-preserving, validated lengths, paused per timer or all.
//!
//! - A `PreCycle` timer is advanced at the START of every fixed step ([`pre_step`], before
//!   animators, movement and collisions - the .NET cycle's step 3). A `PostCycle` timer is
//!   advanced once per frame after the frame's other upkeep ([`post_step`] - the .NET step 15).
//! - Time is the ENGINE's simulated time: the step's or frame's `delta_seconds`. Neither step runs
//!   while the engine is paused, so a pause is invisible to timers (no burst on resume).
//! - Repeating timers are SCHEDULE-PRESERVING: what is left over after a tick carries into the
//!   next interval, so a late step does not shift the schedule. After a stall long enough for
//!   several intervals, the timer ticks ONCE as soon as possible and the missed intervals are
//!   dropped (counted in [`TimerTick::missed`]) - never a burst. A `Once` timer ticks exactly
//!   once, even after such a stall, and is then removed.
//! - Ticks are EVENTS the game drains ([`TimerManager::take_ticks`]) - not closures - in the order
//!   the timers were added.
//! - A timer's length is VALIDATED as .NET's: finite, greater than zero, at least one .NET tick
//!   (100 ns) and no more than a positive `Int64` of ticks.
//!
//! SAVING (the engine keeps no save of its own): every timer's state - its elapsed time included - is readable and settable.

use crate::engine::{CycleContext, Managers};
use crate::error::EngineError;
use crate::handle::HandleArena;
use crate::ids::{TimerId, TimerMarker};

/// The shortest valid length: one .NET high-resolution tick, 100 ns.
pub const MIN_TIMER_LENGTH_SECONDS: f64 = 1e-7;

/// The longest valid length: `i64::MAX` .NET ticks of 100 ns.
pub const MAX_TIMER_LENGTH_SECONDS: f64 = 922_337_203_685.477_5;

/// When a timer is advanced (the .NET `TimerType`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TimerType {
    /// At the start of every fixed step, before input is read into the simulation and before
    /// movement.
    #[default]
    PreCycle,
    /// Once per frame, after the frame's other upkeep.
    PostCycle,
}

/// How often a timer ticks (the .NET `TimerCycles`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TimerCycles {
    /// Once, then the timer is removed.
    Once,
    /// Every `length` seconds until removed.
    #[default]
    Repeating,
}

/// One timer. Every field is readable and settable through [`TimerManager::timer_mut`]
/// (`length_seconds` through [`Timer::set_length_seconds`], which validates).
#[derive(Clone, Debug, PartialEq)]
pub struct Timer {
    /// The game's name for it (the .NET `timerID`), or `None`.
    pub name: Option<String>,
    /// When it is advanced.
    pub timer_type: TimerType,
    /// Once or repeating.
    pub cycles: TimerCycles,
    length_seconds: f64,
    /// Seconds counted toward the next tick (0 ..= length while it waits).
    pub elapsed_seconds: f64,
    /// While true the timer does not count time and does not tick (the .NET `Paused`).
    pub paused: bool,
    /// How many times it has ticked.
    pub tick_count: u64,
    /// The order it was added in (lower ticks first within one step). Kept by the manager.
    pub sequence: u64,
}

impl Timer {
    /// A timer that has not counted any time yet. Fails for a length that is not valid.
    pub fn new(name: Option<&str>, timer_type: TimerType, cycles: TimerCycles, length_seconds: f64) -> Result<Timer, EngineError> {
        validate_length(length_seconds)?;
        Ok(Timer {
            name: name.map(str::to_string),
            timer_type,
            cycles,
            length_seconds,
            elapsed_seconds: 0.0,
            paused: false,
            tick_count: 0,
            sequence: 0,
        })
    }

    /// The interval in seconds.
    pub fn length_seconds(&self) -> f64 {
        self.length_seconds
    }

    /// Changes the interval (validated as at creation). The elapsed time is kept.
    pub fn set_length_seconds(&mut self, length_seconds: f64) -> Result<(), EngineError> {
        validate_length(length_seconds)?;
        self.length_seconds = length_seconds;
        Ok(())
    }

    /// Seconds until the next tick (0 when it is due).
    pub fn remaining_seconds(&self) -> f64 {
        (self.length_seconds - self.elapsed_seconds).max(0.0)
    }
}

/// A tick, as drained from [`TimerManager::take_ticks`].
#[derive(Clone, Debug, PartialEq)]
pub struct TimerTick {
    /// The timer (a `Once` timer is already removed when this is read).
    pub id: TimerId,
    /// Its name.
    pub name: Option<String>,
    /// Its type.
    pub timer_type: TimerType,
    /// Whole intervals that also passed and were DROPPED (0 normally; more after a stall).
    pub missed: u64,
}

/// Checks a timer length as the .NET `Timer.Add` does.
pub fn validate_length(length_seconds: f64) -> Result<(), EngineError> {
    if !length_seconds.is_finite() {
        return Err(EngineError::invalid(format!("A timer length must be a finite number of seconds, not {length_seconds}.")));
    }
    if length_seconds <= 0.0 {
        return Err(EngineError::invalid(format!("A timer length must be greater than zero, not {length_seconds}.")));
    }
    if length_seconds < MIN_TIMER_LENGTH_SECONDS {
        return Err(EngineError::invalid(format!(
            "A timer length must be at least {MIN_TIMER_LENGTH_SECONDS} seconds (one high-resolution tick), not {length_seconds}."
        )));
    }
    if length_seconds > MAX_TIMER_LENGTH_SECONDS {
        return Err(EngineError::invalid(format!("A timer length must be at most {MAX_TIMER_LENGTH_SECONDS} seconds, not {length_seconds}.")));
    }
    Ok(())
}

/// The timers of the engine (`Managers::timers`).
#[derive(Debug, Default)]
pub struct TimerManager {
    timers: HandleArena<Timer, TimerMarker>,
    next_sequence: u64,
    ticks: Vec<TimerTick>,
    /// While true no timer counts time or ticks (the .NET `Timer.PausedAll`); distinct from the
    /// engine pause.
    pub paused_all: bool,
}

impl TimerManager {
    /// No timers.
    pub fn new() -> TimerManager {
        TimerManager::default()
    }

    /// Adds a timer (the .NET `Timer.Add`). A NAME already in use replaces that timer. Fails, and
    /// changes nothing, for a length that is not valid.
    pub fn add(&mut self, id: Option<&str>, timer_type: TimerType, cycles: TimerCycles, length_seconds: f64) -> Result<TimerId, EngineError> {
        let timer = Timer::new(id, timer_type, cycles, length_seconds)?;
        Ok(self.insert(timer))
    }

    /// Adds a timer built by the caller (its sequence is set by the manager; a name in use
    /// replaces that timer).
    pub fn insert(&mut self, mut timer: Timer) -> TimerId {
        if let Some(name) = timer.name.clone() {
            self.remove_named(&name);
        }
        timer.sequence = self.next_sequence;
        self.next_sequence += 1;
        self.timers.insert(timer)
    }

    /// Puts a timer back under a known id (a developer's own restore). Its `sequence` is kept and
    /// later additions are ordered after it.
    pub fn insert_at(&mut self, id: TimerId, timer: Timer) -> Result<(), EngineError> {
        validate_length(timer.length_seconds)?;
        self.next_sequence = self.next_sequence.max(timer.sequence + 1);
        self.timers.insert_at(id, timer);
        Ok(())
    }

    /// Removes a timer; true when it existed (the .NET `Dispose`).
    pub fn remove(&mut self, id: TimerId) -> bool {
        self.timers.remove(id).is_some()
    }

    /// Removes the timer with a name; true when one existed (the .NET `Timer.Remove(id)`).
    pub fn remove_named(&mut self, name: &str) -> bool {
        match self.find(name) {
            Some(id) => self.remove(id),
            None => false,
        }
    }

    /// Removes every timer and every undrained tick (the .NET `Timer.ClearAll`).
    pub fn clear_all(&mut self) {
        self.timers.clear();
        self.ticks.clear();
    }

    /// The timer with a name.
    pub fn find(&self, name: &str) -> Option<TimerId> {
        self.timers.iter().find(|(_, t)| t.name.as_deref() == Some(name)).map(|(id, _)| id)
    }

    /// A timer.
    pub fn timer(&self, id: TimerId) -> Option<&Timer> {
        self.timers.get(id)
    }

    /// A timer, for changing.
    pub fn timer_mut(&mut self, id: TimerId) -> Option<&mut Timer> {
        self.timers.get_mut(id)
    }

    /// Whether a timer exists.
    pub fn contains(&self, id: TimerId) -> bool {
        self.timers.contains(id)
    }

    /// Sets one timer's paused flag; false when there is no such timer.
    pub fn set_paused(&mut self, id: TimerId, paused: bool) -> bool {
        match self.timers.get_mut(id) {
            Some(t) => {
                t.paused = paused;
                true
            }
            None => false,
        }
    }

    /// Every timer id, in the order the timers were added.
    pub fn ids(&self) -> Vec<TimerId> {
        let mut ids: Vec<(u64, TimerId)> = self.timers.iter().map(|(id, t)| (t.sequence, id)).collect();
        ids.sort();
        ids.into_iter().map(|(_, id)| id).collect()
    }

    /// The number of timers.
    pub fn len(&self) -> usize {
        self.timers.len()
    }

    /// Whether there are no timers.
    pub fn is_empty(&self) -> bool {
        self.timers.is_empty()
    }

    /// Takes the ticks since the last call, in order.
    pub fn take_ticks(&mut self) -> Vec<TimerTick> {
        std::mem::take(&mut self.ticks)
    }

    /// The ticks waiting to be taken.
    pub fn ticks(&self) -> &[TimerTick] {
        &self.ticks
    }

    /// Advances the timers of one type by `delta_seconds` (NaN, infinite or negative count as 0)
    /// and records their ticks. The engine calls it through [`pre_step`] and [`post_step`]; a
    /// game that runs without the engine loop (tests, Mode B) may call it directly.
    pub fn advance(&mut self, timer_type: TimerType, delta_seconds: f64) {
        if self.paused_all {
            return;
        }
        let delta = if delta_seconds.is_finite() && delta_seconds > 0.0 { delta_seconds } else { 0.0 };
        let mut finished = Vec::new();
        for id in self.ids() {
            let Some(timer) = self.timers.get_mut(id) else { continue };
            if timer.timer_type != timer_type || timer.paused {
                continue;
            }
            timer.elapsed_seconds += delta;
            // A tiny tolerance so that 1/60 s steps add up to a 1/60 s length.
            let epsilon = timer.length_seconds * 1e-9;
            if timer.elapsed_seconds + epsilon < timer.length_seconds {
                continue;
            }
            let over = (timer.elapsed_seconds - timer.length_seconds).max(0.0);
            let missed = ((over + epsilon) / timer.length_seconds).floor();
            let carry = (over - missed * timer.length_seconds).max(0.0);
            timer.elapsed_seconds = if carry < epsilon { 0.0 } else { carry };
            timer.tick_count += 1;
            let missed = if timer.cycles == TimerCycles::Once { 0 } else { missed as u64 };
            crate::engine::push_bounded(&mut self.ticks, TimerTick { id, name: timer.name.clone(), timer_type, missed });
            if timer.cycles == TimerCycles::Once {
                finished.push(id);
            }
        }
        for id in finished {
            self.timers.remove(id);
        }
    }
}

/// Advances the PreCycle timers by the step's delta (the engine calls it first
/// in each fixed step).
pub fn pre_step(m: &mut Managers, ctx: &CycleContext) {
    m.timers.advance(TimerType::PreCycle, ctx.delta_seconds);
}

/// Advances the PostCycle timers by the frame's delta (the engine calls it once
/// per frame after the frame's other upkeep).
pub fn post_step(m: &mut Managers, ctx: &CycleContext) {
    m.timers.advance(TimerType::PostCycle, ctx.delta_seconds);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(ticks: &[TimerTick]) -> Vec<String> {
        ticks.iter().map(|f| f.name.clone().unwrap_or_default()).collect()
    }

    #[test]
    fn lengths_are_validated_as_dotnet() {
        let mut m = TimerManager::new();
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1e-8, 1e12] {
            assert!(m.add(None, TimerType::PreCycle, TimerCycles::Once, bad).is_err(), "{bad}");
        }
        assert!(m.is_empty());
        assert!(m.add(None, TimerType::PreCycle, TimerCycles::Once, MIN_TIMER_LENGTH_SECONDS).is_ok());
        assert!(m.add(None, TimerType::PreCycle, TimerCycles::Once, MAX_TIMER_LENGTH_SECONDS).is_ok());
        let id = m.ids()[0];
        assert!(m.timer_mut(id).unwrap().set_length_seconds(0.0).is_err());
        assert_eq!(m.timer(id).unwrap().length_seconds(), MIN_TIMER_LENGTH_SECONDS);
    }

    #[test]
    fn repeating_timer_ticks_every_interval_without_drift() {
        let mut m = TimerManager::new();
        let id = m.add(Some("spawner"), TimerType::PreCycle, TimerCycles::Repeating, 2.5).unwrap();
        let mut ticks = 0;
        for _ in 0..(60 * 10) {
            m.advance(TimerType::PreCycle, 1.0 / 60.0);
            ticks += m.take_ticks().len();
        }
        assert_eq!(ticks, 4);
        assert_eq!(m.timer(id).unwrap().tick_count, 4);
        assert!(m.timer(id).unwrap().elapsed_seconds < 1e-6);
    }

    #[test]
    fn a_late_step_keeps_the_schedule() {
        let mut m = TimerManager::new();
        let id = m.add(None, TimerType::PreCycle, TimerCycles::Repeating, 1.0).unwrap();
        m.advance(TimerType::PreCycle, 1.25);
        assert_eq!(m.take_ticks().len(), 1);
        assert!((m.timer(id).unwrap().elapsed_seconds - 0.25).abs() < 1e-12);
        m.advance(TimerType::PreCycle, 0.75);
        assert_eq!(m.take_ticks().len(), 1);
    }

    #[test]
    fn a_stall_ticks_once_and_counts_the_missed_intervals() {
        let mut m = TimerManager::new();
        let id = m.add(Some("r"), TimerType::PreCycle, TimerCycles::Repeating, 1.0).unwrap();
        m.advance(TimerType::PreCycle, 3.5);
        let ticks = m.take_ticks();
        assert_eq!(ticks.len(), 1);
        assert_eq!(ticks[0].missed, 2);
        assert!((m.timer(id).unwrap().elapsed_seconds - 0.5).abs() < 1e-12);
    }

    #[test]
    fn once_timer_ticks_exactly_once_even_after_a_stall_and_is_removed() {
        let mut m = TimerManager::new();
        let id = m.add(Some("once"), TimerType::PostCycle, TimerCycles::Once, 0.5).unwrap();
        m.advance(TimerType::PostCycle, 10.0);
        let ticks = m.take_ticks();
        assert_eq!(ticks.len(), 1);
        assert_eq!(ticks[0].id, id);
        assert_eq!(ticks[0].missed, 0);
        assert!(!m.contains(id));
        m.advance(TimerType::PostCycle, 10.0);
        assert!(m.take_ticks().is_empty());
    }

    #[test]
    fn types_advance_separately() {
        let mut m = TimerManager::new();
        m.add(Some("pre"), TimerType::PreCycle, TimerCycles::Repeating, 1.0).unwrap();
        m.add(Some("post"), TimerType::PostCycle, TimerCycles::Repeating, 1.0).unwrap();
        m.advance(TimerType::PostCycle, 1.0);
        assert_eq!(names(&m.take_ticks()), ["post"]);
        m.advance(TimerType::PreCycle, 1.0);
        assert_eq!(names(&m.take_ticks()), ["pre"]);
    }

    #[test]
    fn engine_steps_drive_the_two_types() {
        let mut managers = Managers::default();
        managers.timers.add(Some("pre"), TimerType::PreCycle, TimerCycles::Once, 0.01).unwrap();
        managers.timers.add(Some("post"), TimerType::PostCycle, TimerCycles::Once, 0.01).unwrap();
        let ctx = CycleContext { delta_seconds: 1.0 / 60.0, time: 1.0 / 60.0, frame_number: 1, step: None };
        pre_step(&mut managers, &ctx);
        assert_eq!(names(&managers.timers.take_ticks()), ["pre"]);
        post_step(&mut managers, &ctx);
        assert_eq!(names(&managers.timers.take_ticks()), ["post"]);
    }

    #[test]
    fn paused_timers_and_paused_all_count_nothing() {
        let mut m = TimerManager::new();
        let a = m.add(Some("a"), TimerType::PreCycle, TimerCycles::Repeating, 1.0).unwrap();
        m.add(Some("b"), TimerType::PreCycle, TimerCycles::Repeating, 1.0).unwrap();
        assert!(m.set_paused(a, true));
        m.advance(TimerType::PreCycle, 1.0);
        assert_eq!(names(&m.take_ticks()), ["b"]);
        assert_eq!(m.timer(a).unwrap().elapsed_seconds, 0.0);
        m.paused_all = true;
        m.advance(TimerType::PreCycle, 5.0);
        assert!(m.take_ticks().is_empty());
        m.paused_all = false;
        m.set_paused(a, false);
        m.advance(TimerType::PreCycle, 1.0);
        assert_eq!(names(&m.take_ticks()), ["a", "b"]);
    }

    #[test]
    fn bad_deltas_count_as_zero() {
        let mut m = TimerManager::new();
        let id = m.add(None, TimerType::PreCycle, TimerCycles::Repeating, 1.0).unwrap();
        for d in [f64::NAN, f64::INFINITY, -3.0, 0.0] {
            m.advance(TimerType::PreCycle, d);
        }
        assert_eq!(m.timer(id).unwrap().elapsed_seconds, 0.0);
        assert!(m.take_ticks().is_empty());
    }

    #[test]
    fn a_name_in_use_replaces_the_timer_and_remove_named_works() {
        let mut m = TimerManager::new();
        let first = m.add(Some("x"), TimerType::PreCycle, TimerCycles::Repeating, 1.0).unwrap();
        let second = m.add(Some("x"), TimerType::PreCycle, TimerCycles::Repeating, 2.0).unwrap();
        assert!(!m.contains(first));
        assert_eq!(m.find("x"), Some(second));
        assert_eq!(m.len(), 1);
        assert!(m.remove_named("x"));
        assert!(!m.remove_named("x"));
        assert!(!m.remove(second));
        assert!(!m.set_paused(second, true));
    }

    #[test]
    fn ticks_come_in_the_order_added_and_clear_all_empties_everything() {
        let mut m = TimerManager::new();
        for name in ["c", "a", "b"] {
            m.add(Some(name), TimerType::PreCycle, TimerCycles::Repeating, 0.5).unwrap();
        }
        m.advance(TimerType::PreCycle, 0.5);
        assert_eq!(m.ticks().len(), 3);
        assert_eq!(names(&m.take_ticks()), ["c", "a", "b"]);
        m.advance(TimerType::PreCycle, 0.5);
        m.clear_all();
        assert!(m.is_empty() && m.ticks().is_empty());
    }

    #[test]
    fn remaining_seconds_counts_down() {
        let mut m = TimerManager::new();
        let id = m.add(None, TimerType::PreCycle, TimerCycles::Repeating, 2.0).unwrap();
        m.advance(TimerType::PreCycle, 0.5);
        assert!((m.timer(id).unwrap().remaining_seconds() - 1.5).abs() < 1e-12);
    }

    #[test]
    fn public_api_round_trip_rebuilds_the_timers() {
        let mut m = TimerManager::new();
        m.add(Some("spawn"), TimerType::PreCycle, TimerCycles::Repeating, 2.5).unwrap();
        let once = m.add(Some("boss"), TimerType::PostCycle, TimerCycles::Once, 30.0).unwrap();
        m.advance(TimerType::PreCycle, 1.0);
        m.advance(TimerType::PostCycle, 4.0);
        m.set_paused(once, true);
        m.paused_all = false;
        // Read everything ...
        let saved: Vec<(TimerId, Timer)> = m.ids().into_iter().map(|id| (id, m.timer(id).unwrap().clone())).collect();
        // ... and set it into a fresh manager.
        let mut restored = TimerManager::new();
        for (id, timer) in &saved {
            restored.insert_at(*id, timer.clone()).unwrap();
        }
        restored.paused_all = m.paused_all;
        assert_eq!(restored.ids(), m.ids());
        for (id, timer) in &saved {
            assert_eq!(restored.timer(*id), Some(timer));
        }
        // Both behave the same from here.
        m.advance(TimerType::PreCycle, 1.5);
        restored.advance(TimerType::PreCycle, 1.5);
        assert_eq!(m.take_ticks(), restored.take_ticks());
        let late = restored.add(Some("late"), TimerType::PreCycle, TimerCycles::Once, 1.0).unwrap();
        assert_eq!(*restored.ids().last().unwrap(), late);
    }

    #[test]
    fn ticks_nobody_takes_do_not_pile_up() {
        let mut managers = crate::engine::Managers::default();
        managers.timers.add(Some("t"), TimerType::PreCycle, TimerCycles::Repeating, 0.01).unwrap();
        let ctx = CycleContext { delta_seconds: 0.01, time: 0.0, frame_number: 1, step: None };
        for _ in 0..(crate::engine::MAX_PENDING_EVENTS * 3) {
            pre_step(&mut managers, &ctx);
        }
        assert_eq!(managers.timers.take_ticks().len(), crate::engine::MAX_PENDING_EVENTS);
    }
}
