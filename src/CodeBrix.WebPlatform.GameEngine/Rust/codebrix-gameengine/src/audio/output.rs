//! The sound seam: [`SoundOutput`], what the engine's sound facade and music director
//! ask of the browser's sound engine. The browser module implements it over the audio
//! crate's `AudioEngine` (play with options, groups, fades, streams by name); tests implement it
//! with a recording double.
//!
//! Every time is a TIMELINE time in seconds (the audio crate's one timeline); `at: None` means
//! "now" (the first moment that can still be scheduled). Volumes are 0..1 (more than 1 amplifies);
//! pan is -1 (left) .. 1 (right).

use crate::ids::SoundInstanceId;

/// How to play a sound or a stream.
#[derive(Clone, Debug, PartialEq)]
pub struct SoundPlayRequest {
    /// The volume (default 1).
    pub volume: f32,
    /// The pan (default 0, centre).
    pub pan: f32,
    /// The mixing group (bus) it plays in, or `None` for the master only.
    pub group: Option<String>,
    /// Whether it loops.
    pub looping: bool,
    /// The timeline time it starts at, or `None` for now.
    pub at: Option<f64>,
    /// A fade-in length in seconds (0 = none).
    pub fade_in_seconds: f64,
    /// Where in the sound it starts, in seconds.
    pub offset_seconds: f64,
    /// The priority (higher wins a voice when the copy limit is reached; default 0).
    pub priority: i32,
}

impl Default for SoundPlayRequest {
    fn default() -> Self {
        SoundPlayRequest {
            volume: 1.0,
            pan: 0.0,
            group: None,
            looping: false,
            at: None,
            fade_in_seconds: 0.0,
            offset_seconds: 0.0,
            priority: 0,
        }
    }
}

/// What the engine needs from the browser's sound engine.
pub trait SoundOutput {
    /// The timeline's time as heard, in seconds.
    fn now(&self) -> f64;

    /// Whether sound has started (after the start action; see [`crate::engine`]).
    fn is_started(&self) -> bool;

    /// Plays a loaded sound by the name it was loaded under; `None` when there is no such sound.
    fn play(&mut self, sound: &str, request: &SoundPlayRequest) -> Option<SoundInstanceId>;

    /// Plays a stream by the name the game opened it under (the game's stream helper runs its
    /// request loop); `None` when there is no such stream.
    fn play_stream(&mut self, stream: &str, request: &SoundPlayRequest) -> Option<SoundInstanceId>;

    /// Stops a playing sound or stream at a time, fading out over `fade_seconds` (0: the audio
    /// crate's de-click fade only).
    fn stop(&mut self, instance: SoundInstanceId, at: Option<f64>, fade_seconds: f64);

    /// Whether a sound or stream is still playing (or waiting to start).
    fn is_playing(&self, instance: SoundInstanceId) -> bool;

    /// Where a playing sound or stream is, in its own seconds.
    fn position(&self, instance: SoundInstanceId) -> Option<f64>;

    /// Changes one sound's volume, ramped over `ramp_seconds`, from a time.
    fn set_volume(&mut self, instance: SoundInstanceId, volume: f32, ramp_seconds: f64, at: Option<f64>);

    /// Changes a group's (bus's) volume, ramped over `ramp_seconds`, from a time.
    fn set_group_volume(&mut self, group: &str, volume: f32, ramp_seconds: f64, at: Option<f64>);

    /// Mutes or unmutes a group.
    fn set_group_muted(&mut self, group: &str, muted: bool);

    /// Changes the master volume, ramped over `ramp_seconds`.
    fn set_master_volume(&mut self, volume: f32, ramp_seconds: f64);

    /// Pauses a playing sound or stream WHERE IT IS, keeping what it holds (a stream's buffers and
    /// its download), so that [`resume_instance`](SoundOutput::resume_instance) carries on from
    /// there. `false` when the output cannot (the default body): the caller then stops the
    /// instance and plays it anew later, as before.
    fn pause_instance(&mut self, instance: SoundInstanceId) -> bool {
        let _ = instance;
        false
    }

    /// Resumes a sound or stream [`pause_instance`](SoundOutput::pause_instance) paused, from
    /// where it stood (at once). `false` when the output cannot (the default body) or the
    /// instance is gone: the caller then plays it anew.
    fn resume_instance(&mut self, instance: SoundInstanceId) -> bool {
        let _ = instance;
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_request_is_plain() {
        let r = SoundPlayRequest::default();
        assert_eq!((r.volume, r.pan, r.looping, r.at, r.priority), (1.0, 0.0, false, None, 0));
    }
}
