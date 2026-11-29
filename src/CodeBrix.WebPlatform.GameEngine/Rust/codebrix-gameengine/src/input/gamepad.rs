//! Gamepads, built into the engine: [`GamepadButton`] (the .NET Sdl2 names),
//! [`StickDirection`], [`GamepadStick`], [`GamepadStickState`], [`GamepadState`], [`Gamepads`]
//! (up to four pads), the [`GamepadSource`] seam the browser module implements, and the rumble
//! model ([`RumbleEffect`], [`RumbleOutcome`]).
//!
//! STATE IS READ AT FRAME RATE: the browser module polls `navigator.getGamepads()` once per
//! animation frame, so a press shorter than one frame can be missed. Browsers expose pads only in
//! a secure context and only after a button is pressed on the pad. The engine reads pads only
//! after the start action (see [`crate::engine`]).

use std::collections::HashMap;

use super::latch::Latched;
use super::gamepad_mapping::{GamepadLayout, RawGamepadInfo, RawGamepadSnapshot, RawMapping};

/// The most pads the engine tracks at once.
pub const MAX_GAMEPADS: usize = 4;

/// The .NET engine's default stick dead zone / engagement threshold.
pub const DEFAULT_DEAD_ZONE: f32 = 0.15;

/// The longest rumble the engine asks for, in seconds.
pub const MAX_RUMBLE_SECONDS: f64 = 5.0;

/// A named gamepad button: the .NET Sdl2 add-on's names, in its order. A is the BOTTOM face
/// button, B the right, X the left, Y the top, whatever is printed on them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum GamepadButton {
    /// The bottom face button.
    A,
    /// The right face button.
    B,
    /// The left face button.
    X,
    /// The top face button.
    Y,
    /// Back / View / Select.
    Back,
    /// The logo button.
    Guide,
    /// Start / Menu.
    Start,
    /// The left stick pressed in.
    LeftStick,
    /// The right stick pressed in.
    RightStick,
    /// The left shoulder (bumper).
    LeftShoulder,
    /// The right shoulder (bumper).
    RightShoulder,
    /// D-pad up.
    DPadUp,
    /// D-pad down.
    DPadDown,
    /// D-pad left.
    DPadLeft,
    /// D-pad right.
    DPadRight,
}

impl GamepadButton {
    /// Every button, in the .NET (SDL) order.
    pub const ALL: [GamepadButton; 15] = [
        GamepadButton::A,
        GamepadButton::B,
        GamepadButton::X,
        GamepadButton::Y,
        GamepadButton::Back,
        GamepadButton::Guide,
        GamepadButton::Start,
        GamepadButton::LeftStick,
        GamepadButton::RightStick,
        GamepadButton::LeftShoulder,
        GamepadButton::RightShoulder,
        GamepadButton::DPadUp,
        GamepadButton::DPadDown,
        GamepadButton::DPadLeft,
        GamepadButton::DPadRight,
    ];

    /// The .NET name ("A", "LeftShoulder", "DPadUp").
    pub fn name(self) -> &'static str {
        match self {
            GamepadButton::A => "A",
            GamepadButton::B => "B",
            GamepadButton::X => "X",
            GamepadButton::Y => "Y",
            GamepadButton::Back => "Back",
            GamepadButton::Guide => "Guide",
            GamepadButton::Start => "Start",
            GamepadButton::LeftStick => "LeftStick",
            GamepadButton::RightStick => "RightStick",
            GamepadButton::LeftShoulder => "LeftShoulder",
            GamepadButton::RightShoulder => "RightShoulder",
            GamepadButton::DPadUp => "DPadUp",
            GamepadButton::DPadDown => "DPadDown",
            GamepadButton::DPadLeft => "DPadLeft",
            GamepadButton::DPadRight => "DPadRight",
        }
    }

    /// The button of a .NET name (exact spelling).
    pub fn from_name(name: &str) -> Option<GamepadButton> {
        GamepadButton::ALL.iter().copied().find(|b| b.name() == name)
    }

    /// The D-pad button of one direction.
    pub fn dpad(direction: StickDirection) -> Option<GamepadButton> {
        match direction {
            StickDirection::UP => Some(GamepadButton::DPadUp),
            StickDirection::DOWN => Some(GamepadButton::DPadDown),
            StickDirection::LEFT => Some(GamepadButton::DPadLeft),
            StickDirection::RIGHT => Some(GamepadButton::DPadRight),
            _ => None,
        }
    }

    fn bit(self) -> u16 {
        1 << (self as u16)
    }

    fn index(self) -> usize {
        self as usize
    }
}

