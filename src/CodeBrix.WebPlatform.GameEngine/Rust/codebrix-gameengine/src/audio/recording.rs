//! [`RecordingSoundOutput`]: a sound output that plays nothing and records every call - the test
//! double of the sound seam, for the engine's tests AND a game's own (a game tests its music
//! policy against it, as a .NET game hands its music code a recording `IMusicManager`).
//!
//! It keeps a clock the test moves ([`RecordingSoundOutput::set_now`] / `advance`), knows the
//! sounds and streams the test registers with their lengths, and answers `is_playing` and
//! `position` from that arithmetic, so a natural end, a loop and a scheduled start can all be
//! tested. Every clone is the SAME recording (`Rc<RefCell<..>>`), so a test keeps one clone while
//! the engine holds another.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use super::output::{SoundOutput, SoundPlayRequest};
use crate::ids::SoundInstanceId;

/// Whether a recorded instance is a loaded sound or a stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordedKind {
    /// A loaded sound (`SoundOutput::play`).
    Sound,
    /// A stream (`SoundOutput::play_stream`).
    Stream,
}

/// One call made on the output, in order.
#[derive(Clone, Debug, PartialEq)]
pub enum SoundCall {
    /// `play`: the sound, the request, and the instance handed back (`None`: unknown sound).
    Play {
        /// The sound's name.
        sound: String,
        /// The request.
        request: SoundPlayRequest,
        /// What the output answered.
        instance: Option<SoundInstanceId>,
    },
    /// `play_stream`.
    PlayStream {
        /// The stream's name.
        stream: String,
        /// The request.
        request: SoundPlayRequest,
        /// What the output answered.
        instance: Option<SoundInstanceId>,
    },
    /// `stop`.
    Stop {
        /// The instance.
        instance: SoundInstanceId,
        /// The time asked for.
        at: Option<f64>,
        /// The fade-out length.
        fade_seconds: f64,
    },
    /// `set_volume`.
    SetVolume {
        /// The instance.
        instance: SoundInstanceId,
        /// The new volume.
        volume: f32,
        /// The ramp length.
        ramp_seconds: f64,
        /// The time asked for.
        at: Option<f64>,
    },
    /// `set_group_volume`.
    SetGroupVolume {
        /// The group.
        group: String,
        /// The new volume.
        volume: f32,
        /// The ramp length.
        ramp_seconds: f64,
        /// The time asked for.
        at: Option<f64>,
    },
    /// `set_group_muted`.
    SetGroupMuted {
        /// The group.
        group: String,
        /// Muted or not.
        muted: bool,
    },
    /// `set_master_volume`.
    SetMasterVolume {
        /// The new volume.
        volume: f32,
        /// The ramp length.
        ramp_seconds: f64,
    },
    /// `pause_instance` (only when the recording is pausable: [`RecordingSoundOutput::set_pausable`]).
    Pause {
        /// The instance.
        instance: SoundInstanceId,
    },
    /// `resume_instance` (only when the recording is pausable).
    Resume {
        /// The instance.
        instance: SoundInstanceId,
    },
}

/// One instance the recording handed out.
#[derive(Clone, Debug, PartialEq)]
pub struct RecordedInstance {
    /// Its id.
    pub id: SoundInstanceId,
    /// The sound's or stream's name.
    pub name: String,
    /// Sound or stream.
    pub kind: RecordedKind,
    /// The request it was started with.
    pub request: SoundPlayRequest,
    /// The output time it starts at (the request's `at`, or the time it was asked for).
    pub start_time: f64,
    /// The time it stops at, once stopped.
    pub stopped_at: Option<f64>,
    /// Its volume now (the last `set_volume`, else the request's).
    pub volume: f32,
    /// The sound's length in seconds (`None`: endless).
    pub duration: Option<f64>,
}

#[derive(Debug, Default)]
struct State {
    now: f64,
    started: bool,
    accept_unknown: bool,
    sounds: BTreeMap<String, Option<f64>>,
    streams: BTreeMap<String, Option<f64>>,
    instances: Vec<RecordedInstance>,
    calls: Vec<SoundCall>,
    group_volumes: BTreeMap<String, f32>,
    group_muted: BTreeMap<String, bool>,
    master_volume: Option<f32>,
    next_id: u64,
    pausable: bool,
    paused: BTreeMap<u64, f64>,
}

/// A sound output that records every call (see the module documentation). Starts at time 0,
/// started, with no sounds known.
#[derive(Clone, Debug)]
pub struct RecordingSoundOutput(Rc<RefCell<State>>);

