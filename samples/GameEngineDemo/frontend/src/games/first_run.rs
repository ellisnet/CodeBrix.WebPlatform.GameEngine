//! THE FIRST RUN: the smallest whole game on the engine. A "Game loaded... please click Continue to begin..." splash
//! drawn by the game itself (the engine ships no widgets): its Continue button is a hit region, and the click or tap
//! on it is THE START ACTION - it starts the sound and the gamepads at once. Then a ship from Kenney's
//! texture atlas flies over the playfield (it drifts by itself and the arrow keys, A / D or the left stick steer
//! it), text at two sizes, a sound on Space (or the pad's A), and music streamed from the backend through the stream
//! helper, started by the music director in `on_started`.

use codebrix_gameengine::draw::{DrawList, ImageOptions, RectangleOptions, TextAlign, TextOptions};
use codebrix_gameengine::engine::StartAction;
use codebrix_gameengine::ids::FontKey;
use codebrix_gameengine::input::actions::{InputActionMap, InputBinding, InputBindingProfile};
use codebrix_gameengine::input::gamepad::{GamepadButton, GamepadStick};
use codebrix_gameengine::input::keyboard::KeyCode;
use codebrix_gameengine::math::Color;
use codebrix_gameengine::music::{MusicTrack, MusicTransitionQuantize};
use codebrix_gameengine::presentation::RenderResolution;
use codebrix_gameengine::{Engine, EngineConfiguration, FixedUpdateStep, FrameTime, Game};

/// The playfield's size.
pub const WIDTH: f32 = 320.0;
/// The playfield's height.
pub const HEIGHT: f32 = 180.0;
/// The id of the Continue button's hit region.
pub const CONTINUE: &str = "continue";
/// Where the Continue button is (its centre, playfield pixels).
pub const CONTINUE_AT: (f32, f32) = (160.0, 110.0);
/// The Continue button's size.
pub const CONTINUE_SIZE: (f32, f32) = (110.0, 30.0);
/// The image library's key of Kenney's sheet.
pub const SHEET: &str = "space";
/// The ship's frame in the sheet.
pub const SHIP: &str = "playerShip1_blue.png";
/// The sound's key (the audio engine loads it under this name too).
pub const ZAP: &str = "zap";
/// The registered stream of the music.
pub const MUSIC_STREAM: &str = "music-a";

/// The engine's configuration for the first run.
pub fn configuration() -> EngineConfiguration {
    let mut config = EngineConfiguration { render_resolution: RenderResolution::Fixed { width: WIDTH as u32, height: HEIGHT as u32 }, clear_color: Color::rgb(8, 10, 30), ..EngineConfiguration::default() };
    config.start_gate.hit_region = Some(CONTINUE.to_string());
    config
}

/// The game.
pub struct FirstRun {
    map: InputActionMap,
    hud: DrawList,
    /// The ship's centre (playfield pixels).
    pub ship_x: f32,
    /// The ship's height.
    pub ship_y: f32,
    /// How far the keys / stick moved the ship (playfield pixels), apart from its drift.
    pub steered: f32,
    /// Sounds the game asked for, and how many the facade took.
    pub sounds_asked: u32,
    /// Sounds the facade took.
    pub sounds_played: u32,
    /// The start action, once it happened.
    pub started: Option<StartAction>,
    /// Whether the music director took the track.
    pub music_asked: bool,
    /// Fixed steps run since the start.
    pub steps: u64,
    /// Whether the assets are in (the page sets it).
    pub ready: bool,
    drift: f32,
}

impl Default for FirstRun {
    fn default() -> Self {
        FirstRun::new()
    }
}

impl FirstRun {
    /// The game before the start.
    pub fn new() -> FirstRun {
        let profile = InputBindingProfile::new("Classic")
            .bind("Left", [InputBinding::key(KeyCode::ArrowLeft), InputBinding::key(KeyCode::KeyA)])
            .bind("Right", [InputBinding::key(KeyCode::ArrowRight), InputBinding::key(KeyCode::KeyD)])
            .bind("Sound", [InputBinding::key(KeyCode::Space), InputBinding::gamepad_button(GamepadButton::A)]);
        FirstRun { map: InputActionMap::new(profile), hud: DrawList::new(), ship_x: WIDTH / 2.0, ship_y: 120.0, steered: 0.0, sounds_asked: 0, sounds_played: 0, started: None, music_asked: false, steps: 0, ready: false, drift: 0.0 }
    }
}

