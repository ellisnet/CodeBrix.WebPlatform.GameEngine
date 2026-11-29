//! [`GameHost`] (the engine, the game and the page's services of one game canvas, shared),
//! [`EngineLayer`] (the canvas layer that drives the engine from animation frames and hands it
//! the canvas's input) and [`GameCanvas`] (the one Dioxus component: the canvas host's
//! `WebGpuCanvas` with the engine's layer, inside a WebGPU boundary that shows the "WebGPU is not
//! available" message where there is none).
//!
//! THE START ACTION. The engine reports the click, tap or key that starts the game from
//! `handle_input`, and its requests are waiting then: the layer carries them out BEFORE the
//! canvas's DOM event handler returns - `StartAudio` starts the page's `AudioEngine` inside that
//! same handler (a browser lets sound start only there), and the engine begins reading gamepads.
//!
//! ONE RENDERER PER HOST. The GPU side of the engine (its textures, render targets, glyph atlas
//! and sprite batch: [`GameRenderer`]) belongs to the HOST, not to a canvas: a host shown again by
//! a new [`GameCanvas`] (a route away and back with the host kept, a new `key`) draws on with what
//! it uploaded, and the canvas that went away lets go of its layer. A new renderer is made only
//! for another GPU device (textures registered before then must be registered again: the
//! engine's registry hands pixels over once).

use std::any::Any;
use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::{Rc, Weak};
use std::sync::atomic::{AtomicU32, Ordering};

use codebrix_audio::browser::{AudioEngine, EngineOptions};
use codebrix_webgpu::text::GlyphAtlasOptions;
use codebrix_webgpu::{use_gpu, CanvasClock, CanvasFrame, CanvasInput, CanvasLayers, CanvasRenderer, CanvasTarget, GpuContext, ModifierKeys, PointerButton, PointerKind as CanvasPointerKind, RendererHandle, WebGpuBoundary, WebGpuCanvas, WebGpuUnavailable};
use codebrix_webgpu_graphics::GraphicsContext;
use dioxus::prelude::*;

use super::assets::BrowserImageDecoder;
use super::audio::AudioBridge;
use super::gamepads::BrowserGamepads;
use super::page::{use_console_log, PageRequestOutcome, PageServices, PageSignal, WakeLockStatus};
use super::renderer::{GameRenderer, RenderStats};
use super::text::GameFonts;
use crate::assets::decode_texture;
use crate::browser_support::frames::{canvas_geometry, frame_time, AudioTicks};
use crate::browser_support::keys::should_prevent_default;
use crate::browser_support::links::LinkOutcome;
use crate::config::EngineConfiguration;
use crate::engine::{Engine, Game, PageRequest, PlatformRequest, StartAction};
use crate::error::EngineError;
use crate::ids::TextureId;
use crate::input::keyboard::KeyCode;
use crate::input::mouse::MouseButton;
use crate::input::{InputEvent, Modifiers, PointerKind};
use crate::logging;
use crate::math::Color;

/// A game the host can also hand back by its own type ([`GameHost::with_game`]). Every
/// `Game + 'static` is one.
pub trait AnyGame: Game + Any {
    /// The game as the engine's trait object.
    fn as_game(&mut self) -> &mut dyn Game;
    /// The game as `Any`, to reach its own type.
    fn as_any(&mut self) -> &mut dyn Any;
}

impl<T: Game + Any> AnyGame for T {
    fn as_game(&mut self) -> &mut dyn Game {
        self
    }

    fn as_any(&mut self) -> &mut dyn Any {
        self
    }
}

/// Where the host's sound comes from.
pub enum HostAudio {
    /// The host makes the page's ONE audio engine with these options. With the engine waiting for
    /// the start action, `start_on_first_action` is turned off: the start action starts it.
    Create(Box<EngineOptions>),
    /// The application made the page's audio engine already: the host uses it.
    Use(AudioEngine),
    /// No sound (the engine's sound facade and music director play nothing).
    Off,
}

/// How a [`GameHost`] is made.
pub struct GameHostOptions {
    /// The sound (default: the host makes the audio engine).
    pub audio: HostAudio,
    /// Send the engine's log to the browser's console (default true).
    pub console_log: bool,
    /// The glyph atlas of the game's text.
    pub glyph_atlas: GlyphAtlasOptions,
    /// Whether the host drives the audio engine (default true): its canvas layer calls
    /// `AudioEngine::tick` with every animation frame's timestamp - once per frame for the page,
    /// however many game canvases share the engine. Turn it off only when the application drives
    /// that engine itself (its own `tick` per frame, or `run_frame_loop`): a page has ONE loop.
    pub tick_audio: bool,
}

