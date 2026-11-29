//! Frame animation: [`FrameSequence`], [`CycleType`], [`Cycle`], [`Animator`], the
//! [`CycleLibrary`] of cycles by key, and the [`AnimationManager`] of tile animators.
//!
//! As the .NET engine: a sequence of tilesheet frames, played as a CYCLE with a throttle (the
//! seconds each frame shows) or per-frame durations, Simple (once and stop), Repeating (loop) or
//! PingPong (forward then back); cycles chain (`next_cycle`) and may hide their tile at the end;
//! a throttle of 0 or below stops the animation. Timing is simulation time: animators advance in
//! the engine's fixed step, so they stand still while the engine is paused.
//!
//! Differences from .NET, on purpose:
//! - Animator events are an EVENT QUEUE ([`Animator::take_events`]), not C# events.
//! - Cycle keys live in a [`CycleLibrary`] the game owns or uses through
//!   [`AnimationManager::cycles`], not in a global registry. Starting by key takes a CLONE, as
//!   .NET's does.
//! - A new cycle has NO next cycle ([`NextCycle::None`]): a Simple cycle stops at its end. .NET
//!   chains a new cycle to itself; [`NextCycle::Itself`] gives that.
//!
//! WHEN A SIMPLE CYCLE ENDS: with no next cycle, the moment its LAST frame is shown (so
//! [`Cycle::total_cycle_time`] - all frames but the last, as .NET's - is exactly the time to the
//! end); with a next cycle, after the last frame has shown for its own time, and then the next
//! cycle starts on its first frame.
//!
//! The engine calls [`cycle_step`].

use std::collections::BTreeMap;

use crate::engine::{CycleContext, Managers};
use crate::error::EngineError;
use crate::handle::HandleArena;
use crate::ids::{AnimatorId, AnimatorMarker, FrameRef, TileRef};

pub use crate::engine::MAX_PENDING_EVENTS;

use crate::engine::push_bounded;

/// How a sequence is played (the .NET `CycleType`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CycleType {
    /// Once through, then the cycle ends.
    #[default]
    Simple,
    /// Back to the first frame after the last, for ever.
    Repeating,
    /// Forward to the last frame, back to the first, for ever.
    PingPong,
}

impl CycleType {
    /// The .NET name.
    pub fn name(self) -> &'static str {
        match self {
            CycleType::Simple => "Simple",
            CycleType::Repeating => "Repeating",
            CycleType::PingPong => "PingPong",
        }
    }

    /// The type of a .NET name.
    pub fn from_name(name: &str) -> Option<CycleType> {
        [CycleType::Simple, CycleType::Repeating, CycleType::PingPong].into_iter().find(|t| t.name() == name)
    }
}

fn valid_duration(seconds: f64) -> Result<f64, EngineError> {
    if seconds.is_finite() && seconds > 0.0 {
        Ok(seconds)
    } else {
        Err(EngineError::invalid(format!("A frame duration must be positive and finite, not {seconds}.")))
    }
}

/// The frames of an animation, each optionally with its own display time (the .NET
/// `FrameSequence`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FrameSequence {
    frames: Vec<FrameRef>,
    durations: Vec<Option<f64>>,
    /// How the sequence is played (.NET `SequenceCycleType`).
    pub cycle_type: CycleType,
}

impl FrameSequence {
    /// An empty Simple sequence.
    pub fn new() -> FrameSequence {
        FrameSequence::default()
    }

    /// A sequence of frames with no durations of their own.
    pub fn from_frames(frames: impl IntoIterator<Item = FrameRef>, cycle_type: CycleType) -> FrameSequence {
        let frames: Vec<FrameRef> = frames.into_iter().collect();
        FrameSequence { durations: vec![None; frames.len()], frames, cycle_type }
    }

    /// Adds a frame that shows for the cycle's throttle.
    pub fn add_frame(&mut self, frame: FrameRef) {
        self.frames.push(frame);
        self.durations.push(None);
    }

