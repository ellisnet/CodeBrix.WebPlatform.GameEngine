//! Buses and the mixer: [`Bus`] (master, music, effects and the game's own) and [`AudioMixer`]
//! (the sliders a settings screen expects).
//!
//! A bus is a GROUP of the sound output (the audio crate's mixing groups): the music bus is the
//! group `"music"`, the effects bus the group `"effects"`, a game's own bus the group of its
//! name, and the master bus is the output's master volume. A sound's audible gain is its own
//! volume x its bus x the master, as in .NET; changing a bus reaches everything already playing
//! on it.

use std::fmt;

/// The group name of the music bus.
pub const MUSIC_GROUP: &str = "music";

/// The group name of the effects bus.
pub const EFFECTS_GROUP: &str = "effects";

/// A mixing bus (the .NET `AudioBus`, with the game's own buses added).
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Bus {
    /// The master volume (everything).
    Master,
    /// Music: everything the music director plays (group `"music"`).
    Music,
    /// Sound effects (group `"effects"`; .NET `AudioBus.Sfx`). The default bus of a sound effect.
    #[default]
    Effects,
    /// A bus of the game's own (the group of that name). Not in .NET.
    Custom(String),
}

impl Bus {
    /// The output group this bus is, or `None` for the master.
    pub fn group_name(&self) -> Option<&str> {
        match self {
            Bus::Master => None,
            Bus::Music => Some(MUSIC_GROUP),
            Bus::Effects => Some(EFFECTS_GROUP),
            Bus::Custom(name) => Some(name.as_str()),
        }
    }

    /// The bus of a group name: `"music"` and `"effects"` are the built-in buses, any other name
    /// a custom one, and `None` the master.
    pub fn from_group_name(name: Option<&str>) -> Bus {
        match name {
            None => Bus::Master,
            Some(MUSIC_GROUP) => Bus::Music,
            Some(EFFECTS_GROUP) => Bus::Effects,
            Some(other) => Bus::Custom(other.to_string()),
        }
    }

    /// A custom bus by name.
    pub fn custom(name: impl Into<String>) -> Bus {
        Bus::Custom(name.into())
    }
}

impl fmt::Display for Bus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Bus::Master => write!(f, "master"),
            other => write!(f, "{}", other.group_name().unwrap_or("master")),
        }
    }
}

/// The volume and mute of one custom bus.
#[derive(Clone, Debug, PartialEq)]
pub struct BusSetting {
    /// The bus's group name.
    pub name: String,
    /// Its volume (0..1, more than 1 amplifies).
    pub volume: f32,
    /// Whether it is muted.
    pub muted: bool,
}

/// The mixer: the master, music and effects sliders (the .NET `AudioMixer` names), every
/// custom bus, and the mutes. All volumes default to 1 and nothing is muted, so a game that never
/// touches the mixer sounds exactly as its sounds were made.
///
/// Plain data: the sound facade ([`super::AudioManager`]) applies it to the output when it is
/// changed through the manager (`set_bus_volume`, `set_mixer`).
#[derive(Clone, Debug, PartialEq)]
pub struct AudioMixer {
    /// The master volume.
    pub master_volume: f32,
    /// The music bus volume (the player's music slider).
    pub music_volume: f32,
    /// The effects bus volume (.NET `SfxVolume`).
    pub sfx_volume: f32,
    /// Whether the master is muted.
    pub master_muted: bool,
    /// Whether the music bus is muted.
    pub music_muted: bool,
    /// Whether the effects bus is muted.
    pub sfx_muted: bool,
    /// The game's own buses, in the order they were first set.
    pub custom: Vec<BusSetting>,
}

impl Default for AudioMixer {
    fn default() -> Self {
        AudioMixer {
            master_volume: 1.0,
            music_volume: 1.0,
            sfx_volume: 1.0,
            master_muted: false,
            music_muted: false,
            sfx_muted: false,
            custom: Vec::new(),
        }
    }
}

/// A volume made usable: NaN and negative values become 0.
pub(crate) fn clean_volume(volume: f32) -> f32 {
    if volume.is_nan() || volume < 0.0 {
        0.0
    } else if volume.is_infinite() {
        1.0
    } else {
        volume
    }
}

impl AudioMixer {
    /// A bus's volume (1 for a custom bus never set).
    pub fn volume(&self, bus: &Bus) -> f32 {
        match bus {
            Bus::Master => self.master_volume,
            Bus::Music => self.music_volume,
            Bus::Effects => self.sfx_volume,
            Bus::Custom(name) => self.custom.iter().find(|b| &b.name == name).map_or(1.0, |b| b.volume),
        }
    }

    /// Sets a bus's volume (NaN and negative become 0).
    pub fn set_volume(&mut self, bus: &Bus, volume: f32) {
        let volume = clean_volume(volume);
        match bus {
            Bus::Master => self.master_volume = volume,
            Bus::Music => self.music_volume = volume,
            Bus::Effects => self.sfx_volume = volume,
            Bus::Custom(name) => self.custom_entry(name).volume = volume,
        }
    }

