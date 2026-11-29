//! [`MusicTimeline`]: a track's beat and bar grid and its markers, and
//! [`MusicTransitionQuantize`] - where a quantised transition may land.
//!
//! The game supplies the grid (as .NET's "DECODED AUDIO: the game supplies it"): the composer
//! knows the tempo, and the web engine reads no MIDI. A timeline is a CONSTANT grid unless tempo
//! changes are listed ([`TempoChange`]); then the grid follows them, so a boundary is where the
//! music puts it however often the tempo moves. A beat is the tempo's own unit (a quarter note
//! for most music), so `beats_per_bar` is fractional where the meter's beat unit differs (6/8 is
//! 3 quarter-note beats to the bar).

use crate::error::EngineError;

/// Where a transition may land (.NET `MusicTransitionQuantize`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MusicTransitionQuantize {
    /// At once (default).
    #[default]
    Immediate,
    /// On the next beat.
    Beat,
    /// On the next bar line.
    Bar,
}

/// A named point in a track (.NET `MusicMarker(Name, Time)`): a jump point.
#[derive(Clone, Debug, PartialEq)]
pub struct MusicMarker {
    /// The marker's name (matched ignoring case).
    pub name: String,
    /// Its time in the track, in seconds.
    pub time_seconds: f64,
}

impl MusicMarker {
    /// A marker.
    pub fn new(name: impl Into<String>, time_seconds: f64) -> MusicMarker {
        MusicMarker { name: name.into(), time_seconds }
    }
}

/// A tempo change: from `beat` (counted from the grid's start, the timeline's offset) the tempo
/// is `beats_per_minute`. Not in .NET as such (.NET builds the map from MIDI).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TempoChange {
    /// The beat it takes effect at (greater than 0; changes are kept in beat order).
    pub beat: f64,
    /// The new tempo.
    pub beats_per_minute: f64,
}

/// A track's grid and markers (.NET `MusicTimeline`). Fields are public and plain; the methods
/// treat an unusable grid (a tempo or bar length that is not a finite number above 0) as no grid:
/// a Beat or Bar transition then happens at once.
#[derive(Clone, Debug, PartialEq)]
pub struct MusicTimeline {
    /// The tempo the piece STARTS at.
    pub beats_per_minute: f64,
    /// Beats to the bar (fractional where the meter's beat unit is not the tempo's).
    pub beats_per_bar: f64,
    /// Where the grid starts in the track, in seconds (the first downbeat).
    pub offset_seconds: f64,
    /// The jump points.
    pub markers: Vec<MusicMarker>,
    /// Tempo changes after the start, in beat order (empty: a constant grid).
    pub tempo_changes: Vec<TempoChange>,
}

const EPSILON_BEATS: f64 = 1e-6;

fn usable(x: f64) -> bool {
    x.is_finite() && x > 0.0
}

impl MusicTimeline {
    /// A constant grid; the tempo and the bar length must be finite numbers above 0.
    pub fn new(beats_per_minute: f64, beats_per_bar: f64) -> Result<MusicTimeline, EngineError> {
        if !usable(beats_per_minute) {
            return Err(EngineError::invalid(format!("a music timeline's tempo must be above 0 beats per minute, not {beats_per_minute}")));
        }
        if !usable(beats_per_bar) {
            return Err(EngineError::invalid(format!("a music timeline's bar must hold more than 0 beats, not {beats_per_bar}")));
        }
        Ok(MusicTimeline { beats_per_minute, beats_per_bar, offset_seconds: 0.0, markers: Vec::new(), tempo_changes: Vec::new() })
    }

    /// The same timeline with its grid starting `offset_seconds` into the track.
    pub fn with_offset(mut self, offset_seconds: f64) -> MusicTimeline {
        self.offset_seconds = if offset_seconds.is_finite() { offset_seconds } else { 0.0 };
        self
    }

    /// The same timeline with a marker added.
    pub fn with_marker(mut self, name: impl Into<String>, time_seconds: f64) -> MusicTimeline {
        self.markers.push(MusicMarker::new(name, time_seconds));
        self
    }

    /// The same timeline with a tempo change added (kept in beat order; a change at or before
    /// beat 0, or with an unusable tempo, is refused).
    pub fn with_tempo_change(mut self, beat: f64, beats_per_minute: f64) -> Result<MusicTimeline, EngineError> {
        if !usable(beat) || !usable(beats_per_minute) {
            return Err(EngineError::invalid(format!("a tempo change needs a beat above 0 and a tempo above 0 (beat {beat}, tempo {beats_per_minute})")));
        }
        self.tempo_changes.push(TempoChange { beat, beats_per_minute });
        self.tempo_changes.sort_by(|a, b| a.beat.total_cmp(&b.beat));
        Ok(self)
    }