impl Default for GameHostOptions {
    fn default() -> Self {
        GameHostOptions { audio: HostAudio::Create(Box::default()), console_log: true, glyph_atlas: GlyphAtlasOptions::default(), tick_audio: true }
    }
}

thread_local! {
    /// The animation frame each audio engine of the page was last ticked for, by its audio context.
    static AUDIO_TICKS: RefCell<AudioTicks<wasm_bindgen::JsValue>> = RefCell::new(AudioTicks::new());
}

/// What a host has done (for a self-test or a statistics line).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HostStats {
    /// Animation frames run.
    pub frames: u64,
    /// The start action, once it happened.
    pub started_by: Option<StartAction>,
    /// Whether the audio engine was asked to start inside the start action's event handler.
    pub audio_start_asked_in_event: bool,
    /// Whether the audio engine was asked to start inside the start action's event handler AND
    /// runs (the outcome: a browser may refuse even then; it is asked again at the next click, tap
    /// or key).
    pub audio_started_in_event: bool,
    /// Input events handed to the engine.
    pub input_events: u64,
    /// Key presses kept from the page (claimed keys).
    pub keys_kept_from_page: u64,
    /// External links the browser opened.
    pub links_opened: u64,
    /// External links that were not opened (the browser refused the tab, or the address is not
    /// a web page); each was reported to the game (`Game::on_link_refused`).
    pub links_refused: u64,
    /// Fullscreen / pointer-lock requests not made because the page had no user activation (a
    /// gamepad press, say); each was reported to the game (`Game::on_page_request_refused`).
    pub page_requests_refused: u64,
    /// Engine layers alive (made by [`GameHost::engine_layer`] and not yet dropped): 1 while one
    /// canvas shows the host - a canvas that went away lets go of its layer.
    pub live_layers: usize,
    /// Times the canvas showing the host was mounted.
    pub mounts: u64,
    /// GPU renderers made (one per GPU device: a canvas mounted again reuses the host's).
    pub renderers_made: u64,
    /// Whether the GPU device was lost (the browser's reason is on the console; nothing is drawn
    /// until the application makes a new device).
    pub device_lost: bool,
    /// Frames drawn without their text because it did not fit the glyph atlas.
    pub frames_without_text: u64,
    /// What the last frame drew.
    pub last_render: RenderStats,
}

struct HostState {
    engine: Engine,
    game: Box<dyn AnyGame>,
    audio: Option<AudioBridge>,
    tick_audio: bool,
    fonts: GameFonts,
    page: PageServices,
    claimed: HashSet<KeyCode>,
    stats: HostStats,
    /// The GPU side, shared by every mount of the host (see ONE RENDERER PER HOST).
    renderer: Option<GameRenderer>,
    renderer_context: Option<GpuContext>,
    /// The mount whose layer drives the engine (the newest).
    current_mount: u64,
    next_mount: u64,
}

impl Drop for HostState {
    /// A host that goes away (its page was left) stops the sounds and streams its engine started:
    /// with a shared audio engine (`HostAudio::Use`) they would otherwise play on with nobody to
    /// stop them.
    fn drop(&mut self) {
        if let Some(bridge) = self.audio.as_ref() {
            bridge.stop_all(0.05);
        }
    }
}

/// The engine, the game and the page services of ONE game canvas: a shared handle (clones are
/// the same host; two handles are equal when they are the same host). Make it once in the page
/// (`use_hook`) and pass it to [`GameCanvas`].
///
/// RE-ENTRANCY: the host is busy while the engine runs a frame or handles an event, and the
/// game's callbacks run then. Every method that reaches the engine answers `None` (or an error)
/// while it is busy, so call the host from the page's own code (event handlers of panes, async
/// loading), never from inside a `Game` callback - there the game already has `&mut Engine`.
#[derive(Clone)]
pub struct GameHost {
    inner: Rc<RefCell<HostState>>,
    /// Held OUTSIDE the busy state: shared handles that never need the engine.
    fonts: GameFonts,
    audio: Option<AudioBridge>,
    layers: Rc<RefCell<Option<CanvasLayers>>>,
    layer_tokens: Rc<RefCell<Vec<Weak<()>>>>,
}