impl Default for RecordingSoundOutput {
    fn default() -> Self {
        RecordingSoundOutput::new()
    }
}

impl RecordingSoundOutput {
    /// A recording at time 0, started, knowing no sounds.
    pub fn new() -> RecordingSoundOutput {
        RecordingSoundOutput(Rc::new(RefCell::new(State { started: true, next_id: 1, ..State::default() })))
    }

    /// Registers a loaded sound and its length (`None`: endless).
    pub fn add_sound(&self, name: &str, duration_seconds: Option<f64>) {
        self.0.borrow_mut().sounds.insert(name.to_string(), duration_seconds);
    }

    /// Registers a stream and its length (`None`: endless).
    pub fn add_stream(&self, name: &str, duration_seconds: Option<f64>) {
        self.0.borrow_mut().streams.insert(name.to_string(), duration_seconds);
    }

    /// With `true` the recording offers `pause_instance` / `resume_instance` (an instance paused
    /// where it is, its position standing still, then carrying on); with `false` (the default)
    /// both answer false, as an output without them does.
    pub fn set_pausable(&self, pausable: bool) {
        self.0.borrow_mut().pausable = pausable;
    }

    /// Whether an instance is paused now.
    pub fn is_paused(&self, id: SoundInstanceId) -> bool {
        self.0.borrow().paused.contains_key(&id.0)
    }

    /// With `true`, unknown names play too (as endless sounds) instead of answering `None`.
    pub fn set_accept_unknown(&self, accept: bool) {
        self.0.borrow_mut().accept_unknown = accept;
    }

    /// Sets the output's clock.
    pub fn set_now(&self, seconds: f64) {
        self.0.borrow_mut().now = seconds;
    }

    /// Moves the output's clock on.
    pub fn advance(&self, seconds: f64) {
        self.0.borrow_mut().now += seconds;
    }

    /// Sets whether sound has started.
    pub fn set_started(&self, started: bool) {
        self.0.borrow_mut().started = started;
    }

    /// Every call so far, in order.
    pub fn calls(&self) -> Vec<SoundCall> {
        self.0.borrow().calls.clone()
    }

    /// Every call so far, emptying the list.
    pub fn take_calls(&self) -> Vec<SoundCall> {
        std::mem::take(&mut self.0.borrow_mut().calls)
    }

    /// Every instance handed out.
    pub fn instances(&self) -> Vec<RecordedInstance> {
        self.0.borrow().instances.clone()
    }

    /// One instance.
    pub fn instance(&self, id: SoundInstanceId) -> Option<RecordedInstance> {
        self.0.borrow().instances.iter().find(|i| i.id == id).cloned()
    }

    /// The instances playing now, in the order they were started.
    pub fn playing(&self) -> Vec<RecordedInstance> {
        let state = self.0.borrow();
        state.instances.iter().filter(|i| playing(&state, i)).cloned().collect()
    }

    /// A group's last volume set (`None`: never set).
    pub fn group_volume(&self, group: &str) -> Option<f32> {
        self.0.borrow().group_volumes.get(group).copied()
    }

    /// Whether a group was last muted.
    pub fn is_group_muted(&self, group: &str) -> bool {
        self.0.borrow().group_muted.get(group).copied().unwrap_or(false)
    }

    /// The master's last volume set (`None`: never set).
    pub fn master_volume(&self) -> Option<f32> {
        self.0.borrow().master_volume
    }

    /// Ends an instance now, as if it had played to its end.
    pub fn finish(&self, id: SoundInstanceId) {
        let mut state = self.0.borrow_mut();
        let now = state.now;
        if let Some(i) = state.instances.iter_mut().find(|i| i.id == id) {
            i.stopped_at = Some(now);
        }
    }

    fn start(&mut self, kind: RecordedKind, name: &str, request: &SoundPlayRequest) -> Option<SoundInstanceId> {
        let mut state = self.0.borrow_mut();
        let known = match kind {
            RecordedKind::Sound => state.sounds.get(name).copied(),
            RecordedKind::Stream => state.streams.get(name).copied(),
        };
        let duration = match known {
            Some(d) => Some(d),
            None if state.accept_unknown => Some(None),
            None => None,
        };
        let instance = duration.map(|duration| {
            let id = SoundInstanceId(state.next_id);
            state.next_id += 1;
            let now = state.now;
            let start_time = request.at.map_or(now, |at| at.max(now));
            state.instances.push(RecordedInstance {
                id,
                name: name.to_string(),
                kind,
                request: request.clone(),
                start_time,
                stopped_at: None,
                volume: request.volume,
                duration,
            });
            id
        });
        let call = match kind {
            RecordedKind::Sound => SoundCall::Play { sound: name.to_string(), request: request.clone(), instance },
            RecordedKind::Stream => SoundCall::PlayStream { stream: name.to_string(), request: request.clone(), instance },
        };
        state.calls.push(call);
        instance
    }
}

