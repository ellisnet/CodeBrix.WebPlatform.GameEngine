//! The music director: [`MusicManager`] (`engine.managers.music`) - play, stop, cross-fade,
//! playlists, markers, quantised transitions on a [`MusicTimeline`], ducks, stingers with held
//! ducks, stems - as arithmetic over the sound seam ([`crate::audio::output::SoundOutput`]).
//! NOT in the web engine: MIDI tracks, synthesis, generated music (and so no streaming-music
//! providers: a stream here is a recorded file the game streams from its backend).
//!
//! ```
//! use codebrix_gameengine::audio::{RecordingSoundOutput, SharedSoundOutput};
//! use codebrix_gameengine::music::*;
//!
//! let recording = RecordingSoundOutput::new();           // the browser bridge in a real game
//! recording.add_stream("title.ogg", None);
//! recording.add_stream("sector1.ogg", None);
//! let mut music = MusicManager::default();
//! music.set_output(SharedSoundOutput::new(recording.clone()));
//! let grid = MusicTimeline::new(120.0, 4.0).unwrap();
//! music.play(MusicTrack::stream("title", "title.ogg").with_timeline(grid), 1.0, MusicTransitionQuantize::Immediate).unwrap();
//! music.crossfade_to(MusicTrack::stream("sector1", "sector1.ogg"), 2.0, MusicTransitionQuantize::Bar).unwrap();
//! let pause_duck = music.push_duck(0.3, 0.2, 0.5);        // the pause menu
//! music.update(1.0 / 60.0);                               // the engine does this every frame
//! music.release_duck(pause_duck);
//! ```
//!
//! HOW IT SOUNDS THROUGH THE SEAM. Everything the director plays is in the music group
//! ([`crate::audio::MUSIC_GROUP`]), so the player's music slider is the MUSIC BUS
//! (`engine.managers.audio.set_bus_volume(&Bus::Music, v)`, .NET `AudioMixer.MusicVolume`), which
//! the sound facade owns. The director owns everything else: each voice's gain is
//! `track volume x stem level x fade x duck`, recomputed every frame ([`frame_step`] /
//! [`MusicManager::update`]) and sent with `set_volume`, ramped over the frame so it never steps
//! (the .NET fade ticker's 20 ms, here one animation frame).
//!
//! THE DIRECTOR'S CLOCK. Fades, holds and ducks run on the director's own clock, which advances
//! only in [`MusicManager::update`]; the engine calls it every frame - while running, and also
//! while PAUSED, stopped or waiting with a frozen world (`Managers::paused_frame`) - so a duck or
//! a fade asked for under a pause menu is heard. The music itself keeps playing through an
//! engine pause (the browser plays on; duck it or [`MusicManager::pause`] it if the game wants).
//!
//! QUANTISED TRANSITIONS (Immediate / Beat / Bar) wait for the next boundary of the playing
//! track's timeline, read from the track's POSITION as the output reports it; when the boundary
//! is within [`MusicManager::transition_lead_seconds`] the change is placed at its exact output
//! time (`at`), so it lands on the beat to the sample, not to the frame. Starting any transition
//! outright cancels a queued one. No
//! timeline (or nothing playing) + Beat / Bar = at once, and the log says so.
//!
//! DUCKS. [`MusicManager::push_duck`] returns a [`DuckHandle`] that YOU release with
//! [`MusicManager::release_duck`]: Rust has no shared-state-free way to make a dropped handle
//! reach the director (the .NET handle is `IDisposable`), so the handle is a plain id and a
//! forgotten one keeps the music down until [`MusicManager::clear_ducks`] (a scene change is a
//! good place for it). Ducks are counted and the DEEPEST wins (depth is the multiplier: 0.3 =
//! music at 30%); the music comes back only when the last is released. [`MusicManager::duck`]
//! is the timed form (attack, hold, release).
//!
//! STINGERS play a sound by the name it was LOADED under in the audio engine (not a sound-effect
//! key), on their own voice outside the effects pool, on the music bus by default (ducked with
//! the music) or on a bus chosen; a stinger's duck ends with it, a held duck when released.
//!
//! STEMS: a [`MusicStemSet`] starts every stem at one timeline time; [`MusicManager::fade_stem_to`]
//! brings layers in and out.
//!
//! STATE (for a game's own save). Everything is readable and settable through the API: the track
//! ([`MusicManager::now_playing`], re-played with [`MusicManager::play`]), its position
//! ([`MusicManager::position`] / [`MusicManager::seek`]), the stem levels, the ducks
//! ([`MusicManager::ducks`]), the playlist with its cursor and shuffle state. Nothing is saved
//! by the engine. Frozen: [`frame_step`].

mod fade;
mod playlist;
mod timeline;
mod track;

pub use fade::{FadeShape, MusicFade, MusicFadeCurve};
pub use playlist::{MusicPlaylist, MusicRepeatMode};
pub use timeline::{MusicMarker, MusicTimeline, MusicTransitionQuantize, TempoChange};
pub use track::{MusicLayer, MusicSource, MusicStemSet, MusicTrack};

use std::fmt;

use crate::audio::output::{SoundOutput, SoundPlayRequest};
use crate::audio::{finite_non_negative, Bus, SharedSoundOutput, MUSIC_GROUP};
use crate::engine::{CycleContext, Managers};
use crate::error::EngineError;
use crate::ids::SoundInstanceId;
use crate::logging::{self, LogLevel};

/// A duck's handle (release it with [`MusicManager::release_duck`]). A plain id: readable and
/// rebuildable ([`DuckHandle::id`], [`DuckHandle::from_id`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DuckHandle(u64);

impl DuckHandle {
    /// The id.
    pub fn id(self) -> u64 {
        self.0
    }

    /// A handle from an id.
    pub fn from_id(id: u64) -> DuckHandle {
        DuckHandle(id)
    }
}

/// One active duck, as [`MusicManager::ducks`] reports it.
#[derive(Clone, Debug, PartialEq)]
pub struct DuckInfo {
    /// Its handle.
    pub handle: DuckHandle,
    /// The multiplier it holds the music at (0..1).
    pub depth: f32,
    /// How long the music takes to go down to it, in seconds.
    pub attack_seconds: f64,
    /// How long the music takes to come back when it is released.
    pub release_seconds: f64,
    /// For a timed duck: the director time it releases itself at.
    pub release_at: Option<f64>,
    /// For a stinger's duck: the stinger it ends with.
    pub held_by: Option<SoundInstanceId>,
}

