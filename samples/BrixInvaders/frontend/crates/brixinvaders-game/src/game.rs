//! [`BrixInvadersGame`]: the engine [`Game`] that ties everything together - the start splash,
//! the session on the fixed step (60 a second), input through the action map (keyboard, both
//! gamepad profiles, on-screen touch controls, clicks and taps on the overlay's links), the
//! screens painted into three draw lists, the particle bursts, the sounds, the music moments and
//! rumble.
//!
//! HOW THE FRONTEND USES IT (the browser module and the frontend application do the rest):
//!
//! 1. `let mut engine = Engine::new(BrixInvadersGame::engine_configuration());`
//! 2. `let mut game = BrixInvadersGame::new(&mut engine, Box::new(local_storage), seed);`
//! 3. For every manifest entry ([`crate::assets::manifest`]): decode and call
//!    [`BrixInvadersGame::add_atlas`] / [`BrixInvadersGame::add_picture`]; give the fonts to the
//!    text facility under their keys; load the sounds into the audio engine under their keys;
//!    make the music streams openable under their keys.
//! 4. Drive the engine as the engine's documentation says (`handle_input`, `run_frame`, the
//!    platform requests, the renderer over `frame_output`). The game first shows the start
//!    splash; the Continue click or tap is the engine's start action.

use brixinvaders_rules::{GameScreen, GamepadProfile, InputDevice};
use codebrix_gameengine::audio::{Bus, CullPolicy};
use codebrix_gameengine::engine::{PauseReasons, StartAction, StartGateOptions};
use codebrix_gameengine::error::EngineError;
use codebrix_gameengine::input::actions::InputActionMap;
use codebrix_gameengine::input::gestures::GestureEvent;
use codebrix_gameengine::input::mouse::MouseButton;
use codebrix_gameengine::input::InputDeviceKind;
use codebrix_gameengine::presentation::RenderResolution;
use codebrix_gameengine::tilesheet::atlas::TextureAtlas;
use codebrix_gameengine::{Engine, EngineConfiguration, FixedUpdateStep, FrameTime, Game};

use crate::assets::loading;
use crate::audio::music_director::MusicDirector;
use crate::input::controls::{self, device_of, kind_of};
use crate::input::touch;
use crate::palette;
use crate::persistence::GameStorage;
use crate::rendering::frame::{FrameLists, OVERLAY_Z, PARTICLES_Z, WORLD_Z};
use crate::rendering::particle_effects::ParticleEffects;
use crate::rendering::playfield_painter::PlayfieldPainter;
use crate::rendering::splash;
use crate::screens::{start_splash, PaintContext, ScreenDirector};
use crate::session::{AutoPilot, GameSession, SessionRequest};

/// The render width (the playfield).
pub const RENDER_WIDTH: u32 = 1280;

/// The render height (the playfield).
pub const RENDER_HEIGHT: u32 = 720;

/// The BrixInvaders game (see the module documentation).
pub struct BrixInvadersGame {
    session: GameSession,
    director: ScreenDirector,
    playfield: PlayfieldPainter,
    frame: FrameLists,
    map: InputActionMap,
    profile: GamepadProfile,
    music: MusicDirector,
    particles: ParticleEffects,
    autopilot: Option<AutoPilot>,
    started: bool,
    waiting_time: f64,
    splash_time: f64,
    mouse_presses: u64,
    device: InputDevice,
    gamepad_status: String,
    rumble_requests: u64,
}

impl BrixInvadersGame {
    /// The engine configuration the game is made for: the 1280 x 720 playfield letterboxed, 60
    /// fixed steps a second (at most 5 a frame), the space clear colour, the start gate on the
    /// start splash's Continue button, the engine paused while the page is hidden.
    pub fn engine_configuration() -> EngineConfiguration {
        EngineConfiguration {
            render_resolution: RenderResolution::Fixed { width: RENDER_WIDTH, height: RENDER_HEIGHT },
            fixed_update_rate: (1.0 / brixinvaders_rules::playfield::FIXED_STEP).round(),
            max_fixed_update_steps: 5,
            clear_color: palette::color(palette::SPACE),
            wait_for_start_action: true,
            start_gate: StartGateOptions { hit_region: Some(start_splash::CONTINUE_ID.to_string()), ..StartGateOptions::default() },
            pause_when_hidden: true,
            ..EngineConfiguration::default()
        }
    }

