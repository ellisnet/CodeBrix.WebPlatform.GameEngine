//! Unattended full games through the REAL engine, in the spirit of the desktop game's autopilot
//! run: the start splash and its Continue click, then the autopilot walking the menus and
//! playing with the attract pilot for thousands of frames, with simulated keyboard, gamepad and
//! touch input mixed in - asserting no panic, sounds and music requested, every frame's draw
//! lists non-empty and bounded, and the flow reaching the game over and the high-score entry.

use std::cell::RefCell;
use std::rc::Rc;

use brixinvaders_rules::settings::storage_keys;
use brixinvaders_rules::GameScreen;
use codebrix_gameengine::audio::{RecordedKind, RecordingSoundOutput, SharedSoundOutput};
use codebrix_gameengine::engine::PlatformRequest;
use codebrix_gameengine::input::gamepad::SimulatedGamepadSource;
use codebrix_gameengine::input::gamepad_mapping::{RawButton, RawGamepadSnapshot};
use codebrix_gameengine::input::keyboard::KeyCode;
use codebrix_gameengine::input::{InputEvent, PointerKind};
use codebrix_gameengine::{Engine, FrameTime};

use crate::assets::manifest;
use crate::audio::music_table;
use crate::credits::BUNDLE_URL;
use crate::persistence::{GameStorage, MemoryStorage, NoStorage};
use crate::screens::start_splash;
use crate::test_support::{extension_atlas, main_atlas};
use crate::BrixInvadersGame;

/// The most commands one frame may submit (all lists together).
const MAX_COMMANDS_PER_FRAME: usize = 6000;

struct Rig {
    engine: Engine,
    game: BrixInvadersGame,
    recording: RecordingSoundOutput,
    pads: Rc<RefCell<SimulatedGamepadSource>>,
    frame: u64,
    links: Vec<String>,
    max_commands: usize,
}

impl Rig {
    fn new(storage: Box<dyn GameStorage>) -> Rig {
        let mut engine = Engine::new(BrixInvadersGame::engine_configuration());
        engine.set_canvas_size(1280.0, 720.0, 1.0);
        let recording = RecordingSoundOutput::new();
        for sound in manifest::SOUNDS {
            recording.add_sound(sound.key, Some(0.5));
        }
        for track in manifest::MUSIC {
            recording.add_stream(track.key, Some(music_table::TRACK_SECONDS));
        }
        let output = SharedSoundOutput::new(recording.clone());
        engine.managers.audio.set_output(output.clone());
        engine.managers.music.set_output(output);
        let pads = Rc::new(RefCell::new(SimulatedGamepadSource::default()));
        {
            let mut p = pads.borrow_mut();
            p.pads.push(RawGamepadSnapshot::standard(0, "Simulated Xbox pad (STANDARD GAMEPAD)"));
            p.rumble_supported = true;
        }
        engine.set_gamepad_source(Box::new(pads.clone()));
        let mut game = BrixInvadersGame::new(&mut engine, storage, 7);
        for (atlas, asset) in [(main_atlas(), manifest::ATLASES[0]), (extension_atlas(), manifest::ATLASES[1])] {
            let rgba = vec![255u8; (asset.width * asset.height * 4) as usize];
            let count = game.add_atlas(&mut engine, asset.key, &atlas, asset.width, asset.height, rgba).expect("atlas");
            assert!(count > 250);
        }
        for picture in manifest::PICTURES {
            game.add_picture(&mut engine, picture.key, 1, 1, vec![255; 4]).expect("picture");
        }
        Rig { engine, game, recording, pads, frame: 0, links: Vec::new(), max_commands: 0 }
    }

    fn drain_requests(&mut self) {
        for request in self.engine.take_platform_requests() {
            match request {
                PlatformRequest::StartAudio => self.recording.set_started(true),
                PlatformRequest::OpenLink(url) => self.links.push(url),
                _ => {}
            }
        }
    }

    fn input(&mut self, event: InputEvent) {
        self.engine.handle_input(event);
        self.drain_requests();
    }

    fn run(&mut self, frames: u64) {
        for _ in 0..frames {
            self.frame += 1;
            self.recording.advance(1.0 / 60.0);
            let time = FrameTime::new(self.frame, self.frame as f64 / 60.0, if self.frame == 1 { 0.0 } else { 1.0 / 60.0 });
            self.engine.run_frame(&mut self.game, time);
            self.drain_requests();
            let output = self.engine.frame_output();
            let commands: usize = output.lists.iter().map(|l| l.snapshot.commands().len()).sum();
            assert!(commands > 0, "frame {} drew nothing", self.frame);
            assert!(commands < MAX_COMMANDS_PER_FRAME, "frame {} drew {commands} commands", self.frame);
            self.max_commands = self.max_commands.max(commands);
        }
    }