impl PartialEq for GameHost {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.inner, &other.inner)
    }
}

impl GameHost {
    /// A host with the default options: the engine made from `config`, the game, the page's audio
    /// engine made here, the console log, gamepads read through the browser.
    pub fn new(config: EngineConfiguration, game: impl Game + 'static) -> GameHost {
        GameHost::with_options(config, game, GameHostOptions::default())
    }

    /// A host with options.
    pub fn with_options(config: EngineConfiguration, game: impl Game + 'static, options: GameHostOptions) -> GameHost {
        GameHost::with_game_factory(config, options, move |_| game)
    }

    /// A host whose game is made OVER ITS ENGINE: the host makes the engine (with the gamepad
    /// source and the sound output in place), then calls `make_game(&mut engine)` once - for a game
    /// that registers its sounds, makes its particle surfaces or lays out its on-screen controls
    /// as it is made - and keeps what it returns.
    pub fn with_game_factory<G: Game + 'static>(config: EngineConfiguration, options: GameHostOptions, make_game: impl FnOnce(&mut Engine) -> G) -> GameHost {
        if options.console_log {
            use_console_log();
        }
        let waits = config.wait_for_start_action;
        let mut engine = Engine::new(config);
        engine.set_gamepad_source(Box::new(BrowserGamepads::new()));
        let audio_engine = match options.audio {
            HostAudio::Create(mut o) => {
                if waits {
                    o.start_on_first_action = false;
                }
                match AudioEngine::new(*o) {
                    Ok(a) => Some(a),
                    Err(e) => {
                        logging::warn(&format!("the audio engine could not be made: {e}; the game plays no sound"));
                        None
                    }
                }
            }
            HostAudio::Use(a) => Some(a),
            HostAudio::Off => None,
        };
        let audio = audio_engine.map(AudioBridge::new);
        if let Some(bridge) = audio.as_ref() {
            let shared = bridge.shared_output();
            engine.managers.audio.set_output(shared.clone());
            engine.managers.music.set_output(shared);
        }
        let game = make_game(&mut engine);
        let fonts = GameFonts::new(options.glyph_atlas);
        GameHost {
            inner: Rc::new(RefCell::new(HostState {
                engine,
                game: Box::new(game),
                audio: audio.clone(),
                tick_audio: options.tick_audio,
                fonts: fonts.clone(),
                page: PageServices::new(),
                claimed: HashSet::new(),
                stats: HostStats::default(),
                renderer: None,
                renderer_context: None,
                current_mount: 0,
                next_mount: 1,
            })),
            fonts,
            audio,
            layers: Rc::new(RefCell::new(None)),
            layer_tokens: Rc::new(RefCell::new(Vec::new())),
        }
    }

    /// Runs `f` with the engine; `None` while the host is busy (see RE-ENTRANCY).
    pub fn with_engine<R>(&self, f: impl FnOnce(&mut Engine) -> R) -> Option<R> {
        let mut s = self.inner.try_borrow_mut().ok()?;
        let r = f(&mut s.engine);
        let requests = s.engine.take_platform_requests();
        carry_out(&mut s, requests, false);
        Some(r)
    }

    /// Runs `f` with the game, as its own type `G`, and the engine; `None` while busy or when the
    /// game is not a `G`.
    pub fn with_game<G: Game + 'static, R>(&self, f: impl FnOnce(&mut G, &mut Engine) -> R) -> Option<R> {
        let mut s = self.inner.try_borrow_mut().ok()?;
        let state = &mut *s;
        let game = state.game.as_any().downcast_mut::<G>()?;
        let r = f(game, &mut state.engine);
        let requests = state.engine.take_platform_requests();
        carry_out(state, requests, false);
        Some(r)
    }

    /// The game's fonts (add each with `add_font(key, bytes)`; text commands name the key). It
    /// never waits for the engine, so it may be called at any time - from a `Game` callback too.
    pub fn fonts(&self) -> GameFonts {
        self.fonts.clone()
    }

    /// The sound bridge (`None` without sound): its `engine()` loads sounds; `register_stream`
    /// registers streamed music with the game's two closures. It never waits for the engine (a
    /// game that keeps a host clone may register a stream from a `Game` callback).
    pub fn audio(&self) -> Option<AudioBridge> {
        self.audio.clone()
    }

    /// The canvas's layers while a canvas shows the host (add a layer of the game's own under or
    /// over the engine's at any time); `None` before the canvas is in the page and after it went
    /// away. It never waits for the engine.
    pub fn layers(&self) -> Option<CanvasLayers> {
        self.layers.borrow().clone()
    }

    /// Decodes a PNG or JPEG file's bytes into a texture of the engine's registry under a name
    /// (replacing a texture of that name), with an optional mask colour made transparent.
    pub fn load_image(&self, name: &str, bytes: &[u8], mask: Option<Color>) -> Result<TextureId, EngineError> {
        let mut s = self.inner.try_borrow_mut().map_err(|_| EngineError::InvalidState("the game host is busy (running a frame); load images from the page's own code".to_string()))?;
        decode_texture(&mut BrowserImageDecoder, &mut s.engine.managers.textures, name, bytes, mask)
    }

    /// Starts the engine without a start action (the application had a user action already);
    /// sound starts at once if the browser allows it, else at the page's next click, tap or key.
    pub fn start_now(&self) -> bool {
        self.with_engine(|e| e.start_now()).is_some()
    }

    /// What the host has done so far (default values while the host is busy).
    pub fn stats(&self) -> HostStats {
        let Ok(s) = self.inner.try_borrow() else { return HostStats::default() };
        let mut stats = s.stats;
        stats.audio_started_in_event = stats.audio_start_asked_in_event && self.audio.as_ref().is_some_and(|a| a.engine().audio_started());
        stats.live_layers = self.layer_tokens.borrow().iter().filter(|t| t.strong_count() > 0).count();
        stats.frames_without_text = s.renderer.as_ref().map_or(0, |r| r.text_policy().frames_without_text);
        stats
    }

    /// Where the screen wake lock stands (default values while the host is busy).
    pub fn wake_lock_status(&self) -> WakeLockStatus {
        self.inner.try_borrow().map(|s| s.page.wake_lock_status()).unwrap_or_default()
    }


    /// Whether the page shows the game (or something) fullscreen.
    pub fn is_fullscreen(&self) -> bool {
        self.inner.try_borrow().map(|s| s.page.is_fullscreen()).unwrap_or(false)
    }

    /// Whether the pointer is locked to the game's canvas.
    pub fn is_pointer_locked(&self) -> bool {
        self.inner.try_borrow().map(|s| s.page.is_pointer_locked()).unwrap_or(false)
    }

    /// The engine's canvas layer (a [`GameCanvas`] makes it). An application that builds its own
    /// `WebGpuCanvas` puts this handle among its layers AND calls [`mount`](Self::mount) with the
    /// canvas's id once the canvas is in the page: without it there are no page services - no
    /// pause when the page is hidden, no key release when the focus leaves, and fullscreen,
    /// pointer lock and cursor hiding do nothing (a warning says so once).
    ///
    /// The NEWEST layer drives the engine: a layer made before it (a canvas that is going away)
    /// draws and hears nothing. Layers share the host's renderer, so a host shown again by a new
    /// canvas keeps its textures and render targets.
    ///
    /// The layer holds the host WEAKLY (the host keeps the canvas's layers, so a strong handle both
    /// ways would keep the engine, the game and the page listeners alive for ever after the page
    /// left): keep the host itself as long as the canvas shows it (`use_hook` in the page does);
    /// once the last [`GameHost`] handle is dropped the layer draws and hears nothing.
    pub fn engine_layer(&self) -> RendererHandle {
        let mount = self.inner.try_borrow_mut().map(|mut s| {
            let m = s.next_mount;
            s.next_mount += 1;
            s.current_mount = m;
            m
        });
        let token = Rc::new(());
        {
            let mut tokens = self.layer_tokens.borrow_mut();
            tokens.retain(|t| t.strong_count() > 0);
            tokens.push(Rc::downgrade(&token));
        }
        RendererHandle::new(EngineLayer { host: Rc::downgrade(&self.inner), mount: mount.unwrap_or(0), _token: token })
    }

    /// Tells the host where its canvas (by id) and the element around it are, and attaches the
    /// page listeners (visibility, window focus, the canvas losing the keyboard focus).
    /// [`GameCanvas`] calls it.
    pub fn mount(&self, canvas_id: &str, container: Option<web_sys::Element>) {
        let weak = Rc::downgrade(&self.inner);
        let Ok(mut s) = self.inner.try_borrow_mut() else { return };
        s.stats.mounts += 1;
        s.page.set_elements(canvas_id, container);
        if s.page.attach(Rc::new(move |signal| page_signal(&weak, signal))) {
            s.engine.handle_input(InputEvent::PageHidden);
        }
    }

    /// The canvas of the layer made with [`engine_layer`](Self::engine_layer) went away (a
    /// [`GameCanvas`] calls it when it is dropped): the host forgets that canvas's layers and its
    /// page listeners, unless a newer canvas shows the host already. The engine, the game, the
    /// textures and the render targets stay.
    fn unmount(&self, layers: &CanvasLayers) {
        let mut current = self.layers.borrow_mut();
        if current.as_ref().is_some_and(|l| l == layers) {
            *current = None;
            if let Ok(mut s) = self.inner.try_borrow_mut() {
                s.page.detach();
            }
        }
    }

    /// Whether a key press with this physical code and these modifiers must be kept from the
    /// page (the engine claims the key; with Ctrl, Meta or Alt held - Alt+Left is Back - and for F5,
    /// F11 and F12 the press always reaches the browser, as the canvas host's own arrow keys and
    /// Space do with Alt, Ctrl or Meta). The engine's canvas layer answers the canvas host's
    /// `claims_key` with it.
    pub fn keeps_key_from_page(&self, code: &str, modifiers: Modifiers) -> bool {
        keeps_key(&self.inner, code, modifiers)
    }

    fn set_layers(&self, layers: CanvasLayers) {
        *self.layers.borrow_mut() = Some(layers);
    }
}