    /// The game over an engine (made with [`Self::engine_configuration`]) and a store (the
    /// browser's local storage, or one that always fails); `seed` seeds the games' seeds (the
    /// frontend passes the time, a test a constant). Registers the sounds with the engine's
    /// sound facade and makes the particle surface.
    pub fn new(engine: &mut Engine, storage: Box<dyn GameStorage>, seed: i32) -> BrixInvadersGame {
        let session = GameSession::new(storage, seed);
        let profile = session.settings().gamepad_profile();
        let device = session.settings().last_input_device();
        let mut map = controls::new_map(profile);
        map.set_last_device(kind_of(device));
        engine.input.set_last_device_used(kind_of(device));
        loading::register_sounds(&mut engine.managers.audio);
        engine.managers.audio.cull_policy = CullPolicy::CullLowestPriority;
        let particles = ParticleEffects::new(&mut engine.managers.particles);
        touch::apply_layout(&mut engine.input.virtual_controls, touch::layout_for(GameScreen::Splash));
        let mut game = BrixInvadersGame {
            session,
            director: ScreenDirector::new(),
            playfield: PlayfieldPainter::new(),
            frame: FrameLists::default(),
            map,
            profile,
            music: MusicDirector::new(),
            particles,
            autopilot: None,
            started: false,
            waiting_time: 0.0,
            splash_time: 0.0,
            mouse_presses: 0,
            device,
            gamepad_status: String::new(),
            rumble_requests: 0,
        };
        game.director.follow(game.session.current_screen());
        game.apply_levels(engine);
        game
    }

    /// Turns the unattended autopilot on (a self-test): it walks the menus and plays when the
    /// player gives no input.
    pub fn set_autopilot(&mut self, on: bool) {
        self.autopilot = on.then(AutoPilot::new);
    }

    /// The session.
    pub fn session(&self) -> &GameSession {
        &self.session
    }

    /// The frame's draw lists (and the picture library).
    pub fn frame(&self) -> &FrameLists {
        &self.frame
    }

    /// The music director.
    pub fn music(&self) -> &MusicDirector {
        &self.music
    }

    /// Whether the start action has happened.
    pub fn is_started(&self) -> bool {
        self.started
    }

    /// The browser could not open a link the game asked for (a `PlatformRequest::OpenLink` the
    /// page refused): the game shows its "could not be opened" message.
    pub fn notify_link_failed(&mut self) {
        self.session.notify_link_failed();
    }

    /// How many rumble requests were made of the engine.
    pub fn rumble_requests(&self) -> u64 {
        self.rumble_requests
    }

    /// Registers an atlas: its sheet's straight-alpha sRGB RGBA pixels become a texture, every
    /// picture of the atlas an image key ([`loading::register_atlas`]). Returns how many pictures.
    pub fn add_atlas(&mut self, engine: &mut Engine, atlas_key: &str, atlas: &TextureAtlas, width: u32, height: u32, rgba: Vec<u8>) -> Result<usize, EngineError> {
        let texture = engine.managers.textures.register_rgba(atlas_key, width, height, rgba)?;
        Ok(loading::register_atlas(&mut self.frame.images, atlas_key, atlas, texture, width, height))
    }

    /// Registers a loose picture (straight-alpha sRGB RGBA pixels) under its key.
    pub fn add_picture(&mut self, engine: &mut Engine, key: &str, width: u32, height: u32, rgba: Vec<u8>) -> Result<(), EngineError> {
        let texture = engine.managers.textures.register_rgba(key, width, height, rgba)?;
        loading::register_picture(&mut self.frame.images, key, texture, width, height);
        Ok(())
    }

