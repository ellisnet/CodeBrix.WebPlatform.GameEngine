//! Sound effects and buses: the facade over the sound seam ([`output::SoundOutput`]) - sounds
//! by key, play with volume / pan / priority, the voice pool as the copy limit, and the buses
//! (master, music, effects and the game's own) as groups.
//!
//! [`AudioManager`] (`engine.managers.audio`) is the web engine's counterpart of the .NET
//! `AudioResourceManager.TryPlaySfx` + `SfxVoicePool` + `AudioMixer` trio:
//!
//! ```
//! use codebrix_gameengine::audio::{AudioManager, Bus, RecordingSoundOutput, SharedSoundOutput};
//!
//! let recording = RecordingSoundOutput::new();       // the browser bridge in a real game
//! recording.add_sound("laser.ogg", Some(0.4));
//! let mut audio = AudioManager::default();
//! audio.set_output(SharedSoundOutput::new(recording.clone()));
//! audio.register_sound("laser", "laser.ogg");
//! assert!(audio.try_play_sfx("laser", 0.8, -0.2, 0));
//! audio.set_bus_volume(&Bus::Effects, 0.5);          // the effects slider
//! ```
//!
//! THE OUTPUT IS HELD. The engine calls [`frame_step`] with no output, so the manager holds a
//! [`SharedSoundOutput`] the browser bridge (or a test) hands it with
//! [`AudioManager::set_output`]; the music director holds the same one. Without an output (or
//! before sound has started at the start action) nothing plays and the play calls answer
//! `false` / `None`.
//!
//! WHAT A KEY IS. A key names a [`SoundEffect`]: the name the sound was LOADED under in the
//! audio engine (the browser bridge loads the bytes), a volume, a bus and an optional copy
//! limit. The engine never loads or fetches a sound itself.
//!
//! THE VOICE POOL. At most [`AudioManager::max_voices`] effects (32, the .NET pool's size) play
//! at once, and at most `max_copies` of one key; when a play would go over, the
//! [`CullPolicy`] decides (.NET `SfxVoicePool.CullPolicy`): steal the oldest voice (default),
//! steal the lowest-priority voice unless every playing voice outranks the new one, or drop the
//! new play. A stolen voice is stopped with the audio crate's de-click fade.
//!
//! PAUSE. An engine pause does not pause sound in the web engine (the browser keeps playing what
//! is playing; a game that wants silence pauses the audio engine or ducks its music). Short
//! effects ring out, as .NET's play-and-forget clips do.
//!
//! [`stream`] models the request loop of a streamed track for the browser module's stream
//! helper; [`RecordingSoundOutput`] is the test double. Frozen: [`frame_step`].

pub mod output;

mod bus;
mod recording;
mod shared;
pub mod stream;

pub use bus::{AudioMixer, Bus, BusSetting, EFFECTS_GROUP, MUSIC_GROUP};
pub use recording::{RecordedInstance, RecordedKind, RecordingSoundOutput, SoundCall};
pub use shared::SharedSoundOutput;

use std::collections::BTreeMap;
use std::fmt;

use self::bus::clean_volume;
use self::output::{SoundOutput, SoundPlayRequest};
use crate::engine::{CycleContext, Managers};
use crate::error::EngineError;
use crate::ids::SoundInstanceId;

/// The size of the .NET engine's shared voice pool, the default of [`AudioManager::max_voices`].
pub const DEFAULT_MAX_VOICES: usize = 32;

/// What a key plays.
#[derive(Clone, Debug, PartialEq)]
pub struct SoundEffect {
    /// The name the sound was loaded under in the audio engine.
    pub name: String,
    /// The effect's own volume (multiplied with the volume of each play; default 1).
    pub volume: f32,
    /// The bus it plays on (default [`Bus::Effects`]).
    pub bus: Bus,
    /// At most this many copies of this key at once (`None`: only the pool's limit).
    pub max_copies: Option<u32>,
}

impl SoundEffect {
    /// An effect of a loaded sound's name, at volume 1 on the effects bus, no copy limit.
    pub fn new(name: impl Into<String>) -> SoundEffect {
        SoundEffect { name: name.into(), volume: 1.0, bus: Bus::Effects, max_copies: None }
    }