impl Game for FirstRun {
    fn on_started(&mut self, engine: &mut Engine, action: StartAction) {
        self.started = Some(action);
        // The music starts with the game: the sound engine was started by this very click.
        self.music_asked = engine.managers.music.play(MusicTrack::stream("title", MUSIC_STREAM).with_looping(true), 1.0, MusicTransitionQuantize::Immediate).is_ok();
    }

    fn on_fixed_update(&mut self, engine: &mut Engine, step: FixedUpdateStep) {
        self.map.update(&mut engine.input, step.delta_seconds);
        self.steps += 1;
        let push = self.map.get_axis("Left", "Right", Some(GamepadStick::Left), false) * 120.0 * step.delta_seconds as f32;
        self.steered += push;
        self.drift += step.delta_seconds as f32;
        self.ship_x = (self.ship_x + push).clamp(20.0, WIDTH - 20.0);
        self.ship_y = 115.0 + 10.0 * (self.drift * 1.5).sin();
        if self.map.was_pressed("Sound") {
            self.sounds_asked += 1;
            if engine.managers.audio.try_play_sfx(ZAP, 0.8, (self.ship_x / WIDTH - 0.5) * 1.6, 0) {
                self.sounds_played += 1;
            }
            let _ = engine.rumble(0, 0.5, 0.25, 0.12);
        }
    }

    fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        let ui = FontKey::new("ui");
        let hud = &mut self.hud;
        hud.clear();
        // A field of stars that does not need any picture.
        for i in 0..40 {
            let x = (i as f32 * 73.0) % WIDTH;
            let y = (i as f32 * 37.0 + engine.time() as f32 * (8.0 + (i % 5) as f32 * 6.0)) % HEIGHT;
            hud.rectangle(x, y, 1.5, 1.5, Color::rgb(200, 210, 255), RectangleOptions::default());
        }
        if engine.is_waiting_for_start() {
            // No text before the font is in (the engine would warn that the font is missing).
            if self.ready {
                hud.text("Game loaded... please click Continue to begin...", WIDTH / 2.0, 60.0, &ui, 12.0, Color::WHITE, TextOptions::default());
                let (x, y) = CONTINUE_AT;
                let (w, h) = CONTINUE_SIZE;
                hud.rectangle(x, y, w, h, Color::rgb(60, 90, 200), RectangleOptions { stroke: Color::WHITE, stroke_width: 1.0, corner_radius: 6.0, ..RectangleOptions::default() });
                hud.text("Continue", x, y, &ui, 14.0, Color::WHITE, TextOptions::default());
                hud.hit_region(x, y, w, h, CONTINUE);
            }
        } else {
            hud.image(&engine.managers.images, SHEET, Some(SHIP), self.ship_x, self.ship_y, 40.0, 30.0, ImageOptions::default());
            hud.text("The engine runs", 8.0, 12.0, &ui, 14.0, Color::YELLOW, TextOptions { align: TextAlign::Left, ..TextOptions::default() });
            hud.text("Arrows or A / D steer the ship, Space plays a sound", 8.0, 28.0, &ui, 9.0, Color::WHITE, TextOptions { align: TextAlign::Left, ..TextOptions::default() });
            let line = format!("time {:.1} s   sounds {}   music {}", engine.time(), self.sounds_played, if engine.managers.music.is_playing() { "playing" } else { "-" });
            hud.text(&line, 8.0, HEIGHT - 10.0, &ui, 9.0, Color::rgb(160, 200, 255), TextOptions { align: TextAlign::Left, ..TextOptions::default() });
        }
        let snapshot = hud.publish();
        engine.submit(10, snapshot);
    }
}
