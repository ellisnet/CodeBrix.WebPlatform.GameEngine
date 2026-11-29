//! The engine: [`Engine`], the [`Game`] trait, the lifecycle and start action
//! ([`EngineState`], [`StartAction`]), the pause system ([`PauseReasons`]), the events and
//! requests it hands out ([`EngineEvent`], [`PlatformRequest`]), and [`Managers`].
//!
//! ONE MAIN THREAD, NO ENGINE THREAD: the browser module drives the engine from the canvas host's
//! animation frames. Every frame it calls [`Engine::run_frame`] with the canvas clock's
//! [`FrameTime`], then draws [`Engine::frame_output`] and carries out
//! [`Engine::take_platform_requests`]. Every input event goes to [`Engine::handle_input`]; when
//! that reports the START ACTION the browser module starts the audio INSIDE the same DOM event
//! handler (the requests are waiting for it).
//!
//! One frame, in order:
//! 1. pending notices go to the game (`on_started`, `on_paused`, `on_page_hidden`, ...);
//! 2. the input clock is set and, after the start action, the gamepads are polled;
//! 3. running and not paused: each fixed step runs the world's step (`Managers::step`: timers,
//!    animators, movement, collisions, cameras) and then `Game::on_fixed_update`, with the
//!    per-frame input lists in their STEP view (THE INPUT LATCH, [`crate::input::latch`]: each
//!    event is seen by exactly one step); after the steps `Game::on_after_fixed_updates`; then
//!    the per-frame upkeep (`Managers::frame`: particles, effects, lighting, components, music,
//!    sound, post timers) and `Game::on_frame`.
//!    Paused (and stopped): the music director and the sound facade keep going
//!    (`Managers::paused_frame`: a pause-menu duck is heard), everything else stands still, then
//!    `Game::on_paused_frame`. Waiting for the start action: with
//!    `run_world_while_waiting` (default) the WORLD runs - its steps and per-frame upkeep, not the
//!    game's step and frame callbacks - so an opening screen can animate; sound and gamepads
//!    still wait for the start; then `Game::on_waiting_frame`;
//! 4. every frame, also while paused or waiting: the world is drawn (`Managers::render`) and
//!    submitted at z 0, then `Game::on_render` builds and submits the game's own draw lists,
//!    then the on-screen controls are drawn when they are visible (at
//!    [`VIRTUAL_CONTROLS_Z_ORDER`]);
//! 5. the per-frame input lists' frame view is cleared (events that no step has seen yet wait for
//!    the next step only when the game is stepping).

mod lifecycle;
mod managers;
mod pause;

use std::collections::VecDeque;

pub use lifecycle::{start_action_of, EngineState, StartAction, StartGateOptions};
pub use managers::{CycleContext, Managers};
pub use pause::PauseReasons;

use crate::config::EngineConfiguration;
use crate::draw::{DrawList, DrawListSnapshot, FrameOutput, SubmittedList};
use crate::error::EngineError;
use crate::input::gamepad::{GamepadSource, RumbleEffect, RumbleOutcome};
use crate::input::{Input, InputEvent};
use crate::math::{finite_or_zero, Size};
use crate::presentation::{Presentation, RenderResolution};
use crate::time::{FixedStepClock, FixedUpdateStep, FrameTime};

/// Something that happened to the engine (drain with [`Engine::take_events`]; the same things
/// reach the [`Game`] callbacks).
#[derive(Clone, Debug, PartialEq)]
pub enum EngineEvent {
    /// The start action happened (or `start_now`); audio and gamepads were asked to start.
    Started(StartAction),
    /// The game stopped the engine.
    Stopped,
    /// The engine paused, for these reasons.
    Paused(PauseReasons),
    /// The engine resumed (the last reason was lifted).
    Resumed,
    /// The page was hidden.
    PageHidden,
    /// The page is visible again.
    PageShown,
    /// The canvas lost the focus.
    FocusLost,
    /// The canvas got the focus back.
    FocusGained,
    /// The render resolution changed (the first size, or a tracked resize).
    RenderResized(Size),
}

/// Something the browser module must do for the engine (drain with
/// [`Engine::take_platform_requests`] after every input event and every frame).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlatformRequest {
    /// Start the audio engine NOW (we are inside the start action's event handler).
    StartAudio,
    /// Begin reading gamepads.
    StartGamepads,
    /// Enter (true) or leave fullscreen (needs a user action: ask from input handling).
    SetFullscreen(bool),
    /// Lock (true) or release the pointer (needs a user action).
    SetPointerLock(bool),
    /// Hide (true) or show the cursor over the canvas.
    SetCursorHidden(bool),
    /// Keep the screen awake (true) or let it sleep.
    SetWakeLock(bool),
    /// Open a web page in a new tab (an absolute http, https or mailto address).
    OpenLink(String),
    /// The set of claimed keys changed: read `input.keyboard.claimed_keys()`.
    KeyClaimsChanged,
}