    /// Adds a frame that shows for its own time (positive and finite).
    pub fn add_frame_with_duration(&mut self, frame: FrameRef, duration_seconds: f64) -> Result<(), EngineError> {
        let d = valid_duration(duration_seconds)?;
        self.frames.push(frame);
        self.durations.push(Some(d));
        Ok(())
    }

    /// Inserts a frame at an index (at most the length), with no duration of its own.
    pub fn insert_frame(&mut self, index: usize, frame: FrameRef) -> Result<(), EngineError> {
        if index > self.frames.len() {
            return Err(EngineError::invalid(format!("Frame index {index} is past the end of a {}-frame sequence.", self.frames.len())));
        }
        self.frames.insert(index, frame);
        self.durations.insert(index, None);
        Ok(())
    }

    /// Removes a frame (the others keep their durations); returns it.
    pub fn remove_frame(&mut self, index: usize) -> Option<FrameRef> {
        if index >= self.frames.len() {
            return None;
        }
        self.durations.remove(index);
        Some(self.frames.remove(index))
    }

    /// Replaces the frame at an index; returns whether there was one.
    pub fn set_frame(&mut self, index: usize, frame: FrameRef) -> bool {
        match self.frames.get_mut(index) {
            Some(f) => {
                *f = frame;
                true
            }
            None => false,
        }
    }

    /// The frame at an index.
    pub fn frame(&self, index: usize) -> Option<FrameRef> {
        self.frames.get(index).copied()
    }

    /// Every frame, in order.
    pub fn frames(&self) -> &[FrameRef] {
        &self.frames
    }

    /// The number of frames.
    pub fn len(&self) -> usize {
        self.frames.len()
    }

    /// Whether there are no frames.
    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }

    /// A frame's own display time (`None` = the cycle's throttle, or no such frame).
    pub fn get_duration_seconds(&self, index: usize) -> Option<f64> {
        self.durations.get(index).copied().flatten()
    }

    /// Sets a frame's own display time (`None` = back to the throttle). Fails for no such frame
    /// and for a time that is not positive and finite.
    pub fn set_duration_seconds(&mut self, index: usize, duration_seconds: Option<f64>) -> Result<(), EngineError> {
        let checked = duration_seconds.map(valid_duration).transpose()?;
        let len = self.frames.len();
        let slot = self.durations.get_mut(index).ok_or_else(|| EngineError::invalid(format!("No frame {index} in a {len}-frame sequence.")))?;
        *slot = checked;
        Ok(())
    }

    /// Whether any frame has its own display time.
    pub fn has_frame_durations(&self) -> bool {
        self.durations.iter().any(Option::is_some)
    }

    /// Takes every frame's own display time away.
    pub fn clear_frame_durations(&mut self) {
        self.durations.iter_mut().for_each(|d| *d = None);
    }
}

/// What follows a cycle when it ends (only a Simple cycle ends).
#[derive(Clone, Debug, Default, PartialEq)]
pub enum NextCycle {
    /// Nothing: the animation stops (and hides its tile with `hide_tile_on_cycle_end`).
    #[default]
    None,
    /// The same cycle again (the .NET default for a new cycle).
    Itself,
    /// A cycle from the [`CycleLibrary`] by key (a clone; nothing follows if the key is missing).
    Key(String),
    /// A cycle carried here.
    Cycle(Box<Cycle>),
}

/// A sequence played at a pace (the .NET `Cycle`).
#[derive(Clone, Debug, PartialEq)]
pub struct Cycle {
    /// The frames.
    pub sequence: FrameSequence,
    /// The seconds each frame without its own duration shows (0 or below stops the animation).
    pub throttle_seconds: f64,
    /// The cycle's key (its name in a library).
    pub key: String,
    /// What follows when a Simple cycle ends.
    pub next_cycle: NextCycle,
    /// Hide the tile when the cycle ends with nothing following.
    pub hide_tile_on_cycle_end: bool,
}

impl Cycle {
    /// A cycle with no next cycle (see the module notes).
    pub fn new(sequence: FrameSequence, throttle_seconds: f64, key: &str) -> Cycle {
        Cycle { sequence, throttle_seconds, key: key.to_string(), next_cycle: NextCycle::None, hide_tile_on_cycle_end: false }
    }

