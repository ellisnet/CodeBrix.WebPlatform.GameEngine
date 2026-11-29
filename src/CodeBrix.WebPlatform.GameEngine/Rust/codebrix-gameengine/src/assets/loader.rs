//! [`AssetLoader`]: the asynchronous loader with progress for a loading screen - a STATE MACHINE.
//! The engine never fetches; the game asks the loader what to fetch next, fetches it with its
//! generated client (or takes it from a provider), and hands the bytes back.
//!
//! ```
//! use codebrix_gameengine::assets::{AssetKind, AssetLoader};
//!
//! let mut loader = AssetLoader::new();
//! loader.enqueue_sized("ship.png", AssetKind::Image, Some(1000)).unwrap();
//! loader.enqueue("laser.ogg", AssetKind::Audio).unwrap();
//! for request in loader.next_requests() {
//!     // ... start a download of request.key with the generated client ...
//! #   let _ = request;
//! }
//! loader.report_progress("ship.png", 500, Some(1000)).unwrap();  // while it downloads
//! loader.provide("ship.png", vec![0; 1000]).unwrap();
//! loader.fail("laser.ogg", "the server said 404").unwrap();
//! assert!(loader.is_complete());
//! assert_eq!(loader.progress().failed, 1);
//! ```
//!
//! Each entry moves `Queued` -> `Requested` (handed out by [`AssetLoader::next_requests`], at
//! most [`AssetLoader::max_in_flight`] at once) -> `Loaded` or `Failed`; a failed entry can be
//! retried. Progress counts finished entries (loaded or failed), weighted by their expected
//! sizes when every entry has one, with the bytes of downloads in flight counted as they arrive.

use std::collections::BTreeMap;

use super::provider::AssetKind;
use super::AssetManager;
use crate::error::EngineError;

/// The state of one entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AssetLoadState {
    /// Waiting to be handed out.
    Queued,
    /// Handed out; its bytes are awaited.
    Requested,
    /// Its bytes are in.
    Loaded,
    /// It failed, with the reason.
    Failed(String),
}

/// One entry of the loader (readable and restorable: [`AssetLoader::entries`],
/// [`AssetLoader::from_entries`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetLoadEntry {
    /// The key (the game's name for the asset: a file name, a provider key).
    pub key: String,
    /// Its kind.
    pub kind: AssetKind,
    /// Its expected size in bytes, when known (for byte-weighted progress).
    pub expected_bytes: Option<u64>,
    /// The bytes received so far.
    pub received_bytes: u64,
    /// The state.
    pub state: AssetLoadState,
}

/// One asset to fetch now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetRequest {
    /// The key.
    pub key: String,
    /// Its kind.
    pub kind: AssetKind,
}

/// Where the loading stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LoadProgress {
    /// Entries loaded.
    pub done: usize,
    /// Entries failed.
    pub failed: usize,
    /// Every entry.
    pub total: usize,
    /// 0..1: finished entries (loaded or failed), byte-weighted when every entry has an expected
    /// size; 1 for an empty loader.
    pub fraction: f64,
    /// Bytes received over every entry.
    pub bytes_received: u64,
    /// The expected bytes of every entry, when every entry has an expected size.
    pub bytes_expected: Option<u64>,
}

/// What the loader reports (drained with [`AssetLoader::take_events`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AssetLoadEvent {
    /// An entry was handed out.
    Requested {
        /// The key.
        key: String,
    },
    /// An entry's bytes are in.
    Loaded {
        /// The key.
        key: String,
        /// How many bytes.
        bytes: usize,
    },
    /// An entry failed.
    Failed {
        /// The key.
        key: String,
        /// Why.
        message: String,
    },
    /// Every entry is finished (raised once each time the loader becomes complete).
    Completed {
        /// How many failed.
        failed: usize,
    },
}

/// The default number of requests in flight at once.
pub const DEFAULT_MAX_IN_FLIGHT: usize = 6;

/// The loader (see the module documentation).
#[derive(Clone, Debug)]
pub struct AssetLoader {
    entries: Vec<AssetLoadEntry>,
    data: BTreeMap<String, Vec<u8>>,
    max_in_flight: usize,
    events: Vec<AssetLoadEvent>,
    was_complete: bool,
}

impl Default for AssetLoader {
    fn default() -> Self {
        AssetLoader::new()
    }
}