/// A page request that needs a USER ACTIVATION - a click, a tap or a key press on the page, or a
/// moment after one: the browser refuses it otherwise. A GAMEPAD BUTTON IS NOT A USER ACTIVATION,
/// so a "Fullscreen" item chosen in a menu with the pad is refused; the game hears of it through
/// [`Game::on_page_request_refused`] and can ask for a key or a click instead. Match it with a
/// wildcard arm: requests are added in time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PageRequest {
    /// [`Engine::request_fullscreen`]`(true)`.
    Fullscreen,
    /// [`Engine::request_pointer_lock`]`(true)`.
    PointerLock,
}

/// THE EVENT-QUEUE CONVENTION of the whole engine: every queue a game drains with `take_events`
/// (and the like) keeps at most this many events; when it is full the OLDEST is dropped, so a
/// game that never takes them does not grow without end (the asset loader's events and the
/// timer ticks included). Per-frame input lists (input events, gestures) follow the input latch
/// instead ([`crate::input::latch`], bounded by `MAX_LATCHED_EVENTS`). The collision contacts
/// have their own, larger, settable bound.
pub const MAX_PENDING_EVENTS: usize = 256;

/// Adds an event to a queue under [`MAX_PENDING_EVENTS`] (the oldest goes when it is full).
pub(crate) fn push_bounded<T>(queue: &mut Vec<T>, event: T) {
    if queue.len() >= MAX_PENDING_EVENTS {
        queue.remove(0);
    }
    queue.push(event);
}

/// The z order the engine draws the on-screen controls at (over everything the game submits
/// below it).
pub const VIRTUAL_CONTROLS_Z_ORDER: i32 = 1_000_000;

/// What [`Engine::handle_input`] reports.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InputOutcome {
    /// This event was the start action (carry out the platform requests before the handler
    /// returns).
    pub started: Option<StartAction>,
    /// Platform requests are waiting.
    pub requests_pending: bool,
}

/// What a game implements. Every method has an empty default; each gets the engine, so the
/// game reaches input, managers, configuration and requests from it.
#[allow(unused_variables)]
pub trait Game {
    /// The start action happened (sound and gamepads are starting).
    fn on_started(&mut self, engine: &mut Engine, action: StartAction) {}
    /// One fixed simulation step (update the action map FIRST, then the game's rules).
    fn on_fixed_update(&mut self, engine: &mut Engine, step: FixedUpdateStep) {}
    /// After the frame's fixed steps (only when at least one ran).
    fn on_after_fixed_updates(&mut self, engine: &mut Engine, steps: u32) {}
    /// Once per frame while running and not paused (variable delta: `frame.delta`).
    fn on_frame(&mut self, engine: &mut Engine, frame: &FrameTime) {}
    /// Once per frame while paused (drive the pause menu; input keeps working; the music
    /// director and the sound facade keep updating, so a duck asked for here is heard).
    fn on_paused_frame(&mut self, engine: &mut Engine, frame: &FrameTime) {}
    /// Once per frame while waiting for the start action (the world runs meanwhile unless
    /// `run_world_while_waiting` is off; the game's own step and frame callbacks do not).
    fn on_waiting_frame(&mut self, engine: &mut Engine, frame: &FrameTime) {}
    /// Once per frame, always: build and submit the game's draw lists.
    fn on_render(&mut self, engine: &mut Engine, frame: &FrameTime) {}
    /// The engine paused.
    fn on_paused(&mut self, engine: &mut Engine, reasons: PauseReasons) {}
    /// The engine resumed.
    fn on_resumed(&mut self, engine: &mut Engine) {}
    /// The game stopped the engine.
    fn on_stopped(&mut self, engine: &mut Engine) {}
    /// The page was hidden.
    fn on_page_hidden(&mut self, engine: &mut Engine) {}
    /// The page is visible again.
    fn on_page_shown(&mut self, engine: &mut Engine) {}
    /// The canvas lost the focus.
    fn on_focus_lost(&mut self, engine: &mut Engine) {}
    /// The canvas got the focus back.
    fn on_focus_gained(&mut self, engine: &mut Engine) {}
    /// The render resolution changed.
    fn on_render_resized(&mut self, engine: &mut Engine, size: Size) {}
    /// A link the game asked for ([`Engine::open_link`]) was NOT opened: the browser blocked the
    /// new tab (a request made outside a click, tap or key press - from a gamepad button, say -
    /// gets no new tab), or the address is not a web page the browser module opens. Tell the
    /// player. Called at the next frame (see [`Engine::report_link_refused`]).
    fn on_link_refused(&mut self, engine: &mut Engine, url: &str) {}
    /// A request that needs a user activation ([`PageRequest`]: fullscreen, pointer lock) was NOT
    /// made: the page had no click, tap or key press a moment before (a gamepad press is none), so
    /// the browser would have refused it - the engine did not ask. Show the player "press a key or
    /// click" and ask again from that key or click. Called at the next frame (see
    /// [`Engine::report_page_request_refused`]).
    fn on_page_request_refused(&mut self, engine: &mut Engine, request: PageRequest) {}
}