/// A set of [`GamepadButton`]s.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct GamepadButtons(u16);

impl GamepadButtons {
    /// No buttons.
    pub const NONE: GamepadButtons = GamepadButtons(0);

    /// Whether the set holds a button.
    pub fn contains(self, button: GamepadButton) -> bool {
        self.0 & button.bit() != 0
    }

    /// Adds a button.
    pub fn insert(&mut self, button: GamepadButton) {
        self.0 |= button.bit();
    }

    /// Removes a button.
    pub fn remove(&mut self, button: GamepadButton) {
        self.0 &= !button.bit();
    }

    /// Both sets together.
    pub fn union(self, other: GamepadButtons) -> GamepadButtons {
        GamepadButtons(self.0 | other.0)
    }

    /// Whether the set is empty.
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// The buttons in the set, in the .NET order.
    pub fn iter(self) -> impl Iterator<Item = GamepadButton> {
        GamepadButton::ALL.into_iter().filter(move |b| self.contains(*b))
    }

    /// The raw bits (bit n = the n-th button of [`GamepadButton::ALL`]).
    pub fn bits(self) -> u16 {
        self.0
    }

    /// A set from raw bits.
    pub fn from_bits(bits: u16) -> GamepadButtons {
        GamepadButtons(bits & 0x7FFF)
    }
}

/// A stick or D-pad direction as bit flags (the .NET `[Flags] StickDirection`): a diagonal is two
/// flags together.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct StickDirection(u8);

impl StickDirection {
    /// No direction.
    pub const NONE: StickDirection = StickDirection(0);
    /// Up.
    pub const UP: StickDirection = StickDirection(1);
    /// Down.
    pub const DOWN: StickDirection = StickDirection(2);
    /// Left.
    pub const LEFT: StickDirection = StickDirection(4);
    /// Right.
    pub const RIGHT: StickDirection = StickDirection(8);

    /// Whether every flag of `other` is set here.
    pub fn contains(self, other: StickDirection) -> bool {
        self.0 & other.0 == other.0
    }

    /// Whether no flag is set.
    pub fn is_none(self) -> bool {
        self.0 == 0
    }

    /// The raw bits (the .NET values: Up 1, Down 2, Left 4, Right 8).
    pub fn bits(self) -> u8 {
        self.0
    }

    /// The single flags set, in the order Up, Down, Left, Right.
    pub fn flags(self) -> Vec<StickDirection> {
        [StickDirection::UP, StickDirection::DOWN, StickDirection::LEFT, StickDirection::RIGHT]
            .into_iter()
            .filter(|d| self.contains(*d))
            .collect()
    }

    /// The name ("Up", "Down", "Left", "Right", "None", or flags joined with '|').
    pub fn name(self) -> String {
        if self.is_none() {
            return "None".to_string();
        }
        self.flags()
            .into_iter()
            .map(|d| match d {
                StickDirection::UP => "Up",
                StickDirection::DOWN => "Down",
                StickDirection::LEFT => "Left",
                _ => "Right",
            })
            .collect::<Vec<_>>()
            .join("|")
    }

    /// The direction of a name ("Up", "Left|Up", "None").
    pub fn from_name(name: &str) -> Option<StickDirection> {
        let mut direction = StickDirection::NONE;
        for part in name.split('|') {
            direction = direction
                | match part.trim() {
                    "Up" => StickDirection::UP,
                    "Down" => StickDirection::DOWN,
                    "Left" => StickDirection::LEFT,
                    "Right" => StickDirection::RIGHT,
                    "None" => StickDirection::NONE,
                    _ => return None,
                };
        }
        Some(direction)
    }
}

impl std::ops::BitOr for StickDirection {
    type Output = StickDirection;
    fn bitor(self, other: StickDirection) -> StickDirection {
        StickDirection(self.0 | other.0)
    }
}

/// One of the two sticks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GamepadStick {
    /// The left stick.
    Left,
    /// The right stick.
    Right,
}

impl GamepadStick {
    /// The name ("Left" / "Right").
    pub fn name(self) -> &'static str {
        match self {
            GamepadStick::Left => "Left",
            GamepadStick::Right => "Right",
        }
    }

    /// The stick of a name.
    pub fn from_name(name: &str) -> Option<GamepadStick> {
        match name {
            "Left" => Some(GamepadStick::Left),
            "Right" => Some(GamepadStick::Right),
            _ => None,
        }
    }
}

