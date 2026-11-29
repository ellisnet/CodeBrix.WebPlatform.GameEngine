//! The desktop `ScreenFlowTests` and `AutoPilotTests`: the engine-free game flow - the session
//! driving the screen machine, the simulations, the settings and their storage, the music
//! moments and the links - with a memory store instead of the browser's.

use brixinvaders_rules::settings::storage_keys;
use brixinvaders_rules::{
    playfield::FIXED_STEP, Difficulty, GameEventKind, GameInput, GameScreen, MenuInput, ScreenStateMachine, SettingsMenu, TitleMenuItem,
};

use super::game_session::{GameSession, SessionRequest, LINK_FAILED_MESSAGE, LINK_MESSAGE_SECONDS, RUMBLE_ROW};
use super::AutoPilot;
use crate::audio::music_director::MusicCall;
use crate::audio::sound_table::SoundEffect;
use crate::credits;
use crate::persistence::{GameOptions, MemoryStorage, NoStorage};

const STEP: f64 = FIXED_STEP;
const UP: MenuInput = MenuInput { up: true, ..MenuInput::NONE };
const DOWN: MenuInput = MenuInput { down: true, ..MenuInput::NONE };
const LEFT: MenuInput = MenuInput { left: true, ..MenuInput::NONE };
const RIGHT: MenuInput = MenuInput { right: true, ..MenuInput::NONE };
const CONFIRM: MenuInput = MenuInput { confirm: true, ..MenuInput::NONE };
const BACK: MenuInput = MenuInput { back: true, ..MenuInput::NONE };
const PAUSE: MenuInput = MenuInput { pause: true, back: true, ..MenuInput::NONE };
const LINK: MenuInput = MenuInput { kenney_link: true, ..MenuInput::NONE };
const NO_INPUT: GameInput = GameInput::NONE;

fn firing() -> GameInput {
    GameInput::new(0.0, true, false)
}

/// A session over a memory store, and helpers to drive it screen by screen.
struct Driver {
    storage: MemoryStorage,
    session: GameSession,
    sounds: Vec<SoundEffect>,
    music: Vec<MusicCall>,
    links: Vec<String>,
    levels: Vec<(f64, f64, f64)>,
    rumbles: usize,
}

impl Driver {
    fn new() -> Driver {
        Driver::with(&[])
    }

    fn with(values: &[(&str, &str)]) -> Driver {
        let storage = MemoryStorage::with_values(values.iter().copied());
        let session = GameSession::new(Box::new(storage.clone()), 11);
        Driver { storage, session, sounds: Vec::new(), music: Vec::new(), links: Vec::new(), levels: Vec::new(), rumbles: 0 }
    }

    fn collect(&mut self) {
        for request in self.session.take_requests() {
            match request {
                SessionRequest::Sound(cue) => self.sounds.push(cue.effect),
                SessionRequest::Music(call) => self.music.push(call),
                SessionRequest::OpenLink(url) => self.links.push(url),
                SessionRequest::Levels(l) => self.levels.push((l.master, l.music, l.effects)),
                SessionRequest::Rumble(_) => self.rumbles += 1,
            }
        }
    }

    fn press(&mut self, input: MenuInput) {
        self.session.update(STEP, input, GameInput::NONE);
        self.collect();
    }

    fn wait(&mut self, seconds: f64, play: GameInput) {
        for _ in 0..(seconds / STEP).ceil() as usize {
            self.session.update(STEP, MenuInput::NONE, play);
        }
        self.collect();
    }

    fn go_title(&mut self) {
        self.session.notify_splash_complete();
        self.collect();
    }

    fn go_briefing(&mut self) {
        self.go_title();
        self.press(CONFIRM);
        self.press(CONFIRM);
        self.press(CONFIRM);
    }

    fn go_playing(&mut self) {
        self.go_briefing();
        self.wait(ScreenStateMachine::BRIEFING_MIN_SECONDS + STEP, NO_INPUT);
        self.press(CONFIRM);
    }

    fn go_settings(&mut self) {
        self.go_title();
        self.press(DOWN);
        self.press(DOWN);
        self.press(CONFIRM);
    }