/// A game that does nothing (for tests and for driving the engine by hand).
#[derive(Clone, Copy, Debug, Default)]
pub struct NoGame;

impl Game for NoGame {}

/// The engine. Every subsystem is reachable through its `pub` fields (`managers`, `input`); the
/// engine's own state through getters and setters.
pub struct Engine {
    /// Every subsystem.
    pub managers: Managers,
    /// Every input device.
    pub input: Input,
    config: EngineConfiguration,
    state: EngineState,
    pause: PauseReasons,
    clock: FixedStepClock,
    presentation: Presentation,
    time: f64,
    frame: FrameTime,
    events: Vec<EngineEvent>,
    notices: VecDeque<EngineEvent>,
    refused_links: VecDeque<String>,
    refused_requests: VecDeque<PageRequest>,
    requests: Vec<PlatformRequest>,
    output: FrameOutput,
    world_list: DrawList,
    controls_list: DrawList,
    gamepad_source: Option<Box<dyn GamepadSource>>,
    gamepads_started: bool,
    page_hidden: bool,
    focused: bool,
    fps_window: (f64, u32),
    frames_per_second: f64,
}

impl Engine {
    /// An engine with a configuration.
    pub fn new(config: EngineConfiguration) -> Engine {
        let mut input = Input::new();
        input.emulate_mouse_as_touch = config.emulate_mouse_as_touch;
        let mut presentation = Presentation::new(config.render_resolution);
        presentation.set_integer_scaling(config.integer_scaling);
        crate::logging::with_logger(|l| l.set_level(config.log_level));
        let state = if config.wait_for_start_action { EngineState::WaitingForStart } else { EngineState::Running };
        let initial_size = presentation.render_size();
        let mut engine = Engine {
            managers: Managers::default(),
            input,
            clock: FixedStepClock::new(config.fixed_update_rate, config.max_fixed_update_steps),
            presentation,
            state,
            pause: PauseReasons::NONE,
            time: 0.0,
            frame: FrameTime::default(),
            events: Vec::new(),
            notices: VecDeque::new(),
            refused_links: VecDeque::new(),
            refused_requests: VecDeque::new(),
            requests: Vec::new(),
            output: FrameOutput { clear_color: config.clear_color, filter: config.scaling_filter, ..FrameOutput::default() },
            world_list: DrawList::new(),
            controls_list: DrawList::new(),
            gamepad_source: None,
            gamepads_started: !config.wait_for_start_action,
            page_hidden: false,
            focused: true,
            fps_window: (0.0, 0),
            frames_per_second: 0.0,
            config,
        };
        // A fixed resolution is known at once: the game hears of it with its first frame.
        if let Some(size) = initial_size {
            engine.render_size_established(size);
        }
        engine
    }

    // ---- configuration -------------------------------------------------------------------

    /// The configuration in force.
    pub fn config(&self) -> &EngineConfiguration {
        &self.config
    }

    /// Replaces the configuration, applying every change (a new fixed rate restarts the step
    /// clock; a new resolution choice is established at once; `pause_when_hidden` /
    /// `pause_when_focus_lost` switched on while the page is hidden / unfocused pause at once).
    /// `wait_for_start_action` matters only before the engine started: switched off while
    /// waiting, the engine starts at once (as [`start_now`](Self::start_now)).
    pub fn set_config(&mut self, config: EngineConfiguration) {
        self.clock.set_rate(config.fixed_update_rate);
        self.clock.set_max_steps(config.max_fixed_update_steps);
        self.input.emulate_mouse_as_touch = config.emulate_mouse_as_touch;
        self.presentation.set_integer_scaling(config.integer_scaling);
        if config.render_resolution != self.config.render_resolution {
            if let Some(size) = self.presentation.set_resolution(config.render_resolution) {
                self.render_size_established(size);
            }
        }
        self.output.clear_color = config.clear_color;
        self.output.filter = config.scaling_filter;
        crate::logging::with_logger(|l| l.set_level(config.log_level));
        // Each pause reason follows its option against the page's state NOW: switching an
        // option on while the page is hidden (or the focus lost) pauses at once.
        self.set_reason(PauseReasons::PAGE_HIDDEN, config.pause_when_hidden && self.page_hidden);
        self.set_reason(PauseReasons::FOCUS_LOST, config.pause_when_focus_lost && !self.focused);
        let start_now = self.state == EngineState::WaitingForStart && !config.wait_for_start_action;
        self.config = config;
        if start_now {
            // Waiting for an action the configuration no longer asks for would strand the
            // engine: it starts now, as `start_now` does.
            self.begin(StartAction::Programmatic);
        }
    }

