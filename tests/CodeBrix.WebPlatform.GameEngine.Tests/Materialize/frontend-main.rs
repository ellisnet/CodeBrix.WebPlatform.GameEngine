//! The test frontend of the real-materialize tests: it names the first-party crate
//! codebrix-gameengine (and dioxus, as a frontend that shows the game does) and uses the engine's
//! public API the way a game does - a `Game` with an input action map, a HUD draw list with text,
//! shapes, an image and the "Continue" hit region of the start action, music through the music
//! director, a sound effect, rumble, fullscreen, a link - and the BROWSER MODULE: the game host,
//! the `GameCanvas` component with a layer of the game's own over it, fonts from bytes, images
//! from PNG bytes, asynchronous asset loading with progress, a streamed music track registered
//! with the stream helper's two closures (stand-ins for the generated client's ranged read and
//! download), the sound bridge, a pixel-frame (Mode B) host, and the platform's shared timeline
//! registry. So `cargo check --offline --target wasm32-unknown-unknown` proves that a frontend
//! builds with the crate from the materialized vendor folder alone. It is compiled, never run.

use std::cell::RefCell;
use std::rc::Rc;

use codebrix_gameengine::assets::{AssetKind, AssetLoader, LoadProgress};
use codebrix_gameengine::audio::stream::{RangeReply, StreamByteRange, StreamFile};
use codebrix_gameengine::browser::codebrix_audio::browser::EngineOptions;
use codebrix_gameengine::browser::codebrix_webgpu::{CanvasFrame, CanvasRenderer, RendererHandle};
use codebrix_gameengine::browser::{asset_fetch, load_assets, AudioBridge, GameCanvas, GameFonts, GameHost, GameHostOptions, HostAudio, StreamDownload, StreamSource};
use codebrix_gameengine::browser_support::pixel_frames::PixelFrameHost;
use codebrix_gameengine::draw::{CircleOptions, DrawList, RectangleOptions, TextAlign, TextBoxOptions, TextOptions};
use codebrix_gameengine::draw::text::TextLayout;
use codebrix_gameengine::engine::StartAction;
use codebrix_gameengine::ids::FontKey;
use codebrix_gameengine::input::actions::{InputActionMap, InputBinding, InputBindingProfile};
use codebrix_gameengine::input::gamepad::{GamepadButton, GamepadStick};
use codebrix_gameengine::input::keyboard::KeyCode;
use codebrix_gameengine::math::Color;
use codebrix_gameengine::music::{MusicTrack, MusicTransitionQuantize};
use codebrix_gameengine::presentation::{RenderResolution, RenderScalingFilter};
use codebrix_gameengine::{Engine, EngineConfiguration, FixedUpdateStep, FrameTime, Game};
use dioxus::prelude::*;

/// A small game on the engine.
struct DemoGame {
    map: InputActionMap,
    hud: DrawList,
    x: f32,
    started: bool,
    /// The game's fonts (to lay a text box out before drawing it).
    fonts: Option<GameFonts>,
}

impl DemoGame {
    fn new() -> DemoGame {
        let profile = InputBindingProfile::new("Classic")
            .bind("Left", [InputBinding::key(KeyCode::ArrowLeft), InputBinding::key(KeyCode::KeyA)])
            .bind("Right", [InputBinding::key(KeyCode::ArrowRight), InputBinding::key(KeyCode::KeyD)])
            .bind("Fire", [InputBinding::key(KeyCode::Space), InputBinding::gamepad_button(GamepadButton::A)])
            .bind("Fullscreen", [InputBinding::key(KeyCode::KeyF)])
            .bind("Credits", [InputBinding::key(KeyCode::KeyC), InputBinding::gamepad_button(GamepadButton::Back)]);
        DemoGame { map: InputActionMap::new(profile), hud: DrawList::new(), x: 160.0, started: false, fonts: None }
    }
}