    fn play_until(&mut self, done: impl Fn(&GameSession) -> bool, max_seconds: f64, play: GameInput) -> bool {
        for _ in 0..(max_seconds / STEP).ceil() as usize {
            self.session.update(STEP, MenuInput::NONE, play);
            if self.sounds.len() < 100_000 {
                self.collect();
            } else {
                self.session.take_requests();
            }
            self.session.take_events();
            if done(&self.session) {
                return true;
            }
        }
        false
    }
}

#[test]
fn the_session_starts_on_the_splash_and_the_splash_leads_to_the_title() {
    let mut driver = Driver::new();
    let start = driver.session.current_screen();
    driver.go_title();
    assert_eq!(start, GameScreen::Splash);
    assert_eq!(driver.session.current_screen(), GameScreen::Title);
    assert!(driver.music.is_empty(), "the title music is already playing from the start action");
}

#[test]
fn every_screen_change_is_logged_and_reported() {
    let mut driver = Driver::new();
    driver.go_title();
    driver.press(CONFIRM);
    assert!(driver.session.log().contains("[BrixInvaders] screen: Splash -> Title"));
    assert!(driver.session.log().contains("[BrixInvaders] screen: Title -> ShipSelect"));
    assert_eq!(driver.session.take_screen_changes(), vec![(GameScreen::Splash, GameScreen::Title), (GameScreen::Title, GameScreen::ShipSelect)]);
}

#[test]
fn play_goes_through_ship_and_difficulty_to_the_briefing_with_a_new_game() {
    let mut driver = Driver::with(&[(storage_keys::DIFFICULTY, "Ace")]);
    driver.go_briefing();
    assert_eq!(driver.session.current_screen(), GameScreen::SectorBriefing);
    let game = driver.session.game().expect("a new game");
    assert_eq!(game.setup().difficulty(), Difficulty::Ace);
    assert_eq!(game.sector(), 1);
    assert_eq!(driver.music, vec![MusicCall::Sector(1)]);
}

#[test]
fn the_briefing_launches_play_only_after_a_second() {
    let mut driver = Driver::new();
    driver.go_briefing();
    driver.press(CONFIRM);
    let early = driver.session.current_screen();
    driver.wait(ScreenStateMachine::BRIEFING_MIN_SECONDS, NO_INPUT);
    driver.press(CONFIRM);
    assert_eq!(early, GameScreen::SectorBriefing);
    assert_eq!(driver.session.current_screen(), GameScreen::Playing);
}

#[test]
fn playing_steps_the_game_and_collects_its_events_and_sounds() {
    let mut driver = Driver::new();
    driver.go_playing();
    let before = driver.session.game().map(|g| g.step_count()).unwrap_or_default();
    driver.wait(3.0, firing());
    assert!(driver.session.game().map(|g| g.step_count()).unwrap_or_default() > before + 170);
    assert!(driver.session.events().iter().any(|e| e.kind == GameEventKind::PlayerFired));
    assert!(driver.sounds.contains(&SoundEffect::PlayerLaser));
}

#[test]
fn take_events_forgets_what_the_game_has_drawn() {
    let mut driver = Driver::new();
    driver.go_playing();
    driver.wait(1.0, firing());
    assert!(!driver.session.take_events().is_empty());
    assert!(driver.session.events().is_empty());
}

#[test]
fn pause_freezes_the_game_and_tells_the_music() {
    let mut driver = Driver::new();
    driver.go_playing();
    driver.press(PAUSE);
    let frozen_at = driver.session.game().map(|g| g.step_count());
    driver.wait(1.0, NO_INPUT);
    let paused = driver.session.current_screen();
    let frozen_after = driver.session.game().map(|g| g.step_count());
    driver.press(PAUSE);
    assert_eq!(paused, GameScreen::Paused);
    assert_eq!(frozen_after, frozen_at);
    assert_eq!(driver.session.current_screen(), GameScreen::Playing);
    assert_eq!(driver.music, vec![MusicCall::Sector(1), MusicCall::Pause, MusicCall::Resume]);
}

#[test]
fn quitting_to_the_title_drops_the_game_and_brings_the_title_music_back() {
    let mut driver = Driver::new();
    driver.go_playing();
    driver.press(PAUSE);
    driver.press(DOWN);
    driver.press(CONFIRM);
    assert_eq!(driver.session.current_screen(), GameScreen::Title);
    assert!(driver.session.game().is_none());
    assert_eq!(driver.music.last(), Some(&MusicCall::Title));
}