/// What the director reports (drained with [`MusicManager::take_events`]).
#[derive(Clone, Debug, PartialEq)]
pub enum MusicEvent {
    /// A track started (or was scheduled to start at a boundary).
    Started {
        /// The track's key.
        key: String,
    },
    /// A track played to its end by itself (never raised for a stop).
    Ended {
        /// The track's key.
        key: String,
    },
    /// A track was stopped (or replaced).
    Stopped {
        /// The track's key.
        key: String,
    },
    /// A quantised transition is waiting for its boundary.
    TransitionQueued,
    /// A queued transition was dropped.
    TransitionCancelled,
    /// A queued transition could not start its track.
    Failed {
        /// The track's key.
        key: String,
        /// Why.
        message: String,
    },
    /// The playlist moved to a track.
    PlaylistAdvanced {
        /// Its index in the playlist's tracks.
        index: usize,
        /// Its key.
        key: String,
    },
    /// The playlist played to its end.
    PlaylistFinished,
    /// The position jumped to a marker.
    MarkerJumped {
        /// The marker's name as asked.
        name: String,
        /// Its time in the track.
        time_seconds: f64,
    },
}

struct Voice {
    instance: Option<SoundInstanceId>,
    level: MusicFade,
    last_sent: Option<f32>,
}

struct Playing {
    track: MusicTrack,
    voices: Vec<Voice>,
    fade: MusicFade,
    start_clock: f64,
    start_position: f64,
    paused: Option<(f64, f64)>,
    /// While paused: the output holds the voices' instances paused where they are
    /// (`SoundOutput::pause_instance`), and the resume carries them on.
    held: bool,
}

enum TransitionKind {
    Play { track: MusicTrack, fade_in: f64 },
    Crossfade { track: MusicTrack, duration: f64 },
    Stop { fade_out: f64 },
}

struct PendingTransition {
    kind: TransitionKind,
    quantize: MusicTransitionQuantize,
    target_position: f64,
    last_position: f64,
}

struct Duck {
    info: DuckInfo,
}

struct Stinger {
    instance: SoundInstanceId,
    bus: Bus,
    volume: f32,
    last_sent: f32,
}

struct PlaylistState {
    playlist: MusicPlaylist,
    crossfade: f64,
}

/// The music director of the engine (`Managers::music`; see the module documentation).
pub struct MusicManager {
    output: Option<SharedSoundOutput>,
    clock: f64,
    last_delta: f64,
    current: Option<Playing>,
    outgoing: Vec<Playing>,
    pending: Option<PendingTransition>,
    deferred: Option<(TransitionKind, MusicTransitionQuantize)>,
    ducks: Vec<Duck>,
    duck_fade: MusicFade,
    next_duck: u64,
    stingers: Vec<Stinger>,
    playlist: Option<PlaylistState>,
    events: Vec<MusicEvent>,
    /// The cross-fade law (default equal power).
    pub crossfade_curve: MusicFadeCurve,
    /// The duck depth of [`MusicManager::play_stinger`] with `duck_music` (default 0.5).
    pub stinger_duck_depth: f32,
    /// The attack of a stinger's duck, in seconds (default 0.1).
    pub stinger_duck_attack_seconds: f64,
    /// The release of a stinger's duck, in seconds (default 0.5).
    pub stinger_duck_release_seconds: f64,
    /// How far ahead a quantised transition is placed on the output at its exact time (default
    /// 0.1 s: more than a frame, so a boundary is never missed between two frames).
    pub transition_lead_seconds: f64,
    /// How far ahead the layers of a stem set are placed so that they all start at one timeline
    /// time (default 0.05 s).
    pub stem_start_lead_seconds: f64,
}

impl Default for MusicManager {
    fn default() -> Self {
        MusicManager {
            output: None,
            clock: 0.0,
            last_delta: 0.0,
            current: None,
            outgoing: Vec::new(),
            pending: None,
            deferred: None,
            ducks: Vec::new(),
            duck_fade: MusicFade::constant(1.0),
            next_duck: 1,
            stingers: Vec::new(),
            playlist: None,
            events: Vec::new(),
            crossfade_curve: MusicFadeCurve::EqualPower,
            stinger_duck_depth: 0.5,
            stinger_duck_attack_seconds: 0.1,
            stinger_duck_release_seconds: 0.5,
            transition_lead_seconds: 0.1,
            stem_start_lead_seconds: 0.05,
        }
    }
}

impl fmt::Debug for MusicManager {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MusicManager")
            .field("has_output", &self.output.is_some())
            .field("clock", &self.clock)
            .field("now_playing", &self.now_playing().map(|t| t.key.as_str()))
            .field("pending", &self.pending.is_some())
            .field("ducks", &self.ducks.len())
            .finish()
    }
}

fn clean_level(v: f32) -> f32 {
    if v.is_finite() && v > 0.0 {
        v
    } else {
        0.0
    }
}

fn clean_depth(depth: f32) -> f32 {
    if depth.is_nan() {
        1.0
    } else {
        depth.clamp(0.0, 1.0)
    }
}

impl MusicManager {
    // ----------------------------------------------------------------- the output and the clock

    /// Hands the director the output it plays through (the same one as the sound facade's).
    pub fn set_output(&mut self, output: SharedSoundOutput) {
        self.output = Some(output);
    }

    /// The output, when one was handed over.
    pub fn output(&self) -> Option<&SharedSoundOutput> {
        self.output.as_ref()
    }

    /// Lets go of the output (what plays is forgotten, not stopped).
    pub fn clear_output(&mut self) {
        self.output = None;
        self.current = None;
        self.outgoing.clear();
        self.pending = None;
        self.stingers.clear();
    }

    /// The director's clock in seconds (advanced by [`MusicManager::update`] only).
    pub fn clock(&self) -> f64 {
        self.clock
    }