    /// Sets the fixed steps per second (0 = off); the step clock restarts (no backlog).
    pub fn set_fixed_update_rate(&mut self, rate: f64) {
        self.config.fixed_update_rate = rate;
        self.clock.set_rate(rate);
    }

    /// Sets the most fixed steps in one frame.
    pub fn set_max_fixed_update_steps(&mut self, steps: u32) {
        self.config.max_fixed_update_steps = steps;
        self.clock.set_max_steps(steps);
    }

    /// The fixed-step clock (its accumulator and step count are settable through
    /// [`step_clock_mut`](Self::step_clock_mut), for a developer's own restore).
    pub fn step_clock(&self) -> &FixedStepClock {
        &self.clock
    }

    /// The fixed-step clock, to change.
    pub fn step_clock_mut(&mut self) -> &mut FixedStepClock {
        &mut self.clock
    }

    // ---- presentation --------------------------------------------------------------------

    /// Tells the engine the canvas's displayed size (CSS pixels) and the device pixel ratio
    /// (the browser module calls it on every resize). Returns the new render size when it changed.
    pub fn set_canvas_size(&mut self, css_width: f32, css_height: f32, pixel_ratio: f32) -> Option<Size> {
        let changed = self.presentation.update_canvas(css_width, css_height, pixel_ratio);
        if let Some(size) = changed {
            self.render_size_established(size);
        }
        changed
    }

    /// Chooses the render resolution (as the configuration's `render_resolution`).
    pub fn set_render_resolution(&mut self, resolution: RenderResolution) -> Option<Size> {
        self.config.render_resolution = resolution;
        let changed = self.presentation.set_resolution(resolution);
        if let Some(size) = changed {
            self.render_size_established(size);
        }
        changed
    }

    /// The render size (playfield pixels), once known.
    pub fn render_size(&self) -> Option<Size> {
        self.presentation.render_size()
    }

    /// The presentation (letterbox transforms for pointers and drawing).
    pub fn presentation(&self) -> &Presentation {
        &self.presentation
    }

    // ---- lifecycle and pause -------------------------------------------------------------

    /// Where the engine is in its life.
    pub fn state(&self) -> EngineState {
        self.state
    }

    /// Whether it is waiting for the start action.
    pub fn is_waiting_for_start(&self) -> bool {
        self.state == EngineState::WaitingForStart
    }

    /// Whether it is running (paused or not).
    pub fn is_running(&self) -> bool {
        self.state == EngineState::Running
    }

    /// Starts without a user action (the application had one already, or the game needs no
    /// sound): the same requests as the start action follow. Does nothing unless waiting.
    pub fn start_now(&mut self) {
        if self.state == EngineState::WaitingForStart {
            self.begin(StartAction::Programmatic);
        }
    }

    fn begin(&mut self, action: StartAction) {
        self.state = EngineState::Running;
        self.clock.reset();
        // The game's own steps count from 1 (the world's steps on the opening screen do not).
        self.clock.set_total_steps(0);
        self.gamepads_started = true;
        self.requests.push(PlatformRequest::StartAudio);
        self.requests.push(PlatformRequest::StartGamepads);
        self.notify(EngineEvent::Started(action));
    }

    /// Stops the simulation (frames are still drawn); `start` goes on.
    pub fn stop(&mut self) {
        if self.state == EngineState::Running {
            self.state = EngineState::Stopped;
            self.notify(EngineEvent::Stopped);
        }
    }

    /// Goes on after `stop` (the stopped time is not replayed). Does nothing otherwise.
    pub fn start(&mut self) {
        if self.state == EngineState::Stopped {
            self.state = EngineState::Running;
            self.clock.reset();
        }
    }

    /// The game's pause (idempotent).
    pub fn pause(&mut self) {
        self.set_reason(PauseReasons::GAME, true);
    }

