//! The self-test's first part (see the module documentation of `selftest`): the whole game with real input, up to
//! the reload.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

use brixinvaders_game::assets::{keys, manifest};
use brixinvaders_game::audio::music_table;
use brixinvaders_game::session::game_session::LINK_FAILED_MESSAGE;
use brixinvaders_rules::settings::storage_keys;
use brixinvaders_rules::{Difficulty, GameScreen, GamepadProfile, InputDevice};
use codebrix_gameengine::browser::codebrix_audio::browser::{AudioStatus, PlayingKind};
use codebrix_gameengine::browser::GameHost;
use codebrix_gameengine::engine::{StartAction, VIRTUAL_CONTROLS_Z_ORDER};
use codebrix_gameengine::input::gamepad::SimulatedGamepadSource;
use codebrix_gameengine::input::gamepad_mapping::{RawButton, RawGamepadSnapshot};
use codebrix_gameengine::input::InputDeviceKind;
use codebrix_gameengine::music::MusicTransitionQuantize;
use web_sys::AudioContextState;

use super::probe::{client_point, pixels_after_frame};
use super::{action, audio, game, key, mark, screen, verdict, wait_for, Report};
use crate::loading::LoadSummary;
use crate::storage::LocalStorage;
use crate::web;

/// The standard mapping's button indexes the self-test presses on its simulated pad.
mod pad {
    pub const A: usize = 0;
    pub const B: usize = 1;
    pub const Y: usize = 3;
    pub const RIGHT_SHOULDER: usize = 5;
    pub const START: usize = 9;
    pub const UP: usize = 12;
    pub const DOWN: usize = 13;
    pub const RIGHT: usize = 15;
}

/// The simulated gamepad (the engine's own simulated source, put in place of the browser's).
struct Pad(Rc<RefCell<SimulatedGamepadSource>>);

impl Pad {
    async fn press(&self, button: usize) {
        self.set(button, true);
        web::sleep_ms(120.0).await;
        self.set(button, false);
        web::sleep_ms(180.0).await;
    }

    fn set(&self, button: usize, down: bool) {
        let mut source = self.0.borrow_mut();
        if let Some(p) = source.pads.first_mut() {
            p.buttons[button] = RawButton::digital(down);
            p.timestamp += 1.0;
        }
    }
}

/// Presses Enter (or a key) until the screen is `want`, at most `tries` times; true when it got there.
async fn key_to(host: &GameHost, code: &str, want: GameScreen, tries: usize) -> bool {
    for _ in 0..tries {
        if screen(host) == Some(want) {
            return true;
        }
        key(code, 80.0).await;
        wait_for(0.6, || screen(host) == Some(want)).await;
    }
    screen(host) == Some(want)
}

/// The gain the current music stream is heard at, with its name and state.
fn music_gain(host: &GameHost) -> Option<(String, f32, String)> {
    let current = game(host, |g, _| g.music().current_track()).flatten()?;
    let audio = audio(host)?;
    audio.playing().into_iter().find(|p| p.kind == PlayingKind::Stream && p.name == current).map(|p| (p.name, p.heard_gain, format!("{:?}", p.state)))
}

/// The player's ship x and its bolts in flight.
fn ship(host: &GameHost) -> Option<(f64, usize)> {
    game(host, |g, _| g.session().game().map(|s| (s.player().x(), s.projectiles().player_bolts().len()))).flatten()
}

/// Whether the player-bolt sound is among the sound facade's voices or the audio engine's sounds.
fn player_laser_heard(host: &GameHost) -> (bool, bool) {
    let facade = host.with_engine(|e| e.managers.audio.active_voices().iter().any(|v| v.key == keys::sfx::PLAYER_LASER)).unwrap_or(false);
    let engine = audio(host).map(|a| a.playing().iter().any(|p| p.kind == PlayingKind::Sound && p.name == keys::sfx::PLAYER_LASER)).unwrap_or(false);
    (facade, engine)
}

