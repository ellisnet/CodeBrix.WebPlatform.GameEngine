//! The music moments over the engine's music director ([`MusicManager`]): the title track, each
//! sector's track, the boss (a warning stinger on the effects bus with the music ducked under
//! it, then the boss track), the pause menu (a push-duck; the music plays on), the game over (a
//! stinger with the music held down until the title) and the page being hidden (the music
//! pauses). Tracks are the pre-rendered streams of [`super::music_table`], each looping whole;
//! moving between tracks is a cross-fade.
//!
//! The session only says WHICH moment it is ([`MusicCall`]); this type turns it into music. Calls
//! that change nothing (the same track again) are ignored.

use codebrix_gameengine::audio::Bus;
use codebrix_gameengine::music::{DuckHandle, MusicManager, MusicTrack, MusicTransitionQuantize};

use super::music_table::{self, TITLE_TRACK, TRACK_SECONDS};
use crate::assets::keys::sfx;

/// The music level while the pause menu is up.
pub const PAUSE_DUCK_DEPTH: f32 = 0.35;
/// How fast the music ducks when the pause menu opens.
pub const PAUSE_ATTACK: f64 = 0.25;
/// How fast it comes back after the pause menu.
pub const PAUSE_RELEASE: f64 = 0.5;
/// The music level under the boss warning.
pub const BOSS_DUCK_DEPTH: f32 = 0.3;
/// How fast the music ducks under the boss warning.
pub const BOSS_ATTACK: f64 = 0.15;
/// How long it stays ducked (the warning lasts three seconds).
pub const BOSS_HOLD: f64 = brixinvaders_rules::GameSimulation::<brixinvaders_rules::GameRandom>::BOSS_WARNING_DURATION - 0.5;
/// How fast it comes back after the boss warning.
pub const BOSS_RELEASE: f64 = 1.0;
/// The music level while the game-over screen is up.
pub const GAME_OVER_DUCK_DEPTH: f32 = 0.2;
/// How long the music takes to fade down at a game over.
pub const GAME_OVER_FADE: f64 = 2.0;
/// How long it takes to come back on the title after a game over.
pub const GAME_OVER_RELEASE: f64 = 1.5;
/// The fade-in of the first track.
pub const FIRST_FADE_IN: f64 = 1.0;
/// The cross-fade between two tracks.
pub const CROSSFADE_SECONDS: f64 = 2.0;
/// The cross-fade into the boss track (quicker: the boss arrives).
pub const BOSS_CROSSFADE_SECONDS: f64 = 1.0;

/// A musical moment the session reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MusicCall {
    /// The title and its menus (after the splash, a game over or quitting a game).
    Title,
    /// A sector's briefing has opened.
    Sector(i32),
    /// A boss is incoming in a sector.
    Boss(i32),
    /// The game-over screen has opened.
    GameOver,
    /// The pause menu opened.
    Pause,
    /// The pause menu closed.
    Resume,
}

/// The music director of the game (see the module documentation).
#[derive(Clone, Debug, Default)]
pub struct MusicDirector {
    current: Option<&'static str>,
    pause_duck: Option<DuckHandle>,
    game_over_duck: Option<DuckHandle>,
    hidden: bool,
    log: Vec<String>,
}

impl MusicDirector {
    /// A director with nothing playing.
    pub fn new() -> MusicDirector {
        MusicDirector::default()
    }

