//! The pending presentation steps of the table (the desktop game's `PresentationQueue`), drained one at a time: a
//! step starts (it queues its table animation), then the queue waits until the table has settled and the step's hold
//! time has passed before starting the next. Nothing blocks; steps that start no animation pass at once (up to 64 in
//! one update, so a burst of bookkeeping steps never costs a frame each).
//!
//! The queue holds the steps; whoever owns it starts each one ([`PresentationQueue::next_ready`] hands the next step
//! over when the previous one is done), because starting a step needs the table, which the queue does not own.

use std::collections::VecDeque;

/// One pending step.
#[derive(Debug, Clone, PartialEq)]
struct Pending<T> {
    name: String,
    item: T,
    hold: f64,
}

/// What a flush took: the seconds from its first step until the queue emptied, and its step count.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flush {
    /// Seconds.
    pub seconds: f64,
    /// Steps.
    pub steps: usize,
}

/// The queue of steps of type `T`.
#[derive(Debug, Clone)]
pub struct PresentationQueue<T> {
    steps: VecDeque<Pending<T>>,
    current: Option<(String, f64)>,
    current_seconds: f64,
    flush_seconds: f64,
    flush_steps: usize,
    flushes: Vec<Flush>,
}

impl<T> Default for PresentationQueue<T> {
    fn default() -> Self {
        PresentationQueue { steps: VecDeque::new(), current: None, current_seconds: 0.0, flush_seconds: 0.0, flush_steps: 0, flushes: Vec::new() }
    }
}

/// The most steps started in one update.
pub const STEPS_PER_UPDATE: usize = 64;

impl<T> PresentationQueue<T> {
    /// An empty queue.
    pub fn new() -> PresentationQueue<T> {
        PresentationQueue::default()
    }

    /// True when no step is running or waiting.
    pub fn is_idle(&self) -> bool {
        self.current.is_none() && self.steps.is_empty()
    }

    /// Steps waiting (not counting the running one).
    pub fn pending(&self) -> usize {
        self.steps.len()
    }

    /// The name of the running step.
    pub fn current(&self) -> Option<&str> {
        self.current.as_ref().map(|(n, _)| n.as_str())
    }

    /// Queues a step that lasts at least `hold_seconds` after its animation.
    pub fn enqueue(&mut self, name: impl Into<String>, item: T, hold_seconds: f64) {
        self.steps.push_back(Pending { name: name.into(), item, hold: hold_seconds.max(0.0) });
    }

    /// Advances the clocks; call once per update before [`next_ready`](Self::next_ready).
    pub fn tick(&mut self, seconds: f64) {
        if !self.is_idle() {
            self.flush_seconds += seconds;
        }
        if self.current.is_some() {
            self.current_seconds += seconds;
        }
    }

    /// The next step to start, when the running one is done (the table settled and its hold passed): the step becomes
    /// the running one. `None` while the running step is not done, or when nothing waits.
    pub fn next_ready(&mut self, table_busy: bool) -> Option<T> {
        if let Some((_, hold)) = &self.current {
            if table_busy || self.current_seconds < *hold {
                return None;
            }
            self.current = None;
        }
        match self.steps.pop_front() {
            None => {
                if self.flush_steps > 0 {
                    self.flushes.push(Flush { seconds: self.flush_seconds, steps: self.flush_steps });
                }
                self.flush_seconds = 0.0;
                self.flush_steps = 0;
                None
            }
            Some(step) => {
                self.current = Some((step.name, step.hold));
                self.current_seconds = 0.0;
                self.flush_steps += 1;
                Some(step.item)
            }
        }
    }

    /// The flushes finished since the last call (the desktop logs those over two seconds).
    pub fn take_flushes(&mut self) -> Vec<Flush> {
        std::mem::take(&mut self.flushes)
    }

    /// Drops every waiting step (a new game).
    pub fn clear(&mut self) {
        self.steps.clear();
        self.current = None;
        self.flush_seconds = 0.0;
        self.flush_steps = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_that_animate_nothing_pass_in_one_update() {
        let mut q = PresentationQueue::new();
        for i in 0..5 {
            q.enqueue(format!("s{i}"), i, 0.0);
        }
        let mut started = Vec::new();
        q.tick(0.016);
        for _ in 0..STEPS_PER_UPDATE {
            match q.next_ready(false) {
                Some(i) => started.push(i),
                None => break,
            }
        }

        assert_eq!(started, vec![0, 1, 2, 3, 4]);
        assert!(q.is_idle());
        assert_eq!(q.take_flushes().len(), 1);
    }

    #[test]
    fn a_step_waits_for_the_table_and_its_hold() {
        let mut q = PresentationQueue::new();
        q.enqueue("a", 1, 0.5);
        q.enqueue("b", 2, 0.0);
        assert_eq!(q.next_ready(false), Some(1));
        q.tick(0.2);
        assert_eq!(q.next_ready(false), None, "the hold has not passed");
        q.tick(0.4);
        assert_eq!(q.next_ready(true), None, "the table is still animating");
        assert_eq!(q.next_ready(false), Some(2));
        assert_eq!(q.current(), Some("b"));
    }

    #[test]
    fn clearing_drops_everything() {
        let mut q = PresentationQueue::new();
        q.enqueue("a", 1, 9.0);
        q.next_ready(false);
        q.enqueue("b", 2, 0.0);
        q.clear();
        assert!(q.is_idle());
        assert_eq!(q.pending(), 0);
    }
}