    fn apply_levels(&self, engine: &mut Engine) {
        let levels = self.session.volume_levels();
        let audio = &mut engine.managers.audio;
        audio.set_bus_volume(&Bus::Master, levels.master as f32);
        audio.set_bus_volume(&Bus::Music, levels.music as f32);
        audio.set_bus_volume(&Bus::Effects, levels.effects as f32);
    }

    fn describe_gamepads(&self, engine: &Engine) -> String {
        if !engine.gamepads_started() {
            return "Gamepad: read from the first click or tap".to_string();
        }
        let names: Vec<String> = engine.input.gamepads.connected().map(|p| p.name.clone()).collect();
        if names.is_empty() {
            "Gamepad: none found yet - press a button on it (Chrome and Edge show a pad after a press)".to_string()
        } else {
            format!("Gamepad: {} connected: {}", names.len(), names.join(", "))
        }
    }

    /// Clicks and taps of this step on the overlay's links; returns whether there was one.
    fn read_clicks(&mut self, engine: &Engine) -> bool {
        let mut points = Vec::new();
        let presses = engine.input.mouse.press_count(MouseButton::Left);
        if presses > self.mouse_presses {
            points.push((engine.input.mouse.position(), InputDeviceKind::KeyboardMouse));
        }
        self.mouse_presses = presses;
        for gesture in engine.input.gestures() {
            if let GestureEvent::Tap(tap) = gesture {
                points.push((tap.position, InputDeviceKind::Touch));
            }
        }
        let clicked = !points.is_empty();
        for (at, kind) in points {
            self.map.note_device_used(kind);
            let link = self.frame.overlay.published().hit_test(at.x, at.y).map(|r| r.id.clone());
            if let Some(url) = link.filter(|id| id.starts_with("http")) {
                self.session.open_link(&url);
            }
        }
        clicked
    }

    fn carry_out(&mut self, engine: &mut Engine) {
        for request in self.session.take_requests() {
            match request {
                SessionRequest::Sound(cue) => {
                    engine.managers.audio.try_play_sfx(cue.key(), cue.volume, 0.0, cue.priority);
                }
                SessionRequest::Levels(_) => self.apply_levels(engine),
                SessionRequest::Music(call) => self.music.apply(&mut engine.managers.music, call),
                SessionRequest::OpenLink(url) => {
                    if engine.open_link(&url).is_err() {
                        self.session.notify_link_failed();
                    }
                }
                SessionRequest::Rumble(cue) => {
                    let slots: Vec<usize> = engine.input.gamepads.connected().map(|p| p.slot).collect();
                    for slot in slots {
                        engine.rumble(slot, cue.low, cue.high, cue.seconds);
                        self.rumble_requests += 1;
                    }
                }
            }
        }
        for line in self.playfield.take_log().into_iter().chain(self.music.take_log()) {
            self.session.write_log(line);
        }
    }