fn keeps_key(inner: &Rc<RefCell<HostState>>, code: &str, modifiers: Modifiers) -> bool {
    let Ok(mut s) = inner.try_borrow_mut() else { return false };
    let keep = should_prevent_default(code, modifiers, &|k| s.claimed.contains(&k));
    if keep {
        s.stats.keys_kept_from_page += 1;
    }
    keep
}

fn page_signal(weak: &Weak<RefCell<HostState>>, signal: PageSignal) {
    let Some(inner) = weak.upgrade() else { return };
    let Ok(mut s) = inner.try_borrow_mut() else { return };
    let event = match signal {
        PageSignal::Hidden => InputEvent::PageHidden,
        PageSignal::Shown => InputEvent::PageShown,
        PageSignal::FocusLost => InputEvent::FocusLost,
        PageSignal::FocusGained => InputEvent::FocusGained,
        PageSignal::CanvasFocusLeft => {
            // The key-up of a key held now goes to the element that took the focus: let go of
            // what is held, without a pause and without telling the game the focus was lost.
            s.engine.release_held_input();
            return;
        }
    };
    let state = &mut *s;
    state.engine.handle_input(event);
    // No animation frame runs while the page is hidden: the game hears of it NOW (and a music
    // pause or duck it asks for reaches the output now), not when the page is shown again.
    state.engine.deliver_notices_now(state.game.as_game());
    let requests = state.engine.take_platform_requests();
    carry_out(state, requests, false);
}