    /// Lifts the game's pause (a hidden page's pause stays until the page is shown).
    pub fn resume(&mut self) {
        self.set_reason(PauseReasons::GAME, false);
    }

    /// Whether the engine is paused (for any reason).
    pub fn is_paused(&self) -> bool {
        !self.pause.is_empty()
    }

    /// Why the engine is paused.
    pub fn pause_reasons(&self) -> PauseReasons {
        self.pause
    }

    fn set_reason(&mut self, reason: PauseReasons, on: bool) {
        let before = self.is_paused();
        if on {
            self.pause.insert(reason);
        } else {
            self.pause.remove(reason);
        }
        let after = self.is_paused();
        if !before && after {
            self.notify(EngineEvent::Paused(self.pause));
        } else if before && !after {
            self.clock.reset();
            self.notify(EngineEvent::Resumed);
        }
    }

    /// Whether the page is hidden.
    pub fn is_page_hidden(&self) -> bool {
        self.page_hidden
    }

    /// Whether the canvas has the focus.
    pub fn has_focus(&self) -> bool {
        self.focused
    }

    /// The render size is known or changed: the views are laid out on it (the full view and the
    /// split views follow it; views the game added with `add_view` keep their rectangles), the
    /// display effects take the views' rectangles, and the game hears of it with the next frame.
    fn render_size_established(&mut self, size: Size) {
        self.managers.views.set_surface_size(size);
        self.managers.effects.sync_view_rects(&self.managers.views);
        self.notify(EngineEvent::RenderResized(size));
    }

    fn notify(&mut self, event: EngineEvent) {
        push_bounded(&mut self.events, event.clone());
        self.notices.push_back(event);
    }

    /// Takes the events since the last call.
    pub fn take_events(&mut self) -> Vec<EngineEvent> {
        std::mem::take(&mut self.events)
    }

    // ---- time ----------------------------------------------------------------------------

    /// The simulated time in seconds (the sum of every step of the world; pauses and stops are
    /// not counted, nor the wait for the start action when the world is frozen while waiting -
    /// with `run_world_while_waiting` the world's steps on the opening screen count).
    pub fn time(&self) -> f64 {
        self.time
    }

    /// Sets the simulated time (for a developer's own restore).
    pub fn set_time(&mut self, seconds: f64) {
        self.time = finite_or_zero(seconds).max(0.0);
    }

    /// The last frame given to `run_frame`.
    pub fn frame(&self) -> FrameTime {
        self.frame
    }

    /// Frames per second over the last second of frames.
    pub fn frames_per_second(&self) -> f64 {
        self.frames_per_second
    }

    // ---- input ---------------------------------------------------------------------------

    /// Hands the engine one input event (the browser module calls it from its event handlers).
    /// The start action and page / focus changes are handled here; then the input devices.
    pub fn handle_input(&mut self, event: InputEvent) -> InputOutcome {
        let mut outcome = InputOutcome::default();
        if self.state == EngineState::WaitingForStart && self.config.wait_for_start_action {
            let output = &self.output;
            let hit = |at: crate::math::Vector2| output.hit_test(at.x, at.y).map(|r| r.id);
            if let Some(action) = start_action_of(&event, &self.config.start_gate, &self.presentation, &hit) {
                self.begin(action);
                outcome.started = Some(action);
            }
        }
        match &event {
            InputEvent::PageHidden => {
                if !self.page_hidden {
                    self.page_hidden = true;
                    self.notify(EngineEvent::PageHidden);
                    if self.config.pause_when_hidden {
                        self.set_reason(PauseReasons::PAGE_HIDDEN, true);
                    }
                }
            }
            InputEvent::PageShown => {
                if self.page_hidden {
                    self.page_hidden = false;
                    self.clock.reset();
                    self.notify(EngineEvent::PageShown);
                    self.set_reason(PauseReasons::PAGE_HIDDEN, false);
                }
            }
            InputEvent::FocusLost => {
                if self.focused {
                    self.focused = false;
                    self.notify(EngineEvent::FocusLost);
                    if self.config.pause_when_focus_lost {
                        self.set_reason(PauseReasons::FOCUS_LOST, true);
                    }
                }
            }
            InputEvent::FocusGained if !self.focused => {
                self.focused = true;
                self.notify(EngineEvent::FocusGained);
                self.set_reason(PauseReasons::FOCUS_LOST, false);
            }
            _ => {}
        }
        self.input.handle_event(&event, &self.presentation);
        self.collect_key_claims();
        outcome.requests_pending = !self.requests.is_empty();
        outcome
    }