#[test]
fn a_lost_game_reaches_game_over_and_a_high_score_is_saved() {
    let mut driver = Driver::with(&[(storage_keys::DIFFICULTY, "Legend"), (storage_keys::LAST_NAME, "ZED")]);
    driver.go_playing();
    let over = driver.play_until(|s| s.current_screen() == GameScreen::GameOver, 600.0, firing());
    let score = driver.session.game().map(|g| g.score()).unwrap_or_default();
    driver.wait(ScreenStateMachine::GAME_OVER_MIN_SECONDS, NO_INPUT);
    driver.press(CONFIRM);
    let entry = driver.session.current_screen();
    driver.press(CONFIRM);
    driver.press(CONFIRM);
    driver.press(CONFIRM);
    assert!(over);
    assert!(score > 0);
    assert_eq!(entry, GameScreen::HighScoreEntry);
    assert_eq!(driver.session.current_screen(), GameScreen::HighScores);
    assert_eq!(driver.session.high_scores().entries_for(Difficulty::Legend)[0].name(), "ZED");
    assert_eq!(driver.session.last_high_score_rank(), Some(0));
    let stored = driver.storage.get(&storage_keys::high_scores(Difficulty::Legend)).expect("stored");
    assert!(stored.contains(&format!("\"Score\":{score}")));
    assert_eq!(driver.storage.get(storage_keys::LAST_NAME).as_deref(), Some("ZED"));
    assert!(driver.music.contains(&MusicCall::GameOver));
    assert!(driver.sounds.contains(&SoundEffect::HighScore));
    assert!(driver.session.log().lines().any(|l| l.starts_with("[BrixInvaders] high scores: saved ZED")));
}

#[test]
fn the_high_scores_screen_returns_to_the_title_and_the_title_music() {
    let mut driver = Driver::with(&[(storage_keys::DIFFICULTY, "Legend")]);
    driver.go_playing();
    driver.play_until(|s| s.current_screen() == GameScreen::GameOver, 600.0, firing());
    driver.wait(ScreenStateMachine::GAME_OVER_AUTO_SECONDS + STEP, NO_INPUT);
    let entry = driver.session.current_screen();
    for _ in 0..3 {
        driver.press(CONFIRM);
    }
    driver.press(BACK);
    assert_eq!(entry, GameScreen::HighScoreEntry);
    assert_eq!(driver.session.current_screen(), GameScreen::Title);
    assert!(driver.session.game().is_none());
    assert_eq!(driver.music.last(), Some(&MusicCall::Title));
}

#[test]
fn the_title_goes_to_attract_after_fifteen_idle_seconds_and_back_on_any_input() {
    let mut driver = Driver::new();
    driver.go_title();
    driver.wait(ScreenStateMachine::ATTRACT_IDLE_SECONDS + STEP, NO_INPUT);
    let attract = driver.session.current_screen();
    assert!(driver.session.attract().is_some());
    driver.wait(2.0, NO_INPUT);
    let demo_steps = driver.session.attract().map(|g| g.step_count()).unwrap_or_default();
    driver.press(MenuInput { other: true, ..MenuInput::NONE });
    assert_eq!(attract, GameScreen::Attract);
    assert!(demo_steps > 100);
    assert_eq!(driver.session.current_screen(), GameScreen::Title);
    assert!(driver.session.attract().is_none());
}

#[test]
fn the_attract_demo_makes_no_sound_and_no_rumble() {
    let mut driver = Driver::new();
    driver.go_title();
    driver.wait(ScreenStateMachine::ATTRACT_IDLE_SECONDS + STEP, NO_INPUT);
    driver.sounds.clear();
    driver.wait(5.0, NO_INPUT);
    assert_eq!(driver.session.current_screen(), GameScreen::Attract);
    assert!(driver.sounds.is_empty());
    assert_eq!(driver.rumbles, 0);
}