    /// The seconds frame `index` shows: its own duration, else the throttle.
    pub fn frame_duration_seconds(&self, index: usize) -> f64 {
        self.sequence.get_duration_seconds(index).unwrap_or(self.throttle_seconds)
    }

    /// The time of one pass, as .NET counts it: Simple - every frame but the last; Repeating -
    /// every frame; PingPong - the two end frames once and the middle frames twice.
    pub fn total_cycle_time(&self) -> f64 {
        let n = self.sequence.len();
        if n == 0 {
            return 0.0;
        }
        let d = |i: usize| self.frame_duration_seconds(i);
        match self.sequence.cycle_type {
            CycleType::Simple => (0..n - 1).map(d).sum(),
            CycleType::Repeating => (0..n).map(d).sum(),
            CycleType::PingPong => {
                if n == 1 {
                    d(0)
                } else {
                    d(0) + d(n - 1) + (1..n - 1).map(|i| 2.0 * d(i)).sum::<f64>()
                }
            }
        }
    }
}

/// Cycles by key (the .NET global cycle registry, as a value the game owns). Registering a key
/// again replaces the cycle; [`get`](Self::get) hands out a CLONE, so retiming it leaves the
/// registered one alone.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CycleLibrary {
    cycles: BTreeMap<String, Cycle>,
}

impl CycleLibrary {
    /// An empty library.
    pub fn new() -> CycleLibrary {
        CycleLibrary::default()
    }

    /// Registers a cycle under its key (replacing one of the same key).
    pub fn register(&mut self, cycle: Cycle) {
        self.cycles.insert(cycle.key.clone(), cycle);
    }

    /// A clone of a cycle.
    pub fn get(&self, key: &str) -> Option<Cycle> {
        self.cycles.get(key).cloned()
    }

    /// The registered cycle itself (to change it).
    pub fn get_mut(&mut self, key: &str) -> Option<&mut Cycle> {
        self.cycles.get_mut(key)
    }

    /// Whether a key is registered.
    pub fn contains(&self, key: &str) -> bool {
        self.cycles.contains_key(key)
    }

    /// Removes a cycle; returns it.
    pub fn remove(&mut self, key: &str) -> Option<Cycle> {
        self.cycles.remove(key)
    }

    /// Every key, sorted.
    pub fn keys(&self) -> Vec<String> {
        self.cycles.keys().cloned().collect()
    }

    /// Every cycle, by key order.
    pub fn iter(&self) -> impl Iterator<Item = &Cycle> {
        self.cycles.values()
    }

    /// The number of cycles.
    pub fn len(&self) -> usize {
        self.cycles.len()
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.cycles.is_empty()
    }

    /// Removes every cycle.
    pub fn clear(&mut self) {
        self.cycles.clear();
    }
}

/// What an animator reports (the .NET `Started`, `Stopped`, `Cycled` events, plus the end of a
/// cycle, chaining and hiding).
#[derive(Clone, Debug, PartialEq)]
pub enum AnimatorEvent {
    /// The animation started.
    Started,
    /// The animation stopped (by the game, at the end of a Simple cycle, or for a throttle of 0
    /// or below).
    Stopped,
    /// The animator moved to another frame.
    Cycled {
        /// The frame's index in the sequence.
        frame_index: usize,
        /// The frame now showing.
        frame: FrameRef,
    },
    /// A Simple cycle reached its end.
    CycleEnded {
        /// The cycle's key.
        key: String,
    },
    /// The next cycle took over.
    Chained {
        /// The ended cycle's key.
        from: String,
        /// The next cycle's key.
        to: String,
    },
    /// The cycle ended with `hide_tile_on_cycle_end`: the tile should no longer be drawn.
    Hidden,
}

/// Plays one cycle at a time (the .NET `Animator`). Every piece of its state is readable and
/// settable.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Animator {
    current_cycle: Option<Cycle>,
    running: bool,
    frame_index: usize,
    reverse: bool,
    elapsed_in_frame: f64,
    hidden: bool,
    events: Vec<AnimatorEvent>,
}