    fn run_until(&mut self, max_frames: u64, done: impl Fn(&Rig) -> bool) -> bool {
        for _ in 0..max_frames {
            self.run(1);
            if done(self) {
                return true;
            }
        }
        false
    }

    fn screen(&self) -> GameScreen {
        self.game.session().current_screen()
    }

    fn press_pad(&mut self, button: usize, frames: u64) {
        self.pads.borrow_mut().pads[0].buttons[button] = RawButton::digital(true);
        self.run(frames);
        self.pads.borrow_mut().pads[0].buttons[button] = RawButton::digital(false);
        self.run(frames);
    }

    fn tap(&mut self, x: f32, y: f32) {
        self.input(InputEvent::pointer_down(50, PointerKind::Touch, x, y));
        self.run(2);
        self.input(InputEvent::pointer_up(50, PointerKind::Touch, x, y));
        self.run(2);
    }

    fn click(&mut self, x: f32, y: f32) {
        self.input(InputEvent::pointer_down(1, PointerKind::Mouse, x, y));
        self.run(1);
        self.input(InputEvent::pointer_up(1, PointerKind::Mouse, x, y));
        self.run(1);
    }

    fn start(&mut self) {
        self.run(30);
        assert!(self.engine.is_waiting_for_start());
        assert!(!self.game.is_started());
        assert!(self.recording.instances().is_empty(), "nothing plays before the start action");
        let (x, y, _, _) = start_splash::BUTTON;
        let outcome = self.engine.handle_input(InputEvent::pointer_down(1, PointerKind::Mouse, x as f32, y as f32));
        assert!(outcome.started.is_some(), "the Continue click is the start action");
        let requests = self.engine.take_platform_requests();
        assert!(requests.contains(&PlatformRequest::StartAudio) && requests.contains(&PlatformRequest::StartGamepads));
        self.recording.set_started(true);
        self.input(InputEvent::pointer_up(1, PointerKind::Mouse, x as f32, y as f32));
        self.run(2);
        assert!(self.game.is_started());
    }

    fn streams(&self) -> Vec<String> {
        self.recording.instances().into_iter().filter(|i| i.kind == RecordedKind::Stream).map(|i| i.name).collect()
    }

    fn sounds(&self) -> Vec<String> {
        self.recording.instances().into_iter().filter(|i| i.kind == RecordedKind::Sound).map(|i| i.name).collect()
    }
}

#[test]
fn the_start_splash_waits_for_continue_then_the_title_has_music_and_the_pad() {
    let mut rig = Rig::new(Box::new(MemoryStorage::new()));
    rig.run(10);
    let outside = rig.engine.handle_input(InputEvent::pointer_down(1, PointerKind::Mouse, 40.0, 40.0));
    assert!(outside.started.is_none(), "a click beside the button does not start");
    rig.input(InputEvent::pointer_up(1, PointerKind::Mouse, 40.0, 40.0));
    assert!(!rig.engine.gamepads_started());
    rig.start();
    assert_eq!(rig.streams(), vec![music_table::TITLE_TRACK.to_string()], "the title music starts with the click");
    assert!(rig.engine.gamepads_started());
    // The game's own splash, then the title (the splash can be skipped with the pad's A).
    assert_eq!(rig.screen(), GameScreen::Splash);
    rig.press_pad(0, 3);
    assert_eq!(rig.screen(), GameScreen::Title);
    // The pad drives the menus: down, then A on HIGH SCORES.
    rig.press_pad(13, 3);
    rig.press_pad(0, 3);
    assert_eq!(rig.screen(), GameScreen::HighScores);
    assert!(rig.sounds().iter().any(|s| s.ends_with("tone1")), "menu moves click");
    assert_eq!(rig.game.session().settings().last_input_device(), brixinvaders_rules::InputDevice::Gamepad);
}

#[test]
fn touch_drives_the_menus_with_the_on_screen_controls() {
    let mut rig = Rig::new(Box::new(MemoryStorage::new()));
    rig.start();
    rig.run((crate::rendering::splash::TOTAL_SECONDS * 60.0) as u64 + 10);
    assert_eq!(rig.screen(), GameScreen::Title);
    rig.tap(1160.0, 590.0); // OK
    assert_eq!(rig.screen(), GameScreen::ShipSelect);
    assert_eq!(rig.engine.input.last_device_used(), codebrix_gameengine::input::InputDeviceKind::Touch);
    assert!(rig.engine.frame_output().lists.iter().any(|l| l.z_order == codebrix_gameengine::engine::VIRTUAL_CONTROLS_Z_ORDER), "the controls are drawn");
    rig.tap(1020.0, 645.0); // BACK
    assert_eq!(rig.screen(), GameScreen::Title);
}