#[test]
fn the_title_offers_no_quit_and_its_cursor_wraps_over_four_rows() {
    let mut driver = Driver::new();
    driver.go_title();
    for _ in 0..4 {
        driver.press(DOWN);
    }
    assert_eq!(driver.session.screens().title_cursor(), TitleMenuItem::Play);
    driver.press(UP);
    assert_eq!(driver.session.screens().title_cursor(), TitleMenuItem::Credits);
    assert!(!driver.session.screens().quit_offered());
}

#[test]
fn menu_moves_and_confirms_click() {
    let mut driver = Driver::new();
    driver.go_title();
    driver.press(DOWN);
    driver.press(CONFIRM);
    driver.press(BACK);
    assert_eq!(driver.sounds, vec![SoundEffect::MenuMove, SoundEffect::MenuConfirm, SoundEffect::MenuBack]);
}

#[test]
fn the_kenney_key_on_the_briefing_opens_the_bundle_link() {
    let mut driver = Driver::new();
    driver.go_briefing();
    driver.press(LINK);
    assert_eq!(driver.links, vec![credits::BUNDLE_URL.to_string()]);
    assert!(driver.session.message().is_none());
}

#[test]
fn a_link_that_could_not_open_shows_the_message_for_a_few_seconds() {
    let mut driver = Driver::new();
    driver.go_title();
    driver.session.open_link("https://www.kenney.nl/");
    driver.session.notify_link_failed();
    driver.press(MenuInput::NONE);
    let shown = driver.session.message().map(str::to_string);
    driver.wait(LINK_MESSAGE_SECONDS + 0.1, NO_INPUT);
    assert_eq!(shown.as_deref(), Some(LINK_FAILED_MESSAGE));
    assert!(driver.session.message().is_none());
}

#[test]
fn volume_changes_reach_the_mixer_and_the_store() {
    let mut driver = Driver::new();
    driver.go_settings();
    driver.press(LEFT);
    assert_eq!(driver.session.current_screen(), GameScreen::Settings);
    assert!((driver.session.settings().master_volume() - 0.7).abs() < 1e-12);
    assert_eq!(driver.levels.last(), Some(&(0.7, 0.6, 0.8)));
    assert_eq!(driver.storage.get(storage_keys::MASTER_VOLUME).as_deref(), Some("0.7"));
}

#[test]
fn a_new_default_difficulty_is_offered_after_leaving_the_settings() {
    let mut driver = Driver::new();
    driver.go_settings();
    for _ in 0..SettingsMenu::DEFAULT_DIFFICULTY_ROW {
        driver.press(DOWN);
    }
    driver.press(RIGHT);
    driver.press(BACK);
    assert_eq!(driver.session.current_screen(), GameScreen::Title);
    assert_eq!(driver.session.screens().difficulty(), Difficulty::Ace);
    assert!(!driver.session.screens().quit_offered(), "the rebuilt machine has no Quit either");
}

#[test]
fn resetting_the_high_scores_clears_the_tables() {
    let mut driver = Driver::new();
    driver.session.high_scores_mut().insert(Difficulty::Pilot, "OLD", 5, 1);
    driver.go_settings();
    for _ in 0..SettingsMenu::RESET_HIGH_SCORES_ROW {
        driver.press(DOWN);
    }
    driver.press(CONFIRM);
    driver.press(CONFIRM);
    assert!(driver.session.high_scores().entries_for(Difficulty::Pilot).is_empty());
    assert_eq!(driver.storage.get(&storage_keys::high_scores(Difficulty::Pilot)).as_deref(), Some("[]"));
}

#[test]
fn the_rumble_row_toggles_the_option_and_stores_it() {
    let mut driver = Driver::new();
    driver.go_settings();
    driver.press(UP);
    assert_eq!(driver.session.screens().settings_cursor(), RUMBLE_ROW);
    assert_eq!(driver.session.settings_value(RUMBLE_ROW), "On");
    driver.press(RIGHT);
    assert!(!driver.session.options().rumble);
    assert_eq!(driver.storage.get(GameOptions::RUMBLE_KEY).as_deref(), Some("Off"));
    driver.press(CONFIRM);
    assert!(driver.session.options().rumble);
    assert_eq!(GameSession::settings_label(RUMBLE_ROW), "Rumble");
}