impl AssetLoader {
    /// An empty loader handing out at most [`DEFAULT_MAX_IN_FLIGHT`] requests at once.
    pub fn new() -> AssetLoader {
        AssetLoader { entries: Vec::new(), data: BTreeMap::new(), max_in_flight: DEFAULT_MAX_IN_FLIGHT, events: Vec::new(), was_complete: true }
    }

    /// A loader restored from entries read from another ([`AssetLoader::entries`]). The BYTES
    /// are not part of the entries: loaded entries hold none until provided again, so restore a
    /// loaded entry as `Queued` when its bytes are wanted.
    pub fn from_entries(entries: Vec<AssetLoadEntry>) -> Result<AssetLoader, EngineError> {
        let mut loader = AssetLoader::new();
        for e in entries {
            if loader.entry(&e.key).is_some() {
                return Err(EngineError::invalid(format!("the asset \"{}\" is listed twice", e.key)));
            }
            loader.entries.push(e);
        }
        loader.was_complete = loader.is_complete();
        Ok(loader)
    }

    /// How many requests may be in flight at once.
    pub fn max_in_flight(&self) -> usize {
        self.max_in_flight
    }

    /// Sets how many requests may be in flight at once (at least 1).
    pub fn set_max_in_flight(&mut self, n: usize) {
        self.max_in_flight = n.max(1);
    }

    /// Queues an asset; `false` when the key is queued already (nothing changes). An empty key is
    /// refused.
    pub fn enqueue(&mut self, key: &str, kind: AssetKind) -> Result<bool, EngineError> {
        self.enqueue_sized(key, kind, None)
    }

    /// Queues an asset with its expected size in bytes.
    pub fn enqueue_sized(&mut self, key: &str, kind: AssetKind, expected_bytes: Option<u64>) -> Result<bool, EngineError> {
        if key.is_empty() {
            return Err(EngineError::invalid("an asset key must not be empty"));
        }
        if self.entry(key).is_some() {
            return Ok(false);
        }
        self.entries.push(AssetLoadEntry { key: key.to_string(), kind, expected_bytes, received_bytes: 0, state: AssetLoadState::Queued });
        self.was_complete = false;
        Ok(true)
    }

    /// Hands out the next queued entries (as many as fit in flight), marking them requested.
    pub fn next_requests(&mut self) -> Vec<AssetRequest> {
        let in_flight = self.entries.iter().filter(|e| e.state == AssetLoadState::Requested).count();
        let room = self.max_in_flight.saturating_sub(in_flight);
        let mut out = Vec::new();
        for e in self.entries.iter_mut().filter(|e| e.state == AssetLoadState::Queued).take(room) {
            e.state = AssetLoadState::Requested;
            out.push(AssetRequest { key: e.key.clone(), kind: e.kind });
            crate::engine::push_bounded(&mut self.events, AssetLoadEvent::Requested { key: e.key.clone() });
        }
        out
    }

    fn entry_mut(&mut self, key: &str) -> Result<&mut AssetLoadEntry, EngineError> {
        self.entries.iter_mut().find(|e| e.key == key).ok_or_else(|| EngineError::not_found(format!("the asset \"{key}\" is not in the loader")))
    }

    /// Reports a download's progress: `received` bytes so far, and the total when the answer
    /// said (it becomes the expected size). Only for an entry not finished yet.
    pub fn report_progress(&mut self, key: &str, received: u64, total: Option<u64>) -> Result<(), EngineError> {
        let e = self.entry_mut(key)?;
        if matches!(e.state, AssetLoadState::Loaded | AssetLoadState::Failed(_)) {
            return Err(EngineError::InvalidState(format!("the asset \"{key}\" is finished already")));
        }
        e.received_bytes = received;
        if total.is_some() {
            e.expected_bytes = total;
        }
        Ok(())
    }

    /// Hands in an entry's bytes (queued or requested: a game may provide without asking).
    pub fn provide(&mut self, key: &str, bytes: Vec<u8>) -> Result<(), EngineError> {
        let e = self.entry_mut(key)?;
        match e.state {
            AssetLoadState::Loaded => return Err(EngineError::InvalidState(format!("the asset \"{key}\" is loaded already"))),
            AssetLoadState::Failed(_) => {
                return Err(EngineError::InvalidState(format!("the asset \"{key}\" failed; retry it before providing its bytes")))
            }
            _ => {}
        }
        e.state = AssetLoadState::Loaded;
        e.received_bytes = bytes.len() as u64;
        let n = bytes.len();
        crate::engine::push_bounded(&mut self.events, AssetLoadEvent::Loaded { key: key.to_string(), bytes: n });
        self.data.insert(key.to_string(), bytes);
        self.check_complete();
        Ok(())
    }