    fn collect_key_claims(&mut self) {
        if self.input.keyboard.take_claims_changed() && !self.requests.contains(&PlatformRequest::KeyClaimsChanged) {
            self.requests.push(PlatformRequest::KeyClaimsChanged);
        }
    }

    /// Gives the engine the browser's gamepads (the browser module sets it once; tests set a
    /// simulated source).
    pub fn set_gamepad_source(&mut self, source: Box<dyn GamepadSource>) {
        self.gamepad_source = Some(source);
    }

    /// The gamepad source, to change a simulated one in a test.
    pub fn gamepad_source_mut(&mut self) -> Option<&mut (dyn GamepadSource + 'static)> {
        self.gamepad_source.as_deref_mut()
    }

    /// Whether the engine reads gamepads (after the start action).
    pub fn gamepads_started(&self) -> bool {
        self.gamepads_started
    }

    /// Asks the pad in a slot to rumble: `low` (the strong motor) and `high` (the weak motor),
    /// 0..1, for `seconds` (at most 5). Best effort: the answer says whether the
    /// browser took it.
    pub fn rumble(&mut self, slot: usize, low: f32, high: f32, seconds: f64) -> RumbleOutcome {
        if !self.gamepads_started {
            return RumbleOutcome::NotStarted;
        }
        match self.gamepad_source.as_deref_mut() {
            Some(source) => self.input.gamepads.rumble(source, slot, RumbleEffect::new(low, high, seconds)),
            None => RumbleOutcome::NoSuchPad,
        }
    }

    // ---- platform requests ---------------------------------------------------------------

    /// Asks for fullscreen on (true) or off. Going fullscreen needs a USER ACTIVATION (ask from a
    /// click, a tap or a key - not from a gamepad button): without one the browser module does not
    /// ask and the game hears of it ([`Game::on_page_request_refused`]). Leaving needs none.
    pub fn request_fullscreen(&mut self, on: bool) {
        self.requests.push(PlatformRequest::SetFullscreen(on));
    }

    /// Asks for the pointer to be locked (true) or released. Locking needs a USER ACTIVATION, as
    /// [`request_fullscreen`](Self::request_fullscreen) does.
    pub fn request_pointer_lock(&mut self, on: bool) {
        self.requests.push(PlatformRequest::SetPointerLock(on));
    }

    /// Hides (true) or shows the cursor over the canvas.
    pub fn set_cursor_hidden(&mut self, hidden: bool) {
        self.requests.push(PlatformRequest::SetCursorHidden(hidden));
    }

    /// Keeps the screen awake (true) or lets it sleep.
    pub fn set_wake_lock(&mut self, on: bool) {
        self.requests.push(PlatformRequest::SetWakeLock(on));
    }

    /// Opens a web page (an absolute http, https or mailto address) in a new tab; refuses any
    /// other address.
    pub fn open_link(&mut self, url: &str) -> Result<(), EngineError> {
        let trimmed = url.trim();
        let lower = trimmed.to_ascii_lowercase();
        let ok = match lower.strip_prefix("https://").or_else(|| lower.strip_prefix("http://")) {
            Some(rest) => !rest.is_empty() && !rest.starts_with('/'),
            None => lower.strip_prefix("mailto:").map(|rest| !rest.is_empty()).unwrap_or(false),
        };
        if !ok || trimmed.chars().any(|c| c.is_whitespace() || c.is_control()) {
            return Err(EngineError::invalid(format!("\"{url}\" is not an absolute http, https or mailto address")));
        }
        self.requests.push(PlatformRequest::OpenLink(trimmed.to_string()));
        Ok(())
    }

    /// Delivers the notices waiting (paused, resumed, page hidden / shown, focus lost / gained,
    /// started, a refused link or page request) to the game NOW, between frames, then lets the sound facade and
    /// the music director act on what the game did (a zero-length upkeep: a music pause, a duck or
    /// a stop reaches the output at once). The browser module calls it after a page signal (the
    /// page hidden, the window's focus lost or gained): the browser draws no animation frames
    /// while a page is hidden, so without it the game heard of the hidden page only when the page
    /// was shown again. Platform requests the game made are left for the caller to carry out.
    pub fn deliver_notices_now(&mut self, game: &mut dyn Game) {
        self.deliver_notices(game);
        let ctx = CycleContext { delta_seconds: 0.0, time: self.time, frame_number: self.frame.number, step: None };
        self.managers.paused_frame(&ctx);
    }

    /// The browser module did not open a link the game asked for (the browser refused the new
    /// tab, or the address is not one it opens): the game's [`Game::on_link_refused`] hears of it
    /// at the next frame. At most 16 wait; older ones are dropped.
    pub fn report_link_refused(&mut self, url: &str) {
        if self.refused_links.len() >= 16 {
            self.refused_links.pop_front();
        }
        self.refused_links.push_back(url.to_string());
    }

