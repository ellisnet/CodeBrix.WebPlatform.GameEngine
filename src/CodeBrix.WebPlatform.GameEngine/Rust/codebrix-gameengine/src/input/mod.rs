//! Input: the engine's own browser-free input events ([`InputEvent`], THE SINK SEAM the browser
//! module feeds), and [`Input`], which holds every device's state - [`keyboard`] by physical key,
//! [`mouse`], [`touch`] with [`gestures`], [`gamepad`]s with their [`gamepad_mapping`], the
//! on-screen [`virtual_controls`] - plus the [`actions`] layer most games read through and its
//! shared [`profile_format`].
//!
//! Pointer positions arrive in the canvas's CSS pixels and reach the game in PLAYFIELD pixels
//! (mapped through the letterbox; a pointer over the bars keeps its outside coordinates).
//!
//! UNLIKE THE .NET ENGINE, input keeps flowing while the engine is paused (the browser keeps
//! delivering events), so a pause menu can be driven by engine input.
//!
//! STATE AND COUNTS (held keys and buttons, positions, monotonic press counts) are always
//! current. The PER-FRAME LISTS (key events, mouse events, the wheel, touch beginnings and
//! endings, gestures, gamepad connections) follow THE INPUT LATCH ([`latch`]): inside a fixed step
//! they hold what arrived since the previous step, outside a step what arrived since the previous
//! frame - so a game may read them in `on_fixed_update` OR in `on_frame`, and sees each event once
//! there at any display rate.

pub mod actions;
pub mod gamepad;
pub mod gamepad_mapping;
pub mod gestures;
pub mod keyboard;
pub mod latch;
pub mod mouse;
pub mod profile_format;
pub mod touch;
pub mod virtual_controls;

use crate::math::Vector2;
use crate::presentation::Presentation;
use gamepad::{GamepadSource, Gamepads};
use gestures::{GestureEvent, GestureRecognizers};
use keyboard::{KeyCode, KeyboardState};
use mouse::{MouseButton, MouseState};
use touch::TouchState;
use virtual_controls::VirtualControls;

/// The modifier keys held with an event.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Modifiers {
    /// Shift.
    pub shift: bool,
    /// Control.
    pub ctrl: bool,
    /// Alt (Option on a Mac).
    pub alt: bool,
    /// Meta (the Windows key; Command on a Mac).
    pub meta: bool,
}

impl Modifiers {
    /// None held.
    pub const NONE: Modifiers = Modifiers { shift: false, ctrl: false, alt: false, meta: false };

    /// Whether none is held.
    pub fn is_empty(self) -> bool {
        self == Modifiers::NONE
    }
}

/// What kind of pointer an event came from (the canvas crate's `PointerKind`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PointerKind {
    /// A mouse or trackpad (and any type the browser does not name).
    #[default]
    Mouse,
    /// A pen (it counts as touch).
    Pen,
    /// A finger.
    Touch,
}

/// The kind of device last used, for on-screen prompts (the .NET `InputDeviceKind`, with Touch
/// added).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum InputDeviceKind {
    /// The keyboard or the mouse (the default).
    #[default]
    KeyboardMouse,
    /// A gamepad.
    Gamepad,
    /// A touch screen (or the on-screen controls). Not in .NET.
    Touch,
}

impl InputDeviceKind {
    /// The name ("KeyboardMouse", "Gamepad", "Touch").
    pub fn name(self) -> &'static str {
        match self {
            InputDeviceKind::KeyboardMouse => "KeyboardMouse",
            InputDeviceKind::Gamepad => "Gamepad",
            InputDeviceKind::Touch => "Touch",
        }
    }

    /// The kind of a name.
    pub fn from_name(name: &str) -> Option<InputDeviceKind> {
        match name {
            "KeyboardMouse" => Some(InputDeviceKind::KeyboardMouse),
            "Gamepad" => Some(InputDeviceKind::Gamepad),
            "Touch" => Some(InputDeviceKind::Touch),
            _ => None,
        }
    }
}