/// Carries out the engine's platform requests. `in_event`: inside a user action's DOM handler
/// (the start action, fullscreen and pointer lock need one).
fn carry_out(s: &mut HostState, requests: Vec<PlatformRequest>, in_event: bool) {
    for request in requests {
        match request {
            PlatformRequest::StartAudio => {
                if let Some(bridge) = s.audio.as_ref() {
                    let engine = bridge.engine();
                    engine.start();
                    // The browser may refuse even inside a user action: then sound starts at the
                    // next click, tap or key (this detaches itself once sound runs).
                    engine.start_on_first_user_action();
                    if in_event {
                        s.stats.audio_start_asked_in_event = true;
                    }
                }
            }
            PlatformRequest::StartGamepads => logging::log(logging::LogLevel::Information, "the start action happened: gamepads are read from now on (press a button on a pad to show it to the browser)"),
            PlatformRequest::SetFullscreen(on) => {
                if s.page.set_fullscreen(on, in_event) == PageRequestOutcome::NeedsUserAction {
                    refuse_request(s, PageRequest::Fullscreen);
                }
            }
            PlatformRequest::SetPointerLock(on) => {
                if s.page.set_pointer_lock(on, in_event) == PageRequestOutcome::NeedsUserAction {
                    refuse_request(s, PageRequest::PointerLock);
                }
            }
            PlatformRequest::SetCursorHidden(hidden) => s.page.set_cursor_hidden(hidden),
            PlatformRequest::SetWakeLock(on) => s.page.set_wake_lock(on),
            PlatformRequest::OpenLink(url) => {
                let outcome = s.page.open_link(&url);
                if outcome == LinkOutcome::Opened {
                    s.stats.links_opened += 1;
                } else {
                    // The game hears of it (Game::on_link_refused) at the next frame.
                    s.stats.links_refused += 1;
                    s.engine.report_link_refused(&url);
                }
            }
            PlatformRequest::KeyClaimsChanged => s.claimed = s.engine.input.keyboard.claimed_keys().into_iter().collect(),
        }
    }
}