    /// The same effect on another bus.
    pub fn on_bus(mut self, bus: Bus) -> SoundEffect {
        self.bus = bus;
        self
    }

    /// The same effect at another volume.
    pub fn with_volume(mut self, volume: f32) -> SoundEffect {
        self.volume = volume;
        self
    }

    /// The same effect with a copy limit.
    pub fn with_max_copies(mut self, max_copies: u32) -> SoundEffect {
        self.max_copies = Some(max_copies);
        self
    }
}

/// What happens when a play would go over the voice pool or a key's copy limit (.NET
/// `SfxVoicePool.CullPolicy`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CullPolicy {
    /// Steal the longest-playing voice (default).
    #[default]
    CullOldest,
    /// Steal the lowest-priority voice (the oldest on a tie), unless every playing voice
    /// outranks the new play (higher wins).
    CullLowestPriority,
    /// Drop the new play.
    RejectNew,
}

/// One playing effect of the pool.
#[derive(Clone, Debug, PartialEq)]
pub struct SfxVoice {
    /// The output's instance.
    pub instance: SoundInstanceId,
    /// The key it was played by.
    pub key: String,
    /// Its priority.
    pub priority: i32,
    /// The output time it was started at.
    pub started_at: f64,
    /// The order it was started in (larger = newer).
    pub sequence: u64,
    /// What it was played with (a developer's own save replays a voice with these options, its
    /// `offset_seconds` moved on by the time it has played).
    pub options: SfxPlayOptions,
}

/// How to play an effect ([`AudioManager::play_sfx`]); the defaults are a plain play now.
#[derive(Clone, Debug, PartialEq)]
pub struct SfxPlayOptions {
    /// The volume of this play (x the effect's own; default 1).
    pub volume: f32,
    /// The pan, -1 (left) .. 1 (right) (default 0).
    pub pan: f32,
    /// The priority (higher wins a voice; default 0).
    pub priority: i32,
    /// Whether it loops (default false; a looping effect holds its voice until stopped).
    pub looping: bool,
    /// The output time it starts at (`None`: now).
    pub at: Option<f64>,
    /// Another bus for this play only.
    pub bus: Option<Bus>,
    /// Where in the sound it starts, in seconds.
    pub offset_seconds: f64,
    /// A fade-in length in seconds.
    pub fade_in_seconds: f64,
}

impl Default for SfxPlayOptions {
    fn default() -> Self {
        SfxPlayOptions {
            volume: 1.0,
            pan: 0.0,
            priority: 0,
            looping: false,
            at: None,
            bus: None,
            offset_seconds: 0.0,
            fade_in_seconds: 0.0,
        }
    }
}

/// What the sound facade reports (drained with [`AudioManager::take_events`]).
#[derive(Clone, Debug, PartialEq)]
pub enum AudioEvent {
    /// A voice was stolen for a new play.
    Culled {
        /// The stolen voice's key.
        key: String,
        /// The stolen voice's instance.
        instance: SoundInstanceId,
    },
    /// A play was dropped by the pool (the policy or every voice outranking it).
    Rejected {
        /// The key.
        key: String,
    },
    /// A key no effect is registered under, or a sound the output does not have.
    Missing {
        /// The key.
        key: String,
    },
}

/// The sound-effect facade and buses of the engine (`Managers::audio`; see the module
/// documentation).
pub struct AudioManager {
    output: Option<SharedSoundOutput>,
    sounds: BTreeMap<String, SoundEffect>,
    voices: Vec<SfxVoice>,
    max_voices: usize,
    /// What happens when the pool or a key's copy limit is full.
    pub cull_policy: CullPolicy,
    mixer: AudioMixer,
    sequence: u64,
    events: Vec<AudioEvent>,
}

impl Default for AudioManager {
    fn default() -> Self {
        AudioManager {
            output: None,
            sounds: BTreeMap::new(),
            voices: Vec::new(),
            max_voices: DEFAULT_MAX_VOICES,
            cull_policy: CullPolicy::default(),
            mixer: AudioMixer::default(),
            sequence: 0,
            events: Vec::new(),
        }
    }
}

