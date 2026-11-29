//! [`MusicPlaylist`]: tracks in order or seeded-shuffled, with a repeat mode (.NET
//! `MusicPlaylist` and `MusicRepeatMode`).
//!
//! The playlist is plain data with a cursor. The director plays it (`MusicManager::play_playlist`)
//! and moves the cursor on each track's natural end ([`MusicPlaylist::move_next`], which honours
//! the repeat mode) or on a skip ([`MusicPlaylist::skip_next`], which leaves a `One` repeat).
//! A shuffled playlist replays identically from the same seed, and when it reshuffles at the wrap
//! it never begins the new round with the track that just finished.

use super::track::MusicTrack;
use crate::error::EngineError;

/// What happens at the end of a playlist, or of a track (.NET `MusicRepeatMode`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MusicRepeatMode {
    /// Play each track once, then stop (default).
    #[default]
    None,
    /// Repeat the current track.
    One,
    /// Start again from the first track (reshuffled when shuffling) after the last.
    All,
}

/// A playlist (see the module documentation).
#[derive(Clone, Debug, PartialEq)]
pub struct MusicPlaylist {
    tracks: Vec<MusicTrack>,
    /// The repeat mode.
    pub repeat_mode: MusicRepeatMode,
    shuffle: bool,
    rng: u64,
    order: Vec<usize>,
    cursor: Option<usize>,
}

impl Default for MusicPlaylist {
    fn default() -> Self {
        MusicPlaylist::new()
    }
}