/// One input event, in the engine's own browser-free form. The browser module converts the
/// canvas crate's `CanvasInput` (plus page focus and visibility, and pointer-lock movement) into
/// these and hands them to `Engine::handle_input`. Positions are the canvas's CSS pixels.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum InputEvent {
    /// A key went down.
    KeyDown {
        /// The physical key, as the W3C `KeyboardEvent.code` ("KeyW").
        code: String,
        /// The key's value ("w", "ArrowLeft").
        key: String,
        /// The keyboard's auto-repeat.
        repeat: bool,
        /// The modifiers held.
        modifiers: Modifiers,
    },
    /// A key went up.
    KeyUp {
        /// The physical key.
        code: String,
        /// The key's value.
        key: String,
        /// The modifiers held.
        modifiers: Modifiers,
    },
    /// A pointer went down.
    PointerDown {
        /// The pointer's id.
        pointer_id: i64,
        /// Its kind.
        kind: PointerKind,
        /// The button that went down.
        button: MouseButton,
        /// Every button held now (the browser's `buttons` bits).
        buttons: u8,
        /// CSS x.
        x: f32,
        /// CSS y.
        y: f32,
        /// The modifiers held.
        modifiers: Modifiers,
    },
    /// A pointer moved.
    PointerMove {
        /// The pointer's id.
        pointer_id: i64,
        /// Its kind.
        kind: PointerKind,
        /// Every button held now.
        buttons: u8,
        /// CSS x.
        x: f32,
        /// CSS y.
        y: f32,
        /// The modifiers held.
        modifiers: Modifiers,
    },
    /// A pointer went up.
    PointerUp {
        /// The pointer's id.
        pointer_id: i64,
        /// Its kind.
        kind: PointerKind,
        /// The button that went up.
        button: MouseButton,
        /// Every button still held.
        buttons: u8,
        /// CSS x.
        x: f32,
        /// CSS y.
        y: f32,
        /// The modifiers held.
        modifiers: Modifiers,
    },
    /// The browser cancelled a pointer.
    PointerCancel {
        /// The pointer's id.
        pointer_id: i64,
        /// Its kind.
        kind: PointerKind,
    },
    /// The wheel turned (CSS pixels, positive y towards the player).
    Wheel {
        /// Horizontal distance.
        delta_x: f32,
        /// Vertical distance.
        delta_y: f32,
    },
    /// The pointer moved while locked (relative CSS pixels).
    RelativeMouseMove {
        /// Horizontal movement.
        dx: f32,
        /// Vertical movement.
        dy: f32,
    },
    /// The canvas (or the page) lost the keyboard focus: everything held is released.
    FocusLost,
    /// The canvas got the focus back.
    FocusGained,
    /// The page was hidden (another tab, minimised).
    PageHidden,
    /// The page is visible again.
    PageShown,
}

impl InputEvent {
    /// A key-down event (for tests and simulated input).
    pub fn key_down(code: KeyCode) -> InputEvent {
        InputEvent::KeyDown { code: code.code().to_string(), key: String::new(), repeat: false, modifiers: Modifiers::NONE }
    }

    /// A key-up event.
    pub fn key_up(code: KeyCode) -> InputEvent {
        InputEvent::KeyUp { code: code.code().to_string(), key: String::new(), modifiers: Modifiers::NONE }
    }

    /// A pointer-down event of the primary button.
    pub fn pointer_down(pointer_id: i64, kind: PointerKind, x: f32, y: f32) -> InputEvent {
        InputEvent::PointerDown { pointer_id, kind, button: MouseButton::Left, buttons: 1, x, y, modifiers: Modifiers::NONE }
    }

    /// A pointer-move event (the primary button held when `pressed`).
    pub fn pointer_move(pointer_id: i64, kind: PointerKind, x: f32, y: f32, pressed: bool) -> InputEvent {
        InputEvent::PointerMove { pointer_id, kind, buttons: if pressed { 1 } else { 0 }, x, y, modifiers: Modifiers::NONE }
    }