/// The most frame changes one call to [`Animator::advance`] makes (a guard against durations far
/// shorter than the step; the remaining time is dropped).
pub const MAX_FRAME_CHANGES_PER_ADVANCE: usize = 1000;

impl Animator {
    /// An animator with no cycle.
    pub fn new() -> Animator {
        Animator::default()
    }

    /// An animator with a cycle, not yet started.
    pub fn with_cycle(cycle: Cycle) -> Animator {
        Animator { current_cycle: Some(cycle), ..Animator::default() }
    }

    /// The cycle being played.
    pub fn current_cycle(&self) -> Option<&Cycle> {
        self.current_cycle.as_ref()
    }

    /// The cycle being played, to change it (retiming takes effect at once).
    pub fn current_cycle_mut(&mut self) -> Option<&mut Cycle> {
        self.current_cycle.as_mut()
    }

    /// Sets the cycle (the .NET `CurrentCycle` setter): playback goes back to its first frame and
    /// whether the animator runs is unchanged.
    pub fn set_current_cycle(&mut self, cycle: Option<Cycle>) {
        self.current_cycle = cycle;
        self.frame_index = 0;
        self.reverse = false;
        self.elapsed_in_frame = 0.0;
    }

    /// Takes a clone of a library cycle and makes it current (.NET `SetCurrentCycle(key)`);
    /// returns false when the key is not registered.
    pub fn set_current_cycle_key(&mut self, library: &CycleLibrary, key: &str) -> bool {
        match library.get(key) {
            Some(c) => {
                self.set_current_cycle(Some(c));
                true
            }
            None => false,
        }
    }

    /// Starts the current cycle from its first frame (shown again if it was hidden). Returns
    /// false - and starts nothing - without a cycle or frames; a first frame whose time is 0 or
    /// below starts and stops at once (the .NET auto-stop).
    pub fn start_animation(&mut self) -> bool {
        let Some(cycle) = &self.current_cycle else { return false };
        if cycle.sequence.is_empty() {
            return false;
        }
        let first_ok = valid_duration(cycle.frame_duration_seconds(0)).is_ok();
        self.frame_index = 0;
        self.reverse = false;
        self.elapsed_in_frame = 0.0;
        self.hidden = false;
        self.running = true;
        push_bounded(&mut self.events, AnimatorEvent::Started);
        if !first_ok {
            self.stop_animation();
        }
        true
    }

    /// Takes a clone of a library cycle and starts it (.NET `StartAnimation(key)`); false when the
    /// key is not registered.
    pub fn start_animation_key(&mut self, library: &CycleLibrary, key: &str) -> bool {
        self.set_current_cycle_key(library, key) && self.start_animation()
    }

    /// Stops where it is (the frame stays).
    pub fn stop_animation(&mut self) {
        if self.running {
            self.running = false;
            push_bounded(&mut self.events, AnimatorEvent::Stopped);
        }
    }

    /// Whether it is running.
    pub fn is_running(&self) -> bool {
        self.running
    }

    /// Sets whether it runs without any event (to restore a developer's own save).
    pub fn set_running(&mut self, running: bool) {
        self.running = running;
    }

    /// The index of the frame showing.
    pub fn frame_index(&self) -> usize {
        self.frame_index
    }

    /// Jumps to a frame (clamped to the sequence); the time in the frame starts again.
    pub fn set_frame_index(&mut self, index: usize) {
        let len = self.current_cycle.as_ref().map_or(0, |c| c.sequence.len());
        self.frame_index = if len == 0 { 0 } else { index.min(len - 1) };
        self.elapsed_in_frame = 0.0;
    }

    /// Whether a ping-pong cycle is playing backwards.
    pub fn is_reversed(&self) -> bool {
        self.reverse
    }

    /// Sets the ping-pong direction.
    pub fn set_reversed(&mut self, reverse: bool) {
        self.reverse = reverse;
    }

    /// The seconds the current frame has shown.
    pub fn elapsed_in_frame(&self) -> f64 {
        self.elapsed_in_frame
    }