#[test]
fn a_click_on_the_kenney_card_opens_the_bundle_link() {
    let mut rig = Rig::new(Box::new(MemoryStorage::new()));
    rig.start();
    for _ in 0..4 {
        rig.input(InputEvent::key_down(KeyCode::Enter));
        rig.run(2);
        rig.input(InputEvent::key_up(KeyCode::Enter));
        rig.run(2);
    }
    assert_eq!(rig.screen(), GameScreen::SectorBriefing, "{:?}", rig.game.session().log().lines().collect::<Vec<_>>());
    let region = rig.game.frame().overlay.published().hit_region(BUNDLE_URL).map(|r| r.bounds).expect("the card's link");
    rig.click(region.x + region.width / 2.0, region.y + region.height / 2.0);
    assert_eq!(rig.links, vec![BUNDLE_URL.to_string()]);
    rig.input(InputEvent::key_down(KeyCode::KeyK));
    rig.run(2);
    rig.input(InputEvent::key_up(KeyCode::KeyK));
    rig.run(2);
    assert_eq!(rig.links.len(), 2, "K opens it too");
    rig.tap(region.x + region.width / 2.0, region.y + region.height / 2.0);
    assert_eq!(rig.links.len(), 3, "and a tap on the card");
    assert_eq!(rig.game.session().settings().last_input_device(), brixinvaders_rules::InputDevice::Touch);
}

#[test]
fn an_unattended_game_reaches_game_over_and_the_high_score_entry_through_the_real_engine() {
    let storage = MemoryStorage::with_values([(storage_keys::DIFFICULTY, "Legend")]);
    let mut rig = Rig::new(Box::new(storage.clone()));
    rig.start();
    rig.game.set_autopilot(true);
    assert!(rig.run_until(60 * 60, |r| r.screen() == GameScreen::Playing), "the autopilot reaches play");
    assert!(rig.streams().contains(&music_table::sector_track(1).to_string()), "the sector music plays");
    // The page is hidden in the middle of play and comes back: the pause menu is up.
    rig.input(InputEvent::PageHidden);
    rig.run(30);
    rig.input(InputEvent::PageShown);
    rig.run(3);
    assert_eq!(rig.screen(), GameScreen::Paused, "a hidden page pauses the game");
    assert!(rig.game.music().is_pause_ducked());
    rig.press_pad(9, 2); // Start resumes
    assert_eq!(rig.screen(), GameScreen::Playing);
    // Ten minutes of frames: games end, scores are entered, the autopilot starts again.
    rig.run(60 * 60 * 10);
    let log = rig.game.session().log();
    assert!(log.contains("[BrixInvaders] screen: GameOver -> HighScoreEntry"), "a game ended and its score was entered");
    assert!(log.contains("[BrixInvaders] screen: HighScoreEntry -> HighScores"));
    assert!(log.lines().filter(|l| l.contains("new game:")).count() >= 2, "the autopilot played more than one game");
    assert!(rig.sounds().iter().any(|s| s.ends_with("sfx_laser1")), "the player's bolts sound");
    assert!(rig.sounds().iter().any(|s| s.ends_with("sfx_lose")), "the game-over stinger plays");
    assert!(rig.streams().contains(&music_table::TITLE_TRACK.to_string()));
    assert!(rig.game.rumble_requests() > 0, "hits rumble the connected pad");
    assert!(!rig.pads.borrow().rumble_log.is_empty());
    assert!(storage.get(&storage_keys::high_scores(brixinvaders_rules::Difficulty::Legend)).map(|t| t.contains("Score")).unwrap_or(false));
    assert!(rig.max_commands > 100);
    assert!(rig.frame > 36_000, "{}", rig.frame);
    assert!(rig.game.frame().images.missing().is_empty(), "every picture drawn is loaded: {:?}", rig.game.frame().images.missing());
    assert!(rig.engine.managers.particles.active_particle_count() <= crate::rendering::particle_effects::MAX_PARTICLES);
}

#[test]
fn the_game_runs_with_a_storage_that_always_fails() {
    let mut rig = Rig::new(Box::new(NoStorage));
    rig.start();
    rig.game.set_autopilot(true);
    assert!(rig.run_until(60 * 60, |r| r.screen() == GameScreen::Playing));
    rig.run(600);
    assert!(rig.game.session().storage_failures() > 0);
}