fn playing(state: &State, i: &RecordedInstance) -> bool {
    if let Some(stop) = i.stopped_at {
        if state.now >= stop {
            return false;
        }
    }
    match i.duration {
        None => true,
        Some(_) if i.request.looping => true,
        Some(d) => state.now < i.start_time + (d - i.request.offset_seconds).max(0.0),
    }
}

impl SoundOutput for RecordingSoundOutput {
    fn now(&self) -> f64 {
        self.0.borrow().now
    }

    fn is_started(&self) -> bool {
        self.0.borrow().started
    }

    fn play(&mut self, sound: &str, request: &SoundPlayRequest) -> Option<SoundInstanceId> {
        self.start(RecordedKind::Sound, sound, request)
    }

    fn play_stream(&mut self, stream: &str, request: &SoundPlayRequest) -> Option<SoundInstanceId> {
        self.start(RecordedKind::Stream, stream, request)
    }

    fn stop(&mut self, instance: SoundInstanceId, at: Option<f64>, fade_seconds: f64) {
        let mut state = self.0.borrow_mut();
        let now = state.now;
        if let Some(i) = state.instances.iter_mut().find(|i| i.id == instance) {
            let stop = at.map_or(now, |at| at.max(now)) + fade_seconds.max(0.0);
            i.stopped_at = Some(i.stopped_at.map_or(stop, |s| s.min(stop)));
        }
        state.calls.push(SoundCall::Stop { instance, at, fade_seconds });
    }

    fn is_playing(&self, instance: SoundInstanceId) -> bool {
        let state = self.0.borrow();
        state.instances.iter().find(|i| i.id == instance).is_some_and(|i| playing(&state, i))
    }

    fn position(&self, instance: SoundInstanceId) -> Option<f64> {
        let state = self.0.borrow();
        let i = state.instances.iter().find(|i| i.id == instance)?;
        if !playing(&state, i) {
            return None;
        }
        let until = state.paused.get(&instance.0).copied().unwrap_or(state.now);
        let elapsed = (until - i.start_time).max(0.0);
        let position = i.request.offset_seconds + elapsed;
        Some(match i.duration {
            Some(d) if d > 0.0 && i.request.looping => position % d,
            _ => position,
        })
    }

    fn set_volume(&mut self, instance: SoundInstanceId, volume: f32, ramp_seconds: f64, at: Option<f64>) {
        let mut state = self.0.borrow_mut();
        if let Some(i) = state.instances.iter_mut().find(|i| i.id == instance) {
            i.volume = volume;
        }
        state.calls.push(SoundCall::SetVolume { instance, volume, ramp_seconds, at });
    }

    fn set_group_volume(&mut self, group: &str, volume: f32, ramp_seconds: f64, at: Option<f64>) {
        let mut state = self.0.borrow_mut();
        state.group_volumes.insert(group.to_string(), volume);
        state.calls.push(SoundCall::SetGroupVolume { group: group.to_string(), volume, ramp_seconds, at });
    }

    fn set_group_muted(&mut self, group: &str, muted: bool) {
        let mut state = self.0.borrow_mut();
        state.group_muted.insert(group.to_string(), muted);
        state.calls.push(SoundCall::SetGroupMuted { group: group.to_string(), muted });
    }

    fn set_master_volume(&mut self, volume: f32, ramp_seconds: f64) {
        let mut state = self.0.borrow_mut();
        state.master_volume = Some(volume);
        state.calls.push(SoundCall::SetMasterVolume { volume, ramp_seconds });
    }

    fn pause_instance(&mut self, instance: SoundInstanceId) -> bool {
        let mut state = self.0.borrow_mut();
        let live = state.instances.iter().find(|i| i.id == instance).is_some_and(|i| playing(&state, i));
        if !state.pausable || !live || state.paused.contains_key(&instance.0) {
            return false;
        }
        let now = state.now;
        state.paused.insert(instance.0, now);
        state.calls.push(SoundCall::Pause { instance });
        true
    }