/// The sounds playing now: the sound facade's voices and the audio engine's loaded sounds, by key.
fn sounds_now(host: &GameHost) -> Vec<String> {
    let mut keys: Vec<String> = host.with_engine(|e| e.managers.audio.active_voices().iter().map(|v| v.key.clone()).collect()).unwrap_or_default();
    if let Some(a) = audio(host) {
        keys.extend(a.playing().into_iter().filter(|p| p.kind == PlayingKind::Sound).map(|p| p.name));
    }
    keys
}

/// Runs the first part.
pub async fn run(report: &mut Report, host: GameHost, summary: LoadSummary) {
    let canvas_up = wait_for(10.0, || host.stats().frames > 30).await;

    // ---- loading ------------------------------------------------------------------------------
    report.check(
        "assets: every file of the manifest loaded",
        verdict(
            summary.atlases == manifest::ATLASES.len()
                && summary.pictures == manifest::PICTURES.len()
                && summary.fonts == manifest::FONTS.len()
                && summary.sounds == manifest::SOUNDS.len()
                && summary.streams == manifest::MUSIC.len()
                && summary.atlas_pictures > 500,
            format!(
                "{} atlases ({} pictures), {} pictures, {} fonts, {} sounds in the audio engine, {} music streams registered (not downloaded); {:.2} MB downloaded",
                summary.atlases,
                summary.atlas_pictures,
                summary.pictures,
                summary.fonts,
                summary.sounds,
                summary.streams,
                summary.bytes as f64 / 1_000_000.0
            ),
        ),
    );
    report.check(
        "storage: the browser's local storage is reachable",
        verdict(LocalStorage::is_available(), format!("available {}; the game's keys now: {:?}", LocalStorage::is_available(), LocalStorage::game_keys())),
    );

    // ---- the start splash -----------------------------------------------------------------------
    let (bx, by, _, _) = brixinvaders_game::screens::start_splash::BUTTON;
    {
        let shown = wait_for(3.0, || host.with_engine(|e| e.frame_output().hit_test(bx as f32, by as f32).map(|r| r.id == "continue").unwrap_or(false)).unwrap_or(false)).await;
        let waiting = host.with_engine(|e| (e.is_waiting_for_start(), e.gamepads_started())).unwrap_or_default();
        let audio_on = audio(&host).map(|a| a.audio_started()).unwrap_or(false);
        let started = game(&host, |g, _| g.is_started()).unwrap_or(true);
        let stats = host.stats();
        report.check(
            "splash: the game shows its Continue splash and waits for the start action",
            verdict(
                canvas_up && shown && waiting.0 && !waiting.1 && !audio_on && !started && stats.started_by.is_none(),
                format!("frames {}, the Continue button's hit region {shown}, waiting {}, gamepads read {}, audio started {audio_on}, game started {started}", stats.frames, waiting.0, waiting.1),
            ),
        );
    }
    {
        let a = pixels_after_frame().await;
        web::sleep_ms(400.0).await;
        let b = pixels_after_frame().await;
        report.check(
            "canvas: the picture is not blank and it changes",
            match (a, b) {
                (Some(a), Some(b)) => verdict(
                    a.lit_share > 0.003 && a.colours >= 8 && a.hash != b.hash,
                    format!("{} x {} px: {:.2} % lit, {} colours; a frame 0.4 s later differs: {}", a.width, a.height, a.lit_share * 100.0, a.colours, a.hash != b.hash),
                ),
                _ => Err("the canvas's pixels could not be read".to_string()),
            },
        );
    }
    // The driver's check: no byte of any music track was fetched before the start action.
    mark("music-before-start");
    web::sleep_ms(300.0).await;

    // ---- THE START ACTION: a real click on Continue -------------------------------------------
    {
        let outcome = match client_point(&host, bx as f32, by as f32) {
            None => Err("the canvas is not in the page".to_string()),
            Some((x, y)) => {
                action(&format!("click {x:.1} {y:.1}"));
                let started = wait_for(10.0, || host.stats().started_by.is_some()).await;
                web::sleep_ms(100.0).await;
                let stats = host.stats();
                let engine = host.with_engine(|e| (e.is_running(), e.gamepads_started())).unwrap_or_default();
                let game_started = game(&host, |g, _| g.is_started()).unwrap_or(false);
                verdict(
                    started && stats.started_by == Some(StartAction::Click) && stats.audio_started_in_event && engine.0 && engine.1 && game_started,
                    format!(
                        "clicked at ({x:.0}, {y:.0}): started by {:?}, audio started inside the click's handler {}, engine running {}, gamepads read {}, the game started {game_started}",
                        stats.started_by, stats.audio_started_in_event, engine.0, engine.1
                    ),
                )
            }
        };
        report.check("start: a real click on Continue starts the sound and the gamepads in that event", outcome);
    }
    {
        let outcome = match audio(&host) {
            None => Err("no audio engine".to_string()),
            Some(a) => {
                let ok = wait_for(3.0, || a.audio_context().state() == AudioContextState::Running && a.status() == AudioStatus::Running).await;
                let t0 = a.now();
                web::sleep_ms(500.0).await;
                let t1 = a.now();
                verdict(ok && t1 - t0 > 0.3, format!("context {:?}, engine {:?}, audio time advanced {:.3} s in 0.5 s", a.audio_context().state(), a.status(), t1 - t0))
            }
        };
        report.check("audio: the audio context runs", outcome);
    }
    {
        let playing = wait_for(10.0, || music_gain(&host).map(|(_, _, s)| s.contains("Playing")).unwrap_or(false)).await;
        let p0 = host.with_engine(|e| e.managers.music.position()).flatten().unwrap_or(-1.0);
        web::sleep_ms(1500.0).await;
        let p1 = host.with_engine(|e| e.managers.music.position()).flatten().unwrap_or(-1.0);
        let current = game(&host, |g, _| g.music().current_track()).flatten();
        let line = music_gain(&host).map(|(n, g, s)| format!("{n} {s} heard at {g:.2}")).unwrap_or_else(|| "no music stream".to_string());
        report.check(
            "music: the title track streams, plays and advances",
            verdict(playing && current == Some(music_table::TITLE_TRACK) && p1 - p0 > 1.0, format!("director's track {current:?}; stream {line}; position {p0:.2} -> {p1:.2} s in 1.5 s")),
        );
    }
    // The driver's check: the title track came by parts (not the whole file), and no other track was fetched.
    let title_path = manifest::MUSIC.iter().find(|m| m.key == music_table::TITLE_TRACK).map(|m| m.path).unwrap_or("");
    mark(&format!("music-streamed {} {}", title_path, summary.sizes.get(title_path).copied().unwrap_or(0)));
    web::sleep_ms(300.0).await;

    // ---- the menus with real keys -------------------------------------------------------------
    {
        let ok = key_to(&host, "Enter", GameScreen::Title, 4).await;
        let cursor = game(&host, |g, _| g.session().screens().title_cursor()).map(|c| format!("{c:?}")).unwrap_or_default();
        report.check("menus: a real Enter passes the splash to the title", verdict(ok, format!("screen {:?}, title cursor {cursor}", screen(&host))));
    }
    {
        key("Enter", 80.0).await;
        let ok = wait_for(1.0, || screen(&host) == Some(GameScreen::ShipSelect)).await;
        let s0 = game(&host, |g, _| g.session().screens().ship_shape()).unwrap_or(-1);
        key("ArrowRight", 80.0).await;
        let s1 = game(&host, |g, _| g.session().screens().ship_shape()).unwrap_or(-1);
        report.check("menus: Enter opens the ship select, ArrowRight changes the ship", verdict(ok && s1 != s0, format!("screen {:?}, ship shape {s0} -> {s1}", screen(&host))));
    }
    {
        key("Enter", 80.0).await;
        let ok = wait_for(1.0, || screen(&host) == Some(GameScreen::DifficultySelect)).await;
        let d0 = game(&host, |g, _| g.session().screens().difficulty());
        key("ArrowDown", 80.0).await;
        key("ArrowDown", 80.0).await;
        let d1 = game(&host, |g, _| g.session().screens().difficulty());
        report.check("menus: Enter opens the difficulty select, ArrowDown twice chooses Legend", verdict(ok && d1 == Some(Difficulty::Legend), format!("screen {:?}, difficulty {d0:?} -> {d1:?}", screen(&host))));
    }
    {
        key("Enter", 80.0).await;
        let ok = wait_for(1.0, || screen(&host) == Some(GameScreen::SectorBriefing)).await;
        let new_game = game(&host, |g, _| g.session().log().lines().filter(|l| l.contains("new game:")).last().map(str::to_string)).flatten();
        report.check("menus: Enter starts a new game at the sector briefing", verdict(ok && new_game.as_deref().map(|l| l.contains("Legend")).unwrap_or(false), format!("screen {:?}; {new_game:?}", screen(&host))));
    }
    {
        web::sleep_ms(1100.0).await;
        let ok = key_to(&host, "Enter", GameScreen::Playing, 3).await;
        report.check("menus: Enter after the briefing plays", verdict(ok, format!("screen {:?}", screen(&host))));
    }

    // ---- playing with real keys ----------------------------------------------------------------
    web::sleep_ms(1500.0).await;
    {
        let before = ship(&host);
        key("ArrowRight", 600.0).await;
        let after = ship(&host);
        let moved = matches!((before, after), (Some(b), Some(a)) if a.0 > b.0 + 20.0);
        report.check("play: a real ArrowRight moves the ship", verdict(moved, format!("ship x {:?} -> {:?}", before.map(|b| b.0), after.map(|a| a.0))));
    }
    {
        action("key Space 80");
        let mut fired = false;
        let mut heard = (false, false);
        let until = web::now_ms() + 1500.0;
        while web::now_ms() < until && !(fired && heard.0 && heard.1) {
            fired |= ship(&host).map(|s| s.1 > 0).unwrap_or(false);
            let h = player_laser_heard(&host);
            heard = (heard.0 || h.0, heard.1 || h.1);
            web::sleep_ms(10.0).await;
        }
        report.check(
            "play: a real Space fires a bolt and its sound is played",
            verdict(fired && heard.0 && heard.1, format!("bolt in flight {fired}; \"{}\" among the facade's voices {}, sounding in the audio engine {}", keys::sfx::PLAYER_LASER, heard.0, heard.1)),
        );
    }
    web::sleep_ms(400.0).await;

    // ---- pause menu: the music ducked ---------------------------------------------------------
    {
        let before = music_gain(&host);
        key("Escape", 80.0).await;
        let paused = wait_for(1.0, || screen(&host) == Some(GameScreen::Paused)).await;
        web::sleep_ms(900.0).await;
        let during = music_gain(&host);
        let duck = host.with_engine(|e| e.managers.music.duck_multiplier()).unwrap_or(1.0);
        let ducked = game(&host, |g, _| g.music().is_pause_ducked()).unwrap_or(false);
        let still_playing = host.with_engine(|e| e.managers.music.is_playing() && !e.managers.music.is_paused()).unwrap_or(false);
        let ratio = match (&before, &during) {
            (Some(b), Some(d)) if b.1 > 0.0 => d.1 / b.1,
            _ => -1.0,
        };
        report.check(
            "pause: a real Escape opens the pause menu and the music is ducked (and plays on)",
            verdict(
                paused && ducked && still_playing && (duck - brixinvaders_game::audio::music_director::PAUSE_DUCK_DEPTH).abs() < 0.05 && ratio > 0.0 && ratio < 0.5,
                format!("screen {:?}; the director's duck multiplier {duck:.2}; the stream heard at {:?} -> {:?} (x {ratio:.2}); still playing {still_playing}", screen(&host), before.map(|b| b.1), during.map(|d| d.1)),
            ),
        );
        key("Escape", 80.0).await;
        let resumed = wait_for(1.0, || screen(&host) == Some(GameScreen::Playing)).await;
        web::sleep_ms(900.0).await;
        let duck = host.with_engine(|e| e.managers.music.duck_multiplier()).unwrap_or(0.0);
        let after = music_gain(&host);
        report.check("pause: Escape again resumes and the music comes back up", verdict(resumed && duck > 0.95, format!("screen {:?}; duck multiplier {duck:.2}; the stream heard at {:?}", screen(&host), after.map(|a| a.1))));
    }

    // ---- the page hidden and shown ------------------------------------------------------------
    {
        let stream_id = || {
            let current = game(&host, |g, _| g.music().current_track()).flatten()?;
            audio(&host)?.playing().into_iter().find(|p| p.kind == PlayingKind::Stream && p.name == current).map(|p| p.id)
        };
        let id_before = stream_id();
        action("hide");
        let hidden = wait_for(4.0, || host.with_engine(|e| e.is_page_hidden() && e.is_paused()).unwrap_or(false)).await;
        let music_paused = host.with_engine(|e| e.managers.music.is_paused()).unwrap_or(false);
        let while_hidden = music_gain(&host).map(|(n, g, st)| format!("{n} {st} heard at {g:.2}")).unwrap_or_else(|| "no music stream".to_string());
        let notified = game(&host, |g, _| g.session().log().any_containing("page hidden")).unwrap_or(false);
        // The music is PAUSED where it is (the stream held, not stopped): its position stands still while the page is
        // hidden, and the same stream goes on afterwards (no new one, no new download).
        let p0 = host.with_engine(|e| e.managers.music.position()).flatten();
        web::sleep_ms(600.0).await;
        let p1 = host.with_engine(|e| e.managers.music.position()).flatten();
        let id_hidden = stream_id();
        action("show");
        let shown = wait_for(4.0, || host.with_engine(|e| !e.is_page_hidden() && !e.is_paused()).unwrap_or(false)).await;
        let pause_menu = wait_for(2.0, || screen(&host) == Some(GameScreen::Paused)).await;
        let music_back = host.with_engine(|e| !e.managers.music.is_paused()).unwrap_or(false);
        web::sleep_ms(300.0).await;
        let id_after = stream_id();
        let held = id_before.is_some() && id_hidden == id_before && id_after == id_before && matches!((p0, p1), (Some(a), Some(b)) if (b - a).abs() < 0.02);
        report.check(
            "page: hiding the page pauses the engine and the music; showing it brings the pause menu",
            verdict(hidden && music_paused && notified && held && shown && pause_menu && music_back, format!("hidden and paused {hidden}, music paused {music_paused} (while hidden: the game told of it {notified}; the stream {while_hidden}, its position {p0:?} -> {p1:?} in 0.6 s; the stream {id_before:?} while hidden {id_hidden:?}, after {id_after:?}: held {held}); shown and running {shown}, pause menu {pause_menu}, music playing again {music_back}")),
        );
        if screen(&host) == Some(GameScreen::Paused) {
            key("Escape", 80.0).await;
            wait_for(1.0, || screen(&host) == Some(GameScreen::Playing)).await;
        }
    }

    // ---- frame rate and drawing ----------------------------------------------------------------
    {
        let f0 = host.stats().frames;
        let t0 = web::now_ms();
        web::sleep_ms(2000.0).await;
        let stats = host.stats();
        let seconds = (web::now_ms() - t0) / 1000.0;
        let fps = (stats.frames - f0) as f64 / seconds;
        let r = stats.last_render;
        let engine_fps = host.with_engine(|e| e.frames_per_second()).unwrap_or(0.0);
        report.check(
            "frames: the frame rate and the drawing of a frame in play",
            verdict(fps >= 30.0 && r.draw_calls >= 1 && r.items > 50, format!("{fps:.1} frames a second (the engine's own figure {engine_fps:.1}); last frame {} passes, {} batches, {} items, {} draw calls, {} uploads", r.passes, r.batches, r.items, r.draw_calls, r.uploads)),
        );
    }

    // ---- the autopilot plays the game to its end ---------------------------------------------
    let final_score;
    {
        game(&host, |g, _| g.set_autopilot(true));
        let mut keys_heard = BTreeSet::new();
        let until = web::now_ms() + 600_000.0;
        let mut over = false;
        let mut max_items = 0usize;
        while web::now_ms() < until {
            if let Some(found) = game(&host, |g, _| g.session().log().any_containing("game over:")) {
                if found {
                    over = true;
                    break;
                }
            }
            keys_heard.extend(sounds_now(&host));
            max_items = max_items.max(host.stats().last_render.items);
            web::sleep_ms(50.0).await;
        }
        game(&host, |g, _| g.set_autopilot(false));
        final_score = game(&host, |g, _| g.session().screens().final_score()).unwrap_or(0);
        let line = game(&host, |g, _| g.session().log().lines().filter(|l| l.contains("game over:")).last().map(str::to_string)).flatten();
        let stinger = keys_heard.contains(keys::sfx::GAME_OVER) || wait_for(3.0, || sounds_now(&host).iter().any(|k| k == keys::sfx::GAME_OVER)).await;
        let missing = game(&host, |g, _| g.frame().images.missing()).unwrap_or_default();
        report.check(
            "autopilot: a whole game is played to its end, with its sounds and the game-over stinger",
            verdict(
                over && keys_heard.contains(keys::sfx::PLAYER_LASER) && keys_heard.len() >= 5 && stinger && missing.is_empty(),
                format!("{line:?}; {} different sound effects heard (bolt {}), game-over stinger {stinger}; pictures missing {missing:?}; most items in a frame {max_items}", keys_heard.len(), keys_heard.contains(keys::sfx::PLAYER_LASER)),
            ),
        );
    }

    // ---- a high score entered with real keys --------------------------------------------------
    {
        let entry = wait_for(15.0, || screen(&host) == Some(GameScreen::HighScoreEntry)).await;
        key("ArrowUp", 80.0).await;
        let name = game(&host, |g, _| g.session().screens().name_entry().name()).unwrap_or_default();
        for _ in 0..3 {
            key("Enter", 80.0).await;
        }
        let shown = wait_for(2.0, || screen(&host) == Some(GameScreen::HighScores)).await;
        let table = game(&host, |g, _| g.session().high_scores().entries_for(Difficulty::Legend).iter().map(|e| (e.name().to_string(), e.score())).collect::<Vec<_>>()).unwrap_or_default();
        let stored = LocalStorage::raw(&storage_keys::high_scores(Difficulty::Legend));
        let saved = stored.as_deref().map(|t| t.contains("\"BAA\"") && t.contains(&final_score.to_string())).unwrap_or(false);
        report.check(
            "high score: entered with real keys and written to local storage",
            verdict(
                entry && name == "BAA" && shown && table.first().map(|e| e.0 == "BAA" && e.1 == final_score).unwrap_or(false) && saved,
                format!("name entry {entry}, name after ArrowUp {name:?}, high-score screen {shown}; Legend table {table:?}; local storage {:?} = {stored:?}", storage_keys::high_scores(Difficulty::Legend)),
            ),
        );
        key_to(&host, "Enter", GameScreen::Title, 3).await;
    }

    // ---- the gamepad (simulated at the engine's state-reading seam) ---------------------------
    let pads = Rc::new(RefCell::new(SimulatedGamepadSource::default()));
    {
        let mut p = pads.borrow_mut();
        p.pads.push(RawGamepadSnapshot::standard(0, "Simulated Xbox Wireless Controller (STANDARD GAMEPAD)"));
        p.rumble_supported = true;
    }
    host.with_engine(|e| e.set_gamepad_source(Box::new(pads.clone())));
    let pad = Pad(pads.clone());
    {
        let connected = wait_for(2.0, || host.with_engine(|e| e.input.gamepads.count() == 1).unwrap_or(false)).await;
        let on_title = screen(&host) == Some(GameScreen::Title);
        pad.press(pad::DOWN).await;
        pad.press(pad::DOWN).await;
        let cursor = game(&host, |g, _| format!("{:?}", g.session().screens().title_cursor())).unwrap_or_default();
        pad.press(pad::A).await;
        let settings = wait_for(1.0, || screen(&host) == Some(GameScreen::Settings)).await;
        for _ in 0..3 {
            pad.press(pad::DOWN).await;
        }
        let row = game(&host, |g, _| g.session().screens().settings_cursor()).unwrap_or(-1);
        pad.press(pad::RIGHT).await;
        let profile = game(&host, |g, _| g.session().settings().gamepad_profile());
        let stored = LocalStorage::raw(storage_keys::GAMEPAD_PROFILE);
        let device = game(&host, |g, _| g.session().settings().last_input_device());
        pad.press(pad::B).await;
        let back = wait_for(1.0, || screen(&host) == Some(GameScreen::Title)).await;
        report.check(
            "gamepad (Classic): the D-pad and A open the settings and switch the profile to Shoulder; B goes back",
            verdict(
                connected && on_title && cursor == "Settings" && settings && row == 3 && profile == Some(GamepadProfile::Shoulder) && stored.as_deref() == Some("Shoulder") && device == Some(InputDevice::Gamepad) && back,
                format!("pad connected {connected}, on the title {on_title}, cursor {cursor}, settings {settings}, row {row}, profile {profile:?} (stored {stored:?}), last device {device:?}, back on the title {back}"),
            ),
        );
    }
    {
        pad.press(pad::UP).await;
        pad.press(pad::UP).await;
        let cursor = game(&host, |g, _| format!("{:?}", g.session().screens().title_cursor())).unwrap_or_default();
        pad.press(pad::A).await;
        let ships = wait_for(1.0, || screen(&host) == Some(GameScreen::ShipSelect)).await;
        pad.press(pad::A).await;
        let difficulty = wait_for(1.0, || screen(&host) == Some(GameScreen::DifficultySelect)).await;
        pad.press(pad::A).await;
        let briefing = wait_for(1.0, || screen(&host) == Some(GameScreen::SectorBriefing)).await;
        report.check(
            "gamepad (Shoulder): the D-pad and A walk the title, the ship select and the difficulty to the briefing",
            verdict(cursor == "Play" && ships && difficulty && briefing, format!("cursor {cursor}, ship select {ships}, difficulty {difficulty}, briefing {briefing}")),
        );
    }
    // ---- links: a refused one (a gamepad press gives the page no user activation), then a real key -----
    {
        let before = game(&host, |g, _| g.session().log().lines().filter(|l| l.starts_with("[BrixInvaders] link: opening")).count()).unwrap_or(0);
        // Six seconds with no real input, so that the browser's user activation of the last real key (five seconds
        // in Chrome) has run out: a new tab asked for now is one the popup blocker refuses.
        web::sleep_ms(6000.0).await;
        pad.press(pad::Y).await;
        let asked = wait_for(1.0, || game(&host, |g, _| g.session().log().lines().filter(|l| l.starts_with("[BrixInvaders] link: opening")).count() > before).unwrap_or(false)).await;
        mark("link-refused kenney");
        web::sleep_ms(1500.0).await;
        let message = game(&host, |g, _| g.session().message().map(str::to_string)).flatten();
        report.check(
            "links: a link the browser refuses (asked from a gamepad press) is reported to the game",
            verdict(asked && message.as_deref() == Some(LINK_FAILED_MESSAGE), format!("the game asked for the link {asked}; the game's message {message:?} (told through Game::on_link_refused; the driver's INFO line says whether the browser opened a tab)")),
        );
        key("KeyK", 80.0).await;
        let asked = wait_for(1.0, || game(&host, |g, _| g.session().log().lines().filter(|l| l.starts_with("[BrixInvaders] link: opening")).count() > before + 1).unwrap_or(false)).await;
        report.check("links: a real K on the briefing's Kenney card asks for the link", verdict(asked, format!("the game asked for the link {asked}")));
        // The driver checks that the tab opened, closes it and brings this page back to the front.
        mark("link-opened kenney");
        web::sleep_ms(1500.0).await;
        wait_for(4.0, || host.with_engine(|e| !e.is_page_hidden()).unwrap_or(false)).await;
        web::sleep_ms(300.0).await;
    }
    {
        web::sleep_ms(1100.0).await;
        pad.press(pad::A).await;
        let playing = wait_for(1.5, || screen(&host) == Some(GameScreen::Playing)).await;
        web::sleep_ms(1200.0).await;
        let rb = {
            pad.set(pad::RIGHT_SHOULDER, true);
            let fired = wait_for(1.0, || ship(&host).map(|s| s.1 > 0).unwrap_or(false)).await;
            pad.set(pad::RIGHT_SHOULDER, false);
            fired
        };
        web::sleep_ms(200.0).await;
        pad.press(pad::START).await;
        let paused = wait_for(1.0, || screen(&host) == Some(GameScreen::Paused)).await;
        pad.press(pad::DOWN).await;
        let cursor = game(&host, |g, _| format!("{:?}", g.session().screens().pause_cursor())).unwrap_or_default();
        pad.press(pad::A).await;
        let title = wait_for(1.5, || screen(&host) == Some(GameScreen::Title)).await;
        report.check(
            "gamepad (Shoulder): A plays, the right shoulder fires, Start pauses, D-pad + A quit to the title",
            verdict(playing && rb && paused && cursor == "QuitToTitle" && title, format!("playing {playing}, right shoulder fired {rb}, paused {paused}, pause cursor {cursor}, title {title}")),
        );
    }
    // The pad goes away again (the browser's source back in place).
    host.with_engine(|e| e.set_gamepad_source(Box::new(codebrix_gameengine::browser::BrowserGamepads::new())));

    // ---- touch: real taps on the on-screen controls --------------------------------------------
    {
        let ok_at = client_point(&host, 1160.0, 590.0);
        let back_at = client_point(&host, 1020.0, 645.0);
        let outcome = match (ok_at, back_at) {
            (Some(ok), Some(back)) => {
                web::sleep_ms(400.0).await;
                action(&format!("tap {:.1} {:.1}", ok.0, ok.1));
                let ships = wait_for(1.5, || screen(&host) == Some(GameScreen::ShipSelect)).await;
                web::sleep_ms(200.0).await;
                let device = host.with_engine(|e| e.input.last_device_used()).unwrap_or(InputDeviceKind::KeyboardMouse);
                let drawn = host.with_engine(|e| e.frame_output().lists.iter().any(|l| l.z_order == VIRTUAL_CONTROLS_Z_ORDER && !l.snapshot.commands().is_empty())).unwrap_or(false);
                action(&format!("tap {:.1} {:.1}", back.0, back.1));
                let title = wait_for(1.5, || screen(&host) == Some(GameScreen::Title)).await;
                web::sleep_ms(300.0).await;
                let stored = LocalStorage::raw(storage_keys::LAST_INPUT_DEVICE);
                verdict(
                    ships && device == InputDeviceKind::Touch && drawn && title,
                    format!("tap on OK -> ship select {ships}; last device {device:?}; the on-screen controls drawn {drawn}; tap on BACK -> title {title}; stored last device {stored:?}"),
                )
            }
            _ => Err("the canvas is not in the page".to_string()),
        };
        report.check("touch: real taps on the on-screen OK and BACK drive the menus", outcome);
    }

    // ---- what local storage holds before the reload --------------------------------------------
    {
        let keys = LocalStorage::game_keys();
        let profile = LocalStorage::raw(storage_keys::GAMEPAD_PROFILE);
        let difficulty = LocalStorage::raw(storage_keys::DIFFICULTY);
        let name = LocalStorage::raw(storage_keys::LAST_NAME);
        report.check(
            "storage: the settings are in local storage",
            verdict(
                profile.as_deref() == Some("Shoulder") && difficulty.as_deref() == Some("Legend") && name.as_deref() == Some("BAA"),
                format!("profile {profile:?}, difficulty {difficulty:?}, last name {name:?}; keys {keys:?}"),
            ),
        );
    }

    // Quiet, then the reload.
    host.with_engine(|e| {
        e.managers.music.stop(0.2, MusicTransitionQuantize::Immediate);
        e.managers.audio.stop_all_sfx();
    });
    report.line(format!("(the first part: {} passed, {} failed; reloading the page)", report.passed, report.failed));
    web::sleep_ms(400.0).await;
    let address = format!("{}?selftest&phase=2&passed={}&failed={}&score={}", web::page_address(), report.passed, report.failed, final_score);
    action(&format!("navigate {address}"));
}