    /// Sets the director's clock (for a developer's own restore: set it FIRST, then play and seek
    /// the saved track and restore the ducks, whose times are on this clock). Not finite or
    /// negative becomes 0.
    pub fn set_clock(&mut self, seconds: f64) {
        self.clock = if seconds.is_finite() { seconds.max(0.0) } else { 0.0 };
    }

    fn require_output(&self) -> Result<SharedSoundOutput, EngineError> {
        self.output.clone().ok_or_else(|| EngineError::InvalidState("the music director has no sound output yet (MusicManager::set_output)".into()))
    }

    // ----------------------------------------------------------------- transport

    /// Plays a track (or a stem set), fading in over `fade_in_seconds`, now or at the next
    /// boundary of the PLAYING track. What was playing stops at that moment (use
    /// [`MusicManager::crossfade_to`] to fade it). Ends playlist play.
    pub fn play(&mut self, track: impl Into<MusicTrack>, fade_in_seconds: f64, quantize: MusicTransitionQuantize) -> Result<(), EngineError> {
        let track = Self::checked(track.into())?;
        self.require_output()?;
        self.playlist = None;
        self.request(TransitionKind::Play { track, fade_in: finite_non_negative(fade_in_seconds) }, quantize)
    }

    /// Cross-fades from what is playing to a track over `duration_seconds` (one progress for both
    /// sides, [`MusicManager::crossfade_curve`]), now or at the next boundary. Nothing playing:
    /// a fade-in of that length. Ends playlist play.
    pub fn crossfade_to(&mut self, track: impl Into<MusicTrack>, duration_seconds: f64, quantize: MusicTransitionQuantize) -> Result<(), EngineError> {
        let track = Self::checked(track.into())?;
        self.require_output()?;
        self.playlist = None;
        self.request(TransitionKind::Crossfade { track, duration: finite_non_negative(duration_seconds) }, quantize)
    }

    /// Stops the music, fading out over `fade_out_seconds`, now or at the next boundary. Ends
    /// playlist play. `false` when nothing was playing.
    pub fn stop(&mut self, fade_out_seconds: f64, quantize: MusicTransitionQuantize) -> bool {
        self.playlist = None;
        if self.current.is_none() {
            // (a request waiting for the start action counts as playing: it is dropped)
            let waited = self.deferred.is_some();
            self.cancel_pending_transition();
            return waited;
        }
        self.request(TransitionKind::Stop { fade_out: finite_non_negative(fade_out_seconds) }, quantize).is_ok()
    }

    fn checked(track: MusicTrack) -> Result<MusicTrack, EngineError> {
        if track.layers.is_empty() {
            return Err(EngineError::invalid(format!("the music track \"{}\" has no layers", track.key)));
        }
        if let Some(layer) = track.layers.iter().find(|l| l.source.name().is_empty()) {
            return Err(EngineError::invalid(format!("the layer \"{}\" of the music track \"{}\" names no sound or stream", layer.name, track.key)));
        }
        Ok(track)
    }

    fn request(&mut self, kind: TransitionKind, quantize: MusicTransitionQuantize) -> Result<(), EngineError> {
        self.cancel_pending_transition();
        if self.output.as_ref().is_some_and(|o| !o.is_started()) {
            // BEFORE THE START ACTION the audio cannot play yet: the request waits (the latest
            // one wins) and is carried out by the first update after the output has started -
            // a title track asked for on the opening screen starts with the click.
            self.deferred = Some((kind, quantize));
            crate::engine::push_bounded(&mut self.events, MusicEvent::TransitionQueued);
            return Ok(());
        }
        if quantize == MusicTransitionQuantize::Immediate {
            return self.execute(kind, 0.0);
        }
        let Some(current) = self.current.as_ref().filter(|c| c.paused.is_none()) else {
            return self.execute(kind, 0.0);
        };
        if !current.track.timeline.as_ref().is_some_and(|t| t.is_usable()) {
            logging::log(
                LogLevel::Information,
                &format!("music: \"{}\" has no timeline, so a {quantize:?}-quantised transition happens at once", current.track.key),
            );
            return self.execute(kind, 0.0);
        }
        let position = self.position().unwrap_or(0.0);
        let target = Self::boundary(&current.track, position, quantize);
        if target - position <= self.transition_lead_seconds {
            return self.execute(kind, target - position);
        }
        self.pending = Some(PendingTransition { kind, quantize, target_position: target, last_position: position });
        crate::engine::push_bounded(&mut self.events, MusicEvent::TransitionQueued);
        Ok(())
    }

    /// The track position of the next boundary: the timeline's, or the END of a track of known
    /// length when that comes first (a looping track's grid starts again there; a track that
    /// does not loop stops there, so the transition cannot wait longer).
    fn boundary(track: &MusicTrack, position: f64, quantize: MusicTransitionQuantize) -> f64 {
        let Some(timeline) = track.timeline.as_ref() else { return position };
        let b = timeline.next_boundary(position, quantize);
        match track.duration_seconds {
            Some(d) if quantize != MusicTransitionQuantize::Immediate && d > 0.0 && b >= d => d.max(position),
            _ => b,
        }
    }

    /// Whether a quantised transition waits for its boundary (.NET `HasPendingTransition`).
    pub fn has_pending_transition(&self) -> bool {
        self.pending.is_some() || self.deferred.is_some()
    }

    /// Whether a request waits for the sound output to start (asked for before the start
    /// action). Not in .NET.
    pub fn is_waiting_for_audio_start(&self) -> bool {
        self.deferred.is_some()
    }

    /// Drops a queued transition (one waiting for its boundary or for the audio to start);
    /// `true` when there was one.
    pub fn cancel_pending_transition(&mut self) -> bool {
        let deferred = self.deferred.take().is_some();
        if self.pending.take().is_some() || deferred {
            crate::engine::push_bounded(&mut self.events, MusicEvent::TransitionCancelled);
            true
        } else {
            false
        }
    }