impl fmt::Debug for AudioManager {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AudioManager")
            .field("has_output", &self.output.is_some())
            .field("sounds", &self.sounds.len())
            .field("voices", &self.voices.len())
            .field("max_voices", &self.max_voices)
            .field("cull_policy", &self.cull_policy)
            .field("mixer", &self.mixer)
            .finish()
    }
}

impl AudioManager {
    /// Hands the manager the output it plays through, and applies the mixer to it (every bus
    /// volume and mute), so a mixer set before sound existed is heard.
    pub fn set_output(&mut self, output: SharedSoundOutput) {
        self.output = Some(output);
        self.voices.clear();
        self.apply_mixer();
    }

    /// The output, when one was handed over.
    pub fn output(&self) -> Option<&SharedSoundOutput> {
        self.output.as_ref()
    }

    /// Lets go of the output (the voices are forgotten, not stopped).
    pub fn clear_output(&mut self) {
        self.output = None;
        self.voices.clear();
    }

    /// Registers a key for a loaded sound's name (volume 1, effects bus, no copy limit),
    /// replacing what the key named before.
    pub fn register_sound(&mut self, key: &str, name: &str) {
        self.sounds.insert(key.to_string(), SoundEffect::new(name));
    }

    /// Registers a key for an effect, replacing what the key named before. An empty key is
    /// refused.
    pub fn register_sound_with(&mut self, key: &str, effect: SoundEffect) -> Result<(), EngineError> {
        if key.is_empty() {
            return Err(EngineError::invalid("a sound key must not be empty"));
        }
        if effect.name.is_empty() {
            return Err(EngineError::invalid(format!("the sound name of key \"{key}\" must not be empty")));
        }
        self.sounds.insert(key.to_string(), effect);
        Ok(())
    }

    /// Removes a key (playing copies carry on).
    pub fn unregister_sound(&mut self, key: &str) -> Option<SoundEffect> {
        self.sounds.remove(key)
    }

    /// The effect a key names.
    pub fn sound(&self, key: &str) -> Option<&SoundEffect> {
        self.sounds.get(key)
    }

    /// Every key, sorted.
    pub fn sound_keys(&self) -> Vec<String> {
        self.sounds.keys().cloned().collect()
    }

    /// The pool's size (default 32).
    pub fn max_voices(&self) -> usize {
        self.max_voices
    }

    /// Sets the pool's size (at least 1). Voices over a smaller size keep playing; new plays
    /// meet the new size.
    pub fn set_max_voices(&mut self, max_voices: usize) {
        self.max_voices = max_voices.max(1);
    }

    /// The .NET call: plays a key's effect through the pool with a volume, pan and priority.
    /// `false` when it did not play (no output, sound not started, unknown key, refused by the
    /// pool, or the output does not have the sound).
    pub fn try_play_sfx(&mut self, key: &str, volume: f32, pan: f32, priority: i32) -> bool {
        self.play_sfx(key, &SfxPlayOptions { volume, pan, priority, ..SfxPlayOptions::default() }).is_some()
    }

