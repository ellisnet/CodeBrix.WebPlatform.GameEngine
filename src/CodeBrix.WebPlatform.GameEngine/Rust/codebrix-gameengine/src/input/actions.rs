//! Input actions (the .NET `InputActionMap` layer): [`InputBinding`], [`InputBindingProfile`],
//! [`InputRepeat`] and [`InputActionMap`] - keys, gamepad buttons, D-pad and stick directions,
//! mouse buttons, on-screen buttons and touch gestures (tap, swipe) turned into NAMED ACTIONS.
//!
//! ```
//! use codebrix_gameengine::input::actions::{InputActionMap, InputBinding, InputBindingProfile, InputRepeat};
//! use codebrix_gameengine::input::gamepad::{GamepadButton, GamepadStick, StickDirection};
//! use codebrix_gameengine::input::keyboard::KeyCode;
//! use codebrix_gameengine::input::{Input, InputEvent};
//! use codebrix_gameengine::presentation::{Presentation, RenderResolution};
//!
//! let classic = InputBindingProfile::new("Classic")
//!     .bind("Fire", [InputBinding::key(KeyCode::Space), InputBinding::gamepad_button(GamepadButton::A)])
//!     .bind("MenuUp", [InputBinding::key(KeyCode::ArrowUp), InputBinding::dpad(StickDirection::UP),
//!                      InputBinding::stick_push(GamepadStick::Left, StickDirection::UP)]);
//! let mut map = InputActionMap::new(classic);
//! map.set_repeat("MenuUp", InputRepeat::new(0.35, 0.1));
//! let mut input = Input::new();
//! let presentation = Presentation::new(RenderResolution::Fixed { width: 640, height: 360 });
//! map.update(&mut input, 1.0 / 60.0);                       // FIRST, once per fixed step
//! input.handle_event(&InputEvent::key_down(KeyCode::Space), &presentation);
//! map.update(&mut input, 1.0 / 60.0);
//! assert!(map.was_pressed("Fire") && map.is_held("Fire"));
//! ```
//!
//! What it guarantees (as the .NET map documents):
//! - EDGES ARE LATCHED: devices keep monotonic press counts, so a tap shorter than one step is
//!   never lost - the next update sees `was_pressed` AND `is_held`, the one after `was_released`.
//!   A held input released and pressed again between two updates (a quick double tap) is not lost
//!   either: that update reports `was_released` AND `was_pressed` (and `is_held`). Not in the .NET
//!   documents.
//! - ONE PRESS PER ACTION, however many bindings drive it (holding Left on the keyboard and then
//!   on the D-pad is one press; `last_device` follows the second device).
//! - HELD AT START DOES NOT COUNT until released: whatever is held at the map's first update
//!   gives no press, no hold and no repeat; [`InputActionMap::suppress_held`] does the same when a
//!   screen starts, and after a profile swap the newly bound inputs that are held wait too.
//! - HOLD-TO-REPEAT at a constant rate: the press triggers at once, the first repeat after
//!   `delay`, then one per `interval`; a long stall gives ONE repeat, never a burst.
//! - STICK AS A DIRECTION: on past `stick_press_threshold` (0.5), off only inside
//!   `stick_release_threshold` (0.3), and after turning off that axis cannot turn on again,
//!   either way, for `stick_settle_seconds` (0.08) - the spring-back overshoot.
//! - ALL GAMEPADS: buttons count on any pad (and on the on-screen controls); each stick reads the
//!   pad pushed furthest; an unplugged pad releases what it held.
//! - KEY CLAIMS: the map claims its active profile's keys on the keyboard (so the browser module
//!   stops their default action) and withdraws only its own claims.

use std::collections::{HashMap, HashSet};

use super::gamepad::{GamepadButton, GamepadStick, GamepadStickState, StickDirection, DEFAULT_DEAD_ZONE};
use super::gestures::SwipeDirection;
use super::keyboard::KeyCode;
use super::mouse::MouseButton;
use super::{Input, InputDeviceKind};

/// One input that drives an action.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum InputBinding {
    /// A key (by physical position), with an optional display name for prompts.
    Key {
        /// The key.
        code: KeyCode,
        /// The name to show (default: the keyboard's label for the key).
        display_name: Option<String>,
    },
    /// A named gamepad button on any pad (or an on-screen button acting as it).
    GamepadButton(GamepadButton),
    /// A D-pad direction (a single direction; a diagonal is held when both are).
    DPad(StickDirection),
    /// A stick pushed in a direction, read with hysteresis (see the module documentation). A
    /// DIAGONAL (`UP | LEFT`) is on while BOTH of its axes are pushed past the press threshold
    /// (each axis with its own hysteresis and settle); a direction naming opposite sides
    /// (`UP | DOWN`) or none never turns on.
    StickPush {
        /// The stick.
        stick: GamepadStick,
        /// The direction (one direction or a diagonal).
        direction: StickDirection,
    },
    /// A mouse button. Not in .NET.
    MouseButton(MouseButton),
    /// An on-screen button by id. Not in .NET.
    VirtualButton(String),
    /// A tap anywhere (not on an on-screen control): a press that is released at the next
    /// update. Counted, so a tap is never lost or seen twice whatever the display rate. Not in
    /// .NET.
    Tap,
    /// A swipe in a direction (as [`Tap`](InputBinding::Tap): pressed for one update). Not in
    /// .NET.
    Swipe(SwipeDirection),
}

/// The kind of an [`InputBinding`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InputBindingKind {
    /// A key.
    Key,
    /// A gamepad button.
    GamepadButton,
    /// A D-pad direction.
    DPad,
    /// A stick push.
    StickPush,
    /// A mouse button.
    MouseButton,
    /// An on-screen button.
    VirtualButton,
    /// A tap or a swipe.
    Gesture,
}

impl InputBinding {
    /// A key.
    pub fn key(code: KeyCode) -> InputBinding {
        InputBinding::Key { code, display_name: None }
    }

    /// A key with a display name (the .NET `Key(keyCode, displayName)`).
    pub fn key_named(code: KeyCode, display_name: &str) -> InputBinding {
        InputBinding::Key { code, display_name: Some(display_name.to_string()) }
    }

    /// A gamepad button.
    pub fn gamepad_button(button: GamepadButton) -> InputBinding {
        InputBinding::GamepadButton(button)
    }

    /// A D-pad direction.
    pub fn dpad(direction: StickDirection) -> InputBinding {
        InputBinding::DPad(direction)
    }

    /// A stick pushed in a direction.
    pub fn stick_push(stick: GamepadStick, direction: StickDirection) -> InputBinding {
        InputBinding::StickPush { stick, direction }
    }

