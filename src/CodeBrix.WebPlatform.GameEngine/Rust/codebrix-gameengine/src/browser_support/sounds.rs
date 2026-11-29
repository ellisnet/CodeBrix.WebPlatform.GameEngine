//! The arithmetic of the bridge between the engine's sound seam
//! ([`crate::audio::output::SoundOutput`]) and the audio crate's engine: the table of sound
//! instances the engine names by [`SoundInstanceId`], how a volume change is asked for, and the
//! conversion of the audio crate's byte span to the engine's [`StreamByteRange`], and the BACK-OFF
//! of a stream whose downloads keep failing ([`StreamBackoff`]). (Where a loaded sound's copy is,
//! the audio crate says itself: `AudioEngine::sound_position`.)

use std::collections::{BTreeMap, HashMap};

use crate::audio::stream::StreamByteRange;
use crate::ids::SoundInstanceId;

/// The instances the bridge started, by the id it handed the engine: a loaded sound's copy
/// (`S`, the audio crate's sound id) or a stream (`T`, its stream handle). Ids count from 1 and
/// are never reused.
#[derive(Clone, Debug)]
pub struct InstanceTable<S, T> {
    next: u64,
    entries: BTreeMap<u64, Instance<S, T>>,
}

impl<S, T> Default for InstanceTable<S, T> {
    fn default() -> Self {
        InstanceTable { next: 1, entries: BTreeMap::new() }
    }
}

/// One instance.
#[derive(Clone, Debug, PartialEq)]
pub enum Instance<S, T> {
    /// A copy of a loaded sound (the audio crate's id of the copy).
    Sound(S),
    /// A stream (the stream reports its own position).
    Stream(T),
}

impl<S, T> InstanceTable<S, T> {
    /// An empty table.
    pub fn new() -> InstanceTable<S, T> {
        InstanceTable::default()
    }

    /// Records an instance and gives it its id.
    pub fn insert(&mut self, instance: Instance<S, T>) -> SoundInstanceId {
        let id = self.next;
        self.next += 1;
        self.entries.insert(id, instance);
        SoundInstanceId(id)
    }

    /// The instance of an id.
    pub fn get(&self, id: SoundInstanceId) -> Option<&Instance<S, T>> {
        self.entries.get(&id.0)
    }

    /// Forgets an instance (it ended or was stopped); what it was.
    pub fn remove(&mut self, id: SoundInstanceId) -> Option<Instance<S, T>> {
        self.entries.remove(&id.0)
    }

    /// Forgets every instance for which `keep` says false (the bridge drops finished ones).
    pub fn retain(&mut self, mut keep: impl FnMut(&Instance<S, T>) -> bool) {
        self.entries.retain(|_, v| keep(v));
    }

    /// The ids of every recorded instance, oldest first (to stop them all).
    pub fn ids(&self) -> Vec<SoundInstanceId> {
        self.entries.keys().map(|&k| SoundInstanceId(k)).collect()
    }

    /// How many instances are recorded.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether none is.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// How a volume change is asked of the audio crate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VolumeChange {
    /// At once.
    Set(f32),
    /// In a straight line over `duration` seconds.
    Ramp {
        /// The volume at the end.
        to: f32,
        /// How long.
        duration: f64,
    },
}

/// A volume (not negative, NaN as 0) set at once or ramped (a ramp of 0 seconds, or not a
/// number, is at once).
pub fn volume_change(volume: f32, ramp_seconds: f64) -> VolumeChange {
    let to = if volume.is_finite() { volume.max(0.0) } else { 0.0 };
    if ramp_seconds.is_finite() && ramp_seconds > 0.0 {
        VolumeChange::Ramp { to, duration: ramp_seconds }
    } else {
        VolumeChange::Set(to)
    }
}

/// The audio crate's byte span (`length` bytes from `start`) as the engine's (and the generated
/// client's) inclusive range; `None` for an empty span.
pub fn span_to_range(start: u64, length: u64) -> Option<StreamByteRange> {
    (length > 0).then(|| StreamByteRange::FromTo { start, end: start.saturating_add(length - 1) })
}

/// The first wait after a stream failed, in seconds; each further failure in a row doubles it.
pub const STREAM_BACKOFF_FIRST_SECONDS: f64 = 1.0;

/// The longest wait between two attempts at a stream that keeps failing, in seconds.
pub const STREAM_BACKOFF_MAX_SECONDS: f64 = 30.0;

/// THE BACK-OFF OF FAILING STREAMS, by stream name. A stream fails when its server keeps refusing
/// (a 500, a missing file, the network gone): the audio crate then ends it, and a looping
/// playlist moves to the next track at once, or the game plays it again - so without a limit a
/// page asks the server for a failing file every frame. After a failure a stream is not opened
/// again for a while (1 s, then 2, 4, ... at most 30 s while it keeps failing); one that plays
/// starts the count again. At most [`StreamBackoff::MAX_NAMES`] names are remembered.
#[derive(Clone, Debug, Default)]
pub struct StreamBackoff {
    entries: HashMap<String, (u32, f64)>,
}

impl StreamBackoff {
    /// The most stream names remembered (the one that can be opened soonest is forgotten first).
    pub const MAX_NAMES: usize = 64;

    /// Nothing failed yet.
    pub fn new() -> StreamBackoff {
        StreamBackoff::default()
    }