    /// A pointer-up event of the primary button.
    pub fn pointer_up(pointer_id: i64, kind: PointerKind, x: f32, y: f32) -> InputEvent {
        InputEvent::PointerUp { pointer_id, kind, button: MouseButton::Left, buttons: 0, x, y, modifiers: Modifiers::NONE }
    }
}

/// How far a stick or trigger must be pushed (from below it) to count as using the gamepad for
/// [`Input::last_device_used`] (0.5, the action map's stick press threshold).
pub const GAMEPAD_ACTIVITY_THRESHOLD: f32 = 0.5;

/// The pointer id used for the mouse when it is emulated as touch.
pub const EMULATED_TOUCH_ID: i64 = -1;

/// Every device's state (`engine.input`).
#[derive(Debug, Default)]
pub struct Input {
    /// The keyboard.
    pub keyboard: KeyboardState,
    /// The mouse.
    pub mouse: MouseState,
    /// The touch contacts.
    pub touch: TouchState,
    /// The tap, swipe and pinch recognisers (their options are settable).
    pub gestures: GestureRecognizers,
    /// The gamepads.
    pub gamepads: Gamepads,
    /// The on-screen controls.
    pub virtual_controls: VirtualControls,
    /// Whether mouse presses and drags also count as touch (default false: a desktop click is a
    /// mouse click only).
    pub emulate_mouse_as_touch: bool,
    now: f64,
    last_device: InputDeviceKind,
}

impl Input {
    /// No input yet.
    pub fn new() -> Input {
        Input::default()
    }

    /// The input clock: the frame time touch and gestures are measured with.
    pub fn now(&self) -> f64 {
        self.now
    }

    /// The kind of device that produced the most recent press (any key, mouse button, contact or
    /// gamepad button). The action map keeps its own, settable, last device too.
    pub fn last_device_used(&self) -> InputDeviceKind {
        self.last_device
    }

    /// Sets the last device used (restoring a saved value; the on-screen controls follow it).
    pub fn set_last_device_used(&mut self, kind: InputDeviceKind) {
        self.last_device = kind;
    }

    /// Starts a frame: sets the input clock (the engine calls it).
    pub fn begin_frame(&mut self, now: f64) {
        if now.is_finite() {
            self.now = now;
        }
    }

    /// Polls the gamepads from a source (the engine calls it once per frame after the start
    /// action). A new gamepad press - a button, or a stick or trigger pushed past
    /// [`GAMEPAD_ACTIVITY_THRESHOLD`] from below it - makes Gamepad the last device used (a
    /// player steering with the stick alone switches the prompts and hides the on-screen
    /// controls too; a resting stick's drift does not).
    pub fn poll_gamepads(&mut self, source: &mut dyn GamepadSource) {
        let before: u64 = gamepad::GamepadButton::ALL.iter().map(|b| self.gamepads.total_press_count(*b)).sum();
        let pushed_before = self.gamepad_push();
        self.gamepads.update(source);
        let after: u64 = gamepad::GamepadButton::ALL.iter().map(|b| self.gamepads.total_press_count(*b)).sum();
        let pushed_after = self.gamepad_push();
        if after > before || (pushed_before < GAMEPAD_ACTIVITY_THRESHOLD && pushed_after >= GAMEPAD_ACTIVITY_THRESHOLD) {
            self.last_device = InputDeviceKind::Gamepad;
        }
    }

    /// The furthest any mapped pad's stick or trigger is pushed.
    fn gamepad_push(&self) -> f32 {
        self.gamepads
            .connected()
            .filter(|p| p.mapped)
            .map(|p| p.left_stick.magnitude().max(p.right_stick.magnitude()).max(p.left_trigger).max(p.right_trigger))
            .fold(0.0, f32::max)
    }