/// A stick's position (the .NET `GamepadStickState`): x -1 full left .. +1 full right, y -1 full
/// DOWN .. +1 full UP.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GamepadStickState {
    /// -1 left .. +1 right.
    pub x: f32,
    /// -1 down .. +1 up.
    pub y: f32,
    /// The raw x value the backend read (0 when it gave none).
    pub raw_x: i32,
    /// The raw y value the backend read.
    pub raw_y: i32,
}

impl GamepadStickState {
    /// A centred stick.
    pub const CENTERED: GamepadStickState = GamepadStickState { x: 0.0, y: 0.0, raw_x: 0, raw_y: 0 };

    /// A stick position (each value clamped to -1..1; NaN as 0).
    pub fn new(x: f32, y: f32) -> GamepadStickState {
        GamepadStickState { x: clamp_axis(x), y: clamp_axis(y), raw_x: 0, raw_y: 0 }
    }

    /// A stick position from signed 16-bit raw values (-32768 .. 32767), y already +UP.
    pub fn from_raw16(raw_x: i32, raw_y: i32) -> GamepadStickState {
        GamepadStickState {
            x: clamp_axis(raw_x as f32 / 32767.0),
            y: clamp_axis(raw_y as f32 / 32767.0),
            raw_x,
            raw_y,
        }
    }

    /// The distance from the centre.
    pub fn magnitude(&self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    /// The angle in radians from (1, 0), counter-clockwise (y is up).
    pub fn angle(&self) -> f32 {
        self.y.atan2(self.x)
    }

    /// Whether the stick is pushed further than `threshold` from the centre.
    pub fn is_engaged(&self, threshold: f32) -> bool {
        self.magnitude() > threshold
    }

    /// The directions pushed: NONE when not engaged, otherwise every axis past the threshold
    /// (a diagonal is two flags).
    pub fn direction(&self, threshold: f32) -> StickDirection {
        if !self.is_engaged(threshold) {
            return StickDirection::NONE;
        }
        let mut d = StickDirection::NONE;
        if self.y > threshold {
            d = d | StickDirection::UP;
        }
        if self.y < -threshold {
            d = d | StickDirection::DOWN;
        }
        if self.x < -threshold {
            d = d | StickDirection::LEFT;
        }
        if self.x > threshold {
            d = d | StickDirection::RIGHT;
        }
        d
    }

    /// The same state when engaged; a zeroed position (raw values kept) otherwise.
    pub fn with_deadzone(&self, threshold: f32) -> GamepadStickState {
        if self.is_engaged(threshold) {
            *self
        } else {
            GamepadStickState { x: 0.0, y: 0.0, ..*self }
        }
    }
}

impl std::fmt::Display for GamepadStickState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({:.2}, {:.2})", self.x, self.y)
    }
}

fn clamp_axis(v: f32) -> f32 {
    if v.is_nan() {
        0.0
    } else {
        v.clamp(-1.0, 1.0)
    }
}

/// A rumble request: the two motors of the "dual-rumble" effect.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RumbleEffect {
    /// The strong, low-frequency motor, 0..1.
    pub low_frequency: f32,
    /// The weak, high-frequency motor, 0..1.
    pub high_frequency: f32,
    /// How long, in seconds (at most [`MAX_RUMBLE_SECONDS`]).
    pub duration_seconds: f64,
}

impl RumbleEffect {
    /// A request with every value brought into range (NaN as 0).
    pub fn new(low_frequency: f32, high_frequency: f32, duration_seconds: f64) -> RumbleEffect {
        let clamp = |v: f32| if v.is_nan() { 0.0 } else { v.clamp(0.0, 1.0) };
        let duration = if duration_seconds.is_finite() { duration_seconds.clamp(0.0, MAX_RUMBLE_SECONDS) } else { 0.0 };
        RumbleEffect { low_frequency: clamp(low_frequency), high_frequency: clamp(high_frequency), duration_seconds: duration }
    }
}

/// What became of a rumble request (simple, best effort).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RumbleOutcome {
    /// The browser took it.
    Accepted,
    /// The browser or the pad has no rumble for an ordinary user; nothing happened.
    NotSupported,
    /// No pad in that slot.
    NoSuchPad,
    /// The engine has not started reading pads yet (before the start action).
    NotStarted,
}

/// THE SEAM to the browser's pads (the browser module implements it over
/// `navigator.getGamepads()` and the pads' vibration actuators; tests use
/// [`SimulatedGamepadSource`]).
pub trait GamepadSource {
    /// Every pad slot the browser has, connected or not (called once per animation frame).
    fn poll(&mut self, out: &mut Vec<RawGamepadSnapshot>);