    /// Carries a transition out `wait` seconds from now (output and director time alike).
    fn execute(&mut self, kind: TransitionKind, wait: f64) -> Result<(), EngineError> {
        let output = self.require_output()?;
        let wait = wait.max(0.0);
        match kind {
            TransitionKind::Play { track, fade_in } => {
                self.end_current(&output, wait, 0.0);
                let fade = MusicFade::new(0.0, 1.0, self.clock + wait, fade_in, FadeShape::Linear);
                let playing = self.start(&output, track, wait, 0.0, Some(fade), true)?;
                self.current = Some(playing);
            }
            TransitionKind::Crossfade { track, duration } => {
                let start = self.clock + wait;
                let (in_shape, out_shape) = FadeShape::crossfade(self.crossfade_curve);
                if let Some(mut old) = self.current.take() {
                    if old.paused.is_some() || duration <= 0.0 {
                        self.current = Some(old);
                        self.end_current(&output, wait, 0.0);
                    } else {
                        let from = old.fade.value_at(start);
                        old.fade = MusicFade::new(from, 0.0, start, duration, out_shape);
                        crate::engine::push_bounded(&mut self.events, MusicEvent::Stopped { key: old.track.key.clone() });
                        self.outgoing.push(old);
                    }
                }
                let fade = MusicFade::new(0.0, 1.0, start, duration, in_shape);
                let playing = self.start(&output, track, wait, 0.0, Some(fade), true)?;
                self.current = Some(playing);
            }
            TransitionKind::Stop { fade_out } => self.end_current(&output, wait, fade_out),
        }
        Ok(())
    }

    /// Ends the current track `wait` seconds from now: at once (de-click only) or faded out.
    fn end_current(&mut self, output: &SharedSoundOutput, wait: f64, fade_out: f64) {
        let Some(mut old) = self.current.take() else { return };
        crate::engine::push_bounded(&mut self.events, MusicEvent::Stopped { key: old.track.key.clone() });
        if fade_out > 0.0 && old.paused.is_none() {
            let start = self.clock + wait;
            let from = old.fade.value_at(start);
            old.fade = MusicFade::new(from, 0.0, start, fade_out, FadeShape::Linear);
            self.outgoing.push(old);
        } else {
            let at = (wait > 0.0).then(|| output.now() + wait);
            let mut out = output.clone();
            for v in &old.voices {
                if let Some(i) = v.instance {
                    out.stop(i, at, 0.0);
                }
            }
        }
    }

    /// Starts every layer of a track `wait` seconds from now at `position` in the track
    /// (`report`: a `Started` event; not for a resume or a seek).
    fn start(&mut self, output: &SharedSoundOutput, track: MusicTrack, wait: f64, position: f64, fade: Option<MusicFade>, report: bool) -> Result<Playing, EngineError> {
        let lead = if track.is_stems() { finite_non_negative(self.stem_start_lead_seconds) } else { 0.0 };
        let wait = wait + lead;
        let start_clock = self.clock + wait;
        let fade = fade.map(|f| MusicFade { start: f.start + lead, ..f }).unwrap_or(MusicFade::constant(1.0));
        let at = (wait > 0.0).then(|| output.now() + wait);
        let duck = self.duck_fade.value_at(start_clock);
        let position = Self::wrap_position(&track, position);
        let mut out = output.clone();
        let mut voices = Vec::with_capacity(track.layers.len());
        for layer in &track.layers {
            let level = MusicFade::constant(layer.volume);
            let gain = clean_level(track.volume) * clean_level(layer.volume) * fade.value_at(start_clock) * duck;
            let request = SoundPlayRequest {
                volume: gain,
                pan: 0.0,
                group: Some(MUSIC_GROUP.to_string()),
                looping: track.looping,
                at,
                fade_in_seconds: 0.0,
                offset_seconds: position,
                priority: 0,
            };
            let instance = match &layer.source {
                MusicSource::Stream(name) => out.play_stream(name, &request),
                MusicSource::Sound(name) => out.play(name, &request),
            };
            if instance.is_none() {
                logging::warn_once(
                    &format!("music-missing:{}", layer.source.name()),
                    &format!("music: \"{}\" (track \"{}\") is not opened or loaded in the audio engine", layer.source.name(), track.key),
                );
            }
            voices.push(Voice { instance, level, last_sent: Some(gain) });
        }
        if voices.iter().all(|v| v.instance.is_none()) {
            return Err(EngineError::not_found(format!("none of the layers of the music track \"{}\" could be played", track.key)));
        }
        if report {
            crate::engine::push_bounded(&mut self.events, MusicEvent::Started { key: track.key.clone() });
        }
        Ok(Playing { track, voices, fade, start_clock, start_position: position, paused: None, held: false })
    }

    fn wrap_position(track: &MusicTrack, position: f64) -> f64 {
        let position = finite_non_negative(position);
        match track.duration_seconds {
            Some(d) if track.looping && d > 0.0 => position % d,
            Some(d) if d > 0.0 => position.min(d),
            _ => position,
        }
    }

    /// Pauses the music (its position is kept; a queued transition is dropped). `false` when
    /// nothing plays or it is paused already. Where the output offers it
    /// (`SoundOutput::pause_instance`) every layer is paused WHERE IT IS - a stream keeps its
    /// buffers and its download - and the resume carries on; otherwise the layers are stopped and
    /// the resume plays them anew from the kept position.
    pub fn pause(&mut self) -> bool {
        let Some(output) = self.output.clone() else { return false };
        let position = self.position();
        let clock = self.clock;
        let Some(current) = self.current.as_mut().filter(|c| c.paused.is_none()) else { return false };
        let mut out = output;
        let instances: Vec<SoundInstanceId> = current.voices.iter().filter_map(|v| v.instance).collect();
        let mut held = !instances.is_empty();
        let mut paused = Vec::new();
        for &i in &instances {
            if held && out.pause_instance(i) {
                paused.push(i);
            } else {
                held = false;
            }
        }
        if !held {
            // Not every layer could be held: stop them all (the held ones too) and play anew later.
            for v in &mut current.voices {
                if let Some(i) = v.instance.take() {
                    out.stop(i, None, 0.0);
                }
            }
        }
        current.held = held;
        current.paused = Some((position.unwrap_or(current.start_position), clock));
        self.cancel_pending_transition();
        true
    }