    /// `None` when the stream may be opened at `now` (seconds, any steady clock), else how many
    /// seconds are left to wait.
    pub fn wait_left(&self, name: &str, now: f64) -> Option<f64> {
        let (_, until) = self.entries.get(name)?;
        (now < *until).then(|| until - now)
    }

    /// The stream failed at `now`: the next attempt waits.
    pub fn failed(&mut self, name: &str, now: f64) -> f64 {
        if !self.entries.contains_key(name) && self.entries.len() >= Self::MAX_NAMES {
            if let Some(oldest) = self.entries.iter().min_by(|a, b| a.1 .1.total_cmp(&b.1 .1)).map(|(k, _)| k.clone()) {
                self.entries.remove(&oldest);
            }
        }
        let entry = self.entries.entry(name.to_string()).or_insert((0, now));
        entry.0 = entry.0.saturating_add(1);
        let wait = (STREAM_BACKOFF_FIRST_SECONDS * 2f64.powi(entry.0.min(16) as i32 - 1)).min(STREAM_BACKOFF_MAX_SECONDS);
        entry.1 = now + wait;
        wait
    }

    /// The stream played (its first sound was heard): failures before it are forgotten.
    pub fn played(&mut self, name: &str) {
        self.entries.remove(name);
    }

    /// How many failures in a row the stream has had.
    pub fn failures(&self, name: &str) -> u32 {
        self.entries.get(name).map_or(0, |e| e.0)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_stream_that_keeps_failing_is_asked_for_less_and_less_often() {
        let mut b = StreamBackoff::new();
        assert_eq!(b.wait_left("music", 0.0), None);
        assert_eq!(b.failed("music", 0.0), 1.0);
        assert_eq!(b.wait_left("music", 0.5), Some(0.5));
        assert_eq!(b.wait_left("music", 1.0), None);
        assert_eq!(b.failed("music", 1.0), 2.0);
        assert_eq!(b.failed("music", 3.0), 4.0);
        for i in 0..10 {
            b.failed("music", 10.0 + i as f64);
        }
        assert_eq!(b.failed("music", 100.0), STREAM_BACKOFF_MAX_SECONDS);
        assert_eq!(b.wait_left("other", 100.0), None, "each stream on its own");
        // 60 frames of a playlist that keeps trying: one attempt goes through.
        let mut b = StreamBackoff::new();
        let mut attempts = 0;
        for frame in 0..60 {
            let now = frame as f64 / 60.0;
            if b.wait_left("music", now).is_none() {
                attempts += 1;
                b.failed("music", now);
            }
        }
        assert_eq!(attempts, 1, "not one request per frame");
        b.played("music");
        assert_eq!((b.failures("music"), b.wait_left("music", 0.5)), (0, None));
        for i in 0..100 {
            b.failed(&format!("s{i}"), i as f64);
        }
        assert!(b.entries.len() <= StreamBackoff::MAX_NAMES);
    }

    use super::*;

    #[test]
    fn instances_get_fresh_ids_and_are_forgotten() {
        let mut t: InstanceTable<u32, &str> = InstanceTable::new();
        let a = t.insert(Instance::Sound(5));
        let b = t.insert(Instance::Stream("music"));
        assert_eq!((a, b), (SoundInstanceId(1), SoundInstanceId(2)));
        assert_eq!(t.get(b), Some(&Instance::Stream("music")));
        assert!(t.remove(a).is_some() && t.get(a).is_none());
        let c = t.insert(Instance::Stream("again"));
        assert_eq!(c, SoundInstanceId(3), "ids are never reused");
        t.retain(|i| !matches!(i, Instance::Stream("music")));
        assert_eq!(t.len(), 1);
        assert!(!t.is_empty());
    }

    #[test]
    fn every_instance_is_listed_for_stopping_oldest_first() {
        let mut t: InstanceTable<u32, &str> = InstanceTable::new();
        assert!(t.ids().is_empty());
        let a = t.insert(Instance::Stream("music"));
        let b = t.insert(Instance::Sound(7));
        let c = t.insert(Instance::Stream("stinger"));
        t.remove(b);
        assert_eq!(t.ids(), vec![a, c]);
        for id in t.ids() {
            t.remove(id);
        }
        assert!(t.is_empty() && t.ids().is_empty());
    }

    #[test]
    fn volume_changes_are_set_or_ramped() {
        assert_eq!(volume_change(0.5, 0.0), VolumeChange::Set(0.5));
        assert_eq!(volume_change(0.5, f64::NAN), VolumeChange::Set(0.5));
        assert_eq!(volume_change(-1.0, 0.25), VolumeChange::Ramp { to: 0.0, duration: 0.25 });
        assert_eq!(volume_change(f32::NAN, 0.0), VolumeChange::Set(0.0));
    }

    #[test]
    fn a_byte_span_is_an_inclusive_range() {
        assert_eq!(span_to_range(100, 50), Some(StreamByteRange::FromTo { start: 100, end: 149 }));
        assert_eq!(span_to_range(0, 1), Some(StreamByteRange::FromTo { start: 0, end: 0 }));
        assert_eq!(span_to_range(10, 0), None);
        assert_eq!(span_to_range(u64::MAX, 5), Some(StreamByteRange::FromTo { start: u64::MAX, end: u64::MAX }));
        assert_eq!(StreamByteRange::FromTo { start: 100, end: 149 }.resolve(1000), Some((100, 150)));
    }
}