    /// Asks the pad at a browser index to rumble.
    fn rumble(&mut self, index: u32, effect: &RumbleEffect) -> RumbleOutcome {
        let _ = (index, effect);
        RumbleOutcome::NotSupported
    }
}

/// A gamepad source for tests and demos: the pads are plain data the test changes; rumble
/// requests are recorded.
#[derive(Clone, Debug, Default)]
pub struct SimulatedGamepadSource {
    /// The pads it reports.
    pub pads: Vec<RawGamepadSnapshot>,
    /// Whether rumble is accepted (for a pad that has it).
    pub rumble_supported: bool,
    /// Every rumble request it received: the browser index and the effect.
    pub rumble_log: Vec<(u32, RumbleEffect)>,
}

impl GamepadSource for SimulatedGamepadSource {
    fn poll(&mut self, out: &mut Vec<RawGamepadSnapshot>) {
        out.extend(self.pads.iter().cloned());
    }

    fn rumble(&mut self, index: u32, effect: &RumbleEffect) -> RumbleOutcome {
        self.rumble_log.push((index, *effect));
        let has = self.pads.iter().any(|p| p.index == index && p.has_rumble);
        if self.rumble_supported && has {
            RumbleOutcome::Accepted
        } else {
            RumbleOutcome::NotSupported
        }
    }
}

/// A SHARED simulated source: the engine owns the box, the test keeps the other handle and
/// changes the pads between frames (`pads.borrow_mut().pads[0].buttons[0].pressed = true`).
///
/// ```
/// use std::cell::RefCell;
/// use std::rc::Rc;
/// use codebrix_gameengine::input::gamepad::{GamepadSource, SimulatedGamepadSource};
///
/// let pads = Rc::new(RefCell::new(SimulatedGamepadSource::default()));
/// let for_the_engine: Box<dyn GamepadSource> = Box::new(pads.clone());
/// # let _ = for_the_engine;
/// ```
impl GamepadSource for std::rc::Rc<std::cell::RefCell<SimulatedGamepadSource>> {
    fn poll(&mut self, out: &mut Vec<RawGamepadSnapshot>) {
        self.borrow_mut().poll(out);
    }

    fn rumble(&mut self, index: u32, effect: &RumbleEffect) -> RumbleOutcome {
        self.borrow_mut().rumble(index, effect)
    }
}

/// One tracked pad.
#[derive(Clone, Debug, PartialEq)]
pub struct GamepadState {
    /// The engine's slot, 0..3 (player 1 is slot 0).
    pub slot: usize,
    /// The browser's index.
    pub index: u32,
    /// The engine's id for it (`"web:"` and the browser's index, as `"web:0"`).
    pub id: String,
    /// The browser's name for it (its id string).
    pub name: String,
    /// Whether it is connected.
    pub connected: bool,
    /// Whether its buttons and sticks are named (a standard mapping or a layout from the remap
    /// hook); false = only `raw` means anything.
    pub mapped: bool,
    /// The named buttons held.
    pub buttons: GamepadButtons,
    /// The left stick.
    pub left_stick: GamepadStickState,
    /// The right stick.
    pub right_stick: GamepadStickState,
    /// The left trigger, 0..1.
    pub left_trigger: f32,
    /// The right trigger, 0..1.
    pub right_trigger: f32,
    /// Whether the browser exposes rumble for it.
    pub has_rumble: bool,
    /// The last raw snapshot.
    pub raw: RawGamepadSnapshot,
    presses: [u64; 15],
    releases: [u64; 15],
}

impl GamepadState {
    /// Whether a named button is held.
    pub fn is_down(&self, button: GamepadButton) -> bool {
        self.buttons.contains(button)
    }

    /// The named buttons held, in the .NET order.
    pub fn pressed_buttons(&self) -> Vec<GamepadButton> {
        self.buttons.iter().collect()
    }

    /// How many times this pad's button has gone down since it connected.
    pub fn press_count(&self, button: GamepadButton) -> u64 {
        self.presses[button.index()]
    }

    /// How many times this pad's button has gone up since it connected.
    pub fn release_count(&self, button: GamepadButton) -> u64 {
        self.releases[button.index()]
    }

    /// A stick.
    pub fn stick(&self, stick: GamepadStick) -> GamepadStickState {
        match stick {
            GamepadStick::Left => self.left_stick,
            GamepadStick::Right => self.right_stick,
        }
    }
}