    /// The browser module did not make a request that needs a user activation (the page had
    /// none): the game's [`Game::on_page_request_refused`] hears of it at the next frame. At most
    /// 16 wait; older ones are dropped.
    pub fn report_page_request_refused(&mut self, request: PageRequest) {
        if self.refused_requests.len() >= 16 {
            self.refused_requests.pop_front();
        }
        self.refused_requests.push_back(request);
    }

    /// Lets go of every key, mouse button, touch and on-screen control held (the game sees them
    /// released) WITHOUT pausing or telling the game the focus was lost. The browser module calls
    /// it when the canvas loses the keyboard focus to something else on the page (a pane's
    /// button, Tab): the key's release then goes to that element, and the engine would otherwise
    /// keep the key held until it is pressed again.
    pub fn release_held_input(&mut self) {
        self.input.release_all();
    }

    /// Takes the requests waiting for the browser module.
    pub fn take_platform_requests(&mut self) -> Vec<PlatformRequest> {
        std::mem::take(&mut self.requests)
    }

    // ---- drawing -------------------------------------------------------------------------

    /// Submits a draw-list snapshot for this frame (call it from `Game::on_render`). Lower z is
    /// drawn first; the world is at z 0.
    pub fn submit(&mut self, z_order: i32, snapshot: DrawListSnapshot) {
        self.output.lists.push(SubmittedList { z_order, snapshot });
    }

    /// What this frame draws: the renderer reads it after `run_frame`. It stays until the next
    /// frame begins drawing (the start gate's hit test reads it between frames).
    pub fn frame_output(&self) -> &FrameOutput {
        &self.output
    }

    // ---- the frame -----------------------------------------------------------------------

    fn deliver_notices(&mut self, game: &mut dyn Game) {
        // Bounded, so a game that pauses and resumes in its callbacks cannot loop for ever.
        let mut budget = 64;
        while let Some(notice) = self.notices.pop_front() {
            match notice {
                EngineEvent::Started(action) => game.on_started(self, action),
                EngineEvent::Stopped => game.on_stopped(self),
                EngineEvent::Paused(reasons) => game.on_paused(self, reasons),
                EngineEvent::Resumed => game.on_resumed(self),
                EngineEvent::PageHidden => game.on_page_hidden(self),
                EngineEvent::PageShown => game.on_page_shown(self),
                EngineEvent::FocusLost => game.on_focus_lost(self),
                EngineEvent::FocusGained => game.on_focus_gained(self),
                EngineEvent::RenderResized(size) => game.on_render_resized(self, size),
            }
            budget -= 1;
            if budget == 0 {
                break;
            }
        }
        while let Some(url) = self.refused_links.pop_front() {
            game.on_link_refused(self, &url);
        }
        while let Some(request) = self.refused_requests.pop_front() {
            game.on_page_request_refused(self, request);
        }
    }

    fn update_fps(&mut self, delta: f64) {
        let (elapsed, frames) = self.fps_window;
        let elapsed = elapsed + delta;
        let frames = frames + 1;
        if elapsed >= 1.0 {
            self.frames_per_second = frames as f64 / elapsed;
            self.fps_window = (0.0, 0);
        } else {
            self.fps_window = (elapsed, frames);
        }
    }

    /// Runs one animation frame (see the module documentation for the order).
    pub fn run_frame(&mut self, game: &mut dyn Game, frame: FrameTime) {
        let delta = finite_or_zero(frame.delta).max(0.0);
        self.frame = FrameTime { delta, ..frame };
        self.update_fps(delta);
        self.deliver_notices(game);
        self.input.begin_frame(frame.time);
        if self.gamepads_started {
            if let Some(source) = self.gamepad_source.as_deref_mut() {
                self.input.poll_gamepads(source);
            }
        }
        let frame = self.frame;
        let stepped = match self.state {
            EngineState::Running if !self.is_paused() => self.simulate(game, &frame),
            EngineState::Running => {
                self.upkeep_while_frozen(&frame);
                game.on_paused_frame(self, &frame);
                false
            }
            EngineState::WaitingForStart => {
                if self.config.run_world_while_waiting {
                    self.run_world(&frame);
                } else {
                    self.upkeep_while_frozen(&frame);
                }
                game.on_waiting_frame(self, &frame);
                false
            }
            EngineState::Stopped => {
                self.upkeep_while_frozen(&frame);
                false
            }
        };
        if !stepped {
            // THE INPUT LATCH: events no game step will ever see (a frame that did not step the
            // game) were this frame's only; they must not reach the first step after a pause.
            self.input.discard_step_events();
        }
        self.deliver_notices(game);
        self.output.lists.clear();
        self.world_list.clear();
        let ctx = CycleContext { delta_seconds: 0.0, time: self.time, frame_number: frame.number, step: None };
        self.managers.render(&ctx, &mut self.world_list);
        if self.world_list.count() > 0 {
            let snapshot = self.world_list.publish();
            self.submit(0, snapshot);
        }
        game.on_render(self, &frame);
        let controls = &self.input.virtual_controls;
        if controls.is_visible(self.input.last_device_used()) && !(controls.sticks.is_empty() && controls.buttons.is_empty()) {
            self.controls_list.clear();
            controls.draw(&mut self.controls_list);
            let snapshot = self.controls_list.publish();
            self.submit(VIRTUAL_CONTROLS_Z_ORDER, snapshot);
        }
        self.input.end_frame();
        self.collect_key_claims();
        self.deliver_notices(game);
    }