    /// A mouse button.
    pub fn mouse_button(button: MouseButton) -> InputBinding {
        InputBinding::MouseButton(button)
    }

    /// An on-screen button by id.
    pub fn virtual_button(id: &str) -> InputBinding {
        InputBinding::VirtualButton(id.to_string())
    }

    /// A tap anywhere. Not in .NET.
    pub fn tap() -> InputBinding {
        InputBinding::Tap
    }

    /// A swipe in a direction. Not in .NET.
    pub fn swipe(direction: SwipeDirection) -> InputBinding {
        InputBinding::Swipe(direction)
    }

    /// The binding's kind.
    pub fn kind(&self) -> InputBindingKind {
        match self {
            InputBinding::Key { .. } => InputBindingKind::Key,
            InputBinding::GamepadButton(_) => InputBindingKind::GamepadButton,
            InputBinding::DPad(_) => InputBindingKind::DPad,
            InputBinding::StickPush { .. } => InputBindingKind::StickPush,
            InputBinding::MouseButton(_) => InputBindingKind::MouseButton,
            InputBinding::VirtualButton(_) => InputBindingKind::VirtualButton,
            InputBinding::Tap | InputBinding::Swipe(_) => InputBindingKind::Gesture,
        }
    }

    /// The device kind the binding belongs to (an on-screen button: Touch).
    pub fn device(&self) -> InputDeviceKind {
        match self {
            InputBinding::Key { .. } | InputBinding::MouseButton(_) => InputDeviceKind::KeyboardMouse,
            InputBinding::GamepadButton(_) | InputBinding::DPad(_) | InputBinding::StickPush { .. } => InputDeviceKind::Gamepad,
            InputBinding::VirtualButton(_) | InputBinding::Tap | InputBinding::Swipe(_) => InputDeviceKind::Touch,
        }
    }

    /// The binding in words, for an input log ("key Enter", "button A", "dpad Left",
    /// "stick Left Up", "mouse Left", "touch fire", "gesture Tap", "gesture Swipe Left").
    pub fn describe(&self) -> String {
        match self {
            InputBinding::Key { code, display_name } => format!("key {}", display_name.as_deref().unwrap_or(code.default_name())),
            InputBinding::GamepadButton(b) => format!("button {}", b.name()),
            InputBinding::DPad(d) => format!("dpad {}", d.name()),
            InputBinding::StickPush { stick, direction } => format!("stick {} {}", stick.name(), direction.name()),
            InputBinding::MouseButton(b) => format!("mouse {}", b.name()),
            InputBinding::VirtualButton(id) => format!("touch {id}"),
            InputBinding::Tap => "gesture Tap".to_string(),
            InputBinding::Swipe(d) => format!("gesture Swipe {}", d.name()),
        }
    }
}

/// Named actions and the bindings of each (the .NET `InputBindingProfile`). Actions keep the
/// order they were first bound in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InputBindingProfile {
    name: String,
    actions: Vec<(String, Vec<InputBinding>)>,
}

impl InputBindingProfile {
    /// An empty profile.
    pub fn new(name: &str) -> InputBindingProfile {
        InputBindingProfile { name: name.to_string(), actions: Vec::new() }
    }

    /// The profile's name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Renames the profile.
    pub fn set_name(&mut self, name: &str) {
        self.name = name.to_string();
    }

    /// Adds bindings to an action (made if new); chains.
    pub fn bind(mut self, action: &str, bindings: impl IntoIterator<Item = InputBinding>) -> InputBindingProfile {
        self.add_bindings(action, bindings);
        self
    }

    /// Replaces an action's bindings; chains.
    pub fn rebind(mut self, action: &str, bindings: impl IntoIterator<Item = InputBinding>) -> InputBindingProfile {
        self.set_bindings(action, bindings);
        self
    }

    /// Removes an action; chains.
    pub fn unbind(mut self, action: &str) -> InputBindingProfile {
        self.remove_action(action);
        self
    }

    /// Adds bindings to an action in place (a binding the action already has is not added twice).
    pub fn add_bindings(&mut self, action: &str, bindings: impl IntoIterator<Item = InputBinding>) {
        let index = match self.actions.iter().position(|(a, _)| a == action) {
            Some(i) => i,
            None => {
                self.actions.push((action.to_string(), Vec::new()));
                self.actions.len() - 1
            }
        };
        let list = &mut self.actions[index].1;
        for binding in bindings {
            if !list.contains(&binding) {
                list.push(binding);
            }
        }
    }

    /// Replaces an action's bindings in place (made if new).
    pub fn set_bindings(&mut self, action: &str, bindings: impl IntoIterator<Item = InputBinding>) {
        match self.actions.iter_mut().find(|(a, _)| a == action) {
            Some((_, list)) => list.clear(),
            None => self.actions.push((action.to_string(), Vec::new())),
        }
        self.add_bindings(action, bindings);
    }

    /// Removes an action in place; returns whether it was there.
    pub fn remove_action(&mut self, action: &str) -> bool {
        let before = self.actions.len();
        self.actions.retain(|(a, _)| a != action);
        before != self.actions.len()
    }

    /// An action's bindings (empty when the action is not bound).
    pub fn get_bindings(&self, action: &str) -> &[InputBinding] {
        self.actions.iter().find(|(a, _)| a == action).map(|(_, b)| b.as_slice()).unwrap_or(&[])
    }

    /// Whether the profile binds an action.
    pub fn contains_action(&self, action: &str) -> bool {
        self.actions.iter().any(|(a, _)| a == action)
    }

    /// A copy under another name (the .NET `Copy`).
    pub fn copy(&self, name: &str) -> InputBindingProfile {
        InputBindingProfile { name: name.to_string(), actions: self.actions.clone() }
    }

    /// The action names, in order.
    pub fn actions(&self) -> Vec<&str> {
        self.actions.iter().map(|(a, _)| a.as_str()).collect()
    }

    /// Every action with its bindings, in order.
    pub fn entries(&self) -> &[(String, Vec<InputBinding>)] {
        &self.actions
    }

    /// Every key the profile binds, each once, in the order first bound.
    pub fn key_codes(&self) -> Vec<KeyCode> {
        let mut seen = HashSet::new();
        let mut keys = Vec::new();
        for (_, bindings) in &self.actions {
            for b in bindings {
                if let InputBinding::Key { code, .. } = b {
                    if seen.insert(*code) {
                        keys.push(*code);
                    }
                }
            }
        }
        keys
    }
}

/// Hold-to-repeat timing (the .NET `InputRepeat(delay, interval)`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InputRepeat {
    /// Seconds from the press to the first repeat.
    pub delay: f64,
    /// Seconds between repeats.
    pub interval: f64,
}