    /// Plays a key's effect through the pool with every option; the instance, or `None` when it
    /// did not play (see [`AudioManager::try_play_sfx`]).
    pub fn play_sfx(&mut self, key: &str, options: &SfxPlayOptions) -> Option<SoundInstanceId> {
        let output = self.output.clone()?;
        if !output.is_started() {
            return None;
        }
        let Some(effect) = self.sounds.get(key).cloned() else {
            crate::engine::push_bounded(&mut self.events, AudioEvent::Missing { key: key.to_string() });
            crate::logging::warn_once(&format!("sfx-missing:{key}"), &format!("no sound effect is registered under the key \"{key}\""));
            return None;
        };
        self.sweep_with(&output);
        // The key's own copy limit first, then the pool's.
        if let Some(limit) = effect.max_copies {
            let copies = self.voices.iter().filter(|v| v.key == key).count();
            if copies >= limit.max(1) as usize && !self.make_room(&output, key, Some(key), options.priority) {
                return None;
            }
        }
        if self.voices.len() >= self.max_voices && !self.make_room(&output, key, None, options.priority) {
            return None;
        }
        let bus = options.bus.clone().unwrap_or_else(|| effect.bus.clone());
        let request = SoundPlayRequest {
            volume: clean_volume(effect.volume) * clean_volume(options.volume),
            pan: if options.pan.is_nan() { 0.0 } else { options.pan.clamp(-1.0, 1.0) },
            group: bus.group_name().map(str::to_string),
            looping: options.looping,
            at: options.at.filter(|t| t.is_finite()),
            fade_in_seconds: finite_non_negative(options.fade_in_seconds),
            offset_seconds: finite_non_negative(options.offset_seconds),
            priority: options.priority,
        };
        let mut out = output.clone();
        let Some(instance) = out.play(&effect.name, &request) else {
            crate::engine::push_bounded(&mut self.events, AudioEvent::Missing { key: key.to_string() });
            crate::logging::warn_once(
                &format!("sfx-not-loaded:{}", effect.name),
                &format!("the sound \"{}\" (key \"{key}\") is not loaded in the audio engine", effect.name),
            );
            return None;
        };
        self.sequence += 1;
        self.voices.push(SfxVoice {
            instance,
            key: key.to_string(),
            priority: options.priority,
            started_at: request.at.unwrap_or_else(|| output.now()),
            sequence: self.sequence,
            options: options.clone(),
        });
        Some(instance)
    }

    /// Frees one voice for a new play: among every voice (`only_key: None`) or the voices of
    /// one key. `false` when the policy refuses.
    fn make_room(&mut self, output: &SharedSoundOutput, key: &str, only_key: Option<&str>, priority: i32) -> bool {
        let candidates = self.voices.iter().enumerate().filter(|(_, v)| only_key.is_none_or(|k| v.key == k));
        let victim = match self.cull_policy {
            CullPolicy::RejectNew => None,
            CullPolicy::CullOldest => candidates.min_by_key(|(_, v)| v.sequence).map(|(i, _)| i),
            CullPolicy::CullLowestPriority => candidates
                .min_by_key(|(_, v)| (v.priority, v.sequence))
                .filter(|(_, v)| v.priority <= priority)
                .map(|(i, _)| i),
        };
        match victim {
            Some(i) => {
                let voice = self.voices.remove(i);
                output.clone().stop(voice.instance, None, 0.0);
                crate::logging::log(crate::logging::LogLevel::Debug, &format!("sound effect \"{}\" culled for \"{key}\"", voice.key));
                crate::engine::push_bounded(&mut self.events, AudioEvent::Culled { key: voice.key, instance: voice.instance });
                true
            }
            None => {
                crate::logging::log(crate::logging::LogLevel::Debug, &format!("sound effect \"{key}\" dropped: the pool is full"));
                crate::engine::push_bounded(&mut self.events, AudioEvent::Rejected { key: key.to_string() });
                false
            }
        }
    }

    /// Stops one effect (with a fade-out in seconds; 0 = the de-click fade only). `false` when it
    /// is not one of the pool's voices.
    pub fn stop_sfx(&mut self, instance: SoundInstanceId, fade_seconds: f64) -> bool {
        let Some(i) = self.voices.iter().position(|v| v.instance == instance) else {
            return false;
        };
        self.voices.remove(i);
        if let Some(output) = self.output.clone() {
            let mut out = output;
            out.stop(instance, None, finite_non_negative(fade_seconds));
        }
        true
    }

    /// Stops every effect of the pool; how many were stopped.
    pub fn stop_all_sfx(&mut self) -> usize {
        let voices = std::mem::take(&mut self.voices);
        if let Some(output) = self.output.clone() {
            let mut out = output;
            for v in &voices {
                out.stop(v.instance, None, 0.0);
            }
        }
        voices.len()
    }

    /// The pool's voices (as of the last sweep: [`frame_step`] or a play).
    pub fn active_voices(&self) -> &[SfxVoice] {
        &self.voices
    }