    /// Resumes paused music from where it was; fades that were running go on. `false` when
    /// nothing is paused.
    pub fn resume(&mut self) -> bool {
        let Some(output) = self.output.clone() else { return false };
        let Some(mut old) = self.current.take() else { return false };
        let Some((position, paused_clock)) = old.paused else {
            self.current = Some(old);
            return false;
        };
        let shift = self.clock - paused_clock;
        let fade = MusicFade { start: old.fade.start + shift, ..old.fade };
        let levels: Vec<MusicFade> = old.voices.iter().map(|v| MusicFade { start: v.level.start + shift, ..v.level }).collect();
        if old.held {
            // The output held every layer where it was: carry them on.
            let mut out = output.clone();
            let instances: Vec<SoundInstanceId> = old.voices.iter().filter_map(|v| v.instance).collect();
            let resumed = instances.iter().filter(|&&i| out.resume_instance(i)).count();
            if resumed == instances.len() {
                old.fade = fade;
                for (v, level) in old.voices.iter_mut().zip(levels) {
                    v.level = level;
                    v.last_sent = None;
                }
                old.start_clock += shift;
                old.paused = None;
                old.held = false;
                self.current = Some(old);
                return true;
            }
            // A layer could not carry on: stop them all and play the track anew below.
            for v in &mut old.voices {
                if let Some(i) = v.instance.take() {
                    out.stop(i, None, 0.0);
                }
            }
            old.held = false;
        }
        match self.start(&output, old.track.clone(), 0.0, position, Some(fade), false) {
            Ok(mut playing) => {
                playing.fade = fade;
                for (v, level) in playing.voices.iter_mut().zip(levels) {
                    v.level = level;
                    v.last_sent = None;
                }
                self.current = Some(playing);
                true
            }
            Err(_) => {
                old.paused = Some((position, paused_clock));
                self.current = Some(old);
                false
            }
        }
    }

    /// Whether the music is paused.
    pub fn is_paused(&self) -> bool {
        self.current.as_ref().is_some_and(|c| c.paused.is_some())
    }

    /// Moves the playing (or paused) track to a position in seconds (cut to the track's length
    /// when known; wrapped when it loops). `false` when nothing plays.
    pub fn seek(&mut self, seconds: f64) -> bool {
        let Some(output) = self.output.clone() else { return false };
        let Some(mut old) = self.current.take() else { return false };
        if let Some((_, clock)) = old.paused {
            if old.held {
                // Held layers stand at the old place: let them go; the resume plays anew from here.
                let mut out = output.clone();
                for v in &mut old.voices {
                    if let Some(i) = v.instance.take() {
                        out.stop(i, None, 0.0);
                    }
                }
                old.held = false;
            }
            old.paused = Some((Self::wrap_position(&old.track, seconds), clock));
            self.current = Some(old);
            return true;
        }
        let mut out = output.clone();
        for v in &old.voices {
            if let Some(i) = v.instance {
                out.stop(i, None, 0.0);
            }
        }
        let fade = old.fade;
        let levels: Vec<MusicFade> = old.voices.iter().map(|v| v.level).collect();
        match self.start(&output, old.track.clone(), 0.0, seconds, Some(fade), false) {
            Ok(mut playing) => {
                playing.fade = fade;
                for (v, level) in playing.voices.iter_mut().zip(levels) {
                    v.level = level;
                    v.last_sent = None;
                }
                self.current = Some(playing);
                self.cancel_pending_transition();
                true
            }
            Err(_) => false,
        }
    }

    /// Seeks the playing track to one of its timeline's markers (ignoring case). `false` (and
    /// no seek) when there is no such marker.
    pub fn jump_to_marker(&mut self, name: &str) -> bool {
        let Some(time) = self.current.as_ref().and_then(|c| c.track.timeline.as_ref()).and_then(|t| t.try_get_marker(name)) else {
            return false;
        };
        if self.seek(time) {
            crate::engine::push_bounded(&mut self.events, MusicEvent::MarkerJumped { name: name.to_string(), time_seconds: time });
            true
        } else {
            false
        }
    }

    /// The track playing (or paused), with its stem levels as set.
    pub fn now_playing(&self) -> Option<&MusicTrack> {
        self.current.as_ref().map(|c| &c.track)
    }

    /// Whether music is playing (a track is current and not paused).
    pub fn is_playing(&self) -> bool {
        self.current.as_ref().is_some_and(|c| c.paused.is_none())
    }

    /// Where the playing track is, in its own seconds: the output's report for its first layer,
    /// else the director's own count since it started (before sound has started, say). `None`
    /// when nothing plays.
    pub fn position(&self) -> Option<f64> {
        let current = self.current.as_ref()?;
        if let Some((position, _)) = current.paused {
            return Some(position);
        }
        let reported = self.output.as_ref().and_then(|o| current.voices.iter().find_map(|v| v.instance.and_then(|i| o.position(i))));
        Some(reported.unwrap_or_else(|| Self::wrap_position(&current.track, current.start_position + (self.clock - current.start_clock).max(0.0))))
    }

    // ----------------------------------------------------------------- stems

    /// Fades one stem (layer) of the playing track to a level over `seconds` (.NET
    /// `stems["combat"].FadeTo`). `false` when nothing plays or there is no such stem.
    pub fn fade_stem_to(&mut self, stem: &str, volume: f32, seconds: f64) -> bool {
        let clock = self.clock;
        let Some(current) = self.current.as_mut() else { return false };
        let Some(i) = current.track.layer_index(stem) else { return false };
        let volume = clean_level(volume);
        current.track.layers[i].volume = volume;
        let v = &mut current.voices[i];
        v.level = v.level.retarget(clock, volume, finite_non_negative(seconds), FadeShape::Linear);
        true
    }

    /// Sets one stem's level now (a fade of 0 seconds).
    pub fn set_stem_volume(&mut self, stem: &str, volume: f32) -> bool {
        self.fade_stem_to(stem, volume, 0.0)
    }

    /// A stem's level as set (the target of a running fade).
    pub fn stem_volume(&self, stem: &str) -> Option<f32> {
        self.now_playing()?.layer(stem).map(|l| l.volume)
    }

    // ----------------------------------------------------------------- ducks