    /// Sets the seconds the current frame has shown (a value that is not finite or below 0 is 0).
    pub fn set_elapsed_in_frame(&mut self, seconds: f64) {
        self.elapsed_in_frame = if seconds.is_finite() && seconds > 0.0 { seconds } else { 0.0 };
    }

    /// Whether the cycle ended with `hide_tile_on_cycle_end`.
    pub fn is_hidden(&self) -> bool {
        self.hidden
    }

    /// Sets the hidden flag.
    pub fn set_hidden(&mut self, hidden: bool) {
        self.hidden = hidden;
    }

    /// The frame showing (`None` without a cycle or frames).
    pub fn current_frame(&self) -> Option<FrameRef> {
        self.current_cycle.as_ref()?.sequence.frame(self.frame_index)
    }

    /// The seconds the frame showing is shown for (the .NET `CurrentFrameDurationSeconds`).
    pub fn current_frame_duration_seconds(&self) -> Option<f64> {
        let c = self.current_cycle.as_ref()?;
        (!c.sequence.is_empty()).then(|| c.frame_duration_seconds(self.frame_index))
    }

    /// Every event since the last call, oldest first.
    pub fn take_events(&mut self) -> Vec<AnimatorEvent> {
        std::mem::take(&mut self.events)
    }

    /// The events waiting (nothing is taken).
    pub fn pending_events(&self) -> &[AnimatorEvent] {
        &self.events
    }

    fn emit_frame(&mut self) {
        if let Some(frame) = self.current_frame() {
            push_bounded(&mut self.events, AnimatorEvent::Cycled { frame_index: self.frame_index, frame });
        }
    }

    /// Ends a Simple cycle with nothing following.
    fn end_without_next(&mut self) {
        let (key, hide) = match &self.current_cycle {
            Some(c) => (c.key.clone(), c.hide_tile_on_cycle_end),
            None => return,
        };
        push_bounded(&mut self.events, AnimatorEvent::CycleEnded { key });
        if hide {
            self.hidden = true;
            push_bounded(&mut self.events, AnimatorEvent::Hidden);
        }
        self.stop_animation();
    }

    /// The cycle that follows the current one, if any.
    fn next_of(&self, library: &CycleLibrary) -> Option<Cycle> {
        let c = self.current_cycle.as_ref()?;
        match &c.next_cycle {
            NextCycle::None => None,
            NextCycle::Itself => Some(c.clone()),
            NextCycle::Key(k) => library.get(k),
            NextCycle::Cycle(b) => Some((**b).clone()),
        }
    }

    /// Advances by `delta_seconds` of simulation time (the engine does this every fixed step;
    /// call it yourself for an animator of your own). `library` resolves `NextCycle::Key`.
    /// Returns whether the frame changed. A delta that is not finite or not positive does nothing.
    pub fn advance(&mut self, delta_seconds: f64, library: &CycleLibrary) -> bool {
        if !self.running || !(delta_seconds.is_finite() && delta_seconds > 0.0) {
            return false;
        }
        let start_frame = self.current_frame();
        self.elapsed_in_frame += delta_seconds;
        let mut changes = 0;
        loop {
            let (n, cycle_type, has_next, d) = match &self.current_cycle {
                Some(c) => (
                    c.sequence.len(),
                    c.sequence.cycle_type,
                    !matches!(c.next_cycle, NextCycle::None),
                    c.frame_duration_seconds(self.frame_index),
                ),
                None => (0, CycleType::Simple, false, 0.0),
            };
            if n == 0 {
                self.stop_animation();
                break;
            }
            if cycle_type == CycleType::Simple && self.frame_index + 1 >= n && !has_next {
                self.end_without_next();
                break;
            }
            if !(d.is_finite() && d > 0.0) {
                self.stop_animation();
                break;
            }
            if self.elapsed_in_frame < d {
                break;
            }
            if changes >= MAX_FRAME_CHANGES_PER_ADVANCE {
                self.elapsed_in_frame = 0.0;
                break;
            }
            changes += 1;
            self.elapsed_in_frame -= d;
            match cycle_type {
                CycleType::Simple => {
                    if self.frame_index + 1 < n {
                        self.frame_index += 1;
                        self.emit_frame();
                    } else {
                        // The last frame has shown for its time and a next cycle follows.
                        let from = self.current_cycle.as_ref().map(|c| c.key.clone()).unwrap_or_default();
                        match self.next_of(library) {
                            Some(next) => {
                                let to = next.key.clone();
                                push_bounded(&mut self.events, AnimatorEvent::CycleEnded { key: from.clone() });
                                push_bounded(&mut self.events, AnimatorEvent::Chained { from, to });
                                self.current_cycle = Some(next);
                                self.frame_index = 0;
                                self.reverse = false;
                                self.emit_frame();
                            }
                            None => {
                                self.end_without_next();
                                break;
                            }
                        }
                    }
                }
                CycleType::Repeating => {
                    if n > 1 {
                        self.frame_index = (self.frame_index + 1) % n;
                        self.emit_frame();
                    }
                }
                CycleType::PingPong => {
                    if n > 1 {
                        if !self.reverse {
                            if self.frame_index + 1 < n {
                                self.frame_index += 1;
                            } else {
                                self.frame_index -= 1;
                            }
                        } else if self.frame_index > 0 {
                            self.frame_index -= 1;
                        } else {
                            self.frame_index += 1;
                        }
                        if self.frame_index + 1 == n {
                            self.reverse = true;
                        } else if self.frame_index == 0 {
                            self.reverse = false;
                        }
                        self.emit_frame();
                    }
                }
            }
            if !self.running {
                break;
            }
        }
        self.current_frame() != start_frame
    }
}