    /// Whether the grid can be used (tempo and bar length finite and above 0).
    pub fn is_usable(&self) -> bool {
        usable(self.beats_per_minute) && usable(self.beats_per_bar)
    }

    /// Whether the tempo changes at all.
    pub fn has_tempo_changes(&self) -> bool {
        self.tempo_changes.iter().any(|c| usable(c.beat) && usable(c.beats_per_minute))
    }

    /// Seconds per beat at the START tempo (ask [`MusicTimeline::time_to_next_boundary`] rather
    /// than doing grid arithmetic with it when the tempo changes).
    pub fn seconds_per_beat(&self) -> f64 {
        60.0 / self.beats_per_minute
    }

    /// Seconds per bar at the start tempo.
    pub fn seconds_per_bar(&self) -> f64 {
        self.seconds_per_beat() * self.beats_per_bar
    }

    /// The tempo segments: (start beat, start seconds after the offset, beats per minute).
    fn segments(&self) -> Vec<(f64, f64, f64)> {
        let mut out = vec![(0.0, 0.0, self.beats_per_minute)];
        for change in &self.tempo_changes {
            if !usable(change.beat) || !usable(change.beats_per_minute) {
                continue;
            }
            let (b0, s0, bpm) = *out.last().expect("one segment at least");
            if change.beat <= b0 {
                continue;
            }
            out.push((change.beat, s0 + (change.beat - b0) * 60.0 / bpm, change.beats_per_minute));
        }
        out
    }

    /// The beat (fractional, from the grid's start) at a track position in seconds; negative
    /// before the offset (at the start tempo). `None` without a usable grid.
    pub fn beat_at(&self, position_seconds: f64) -> Option<f64> {
        if !self.is_usable() || !position_seconds.is_finite() {
            return None;
        }
        let rel = position_seconds - self.offset_seconds;
        let segments = self.segments();
        let (b0, s0, bpm) = segments.iter().rev().find(|(_, s, _)| *s <= rel).copied().unwrap_or(segments[0]);
        Some(b0 + (rel - s0) * bpm / 60.0)
    }

    /// The track position in seconds of a beat (the inverse of [`MusicTimeline::beat_at`]).
    pub fn seconds_at_beat(&self, beat: f64) -> Option<f64> {
        if !self.is_usable() || !beat.is_finite() {
            return None;
        }
        let segments = self.segments();
        let (b0, s0, bpm) = segments.iter().rev().find(|(b, _, _)| *b <= beat).copied().unwrap_or(segments[0]);
        Some(self.offset_seconds + s0 + (beat - b0) * 60.0 / bpm)
    }

    /// The track position in seconds of the next boundary at or after `position_seconds`
    /// (a position ON a boundary is that boundary). `Immediate`, or no usable grid: the position
    /// itself.
    pub fn next_boundary(&self, position_seconds: f64, quantize: MusicTransitionQuantize) -> f64 {
        let Some(beat) = self.beat_at(position_seconds) else { return position_seconds };
        let target = match quantize {
            MusicTransitionQuantize::Immediate => return position_seconds,
            MusicTransitionQuantize::Beat => (beat - EPSILON_BEATS).ceil(),
            MusicTransitionQuantize::Bar => ((beat - EPSILON_BEATS) / self.beats_per_bar).ceil() * self.beats_per_bar,
        };
        self.seconds_at_beat(target).unwrap_or(position_seconds).max(position_seconds)
    }

    /// How long from `position_seconds` until the next boundary (.NET `TimeToNextBoundary`): 0
    /// for `Immediate`, without a usable grid, or on a boundary.
    pub fn time_to_next_boundary(&self, position_seconds: f64, quantize: MusicTransitionQuantize) -> f64 {
        if !position_seconds.is_finite() {
            return 0.0;
        }
        (self.next_boundary(position_seconds, quantize) - position_seconds).max(0.0)
    }

