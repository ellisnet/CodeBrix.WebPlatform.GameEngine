//! What the music director plays: [`MusicTrack`] (one piece, of one or more layers) and
//! [`MusicStemSet`] (several recordings of one piece played in lock, faded in and out).
//!
//! A track is a plain DESCRIPTION: what to play (streams or loaded sounds by the name the game
//! opened or loaded them under in the audio engine), its volume, whether it loops, its grid. The
//! director keeps the one playing and every transport call goes through the director (.NET: "a
//! track is a HANDLE, not a transport").

use super::timeline::MusicTimeline;

/// Where a layer's sound comes from.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum MusicSource {
    /// A stream the game opened under this name (long linear music: the usual choice; its bytes
    /// come through the game's stream helper).
    Stream(String),
    /// A sound loaded (decoded whole) under this name (a short loop).
    Sound(String),
}

impl MusicSource {
    /// The name.
    pub fn name(&self) -> &str {
        match self {
            MusicSource::Stream(n) | MusicSource::Sound(n) => n,
        }
    }
}

/// One layer of a track: a whole piece, or one stem of a stem set.
#[derive(Clone, Debug, PartialEq)]
pub struct MusicLayer {
    /// The layer's name (a stem's name; a plain track's single layer is named after the track).
    pub name: String,
    /// What it plays.
    pub source: MusicSource,
    /// Its volume (a stem's level, faded by `MusicManager::fade_stem_to`).
    pub volume: f32,
}

/// One piece of music: one layer, or several played in lock (stems).
#[derive(Clone, Debug, PartialEq)]
pub struct MusicTrack {
    /// The track's key (its name in events and logs).
    pub key: String,
    /// The layers (at least one).
    pub layers: Vec<MusicLayer>,
    /// The track's volume (default 1).
    pub volume: f32,
    /// Whether it loops (default true: game music usually does; a playlist plays its entries
    /// once each).
    pub looping: bool,
    /// The beat and bar grid for quantised transitions and the markers (`None`: a Beat or Bar
    /// transition happens at once, and says so in the log).
    pub timeline: Option<MusicTimeline>,
    /// The track's length in seconds, when the game knows it (used for the position before the
    /// output reports one, and for loops).
    pub duration_seconds: Option<f64>,
}

impl MusicTrack {
    /// A track over one stream.
    pub fn stream(key: impl Into<String>, stream_name: impl Into<String>) -> MusicTrack {
        MusicTrack::single(key.into(), MusicSource::Stream(stream_name.into()))
    }

    /// A track over one loaded sound.
    pub fn sound(key: impl Into<String>, sound_name: impl Into<String>) -> MusicTrack {
        MusicTrack::single(key.into(), MusicSource::Sound(sound_name.into()))
    }

    fn single(key: String, source: MusicSource) -> MusicTrack {
        MusicTrack {
            layers: vec![MusicLayer { name: key.clone(), source, volume: 1.0 }],
            key,
            volume: 1.0,
            looping: true,
            timeline: None,
            duration_seconds: None,
        }
    }

    /// The same track with a grid.
    pub fn with_timeline(mut self, timeline: MusicTimeline) -> MusicTrack {
        self.timeline = Some(timeline);
        self
    }

    /// The same track at a volume.
    pub fn with_volume(mut self, volume: f32) -> MusicTrack {
        self.volume = volume;
        self
    }

    /// The same track, looping or not.
    pub fn with_looping(mut self, looping: bool) -> MusicTrack {
        self.looping = looping;
        self
    }

    /// The same track with its length.
    pub fn with_duration(mut self, seconds: f64) -> MusicTrack {
        self.duration_seconds = (seconds.is_finite() && seconds > 0.0).then_some(seconds);
        self
    }

    /// Whether the track has more than one layer.
    pub fn is_stems(&self) -> bool {
        self.layers.len() > 1
    }

    /// A layer by name (ignoring case).
    pub fn layer(&self, name: &str) -> Option<&MusicLayer> {
        let wanted = name.to_lowercase();
        self.layers.iter().find(|l| l.name.to_lowercase() == wanted)
    }

    /// The index of a layer by name (ignoring case).
    pub fn layer_index(&self, name: &str) -> Option<usize> {
        let wanted = name.to_lowercase();
        self.layers.iter().position(|l| l.name.to_lowercase() == wanted)
    }
}