    /// Ducks the music to `depth` (0..1, the multiplier) over `attack` seconds until the handle is
    /// released, then brings it back over `release` seconds. Ducks are counted; the deepest wins.
    pub fn push_duck(&mut self, depth: f32, attack_seconds: f64, release_seconds: f64) -> DuckHandle {
        self.add_duck(depth, attack_seconds, release_seconds, None, None)
    }

    /// The timed duck: down over `attack`, held for `hold`, back over `release` (the hold runs on
    /// the director's clock, so it freezes with an engine pause).
    pub fn duck(&mut self, depth: f32, attack_seconds: f64, hold_seconds: f64, release_seconds: f64) -> DuckHandle {
        let attack = finite_non_negative(attack_seconds);
        let release_at = self.clock + attack + finite_non_negative(hold_seconds);
        self.add_duck(depth, attack, release_seconds, Some(release_at), None)
    }

    fn add_duck(&mut self, depth: f32, attack: f64, release: f64, release_at: Option<f64>, held_by: Option<SoundInstanceId>) -> DuckHandle {
        let handle = DuckHandle(self.next_duck);
        self.next_duck += 1;
        self.ducks.push(Duck {
            info: DuckInfo {
                handle,
                depth: clean_depth(depth),
                attack_seconds: finite_non_negative(attack),
                release_seconds: finite_non_negative(release),
                release_at,
                held_by,
            },
        });
        self.retarget_duck(0.0);
        handle
    }

    /// Releases a duck; `false` when the handle is not active (released already, say).
    pub fn release_duck(&mut self, handle: DuckHandle) -> bool {
        let Some(i) = self.ducks.iter().position(|d| d.info.handle == handle) else { return false };
        let duck = self.ducks.remove(i);
        self.retarget_duck(duck.info.release_seconds);
        true
    }

    /// Releases every duck (the escape hatch for a forgotten handle), each music voice coming
    /// back over the longest release among them.
    pub fn clear_ducks(&mut self) {
        let release = self.ducks.iter().map(|d| d.info.release_seconds).fold(0.0, f64::max);
        self.ducks.clear();
        self.retarget_duck(release);
    }

    /// The active ducks.
    pub fn ducks(&self) -> Vec<DuckInfo> {
        self.ducks.iter().map(|d| d.info.clone()).collect()
    }

    /// Restores a duck read from [`MusicManager::ducks`] (its handle kept, so a developer's own
    /// save can release it later). A timed duck's `release_at` is on THIS director's clock.
    pub fn restore_duck(&mut self, info: DuckInfo) {
        self.ducks.retain(|d| d.info.handle != info.handle);
        self.next_duck = self.next_duck.max(info.handle.0 + 1);
        let info = DuckInfo {
            depth: clean_depth(info.depth),
            attack_seconds: finite_non_negative(info.attack_seconds),
            release_seconds: finite_non_negative(info.release_seconds),
            ..info
        };
        self.ducks.push(Duck { info });
        self.retarget_duck(0.0);
    }

    /// The music's duck multiplier now (1 = not ducked; .NET `MusicDuckMultiplier`).
    pub fn duck_multiplier(&self) -> f32 {
        self.duck_fade.value_at(self.clock)
    }

    fn retarget_duck(&mut self, release_seconds: f64) {
        let target = self.ducks.iter().map(|d| d.info.depth).fold(1.0f32, f32::min);
        if (target - self.duck_fade.to).abs() < 1e-6 {
            return;
        }
        let current = self.duck_fade.value_at(self.clock);
        let duration = if target < current {
            self.ducks.iter().filter(|d| d.info.depth <= target + 1e-6).map(|d| d.info.attack_seconds).fold(0.0, f64::max)
        } else {
            release_seconds
        };
        self.duck_fade = MusicFade::new(current, target, self.clock, duration, FadeShape::Linear);
    }

    // ----------------------------------------------------------------- stingers

    /// Plays a single musical hit (a sound by its loaded name) on its own voice on the MUSIC
    /// bus (turned down by the music slider and by ducks). With `duck_music`, the music ducks to
    /// [`MusicManager::stinger_duck_depth`] while it plays. `false` when it did not play.
    pub fn play_stinger(&mut self, sound: &str, volume: f32, duck_music: bool) -> bool {
        let depth = self.stinger_duck_depth;
        self.play_stinger_on_bus(sound, Bus::Music, volume, duck_music, depth)
    }

    /// Plays a stinger on a chosen bus (a warning that must be heard whatever the music slider
    /// says: [`Bus::Effects`]); with `duck_music` the music ducks to `duck_depth` until it ends.
    pub fn play_stinger_on_bus(&mut self, sound: &str, bus: Bus, volume: f32, duck_music: bool, duck_depth: f32) -> bool {
        // The duck goes on first, so that a stinger on the music bus starts ducked itself.
        let duck = duck_music.then(|| {
            let (attack, release) = (self.stinger_duck_attack_seconds, self.stinger_duck_release_seconds);
            self.add_duck(duck_depth, attack, release, None, None)
        });
        let Some(instance) = self.start_stinger(sound, bus, volume) else {
            if let Some(handle) = duck {
                self.release_duck(handle);
            }
            return false;
        };
        if let Some(handle) = duck {
            if let Some(d) = self.ducks.iter_mut().find(|d| d.info.handle == handle) {
                d.info.held_by = Some(instance);
            }
        }
        true
    }

    /// Plays a stinger and ducks the music until YOU release the returned handle (the game-over
    /// screen). The duck is held even when the sound does not play (a warning is logged): the
    /// moment still wants the music quiet.
    pub fn play_stinger_with_held_duck(&mut self, sound: &str, duck_depth: f32, attack_seconds: f64, release_seconds: f64, bus: Bus, volume: f32) -> DuckHandle {
        let handle = self.push_duck(duck_depth, attack_seconds, release_seconds);
        if self.start_stinger(sound, bus, volume).is_none() {
            logging::warn(&format!("music: the stinger \"{sound}\" did not play; its duck is held anyway"));
        }
        handle
    }