    /// Marks an entry failed (queued or requested).
    pub fn fail(&mut self, key: &str, message: &str) -> Result<(), EngineError> {
        let e = self.entry_mut(key)?;
        if e.state == AssetLoadState::Loaded {
            return Err(EngineError::InvalidState(format!("the asset \"{key}\" is loaded already")));
        }
        e.state = AssetLoadState::Failed(message.to_string());
        crate::engine::push_bounded(&mut self.events, AssetLoadEvent::Failed { key: key.to_string(), message: message.to_string() });
        self.check_complete();
        Ok(())
    }

    /// Queues a failed entry again.
    pub fn retry(&mut self, key: &str) -> Result<(), EngineError> {
        let e = self.entry_mut(key)?;
        if !matches!(e.state, AssetLoadState::Failed(_)) {
            return Err(EngineError::InvalidState(format!("the asset \"{key}\" has not failed")));
        }
        e.state = AssetLoadState::Queued;
        e.received_bytes = 0;
        self.was_complete = false;
        Ok(())
    }

    /// Answers every unfinished entry whose key a registered provider owns, from that provider
    /// (a provider's error fails the entry); how many were answered.
    pub fn fill_from(&mut self, providers: &AssetManager) -> usize {
        let keys: Vec<String> = self
            .entries
            .iter()
            .filter(|e| matches!(e.state, AssetLoadState::Queued | AssetLoadState::Requested))
            .filter(|e| providers.try_find(&e.key).is_some())
            .map(|e| e.key.clone())
            .collect();
        for key in &keys {
            match providers.open_raw(key) {
                Ok(bytes) => self.provide(key, bytes).expect("an unfinished entry"),
                Err(err) => self.fail(key, &err.to_string()).expect("an unfinished entry"),
            }
        }
        keys.len()
    }

    fn check_complete(&mut self) {
        let complete = self.is_complete();
        if complete && !self.was_complete {
            let failed = self.progress().failed;
            crate::engine::push_bounded(&mut self.events, AssetLoadEvent::Completed { failed });
        }
        self.was_complete = complete;
    }

    /// Where the loading stands.
    pub fn progress(&self) -> LoadProgress {
        let total = self.entries.len();
        let done = self.entries.iter().filter(|e| e.state == AssetLoadState::Loaded).count();
        let failed = self.entries.iter().filter(|e| matches!(e.state, AssetLoadState::Failed(_))).count();
        // Saturating sums: sizes reported by a server (Content-Length) are not trusted.
        let bytes_received = self.entries.iter().fold(0u64, |a, e| a.saturating_add(e.received_bytes));
        let bytes_expected: Option<u64> = self.entries.iter().try_fold(0u64, |a, e| e.expected_bytes.map(|x| a.saturating_add(x)));
        let fraction = if total == 0 {
            1.0
        } else {
            match bytes_expected.filter(|b| *b > 0) {
                Some(expected) => {
                    let counted: u64 = self
                        .entries
                        .iter()
                        .map(|e| {
                            let x = e.expected_bytes.unwrap_or(0);
                            match e.state {
                                AssetLoadState::Loaded | AssetLoadState::Failed(_) => x,
                                _ => e.received_bytes.min(x),
                            }
                        })
                        .fold(0u64, u64::saturating_add);
                    counted as f64 / expected as f64
                }
                None => {
                    let partial: f64 = self
                        .entries
                        .iter()
                        .filter(|e| matches!(e.state, AssetLoadState::Requested))
                        .filter_map(|e| e.expected_bytes.filter(|x| *x > 0).map(|x| (e.received_bytes.min(x)) as f64 / x as f64))
                        .sum();
                    ((done + failed) as f64 + partial) / total as f64
                }
            }
        };
        LoadProgress { done, failed, total, fraction: fraction.clamp(0.0, 1.0), bytes_received, bytes_expected }
    }

    /// Whether every entry is finished (loaded or failed); true for an empty loader.
    pub fn is_complete(&self) -> bool {
        self.entries.iter().all(|e| matches!(e.state, AssetLoadState::Loaded | AssetLoadState::Failed(_)))
    }

    /// Whether any entry failed.
    pub fn has_failures(&self) -> bool {
        self.entries.iter().any(|e| matches!(e.state, AssetLoadState::Failed(_)))
    }