/// Several recordings of one piece, played in lock, with the game fading layers in and out
/// (.NET `MusicStemSet`). Only the FIRST stem starts audible; the rest start at 0 and are brought
/// in deliberately (`MusicManager::fade_stem_to`). A stem set IS a track: `play`,
/// `crossfade_to`, ducks and `stop` treat it like any other.
///
/// LOCK. The web engine cannot sum stems into one voice as .NET does; it starts every stem at the
/// SAME timeline time (the audio crate places each on the exact sample of that time), so they
/// start together and run on one clock. Stems should share a length, a sample rate and a channel
/// count. (UNVERIFIED in a browser: that streamed stems stay sample-locked over a long piece.)
#[derive(Clone, Debug, PartialEq)]
pub struct MusicStemSet {
    /// The set's key.
    pub key: String,
    /// The stems, in order.
    pub stems: Vec<MusicLayer>,
    /// Whether it loops (default true).
    pub looping: bool,
    /// The grid.
    pub timeline: Option<MusicTimeline>,
    /// The volume of the whole set (default 1).
    pub volume: f32,
}

impl MusicStemSet {
    /// A stem set over streams: `(stem name, stream name)` pairs. The first stem starts at
    /// volume 1, the rest at 0.
    pub fn new(key: impl Into<String>, stems: &[(&str, &str)]) -> MusicStemSet {
        MusicStemSet::from_sources(key, stems.iter().map(|(n, s)| (n.to_string(), MusicSource::Stream(s.to_string()))))
    }

    /// A stem set over any sources.
    pub fn from_sources(key: impl Into<String>, stems: impl IntoIterator<Item = (String, MusicSource)>) -> MusicStemSet {
        let stems = stems
            .into_iter()
            .enumerate()
            .map(|(i, (name, source))| MusicLayer { name, source, volume: if i == 0 { 1.0 } else { 0.0 } })
            .collect();
        MusicStemSet { key: key.into(), stems, looping: true, timeline: None, volume: 1.0 }
    }

    /// The same set with one stem's starting volume (ignoring case; an unknown name changes
    /// nothing).
    pub fn with_stem_volume(mut self, stem: &str, volume: f32) -> MusicStemSet {
        let wanted = stem.to_lowercase();
        if let Some(s) = self.stems.iter_mut().find(|s| s.name.to_lowercase() == wanted) {
            s.volume = volume;
        }
        self
    }

    /// The same set with a grid.
    pub fn with_timeline(mut self, timeline: MusicTimeline) -> MusicStemSet {
        self.timeline = Some(timeline);
        self
    }

    /// The stem names.
    pub fn stem_names(&self) -> Vec<&str> {
        self.stems.iter().map(|s| s.name.as_str()).collect()
    }

    /// How many stems.
    pub fn count(&self) -> usize {
        self.stems.len()
    }
}

impl From<MusicStemSet> for MusicTrack {
    fn from(set: MusicStemSet) -> MusicTrack {
        MusicTrack {
            key: set.key,
            layers: set.stems,
            volume: set.volume,
            looping: set.looping,
            timeline: set.timeline,
            duration_seconds: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_track_has_one_layer_named_after_it() {
        let t = MusicTrack::stream("title", "title.ogg").with_volume(0.8).with_looping(false).with_duration(90.0);
        assert_eq!(t.layers.len(), 1);
        assert_eq!(t.layers[0].name, "title");
        assert_eq!(t.layers[0].source, MusicSource::Stream("title.ogg".into()));
        assert_eq!(t.layers[0].source.name(), "title.ogg");
        assert!(!t.is_stems());
        assert_eq!((t.volume, t.looping, t.duration_seconds), (0.8, false, Some(90.0)));
        assert_eq!(MusicTrack::sound("a", "a.wav").with_duration(-1.0).duration_seconds, None);
        assert!(MusicTrack::sound("a", "a.wav").looping);
    }

    #[test]
    fn a_stem_set_starts_with_its_first_stem_only() {
        let set = MusicStemSet::new("battle", &[("explore", "explore.ogg"), ("combat", "combat.ogg")]).with_stem_volume("COMBAT", 0.25);
        assert_eq!(set.count(), 2);
        assert_eq!(set.stem_names(), vec!["explore", "combat"]);
        assert_eq!(set.stems[0].volume, 1.0);
        assert_eq!(set.stems[1].volume, 0.25);
        let set = set.with_stem_volume("nope", 0.9);
        let t: MusicTrack = set.into();
        assert!(t.is_stems());
        assert_eq!(t.layer("Combat").unwrap().source.name(), "combat.ogg");
        assert_eq!(t.layer_index("explore"), Some(0));
        assert_eq!(t.layer("drums"), None);
    }
}