    /// The track playing (or fading in), by stream name.
    pub fn current_track(&self) -> Option<&'static str> {
        self.current
    }

    /// Whether the pause duck is on.
    pub fn is_pause_ducked(&self) -> bool {
        self.pause_duck.is_some()
    }

    /// Whether the game-over duck is held.
    pub fn is_game_over_ducked(&self) -> bool {
        self.game_over_duck.is_some()
    }

    /// Takes the log lines written since the last call.
    pub fn take_log(&mut self) -> Vec<String> {
        std::mem::take(&mut self.log)
    }

    /// The music starts (at the start action): the title track fades in.
    pub fn start(&mut self, music: &mut MusicManager) {
        self.go_to(music, TITLE_TRACK, "start-up");
    }

    /// Carries out one moment.
    pub fn apply(&mut self, music: &mut MusicManager, call: MusicCall) {
        match call {
            MusicCall::Title => {
                self.release_ducks(music);
                self.go_to(music, TITLE_TRACK, "title");
            }
            MusicCall::Sector(sector) => {
                self.release_ducks(music);
                self.go_to(music, music_table::sector_track(sector), &format!("sector {sector}"));
            }
            MusicCall::Boss(sector) => {
                if !music.play_stinger_on_bus(sfx::BOSS_WARNING, Bus::Effects, 1.0, false, 0.0) {
                    self.log.push("music: the boss-warning stinger did not play".to_string());
                }
                music.duck(BOSS_DUCK_DEPTH, BOSS_ATTACK, BOSS_HOLD, BOSS_RELEASE);
                self.log.push(format!("music: boss of sector {sector} - ducked to {BOSS_DUCK_DEPTH} under the boss-warning stinger"));
                self.go_to(music, music_table::boss_track(sector), &format!("boss of sector {sector}"));
            }
            MusicCall::GameOver => {
                self.release_pause_duck(music);
                if self.game_over_duck.is_none() {
                    self.game_over_duck = Some(music.play_stinger_with_held_duck(
                        sfx::GAME_OVER,
                        GAME_OVER_DUCK_DEPTH,
                        GAME_OVER_FADE,
                        GAME_OVER_RELEASE,
                        Bus::Effects,
                        1.0,
                    ));
                }
                self.log.push(format!("music: game over - held down to {GAME_OVER_DUCK_DEPTH} under the game-over stinger"));
            }
            MusicCall::Pause => {
                if self.pause_duck.is_none() {
                    self.pause_duck = Some(music.push_duck(PAUSE_DUCK_DEPTH, PAUSE_ATTACK, PAUSE_RELEASE));
                }
                self.log.push(format!("music: paused - ducked to {PAUSE_DUCK_DEPTH} (the music plays on under the pause menu)"));
            }
            MusicCall::Resume => {
                self.release_pause_duck(music);
                self.log.push("music: resumed - back to full level".to_string());
            }
        }
    }

    /// The page was hidden: the music pauses where it is.
    pub fn page_hidden(&mut self, music: &mut MusicManager) {
        if !self.hidden {
            self.hidden = true;
            music.pause();
            self.log.push("music: page hidden - paused".to_string());
        }
    }

    /// The page is visible again: the music carries on.
    pub fn page_shown(&mut self, music: &mut MusicManager) {
        if self.hidden {
            self.hidden = false;
            music.resume();
            self.log.push("music: page shown - playing again".to_string());
        }
    }

    fn go_to(&mut self, music: &mut MusicManager, track: &'static str, moment: &str) {
        if self.current == Some(track) && music.is_playing() {
            return;
        }
        let next = MusicTrack::stream(track, track).with_looping(true).with_duration(TRACK_SECONDS);
        let result = if music.is_playing() {
            music.crossfade_to(next, if track == music_table::BOSS_TRACK { BOSS_CROSSFADE_SECONDS } else { CROSSFADE_SECONDS }, MusicTransitionQuantize::Immediate)
        } else {
            music.play(next, FIRST_FADE_IN, MusicTransitionQuantize::Immediate)
        };
        match result {
            Ok(()) => {
                self.current = Some(track);
                self.log.push(format!("music: {moment} - {track}"));
            }
            Err(error) => self.log.push(format!("music: {moment} - {track} could not play: {error}; the game plays on")),
        }
    }

    fn release_pause_duck(&mut self, music: &mut MusicManager) {
        if let Some(handle) = self.pause_duck.take() {
            music.release_duck(handle);
        }
    }

    fn release_ducks(&mut self, music: &mut MusicManager) {
        self.release_pause_duck(music);
        if let Some(handle) = self.game_over_duck.take() {
            music.release_duck(handle);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::manifest;
    use codebrix_gameengine::audio::{RecordedKind, RecordingSoundOutput, SharedSoundOutput};

    fn rig() -> (RecordingSoundOutput, MusicManager, MusicDirector) {
        let recording = RecordingSoundOutput::new();
        for track in manifest::MUSIC {
            recording.add_stream(track.key, Some(TRACK_SECONDS));
        }
        for sound in manifest::SOUNDS {
            recording.add_sound(sound.key, Some(1.0));
        }
        recording.set_started(true);
        let mut music = MusicManager::default();
        music.set_output(SharedSoundOutput::new(recording.clone()));
        (recording, music, MusicDirector::new())
    }

    fn streams(recording: &RecordingSoundOutput) -> Vec<String> {
        recording.instances().into_iter().filter(|i| i.kind == RecordedKind::Stream).map(|i| i.name).collect()
    }

    fn playing_streams(recording: &RecordingSoundOutput) -> Vec<String> {
        recording.playing().into_iter().filter(|i| i.kind == RecordedKind::Stream).map(|i| i.name).collect()
    }

    fn settle(recording: &RecordingSoundOutput, music: &mut MusicManager, seconds: f64) {
        for _ in 0..(seconds * 60.0) as usize {
            recording.advance(1.0 / 60.0);
            music.update(1.0 / 60.0);
        }
    }

    #[test]
    fn start_plays_the_title_track_looping() {
        let (recording, mut music, mut director) = rig();
        director.start(&mut music);
        assert_eq!(streams(&recording), vec![TITLE_TRACK.to_string()]);
        assert!(recording.instances()[0].request.looping);
        assert_eq!(director.current_track(), Some(TITLE_TRACK));
        director.apply(&mut music, MusicCall::Title);
        assert_eq!(streams(&recording).len(), 1, "the same track again changes nothing");
    }

    #[test]
    fn a_sector_cross_fades_to_its_track_and_past_the_fifth_repeats_the_designs() {
        let (recording, mut music, mut director) = rig();
        director.start(&mut music);
        director.apply(&mut music, MusicCall::Sector(1));
        settle(&recording, &mut music, CROSSFADE_SECONDS + 0.5);
        assert_eq!(playing_streams(&recording), vec![music_table::SECTOR_TRACKS[0].to_string()]);
        director.apply(&mut music, MusicCall::Sector(7));
        settle(&recording, &mut music, CROSSFADE_SECONDS + 0.5);
        assert_eq!(playing_streams(&recording), vec![music_table::SECTOR_TRACKS[1].to_string()]);
    }

    #[test]
    fn the_boss_plays_the_warning_stinger_on_the_effects_bus_ducks_and_moves_to_the_boss_track() {
        let (recording, mut music, mut director) = rig();
        director.start(&mut music);
        director.apply(&mut music, MusicCall::Sector(2));
        director.apply(&mut music, MusicCall::Boss(2));
        let stinger = recording.instances().into_iter().find(|i| i.name == sfx::BOSS_WARNING).expect("the stinger played");
        assert_eq!(stinger.request.group.as_deref(), Some(codebrix_gameengine::audio::EFFECTS_GROUP));
        assert!(music.duck_multiplier() <= 1.0);
        settle(&recording, &mut music, 1.0);
        assert!(music.duck_multiplier() < 0.5, "ducked under the warning");
        settle(&recording, &mut music, BOSS_HOLD + BOSS_RELEASE + 0.5);
        assert!((music.duck_multiplier() - 1.0).abs() < 1e-3, "back after the warning");
        assert_eq!(director.current_track(), Some(music_table::BOSS_TRACK));
    }

    #[test]
    fn the_game_over_holds_the_music_down_until_the_title() {
        let (recording, mut music, mut director) = rig();
        director.start(&mut music);
        director.apply(&mut music, MusicCall::GameOver);
        assert!(recording.instances().iter().any(|i| i.name == sfx::GAME_OVER));
        settle(&recording, &mut music, 10.0);
        assert!((music.duck_multiplier() - GAME_OVER_DUCK_DEPTH).abs() < 1e-3);
        assert!(director.is_game_over_ducked());
        director.apply(&mut music, MusicCall::Title);
        settle(&recording, &mut music, GAME_OVER_RELEASE + 0.5);
        assert!((music.duck_multiplier() - 1.0).abs() < 1e-3);
        assert!(!director.is_game_over_ducked());
    }

    #[test]
    fn pause_ducks_the_music_and_resume_brings_it_back() {
        let (recording, mut music, mut director) = rig();
        director.start(&mut music);
        director.apply(&mut music, MusicCall::Pause);
        director.apply(&mut music, MusicCall::Pause);
        settle(&recording, &mut music, 1.0);
        assert!((music.duck_multiplier() - PAUSE_DUCK_DEPTH).abs() < 1e-3);
        assert!(music.is_playing(), "the music plays on under the pause menu");
        director.apply(&mut music, MusicCall::Resume);
        settle(&recording, &mut music, 1.0);
        assert!((music.duck_multiplier() - 1.0).abs() < 1e-3);
        director.apply(&mut music, MusicCall::Pause);
        director.apply(&mut music, MusicCall::Title);
        assert!(!director.is_pause_ducked(), "quitting to the title releases the pause duck");
    }

    #[test]
    fn a_hidden_page_pauses_the_music_and_a_shown_page_resumes_it() {
        let (_recording, mut music, mut director) = rig();
        director.start(&mut music);
        director.page_hidden(&mut music);
        assert!(music.is_paused());
        director.page_shown(&mut music);
        assert!(!music.is_paused());
        assert!(director.take_log().iter().any(|l| l.contains("page hidden")));
    }

    #[test]
    fn without_an_output_nothing_plays_and_the_game_carries_on() {
        let mut music = MusicManager::default();
        let mut director = MusicDirector::new();
        director.start(&mut music);
        director.apply(&mut music, MusicCall::Boss(1));
        director.apply(&mut music, MusicCall::GameOver);
        assert_eq!(director.current_track(), None);
        assert!(director.take_log().iter().any(|l| l.contains("could not play")));
    }
}