    fn step(&mut self, engine: &mut Engine, dt: f64) {
        let screen = self.session.current_screen();
        let wanted = self.session.settings().gamepad_profile();
        if wanted != self.profile {
            self.profile = wanted;
            self.map.set_profile(controls::profile_for(wanted));
        }
        let interval = if screen == GameScreen::HighScoreEntry { controls::NAME_ENTRY_REPEAT_INTERVAL } else { controls::REPEAT_INTERVAL };
        controls::set_menu_repeat(&mut self.map, interval);
        self.map.update(&mut engine.input, dt);
        let clicked = self.read_clicks(engine);
        let mut menu = controls::read_menu(&self.map, clicked);
        let mut play = controls::read_play(&self.map);
        if let Some(pilot) = &self.autopilot {
            if !menu.has_any_input() {
                menu = pilot.menu(&self.session);
            }
            if !play.has_any_input() {
                play = pilot.play(&self.session);
            }
        }
        self.session.update(dt, menu, play);
        if self.session.current_screen() == GameScreen::Splash {
            self.splash_time += dt;
            if splash::is_complete(self.splash_time) {
                self.session.notify_splash_complete();
            }
        }
        for (from, to) in self.session.take_screen_changes() {
            self.director.follow(to);
            if from == GameScreen::SectorBriefing && to == GameScreen::Playing {
                self.playfield.clear_flashes();
            }
            let layout = touch::layout_for(to);
            if touch::current_layout(&engine.input.virtual_controls) != Some(layout) {
                touch::apply_layout(&mut engine.input.virtual_controls, layout);
            }
        }
        self.director.update(dt);
        self.playfield.update(dt);
        let events = self.session.take_events();
        if !events.is_empty() {
            self.particles.emit(&mut engine.managers.particles, &events);
            self.playfield.add_flashes(&events);
        }
        let device = device_of(self.map.last_device());
        if device != self.device {
            self.device = device;
            self.session.note_device(device);
        }
        self.gamepad_status = self.describe_gamepads(engine);
        self.carry_out(engine);
    }
}

impl Game for BrixInvadersGame {
    fn on_started(&mut self, engine: &mut Engine, action: StartAction) {
        self.started = true;
        self.session.write_log(format!("started by {action:?}: sound and gamepads on"));
        self.apply_levels(engine);
        self.music.start(&mut engine.managers.music);
        self.carry_out(engine);
    }

    fn on_waiting_frame(&mut self, _engine: &mut Engine, frame: &FrameTime) {
        self.waiting_time += frame.delta;
    }

    fn on_fixed_update(&mut self, engine: &mut Engine, step: FixedUpdateStep) {
        if engine.is_waiting_for_start() {
            return;
        }
        self.step(engine, step.delta_seconds);
    }

    fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        self.frame.clear();
        if !self.started && engine.is_waiting_for_start() {
            start_splash::paint(&mut self.frame, &mut self.playfield, self.waiting_time);
        } else {
            let mut context = PaintContext {
                session: &self.session,
                frame: &mut self.frame,
                playfield: &mut self.playfield,
                device: self.device,
                profile: self.profile,
                gamepad_status: &self.gamepad_status,
            };
            self.director.paint(&mut context);
            if self.session.current_screen() == GameScreen::Splash {
                splash::paint(&mut self.frame, splash::alpha_at(self.splash_time));
            }
            self.particles.draw(&engine.managers.particles, &mut self.frame.particles);
        }
        let (world, particles, overlay) = self.frame.publish();
        engine.submit(WORLD_Z, world);
        engine.submit(PARTICLES_Z, particles);
        engine.submit(OVERLAY_Z, overlay);
    }

    fn on_paused(&mut self, _engine: &mut Engine, reasons: PauseReasons) {
        self.session.write_log(format!("engine paused ({reasons:?})"));
    }

    fn on_page_hidden(&mut self, engine: &mut Engine) {
        // The game's own pause menu is up when the player comes back (the engine pauses itself
        // meanwhile); the music pauses where it is.
        if self.session.current_screen() == GameScreen::Playing {
            self.map.simulate_press(controls::PAUSE);
        }
        self.music.page_hidden(&mut engine.managers.music);
        self.session.write_log("page hidden - engine paused");
        self.carry_out(engine);
    }

    fn on_page_shown(&mut self, engine: &mut Engine) {
        self.music.page_shown(&mut engine.managers.music);
        self.session.write_log("page shown");
        self.carry_out(engine);
    }

    fn on_link_refused(&mut self, _engine: &mut Engine, url: &str) {
        // The browser did not open the tab (asked from a gamepad press, say): the session says so on screen.
        self.session.write_log(format!("link refused: {url}"));
        self.session.notify_link_failed();
    }
}

impl std::fmt::Debug for BrixInvadersGame {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BrixInvadersGame").field("session", &self.session).field("started", &self.started).finish_non_exhaustive()
    }
}