/// A request that needs a user activation was not made: the game hears of it at the next frame.
fn refuse_request(s: &mut HostState, request: PageRequest) {
    s.stats.page_requests_refused += 1;
    logging::log(logging::LogLevel::Information, &format!("{request:?} was not asked of the browser: the page has no user activation (a click, tap or key press - a gamepad press is none); the game was told"));
    s.engine.report_page_request_refused(request);
}

fn mouse_button(button: PointerButton) -> MouseButton {
    match button {
        PointerButton::Primary => MouseButton::Left,
        PointerButton::Secondary => MouseButton::Right,
        PointerButton::Middle => MouseButton::Middle,
        PointerButton::Back => MouseButton::Back,
        PointerButton::Forward => MouseButton::Forward,
        _ => MouseButton::Other,
    }
}

fn pointer_kind(kind: CanvasPointerKind) -> PointerKind {
    match kind {
        CanvasPointerKind::Pen => PointerKind::Pen,
        CanvasPointerKind::Touch => PointerKind::Touch,
        _ => PointerKind::Mouse,
    }
}

fn modifiers_of(m: codebrix_webgpu::ModifierKeys) -> Modifiers {
    Modifiers { shift: m.shift, ctrl: m.ctrl, alt: m.alt, meta: m.meta }
}

/// The canvas's input as the engine's: the events' own modifiers; a cancelled pointer (the browser
/// took it over: a touch turned into a scroll, a pen left the screen) as the engine's CANCEL, so
/// that it never counts as a click, a tap or the start action; and under pointer lock a move as
/// the browser's own movement as well. One canvas event can be two engine events.
fn engine_events(input: &CanvasInput) -> Vec<InputEvent> {
    match input {
        CanvasInput::PointerDown { x, y, pointer_id, button, buttons, kind, modifiers, .. } => {
            vec![InputEvent::PointerDown { pointer_id: *pointer_id as i64, kind: pointer_kind(*kind), button: mouse_button(*button), buttons: buttons.bits(), x: *x as f32, y: *y as f32, modifiers: modifiers_of(*modifiers) }]
        }
        CanvasInput::PointerMove { x, y, pointer_id, buttons, kind, modifiers, movement_x, movement_y, pointer_locked, .. } => {
            let mut out = vec![InputEvent::PointerMove { pointer_id: *pointer_id as i64, kind: pointer_kind(*kind), buttons: buttons.bits(), x: *x as f32, y: *y as f32, modifiers: modifiers_of(*modifiers) }];
            if *pointer_locked {
                out.push(InputEvent::RelativeMouseMove { dx: *movement_x as f32, dy: *movement_y as f32 });
            }
            out
        }
        CanvasInput::PointerUp { pointer_id, kind, cancelled: true, .. } => vec![InputEvent::PointerCancel { pointer_id: *pointer_id as i64, kind: pointer_kind(*kind) }],
        CanvasInput::PointerUp { x, y, pointer_id, button, buttons, kind, modifiers, .. } => {
            vec![InputEvent::PointerUp { pointer_id: *pointer_id as i64, kind: pointer_kind(*kind), button: mouse_button(*button), buttons: buttons.bits(), x: *x as f32, y: *y as f32, modifiers: modifiers_of(*modifiers) }]
        }
        CanvasInput::Wheel { delta_x, delta_y, .. } => vec![InputEvent::Wheel { delta_x: *delta_x as f32, delta_y: *delta_y as f32 }],
        CanvasInput::KeyDown { key, code, repeat, modifiers, .. } => vec![InputEvent::KeyDown { code: code.clone(), key: key.clone(), repeat: *repeat, modifiers: modifiers_of(*modifiers) }],
        CanvasInput::KeyUp { key, code, modifiers, .. } => vec![InputEvent::KeyUp { code: code.clone(), key: key.clone(), modifiers: modifiers_of(*modifiers) }],
    }
}