    /// A loaded entry's bytes.
    pub fn bytes(&self, key: &str) -> Option<&[u8]> {
        self.data.get(key).map(Vec::as_slice)
    }

    /// Takes a loaded entry's bytes out of the loader (the entry stays loaded).
    pub fn take_bytes(&mut self, key: &str) -> Option<Vec<u8>> {
        self.data.remove(key)
    }

    /// Every entry, in the order queued.
    pub fn entries(&self) -> &[AssetLoadEntry] {
        &self.entries
    }

    /// One entry.
    pub fn entry(&self, key: &str) -> Option<&AssetLoadEntry> {
        self.entries.iter().find(|e| e.key == key)
    }

    /// One entry's state.
    pub fn state(&self, key: &str) -> Option<&AssetLoadState> {
        self.entry(key).map(|e| &e.state)
    }

    /// What happened since the last call.
    pub fn take_events(&mut self) -> Vec<AssetLoadEvent> {
        std::mem::take(&mut self.events)
    }

    /// Forgets every entry and its bytes.
    pub fn clear(&mut self) {
        self.entries.clear();
        self.data.clear();
        self.was_complete = true;
    }
}

#[cfg(test)]
mod tests {
    use super::super::MemoryAssetProvider;
    use super::*;

    #[test]
    fn requests_are_handed_out_in_order_within_the_limit() {
        let mut l = AssetLoader::new();
        l.set_max_in_flight(2);
        for k in ["a", "b", "c"] {
            assert!(l.enqueue(k, AssetKind::Image).unwrap());
        }
        assert!(!l.enqueue("a", AssetKind::Image).unwrap());
        assert!(l.enqueue("", AssetKind::Image).is_err());
        let r = l.next_requests();
        assert_eq!(r.iter().map(|r| r.key.as_str()).collect::<Vec<_>>(), vec!["a", "b"]);
        assert!(l.next_requests().is_empty());
        l.provide("a", vec![1]).unwrap();
        assert_eq!(l.next_requests()[0].key, "c");
        assert_eq!(l.state("c"), Some(&AssetLoadState::Requested));
        l.set_max_in_flight(0);
        assert_eq!(l.max_in_flight(), 1);
    }

    #[test]
    fn progress_counts_entries_without_sizes() {
        let mut l = AssetLoader::new();
        assert_eq!(l.progress().fraction, 1.0);
        assert!(l.is_complete());
        l.enqueue("a", AssetKind::Image).unwrap();
        l.enqueue("b", AssetKind::Image).unwrap();
        l.enqueue("c", AssetKind::Audio).unwrap();
        l.enqueue("d", AssetKind::Audio).unwrap();
        l.next_requests();
        l.provide("a", vec![0; 3]).unwrap();
        l.fail("b", "404").unwrap();
        l.report_progress("c", 50, Some(100)).unwrap();
        let p = l.progress();
        assert_eq!((p.done, p.failed, p.total), (1, 1, 4));
        assert!((p.fraction - 2.5 / 4.0).abs() < 1e-9, "{}", p.fraction);
        assert_eq!(p.bytes_received, 53);
        assert_eq!(p.bytes_expected, None);
        assert!(!l.is_complete());
        assert!(l.has_failures());
    }

    #[test]
    fn progress_is_byte_weighted_when_every_size_is_known() {
        let mut l = AssetLoader::new();
        l.enqueue_sized("big", AssetKind::Audio, Some(900)).unwrap();
        l.enqueue_sized("small", AssetKind::Image, Some(100)).unwrap();
        l.next_requests();
        l.provide("small", vec![0; 100]).unwrap();
        assert!((l.progress().fraction - 0.1).abs() < 1e-9);
        l.report_progress("big", 450, None).unwrap();
        assert!((l.progress().fraction - 0.55).abs() < 1e-9);
        l.report_progress("big", 5000, None).unwrap();
        assert!(l.progress().fraction <= 1.0);
        assert_eq!(l.progress().bytes_expected, Some(1000));
    }