    /// Handles one event (the engine calls it, after its own start and pause checks).
    pub fn handle_event(&mut self, event: &InputEvent, presentation: &Presentation) {
        match event {
            InputEvent::KeyDown { code, key, repeat, modifiers } => {
                if let Some(code) = KeyCode::from_code(code).or_else(|| KeyCode::from_key_value(key)) {
                    self.keyboard.key_down(code, key, *repeat, *modifiers);
                    if !repeat {
                        self.last_device = InputDeviceKind::KeyboardMouse;
                    }
                }
            }
            InputEvent::KeyUp { code, key, modifiers } => {
                if let Some(code) = KeyCode::from_code(code).or_else(|| KeyCode::from_key_value(key)) {
                    self.keyboard.key_up(code, key, *modifiers);
                }
            }
            InputEvent::PointerDown { pointer_id, kind, button, buttons, x, y, .. } => {
                let position = presentation.css_to_playfield(*x, *y);
                match kind {
                    PointerKind::Mouse => {
                        self.update_mouse_position(position, *x, *y, presentation);
                        self.mouse.press(*button);
                        self.mouse.reconcile_buttons(*buttons);
                        self.last_device = InputDeviceKind::KeyboardMouse;
                        if self.emulate_mouse_as_touch && *button == MouseButton::Left {
                            self.touch_began(EMULATED_TOUCH_ID, position);
                        }
                    }
                    PointerKind::Pen | PointerKind::Touch => {
                        self.last_device = InputDeviceKind::Touch;
                        self.touch_began(*pointer_id, position);
                    }
                }
            }
            InputEvent::PointerMove { pointer_id, kind, buttons, x, y, .. } => {
                let position = presentation.css_to_playfield(*x, *y);
                match kind {
                    PointerKind::Mouse => {
                        self.update_mouse_position(position, *x, *y, presentation);
                        self.mouse.reconcile_buttons(*buttons);
                        if self.emulate_mouse_as_touch && self.touch.touch(EMULATED_TOUCH_ID).is_some() {
                            self.touch_moved(EMULATED_TOUCH_ID, position);
                        }
                    }
                    PointerKind::Pen | PointerKind::Touch => {
                        if self.touch.touch(*pointer_id).is_some() || *buttons != 0 {
                            self.touch_moved(*pointer_id, position);
                        }
                    }
                }
            }
            InputEvent::PointerUp { pointer_id, kind, button, buttons, x, y, .. } => {
                let position = presentation.css_to_playfield(*x, *y);
                match kind {
                    PointerKind::Mouse => {
                        self.update_mouse_position(position, *x, *y, presentation);
                        self.mouse.release(*button);
                        self.mouse.reconcile_buttons(*buttons);
                        if self.emulate_mouse_as_touch && *button == MouseButton::Left {
                            self.touch_ended(EMULATED_TOUCH_ID, position);
                        }
                    }
                    PointerKind::Pen | PointerKind::Touch => self.touch_ended(*pointer_id, position),
                }
            }
            InputEvent::PointerCancel { pointer_id, kind } => match kind {
                PointerKind::Mouse => {
                    self.mouse.release_all();
                    if self.emulate_mouse_as_touch {
                        self.touch_cancelled(EMULATED_TOUCH_ID);
                    }
                }
                PointerKind::Pen | PointerKind::Touch => self.touch_cancelled(*pointer_id),
            },
            InputEvent::Wheel { delta_x, delta_y } => self.mouse.wheel(Vector2::new(*delta_x, *delta_y)),
            InputEvent::RelativeMouseMove { dx, dy } => self.mouse.relative_move(Vector2::new(*dx, *dy)),
            InputEvent::FocusLost | InputEvent::PageHidden => self.release_all(),
            InputEvent::FocusGained | InputEvent::PageShown => {}
        }
    }

    fn update_mouse_position(&mut self, position: Vector2, x: f32, y: f32, presentation: &Presentation) {
        let inside = presentation.css_transform().try_surface_to_buffer(Vector2::new(x, y)).is_some();
        self.mouse.move_to(position, Vector2::new(x, y), inside);
    }