/// The engine's canvas layer: every animation frame it ticks the page's audio engine (once per
/// frame for the page), sizes the engine to the canvas, runs one engine frame (fixed steps, the
/// game's callbacks), carries out the requests and draws the frame output through
/// [`GameRenderer`]; every canvas input event goes to `Engine::handle_input`, and the requests
/// waiting then are carried out inside the event; it answers the canvas host's key claims from
/// the engine's claimed keys. It holds its host weakly (see [`GameHost::engine_layer`]).
pub struct EngineLayer {
    host: Weak<RefCell<HostState>>,
    /// Which mount of the host this layer is (only the newest drives the engine).
    mount: u64,
    /// Alive while the layer is (the host counts its live layers).
    _token: Rc<()>,
}

impl EngineLayer {
    /// The host's state, when this layer is the one that drives it (and the host is not busy).
    fn current(&self) -> Option<Rc<RefCell<HostState>>> {
        let inner = self.host.upgrade()?;
        let current = inner.try_borrow().ok()?.current_mount == self.mount;
        current.then_some(inner)
    }
}

impl CanvasRenderer for EngineLayer {
    fn prepare(&mut self, context: &GpuContext, _target: &CanvasTarget) {
        let Some(inner) = self.host.upgrade() else { return };
        let Ok(mut s) = inner.try_borrow_mut() else { return };
        if s.renderer.is_some() && s.renderer_context.as_ref() == Some(context) {
            // The host shown again on the same device: its textures and targets are all there.
            return;
        }
        if s.renderer.is_some() {
            logging::warn("the game's canvas is on another GPU device now: its textures and render targets are made again from what the engine uploads from here on (register images again)");
        }
        match GameRenderer::new(GraphicsContext::wrap_gpu_context(context)) {
            Ok(r) => {
                s.renderer = Some(r);
                s.renderer_context = Some(context.clone());
                s.stats.renderers_made += 1;
                s.stats.device_lost = false;
            }
            Err(e) => logging::warn(&format!("the game's renderer could not be made: {e}")),
        }
    }

    fn render(&mut self, frame: &mut CanvasFrame<'_>) {
        let Some(inner) = self.current() else { return };
        let Ok(mut s) = inner.try_borrow_mut() else { return };
        let state = &mut *s;
        // THE PAGE'S AUDIO LOOP: each audio engine is driven from the canvas's animation frame
        // (no loop of its own), once per frame however many canvases share it.
        if state.tick_audio {
            if let Some(bridge) = state.audio.as_ref() {
                let timestamp = frame.info.timestamp_ms;
                let engine = bridge.engine();
                let key: wasm_bindgen::JsValue = engine.audio_context().into();
                if AUDIO_TICKS.with(|t| t.borrow().due(&key, timestamp)) && engine.tick(timestamp) {
                    AUDIO_TICKS.with(|t| t.borrow_mut().ticked(key, timestamp));
                }
            }
        }
        if state.page.canvas().is_none() {
            logging::warn_once("engine-layer-not-mounted", "the engine's layer draws, but GameHost::mount was never called with its canvas's id: no page services (pause when hidden, key release, fullscreen, pointer lock, cursor, wake lock)");
        }
        if !state.stats.device_lost && state.renderer_context.as_ref().is_some_and(|c| c.is_lost()) {
            state.stats.device_lost = true;
            let reason = state.renderer_context.as_ref().and_then(|c| c.lost_reason()).unwrap_or_default();
            logging::log(logging::LogLevel::Error, &format!("the GPU device was lost ({reason}): the game draws nothing until the page makes a new device"));
        }
        // The canvas host says the canvas's CSS size and its surface pixels per CSS pixel (one
        // ratio for both axes, also for a surface made smaller to fit the device's largest texture).
        let geometry = canvas_geometry(frame.info.width, frame.info.height, frame.info.css_width, frame.info.css_height, frame.info.surface_ratio());
        state.engine.set_canvas_size(geometry.css_width, geometry.css_height, geometry.pixel_ratio);
        let time = frame_time(frame.info.number, frame.info.time, frame.info.delta);
        state.engine.run_frame(state.game.as_game(), time);
        state.stats.frames += 1;
        let requests = state.engine.take_platform_requests();
        carry_out(state, requests, false);
        if let Some(renderer) = state.renderer.as_mut() {
            state.stats.last_render = renderer.draw(frame, &mut state.engine, &mut state.fonts);
        }
    }