    /// A marker's time, by name ignoring case (.NET `TryGetMarker`).
    pub fn try_get_marker(&self, name: &str) -> Option<f64> {
        let wanted = name.to_lowercase();
        self.markers.iter().find(|m| m.name.to_lowercase() == wanted).map(|m| m.time_seconds)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use MusicTransitionQuantize::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn a_constant_grid() {
        let t = MusicTimeline::new(120.0, 4.0).unwrap();
        assert!(close(t.seconds_per_beat(), 0.5));
        assert!(close(t.seconds_per_bar(), 2.0));
        assert!(close(t.time_to_next_boundary(0.1, Beat), 0.4));
        assert!(close(t.time_to_next_boundary(0.1, Bar), 1.9));
        assert!(close(t.time_to_next_boundary(2.0, Bar), 0.0), "on a boundary");
        assert!(close(t.time_to_next_boundary(2.0000001, Bar), 0.0), "within the tolerance");
        assert!(close(t.time_to_next_boundary(2.01, Bar), 1.99));
        assert!(close(t.time_to_next_boundary(1.3, Immediate), 0.0));
        assert!(!t.has_tempo_changes());
    }

    #[test]
    fn the_offset_moves_the_grid_and_before_it_the_first_downbeat_waits() {
        let t = MusicTimeline::new(60.0, 3.0).unwrap().with_offset(0.5);
        assert!(close(t.next_boundary(0.0, Bar), 0.5));
        assert!(close(t.next_boundary(0.6, Bar), 3.5));
        assert!(close(t.next_boundary(0.6, Beat), 1.5));
        assert!(close(t.beat_at(0.0).unwrap(), -0.5));
        assert_eq!(MusicTimeline::new(60.0, 3.0).unwrap().with_offset(f64::NAN).offset_seconds, 0.0);
    }

    #[test]
    fn fractional_bars() {
        let t = MusicTimeline::new(90.0, 1.5).unwrap();
        assert!(close(t.seconds_per_bar(), 1.0));
        assert!(close(t.next_boundary(0.2, Bar), 1.0));
    }

    #[test]
    fn bad_grids_are_refused_or_mean_immediate() {
        assert!(MusicTimeline::new(0.0, 4.0).is_err());
        assert!(MusicTimeline::new(f64::NAN, 4.0).is_err());
        assert!(MusicTimeline::new(120.0, -1.0).is_err());
        let mut t = MusicTimeline::new(120.0, 4.0).unwrap();
        t.beats_per_minute = 0.0;
        assert!(!t.is_usable());
        assert_eq!(t.time_to_next_boundary(1.3, Bar), 0.0);
        assert_eq!(t.beat_at(1.0), None);
        assert_eq!(t.seconds_at_beat(1.0), None);
        let t = MusicTimeline::new(120.0, 4.0).unwrap();
        assert_eq!(t.time_to_next_boundary(f64::NAN, Bar), 0.0);
        assert_eq!(t.time_to_next_boundary(f64::INFINITY, Bar), 0.0);
    }

    #[test]
    fn the_grid_follows_tempo_changes() {
        // 4 beats at 60 (4 s), then 120 (0.5 s a beat).
        let t = MusicTimeline::new(60.0, 4.0).unwrap().with_tempo_change(4.0, 120.0).unwrap();
        assert!(t.has_tempo_changes());
        assert!(close(t.seconds_at_beat(4.0).unwrap(), 4.0));
        assert!(close(t.seconds_at_beat(8.0).unwrap(), 6.0));
        assert!(close(t.beat_at(5.0).unwrap(), 6.0));
        assert!(close(t.next_boundary(4.1, Bar), 6.0));
        assert!(close(t.next_boundary(4.1, Beat), 4.5));
        assert!(close(t.next_boundary(3.5, Beat), 4.0));
        assert!(t.clone().with_tempo_change(0.0, 100.0).is_err());
        assert!(t.clone().with_tempo_change(2.0, f64::NAN).is_err());
        // Changes are kept in beat order.
        let t2 = MusicTimeline::new(60.0, 4.0).unwrap().with_tempo_change(8.0, 30.0).unwrap().with_tempo_change(4.0, 120.0).unwrap();
        assert_eq!(t2.tempo_changes[0].beat, 4.0);
        assert!(close(t2.seconds_at_beat(8.0).unwrap(), 6.0));
        assert!(close(t2.seconds_at_beat(9.0).unwrap(), 8.0));
        for s in [0.0, 1.7, 4.0, 5.3, 6.0, 9.9] {
            assert!(close(t2.seconds_at_beat(t2.beat_at(s).unwrap()).unwrap(), s));
        }
    }

    #[test]
    fn markers_are_found_ignoring_case() {
        let t = MusicTimeline::new(120.0, 4.0).unwrap().with_marker("Chorus", 32.0);
        assert_eq!(t.try_get_marker("chorus"), Some(32.0));
        assert_eq!(t.try_get_marker("CHORUS"), Some(32.0));
        assert_eq!(t.try_get_marker("verse"), None);
    }
}