    fn touch_began(&mut self, id: i64, position: Vector2) {
        // A known id touching down again: its first contact ENDS (cancelled - it counts for no
        // gesture) for the on-screen controls and the recognisers too, not only in the list.
        if self.touch.touch(id).is_some() {
            self.touch_cancelled(id);
        }
        let point = self.touch.begin(id, position, self.now);
        // A control still held by a contact that is gone (its end never arrived) lets go.
        let active: Vec<i64> = self.touch.active_touches().iter().map(|t| t.id).collect();
        self.virtual_controls.release_stale(&active);
        if self.virtual_controls.is_visible(self.last_device) && self.virtual_controls.touch_began(id, position) {
            return;
        }
        self.gestures.touch_began(&point, self.now);
    }

    fn touch_moved(&mut self, id: i64, position: Vector2) {
        let (point, began) = self.touch.move_to(id, position, self.now);
        if self.virtual_controls.touch_moved(id, position) {
            return;
        }
        if began {
            if self.virtual_controls.is_visible(self.last_device) && self.virtual_controls.touch_began(id, position) {
                return;
            }
            self.gestures.touch_began(&point, self.now);
        } else {
            self.gestures.touch_moved(&point);
        }
    }

    fn touch_ended(&mut self, id: i64, position: Vector2) {
        if let Some(point) = self.touch.end(id, position) {
            if !self.virtual_controls.touch_ended(id) {
                self.gestures.touch_ended(&point, self.now);
            }
        }
    }

    fn touch_cancelled(&mut self, id: i64) {
        if self.touch.cancel(id).is_some() && !self.virtual_controls.touch_ended(id) {
            self.gestures.touch_cancelled(id);
        }
    }

    /// Releases everything held: keys, mouse buttons, contacts, on-screen controls (focus lost,
    /// page hidden).
    pub fn release_all(&mut self) {
        self.keyboard.release_all();
        self.mouse.release_all();
        for point in self.touch.cancel_all() {
            self.virtual_controls.touch_ended(point.id);
        }
        self.virtual_controls.release_all();
        self.gestures.reset();
    }

    /// This frame's gestures.
    pub fn gestures(&self) -> &[GestureEvent] {
        self.gestures.events()
    }

    /// Ends a frame: every per-frame list's frame view is cleared (the engine calls it after the
    /// game has drawn); events no fixed step has seen yet keep waiting for one.
    pub fn end_frame(&mut self) {
        self.keyboard.end_frame();
        self.mouse.end_frame();
        self.touch.end_frame();
        self.gestures.end_frame();
        self.gamepads.end_frame();
    }

    /// A fixed step begins (the engine calls it before the world's step): until
    /// [`end_step`](Self::end_step) every per-frame list shows what arrived since the previous
    /// step (THE INPUT LATCH).
    pub fn begin_step(&mut self) {
        self.keyboard.begin_step();
        self.mouse.begin_step();
        self.touch.begin_step();
        self.gestures.begin_step();
        self.gamepads.begin_step();
    }

    /// The fixed step ended (the engine calls it after `on_fixed_update`): the lists show the
    /// frame's events again.
    pub fn end_step(&mut self) {
        self.keyboard.end_step();
        self.mouse.end_step();
        self.touch.end_step();
        self.gestures.end_step();
        self.gamepads.end_step();
    }