#[test]
fn rumble_is_asked_for_on_hits_only_while_the_option_is_on() {
    let mut on = Driver::with(&[(storage_keys::DIFFICULTY, "Legend")]);
    on.go_playing();
    on.play_until(|s| s.current_screen() == GameScreen::GameOver, 600.0, firing());
    let mut off = Driver::with(&[(storage_keys::DIFFICULTY, "Legend"), (GameOptions::RUMBLE_KEY, "Off")]);
    off.go_playing();
    off.play_until(|s| s.current_screen() == GameScreen::GameOver, 600.0, firing());
    assert!(on.rumbles > 0, "a lost game has hits");
    assert_eq!(off.rumbles, 0);
}

#[test]
fn the_start_sector_unlock_comes_from_the_stored_record() {
    let driver = Driver::with(&[(&storage_keys::highest_sector_cleared(Difficulty::Pilot), "2")]);
    assert_eq!(driver.session.screens().unlocked_sector(Difficulty::Pilot), 3);
    assert_eq!(driver.session.screens().unlocked_sector(Difficulty::Ace), 1);
}

#[test]
fn starting_a_game_remembers_the_chosen_ship() {
    let mut driver = Driver::new();
    driver.go_title();
    driver.press(CONFIRM);
    driver.press(RIGHT);
    driver.press(DOWN);
    driver.press(CONFIRM);
    driver.press(CONFIRM);
    let setup = *driver.session.game().expect("game").setup();
    assert_eq!((setup.ship_shape(), setup.ship_colour()), (1, 1));
    assert_eq!((driver.session.settings().ship_shape(), driver.session.settings().ship_colour()), (1, 1));
    assert_eq!(driver.storage.get(storage_keys::SHIP_SHAPE).as_deref(), Some("1"));
}

#[test]
fn a_store_that_always_fails_changes_nothing_but_the_failure_count() {
    let mut session = GameSession::new(Box::new(NoStorage), 3);
    session.notify_splash_complete();
    for _ in 0..3 {
        session.update(STEP, CONFIRM, GameInput::NONE);
    }
    assert_eq!(session.current_screen(), GameScreen::SectorBriefing);
    assert!(session.storage_failures() > 0);
    assert!(session.log().any_containing("storage: the browser's storage refused a write"));
}

#[test]
fn the_last_device_is_stored_when_it_changes() {
    let mut driver = Driver::new();
    let writes = driver.storage.write_count();
    driver.session.note_device(brixinvaders_rules::InputDevice::Keyboard);
    assert_eq!(driver.storage.write_count(), writes, "no change, no write");
    driver.session.note_device(brixinvaders_rules::InputDevice::Gamepad);
    assert_eq!(driver.storage.get(storage_keys::LAST_INPUT_DEVICE).as_deref(), Some("Gamepad"));
}

// ---- the desktop AutoPilotTests ---------------------------------------------------------------

fn drive(driver: &mut Driver, pilot: &AutoPilot, seconds: f64) {
    for _ in 0..(seconds / STEP) as usize {
        let menu = pilot.menu(&driver.session);
        let play = pilot.play(&driver.session);
        driver.session.update(STEP, menu, play);
    }
    driver.collect();
}

#[test]
fn menu_waits_on_the_title_before_choosing_play() {
    let mut driver = Driver::new();
    let pilot = AutoPilot::new();
    driver.go_title();
    let early = pilot.menu(&driver.session);
    driver.wait(super::auto_pilot::MENU_DELAY_SECONDS, NO_INPUT);
    let late = pilot.menu(&driver.session);
    assert!(!early.has_any_input());
    assert!(late.confirm);
}

#[test]
fn play_is_quiet_away_from_a_game() {
    assert!(!AutoPilot::new().play(&Driver::new().session).has_any_input());
}

#[test]
fn the_autopilot_reaches_play_and_plays() {
    let mut driver = Driver::new();
    let pilot = AutoPilot::new();
    driver.go_title();
    drive(&mut driver, &pilot, 12.0);
    assert_eq!(driver.session.current_screen(), GameScreen::Playing);
    assert!(driver.session.game().map(|g| g.step_count()).unwrap_or_default() > 200);
    assert!(driver.session.events().iter().any(|e| e.kind == GameEventKind::PlayerFired));
}