impl InputRepeat {
    /// The smallest interval accepted.
    pub const MIN_INTERVAL: f64 = 0.001;

    /// Repeat timing (a delay below 0 or not a number is 0; an interval is at least 1 ms).
    pub fn new(delay: f64, interval: f64) -> InputRepeat {
        let delay = if delay.is_finite() { delay.max(0.0) } else { 0.0 };
        let interval = if interval.is_finite() { interval.max(Self::MIN_INTERVAL) } else { Self::MIN_INTERVAL };
        InputRepeat { delay, interval }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct BindingState {
    last_presses: u64,
    last_level: bool,
    blocked: bool,
    stick_on: bool,
}

#[derive(Clone, Debug, Default)]
struct ActionState {
    held: bool,
    pressed: bool,
    released: bool,
    triggered: bool,
    next_repeat: Option<f64>,
}

/// The action map (the .NET `InputActionMap`). Call [`update`](Self::update) FIRST in every
/// fixed step, then read the actions.
#[derive(Clone, Debug)]
pub struct InputActionMap {
    profile: InputBindingProfile,
    /// A stick push turns on past this (0.5).
    pub stick_press_threshold: f32,
    /// A stick push turns off only inside this (0.3).
    pub stick_release_threshold: f32,
    /// After a stick push turns off, that axis cannot turn on again for this long (0.08 s).
    pub stick_settle_seconds: f64,
    /// `get_axis` and `get_stick` treat a stick inside this as centred (0.15).
    pub stick_dead_zone: f32,
    /// Whether the map claims its profile's keys on the keyboard (true).
    pub claim_keys: bool,
    binding_states: Vec<Vec<Option<BindingState>>>,
    action_states: Vec<ActionState>,
    index: HashMap<String, usize>,
    repeats: HashMap<String, InputRepeat>,
    settle_until: HashMap<(GamepadStick, bool), f64>,
    sticks: [GamepadStickState; 2],
    stick_from_touch: [bool; 2],
    last_device: InputDeviceKind,
    pressed_bindings: Vec<String>,
    simulated: Vec<String>,
    own_claims: Vec<KeyCode>,
    suppress_pending: bool,
    clear_pending: bool,
    time: f64,
}

impl InputActionMap {
    /// A map over a profile, with the .NET thresholds.
    pub fn new(profile: InputBindingProfile) -> InputActionMap {
        let mut map = InputActionMap {
            profile: InputBindingProfile::default(),
            stick_press_threshold: 0.5,
            stick_release_threshold: 0.3,
            stick_settle_seconds: 0.08,
            stick_dead_zone: DEFAULT_DEAD_ZONE,
            claim_keys: true,
            binding_states: Vec::new(),
            action_states: Vec::new(),
            index: HashMap::new(),
            repeats: HashMap::new(),
            settle_until: HashMap::new(),
            sticks: [GamepadStickState::CENTERED; 2],
            stick_from_touch: [false; 2],
            last_device: InputDeviceKind::KeyboardMouse,
            pressed_bindings: Vec::new(),
            simulated: Vec::new(),
            own_claims: Vec::new(),
            suppress_pending: false,
            clear_pending: false,
            time: 0.0,
        };
        map.set_profile(profile);
        map
    }

    /// The active profile.
    pub fn profile(&self) -> &InputBindingProfile {
        &self.profile
    }

    /// Swaps the profile. Bindings both profiles have keep their state; inputs the new profile
    /// newly binds that are held wait for their release; actions the new profile does not bind
    /// read as idle.
    pub fn set_profile(&mut self, profile: InputBindingProfile) {
        let mut binding_states = Vec::with_capacity(profile.actions.len());
        let mut action_states = Vec::with_capacity(profile.actions.len());
        let mut index = HashMap::new();
        for (i, (action, bindings)) in profile.actions.iter().enumerate() {
            let old = self.index.get(action).copied();
            let states = bindings
                .iter()
                .map(|b| {
                    old.and_then(|o| {
                        let pos = self.profile.actions[o].1.iter().position(|ob| ob == b)?;
                        self.binding_states[o][pos]
                    })
                })
                .collect();
            binding_states.push(states);
            action_states.push(old.map(|o| self.action_states[o].clone()).unwrap_or_default());
            index.insert(action.clone(), i);
        }
        self.profile = profile;
        self.binding_states = binding_states;
        self.action_states = action_states;
        self.index = index;
    }

    /// Sets an action's hold-to-repeat timing (any time).
    pub fn set_repeat(&mut self, action: &str, repeat: InputRepeat) {
        self.repeats.insert(action.to_string(), repeat);
    }

    /// Removes an action's repeat (its `is_triggered` is then its `was_pressed`).
    pub fn clear_repeat(&mut self, action: &str) {
        self.repeats.remove(action);
        if let Some(&i) = self.index.get(action) {
            self.action_states[i].next_repeat = None;
        }
    }

    /// An action's repeat timing.
    pub fn repeat(&self, action: &str) -> Option<InputRepeat> {
        self.repeats.get(action).copied()
    }

    /// Whatever is held at the next update gives no press, no hold and no repeat until released
    /// (call it when a screen starts).
    pub fn suppress_held(&mut self) {
        self.suppress_pending = true;
    }

    /// Drops the edges waiting for the next update (presses and taps not yet read, simulated
    /// presses).
    pub fn clear_latched(&mut self) {
        self.clear_pending = true;
        self.simulated.clear();
    }

    /// Latches a press of an action that no binding made (a hidden page asking for a pause, a
    /// scripted demo): the next update reports it pressed and triggered.
    pub fn simulate_press(&mut self, action: &str) {
        self.simulated.push(action.to_string());
    }

    /// The kind of device of the most recent press, for on-screen prompts.
    pub fn last_device(&self) -> InputDeviceKind {
        self.last_device
    }

    /// Sets the last device (restoring a saved value).
    pub fn set_last_device(&mut self, kind: InputDeviceKind) {
        self.last_device = kind;
    }

    /// Records a device used outside the map (a mouse click, a touch).
    pub fn note_device_used(&mut self, kind: InputDeviceKind) {
        self.last_device = kind;
    }

    /// The map's own clock: the sum of every step it was updated with.
    pub fn time(&self) -> f64 {
        self.time
    }

    /// Withdraws the map's key claims (before dropping the map, if the keyboard lives on).
    pub fn release_key_claims(&mut self, input: &mut Input) {
        for code in self.own_claims.drain(..) {
            input.keyboard.unclaim_key(code);
        }
    }

    fn sync_claims(&mut self, input: &mut Input) {
        let wanted: Vec<KeyCode> = if self.claim_keys { self.profile.key_codes() } else { Vec::new() };
        let mut kept = Vec::new();
        for code in self.own_claims.drain(..) {
            if wanted.contains(&code) {
                kept.push(code);
            } else {
                input.keyboard.unclaim_key(code);
            }
        }
        for code in wanted {
            if !kept.contains(&code) {
                input.keyboard.claim_key(code);
                kept.push(code);
            }
        }
        self.own_claims = kept;
    }

    fn read_sticks(&mut self, input: &Input) {
        for (i, stick) in [GamepadStick::Left, GamepadStick::Right].into_iter().enumerate() {
            let pad = input.gamepads.furthest_stick(stick);
            let touch = input.virtual_controls.stick(stick);
            if touch.magnitude() > pad.magnitude() {
                self.sticks[i] = touch;
                self.stick_from_touch[i] = true;
            } else {
                self.sticks[i] = pad;
                self.stick_from_touch[i] = false;
            }
        }
    }

    fn stick_index(stick: GamepadStick) -> usize {
        match stick {
            GamepadStick::Left => 0,
            GamepadStick::Right => 1,
        }
    }

    /// Level and monotonic press count of a non-stick binding (`None` count: level only), with
    /// the device a fresh press came from.
    fn read_binding(binding: &InputBinding, input: &Input) -> (bool, Option<u64>, InputDeviceKind) {
        match binding {
            InputBinding::Key { code, .. } => {
                (input.keyboard.is_down(*code), Some(input.keyboard.press_count(*code)), InputDeviceKind::KeyboardMouse)
            }
            InputBinding::MouseButton(b) => (input.mouse.is_down(*b), Some(input.mouse.press_count(*b)), InputDeviceKind::KeyboardMouse),
            InputBinding::VirtualButton(id) => match input.virtual_controls.button(id) {
                Some(b) => (b.is_pressed(), Some(b.press_count()), InputDeviceKind::Touch),
                None => (false, Some(0), InputDeviceKind::Touch),
            },
            InputBinding::GamepadButton(button) => Self::read_pad_button(*button, input),
            InputBinding::DPad(direction) => match GamepadButton::dpad(*direction) {
                Some(button) => Self::read_pad_button(button, input),
                None => {
                    let flags = direction.flags();
                    let held = !flags.is_empty()
                        && flags.iter().all(|d| {
                            let b = GamepadButton::dpad(*d).expect("single flag");
                            input.gamepads.any_down(b) || input.virtual_controls.pad_buttons().contains(b)
                        });
                    (held, None, InputDeviceKind::Gamepad)
                }
            },
            InputBinding::StickPush { .. } => (false, None, InputDeviceKind::Gamepad),
            InputBinding::Tap => (false, Some(input.gestures.counts().taps), InputDeviceKind::Touch),
            InputBinding::Swipe(d) => (false, Some(input.gestures.counts().swipes_toward(*d)), InputDeviceKind::Touch),
        }
    }

    fn read_pad_button(button: GamepadButton, input: &Input) -> (bool, Option<u64>, InputDeviceKind) {
        let pad_down = input.gamepads.any_down(button);
        let touch_down = input.virtual_controls.pad_buttons().contains(button);
        let count = input.gamepads.total_press_count(button) + input.virtual_controls.button_press_count(button);
        let device = if touch_down && !pad_down { InputDeviceKind::Touch } else { InputDeviceKind::Gamepad };
        (pad_down || touch_down, Some(count), device)
    }

    fn stick_level(&mut self, stick: GamepadStick, direction: StickDirection, was_on: bool) -> (bool, InputDeviceKind) {
        let i = Self::stick_index(stick);
        let device = if self.stick_from_touch[i] { InputDeviceKind::Touch } else { InputDeviceKind::Gamepad };
        let flags = direction.flags();
        let opposite = (direction.contains(StickDirection::UP) && direction.contains(StickDirection::DOWN))
            || (direction.contains(StickDirection::LEFT) && direction.contains(StickDirection::RIGHT));
        if flags.is_empty() || opposite {
            return (false, device);
        }
        if flags.len() == 1 {
            return (self.axis_level(stick, direction, was_on), device);
        }
        // A diagonal: on while both of its axes are; each axis keeps its own hysteresis (and an
        // axis that drops starts its settle time).
        let mut on = true;
        for flag in flags {
            on &= self.axis_level(stick, flag, was_on);
        }
        (on, device)
    }

    fn axis_level(&mut self, stick: GamepadStick, direction: StickDirection, was_on: bool) -> bool {
        let s = self.sticks[Self::stick_index(stick)];
        let (value, vertical) = match direction {
            StickDirection::UP => (s.y, true),
            StickDirection::DOWN => (-s.y, true),
            StickDirection::LEFT => (-s.x, false),
            StickDirection::RIGHT => (s.x, false),
            _ => return false,
        };
        if was_on {
            if value < self.stick_release_threshold {
                self.settle_until.insert((stick, vertical), self.time + self.stick_settle_seconds.max(0.0));
                false
            } else {
                true
            }
        } else {
            let settled = self.settle_until.get(&(stick, vertical)).map(|t| self.time >= *t).unwrap_or(true);
            settled && value > self.stick_press_threshold
        }
    }

    /// Reads the devices for one step of `step_seconds` (FIRST in each fixed step).
    pub fn update(&mut self, input: &mut Input, step_seconds: f64) {
        if step_seconds.is_finite() && step_seconds > 0.0 {
            self.time += step_seconds;
        }
        self.sync_claims(input);
        self.read_sticks(input);
        self.pressed_bindings.clear();
        let suppress = std::mem::take(&mut self.suppress_pending);
        let clear = std::mem::take(&mut self.clear_pending);
        let simulated = std::mem::take(&mut self.simulated);
        for a in 0..self.profile.actions.len() {
            let mut level = false;
            let mut edge = false;
            let mut repress = false;
            for b in 0..self.profile.actions[a].1.len() {
                let binding = self.profile.actions[a].1[b].clone();
                let existing = self.binding_states[a][b];
                let was_on = existing.map(|s| s.stick_on).unwrap_or(false);
                let (level_now, count_now, device) = match &binding {
                    InputBinding::StickPush { stick, direction } => {
                        let (on, device) = self.stick_level(*stick, *direction, was_on);
                        (on, None, device)
                    }
                    other => Self::read_binding(other, input),
                };
                let mut state = match existing {
                    Some(s) => s,
                    None => BindingState {
                        last_presses: count_now.unwrap_or(0),
                        last_level: level_now,
                        blocked: level_now,
                        stick_on: false,
                    },
                };
                state.stick_on = matches!(binding, InputBinding::StickPush { .. }) && level_now;
                if existing.is_none() || suppress {
                    state.blocked = state.blocked || level_now;
                    state.last_presses = count_now.unwrap_or(0);
                    state.last_level = level_now;
                    self.binding_states[a][b] = Some(state);
                    continue;
                }
                let counted = count_now.map(|c| c > state.last_presses).unwrap_or(false);
                let newly = !clear && (counted || (level_now && !state.last_level));
                // Down at the previous update AND pressed again since: it was released and
                // pressed between two updates (a quick double tap).
                let pressed_again = !clear && !state.blocked && state.last_level && counted;
                state.last_presses = count_now.unwrap_or(0);
                state.last_level = level_now;
                if state.blocked {
                    if level_now && !counted {
                        self.binding_states[a][b] = Some(state);
                        continue;
                    }
                    state.blocked = false;
                }
                self.binding_states[a][b] = Some(state);
                if level_now {
                    level = true;
                }
                if newly {
                    edge = true;
                    self.pressed_bindings.push(binding.describe());
                    self.last_device = device;
                }
                if pressed_again {
                    repress = true;
                }
            }
            let action = &self.profile.actions[a].0;
            if simulated.iter().any(|s| s == action) {
                edge = true;
            }
            let repeat = self.repeats.get(action).copied();
            let state = &mut self.action_states[a];
            let prev_held = state.held;
            if suppress {
                *state = ActionState::default();
                continue;
            }
            // A binding released and pressed again between two updates while the action was held:
            // that update reports the release AND the new press (and the action is held for it).
            let again = repress && prev_held;
            let held = level || (edge && !prev_held) || again;
            state.held = held;
            state.pressed = ((held && !prev_held) || again) && !clear;
            state.released = (prev_held && !held) || again;
            state.triggered = state.pressed;
            match (held, repeat) {
                (true, Some(r)) => {
                    if state.pressed {
                        state.next_repeat = Some(self.time + r.delay);
                    } else if let Some(due) = state.next_repeat {
                        if self.time + 1e-9 >= due {
                            state.triggered = true;
                            let mut next = due + r.interval;
                            if next <= self.time {
                                next = self.time + r.interval;
                            }
                            state.next_repeat = Some(next);
                        }
                    } else {
                        state.next_repeat = Some(self.time + r.delay);
                    }
                }
                _ => state.next_repeat = None,
            }
        }
    }

    fn action(&self, action: &str) -> Option<&ActionState> {
        self.index.get(action).map(|&i| &self.action_states[i])
    }

    /// Whether the action is held (in this step).
    pub fn is_held(&self, action: &str) -> bool {
        self.action(action).map(|s| s.held).unwrap_or(false)
    }

    /// Whether the action was pressed since the previous update.
    pub fn was_pressed(&self, action: &str) -> bool {
        self.action(action).map(|s| s.pressed).unwrap_or(false)
    }

    /// Whether the action was released since the previous update.
    pub fn was_released(&self, action: &str) -> bool {
        self.action(action).map(|s| s.released).unwrap_or(false)
    }

    /// Whether the action was pressed, or repeated while held (with repeat timing set; without
    /// it, the same as `was_pressed`).
    pub fn is_triggered(&self, action: &str) -> bool {
        self.action(action).map(|s| s.triggered).unwrap_or(false)
    }

    /// Whether any action was pressed in this step.
    pub fn any_pressed(&self) -> bool {
        self.action_states.iter().any(|s| s.pressed)
    }

    /// The bindings freshly pressed in this step, in words ("key Enter", "button A").
    pub fn pressed_bindings(&self) -> &[String] {
        &self.pressed_bindings
    }

    /// An axis from two actions and, optionally, a stick: the digital part (+1 while `positive`
    /// is held, -1 while `negative` is) plus the stick's axis with the dead zone applied per axis,
    /// clamped to -1..1. `vertical` reads the stick's y with DOWN positive (screen direction), so
    /// `get_axis("Up", "Down", Some(Left), true)` is positive when the stick is pushed down.
    pub fn get_axis(&self, negative: &str, positive: &str, stick: Option<GamepadStick>, vertical: bool) -> f32 {
        let digital = (self.is_held(positive) as i32 - self.is_held(negative) as i32) as f32;
        let analog = match stick {
            Some(stick) => {
                let s = self.sticks[Self::stick_index(stick)];
                let v = if vertical { -s.y } else { s.x };
                if v.abs() < self.stick_dead_zone {
                    0.0
                } else {
                    v
                }
            }
            None => 0.0,
        };
        (digital + analog).clamp(-1.0, 1.0)
    }

    /// A stick as read at the last update (the furthest-pushed pad's, or the on-screen stick's),
    /// with the dead zone applied.
    pub fn get_stick(&self, stick: GamepadStick) -> GamepadStickState {
        self.sticks[Self::stick_index(stick)].with_deadzone(self.stick_dead_zone)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::gamepad::SimulatedGamepadSource;
    use crate::input::gamepad_mapping::{RawButton, RawGamepadSnapshot};
    use crate::input::virtual_controls::{VirtualButton, VirtualOutput, VirtualStick};
    use crate::input::{InputEvent, PointerKind};
    use crate::math::Vector2;
    use crate::presentation::{Presentation, RenderResolution};

    const STEP: f64 = 1.0 / 60.0;

    struct Rig {
        input: Input,
        p: Presentation,
        pads: SimulatedGamepadSource,
        map: InputActionMap,
    }

    impl Rig {
        fn new(profile: InputBindingProfile) -> Rig {
            let mut p = Presentation::new(RenderResolution::Fixed { width: 640, height: 360 });
            p.update_canvas(640.0, 360.0, 1.0);
            let pads = SimulatedGamepadSource { pads: vec![RawGamepadSnapshot::standard(0, "pad")], rumble_supported: true, rumble_log: vec![] };
            let mut rig = Rig { input: Input::new(), p, pads, map: InputActionMap::new(profile) };
            rig.step();
            rig
        }
        fn key(&mut self, code: KeyCode, down: bool) {
            let e = if down { InputEvent::key_down(code) } else { InputEvent::key_up(code) };
            self.input.handle_event(&e, &self.p);
        }
        fn button(&mut self, index: usize, down: bool) {
            self.pads.pads[0].buttons[index] = RawButton::digital(down);
        }
        fn stick(&mut self, x: f64, y_down: f64) {
            self.pads.pads[0].axes[0] = x;
            self.pads.pads[0].axes[1] = y_down;
        }
        fn step(&mut self) {
            self.input.poll_gamepads(&mut self.pads);
            self.map.update(&mut self.input, STEP);
        }
    }

    fn profile() -> InputBindingProfile {
        InputBindingProfile::new("Classic")
            .bind("Left", [InputBinding::key(KeyCode::ArrowLeft), InputBinding::key(KeyCode::KeyA), InputBinding::dpad(StickDirection::LEFT)])
            .bind("Right", [InputBinding::key(KeyCode::ArrowRight), InputBinding::dpad(StickDirection::RIGHT)])
            .bind("Fire", [InputBinding::key_named(KeyCode::Space, "Space"), InputBinding::gamepad_button(GamepadButton::A)])
            .bind("MenuUp", [InputBinding::key(KeyCode::ArrowUp), InputBinding::stick_push(GamepadStick::Left, StickDirection::UP)])
            .bind("MenuDown", [InputBinding::key(KeyCode::ArrowDown), InputBinding::stick_push(GamepadStick::Left, StickDirection::DOWN)])
            .bind("Click", [InputBinding::mouse_button(MouseButton::Left)])
            .bind("Bomb", [InputBinding::virtual_button("bomb")])
    }

    #[test]
    fn press_hold_release() {
        let mut r = Rig::new(profile());
        r.key(KeyCode::Space, true);
        r.step();
        assert!(r.map.was_pressed("Fire") && r.map.is_held("Fire") && r.map.is_triggered("Fire"));
        assert!(r.map.any_pressed());
        assert_eq!(r.map.pressed_bindings(), ["key Space"]);
        r.step();
        assert!(!r.map.was_pressed("Fire") && r.map.is_held("Fire"));
        r.key(KeyCode::Space, false);
        r.step();
        assert!(r.map.was_released("Fire") && !r.map.is_held("Fire"));
        assert!(!r.map.is_held("Nope") && !r.map.was_pressed("Nope"));
    }

    #[test]
    fn a_tap_between_steps_is_latched() {
        let mut r = Rig::new(profile());
        r.key(KeyCode::Space, true);
        r.key(KeyCode::Space, false);
        r.step();
        assert!(r.map.was_pressed("Fire") && r.map.is_held("Fire"));
        r.step();
        assert!(r.map.was_released("Fire"));
    }

    #[test]
    fn one_press_per_action_and_last_device_follows() {
        let mut r = Rig::new(profile());
        r.key(KeyCode::ArrowLeft, true);
        r.step();
        assert!(r.map.was_pressed("Left"));
        assert_eq!(r.map.last_device(), InputDeviceKind::KeyboardMouse);
        r.button(14, true);
        r.step();
        assert!(!r.map.was_pressed("Left"), "the second binding is no second press");
        assert_eq!(r.map.last_device(), InputDeviceKind::Gamepad);
        r.key(KeyCode::ArrowLeft, false);
        r.step();
        assert!(r.map.is_held("Left"));
        r.button(14, false);
        r.step();
        assert!(r.map.was_released("Left"));
        r.map.set_last_device(InputDeviceKind::Touch);
        assert_eq!(r.map.last_device(), InputDeviceKind::Touch);
        r.map.note_device_used(InputDeviceKind::KeyboardMouse);
        assert_eq!(r.map.last_device(), InputDeviceKind::KeyboardMouse);
    }

    #[test]
    fn held_at_start_does_not_count_until_released() {
        let mut input = Input::new();
        let mut p = Presentation::new(RenderResolution::Fixed { width: 10, height: 10 });
        p.update_canvas(10.0, 10.0, 1.0);
        input.handle_event(&InputEvent::key_down(KeyCode::Space), &p);
        let mut map = InputActionMap::new(profile());
        map.update(&mut input, STEP);
        map.update(&mut input, STEP);
        assert!(!map.is_held("Fire") && !map.was_pressed("Fire"));
        input.handle_event(&InputEvent::key_up(KeyCode::Space), &p);
        map.update(&mut input, STEP);
        assert!(!map.was_released("Fire"));
        input.handle_event(&InputEvent::key_down(KeyCode::Space), &p);
        map.update(&mut input, STEP);
        assert!(map.was_pressed("Fire"));
    }

    #[test]
    fn suppress_held_and_clear_latched() {
        let mut r = Rig::new(profile());
        r.key(KeyCode::Space, true);
        r.step();
        assert!(r.map.is_held("Fire"));
        r.map.suppress_held();
        r.step();
        assert!(!r.map.is_held("Fire") && !r.map.was_released("Fire"));
        r.step();
        assert!(!r.map.is_held("Fire"));
        r.key(KeyCode::Space, false);
        r.key(KeyCode::Space, true);
        r.step();
        assert!(r.map.was_pressed("Fire"), "a fresh press after the suppress counts");
        r.key(KeyCode::Space, false);
        r.step();
        r.key(KeyCode::ArrowRight, true);
        r.key(KeyCode::ArrowRight, false);
        r.map.clear_latched();
        r.step();
        assert!(!r.map.was_pressed("Right") && !r.map.is_held("Right"));
    }

    #[test]
    fn repeat_is_steady_and_a_stall_gives_one_repeat() {
        let mut r = Rig::new(profile());
        r.map.set_repeat("MenuUp", InputRepeat::new(0.35, 0.1));
        r.key(KeyCode::ArrowUp, true);
        let mut triggered_at = Vec::new();
        for i in 0..60 {
            r.step();
            if r.map.is_triggered("MenuUp") {
                triggered_at.push(i);
            }
        }
        assert_eq!(triggered_at[0], 0);
        assert_eq!(triggered_at[1], 21, "{triggered_at:?}");
        assert_eq!(triggered_at[2] - triggered_at[1], 6);
        assert_eq!(triggered_at.len(), 1 + 1 + (59 - 21) / 6);
        r.map.update(&mut r.input, 5.0);
        assert!(r.map.is_triggered("MenuUp"));
        r.step();
        assert!(!r.map.is_triggered("MenuUp"), "one repeat after a stall, never a burst");
        assert_eq!(r.map.repeat("MenuUp"), Some(InputRepeat::new(0.35, 0.1)));
        r.map.clear_repeat("MenuUp");
        r.step();
        assert!(r.map.repeat("MenuUp").is_none());
        assert!(r.map.time() > 5.0);
        assert_eq!(InputRepeat::new(f64::NAN, 0.0), InputRepeat { delay: 0.0, interval: InputRepeat::MIN_INTERVAL });
    }

    #[test]
    fn the_stick_reads_as_a_direction_with_hysteresis_and_settle() {
        let mut r = Rig::new(profile());
        r.stick(0.0, -0.6);
        r.step();
        assert!(r.map.was_pressed("MenuUp"), "pushed up past 0.5");
        assert_eq!(r.map.pressed_bindings(), ["stick Left Up"]);
        r.stick(0.0, -0.4);
        r.step();
        assert!(r.map.is_held("MenuUp"), "held until inside 0.3");
        r.stick(0.0, -0.2);
        r.step();
        assert!(r.map.was_released("MenuUp"));
        r.stick(0.0, 0.6);
        r.step();
        assert!(!r.map.is_held("MenuDown"), "the overshoot the other way is ignored while settling");
        for _ in 0..5 {
            r.step();
        }
        assert!(r.map.is_held("MenuDown"), "after the settle time a push counts again");
    }

    #[test]
    fn get_axis_and_get_stick() {
        let mut r = Rig::new(profile());
        r.stick(0.1, 0.0);
        r.step();
        assert_eq!(r.map.get_axis("Left", "Right", Some(GamepadStick::Left), false), 0.0, "inside the dead zone");
        r.stick(-0.6, 0.5);
        r.step();
        assert!((r.map.get_axis("Left", "Right", Some(GamepadStick::Left), false) + 0.6).abs() < 1e-6);
        assert!((r.map.get_axis("Up", "Down", Some(GamepadStick::Left), true) - 0.5).abs() < 1e-6, "down is positive");
        r.key(KeyCode::ArrowRight, true);
        r.stick(0.0, 0.0);
        r.step();
        assert_eq!(r.map.get_axis("Left", "Right", Some(GamepadStick::Left), false), 1.0);
        assert_eq!(r.map.get_axis("Left", "Right", None, false), 1.0);
        r.stick(0.9, 0.0);
        r.step();
        assert_eq!(r.map.get_axis("Left", "Right", Some(GamepadStick::Left), false), 1.0, "clamped");
        assert!((r.map.get_stick(GamepadStick::Left).x - 0.9).abs() < 1e-6);
        assert_eq!(r.map.get_stick(GamepadStick::Right), GamepadStickState::CENTERED);
    }

    #[test]
    fn mouse_buttons_virtual_buttons_and_virtual_sticks() {
        let mut r = Rig::new(profile());
        r.input.handle_event(&InputEvent::pointer_down(1, PointerKind::Mouse, 10.0, 10.0), &r.p);
        r.step();
        assert!(r.map.was_pressed("Click"));
        r.input.virtual_controls.add_button(VirtualButton::new("bomb", Vector2::new(100.0, 100.0), 20.0, VirtualOutput::Action));
        r.input.virtual_controls.add_button(VirtualButton::new("fire", Vector2::new(200.0, 100.0), 20.0, VirtualOutput::Button(GamepadButton::A)));
        r.input.virtual_controls.add_stick(VirtualStick::new(GamepadStick::Left, Vector2::new(50.0, 300.0), 40.0));
        r.input.handle_event(&InputEvent::pointer_down(5, PointerKind::Touch, 100.0, 100.0), &r.p);
        r.step();
        assert!(r.map.was_pressed("Bomb"));
        assert_eq!(r.map.last_device(), InputDeviceKind::Touch);
        r.input.handle_event(&InputEvent::pointer_down(6, PointerKind::Touch, 200.0, 100.0), &r.p);
        r.step();
        assert!(r.map.was_pressed("Fire"));
        assert_eq!(r.map.last_device(), InputDeviceKind::Touch, "an on-screen button acting as A is touch");
        r.input.handle_event(&InputEvent::pointer_down(7, PointerKind::Touch, 50.0, 300.0), &r.p);
        r.input.handle_event(&InputEvent::pointer_move(7, PointerKind::Touch, 50.0, 260.0, true), &r.p);
        r.step();
        assert!(r.map.was_pressed("MenuUp"));
        assert_eq!(r.map.last_device(), InputDeviceKind::Touch);
    }

    #[test]
    fn simulate_press() {
        let mut r = Rig::new(profile());
        r.map.simulate_press("Fire");
        r.step();
        assert!(r.map.was_pressed("Fire") && r.map.is_triggered("Fire"));
        r.step();
        assert!(r.map.was_released("Fire"));
    }

    #[test]
    fn a_profile_swap_keeps_shared_bindings_and_waits_for_new_held_ones() {
        let mut r = Rig::new(profile());
        r.key(KeyCode::Space, true);
        r.button(5, true);
        r.step();
        assert!(r.map.is_held("Fire"));
        let shoulder = r.map.profile().copy("Shoulder").rebind("Fire", [InputBinding::key_named(KeyCode::Space, "Space"), InputBinding::gamepad_button(GamepadButton::RightShoulder)]);
        r.map.set_profile(shoulder);
        r.key(KeyCode::Space, false);
        r.step();
        assert!(!r.map.is_held("Fire"), "the held shoulder button waits for its release");
        assert!(r.map.was_released("Fire"));
        r.button(5, false);
        r.step();
        r.button(5, true);
        r.step();
        assert!(r.map.was_pressed("Fire"));
        r.map.set_profile(InputBindingProfile::new("Empty"));
        r.step();
        assert!(!r.map.is_held("Fire"));
    }

    #[test]
    fn keys_are_claimed_and_only_own_claims_withdrawn() {
        let mut r = Rig::new(profile());
        assert!(r.input.keyboard.is_key_claimed(KeyCode::Space));
        r.input.keyboard.claim_key(KeyCode::Space);
        r.map.set_profile(InputBindingProfile::new("x").bind("Go", [InputBinding::key(KeyCode::Enter)]));
        r.step();
        assert!(r.input.keyboard.is_key_claimed(KeyCode::Space), "the game's own claim stays");
        assert!(!r.input.keyboard.is_key_claimed(KeyCode::ArrowUp));
        assert!(r.input.keyboard.is_key_claimed(KeyCode::Enter));
        r.map.claim_keys = false;
        r.step();
        assert!(!r.input.keyboard.is_key_claimed(KeyCode::Enter));
        r.map.claim_keys = true;
        r.step();
        r.map.release_key_claims(&mut r.input);
        assert!(!r.input.keyboard.is_key_claimed(KeyCode::Enter));
    }

    #[test]
    fn dpad_diagonals_and_an_unplugged_pad() {
        let p = InputBindingProfile::new("d").bind("UpLeft", [InputBinding::dpad(StickDirection::UP | StickDirection::LEFT)]).bind("Fire", [InputBinding::gamepad_button(GamepadButton::A)]);
        let mut r = Rig::new(p);
        r.button(12, true);
        r.button(14, true);
        r.button(0, true);
        r.step();
        assert!(r.map.was_pressed("UpLeft"));
        assert!(r.map.is_held("Fire"));
        r.pads.pads[0].connected = false;
        r.step();
        assert!(r.map.was_released("Fire"), "unplugging releases");
    }

    #[test]
    fn profiles_build_and_describe() {
        let p = profile();
        assert_eq!(p.name(), "Classic");
        assert_eq!(p.actions()[0], "Left");
        assert_eq!(p.get_bindings("Left").len(), 3);
        assert!(p.get_bindings("None").is_empty());
        assert_eq!(p.key_codes()[..3], [KeyCode::ArrowLeft, KeyCode::KeyA, KeyCode::ArrowRight]);
        let mut q = p.copy("Other").unbind("Left").bind("Fire", [InputBinding::gamepad_button(GamepadButton::A)]);
        assert!(!q.contains_action("Left"));
        assert_eq!(q.get_bindings("Fire").len(), 2, "no duplicate binding");
        assert!(q.remove_action("Fire"));
        assert!(!q.remove_action("Fire"));
        q.set_name("Renamed");
        assert_eq!(q.name(), "Renamed");
        assert_eq!(q.entries().len(), p.entries().len() - 2);
        assert_eq!(InputBinding::stick_push(GamepadStick::Left, StickDirection::UP).describe(), "stick Left Up");
        assert_eq!(InputBinding::key(KeyCode::Enter).describe(), "key Enter");
        assert_eq!(InputBinding::gamepad_button(GamepadButton::A).describe(), "button A");
        assert_eq!(InputBinding::dpad(StickDirection::LEFT).describe(), "dpad Left");
        assert_eq!(InputBinding::mouse_button(MouseButton::Right).describe(), "mouse Right");
        assert_eq!(InputBinding::virtual_button("fire").describe(), "touch fire");
        assert_eq!(InputBinding::virtual_button("fire").device(), InputDeviceKind::Touch);
        assert_eq!(InputBinding::dpad(StickDirection::UP).kind(), InputBindingKind::DPad);
        for b in [InputBinding::key(KeyCode::KeyA), InputBinding::mouse_button(MouseButton::Left), InputBinding::gamepad_button(GamepadButton::B), InputBinding::stick_push(GamepadStick::Right, StickDirection::DOWN), InputBinding::virtual_button("x")] {
            let _ = b.kind();
        }
    }

    #[test]
    fn a_diagonal_stick_push_turns_on_when_both_axes_are_pushed() {
        let up_left = StickDirection::UP | StickDirection::LEFT;
        let mut r = Rig::new(InputBindingProfile::new("D").bind("UpLeft", [InputBinding::stick_push(GamepadStick::Left, up_left)]).bind("Never", [InputBinding::stick_push(GamepadStick::Left, StickDirection::UP | StickDirection::DOWN)]));
        r.stick(-0.7, -0.2);
        r.step();
        assert!(!r.map.is_held("UpLeft"), "only left is pushed");
        r.stick(-0.7, -0.7);
        r.step();
        assert!(r.map.was_pressed("UpLeft"), "both past 0.5");
        assert_eq!(r.map.pressed_bindings(), ["stick Left Up|Left"]);
        r.stick(-0.4, -0.4);
        r.step();
        assert!(r.map.is_held("UpLeft"), "held until an axis is inside 0.3");
        r.stick(-0.4, -0.1);
        r.step();
        assert!(r.map.was_released("UpLeft"));
        r.stick(-0.7, -0.7);
        r.step();
        assert!(!r.map.is_held("UpLeft"), "the dropped axis settles first");
        for _ in 0..6 {
            r.step();
        }
        assert!(r.map.is_held("UpLeft"));
        assert!(!r.map.is_held("Never"), "opposite sides never turn on");
    }

    #[test]
    fn taps_and_swipes_can_be_bound_and_are_counted_once() {
        let mut r = Rig::new(InputBindingProfile::new("G").bind("Jump", [InputBinding::tap()]).bind("Dash", [InputBinding::swipe(SwipeDirection::Right)]));
        r.input.begin_frame(1.0);
        r.input.handle_event(&InputEvent::pointer_down(1, PointerKind::Touch, 100.0, 100.0), &r.p);
        r.input.handle_event(&InputEvent::pointer_up(1, PointerKind::Touch, 101.0, 100.0), &r.p);
        r.input.handle_event(&InputEvent::pointer_down(2, PointerKind::Touch, 100.0, 100.0), &r.p);
        r.input.handle_event(&InputEvent::pointer_up(2, PointerKind::Touch, 101.0, 100.0), &r.p);
        r.step();
        assert!(r.map.was_pressed("Jump") && r.map.is_held("Jump"));
        assert_eq!(r.map.last_device(), InputDeviceKind::Touch);
        r.step();
        assert!(r.map.was_released("Jump"), "a tap is a press released at the next update");
        r.step();
        assert!(!r.map.was_pressed("Jump"), "two taps between updates are one press (one press per action)");
        r.input.begin_frame(2.0);
        r.input.handle_event(&InputEvent::pointer_down(3, PointerKind::Touch, 10.0, 100.0), &r.p);
        r.input.begin_frame(2.05);
        r.input.handle_event(&InputEvent::pointer_up(3, PointerKind::Touch, 200.0, 100.0), &r.p);
        r.step();
        assert!(r.map.was_pressed("Dash") && !r.map.was_pressed("Jump"));
        assert_eq!(r.input.gestures.counts().swipes_toward(SwipeDirection::Right), 1);
        assert_eq!(InputBinding::swipe(SwipeDirection::Left).describe(), "gesture Swipe Left");
        assert_eq!(InputBinding::tap().kind(), InputBindingKind::Gesture);
    }

    #[test]
    fn a_release_and_press_between_two_updates_while_held_is_a_new_press() {
        let mut r = Rig::new(profile());
        r.key(KeyCode::Space, true);
        r.step();
        assert!(r.map.was_pressed("Fire"));
        r.step();
        assert!(r.map.is_held("Fire") && !r.map.was_pressed("Fire"));
        // Released and pressed again before the next update.
        r.key(KeyCode::Space, false);
        r.key(KeyCode::Space, true);
        r.step();
        assert!(r.map.was_pressed("Fire"), "the second press of a double tap is not lost");
        assert!(r.map.was_released("Fire") && r.map.is_held("Fire") && r.map.is_triggered("Fire"));
        r.step();
        assert!(!r.map.was_pressed("Fire") && !r.map.was_released("Fire") && r.map.is_held("Fire"));
        // Released, pressed and released again: the press is reported, then the release.
        r.key(KeyCode::Space, false);
        r.key(KeyCode::Space, true);
        r.key(KeyCode::Space, false);
        r.step();
        assert!(r.map.was_pressed("Fire") && r.map.was_released("Fire") && r.map.is_held("Fire"));
        r.step();
        assert!(r.map.was_released("Fire") && !r.map.is_held("Fire"));
        // A second binding pressed while the action is held is still not a new press.
        r.key(KeyCode::Space, true);
        r.step();
        r.button(0, true);
        r.step();
        assert!(!r.map.was_pressed("Fire"), "one press per action, whatever the bindings");
    }
}