    /// Whether a bus is muted.
    pub fn is_muted(&self, bus: &Bus) -> bool {
        match bus {
            Bus::Master => self.master_muted,
            Bus::Music => self.music_muted,
            Bus::Effects => self.sfx_muted,
            Bus::Custom(name) => self.custom.iter().find(|b| &b.name == name).is_some_and(|b| b.muted),
        }
    }

    /// Mutes or unmutes a bus.
    pub fn set_muted(&mut self, bus: &Bus, muted: bool) {
        match bus {
            Bus::Master => self.master_muted = muted,
            Bus::Music => self.music_muted = muted,
            Bus::Effects => self.sfx_muted = muted,
            Bus::Custom(name) => self.custom_entry(name).muted = muted,
        }
    }

    /// The gain a sound on `bus` at `volume` is heard at: its volume x its bus x the master, 0 when
    /// either is muted.
    pub fn heard_gain(&self, bus: &Bus, volume: f32) -> f32 {
        if self.master_muted || self.is_muted(bus) {
            return 0.0;
        }
        let bus_volume = if *bus == Bus::Master { 1.0 } else { self.volume(bus) };
        clean_volume(volume) * bus_volume * self.master_volume
    }

    /// Every bus this mixer knows, the built-in ones first.
    pub fn buses(&self) -> Vec<Bus> {
        let mut all = vec![Bus::Master, Bus::Music, Bus::Effects];
        all.extend(self.custom.iter().map(|b| Bus::Custom(b.name.clone())));
        all
    }

    fn custom_entry(&mut self, name: &str) -> &mut BusSetting {
        if let Some(i) = self.custom.iter().position(|b| b.name == name) {
            &mut self.custom[i]
        } else {
            self.custom.push(BusSetting { name: name.to_string(), volume: 1.0, muted: false });
            self.custom.last_mut().expect("just pushed")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buses_are_groups() {
        assert_eq!(Bus::Master.group_name(), None);
        assert_eq!(Bus::Music.group_name(), Some("music"));
        assert_eq!(Bus::Effects.group_name(), Some("effects"));
        assert_eq!(Bus::custom("voice").group_name(), Some("voice"));
        for bus in [Bus::Master, Bus::Music, Bus::Effects, Bus::custom("ui")] {
            assert_eq!(Bus::from_group_name(bus.group_name()), bus);
        }
        assert_eq!(Bus::default(), Bus::Effects);
        assert_eq!(Bus::Master.to_string(), "master");
        assert_eq!(Bus::custom("ui").to_string(), "ui");
    }

    #[test]
    fn the_mixer_defaults_to_unity() {
        let m = AudioMixer::default();
        for bus in m.buses() {
            assert_eq!(m.volume(&bus), 1.0);
            assert!(!m.is_muted(&bus));
        }
        assert_eq!(m.volume(&Bus::custom("never")), 1.0);
        assert_eq!(m.heard_gain(&Bus::Effects, 0.5), 0.5);
    }

    #[test]
    fn heard_gain_multiplies_and_mutes() {
        let mut m = AudioMixer::default();
        m.set_volume(&Bus::Master, 0.5);
        m.set_volume(&Bus::Music, 0.5);
        assert_eq!(m.heard_gain(&Bus::Music, 0.8), 0.2);
        assert_eq!(m.heard_gain(&Bus::Master, 0.8), 0.4);
        m.set_muted(&Bus::Music, true);
        assert_eq!(m.heard_gain(&Bus::Music, 0.8), 0.0);
        assert_eq!(m.heard_gain(&Bus::Effects, 1.0), 0.5);
        m.set_muted(&Bus::Master, true);
        assert_eq!(m.heard_gain(&Bus::Effects, 1.0), 0.0);
    }

    #[test]
    fn bad_volumes_are_cleaned() {
        let mut m = AudioMixer::default();
        m.set_volume(&Bus::Effects, f32::NAN);
        assert_eq!(m.sfx_volume, 0.0);
        m.set_volume(&Bus::Effects, -2.0);
        assert_eq!(m.sfx_volume, 0.0);
        m.set_volume(&Bus::Effects, f32::INFINITY);
        assert_eq!(m.sfx_volume, 1.0);
        m.set_volume(&Bus::Effects, 1.5);
        assert_eq!(m.sfx_volume, 1.5);
    }

    #[test]
    fn custom_buses_are_kept_in_order() {
        let mut m = AudioMixer::default();
        m.set_volume(&Bus::custom("b"), 0.2);
        m.set_muted(&Bus::custom("a"), true);
        m.set_volume(&Bus::custom("b"), 0.3);
        assert_eq!(m.custom.len(), 2);
        assert_eq!(m.custom[0].name, "b");
        assert_eq!(m.volume(&Bus::custom("b")), 0.3);
        assert!(m.is_muted(&Bus::custom("a")));
        assert_eq!(m.buses().len(), 5);
    }
}