impl Game for DemoGame {
    fn on_started(&mut self, engine: &mut Engine, _action: StartAction) {
        self.started = true;
        let _ = engine.managers.music.play(MusicTrack::stream("title", "title-music").with_looping(true), 1.0, MusicTransitionQuantize::Immediate);
        engine.set_wake_lock(true);
    }

    fn on_fixed_update(&mut self, engine: &mut Engine, step: FixedUpdateStep) {
        self.map.update(&mut engine.input, step.delta_seconds);
        self.x += self.map.get_axis("Left", "Right", Some(GamepadStick::Left), false) * 2.0;
        if self.map.was_pressed("Fire") {
            engine.managers.audio.try_play_sfx("fire", 1.0, 0.0, 0);
            let _ = engine.rumble(0, 0.6, 0.3, 0.15);
        }
        if self.map.was_pressed("Fullscreen") {
            engine.request_fullscreen(true);
        }
        if self.map.was_pressed("Credits") {
            let _ = engine.open_link("https://example.org/credits");
        }
    }

    fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        let ui = FontKey::new("ui");
        self.hud.clear();
        self.hud.rectangle(160.0, 170.0, 320.0, 20.0, Color::from_argb(0xC010_1830), RectangleOptions { corner_radius: 4.0, ..RectangleOptions::default() });
        self.hud.circle(self.x, 120.0, 8.0, Color::YELLOW, CircleOptions { stroke: Color::WHITE, stroke_width: 1.0, ..CircleOptions::default() });
        self.hud.text("SCORE 0", 8.0, 170.0, &ui, 12.0, Color::WHITE, TextOptions { align: TextAlign::Left, ..TextOptions::default() });
        let wrapped = TextBoxOptions { align: TextAlign::Right, max_lines: Some(3), shrink_to_fit: Some(6.0), ..TextBoxOptions::default() };
        self.hud.text_box("A paragraph wrapped in its box", 200.0, 150.0, 110.0, &ui, 9.0, Color::WHITE, wrapped);
        if let Some(fonts) = &self.fonts {
            let laid = fonts.clone().layout_box(&ui, 9.0, "A paragraph wrapped in its box", 110.0, &wrapped);
            self.hud.hit_region_rect(laid.bounds(200.0, 150.0), "paragraph");
        }
        if engine.is_waiting_for_start() {
            self.hud.rectangle(160.0, 90.0, 120.0, 32.0, Color::CORNFLOWER_BLUE, RectangleOptions::default());
            self.hud.text("Continue", 160.0, 90.0, &ui, 16.0, Color::WHITE, TextOptions::default());
            self.hud.hit_region(160.0, 90.0, 120.0, 32.0, "continue");
        }
        let _ = self.hud.image(&engine.managers.images, "hero", None, self.x, 140.0, 16.0, 16.0, Default::default());
        let snapshot = self.hud.publish();
        engine.submit(10, snapshot);
    }
}

/// A layer of the game's own over the engine's (a fade drawn with the canvas crate directly).
struct Overlay;

impl CanvasRenderer for Overlay {
    fn render(&mut self, frame: &mut CanvasFrame<'_>) {
        let _ = frame.info.time;
    }
}

/// Stand-ins for the client functions the platform generates for `[WireFile(CanSeek = true)]`
/// actions (`<name>_range` and `<name>_stream_from`); here they answer from bytes in memory.
fn music_file() -> Rc<Vec<u8>> {
    Rc::new(vec![0u8; 4096])
}

async fn music_range(file: Rc<Vec<u8>>, range: StreamByteRange) -> Result<RangeReply, String> {
    let total = file.len() as u64;
    let (start, end) = range.resolve(total).ok_or("outside the file")?;
    Ok(RangeReply { start, bytes: file[start as usize..end as usize].to_vec(), total_size: Some(total), etag: Some("\"v1\"".to_string()) })
}