/// One animator of the manager, and the tile it drives (if any).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AnimatorEntry {
    /// The animator.
    pub animator: Animator,
    /// The scene tile whose frame it sets (`None`: the game reads the frame itself).
    pub tile: Option<TileRef>,
}

/// A frame change of a tile animator, for the scene's tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TileFrameChange {
    /// The animator.
    pub animator: AnimatorId,
    /// The tile.
    pub tile: TileRef,
    /// Its new frame.
    pub frame: FrameRef,
    /// Whether the cycle hid it.
    pub hidden: bool,
}

/// Animators that are not a sprite's own - the animators of scene TILES (.NET's
/// `EnableAnimator`: make one with [`create_animator`](Self::create_animator) naming the tile, and
/// keep its id in the tile's `animator` field) - and the engine's cycle library
/// (`engine.managers.animations`).
#[derive(Clone, Debug, Default)]
pub struct AnimationManager {
    /// The cycles by key (sprite animators started by key use it too).
    pub cycles: CycleLibrary,
    animators: HandleArena<AnimatorEntry, AnimatorMarker>,
    events: Vec<(AnimatorId, AnimatorEvent)>,
    tile_changes: Vec<TileFrameChange>,
    merge_work: u64,
}

impl AnimationManager {
    /// An empty manager.
    pub fn new() -> AnimationManager {
        AnimationManager::default()
    }

    /// Makes an animator (driving a tile, or none) and returns its id.
    pub fn create_animator(&mut self, animator: Animator, tile: Option<TileRef>) -> AnimatorId {
        self.animators.insert(AnimatorEntry { animator, tile })
    }

    /// Puts an animator at exactly an id (to restore a developer's own save).
    pub fn insert_at(&mut self, id: AnimatorId, entry: AnimatorEntry) -> Option<AnimatorEntry> {
        self.animators.insert_at(id, entry)
    }

    /// An animator.
    pub fn get(&self, id: AnimatorId) -> Option<&AnimatorEntry> {
        self.animators.get(id)
    }

    /// An animator, to change it.
    pub fn get_mut(&mut self, id: AnimatorId) -> Option<&mut AnimatorEntry> {
        self.animators.get_mut(id)
    }

    /// Removes an animator; returns it.
    pub fn remove(&mut self, id: AnimatorId) -> Option<AnimatorEntry> {
        self.animators.remove(id)
    }

    /// Every animator with its id.
    pub fn iter(&self) -> impl Iterator<Item = (AnimatorId, &AnimatorEntry)> {
        self.animators.iter()
    }

