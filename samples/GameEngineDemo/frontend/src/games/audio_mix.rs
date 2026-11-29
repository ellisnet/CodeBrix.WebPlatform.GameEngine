//! SOUND AND MUSIC: sound effects by key with volume, pan and priority; the VOICE POOL (at most so many effects at
//! once, the lowest priority and oldest giving way) and a per-effect copy limit; the BUSES (master, music, effects,
//! a bus of the game's own) as the audio engine's groups; and the MUSIC DIRECTOR over streamed Ogg/Vorbis tracks:
//! play, cross-fade, quantised transitions on a beat grid, ducks (held and timed), stingers, stems (two recordings
//! played in lock, one faded in) and a playlist. The music comes from the backend through the stream helper.

use codebrix_gameengine::audio::{Bus, SoundEffect};
use codebrix_gameengine::draw::DrawList;
use codebrix_gameengine::engine::StartAction;
use codebrix_gameengine::math::Color;
use codebrix_gameengine::music::{MusicEvent, MusicPlaylist, MusicStemSet, MusicTimeline, MusicTrack, MusicTransitionQuantize};
use codebrix_gameengine::presentation::RenderResolution;
use codebrix_gameengine::{Engine, EngineConfiguration, FrameTime, Game};

use super::hud;

/// The registered streams (the two music files of the file source).
pub const STREAM_A: &str = "music-a";
/// The second stream.
pub const STREAM_B: &str = "music-b";
/// The effects' keys (and the audio engine's names).
pub const ZAP: &str = "zap";
/// A second effect.
pub const UP: &str = "shield-up";
/// A third effect (with a copy limit of one).
pub const DOWN: &str = "shield-down";
/// The game's own bus.
pub const UI_BUS: &str = "ui";

/// The engine's configuration: 320 x 180, the start gate on (a click or key: the sound starts with it).
pub fn configuration() -> EngineConfiguration {
    EngineConfiguration { render_resolution: RenderResolution::Fixed { width: 320, height: 180 }, clear_color: Color::rgb(24, 14, 30), ..EngineConfiguration::default() }
}

/// Track A, with a beat grid (120 bpm, 4 beats a bar) and a marker, looping.
pub fn track_a() -> MusicTrack {
    let grid = MusicTimeline::new(120.0, 4.0).map(|t| t.with_marker("chorus", 20.0)).ok();
    let mut t = MusicTrack::stream("track-a", STREAM_A).with_looping(true);
    if let Some(grid) = grid {
        t = t.with_timeline(grid);
    }
    t
}

/// Track B, looping.
pub fn track_b() -> MusicTrack {
    MusicTrack::stream("track-b", STREAM_B).with_looping(true)
}

/// Both tracks as stems of one piece (the first audible, the second at 0 until it is faded in).
pub fn stems() -> MusicStemSet {
    MusicStemSet::new("stems", &[("first", STREAM_A), ("second", STREAM_B)])
}

/// A playlist of both tracks.
pub fn playlist() -> MusicPlaylist {
    MusicPlaylist::with_tracks([MusicTrack::stream("list-a", STREAM_A).with_looping(false), MusicTrack::stream("list-b", STREAM_B).with_looping(false)])
}

/// Registers the effects with the facade (the audio engine has loaded them under the same names).
pub fn register_effects(engine: &mut Engine) {
    let a = &mut engine.managers.audio;
    a.register_sound(ZAP, ZAP);
    let _ = a.register_sound_with(UP, SoundEffect::new(UP).on_bus(Bus::custom(UI_BUS)));
    let _ = a.register_sound_with(DOWN, SoundEffect::new(DOWN).with_max_copies(1));
}

/// The game: it only shows the director's and the facade's state (the page's buttons act on the engine).
#[derive(Default)]
pub struct AudioMix {
    hud: DrawList,
    /// The start action.
    pub started: Option<StartAction>,
    /// The music events seen, in order.
    pub music_events: Vec<MusicEvent>,
}

impl Game for AudioMix {
    fn on_started(&mut self, _engine: &mut Engine, action: StartAction) {
        self.started = Some(action);
    }

    fn on_frame(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        self.music_events.extend(engine.managers.music.take_events());
    }

    fn on_paused_frame(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        self.music_events.extend(engine.managers.music.take_events());
    }

    fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        let m = &engine.managers;
        let l = &mut self.hud;
        l.clear();
        let now = m.music.now_playing().map(|t| t.key.clone()).unwrap_or_else(|| "-".to_string());
        let mixer = m.audio.mixer();
        if engine.is_waiting_for_start() {
            hud::line(l, "Click or press a key: that starts the sound", 60.0, 90.0, 11.0, Color::WHITE);
        }
        hud::lines(l, &[
            format!("music: {now}  playing {}  position {:.1} s", m.music.is_playing(), m.music.position().unwrap_or(0.0)),
            format!("duck x{:.2}  ducks {}  pending transition {}", m.music.duck_multiplier(), m.music.ducks().len(), m.music.has_pending_transition()),
            format!("stems: second at {:.2}", m.music.stem_volume("second").unwrap_or(0.0)),
            format!("voices {} of {}", m.audio.active_voices().len(), m.audio.max_voices()),
            format!("master {:.2}{}  music {:.2}{}  effects {:.2}{}", mixer.master_volume, if mixer.master_muted { " M" } else { "" }, mixer.music_volume, if mixer.music_muted { " M" } else { "" }, mixer.sfx_volume, if mixer.sfx_muted { " M" } else { "" }),
            format!("events {}", self.music_events.len()),
        ]);
        let snapshot = l.publish();
        engine.submit(10, snapshot);
    }
}

/// The page's and the self-test's actions on the engine.
pub mod act {
    use super::*;

    /// Plays track A (fading in over 0.5 s).
    pub fn play_a(e: &mut Engine) -> bool {
        e.managers.music.play(track_a(), 0.5, MusicTransitionQuantize::Immediate).is_ok()
    }

    /// Cross-fades to track B over `seconds`, at once or on the next bar of A's grid.
    pub fn crossfade_b(e: &mut Engine, seconds: f64, quantize: MusicTransitionQuantize) -> bool {
        e.managers.music.crossfade_to(track_b(), seconds, quantize).is_ok()
    }

    /// A timed duck: down to 0.25 over 0.1 s, held 1 s, back over 0.3 s.
    pub fn duck(e: &mut Engine) {
        e.managers.music.duck(0.25, 0.1, 1.0, 0.3);
    }

    /// A stinger over the music, ducking it.
    pub fn stinger(e: &mut Engine) -> bool {
        e.managers.music.play_stinger(UP, 1.0, true)
    }

    /// The stems, then the second faded in over 1 s.
    pub fn stems_play(e: &mut Engine) -> bool {
        e.managers.music.play(stems(), 0.0, MusicTransitionQuantize::Immediate).is_ok()
    }

    /// Fades the second stem to `volume`.
    pub fn stem_fade(e: &mut Engine, volume: f32) -> bool {
        e.managers.music.fade_stem_to("second", volume, 1.0)
    }

    /// The playlist (cross-fading 0.5 s between entries).
    pub fn playlist_play(e: &mut Engine) -> bool {
        e.managers.music.play_playlist(playlist(), 0.5).is_ok()
    }

    /// Stops the music (0.5 s fade).
    pub fn stop(e: &mut Engine) -> bool {
        e.managers.music.stop(0.5, MusicTransitionQuantize::Immediate)
    }
}