    #[test]
    fn completion_is_reported_once_and_again_after_a_retry() {
        let mut l = AssetLoader::new();
        l.enqueue("a", AssetKind::Image).unwrap();
        l.next_requests();
        l.fail("a", "timeout").unwrap();
        let ev = l.take_events();
        assert!(ev.contains(&AssetLoadEvent::Failed { key: "a".into(), message: "timeout".into() }));
        assert!(ev.contains(&AssetLoadEvent::Completed { failed: 1 }));
        l.retry("a").unwrap();
        assert!(l.retry("a").is_err());
        assert!(!l.is_complete());
        l.next_requests();
        l.provide("a", vec![7]).unwrap();
        let ev = l.take_events();
        assert!(ev.contains(&AssetLoadEvent::Loaded { key: "a".into(), bytes: 1 }));
        assert!(ev.contains(&AssetLoadEvent::Completed { failed: 0 }));
        assert_eq!(l.bytes("a"), Some(&[7u8][..]));
        assert_eq!(l.take_bytes("a"), Some(vec![7]));
        assert_eq!(l.bytes("a"), None);
        assert_eq!(l.state("a"), Some(&AssetLoadState::Loaded));
    }

    #[test]
    fn wrong_moves_are_refused() {
        let mut l = AssetLoader::new();
        l.enqueue("a", AssetKind::Image).unwrap();
        assert!(l.provide("zzz", vec![]).is_err());
        l.provide("a", vec![]).unwrap();
        assert!(l.provide("a", vec![]).is_err());
        assert!(l.fail("a", "x").is_err());
        assert!(l.report_progress("a", 1, None).is_err());
        l.enqueue("b", AssetKind::Image).unwrap();
        l.fail("b", "x").unwrap();
        assert!(l.provide("b", vec![]).is_err());
        assert!(l.report_progress("b", 1, None).is_err());
        l.clear();
        assert!(l.entries().is_empty());
        assert!(l.is_complete());
    }

    #[test]
    fn a_provider_answers_what_it_owns() {
        let mut p = MemoryAssetProvider::new("pack").unwrap();
        p.add("ship.png", None, vec![1, 2]);
        let mut m = AssetManager::default();
        m.register(Box::new(p)).unwrap();
        let mut l = AssetLoader::new();
        l.enqueue("pack:ship.png", AssetKind::Image).unwrap();
        l.enqueue("pack:missing.png", AssetKind::Image).unwrap();
        l.enqueue("elsewhere.png", AssetKind::Image).unwrap();
        assert_eq!(l.fill_from(&m), 2);
        assert_eq!(l.bytes("pack:ship.png"), Some(&[1u8, 2][..]));
        assert!(matches!(l.state("pack:missing.png"), Some(AssetLoadState::Failed(_))));
        assert_eq!(l.state("elsewhere.png"), Some(&AssetLoadState::Queued));
    }

    #[test]
    fn the_state_round_trips_through_the_public_api() {
        let mut l = AssetLoader::new();
        l.enqueue_sized("a", AssetKind::Image, Some(10)).unwrap();
        l.enqueue("b", AssetKind::Audio).unwrap();
        l.enqueue("c", AssetKind::Font).unwrap();
        l.next_requests();
        l.report_progress("a", 4, None).unwrap();
        l.fail("b", "x").unwrap();
        l.set_max_in_flight(3);
        let mut r = AssetLoader::from_entries(l.entries().to_vec()).unwrap();
        r.set_max_in_flight(l.max_in_flight());
        assert_eq!(r.entries(), l.entries());
        assert_eq!(r.progress(), l.progress());
        assert_eq!(r.max_in_flight(), 3);
        let mut twice = l.entries().to_vec();
        twice.push(twice[0].clone());
        assert!(AssetLoader::from_entries(twice).is_err());
    }

    #[test]
    fn hostile_sizes_and_endless_retries_neither_panic_nor_grow() {
        let mut l = AssetLoader::new();
        l.enqueue_sized("a", AssetKind::Image, Some(u64::MAX)).unwrap();
        l.enqueue_sized("b", AssetKind::Image, Some(u64::MAX)).unwrap();
        l.report_progress("a", u64::MAX, Some(u64::MAX)).unwrap();
        l.report_progress("b", u64::MAX, None).unwrap();
        let p = l.progress();
        assert_eq!(p.bytes_expected, Some(u64::MAX));
        assert_eq!(p.bytes_received, u64::MAX);
        assert!((0.0..=1.0).contains(&p.fraction));
        for _ in 0..(crate::engine::MAX_PENDING_EVENTS * 2) {
            l.next_requests();
            l.fail("a", "no").unwrap();
            l.retry("a").unwrap();
        }
        assert!(l.take_events().len() <= crate::engine::MAX_PENDING_EVENTS);
    }
}