    fn start_stinger(&mut self, sound: &str, bus: Bus, volume: f32) -> Option<SoundInstanceId> {
        let mut out = self.output.clone()?;
        let volume = clean_level(volume);
        let gain = if bus == Bus::Music { volume * self.duck_multiplier() } else { volume };
        let request = SoundPlayRequest { volume: gain, group: bus.group_name().map(str::to_string), ..SoundPlayRequest::default() };
        let instance = out.play(sound, &request)?;
        self.stingers.push(Stinger { instance, bus, volume, last_sent: gain });
        Some(instance)
    }

    // ----------------------------------------------------------------- playlists

    /// Plays a playlist from its next track (its first, from a reset playlist), each track once
    /// (a `One` repeat loops its track), advancing at each track's end. `crossfade_seconds` is
    /// the cross-fade of [`MusicManager::next`] and the fade-in of the first track.
    pub fn play_playlist(&mut self, mut playlist: MusicPlaylist, crossfade_seconds: f64) -> Result<(), EngineError> {
        self.require_output()?;
        let crossfade = finite_non_negative(crossfade_seconds);
        if playlist.skip_next().is_none() {
            return Err(EngineError::invalid("the playlist has no track to play"));
        }
        let index = playlist.current_index().expect("a current track");
        let track = Self::playlist_entry(&playlist, index)?;
        self.cancel_pending_transition();
        crate::engine::push_bounded(&mut self.events, MusicEvent::PlaylistAdvanced { index, key: track.key.clone() });
        self.request(TransitionKind::Crossfade { track, duration: crossfade }, MusicTransitionQuantize::Immediate)?;
        self.playlist = Some(PlaylistState { playlist, crossfade });
        Ok(())
    }

    fn playlist_entry(playlist: &MusicPlaylist, index: usize) -> Result<MusicTrack, EngineError> {
        let mut track = Self::checked(playlist.tracks()[index].clone())?;
        track.looping = playlist.repeat_mode == MusicRepeatMode::One;
        Ok(track)
    }

    /// Skips to the playlist's next track with a cross-fade (.NET `Next`). `false` without a
    /// playlist, or at its end (repeat `None`), when the music stops.
    pub fn next(&mut self, crossfade_seconds: f64) -> bool {
        self.step_playlist(crossfade_seconds, true)
    }

    /// Goes back to the playlist's previous track with a cross-fade.
    pub fn previous(&mut self, crossfade_seconds: f64) -> bool {
        self.step_playlist(crossfade_seconds, false)
    }

    fn step_playlist(&mut self, crossfade_seconds: f64, forward: bool) -> bool {
        let Some(mut state) = self.playlist.take() else { return false };
        let moved = if forward { state.playlist.skip_next().is_some() } else { state.playlist.move_previous().is_some() };
        if !moved {
            crate::engine::push_bounded(&mut self.events, MusicEvent::PlaylistFinished);
            self.request(TransitionKind::Stop { fade_out: finite_non_negative(crossfade_seconds) }, MusicTransitionQuantize::Immediate).ok();
            return false;
        }
        let index = state.playlist.current_index().expect("moved to a track");
        let Ok(track) = Self::playlist_entry(&state.playlist, index) else { return false };
        crate::engine::push_bounded(&mut self.events, MusicEvent::PlaylistAdvanced { index, key: track.key.clone() });
        let ok = self.request(TransitionKind::Crossfade { track, duration: finite_non_negative(crossfade_seconds) }, MusicTransitionQuantize::Immediate).is_ok();
        self.playlist = Some(state);
        ok
    }

    /// The playlist being played.
    pub fn playlist(&self) -> Option<&MusicPlaylist> {
        self.playlist.as_ref().map(|s| &s.playlist)
    }

    /// The cross-fade the playlist was started with ([`MusicManager::play_playlist`]).
    pub fn playlist_crossfade_seconds(&self) -> Option<f64> {
        self.playlist.as_ref().map(|s| s.crossfade)
    }

    /// Stops following the playlist (the music playing carries on to its end).
    pub fn clear_playlist(&mut self) -> Option<MusicPlaylist> {
        self.playlist.take().map(|s| s.playlist)
    }

    // ----------------------------------------------------------------- upkeep

    /// How many fades are running (.NET `ActiveFadeCount`): the playing track's fade and stem
    /// fades, every outgoing track, and the duck.
    pub fn active_fade_count(&self) -> usize {
        let t = self.clock;
        let mut n = self.outgoing.len();
        if let Some(c) = &self.current {
            n += usize::from(!c.fade.is_done(t)) + c.voices.iter().filter(|v| !v.level.is_done(t)).count();
        }
        n + usize::from(!self.duck_fade.is_done(t))
    }

    /// What happened since the last call.
    pub fn take_events(&mut self) -> Vec<MusicEvent> {
        std::mem::take(&mut self.events)
    }

    /// Advances the director by `delta_seconds` (the engine calls it EVERY frame through
    /// [`frame_step`] - also while paused, stopped and waiting for the start action, so ducks
    /// and fades asked for under a pause menu are heard; a Mode B game calls it itself): a
    /// request that waited for the audio to start, queued transitions, natural ends and
    /// playlists, finished fades, ducks, and every voice's gain.
    pub fn update(&mut self, delta_seconds: f64) {
        let delta = finite_non_negative(delta_seconds);
        self.clock += delta;
        self.last_delta = delta;
        let Some(output) = self.output.clone() else { return };
        if output.is_started() {
            if let Some((kind, quantize)) = self.deferred.take() {
                let key = match &kind {
                    TransitionKind::Play { track, .. } | TransitionKind::Crossfade { track, .. } => track.key.clone(),
                    TransitionKind::Stop { .. } => String::new(),
                };
                if let Err(e) = self.request(kind, quantize) {
                    logging::warn(&format!("music: a request made before the audio started failed: {e}"));
                    crate::engine::push_bounded(&mut self.events, MusicEvent::Failed { key, message: e.to_string() });
                }
            }
        }
        self.update_pending();
        self.update_end(&output);
        self.update_outgoing(&output);
        self.update_ducks(&output);
        self.send_gains(&output);
    }