    fn resume_instance(&mut self, instance: SoundInstanceId) -> bool {
        let mut state = self.0.borrow_mut();
        if !state.pausable {
            return false;
        }
        let Some(since) = state.paused.remove(&instance.0) else { return false };
        let now = state.now;
        if let Some(i) = state.instances.iter_mut().find(|i| i.id == instance) {
            // It stood still while paused: it starts that much later.
            i.start_time += (now - since).max(0.0);
        }
        state.calls.push(SoundCall::Resume { instance });
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pausable_recording_holds_an_instance_where_it_is() {
        let mut rec = RecordingSoundOutput::new();
        rec.add_stream("theme", None);
        let id = rec.play_stream("theme", &SoundPlayRequest::default()).unwrap();
        assert!(!rec.pause_instance(id), "not offered unless pausable");
        rec.set_pausable(true);
        rec.advance(2.0);
        assert!(rec.pause_instance(id));
        assert!(!rec.pause_instance(id), "paused already");
        rec.advance(5.0);
        assert_eq!(rec.position(id), Some(2.0), "it stands still");
        assert!(rec.is_paused(id) && rec.is_playing(id));
        assert!(rec.resume_instance(id));
        assert!(!rec.resume_instance(id), "not paused any more");
        rec.advance(1.0);
        assert_eq!(rec.position(id), Some(3.0));
        assert!(rec.calls().contains(&SoundCall::Pause { instance: id }) && rec.calls().contains(&SoundCall::Resume { instance: id }));
    }

    #[test]
    fn unknown_names_answer_none_unless_accepted() {
        let mut rec = RecordingSoundOutput::new();
        assert_eq!(rec.play("nope", &SoundPlayRequest::default()), None);
        assert_eq!(rec.play_stream("nope", &SoundPlayRequest::default()), None);
        rec.set_accept_unknown(true);
        let id = rec.play("nope", &SoundPlayRequest::default()).unwrap();
        assert!(rec.is_playing(id));
        assert_eq!(rec.calls().len(), 3);
        assert_eq!(rec.take_calls().len(), 3);
        assert!(rec.calls().is_empty());
    }

    #[test]
    fn a_sound_ends_after_its_length() {
        let mut rec = RecordingSoundOutput::new();
        rec.add_sound("hit", Some(0.5));
        let id = rec.play("hit", &SoundPlayRequest::default()).unwrap();
        rec.advance(0.25);
        assert_eq!(rec.position(id), Some(0.25));
        rec.advance(0.25);
        assert!(!rec.is_playing(id));
        assert_eq!(rec.position(id), None);
        assert!(rec.playing().is_empty());
    }

    #[test]
    fn a_loop_wraps_and_a_late_start_waits() {
        let mut rec = RecordingSoundOutput::new();
        rec.add_stream("song", Some(10.0));
        let looped = rec.play_stream("song", &SoundPlayRequest { looping: true, offset_seconds: 8.0, ..Default::default() }).unwrap();
        let later = rec.play_stream("song", &SoundPlayRequest { at: Some(5.0), ..Default::default() }).unwrap();
        rec.set_now(4.0);
        assert!((rec.position(looped).unwrap() - 2.0).abs() < 1e-9);
        assert!(rec.is_playing(later));
        assert_eq!(rec.position(later), Some(0.0));
        assert_eq!(rec.instance(later).unwrap().start_time, 5.0);
        rec.set_now(15.5);
        assert!(!rec.is_playing(later));
        assert!(rec.is_playing(looped));
    }

    #[test]
    fn stops_volumes_groups_and_master_are_recorded() {
        let mut rec = RecordingSoundOutput::new();
        rec.add_sound("a", None);
        let id = rec.play("a", &SoundPlayRequest::default()).unwrap();
        rec.set_volume(id, 0.5, 0.1, None);
        assert_eq!(rec.instance(id).unwrap().volume, 0.5);
        rec.stop(id, Some(1.0), 0.5);
        assert!(rec.is_playing(id));
        rec.set_now(1.5);
        assert!(!rec.is_playing(id));
        rec.set_group_volume("music", 0.3, 0.0, None);
        rec.set_group_muted("music", true);
        rec.set_master_volume(0.7, 0.0);
        assert_eq!(rec.group_volume("music"), Some(0.3));
        assert_eq!(rec.group_volume("none"), None);
        assert!(rec.is_group_muted("music"));
        assert_eq!(rec.master_volume(), Some(0.7));
        rec.set_started(false);
        assert!(!rec.is_started());
        rec.finish(id);
        rec.stop(SoundInstanceId(99), None, 0.0);
        assert!(!rec.is_playing(SoundInstanceId(99)));
    }
}