/// A pad came or went this frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GamepadEvent {
    /// A pad connected into a slot.
    Connected {
        /// The slot.
        slot: usize,
        /// The browser's name for it.
        name: String,
        /// Whether its buttons are named.
        mapped: bool,
    },
    /// The pad in a slot disconnected (its held buttons were released).
    Disconnected {
        /// The slot.
        slot: usize,
    },
}

/// A remap hook: given a newly connected pad, a layout for it, or `None` for the default (the
/// standard table for a standard-mapped pad; raw and flagged otherwise).
pub type RemapHook = Box<dyn FnMut(&RawGamepadInfo) -> Option<GamepadLayout>>;

/// The tracked pads (up to [`MAX_GAMEPADS`]), with button totals across every pad (for the action
/// map's edges) and this frame's connect / disconnect events.
#[derive(Default)]
pub struct Gamepads {
    slots: [Option<GamepadState>; MAX_GAMEPADS],
    layouts: HashMap<u32, Option<GamepadLayout>>,
    layouts_by_id: HashMap<String, GamepadLayout>,
    remap_hook: Option<RemapHook>,
    total_presses: [u64; 15],
    total_releases: [u64; 15],
    events: Latched<GamepadEvent>,
    scratch: Vec<RawGamepadSnapshot>,
    ignored: Vec<u32>,
}

impl std::fmt::Debug for Gamepads {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Gamepads").field("slots", &self.slots).field("events", &self.events).finish_non_exhaustive()
    }
}

impl Gamepads {
    /// No pads.
    pub fn new() -> Gamepads {
        Gamepads::default()
    }

    /// Sets the remap hook, asked about every pad that connects from now on (and about pads
    /// already connected, at the next update).
    pub fn set_remap_hook(&mut self, hook: RemapHook) {
        self.remap_hook = Some(hook);
        self.layouts.clear();
    }

    /// Removes the remap hook.
    pub fn clear_remap_hook(&mut self) {
        self.remap_hook = None;
        self.layouts.clear();
    }

    /// Gives every pad with this browser id string a layout (used before the hook).
    pub fn set_layout_for(&mut self, id: &str, layout: GamepadLayout) {
        self.layouts_by_id.insert(id.to_string(), layout);
        self.layouts.clear();
    }

    /// Polls a source and updates every pad (the engine calls this once per frame after the
    /// start action).
    pub fn update(&mut self, source: &mut dyn GamepadSource) {
        let mut snapshots = std::mem::take(&mut self.scratch);
        snapshots.clear();
        source.poll(&mut snapshots);
        self.update_from_snapshots(&snapshots);
        self.scratch = snapshots;
    }

    /// Updates every pad from snapshots (what [`update`](Self::update) does after polling).
    pub fn update_from_snapshots(&mut self, snapshots: &[RawGamepadSnapshot]) {
        // Disconnections first, so their slots are free for a pad connecting in the same frame.
        for slot in 0..MAX_GAMEPADS {
            let gone = match &self.slots[slot] {
                Some(pad) => !snapshots.iter().any(|s| s.index == pad.index && s.connected),
                None => false,
            };
            if gone {
                let pad = self.slots[slot].take().expect("checked");
                for button in pad.buttons.iter() {
                    self.total_releases[button.index()] += 1;
                }
                self.layouts.remove(&pad.index);
                self.events.push(GamepadEvent::Disconnected { slot });
            }
        }
        self.ignored.retain(|i| snapshots.iter().any(|s| s.index == *i && s.connected));
        for snapshot in snapshots.iter().filter(|s| s.connected) {
            let slot = match self.slot_of_index(snapshot.index) {
                Some(slot) => slot,
                None => match self.slots.iter().position(|s| s.is_none()) {
                    Some(free) => {
                        self.ignored.retain(|i| *i != snapshot.index);
                        let layout = self.layout_for(snapshot);
                        let mapped = layout.is_some();
                        self.slots[free] = Some(GamepadState {
                            slot: free,
                            index: snapshot.index,
                            id: format!("web:{}", snapshot.index),
                            name: snapshot.id.clone(),
                            connected: true,
                            mapped,
                            buttons: GamepadButtons::NONE,
                            left_stick: GamepadStickState::CENTERED,
                            right_stick: GamepadStickState::CENTERED,
                            left_trigger: 0.0,
                            right_trigger: 0.0,
                            has_rumble: snapshot.has_rumble,
                            raw: snapshot.clone(),
                            presses: [0; 15],
                            releases: [0; 15],
                        });
                        self.events.push(GamepadEvent::Connected { slot: free, name: snapshot.id.clone(), mapped });
                        if !mapped {
                            crate::logging::warn_once(
                                &format!("gamepad-unmapped:{}", snapshot.id),
                                &format!("The gamepad \"{}\" has no standard mapping; it is exposed raw (give it a layout with the remap hook).", snapshot.id),
                            );
                        }
                        free
                    }
                    None => {
                        if !self.ignored.contains(&snapshot.index) {
                            self.ignored.push(snapshot.index);
                            crate::logging::warn_once(
                                &format!("gamepad-fifth:{}", snapshot.index),
                                &format!("More than {MAX_GAMEPADS} gamepads: \"{}\" is ignored.", snapshot.id),
                            );
                        }
                        continue;
                    }
                },
            };
            let layout = self.layout_for(snapshot);
            let pad = self.slots[slot].as_mut().expect("slot just filled");
            pad.mapped = layout.is_some();
            pad.has_rumble = snapshot.has_rumble;
            pad.raw = snapshot.clone();
            let mapped = layout.map(|l| l.apply(snapshot)).unwrap_or_default();
            for button in GamepadButton::ALL {
                let now = mapped.buttons.contains(button);
                let before = pad.buttons.contains(button);
                if now && !before {
                    pad.presses[button.index()] += 1;
                    self.total_presses[button.index()] += 1;
                } else if before && !now {
                    pad.releases[button.index()] += 1;
                    self.total_releases[button.index()] += 1;
                }
            }
            pad.buttons = mapped.buttons;
            pad.left_stick = GamepadStickState::new(mapped.left.0, mapped.left.1);
            pad.right_stick = GamepadStickState::new(mapped.right.0, mapped.right.1);
            pad.left_trigger = mapped.left_trigger;
            pad.right_trigger = mapped.right_trigger;
        }
    }