    fn update_pending(&mut self) {
        let Some(mut pending) = self.pending.take() else { return };
        if self.current.as_ref().is_none_or(|c| c.paused.is_some()) {
            // The track it waited on is gone (it ended, or was stopped or paused some other way):
            // there is no boundary left to wait for - go now.
            if let Err(e) = self.execute(pending.kind, 0.0) {
                logging::warn(&format!("music: a queued transition failed: {e}"));
                crate::engine::push_bounded(&mut self.events, MusicEvent::Failed { key: String::new(), message: e.to_string() });
            }
            return;
        }
        let position = self.position().unwrap_or(0.0);
        let looped = position + 1e-6 < pending.last_position;
        let passed = position - pending.target_position > self.transition_lead_seconds;
        // Waiting for the track's END (its loop point) and the track looped: that boundary went
        // by between two updates (a long frame) - go now, not at the next pass's boundary.
        let end_passed = looped && self.current.as_ref().and_then(|c| c.track.duration_seconds).is_some_and(|d| d > 0.0 && pending.target_position >= d - 1e-6);
        if end_passed {
            if let Err(e) = self.execute(pending.kind, 0.0) {
                logging::warn(&format!("music: a queued transition failed: {e}"));
                crate::engine::push_bounded(&mut self.events, MusicEvent::Failed { key: String::new(), message: e.to_string() });
            }
            return;
        }
        if looped || passed {
            // The track looped or was moved back, or the boundary went by while the director was
            // not running (an engine pause): find the next one from here.
            if let Some(c) = self.current.as_ref() {
                pending.target_position = Self::boundary(&c.track, position, pending.quantize);
            }
        }
        pending.last_position = position;
        let wait = pending.target_position - position;
        if wait <= self.transition_lead_seconds {
            let key = match &pending.kind {
                TransitionKind::Play { track, .. } | TransitionKind::Crossfade { track, .. } => Some(track.key.clone()),
                TransitionKind::Stop { .. } => None,
            };
            if let Err(e) = self.execute(pending.kind, wait) {
                logging::warn(&format!("music: a queued transition failed: {e}"));
                crate::engine::push_bounded(&mut self.events, MusicEvent::Failed { key: key.unwrap_or_default(), message: e.to_string() });
            }
        } else {
            self.pending = Some(pending);
        }
    }

    fn update_end(&mut self, output: &SharedSoundOutput) {
        let ended = self.current.as_ref().is_some_and(|c| {
            c.paused.is_none() && self.clock >= c.start_clock && c.voices.iter().filter_map(|v| v.instance).all(|i| !output.is_playing(i))
        });
        if !ended {
            return;
        }
        let old = self.current.take().expect("checked");
        crate::engine::push_bounded(&mut self.events, MusicEvent::Ended { key: old.track.key.clone() });
        let Some(mut state) = self.playlist.take() else { return };
        if state.playlist.move_next().is_none() {
            crate::engine::push_bounded(&mut self.events, MusicEvent::PlaylistFinished);
            self.playlist = Some(state);
            return;
        }
        let index = state.playlist.current_index().expect("moved to a track");
        if let Ok(track) = Self::playlist_entry(&state.playlist, index) {
            crate::engine::push_bounded(&mut self.events, MusicEvent::PlaylistAdvanced { index, key: track.key.clone() });
            if let Err(e) = self.execute(TransitionKind::Play { track: track.clone(), fade_in: 0.0 }, 0.0) {
                crate::engine::push_bounded(&mut self.events, MusicEvent::Failed { key: track.key, message: e.to_string() });
            }
        }
        self.playlist = Some(state);
    }

    fn update_outgoing(&mut self, output: &SharedSoundOutput) {
        let clock = self.clock;
        let mut out = output.clone();
        self.outgoing.retain(|p| {
            if p.fade.is_done(clock) {
                for v in &p.voices {
                    if let Some(i) = v.instance {
                        out.stop(i, None, 0.0);
                    }
                }
                false
            } else {
                true
            }
        });
    }

    fn update_ducks(&mut self, output: &SharedSoundOutput) {
        let clock = self.clock;
        let mut release = None::<f64>;
        let stingers_playing: Vec<SoundInstanceId> = self.stingers.iter().map(|s| s.instance).filter(|i| output.is_playing(*i)).collect();
        self.ducks.retain(|d| {
            let timed_out = d.info.release_at.is_some_and(|t| clock >= t);
            let stinger_over = d.info.held_by.is_some_and(|i| !stingers_playing.contains(&i));
            if timed_out || stinger_over {
                release = Some(release.unwrap_or(0.0).max(d.info.release_seconds));
                false
            } else {
                true
            }
        });
        if let Some(r) = release {
            self.retarget_duck(r);
        }
        self.stingers.retain(|s| stingers_playing.contains(&s.instance));
    }

    fn send_gains(&mut self, output: &SharedSoundOutput) {
        let t = self.clock;
        let duck = self.duck_fade.value_at(t);
        let ramp = self.last_delta;
        let mut out = output.clone();
        let mut send = |track: &MusicTrack, fade: &MusicFade, voices: &mut [Voice]| {
            for v in voices.iter_mut() {
                let Some(i) = v.instance else { continue };
                let gain = clean_level(track.volume) * clean_level(v.level.value_at(t)) * fade.value_at(t) * duck;
                if v.last_sent.is_none_or(|last| (last - gain).abs() > 1e-4) {
                    out.set_volume(i, gain, ramp, None);
                    v.last_sent = Some(gain);
                }
            }
        };
        if let Some(c) = self.current.as_mut().filter(|c| c.paused.is_none()) {
            send(&c.track, &c.fade, &mut c.voices);
        }
        for p in &mut self.outgoing {
            send(&p.track, &p.fade, &mut p.voices);
        }
        for s in &mut self.stingers {
            if s.bus == Bus::Music {
                let gain = s.volume * duck;
                if (gain - s.last_sent).abs() > 1e-4 {
                    out.set_volume(s.instance, gain, ramp, None);
                    s.last_sent = gain;
                }
            }
        }
    }
}

/// Per-frame upkeep of the director: [`MusicManager::update`] with the frame's
/// delta - queued transitions, natural ends and playlists, fades, ducks, gains.
pub fn frame_step(m: &mut Managers, ctx: &CycleContext) {
    m.music.update(ctx.delta_seconds);
}

#[cfg(test)]
mod tests;