    /// The frame's delta, capped as the simulation caps it.
    fn capped_frame_delta(&self, frame: &FrameTime) -> f64 {
        let cap = if self.clock.is_on() { self.clock.step_seconds() * self.clock.max_steps() as f64 } else { self.config.max_frame_delta_seconds };
        frame.delta.min(cap.max(0.0))
    }

    /// Paused, stopped, or waiting with a frozen world: only the music director and the sound
    /// facade keep going ([`Managers::paused_frame`]).
    fn upkeep_while_frozen(&mut self, frame: &FrameTime) {
        let ctx = CycleContext { delta_seconds: self.capped_frame_delta(frame), time: self.time, frame_number: frame.number, step: None };
        self.managers.paused_frame(&ctx);
    }

    /// Waiting for the start action with `run_world_while_waiting`: the world's steps and its
    /// per-frame upkeep, without the game's own step callbacks.
    fn run_world(&mut self, frame: &FrameTime) {
        if self.clock.is_on() {
            let plan = self.clock.advance(frame.delta);
            for step in FixedStepClock::steps_of(&plan, frame.number) {
                if self.state != EngineState::WaitingForStart {
                    break;
                }
                self.time += step.delta_seconds;
                let ctx = CycleContext { delta_seconds: step.delta_seconds, time: self.time, frame_number: frame.number, step: Some(step) };
                self.managers.step(&ctx);
            }
        } else {
            let delta = frame.delta.min(self.config.max_frame_delta_seconds.max(0.0));
            self.time += delta;
            let ctx = CycleContext { delta_seconds: delta, time: self.time, frame_number: frame.number, step: None };
            self.managers.step(&ctx);
        }
        let ctx = CycleContext { delta_seconds: self.capped_frame_delta(frame), time: self.time, frame_number: frame.number, step: None };
        self.managers.frame(&ctx);
    }

    /// Runs the game's simulation for one frame; answers whether the game's fixed steps ran in
    /// it (the input latch keeps what no step has seen only when they did, or could have: the
    /// fixed step is on and the simulation ran).
    fn simulate(&mut self, game: &mut dyn Game, frame: &FrameTime) -> bool {
        let stepping = self.clock.is_on();
        if stepping {
            let plan = self.clock.advance(frame.delta);
            let mut ran = 0;
            for step in FixedStepClock::steps_of(&plan, frame.number) {
                if self.state != EngineState::Running || self.is_paused() {
                    break;
                }
                self.time += step.delta_seconds;
                let ctx = CycleContext { delta_seconds: step.delta_seconds, time: self.time, frame_number: frame.number, step: Some(step) };
                self.input.begin_step();
                self.managers.step(&ctx);
                game.on_fixed_update(self, step);
                self.input.end_step();
                ran += 1;
            }
            if ran > 0 {
                game.on_after_fixed_updates(self, ran);
            }
        } else {
            let delta = frame.delta.min(self.config.max_frame_delta_seconds.max(0.0));
            self.time += delta;
            let ctx = CycleContext { delta_seconds: delta, time: self.time, frame_number: frame.number, step: None };
            self.managers.step(&ctx);
        }
        if self.state != EngineState::Running || self.is_paused() {
            // Paused or stopped by a step: this frame's upkeep is the frozen kind.
            self.upkeep_while_frozen(frame);
            return false;
        }
        let ctx = CycleContext { delta_seconds: self.capped_frame_delta(frame), time: self.time, frame_number: frame.number, step: None };
        self.managers.frame(&ctx);
        game.on_frame(self, frame);
        stepping
    }
}

#[cfg(test)]
mod tests;