    fn slot_of_index(&self, index: u32) -> Option<usize> {
        self.slots.iter().position(|s| s.as_ref().map(|p| p.index == index).unwrap_or(false))
    }

    fn layout_for(&mut self, snapshot: &RawGamepadSnapshot) -> Option<GamepadLayout> {
        if let Some(cached) = self.layouts.get(&snapshot.index) {
            return cached.clone();
        }
        let layout = if let Some(l) = self.layouts_by_id.get(&snapshot.id) {
            Some(l.clone())
        } else if let Some(l) = self.remap_hook.as_mut().and_then(|hook| hook(&snapshot.info())) {
            Some(l)
        } else if snapshot.mapping == RawMapping::Standard {
            Some(GamepadLayout::standard())
        } else {
            None
        };
        self.layouts.insert(snapshot.index, layout.clone());
        layout
    }

    /// The pad in a slot.
    pub fn pad(&self, slot: usize) -> Option<&GamepadState> {
        self.slots.get(slot).and_then(|s| s.as_ref())
    }

    /// Every connected pad, by slot.
    pub fn connected(&self) -> impl Iterator<Item = &GamepadState> {
        self.slots.iter().filter_map(|s| s.as_ref())
    }

    /// How many pads are connected (and tracked).
    pub fn count(&self) -> usize {
        self.connected().count()
    }

    /// Whether any pad holds a button.
    pub fn any_down(&self, button: GamepadButton) -> bool {
        self.connected().any(|p| p.is_down(button))
    }

    /// How many times a button has gone down on any pad, ever (monotonic).
    pub fn total_press_count(&self, button: GamepadButton) -> u64 {
        self.total_presses[button.index()]
    }

    /// How many times a button has gone up on any pad (an unplugged pad releases what it held).
    pub fn total_release_count(&self, button: GamepadButton) -> u64 {
        self.total_releases[button.index()]
    }

    /// The stick pushed furthest across every pad.
    pub fn furthest_stick(&self, stick: GamepadStick) -> GamepadStickState {
        self.connected()
            .filter(|p| p.mapped)
            .map(|p| p.stick(stick))
            .fold(GamepadStickState::CENTERED, |best, s| if s.magnitude() > best.magnitude() { s } else { best })
    }

    /// The connect and disconnect events: inside a fixed step since the previous step, outside a
    /// step this frame's (THE INPUT LATCH, [`crate::input::latch`]).
    pub fn events(&self) -> &[GamepadEvent] {
        self.events.view()
    }