    /// Drops every event waiting for a fixed step (the engine calls it at the end of a frame
    /// that did not step the simulation: paused, stopped, waiting for the start action, or the
    /// fixed step off - those events were seen by that frame's callbacks only).
    pub fn discard_step_events(&mut self) {
        self.keyboard.discard_step_events();
        self.mouse.discard_step_events();
        self.touch.discard_step_events();
        self.gestures.discard_step_events();
        self.gamepads.discard_step_events();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presentation::RenderResolution;
    use gestures::GestureEvent;
    use virtual_controls::{VirtualButton, VirtualControlsVisibility, VirtualOutput};

    fn presentation() -> Presentation {
        let mut p = Presentation::new(RenderResolution::Fixed { width: 640, height: 360 });
        p.update_canvas(1280.0, 720.0, 1.0);
        p
    }

    #[test]
    fn keys_map_to_physical_positions_with_a_key_value_fallback() {
        let p = presentation();
        let mut input = Input::new();
        input.handle_event(&InputEvent::KeyDown { code: "KeyW".into(), key: "z".into(), repeat: false, modifiers: Modifiers::NONE }, &p);
        assert!(input.keyboard.is_down(KeyCode::KeyW));
        assert_eq!(input.keyboard.display_name(KeyCode::KeyW), "Z");
        input.handle_event(&InputEvent::KeyDown { code: String::new(), key: "a".into(), repeat: false, modifiers: Modifiers::NONE }, &p);
        assert!(input.keyboard.is_down(KeyCode::KeyA));
        input.handle_event(&InputEvent::KeyDown { code: "Weird".into(), key: "Unidentified".into(), repeat: false, modifiers: Modifiers::NONE }, &p);
        input.handle_event(&InputEvent::KeyUp { code: "KeyW".into(), key: "z".into(), modifiers: Modifiers::NONE }, &p);
        assert!(!input.keyboard.is_down(KeyCode::KeyW));
        input.handle_event(&InputEvent::FocusLost, &p);
        assert!(!input.keyboard.is_down(KeyCode::KeyA));
    }

    #[test]
    fn a_cancelled_mouse_pointer_or_a_lost_focus_cancels_the_button_never_a_release() {
        use crate::input::mouse::MouseEventKind;
        let p = presentation();
        for end in [InputEvent::PointerCancel { pointer_id: 1, kind: PointerKind::Mouse }, InputEvent::FocusLost, InputEvent::PageHidden] {
            let mut input = Input::new();
            input.handle_event(&InputEvent::pointer_down(1, PointerKind::Mouse, 640.0, 360.0), &p);
            input.handle_event(&end, &p);
            let kinds: Vec<MouseEventKind> = input.mouse.events().iter().map(|e| e.kind).collect();
            assert!(!input.mouse.is_down(MouseButton::Left), "{end:?}");
            assert!(kinds.contains(&MouseEventKind::ButtonCancelled(MouseButton::Left)), "{end:?}: {kinds:?}");
            assert!(!kinds.contains(&MouseEventKind::ButtonReleased(MouseButton::Left)), "{end:?}: a drag would be dropped: {kinds:?}");
        }
        // A real release is still a release.
        let mut input = Input::new();
        input.handle_event(&InputEvent::pointer_down(1, PointerKind::Mouse, 640.0, 360.0), &p);
        input.handle_event(&InputEvent::pointer_up(1, PointerKind::Mouse, 640.0, 360.0), &p);
        assert!(input.mouse.events().iter().any(|e| e.kind == MouseEventKind::ButtonReleased(MouseButton::Left)));
    }

    #[test]
    fn the_mouse_is_mapped_through_the_letterbox() {
        let p = presentation();
        let mut input = Input::new();
        input.handle_event(&InputEvent::pointer_down(1, PointerKind::Mouse, 640.0, 360.0), &p);
        assert_eq!(input.mouse.position(), Vector2::new(320.0, 180.0));
        assert!(input.mouse.is_down(MouseButton::Left));
        assert!(input.mouse.is_inside());
        input.handle_event(&InputEvent::PointerMove { pointer_id: 1, kind: PointerKind::Mouse, buttons: 1 | 2, x: 0.0, y: 0.0, modifiers: Modifiers::NONE }, &p);
        assert!(input.mouse.is_down(MouseButton::Right));
        input.handle_event(&InputEvent::pointer_up(1, PointerKind::Mouse, 0.0, 0.0), &p);
        assert!(!input.mouse.is_down(MouseButton::Left));
        input.handle_event(&InputEvent::PointerCancel { pointer_id: 1, kind: PointerKind::Mouse }, &p);
        assert!(!input.mouse.is_down(MouseButton::Right));
        input.handle_event(&InputEvent::Wheel { delta_x: 0.0, delta_y: 5.0 }, &p);
        input.handle_event(&InputEvent::RelativeMouseMove { dx: 1.0, dy: 1.0 }, &p);
        assert_eq!(input.mouse.wheel_this_frame().y, 5.0);
        assert_eq!(input.mouse.relative_delta(), Vector2::ONE);
        assert!(input.touch.active_touches().is_empty(), "the mouse is not touch by default");
        assert_eq!(input.last_device_used(), InputDeviceKind::KeyboardMouse);
    }

    #[test]
    fn touches_feed_the_recognisers_and_set_the_device() {
        let p = presentation();
        let mut input = Input::new();
        input.begin_frame(1.0);
        input.handle_event(&InputEvent::pointer_down(7, PointerKind::Touch, 200.0, 200.0), &p);
        assert_eq!(input.last_device_used(), InputDeviceKind::Touch);
        assert_eq!(input.touch.active_touches()[0].position, Vector2::new(100.0, 100.0));
        input.handle_event(&InputEvent::pointer_up(7, PointerKind::Touch, 202.0, 200.0), &p);
        assert!(matches!(input.gestures(), [GestureEvent::Tap(_)]));
        input.end_frame();
        assert!(input.gestures().is_empty());
        input.handle_event(&InputEvent::pointer_move(8, PointerKind::Pen, 10.0, 10.0, false), &p);
        assert!(input.touch.active_touches().is_empty(), "a hovering pen is no contact");
        input.handle_event(&InputEvent::pointer_move(8, PointerKind::Pen, 10.0, 10.0, true), &p);
        assert_eq!(input.touch.active_touches().len(), 1, "a contact first seen moving begins");
        input.handle_event(&InputEvent::PointerCancel { pointer_id: 8, kind: PointerKind::Pen }, &p);
        assert!(input.touch.active_touches().is_empty());
    }

    #[test]
    fn the_mouse_can_be_emulated_as_touch() {
        let p = presentation();
        let mut input = Input::new();
        input.emulate_mouse_as_touch = true;
        input.handle_event(&InputEvent::pointer_down(1, PointerKind::Mouse, 100.0, 100.0), &p);
        assert!(input.touch.touch(EMULATED_TOUCH_ID).is_some());
        input.handle_event(&InputEvent::pointer_move(1, PointerKind::Mouse, 110.0, 100.0, true), &p);
        input.handle_event(&InputEvent::pointer_up(1, PointerKind::Mouse, 110.0, 100.0), &p);
        assert!(matches!(input.gestures(), [GestureEvent::Tap(_)]));
        input.handle_event(&InputEvent::pointer_down(1, PointerKind::Mouse, 100.0, 100.0), &p);
        input.handle_event(&InputEvent::PointerCancel { pointer_id: 1, kind: PointerKind::Mouse }, &p);
        assert!(input.touch.active_touches().is_empty());
    }

    #[test]
    fn on_screen_controls_capture_their_contacts() {
        let p = presentation();
        let mut input = Input::new();
        input.virtual_controls.add_button(VirtualButton::new("fire", Vector2::new(100.0, 100.0), 30.0, VirtualOutput::Button(gamepad::GamepadButton::A)));
        input.handle_event(&InputEvent::pointer_down(3, PointerKind::Touch, 200.0, 200.0), &p);
        assert!(input.virtual_controls.is_captured(3));
        input.handle_event(&InputEvent::pointer_up(3, PointerKind::Touch, 200.0, 200.0), &p);
        assert!(input.gestures().is_empty(), "a captured contact makes no tap");
        input.virtual_controls.visibility = VirtualControlsVisibility::AlwaysHidden;
        input.handle_event(&InputEvent::pointer_down(4, PointerKind::Touch, 200.0, 200.0), &p);
        assert!(!input.virtual_controls.is_captured(4));
        input.handle_event(&InputEvent::PageHidden, &p);
        assert!(input.touch.active_touches().is_empty());
    }

    #[test]
    fn names_of_device_kinds() {
        for k in [InputDeviceKind::KeyboardMouse, InputDeviceKind::Gamepad, InputDeviceKind::Touch] {
            assert_eq!(InputDeviceKind::from_name(k.name()), Some(k));
        }
        assert_eq!(InputDeviceKind::from_name("x"), None);
        assert!(Modifiers::NONE.is_empty());
        let mut input = Input::new();
        input.set_last_device_used(InputDeviceKind::Gamepad);
        assert_eq!(input.last_device_used(), InputDeviceKind::Gamepad);
        input.begin_frame(f64::NAN);
        assert_eq!(input.now(), 0.0);
        let _ = InputEvent::key_up(KeyCode::KeyA);
        let _ = InputEvent::key_down(KeyCode::KeyA);
    }

    #[test]
    fn a_reused_touch_id_or_a_lost_end_does_not_leave_a_control_stuck() {
        let p = presentation();
        let mut input = Input::new();
        input.virtual_controls.add_button(VirtualButton::new("a", Vector2::new(100.0, 100.0), 30.0, VirtualOutput::Button(gamepad::GamepadButton::A)));
        input.virtual_controls.add_button(VirtualButton::new("b", Vector2::new(300.0, 100.0), 30.0, VirtualOutput::Button(gamepad::GamepadButton::B)));
        // Id 1 presses "a"; its end is lost; the browser reuses id 1 on "b".
        input.handle_event(&InputEvent::pointer_down(1, PointerKind::Touch, 200.0, 200.0), &p);
        assert!(input.virtual_controls.button("a").unwrap().is_pressed());
        input.handle_event(&InputEvent::pointer_down(1, PointerKind::Touch, 600.0, 200.0), &p);
        assert!(!input.virtual_controls.button("a").unwrap().is_pressed(), "the first capture ended");
        assert!(input.virtual_controls.button("b").unwrap().is_pressed());
        input.handle_event(&InputEvent::pointer_up(1, PointerKind::Touch, 600.0, 200.0), &p);
        assert!(!input.virtual_controls.button("b").unwrap().is_pressed());
        // A lost end and a NEW id: the stale capture lets go at the next touch.
        input.handle_event(&InputEvent::pointer_down(2, PointerKind::Touch, 200.0, 200.0), &p);
        input.touch.cancel(2); // the end of 2 never reached the controls
        input.handle_event(&InputEvent::pointer_down(3, PointerKind::Touch, 900.0, 600.0), &p);
        assert!(!input.virtual_controls.button("a").unwrap().is_pressed(), "freed at the next touch");
    }

    #[test]
    fn steering_with_the_stick_alone_makes_the_gamepad_the_last_device() {
        use gamepad::SimulatedGamepadSource;
        use gamepad_mapping::RawGamepadSnapshot;
        let p = presentation();
        let mut input = Input::new();
        let mut pads = SimulatedGamepadSource { pads: vec![RawGamepadSnapshot::standard(0, "pad")], rumble_supported: false, rumble_log: vec![] };
        pads.pads[0].axes[0] = 0.2; // drift
        input.poll_gamepads(&mut pads);
        input.handle_event(&InputEvent::pointer_down(1, PointerKind::Touch, 10.0, 10.0), &p);
        assert_eq!(input.last_device_used(), InputDeviceKind::Touch);
        input.poll_gamepads(&mut pads);
        assert_eq!(input.last_device_used(), InputDeviceKind::Touch, "drift is not use");
        pads.pads[0].axes[0] = 0.9;
        input.poll_gamepads(&mut pads);
        assert_eq!(input.last_device_used(), InputDeviceKind::Gamepad);
        input.handle_event(&InputEvent::pointer_down(2, PointerKind::Touch, 10.0, 10.0), &p);
        input.poll_gamepads(&mut pads);
        assert_eq!(input.last_device_used(), InputDeviceKind::Touch, "a stick held still is not new use");
    }
}