    /// How many copies of a key are in the pool.
    pub fn copies_of(&self, key: &str) -> usize {
        self.voices.iter().filter(|v| v.key == key).count()
    }

    /// Drops the voices the output says have ended.
    pub fn sweep(&mut self) {
        if let Some(output) = self.output.clone() {
            self.sweep_with(&output);
        }
    }

    fn sweep_with(&mut self, output: &SharedSoundOutput) {
        self.voices.retain(|v| output.is_playing(v.instance));
    }

    /// The mixer (every bus volume and mute).
    pub fn mixer(&self) -> &AudioMixer {
        &self.mixer
    }

    /// Replaces the whole mixer and applies it to the output.
    pub fn set_mixer(&mut self, mixer: AudioMixer) {
        self.mixer = mixer;
        self.apply_mixer();
    }

    /// A bus's volume.
    pub fn bus_volume(&self, bus: &Bus) -> f32 {
        self.mixer.volume(bus)
    }

    /// Sets a bus's volume now (the audio crate's de-click ramp only).
    pub fn set_bus_volume(&mut self, bus: &Bus, volume: f32) {
        self.fade_bus(bus, volume, 0.0);
    }

    /// Fades a bus's volume over `seconds`.
    pub fn fade_bus(&mut self, bus: &Bus, volume: f32, seconds: f64) {
        self.mixer.set_volume(bus, volume);
        self.send_bus(bus, finite_non_negative(seconds));
    }

    /// Whether a bus is muted.
    pub fn is_bus_muted(&self, bus: &Bus) -> bool {
        self.mixer.is_muted(bus)
    }

    /// Mutes or unmutes a bus. Muting the master sends a master volume of 0 (the seam has no
    /// master mute); unmuting sends the master volume again.
    pub fn set_bus_muted(&mut self, bus: &Bus, muted: bool) {
        self.mixer.set_muted(bus, muted);
        let Some(output) = self.output.clone() else { return };
        let mut out = output;
        match bus.group_name() {
            Some(group) => out.set_group_muted(group, muted),
            None => out.set_master_volume(self.master_gain(), 0.0),
        }
    }

    /// The gain a sound on `bus` at `volume` is heard at (volume x bus x master; 0 when muted).
    pub fn heard_gain(&self, bus: &Bus, volume: f32) -> f32 {
        self.mixer.heard_gain(bus, volume)
    }

    /// Sends the whole mixer to the output again (every bus volume and mute).
    pub fn apply_mixer(&mut self) {
        let Some(output) = self.output.clone() else { return };
        let mut out = output;
        out.set_master_volume(self.master_gain(), 0.0);
        for bus in self.mixer.buses() {
            if let Some(group) = bus.group_name() {
                out.set_group_volume(group, self.mixer.volume(&bus), 0.0, None);
                out.set_group_muted(group, self.mixer.is_muted(&bus));
            }
        }
    }

    fn master_gain(&self) -> f32 {
        if self.mixer.master_muted {
            0.0
        } else {
            self.mixer.master_volume
        }
    }

    fn send_bus(&mut self, bus: &Bus, ramp: f64) {
        let Some(output) = self.output.clone() else { return };
        let mut out = output;
        match bus.group_name() {
            Some(group) => out.set_group_volume(group, self.mixer.volume(bus), ramp, None),
            None => out.set_master_volume(self.master_gain(), ramp),
        }
    }

    /// What happened since the last call (culls, drops, missing keys).
    pub fn take_events(&mut self) -> Vec<AudioEvent> {
        std::mem::take(&mut self.events)
    }
}

pub(crate) fn finite_non_negative(seconds: f64) -> f64 {
    if seconds.is_finite() && seconds > 0.0 {
        seconds
    } else {
        0.0
    }
}

/// Per-frame upkeep of the sound facade: drops the voices that have ended.
pub fn frame_step(m: &mut Managers, ctx: &CycleContext) {
    let _ = ctx;
    m.audio.sweep();
}

#[cfg(test)]
mod tests;