    /// Asks the pad in a slot to rumble through the source (values clamped, duration capped).
    pub fn rumble(&self, source: &mut dyn GamepadSource, slot: usize, effect: RumbleEffect) -> RumbleOutcome {
        match self.pad(slot) {
            None => RumbleOutcome::NoSuchPad,
            Some(pad) if !pad.has_rumble => RumbleOutcome::NotSupported,
            Some(pad) => {
                let effect = RumbleEffect::new(effect.low_frequency, effect.high_frequency, effect.duration_seconds);
                source.rumble(pad.index, &effect)
            }
        }
    }

    /// Clears this frame's events (the engine calls it; what no fixed step has seen yet keeps
    /// waiting for one).
    pub fn end_frame(&mut self) {
        self.events.end_frame();
    }

    /// A fixed step begins (the engine calls it).
    pub fn begin_step(&mut self) {
        self.events.begin_step();
    }

    /// The fixed step ended (the engine calls it).
    pub fn end_step(&mut self) {
        self.events.end_step();
    }

    /// Drops what waits for a step (the engine calls it after a frame that did not step).
    pub fn discard_step_events(&mut self) {
        self.events.discard_pending();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::gamepad_mapping::RawButton;

    fn pad(index: u32) -> RawGamepadSnapshot {
        RawGamepadSnapshot::standard(index, &format!("Pad {index}"))
    }

    #[test]
    fn names_round_trip() {
        for b in GamepadButton::ALL {
            assert_eq!(GamepadButton::from_name(b.name()), Some(b));
        }
        assert_eq!(GamepadButton::from_name("a"), None);
        assert_eq!(GamepadButton::dpad(StickDirection::LEFT), Some(GamepadButton::DPadLeft));
        assert_eq!(GamepadButton::dpad(StickDirection::LEFT | StickDirection::UP), None);
        assert_eq!(StickDirection::from_name("Left|Up"), Some(StickDirection::LEFT | StickDirection::UP));
        assert_eq!((StickDirection::UP | StickDirection::LEFT).name(), "Up|Left");
        assert_eq!(StickDirection::NONE.name(), "None");
        assert_eq!(StickDirection::from_name("Sideways"), None);
        assert_eq!(GamepadStick::from_name(GamepadStick::Right.name()), Some(GamepadStick::Right));
        assert_eq!(StickDirection::RIGHT.bits(), 8);
        let mut set = GamepadButtons::NONE;
        set.insert(GamepadButton::Y);
        set.insert(GamepadButton::A);
        assert_eq!(set.iter().collect::<Vec<_>>(), vec![GamepadButton::A, GamepadButton::Y]);
        set.remove(GamepadButton::A);
        assert_eq!(GamepadButtons::from_bits(set.bits()), set);
    }

    #[test]
    fn stick_state_follows_dotnet_semantics() {
        let s = GamepadStickState::new(0.1, 0.1);
        assert!(!s.is_engaged(DEFAULT_DEAD_ZONE));
        assert_eq!(s.direction(DEFAULT_DEAD_ZONE), StickDirection::NONE);
        assert_eq!(s.with_deadzone(DEFAULT_DEAD_ZONE).x, 0.0);
        let d = GamepadStickState::new(0.7, 0.7);
        assert_eq!(d.direction(0.15), StickDirection::UP | StickDirection::RIGHT);
        assert_eq!(d.with_deadzone(0.15), d);
        assert!((GamepadStickState::new(0.0, 1.0).angle() - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
        assert_eq!(GamepadStickState::new(3.0, f32::NAN), GamepadStickState::new(1.0, 0.0));
        let raw = GamepadStickState::from_raw16(-32768, 32767);
        assert_eq!((raw.x, raw.y, raw.raw_x), (-1.0, 1.0, -32768));
        assert_eq!(GamepadStickState::new(0.0, -0.5).direction(0.15), StickDirection::DOWN);
        assert_eq!(GamepadStickState::new(0.0, 0.0).to_string(), "(0.00, 0.00)");
    }

    #[test]
    fn pads_take_slots_in_connection_order_and_a_fifth_is_ignored() {
        let mut pads = Gamepads::new();
        pads.update_from_snapshots(&[pad(3), pad(1)]);
        assert_eq!(pads.pad(0).unwrap().index, 3);
        assert_eq!(pads.pad(1).unwrap().index, 1);
        assert_eq!(pads.pad(1).unwrap().id, "web:1");
        assert_eq!(pads.events().len(), 2);
        pads.end_frame();
        pads.update_from_snapshots(&[pad(3), pad(1), pad(4), pad(5), pad(6)]);
        assert_eq!(pads.count(), 4);
        assert!(pads.connected().all(|p| p.index != 6));
        pads.end_frame();
        pads.update_from_snapshots(&[pad(1), pad(4), pad(5), pad(6)]);
        assert_eq!(pads.events()[0], GamepadEvent::Disconnected { slot: 0 });
        assert_eq!(pads.pad(0).unwrap().index, 6, "the freed slot is taken");
    }

    #[test]
    fn presses_are_counted_and_unplugging_releases() {
        let mut pads = Gamepads::new();
        let mut p = pad(0);
        pads.update_from_snapshots(&[p.clone()]);
        p.buttons[0] = RawButton::digital(true);
        pads.update_from_snapshots(&[p.clone()]);
        assert!(pads.any_down(GamepadButton::A));
        assert_eq!(pads.total_press_count(GamepadButton::A), 1);
        assert_eq!(pads.pad(0).unwrap().press_count(GamepadButton::A), 1);
        assert_eq!(pads.pad(0).unwrap().pressed_buttons(), vec![GamepadButton::A]);
        p.connected = false;
        pads.update_from_snapshots(&[p]);
        assert_eq!(pads.count(), 0);
        assert_eq!(pads.total_release_count(GamepadButton::A), 1);
        assert!(!pads.any_down(GamepadButton::A));
    }

    #[test]
    fn unmapped_pads_are_raw_unless_remapped() {
        let mut odd = pad(0);
        odd.mapping = RawMapping::Unknown;
        odd.id = "Odd pad".into();
        odd.buttons[0] = RawButton::digital(true);
        let mut pads = Gamepads::new();
        pads.update_from_snapshots(&[odd.clone()]);
        let state = pads.pad(0).unwrap();
        assert!(!state.mapped);
        assert!(state.buttons.is_empty());
        assert!(state.raw.buttons[0].pressed);
        let mut pads = Gamepads::new();
        pads.set_remap_hook(Box::new(|info| {
            (info.id == "Odd pad").then(|| GamepadLayout { buttons: vec![(0, GamepadButton::Start)], ..GamepadLayout::default() })
        }));
        pads.update_from_snapshots(&[odd.clone()]);
        assert!(pads.pad(0).unwrap().mapped);
        assert!(pads.pad(0).unwrap().is_down(GamepadButton::Start));
        let mut pads = Gamepads::new();
        pads.set_layout_for("Odd pad", GamepadLayout { buttons: vec![(0, GamepadButton::X)], ..GamepadLayout::default() });
        pads.update_from_snapshots(&[odd]);
        assert!(pads.pad(0).unwrap().is_down(GamepadButton::X));
        pads.clear_remap_hook();
    }

    #[test]
    fn the_furthest_stick_wins_and_rumble_goes_through_the_source() {
        let mut a = pad(0);
        a.axes = vec![0.2, 0.0, 0.0, 0.0];
        let mut b = pad(1);
        b.axes = vec![-0.9, 0.0, 0.0, 0.0];
        b.has_rumble = false;
        let mut source = SimulatedGamepadSource { pads: vec![a, b], rumble_supported: true, rumble_log: vec![] };
        let mut pads = Gamepads::new();
        pads.update(&mut source);
        assert_eq!(pads.furthest_stick(GamepadStick::Left).x, -0.9);
        assert_eq!(pads.rumble(&mut source, 0, RumbleEffect::new(2.0, 0.5, 99.0)), RumbleOutcome::Accepted);
        assert_eq!(source.rumble_log[0].1, RumbleEffect { low_frequency: 1.0, high_frequency: 0.5, duration_seconds: MAX_RUMBLE_SECONDS });
        assert_eq!(pads.rumble(&mut source, 1, RumbleEffect::new(1.0, 1.0, 1.0)), RumbleOutcome::NotSupported);
        assert_eq!(pads.rumble(&mut source, 3, RumbleEffect::new(1.0, 1.0, 1.0)), RumbleOutcome::NoSuchPad);
        source.rumble_supported = false;
        assert_eq!(pads.rumble(&mut source, 0, RumbleEffect::new(1.0, 1.0, 1.0)), RumbleOutcome::NotSupported);
        assert_eq!(RumbleEffect::new(f32::NAN, 0.1, f64::NAN).duration_seconds, 0.0);
        struct Bare;
        impl GamepadSource for Bare {
            fn poll(&mut self, _out: &mut Vec<RawGamepadSnapshot>) {}
        }
        assert_eq!(pads.rumble(&mut Bare, 0, RumbleEffect::new(1.0, 1.0, 1.0)), RumbleOutcome::NotSupported);
        assert!(format!("{pads:?}").starts_with("Gamepads"));
    }
}