    /// The number of animators.
    pub fn len(&self) -> usize {
        self.animators.len()
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.animators.is_empty()
    }

    /// Removes every animator and every waiting event (the library stays).
    pub fn clear(&mut self) {
        self.animators.clear();
        self.events.clear();
        self.tile_changes.clear();
    }

    /// Advances every running animator by `delta_seconds`; their events are queued
    /// ([`take_events`](Self::take_events)) and the frame changes of tile animators too
    /// ([`take_tile_frame_changes`](Self::take_tile_frame_changes)).
    pub fn advance(&mut self, delta_seconds: f64) {
        let library = &self.cycles;
        // Where each animator's waiting change is (changes not yet applied), so merging a new
        // change costs one lookup, not a search of the list.
        let mut waiting: std::collections::HashMap<AnimatorId, usize> =
            self.tile_changes.iter().enumerate().map(|(i, c)| (c.animator, i)).collect();
        for (id, entry) in self.animators.iter_mut() {
            let was_hidden = entry.animator.is_hidden();
            let changed = entry.animator.advance(delta_seconds, library);
            for e in entry.animator.take_events() {
                push_bounded(&mut self.events, (id, e));
            }
            if let (Some(tile), Some(frame)) = (entry.tile, entry.animator.current_frame()) {
                if changed || was_hidden != entry.animator.is_hidden() {
                    let change = TileFrameChange { animator: id, tile, frame, hidden: entry.animator.is_hidden() };
                    // Only the latest change of each animator is kept (never more than one per
                    // animator, so nothing needs dropping).
                    self.merge_work += 1;
                    match waiting.get(&id) {
                        Some(&i) => self.tile_changes[i] = change,
                        None => {
                            waiting.insert(id, self.tile_changes.len());
                            self.tile_changes.push(change);
                        }
                    }
                }
            }
        }
    }

    /// How many tile frame changes have been merged into the waiting list, ever (a work counter:
    /// one per change, however many are waiting). Not in .NET.
    pub fn tile_change_merges(&self) -> u64 {
        self.merge_work
    }

    /// Every animator event since the last call, oldest first.
    pub fn take_events(&mut self) -> Vec<(AnimatorId, AnimatorEvent)> {
        std::mem::take(&mut self.events)
    }

    /// Hands every waiting tile frame change to `apply` (oldest first) and keeps those it
    /// returns false for (their tile was not found); returns how many were applied. The engine's
    /// step applies them to the scene's tiles this way.
    pub fn apply_tile_frame_changes(&mut self, mut apply: impl FnMut(&TileFrameChange) -> bool) -> usize {
        let before = self.tile_changes.len();
        self.tile_changes.retain(|c| !apply(c));
        before - self.tile_changes.len()
    }

    /// The latest tile frame change of each tile animator since the last call (the engine
    /// applies them to the scene's tiles; a game without scenes reads them).
    pub fn take_tile_frame_changes(&mut self) -> Vec<TileFrameChange> {
        std::mem::take(&mut self.tile_changes)
    }
}

/// Advances every running animator by one step (the engine calls it once per
/// fixed step, after the pre-step timers): each sprite's animator (its frame follows; with
/// by-frame collision flags its collision values too) and every tile animator, whose new frame
/// is written into its scene tile (hidden at a cycle end with `hide_tile_on_cycle_end`).
pub fn cycle_step(m: &mut Managers, ctx: &CycleContext) {
    m.sprites.sync_layer_grids(&m.scenes);
    m.sprites.step_animations(ctx.delta_seconds, &m.tilesheets, &m.animations.cycles);
    m.animations.advance(ctx.delta_seconds);
    let scenes = &mut m.scenes;
    m.animations.apply_tile_frame_changes(|c| match scenes.layer_mut(c.tile.layer).and_then(|l| l.tile_mut(c.tile.column, c.tile.row)) {
        Some(tile) => {
            tile.frame = Some(c.frame);
            if c.hidden {
                tile.visible = false;
            }
            true
        }
        None => false,
    });
}

#[cfg(test)]
mod tests;