    fn input(&mut self, input: &CanvasInput) {
        let Some(inner) = self.current() else { return };
        let Ok(mut s) = inner.try_borrow_mut() else { return };
        let state = &mut *s;
        for event in engine_events(input) {
            let outcome = state.engine.handle_input(event);
            state.stats.input_events += 1;
            if let Some(action) = outcome.started {
                state.stats.started_by = Some(action);
            }
            let requests = state.engine.take_platform_requests();
            carry_out(state, requests, true);
        }
    }

    fn claims_key(&mut self, code: &str, modifiers: ModifierKeys) -> bool {
        match self.current() {
            Some(inner) => keeps_key(&inner, code, modifiers_of(modifiers)),
            None => false,
        }
    }
}

static CANVAS_COUNTER: AtomicU32 = AtomicU32::new(0);

/// THE GAME CANVAS: one Dioxus component that shows the game. It is the canvas host's
/// `WebGpuCanvas` with the engine's layer (and any layers of the game's own `under` or `over`
/// it), inside a WebGPU boundary that shows the "WebGPU is not available" message where the
/// browser has no WebGPU (`unavailable_class` styles it), in a `div` (`class`) that is the
/// element taken fullscreen. The game's CLAIMED keys are kept from the page by the canvas host,
/// which asks the engine's layer for each press (`CanvasRenderer::claims_key`).
///
/// Give the canvas a size with `canvas_class` (the application's CSS: the surface follows the
/// canvas's displayed size). The host's properties are taken at the first render; keep the host
/// in the page (`use_hook`).
#[component]
pub fn GameCanvas(
    /// The game host (made once in the page).
    host: GameHost,
    /// The classes of the element around the canvas (the one taken fullscreen).
    #[props(default)]
    class: String,
    /// The classes of the canvas itself (give it a size).
    #[props(default)]
    canvas_class: String,
    /// The canvas's accessible name.
    #[props(default)]
    label: String,
    /// Layers of the game's own drawn UNDER the engine's (a 3D scene, say).
    #[props(default)]
    under: Vec<RendererHandle>,
    /// Layers of the game's own drawn OVER the engine's.
    #[props(default)]
    over: Vec<RendererHandle>,
    /// The canvas clock (default: one of the canvas's own, following the audio timeline).
    #[props(default)]
    clock: Option<CanvasClock>,
    /// The classes of the "WebGPU is not available" message.
    #[props(default)]
    unavailable_class: String,
) -> Element {
    let fallback = {
        let unavailable_class = unavailable_class.clone();
        move |reason| rsx! { WebGpuUnavailable { reason, class: unavailable_class.clone() } }
    };
    rsx! {
        WebGpuBoundary {
            fallback,
            GameCanvasSurface { host, class, canvas_class, label, under, over, clock }
        }
    }
}

/// The part of [`GameCanvas`] inside the WebGPU boundary.
#[component]
fn GameCanvasSurface(host: GameHost, class: String, canvas_class: String, label: String, under: Vec<RendererHandle>, over: Vec<RendererHandle>, clock: Option<CanvasClock>) -> Element {
    let gpu = use_gpu();
    let canvas_id = use_hook(|| format!("codebrix-game-canvas-{}", CANVAS_COUNTER.fetch_add(1, Ordering::Relaxed) + 1));
    let layers = use_hook(|| {
        let mut all = under.clone();
        all.push(host.engine_layer());
        all.extend(over.iter().cloned());
        let layers = CanvasLayers::new(all);
        host.set_layers(layers.clone());
        layers
    });
    {
        // The canvas goes away: the host lets go of its layers (the engine, the game and the GPU
        // side stay for the next canvas that shows the host).
        let (host, layers) = (host.clone(), layers.clone());
        use_drop(move || host.unmount(&layers));
    }
    let mounted = {
        let (host, canvas_id) = (host.clone(), canvas_id.clone());
        move |event: MountedEvent| {
            let container = event.data().downcast::<web_sys::Element>().cloned();
            host.mount(&canvas_id, container);
        }
    };
    rsx! {
        div {
            class: if class.is_empty() { None } else { Some(class) },
            onmounted: mounted,
            WebGpuCanvas { context: gpu, layers, clock, class: canvas_class, id: canvas_id, label }
        }
    }
}