fn splitmix(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

impl MusicPlaylist {
    /// An empty playlist, in order, no repeat.
    pub fn new() -> MusicPlaylist {
        MusicPlaylist { tracks: Vec::new(), repeat_mode: MusicRepeatMode::None, shuffle: false, rng: 0, order: Vec::new(), cursor: None }
    }

    /// A playlist of these tracks, in order.
    pub fn with_tracks(tracks: impl IntoIterator<Item = MusicTrack>) -> MusicPlaylist {
        let mut p = MusicPlaylist::new();
        for t in tracks {
            p.add(t);
        }
        p
    }

    /// The same playlist with a repeat mode.
    pub fn with_repeat(mut self, mode: MusicRepeatMode) -> MusicPlaylist {
        self.repeat_mode = mode;
        self
    }

    /// The tracks, in the order they were added.
    pub fn tracks(&self) -> &[MusicTrack] {
        &self.tracks
    }

    /// How many tracks.
    pub fn len(&self) -> usize {
        self.tracks.len()
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.tracks.is_empty()
    }

    /// Adds a track at the end of the play order.
    pub fn add(&mut self, track: MusicTrack) {
        self.tracks.push(track);
        self.order.push(self.tracks.len() - 1);
    }

    /// Removes a track by its index in [`MusicPlaylist::tracks`]. The cursor stays on the same
    /// track when another is removed; when the current one is removed it moves to the track
    /// that followed it (`None` past the end).
    pub fn remove(&mut self, index: usize) -> Option<MusicTrack> {
        if index >= self.tracks.len() {
            return None;
        }
        let track = self.tracks.remove(index);
        let at = self.order.iter().position(|&i| i == index).expect("every track is in the order");
        self.order.remove(at);
        for i in &mut self.order {
            if *i > index {
                *i -= 1;
            }
        }
        self.cursor = match self.cursor {
            Some(c) if c > at => Some(c - 1),
            Some(c) if c == at => (c < self.order.len()).then_some(c),
            other => other,
        };
        Some(track)
    }

    /// Removes every track.
    pub fn clear(&mut self) {
        self.tracks.clear();
        self.order.clear();
        self.cursor = None;
    }

    /// Whether the play order is shuffled.
    pub fn is_shuffled(&self) -> bool {
        self.shuffle
    }

    /// Shuffles the play order with a seed (the same seed gives the same order), or puts it back
    /// in the order the tracks were added. The cursor goes back to before the first track.
    pub fn set_shuffle(&mut self, shuffle: bool, seed: u64) {
        self.shuffle = shuffle;
        self.rng = seed;
        self.order = (0..self.tracks.len()).collect();
        if shuffle {
            self.shuffle_order(None);
        }
        self.cursor = None;
    }

    fn shuffle_order(&mut self, avoid_first: Option<usize>) {
        for i in (1..self.order.len()).rev() {
            let j = (splitmix(&mut self.rng) % (i as u64 + 1)) as usize;
            self.order.swap(i, j);
        }
        if let Some(avoid) = avoid_first {
            if self.order.len() > 1 && self.order[0] == avoid {
                self.order.swap(0, 1);
            }
        }
    }

    /// Puts the cursor back to before the first track (.NET `Reset`).
    pub fn reset(&mut self) {
        self.cursor = None;
    }

    /// The current track.
    pub fn current(&self) -> Option<&MusicTrack> {
        self.current_index().map(|i| &self.tracks[i])
    }

    /// The current track's index in [`MusicPlaylist::tracks`].
    pub fn current_index(&self) -> Option<usize> {
        self.cursor.and_then(|c| self.order.get(c).copied())
    }

    /// Moves to the next track as a track's NATURAL END does: `One` stays on the current track,
    /// `All` wraps (reshuffling when shuffled), `None` ends (`None` returned, cursor past the
    /// end) after the last. From before the start it moves to the first track.
    pub fn move_next(&mut self) -> Option<&MusicTrack> {
        if self.repeat_mode == MusicRepeatMode::One && self.current_index().is_some() {
            return self.current();
        }
        self.skip_next()
    }

    /// Moves to the next track as a SKIP does: like [`MusicPlaylist::move_next`] but a `One`
    /// repeat moves on too (wrapping, as `All`).
    pub fn skip_next(&mut self) -> Option<&MusicTrack> {
        if self.order.is_empty() {
            self.cursor = None;
            return None;
        }
        let next = self.cursor.map_or(0, |c| c + 1);
        if next < self.order.len() {
            self.cursor = Some(next);
        } else if self.repeat_mode == MusicRepeatMode::None {
            self.cursor = Some(self.order.len());
            return None;
        } else {
            let last = self.current_index();
            if self.shuffle {
                self.shuffle_order(last);
            }
            self.cursor = Some(0);
        }
        self.current()
    }

    /// Moves to the previous track (from the first: the last when repeating `All` or `One`,
    /// else stays on the first).
    pub fn move_previous(&mut self) -> Option<&MusicTrack> {
        if self.order.is_empty() {
            return None;
        }
        let c = match self.cursor {
            None => 0,
            Some(0) if self.repeat_mode != MusicRepeatMode::None => self.order.len() - 1,
            Some(0) => 0,
            Some(c) => (c - 1).min(self.order.len() - 1),
        };
        self.cursor = Some(c);
        self.current()
    }

    /// Whether the playlist has played to its end (repeat `None`, past the last track).
    pub fn is_finished(&self) -> bool {
        self.cursor.is_some_and(|c| c >= self.order.len())
    }

    /// The play order (indexes into [`MusicPlaylist::tracks`]).
    pub fn order(&self) -> &[usize] {
        &self.order
    }

    /// The cursor: the position in the play order (`None`: before the first track; the order's
    /// length: past the end).
    pub fn cursor(&self) -> Option<usize> {
        self.cursor
    }

    /// The shuffle generator's state (with the order and the cursor, everything a developer's
    /// own save needs to continue the same sequence).
    pub fn rng_state(&self) -> u64 {
        self.rng
    }

    /// Restores the play order, the cursor and the shuffle state read from another playlist
    /// over the same tracks. The order must hold every track index once; the cursor must be at
    /// most the order's length.
    pub fn restore_order(&mut self, order: Vec<usize>, cursor: Option<usize>, shuffle: bool, rng_state: u64) -> Result<(), EngineError> {
        let mut seen = vec![false; self.tracks.len()];
        if order.len() != self.tracks.len() || order.iter().any(|&i| i >= seen.len() || std::mem::replace(&mut seen[i], true)) {
            return Err(EngineError::invalid(format!("a play order must hold each of the {} track indexes once", self.tracks.len())));
        }
        if cursor.is_some_and(|c| c > order.len()) {
            return Err(EngineError::invalid("the cursor lies past the end of the play order"));
        }
        self.order = order;
        self.cursor = cursor;
        self.shuffle = shuffle;
        self.rng = rng_state;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(n: usize) -> MusicPlaylist {
        MusicPlaylist::with_tracks((0..n).map(|i| MusicTrack::stream(format!("t{i}"), format!("t{i}.ogg"))))
    }

    fn keys(p: &mut MusicPlaylist, n: usize) -> Vec<String> {
        (0..n).map(|_| p.move_next().map(|t| t.key.clone()).unwrap_or_default()).collect()
    }

    #[test]
    fn in_order_then_finished() {
        let mut p = list(3);
        assert_eq!(p.current(), None);
        assert_eq!(keys(&mut p, 4), vec!["t0", "t1", "t2", ""]);
        assert!(p.is_finished());
        assert_eq!(p.move_next(), None);
        p.reset();
        assert!(!p.is_finished());
        assert_eq!(p.move_next().unwrap().key, "t0");
    }

    #[test]
    fn repeat_all_wraps_and_one_stays_unless_skipped() {
        let mut p = list(2).with_repeat(MusicRepeatMode::All);
        assert_eq!(keys(&mut p, 5), vec!["t0", "t1", "t0", "t1", "t0"]);
        let mut p = list(3).with_repeat(MusicRepeatMode::One);
        assert_eq!(keys(&mut p, 3), vec!["t0", "t0", "t0"]);
        assert_eq!(p.skip_next().unwrap().key, "t1");
        p.skip_next();
        assert_eq!(p.skip_next().unwrap().key, "t0", "a skip under One wraps");
    }

    #[test]
    fn previous() {
        let mut p = list(3);
        assert_eq!(p.move_previous().unwrap().key, "t0");
        assert_eq!(p.move_previous().unwrap().key, "t0");
        p.move_next();
        assert_eq!(p.move_previous().unwrap().key, "t0");
        p.repeat_mode = MusicRepeatMode::All;
        assert_eq!(p.move_previous().unwrap().key, "t2");
        assert_eq!(MusicPlaylist::new().move_previous(), None);
    }

    #[test]
    fn a_seeded_shuffle_replays_and_never_repeats_across_the_wrap() {
        let mut a = list(6).with_repeat(MusicRepeatMode::All);
        let mut b = list(6).with_repeat(MusicRepeatMode::All);
        a.set_shuffle(true, 42);
        b.set_shuffle(true, 42);
        assert!(a.is_shuffled());
        let ka = keys(&mut a, 60);
        assert_eq!(ka, keys(&mut b, 60));
        for w in ka.windows(2) {
            assert_ne!(w[0], w[1], "no track twice in a row");
        }
        for round in ka.chunks(6) {
            let mut sorted = round.to_vec();
            sorted.sort();
            assert_eq!(sorted, vec!["t0", "t1", "t2", "t3", "t4", "t5"]);
        }
        let mut c = list(6);
        c.set_shuffle(true, 7);
        let mut d = list(6);
        d.set_shuffle(true, 8);
        assert_ne!(c.order(), d.order());
        c.set_shuffle(false, 0);
        assert_eq!(c.order(), &[0, 1, 2, 3, 4, 5]);
        let mut one = list(1).with_repeat(MusicRepeatMode::All);
        one.set_shuffle(true, 3);
        assert_eq!(keys(&mut one, 3), vec!["t0", "t0", "t0"]);
    }

    #[test]
    fn removing_keeps_the_cursor_on_its_track() {
        let mut p = list(4);
        p.move_next();
        p.move_next();
        assert_eq!(p.current().unwrap().key, "t1");
        assert_eq!(p.remove(0).unwrap().key, "t0");
        assert_eq!(p.current().unwrap().key, "t1");
        assert_eq!(p.remove(0).unwrap().key, "t1");
        assert_eq!(p.current().unwrap().key, "t2", "the current one removed: the next one");
        assert!(p.remove(9).is_none());
        p.remove(1);
        assert_eq!(p.current().unwrap().key, "t2");
        p.remove(0);
        assert!(p.is_empty());
        assert_eq!(p.current(), None);
        let mut q = list(2);
        q.clear();
        assert_eq!(q.len(), 0);
        assert_eq!(q.skip_next(), None);
    }

    #[test]
    fn the_order_round_trips() {
        let mut a = list(5).with_repeat(MusicRepeatMode::All);
        a.set_shuffle(true, 99);
        keys(&mut a, 7);
        let mut b = MusicPlaylist::with_tracks(a.tracks().to_vec()).with_repeat(a.repeat_mode);
        b.restore_order(a.order().to_vec(), a.cursor(), a.is_shuffled(), a.rng_state()).unwrap();
        assert_eq!(b, a);
        assert_eq!(keys(&mut a, 20), keys(&mut b, 20));
        assert!(b.restore_order(vec![0, 0, 1, 2, 3], None, false, 0).is_err());
        assert!(b.restore_order(vec![0, 1, 2], None, false, 0).is_err());
        assert!(b.restore_order(vec![0, 1, 2, 3, 9], None, false, 0).is_err());
        assert!(b.restore_order(vec![0, 1, 2, 3, 4], Some(6), false, 0).is_err());
        assert!(b.restore_order(vec![4, 3, 2, 1, 0], Some(5), false, 0).is_ok());
        assert!(b.is_finished());
    }
}