async fn music_stream_from(file: Rc<Vec<u8>>, offset: u64) -> Result<StreamDownload, String> {
    let mut pieces: Vec<Vec<u8>> = file[offset as usize..].chunks(1024).map(|c| c.to_vec()).collect();
    pieces.reverse();
    Ok(StreamDownload { etag: Some("\"v1\"".to_string()), next_chunk: Box::new(move || {
        let piece = pieces.pop();
        Box::pin(async move { piece.map(Ok) })
    }) })
}

async fn fetch_asset(key: String) -> Result<Vec<u8>, String> {
    Ok(key.into_bytes())
}

/// Loads the game's assets: fonts, an image, sounds, the streamed music.
async fn load_everything(host: GameHost, fonts: GameFonts, audio: Option<AudioBridge>, mut progress: Signal<f64>) {
    let loader = Rc::new(RefCell::new(AssetLoader::new()));
    for (key, kind) in [("ui.ttf", AssetKind::Font), ("hero.png", AssetKind::Image), ("launch.flac", AssetKind::Audio)] {
        let _ = loader.borrow_mut().enqueue(key, kind);
    }
    let done: LoadProgress = load_assets(loader.clone(), asset_fetch(|r| fetch_asset(r.key)), move |p| progress.set(p.fraction)).await;
    if done.failed > 0 {
        return;
    }
    if let Some(bytes) = loader.borrow_mut().take_bytes("ui.ttf") {
        let _ = fonts.add_font("ui", bytes);
    }
    if let Some(bytes) = loader.borrow_mut().take_bytes("hero.png") {
        if let Ok(texture) = host.load_image("hero", &bytes, None) {
            host.with_engine(|e| {
                let region = codebrix_gameengine::draw::ImageRegion::new(texture, codebrix_gameengine::math::RectangleF::new(0.0, 0.0, 16.0, 16.0));
                e.managers.images.add_image("hero", None, region);
            });
        }
    }
    if let Some(audio) = audio {
        if let Some(bytes) = loader.borrow_mut().take_bytes("launch.flac") {
            let _ = audio.engine().load_sound("fire", &bytes, Default::default()).await;
            host.with_engine(|e| e.managers.audio.register_sound("fire", "fire"));
        }
        let file = music_file();
        let (a, b) = (file.clone(), file.clone());
        audio.register_stream("title-music", StreamSource::new(StreamFile::Seekable { size: file.len() as u64 }, move |r| music_range(a.clone(), r), move |o| music_stream_from(b.clone(), o)));
    }
}

#[component]
fn App() -> Element {
    let host = use_hook(|| {
        let mut config = EngineConfiguration::default();
        config.render_resolution = RenderResolution::Fixed { width: 320, height: 180 };
        config.scaling_filter = RenderScalingFilter::NearestNeighbor;
        config.start_gate.hit_region = Some("continue".to_string());
        let options = GameHostOptions { audio: HostAudio::Create(Box::new(EngineOptions::default())), ..GameHostOptions::default() };
        GameHost::with_options(config, DemoGame::new(), options)
    });
    let overlay = use_hook(|| RendererHandle::new(Overlay));
    let progress = use_signal(|| 0.0f64);
    {
        let host = host.clone();
        use_future(move || load_everything(host.clone(), host.fonts(), host.audio(), progress));
    }
    let stats = host.stats();
    let started = host.with_game(|g: &mut DemoGame, _e| g.started).unwrap_or(false);
    let _registered = codebrix_webplatform::timeline::clock_provider().is_some();
    let mut mode_b = PixelFrameHost::new();
    let _ = mode_b.draw(None);
    rsx! {
        p { "Loading: {progress}  frames: {stats.frames}  started: {started}" }
        GameCanvas { host: host.clone(), class: "game", canvas_class: "game-canvas", label: "The game", over: vec![overlay.clone()] }
    }
}

fn main() {
    dioxus::launch(App);
}
