# CodeBrix.WebPlatform.GameEngine Blueprints: Input and controls

These recipes cover how a game built on CodeBrix.WebPlatform.GameEngine reads
its player. The center of it is the engine's action map: actions such as
"Jump" or "Fire" are bound once to physical keys, mouse buttons, gamepad
buttons, sticks and D-pads, swipes and on-screen buttons, and the game reads
pressed, held, repeated and axis values from the map in every fixed step, with
a second gamepad profile made by copying the first and rebinding what
differs. Two recipes show the step the game crate takes next: turning one
step of the map into small, device-free input values that are all the rules
ever see.

Below the action map the engine gives the raw devices: keys by physical
position with the character and modifiers, the mouse and its wheel, touches
and gestures, and gamepads with their buttons, sticks, triggers and rumble.
The engine ships no widgets, so buttons on the canvas are drawn shapes with
hit regions, found by a hit test and routed by id; the recipes show a HUD
button that acts only on the release over the button the press held, a table
and a HUD that stop taking input while an HTML pane covers the canvas, keys
shared between the table and the page, and an in-page check that an engine
pause cancels a drag. On-screen touch controls appear when touch is the device
in use and feed the same actions; prompts follow the device used last; and a
high-score name is entered with menu input from any device.

Reach for this file when you are binding controls, when a press is lost or
counted twice, when a gamepad does not show up, or when a game must be
playable with a keyboard, a pad and a finger alike.

This file is one of the CodeBrix.WebPlatform.GameEngine blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Bind actions once and read them from keyboard, mouse, touch and gamepad alike](#bind-actions-once-and-read-them-from-keyboard-mouse-touch-and-gamepad-alike)
- [Bind keyboard, gamepad and touch to named actions with two gamepad profiles](#bind-keyboard-gamepad-and-touch-to-named-actions-with-two-gamepad-profiles)
- [Read one step of the action map into the rules crate's input types](#read-one-step-of-the-action-map-into-the-rules-crates-input-types)
- [Hand the rules one device-free input value per step](#hand-the-rules-one-device-free-input-value-per-step)
- [Read keys by physical position, with the key's name and the modifiers, and claim the game's keys](#read-keys-by-physical-position-with-the-keys-name-and-the-modifiers-and-claim-the-games-keys)
- [Read the mouse, the wheel, touches and gestures](#read-the-mouse-the-wheel-touches-and-gestures)
- [Map physical key codes to table actions and leave page keys to the page](#map-physical-key-codes-to-table-actions-and-leave-page-keys-to-the-page)
- [Make clickable areas with hit regions and find what was clicked](#make-clickable-areas-with-hit-regions-and-find-what-was-clicked)
- [Make the game's buttons from hit regions and route them by id](#make-the-games-buttons-from-hit-regions-and-route-them-by-id)
- [Act on a HUD button on the release over the button the press held](#act-on-a-hud-button-on-the-release-over-the-button-the-press-held)
- [Feed mouse, touch and keys to the HUD and the table, and block both while a pane is open](#feed-mouse-touch-and-keys-to-the-hud-and-the-table-and-block-both-while-a-pane-is-open)
- [Prove an engine pause cancels a drag and a finger lifted while paused does not stick](#prove-an-engine-pause-cancels-a-drag-and-a-finger-lifted-while-paused-does-not-stick)
- [Add an on-screen stick and button that appear for touch players](#add-an-on-screen-stick-and-button-that-appear-for-touch-players)
- [Lay out on-screen touch controls per screen on the engine's virtual controls](#lay-out-on-screen-touch-controls-per-screen-on-the-engines-virtual-controls)
- [Show a gamepad's live state: its buttons, sticks and triggers](#show-a-gamepads-live-state-its-buttons-sticks-and-triggers)
- [Show control prompts in the glyphs of the device used last](#show-control-prompts-in-the-glyphs-of-the-device-used-last)
- [Rumble a gamepad, through the engine and straight through the browser](#rumble-a-gamepad-through-the-engine-and-straight-through-the-browser)
- [Rumble the gamepads on the events that deserve it, behind an option](#rumble-the-gamepads-on-the-events-that-deserve-it-behind-an-option)
- [Enter a three-letter name with menu input from any device](#enter-a-three-letter-name-with-menu-input-from-any-device)

## Related blueprints

- [BLUEPRINTS-GameHostingAndLoop.md](BLUEPRINTS-GameHostingAndLoop.md) - the fixed step that updates the action map, and the start action a gamepad press cannot be
- [BLUEPRINTS-GameRulesCratesAndState.md](BLUEPRINTS-GameRulesCratesAndState.md) - the rules and the screen machine that take the device-free input values
- [BLUEPRINTS-GameGraphicsAndText.md](BLUEPRINTS-GameGraphicsAndText.md) - drawing the buttons and the hit regions the clicks find
- [BLUEPRINTS-CardsAndDice.md](BLUEPRINTS-CardsAndDice.md) - the card table's own pointer feed and drags
- [BLUEPRINTS-TestingGames-InPageSelfTests.md](BLUEPRINTS-TestingGames-InPageSelfTests.md) - driving real clicks, keys and touches from outside the page
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - the input features the samples do not use yet, such as rebinding controls in the page

---

## Binding actions

### Bind actions once and read them from keyboard, mouse, touch and gamepad alike

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game (its input map), games/first_run.rs, games/scenes.rs, games/page_services.rs

**When you want this.** Nearly every game. The rules read "Left", "Jump" and "Down" - not keys -
and the same action answers to W-A-S-D, the arrows, a pad's D-pad and stick, an on-screen
button, a mouse button or a swipe.

**The shape.** An `InputBindingProfile` built with `bind(action, [bindings])`, wrapped in an
`InputActionMap`. `map.update(&mut engine.input, step.delta_seconds)` comes FIRST in every
fixed step; then `was_pressed`, `is_held`, `is_triggered` (pressed or repeated) and
`get_axis(neg, pos, stick, vertical)` read the actions. `set_repeat(action, InputRepeat::new(delay,
interval))` adds hold-to-repeat. `map.last_device()` tells keyboard, gamepad or touch apart for
prompts.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/input.rs
/// The bindings (the "Classic" profile).
pub fn profile() -> InputBindingProfile {
    InputBindingProfile::new("Classic")
        .bind("Left", [InputBinding::key(KeyCode::KeyA), InputBinding::key(KeyCode::ArrowLeft), InputBinding::dpad(StickDirection::LEFT), InputBinding::stick_push(GamepadStick::Left, StickDirection::LEFT)])
        .bind("Right", [InputBinding::key(KeyCode::KeyD), InputBinding::key(KeyCode::ArrowRight), InputBinding::dpad(StickDirection::RIGHT), InputBinding::stick_push(GamepadStick::Left, StickDirection::RIGHT)])
        .bind("Up", [InputBinding::key(KeyCode::KeyW), InputBinding::key(KeyCode::ArrowUp), InputBinding::dpad(StickDirection::UP), InputBinding::stick_push(GamepadStick::Left, StickDirection::UP)])
        .bind("Down", [InputBinding::key(KeyCode::KeyS), InputBinding::key(KeyCode::ArrowDown), InputBinding::dpad(StickDirection::DOWN), InputBinding::stick_push(GamepadStick::Left, StickDirection::DOWN)])
        .bind("Jump", [InputBinding::key(KeyCode::Space), InputBinding::gamepad_button(GamepadButton::A), InputBinding::virtual_button("jump"), InputBinding::mouse_button(MouseButton::Right)])
        .bind("Swipe", [InputBinding::swipe(SwipeDirection::Right)])
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/input.rs
impl Default for InputGame {
    fn default() -> Self {
        let mut map = InputActionMap::new(profile());
        map.set_repeat("Down", InputRepeat::new(0.3, 0.1));
        InputGame { hud: DrawList::new(), map, dot: Vector2::new(WIDTH / 2.0, 70.0), jumps: 0, swipe_actions: 0, down_triggers: 0, last_key: None, last_modifiers: String::new(), wheel: Vector2::ZERO, last_gesture: "-".to_string(), pinch_scale: 1.0, touches_began: 0, touches_ended: 0, started: None }
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/input.rs
    fn on_fixed_update(&mut self, engine: &mut Engine, step: FixedUpdateStep) {
        self.map.update(&mut engine.input, step.delta_seconds);
        let x = self.map.get_axis("Left", "Right", Some(GamepadStick::Left), false);
        let y = self.map.get_axis("Up", "Down", Some(GamepadStick::Left), true);
        self.dot.x = (self.dot.x + x * 90.0 * step.delta_seconds as f32).clamp(4.0, WIDTH - 4.0);
        self.dot.y = (self.dot.y + y * 90.0 * step.delta_seconds as f32).clamp(4.0, HEIGHT - 4.0);
        if self.map.was_pressed("Jump") {
            self.jumps += 1;
            let _ = engine.rumble(0, 0.6, 0.3, 0.2);
        }
        if self.map.was_pressed("Swipe") {
            self.swipe_actions += 1;
        }
        if self.map.is_triggered("Down") {
            self.down_triggers += 1;
        }
```

**Watch for.**
- Call `update` exactly once per fixed step, first; twice (or not at all) reads stale actions
  or loses edges (AGENT-README, COMMON PITFALLS).
- `get_axis(.., vertical: true)` reads the stick's y with DOWN positive, the screen's
  direction; the stick's own `y` is +1 for UP.
- The action map claims its profile's keys itself (they do not scroll the page while the
  canvas has the focus).
- Edges are latched until the next update: a tap shorter than a step is never lost.

### Bind keyboard, gamepad and touch to named actions with two gamepad profiles

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/controls.rs

**When you want this.** The same game is played with a keyboard, a gamepad or
on-screen touch controls, and the player can choose between two gamepad
button layouts. The game logic should only see "fire", "bomb", "menu up".

**The shape.** Action names are string constants. A binding profile
(`InputBindingProfile`) binds each action to physical keys, gamepad buttons,
D-pad and stick directions, and the on-screen controls' button ids. The second
profile copies the first and rebinds only what differs. The engine's
`InputActionMap` is made over a profile and tuned with the game's stick and
repeat numbers; switching profile is `map.set_profile(..)`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/input/controls.rs
fn key(code: KeyCode) -> InputBinding {
    InputBinding::key(code)
}

fn button(b: GamepadButton) -> InputBinding {
    InputBinding::gamepad_button(b)
}

fn stick(direction: StickDirection) -> InputBinding {
    InputBinding::stick_push(GamepadStick::Left, direction)
}

fn touch_button(id: &str) -> InputBinding {
    InputBinding::virtual_button(id)
}

/// The Classic profile: A fires, B drops a bomb.
pub fn classic() -> InputBindingProfile {
    InputBindingProfile::new(GamepadProfile::Classic.name())
        .bind(MOVE_LEFT, [key(KeyCode::ArrowLeft), key(KeyCode::KeyA), InputBinding::dpad(StickDirection::LEFT)])
        .bind(MOVE_RIGHT, [key(KeyCode::ArrowRight), key(KeyCode::KeyD), InputBinding::dpad(StickDirection::RIGHT)])
        .bind(FIRE, [key(KeyCode::Space), button(GamepadButton::A), touch_button(touch::FIRE)])
        .bind(BOMB, [key(KeyCode::ShiftLeft), key(KeyCode::ShiftRight), button(GamepadButton::B), touch_button(touch::BOMB)])
        .bind(MENU_UP, [key(KeyCode::ArrowUp), InputBinding::dpad(StickDirection::UP), stick(StickDirection::UP), touch_button(touch::UP)])
        .bind(MENU_DOWN, [key(KeyCode::ArrowDown), InputBinding::dpad(StickDirection::DOWN), stick(StickDirection::DOWN), touch_button(touch::DOWN)])
        .bind(MENU_LEFT, [key(KeyCode::ArrowLeft), InputBinding::dpad(StickDirection::LEFT), stick(StickDirection::LEFT), touch_button(touch::LEFT)])
        .bind(MENU_RIGHT, [key(KeyCode::ArrowRight), InputBinding::dpad(StickDirection::RIGHT), stick(StickDirection::RIGHT), touch_button(touch::RIGHT)])
        .bind(CONFIRM, [key(KeyCode::Enter), key(KeyCode::NumpadEnter), button(GamepadButton::A), touch_button(touch::OK)])
        .bind(BACK, [key(KeyCode::Escape), button(GamepadButton::B), touch_button(touch::BACK)])
        .bind(PAUSE, [key(KeyCode::Escape), touch_button(touch::PAUSE)])
        .bind(START, [button(GamepadButton::Start)])
        .bind(KENNEY_LINK, [key(KeyCode::KeyK), button(GamepadButton::Y)])
        .bind(
            OTHER,
            [
                key(KeyCode::KeyW),
                key(KeyCode::KeyS),
                key(KeyCode::KeyZ),
                key(KeyCode::KeyX),
                key(KeyCode::KeyP),
                button(GamepadButton::X),
                button(GamepadButton::Back),
                button(GamepadButton::LeftShoulder),
                button(GamepadButton::RightShoulder),
            ],
        )
}

/// The Shoulder profile: the right shoulder fires and the left shoulder drops a bomb; A and B
/// stay confirm and back.
pub fn shoulder() -> InputBindingProfile {
    classic()
        .copy(GamepadProfile::Shoulder.name())
        .rebind(FIRE, [key(KeyCode::Space), button(GamepadButton::RightShoulder), touch_button(touch::FIRE)])
        .rebind(BOMB, [key(KeyCode::ShiftLeft), key(KeyCode::ShiftRight), button(GamepadButton::LeftShoulder), touch_button(touch::BOMB)])
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/input/controls.rs
/// A map over a profile with the game's stick numbers and menu repeat timing.
pub fn new_map(profile: GamepadProfile) -> InputActionMap {
    let mut map = InputActionMap::new(profile_for(profile));
    configure(&mut map);
    map
}

/// Gives a map the game's stick numbers and menu repeat timing.
pub fn configure(map: &mut InputActionMap) {
    map.stick_dead_zone = DEAD_ZONE;
    map.stick_press_threshold = STICK_MENU_THRESHOLD;
    map.stick_release_threshold = STICK_MENU_RELEASE;
    map.stick_settle_seconds = STICK_SETTLE_SECONDS;
    set_menu_repeat(map, REPEAT_INTERVAL);
}

/// Sets the repeat interval of the four menu directions ([`NAME_ENTRY_REPEAT_INTERVAL`] on the
/// name entry).
pub fn set_menu_repeat(map: &mut InputActionMap, interval: f64) {
    for direction in MENU_DIRECTIONS {
        map.set_repeat(direction, InputRepeat::new(REPEAT_DELAY, interval));
    }
}
```

The fixed step switches the profile when the stored setting changes:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/game.rs
        let wanted = self.session.settings().gamepad_profile();
        if wanted != self.profile {
            self.profile = wanted;
            self.map.set_profile(controls::profile_for(wanted));
        }
```

**Watch for.**
- Keys are PHYSICAL positions (`KeyCode::KeyA` is the key in that place on any
  layout), per the module comment.
- One key may serve two actions (Escape is both Back and Pause); the screen
  decides which one matters.
- An `OTHER` action collects every other watched key and button so that any
  press counts as input (it wakes the title from attract mode).
- The map latches short taps, repeats held menu directions, reads the stick as
  a direction, remembers the last device and claims the keys (module comment).

**See also.** "Bind actions once and read them from keyboard, mouse, touch and
gamepad alike" (the action map on its own); "Read one step of the action map
into the rules crate's input types". The AGENT-README's input section on the
action map.

### Read one step of the action map into the rules crate's input types

**When you want this.** The rules crate takes plain input structs (held play
input; menu presses with repeats). The engine-facing game should translate
the action map into them once per fixed step.

**The shape.** `read_play` combines the digital move actions with the left
stick into one axis and reads fire and bomb as held; `read_menu` reads the
four directions as triggered (press or repeat) and the rest as pressed this
step, with "other" true for any press or a click/tap. Two small functions
convert between the engine's device kind and the rules crate's.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/input/controls.rs
/// The held input for play in the current step (the left stick - a pad's or the on-screen one -
/// added to the digital movement).
pub fn read_play(map: &InputActionMap) -> GameInput {
    GameInput::new(f64::from(map.get_axis(MOVE_LEFT, MOVE_RIGHT, Some(GamepadStick::Left), false)), map.is_held(FIRE), map.is_held(BOMB))
}

/// The menu presses (and held-direction repeats) of the current step; `clicked` is a click or a
/// tap this step (it counts as input).
pub fn read_menu(map: &InputActionMap, clicked: bool) -> MenuInput {
    MenuInput {
        up: map.is_triggered(MENU_UP),
        down: map.is_triggered(MENU_DOWN),
        left: map.is_triggered(MENU_LEFT),
        right: map.is_triggered(MENU_RIGHT),
        confirm: map.was_pressed(CONFIRM),
        back: map.was_pressed(BACK),
        pause: map.was_pressed(PAUSE),
        start: map.was_pressed(START),
        kenney_link: map.was_pressed(KENNEY_LINK),
        other: map.any_pressed() || clicked,
    }
}

/// The rules' device kind of the engine's.
pub fn device_of(kind: InputDeviceKind) -> InputDevice {
    match kind {
        InputDeviceKind::KeyboardMouse => InputDevice::Keyboard,
        InputDeviceKind::Gamepad => InputDevice::Gamepad,
        InputDeviceKind::Touch => InputDevice::Touch,
    }
}
```

The game follows the last device used, so on-screen prompts match it, and
stores it:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/game.rs
        let device = device_of(self.map.last_device());
        if device != self.device {
            self.device = device;
            self.session.note_device(device);
        }
```

**Watch for.**
- The menu repeat is slower on the high-score name entry
  (`NAME_ENTRY_REPEAT_INTERVAL`) so letters can be read; the step sets it
  each time from the current screen.
- The stick has separate press and release thresholds and a settle time, so
  a stick springing back does not count as a second press.
- At start-up the stored last device is given to both the map and the
  engine's input, so the first prompts and the touch controls' visibility are
  right before any input arrives.

### Hand the rules one device-free input value per step

**When you want this.** Your game reads a keyboard, a gamepad (in two button
profiles) and on-screen touch controls, and the rules should not know which one
the player used. One small input value per step is also what a test, a replay or
a demo pilot hands the rules instead of a player.

**The shape.** Two plain `Copy` structs in the rules crate. `GameInput` is the
in-play input of one step: a move axis clamped to -1..1, fire held, bomb held.
`MenuInput` is one frame of menu presses, already edge-detected by the game.
The game crate merges every device into them (dead zone applied); the rules do
the remaining edge detection that belongs to a rule, such as "holding bomb uses
one bomb".

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/player.rs
/// The in-play input for one simulation step. The game merges keyboard, gamepad and touch into
/// it (dead zone already applied to the stick). Fire is HELD (auto-fire at the fire rate);
/// Bomb is edge-detected by the simulation (holding it uses one bomb).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct GameInput {
    move_axis: f64,
    fire: bool,
    bomb: bool,
}

impl GameInput {
    /// No input.
    pub const NONE: GameInput = GameInput { move_axis: 0.0, fire: false, bomb: false };

    /// Creates the input of one step. `move_axis` is -1 (left) .. 1 (right), clamped; NaN reads as 0.
    pub fn new(move_axis: f64, fire: bool, bomb: bool) -> Self {
        let move_axis = if move_axis.is_nan() { 0.0 } else { move_axis.clamp(-1.0, 1.0) };
        Self { move_axis, fire, bomb }
    }
```

The simulation turns the held bomb into a press by remembering last step's value:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/simulation.rs
        let bomb_pressed = input.bomb() && !self.bomb_held;
        self.bomb_held = input.bomb();
```

The menu input names actions, not keys, and its documentation is the mapping
table every device follows:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/screens.rs
/// One frame of menu input, edge-detected (true only in the frame the key or button went
/// down). The game maps keyboard, gamepad and touch onto the same actions: arrows / D-pad / stick
/// = up, down, left, right; Enter / A = confirm; Escape / B = back; Escape = pause; gamepad Start
/// = start; K / Y = the Kenney link.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct MenuInput {
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/screens.rs
    /// Any other activity (keys and buttons that count as input and do nothing else).
    pub other: bool,
}
```

The game session receives both on every step:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/session/game_session.rs
    /// Advances everything by one fixed step: `dt` seconds, the menu presses since the last
    /// step and the held play input.
    pub fn update(&mut self, dt: f64, menu: MenuInput, play: GameInput) {
```

**Watch for.**
- Decide per action whether it is held or pressed, and say so on the type. Fire
  is held (the fire cooldown limits the rate); bomb and every menu action are
  presses.
- An `other` flag lets keys that do nothing still count as activity, so the idle
  timer that starts attract mode resets on any key.
- A `const NONE` value makes "no input" readable in tests and lets tests build
  single-action inputs with struct update syntax:
  `const CONFIRM: MenuInput = MenuInput { confirm: true, ..MenuInput::NONE };`
  (`src/tests/screen_state_machine_tests.rs`).
- Clamp and sanitise in the constructor (`GameInput::new` maps NaN to 0) so a
  bad stick reading cannot reach the rules; `game_input_tests.rs` pins it.

**See also.** "Read one step of the action map into the rules crate's input
types" (where the game crate fills these values); "Drive the screens with a
state machine that hands the game commands" and "Play an attract-mode demo
through the same input value" in BLUEPRINTS-GameRulesCratesAndState.md.

## Keyboard, mouse and touch

### Read keys by physical position, with the key's name and the modifiers, and claim the game's keys

**Also seen in.** games/coordinates.rs and games/slider.rs (`was_pressed_this_frame`)

**When you want this.** Key bindings that work on any keyboard layout (W-A-S-D is Z-Q-S-D on
AZERTY and still works), a display of what the player pressed, and game keys that do not
scroll the page.

**The shape.** `KeyCode` is the W3C `code` (a physical position). `keyboard.key_events()` lists
`KeyEvent { code, key, action, modifiers }` for this step; `key` is the browser's character
for the player's layout. `keyboard.claim_key(code)` keeps a key's browser default (scrolling,
Space paging) from the page while the canvas has the focus. For a single key without an
action map, `was_pressed_this_frame(code)`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/input.rs
        // Keys the game uses do not scroll the page while the canvas has the focus.
        for k in [KeyCode::Space, KeyCode::ArrowUp, KeyCode::ArrowDown, KeyCode::ArrowLeft, KeyCode::ArrowRight] {
            engine.input.keyboard.claim_key(k);
        }
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/input.rs
        for e in engine.input.keyboard.key_events() {
            if e.action == KeyAction::Pressed {
                self.last_key = Some((e.code.code().to_string(), e.key.clone()));
                let m = e.modifiers;
                self.last_modifiers = [("Shift", m.shift), ("Ctrl", m.ctrl), ("Alt", m.alt), ("Meta", m.meta)].iter().filter(|(_, on)| *on).map(|(n, _)| *n).collect::<Vec<_>>().join("+");
            }
        }
```

**Watch for.**
- A claimed key still reaches the browser while Ctrl, Meta or Alt is held, and F5, F11 and F12
  are never kept; Alt+Left on the focused canvas is still the browser's Back.
- `host.stats().keys_kept_from_page` counts the presses kept from the page.
- When the canvas loses the focus to another element, every held key is released - without a
  pause (the page self-test checks it with a button outside the canvas).
- Read the per-frame lists where the rule runs (the fixed step); reading them in both
  `on_fixed_update` and `on_frame` counts each event twice.

### Read the mouse, the wheel, touches and gestures

**Also seen in.** games/effects.rs (mouse position to world), games/drawing.rs (button presses)

**When you want this.** Pointer-driven games, touch screens, pinch to zoom, swipe to dash.

**The shape.** `input.mouse`: `position()` (playfield pixels), `press_count(button)`, `events()`,
`wheel_this_frame()`. `input.touch`: `active_touches()`, `began_this_frame()`,
`ended_this_frame()`. `input.gestures.events()` gives `GestureEvent::Tap`, `Swipe` (with a
direction and speed) and `Pinch` (with phase and total scale); `gestures.counts()` gives
monotonic counts. A swipe can also be an action binding (`InputBinding::swipe(..)`).

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/input.rs
        self.wheel += engine.input.mouse.wheel_this_frame();
        self.touches_began += engine.input.touch.began_this_frame().len() as u32;
        self.touches_ended += engine.input.touch.ended_this_frame().len() as u32;
        for g in engine.input.gestures.events() {
            self.last_gesture = match g {
                GestureEvent::Tap(t) => format!("tap at {:.0},{:.0}", t.position.x, t.position.y),
                GestureEvent::Swipe(s) => format!("swipe {} at {:.0} px/s", s.direction.name(), s.speed_pixels_per_second),
                GestureEvent::Pinch(p) => {
                    self.pinch_scale = self.pinch_scale.max(p.total_scale);
                    format!("pinch {:?} x{:.2}", p.phase, p.total_scale)
                }
            };
        }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/input.rs
    fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        let l = &mut self.hud;
        l.clear();
        l.circle(self.dot.x, self.dot.y, 5.0, Color::YELLOW, Default::default());
        let i = &engine.input;
        let mouse = i.mouse.position();
        l.rectangle(mouse.x, mouse.y, 3.0, 3.0, Color::rgb(255, 120, 120), RectangleOptions::default());
        let pads: Vec<String> = i.gamepads.connected().map(|p| format!("pad {}: {:?} L({:.2},{:.2}) T{:.2}/{:.2}", p.slot, p.pressed_buttons(), p.left_stick.x, p.left_stick.y, p.left_trigger, p.right_trigger)).collect();
        let counts = i.gestures.counts();
        if engine.is_waiting_for_start() {
            hud::line(l, "Click, tap or press a key to begin", 90.0, 90.0, 11.0, Color::WHITE);
        }
        hud::lines(l, &[
            format!("key {} (modifiers {})", self.last_key.as_ref().map(|(c, k)| format!("{c} \"{k}\"")).unwrap_or_else(|| "-".to_string()), if self.last_modifiers.is_empty() { "none" } else { &self.last_modifiers }),
            format!("held {:?}", i.keyboard.held_keys().iter().map(|k| k.code()).collect::<Vec<_>>()),
            format!("mouse {:.0},{:.0} L{} R{} wheel {:.0}", mouse.x, mouse.y, i.mouse.press_count(MouseButton::Left), i.mouse.press_count(MouseButton::Right), self.wheel.y),
            format!("touches {}  taps {}  swipes {:?}  pinches {}", i.touch.active_touches().len(), counts.taps, counts.swipes, counts.pinches_began),
            format!("gesture {}", self.last_gesture),
            format!("jump {}  swipe-right {}  down triggered {}", self.jumps, self.swipe_actions, self.down_triggers),
            format!("last device {}", self.map.last_device().name()),
            pads.first().cloned().unwrap_or_else(|| "no pad".to_string()),
        ]);
```

**Watch for.**
- The wheel carries the BROWSER's sign (positive y scrolls towards the player); negate it where
  your game wants the other direction.
- A second contact cancels a tap or a swipe; touches captured by on-screen controls are not
  gestures.
- `emulate_mouse_as_touch` in the configuration makes the mouse count as touch, for trying
  touch on a computer without a touch screen.

### Map physical key codes to table actions and leave page keys to the page

**When you want this.** The table answers Space, Enter, R and the digits; the
page answers Escape (close the topmost pane) and J (the journal). Both see the
same key presses.

**The shape.** The game crate maps the engine's W3C key `code` strings to a
`TableKey` enum. The game's input step forwards every mapped key except
`Close` and `Journal`. The page's root `div` has an `onkeydown` handler that
reads `e.code()` and handles Escape, J (only on the table, with no gallery or
settings open) and the gallery's paging keys.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/driver.rs
/// A key the table answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableKey {
    /// Space or Enter: roll; once the dice are rolled, end the turn.
    Roll,
    /// Escape: close what is on top, leave the Survey or Publish mode.
    Close,
    /// J: the Field Journal.
    Journal,
    /// R: re-roll.
    Reroll,
    /// 1 to 5: dig that trench (0-based slot).
    Dig(usize),
}

impl TableKey {
    /// The key of a physical key code ("Space", "Enter", "Escape", "KeyJ", "KeyR", "Digit1" ...).
    pub fn of_code(code: &str) -> Option<TableKey> {
        Some(match code {
            "Space" | "Enter" | "NumpadEnter" => TableKey::Roll,
            "Escape" => TableKey::Close,
            "KeyJ" => TableKey::Journal,
            "KeyR" => TableKey::Reroll,
            "Digit1" | "Numpad1" => TableKey::Dig(0),
            "Digit2" | "Numpad2" => TableKey::Dig(1),
            "Digit3" | "Numpad3" => TableKey::Dig(2),
            "Digit4" | "Numpad4" => TableKey::Dig(3),
            "Digit5" | "Numpad5" => TableKey::Dig(4),
            _ => return None,
        })
    }
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/main.rs
    let key_page = page.clone();
    let onkeydown = move |e: KeyboardEvent| {
        let code = e.code().to_string();
        let gallery = *ui.gallery_open.peek();
        let large = ui.gallery_large.peek().is_some();
        match code.as_str() {
            "Escape" => {
                ui.close_topmost(&key_page);
            }
            "KeyJ" if *ui.pane.peek() == Pane::Play && !gallery && !*ui.settings_open.peek() => {
                let mut j = ui.journal_open;
                j.toggle();
            }
            "ArrowLeft" | "PageUp" | "ArrowRight" | "PageDown" if gallery => {
                let delta: i64 = if code == "ArrowLeft" || code == "PageUp" { -1 } else { 1 };
                if large {
                    panes::step_large(ui, delta);
                } else {
                    panes::page_gallery(ui, delta);
                }
            }
            _ => {}
        }
    };
```

**Watch for.**
- Use the physical `code` (`KeyJ`, `Digit1`), not the character: it is the
  same key on every keyboard layout, as the engine's `KeyCode` is.
- The root's `onkeydown` sees keys that bubble from the canvas and from the
  panes alike; guard each key with the state in which it applies.

## Buttons on the canvas

### Make clickable areas with hit regions and find what was clicked

**Also seen in.** games/slider.rs (one region per tile, ids "cell-N"), games/first_run.rs (the Continue button)

**When you want this.** Buttons, cards, tiles - anything the player clicks or taps - drawn by the
game (the engine ships no widgets).

**The shape.** `list.hit_region(x, y, w, h, id)` publishes an invisible region with the drawing.
In the next fixed step, a left-button press from `engine.input.mouse.events()` is looked up
with `engine.frame_output().hit_test(x, y)` across every list of the last frame; the region's
id says what was hit.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/drawing.rs
        // A click: which hit region of the last frame's lists is under it.
        for event in engine.input.mouse.events().to_vec() {
            if event.kind == MouseEventKind::ButtonPressed(MouseButton::Left) {
                self.last_click = Some(event.position);
                match engine.frame_output().hit_test(event.position.x, event.position.y) {
                    Some(region) => self.hits.push(region.id),
                    None => self.misses += 1,
                }
            }
        }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/drawing.rs
        // The three shapes with hit regions.
        for (id, cx, cy) in SHAPES {
            let colour = match id { "red" => Color::rgb(220, 60, 60), "green" => Color::rgb(60, 200, 90), _ => Color::rgb(70, 110, 230) };
            let hit = self.hits.last().map(String::as_str) == Some(id);
            l.rectangle(cx, cy, 36.0, 24.0, colour, RectangleOptions { stroke: if hit { Color::WHITE } else { Color::TRANSPARENT }, stroke_width: 2.0, corner_radius: 4.0, ..RectangleOptions::default() });
            l.hit_region(cx, cy, 36.0, 24.0, id);
        }
```

The slider puzzle names its regions by index and parses the id back:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/slider.rs
impl Game for Slider {
    fn on_fixed_update(&mut self, engine: &mut Engine, _step: FixedUpdateStep) {
        for event in engine.input.mouse.events().to_vec() {
            if event.kind == MouseEventKind::ButtonPressed(MouseButton::Left) {
                if let Some(region) = engine.frame_output().hit_test(event.position.x, event.position.y) {
                    if let Some(i) = region.id.strip_prefix("cell-").and_then(|n| n.parse::<usize>().ok()) {
                        self.slide(i);
                    }
                }
            }
        }
```

**Watch for.**
- When regions overlap, the last region added that holds the point wins.
- A region is cut to the clips pushed at the time it was added.
- `MouseEventKind` is non-exhaustive: matching it in a `match` needs a `_` arm (the sample
  compares with `==` instead).
- The slider shuffles with legal moves from a seeded generator of its own, so a shuffled board
  is always solvable and the self-test can replay it.

**See also.** "Make the game's buttons from hit regions and route them by id"; "Act on a HUD
button on the release over the button the press held".

### Make the game's buttons from hit regions and route them by id

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo, .../GoddessTempleDiscovery (HUDs built the same way)

**When you want this.** Buttons on the canvas: the engine has no widgets, so a button is a
drawn rectangle and label plus an invisible hit region with an id. The game hit-tests the
published list on each click or tap and acts on the id.

**The shape.** A helper draws the button and adds `hud.hit_region(x, y, w, h, id)`. Each
frame the game gathers left-button presses and new touches, hit-tests the PUBLISHED HUD
(last frame's, which is what the player saw), and calls `press(id)`. Ids carry data in a
prefix (`mode:3`, `asset:<key>`).

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
    fn button(hud: &mut DrawList, id: &str, label: &str, x: f32, y: f32, w: f32, active: bool) {
        let font = FontKey::new(FONT);
        hud.rectangle(x + w / 2.0, y + 21.0, w, 42.0, if active { Color::rgb(0xb6, 0x97, 0x57) } else { Color::rgb(0x18, 0x3a, 0x40) }, RectangleOptions { stroke: GOLD, stroke_width: 1.0, corner_radius: 8.0, ..RectangleOptions::default() });
        hud.text(label, x + w / 2.0, y + 21.0, &font, 15.0, if active { BAR } else { CREAM }, TextOptions::default());
        hud.hit_region(x + w / 2.0, y + 21.0, w, 42.0, id);
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
        // The game's own clicks and taps on its buttons.
        let mut presses: Vec<Vector2> = engine.input.mouse.events().iter().filter(|e| e.kind == MouseEventKind::ButtonPressed(MouseButton::Left)).map(|e| e.position).collect();
        presses.extend(engine.input.touch.began_this_frame().iter().map(|t| t.position));
        for p in presses {
            self.click(p);
        }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
    /// Carries out a click on a hit region (as a click or a tap there does).
    pub fn press(&mut self, id: &str) {
        self.clicks.push(id.to_string());
        if let Some(m) = id.strip_prefix("mode:") {
            if let Ok(m) = m.parse::<usize>() {
                self.choose_mode(m);
            }
            return;
        }
        if let Some(key) = id.strip_prefix("asset:") {
            self.inspect = Some(key.to_string());
            self.cards.table.set_input_enabled(false);
            return;
        }
        match id {
            "deal-players" => self.deal_players(),
            "deal-point" => self.deal_point(),
            "act" => self.act(),
            "bank" => self.bank(),
            "prev" => {
                self.gallery_page = self.gallery_page.saturating_sub(1);
                self.load_gallery_page();
            }
```

**Watch for.**
- The table takes its own mouse and touch input inside `cards.update`; the game reads the
  same frame's mouse and touch events separately for its buttons.
- The last hit region added that holds the point wins.
- Recording every pressed id (`clicks`) lets a self-test wait until its click reached the
  game.

**See also.** "Make clickable areas with hit regions and find what was clicked"; "Open on a
Continue button the engine waits for, on a fixed letterboxed playfield" in
BLUEPRINTS-GameHostingAndLoop.md (why the Continue id is skipped).

### Act on a HUD button on the release over the button the press held

**When you want this.** Buttons drawn by the game should behave like real
buttons: pressing one and sliding off it does nothing, and a cancelled press
does nothing.

**The shape.** The driver keeps `held_button`. `hud_press(hit)` remembers the
hit region under the press (and reports whether it held one, so the caller can
block the table). `hud_release(hit)` takes it and acts only when the release is
over the same region and no pane is open. `hud_cancel` forgets it. Host tests
pin both behaviours.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/driver.rs
    /// A press on the table at a HUD hit region (or none): it holds the button under it.
    pub fn hud_press(&mut self, hit: Option<&str>) -> bool {
        if self.panes_open {
            return false;
        }
        self.held_button = hit.map(str::to_string);
        self.held_button.is_some()
    }

    /// A release at a HUD hit region (or none): it presses the held button when it is the same one.
    pub fn hud_release(&mut self, table: &mut CardsAndDiceTable, hit: Option<&str>) {
        let Some(held) = self.held_button.take() else { return };
        if !self.panes_open && hit == Some(held.as_str()) {
            self.button(table, &held);
        }
    }

    /// The held press was CANCELLED (the browser cancelled the pointer, the focus left the canvas, the
    /// page was hidden): the button is let go WITHOUT its action, wherever the pointer is.
    pub fn hud_cancel(&mut self) {
        self.held_button = None;
    }

    /// Whether a button is held (a press is waiting for its release).
    pub fn is_button_held(&self) -> bool {
        self.held_button.is_some()
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/driver.rs
    #[test]
    fn a_hud_button_fires_on_the_release_over_the_button_it_armed() {
        let mut table = CardsAndDiceTable::new(Some(7));
        let mut driver = GameDriver::new();
        let seats = vec![SeatSetup::new("Ishtar's Own", None, SeatKind::Human, Temperament::Surveyor), SeatSetup::new("Ishtar's Own", None, SeatKind::Human, Temperament::Surveyor)];
        driver.new_game(GameSetup { seed: Some(3), ..GameSetup::new(seats) }, &mut table, 1280.0).unwrap();
        driver.start_game(&mut table).unwrap();
        driver.session.as_mut().unwrap().settle(&mut table, 600.0);
        driver.update(&mut table, 0.016, true);

        assert!(driver.hud_press(Some(ids::ROLL)));
        driver.hud_release(&mut table, Some(ids::END_TURN));
        assert!(driver.actions.is_empty(), "a release elsewhere lets the button go");
        driver.hud_press(Some(ids::ROLL));
        driver.hud_release(&mut table, Some(ids::ROLL));
        assert_eq!(driver.actions, vec![GameAction::Roll]);
    }

    #[test]
    fn a_cancelled_hud_press_fires_nothing_even_over_its_button() {
        let mut table = CardsAndDiceTable::new(Some(7));
        let mut driver = GameDriver::new();
        let seats = vec![SeatSetup::new("Ishtar's Own", None, SeatKind::Human, Temperament::Surveyor), SeatSetup::new("Ishtar's Own", None, SeatKind::Human, Temperament::Surveyor)];
        driver.new_game(GameSetup { seed: Some(3), ..GameSetup::new(seats) }, &mut table, 1280.0).unwrap();
        driver.start_game(&mut table).unwrap();
        driver.session.as_mut().unwrap().settle(&mut table, 600.0);
        driver.update(&mut table, 0.016, true);

        assert!(driver.hud_press(Some(ids::ROLL)));
        driver.hud_cancel();
        assert!(!driver.is_button_held(), "the cancel lets the button go");
        driver.hud_release(&mut table, Some(ids::ROLL));
        assert!(driver.actions.is_empty(), "a release after the cancel arms nothing");
    }
```

### Feed mouse, touch and keys to the HUD and the table, and block both while a pane is open

**When you want this.** The canvas has the CardsAndDice table (which reads the
pointer itself) and a HUD of buttons drawn by the game. A press on a HUD
button must not also click a card under it, a browser-cancelled pointer must
not fire anything, and nothing on the canvas may react while an HTML pane
covers it.

**The shape.** Once per frame, before `cards.update`, the game reads the
engine's per-frame mouse events, touches begun and ended, and key events. HUD
presses and releases are hit-tested against the previous frame's published
HUD (`hit_test` on the snapshot). `blocked` starts as "panes open" and becomes
true when a HUD button is pressed or held; the table's input is switched off
for that frame with `set_input_enabled(!blocked)`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/game.rs
    fn input(&mut self, engine: &mut Engine) {
        let hud = self.hud.published().clone();
        let hit = |p: Vector2| hud.hit_test(p.x, p.y).map(|h| h.id.clone());
        let mut blocked = self.driver.panes_open;
        let mouse: Vec<_> = engine.input.mouse.events().to_vec();
        for e in mouse {
            match e.kind {
                MouseEventKind::Moved => self.driver.pointer_at(e.position.x, e.position.y),
                MouseEventKind::ButtonPressed(MouseButton::Left) => {
                    if self.driver.hud_press(hit(e.position).as_deref()) {
                        blocked = true;
                    }
                }
                MouseEventKind::ButtonReleased(MouseButton::Left) => {
                    if self.driver.is_button_held() {
                        blocked = true;
                    }
                    let h = hit(e.position);
                    self.driver.hud_release(&mut self.cards.table, h.as_deref());
                }
                // A cancelled button (the browser cancelled the pointer, the focus left, the page was
                // hidden): the HUD press is let go without its action (the table cancels its own drag).
                MouseEventKind::ButtonCancelled(MouseButton::Left) => {
                    if self.driver.is_button_held() {
                        blocked = true;
                    }
                    self.driver.hud_cancel();
                }
                _ => {}
            }
        }
        let began: Vec<_> = engine.input.touch.began_this_frame().to_vec();
        for t in began {
            self.driver.pointer_at(t.position.x, t.position.y);
            if self.driver.hud_press(hit(t.position).as_deref()) {
                blocked = true;
            }
        }
        let ended: Vec<_> = engine.input.touch.ended_this_frame().to_vec();
        for t in ended {
            if self.driver.is_button_held() {
                blocked = true;
            }
            if t.phase == TouchPhase::Cancelled {
                // A finger the browser cancelled presses nothing.
                self.driver.hud_cancel();
                continue;
            }
            let h = hit(t.position);
            self.driver.hud_release(&mut self.cards.table, h.as_deref());
        }
        let keys: Vec<_> = engine.input.keyboard.key_events().to_vec();
        for k in keys {
            if k.action != KeyAction::Pressed {
                continue;
            }
            // Escape and J are the page's (they close or open panes); the table answers its own keys.
            if let Some(key) = TableKey::of_code(k.code.code()).filter(|k| !matches!(k, TableKey::Close | TableKey::Journal)) {
                self.driver.key(&mut self.cards.table, key);
            }
        }
        self.cards.table.set_input_enabled(!blocked);
    }
```

**Watch for.**
- `MouseEventKind` is non-exhaustive: match it with a `_` arm.
- `ButtonCancelled` (the browser cancelled the pointer, the focus left, the
  page was hidden) must let go of a held button WITHOUT its action; a touch
  whose phase is `Cancelled` likewise.
- Touch positions arrive in playfield pixels, like mouse positions, so one hit
  test serves both.

### Prove an engine pause cancels a drag and a finger lifted while paused does not stick

**When you want this.** Touch and mouse drags must not survive a pause (the page hidden, a
menu), and a contact that ends while the game is paused must not block the next touch.

**The shape.** The attached table's pointer feed handles this: an engine pause cancels a
drag in progress once (`stats().drags_cancelled_by_pause`); a touch that ends while paused,
or vanishes unseen, is let go (`pointer_feed().held()` is `None`, `stats().contacts_let_go`).
The walkthrough drives both cases with touch ACTION lines and `engine.pause()` /
`engine.resume()`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/selftest/mod.rs
    report
        .run("pause: an engine pause cancels a touch drag in progress", async {
            let card = drive.with(|g, _| first_card_of(g, 1)).await.ok_or("player 2 has no card")?;
            let at = drive.card_at(card).await.ok_or("no visual")?;
            let (x, y) = drive.client(at)?;
            action(&format!("touch-down 8 {x:.1} {y:.1}"));
            frames(4).await;
            action(&format!("touch-move 8 {:.1} {:.1}", x + 40.0, y + 30.0));
            frames(2).await;
            action(&format!("touch-move 8 {:.1} {:.1}", x + 80.0, y + 60.0));
            let dragging = wait_for(2.0, || drive.game(|g, _| g.cards.table.is_dragging()).unwrap_or(false)).await;
            let cancelled_before = drive.with(|g, _| g.cards.stats().drags_cancelled_by_pause).await;
            drive.with(|_, e| e.pause()).await;
            let cancelled = wait_for(2.0, || drive.game(|g, _| g.cards.table.dragged_card().is_none()).unwrap_or(false)).await;
            let count = drive.with(|g, _| g.cards.stats().drags_cancelled_by_pause).await;
            drive.with(|_, e| e.resume()).await;
            action("touch-up 8");
            frames(3).await;
            verdict(dragging && cancelled && count == cancelled_before + 1, format!("dragging {dragging}; after the pause the drag is gone {cancelled}; cancelled by pauses {cancelled_before} -> {count}"))
        })
        .await;
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/selftest/mod.rs
    report
        .run("touch: a finger lifted DURING a pause does not block touch afterwards", async {
            let card = drive.with(|g, _| first_card_of(g, 2)).await.ok_or("player 3 has no card")?;
            let at = drive.card_at(card).await.ok_or("no visual")?;
            let (x, y) = drive.client(at)?;
            action(&format!("touch-down 9 {x:.1} {y:.1}"));
            frames(4).await;
            action(&format!("touch-move 9 {:.1} {:.1}", x + 30.0, y + 20.0));
            let dragging = wait_for(2.0, || drive.game(|g, _| g.cards.table.is_dragging()).unwrap_or(false)).await;
            drive.with(|_, e| e.pause()).await;
            frames(3).await;
            action("touch-up 9");
            frames(4).await;
            drive.with(|_, e| e.resume()).await;
            frames(3).await;
            let let_go = drive.with(|g, _| g.cards.pointer_feed().held().is_none()).await;
            // A new finger on a card drags it again.
            let other = drive.with(|g, _| first_card_of(g, 0)).await.ok_or("player 1 has no card")?;
            let at = drive.card_at(other).await.ok_or("no visual")?;
            let (x, y) = drive.client(at)?;
            action(&format!("touch-down 10 {x:.1} {y:.1}"));
            frames(4).await;
            action(&format!("touch-move 10 {:.1} {:.1}", x + 30.0, y + 25.0));
            let again = wait_for(2.0, || drive.game(|g, _| g.cards.table.is_dragging() && g.cards.table.dragged_card() == Some(other)).unwrap_or(false)).await;
            action(&format!("touch-move 10 {x:.1} {y:.1}"));
            frames(2).await;
            action("touch-up 10");
            frames(3).await;
            let let_go_after = drive.with(|g, _| g.cards.stats().contacts_let_go).await;
            verdict(dragging && let_go && again, format!("dragging before the pause {dragging}; the contact lifted while paused let go {let_go}; a new touch drags again {again}; contacts let go so far {let_go_after}"))
        })
        .await;
```

**Watch for.**
- A game that drives a table itself, without the pointer feed, must end a drag on
  `MouseEventKind::ButtonCancelled` as well as on release (`cancel_drag()`), as for a
  cancelled touch.
- `pointer_feed::PointerFeed` is browser-free: a game that drives the table itself can use
  it too.

## On-screen touch controls

### Add an on-screen stick and button that appear for touch players

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders (touch controls)

**When you want this.** A game playable on a phone or tablet without changing its rules: the
on-screen controls feed the same action map as a virtual pad.

**The shape.** In `on_started`, add a `VirtualStick` (acting as the left stick) and a
`VirtualButton` with `VirtualOutput::Action` (read through `InputBinding::virtual_button(id)`)
to `engine.input.virtual_controls`, with `VirtualControlsVisibility::Auto` (shown while the
last device used is touch) and the game's font for labels. `virtual_controls.draw(list)` draws
them into the game's list when visible.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/input.rs
    fn on_started(&mut self, engine: &mut Engine, action: StartAction) {
        self.started = Some(action);
        // The on-screen controls (shown while the last device used is touch).
        let controls = &mut engine.input.virtual_controls;
        controls.visibility = VirtualControlsVisibility::Auto;
        controls.style.font = Some(hud::ui());
        controls.add_stick(VirtualStick::new(GamepadStick::Left, Vector2::new(STICK.0, STICK.1), STICK.2));
        let mut jump = VirtualButton::new("jump", Vector2::new(JUMP_BUTTON.0, JUMP_BUTTON.1), JUMP_BUTTON.2, VirtualOutput::Action);
        jump.label = Some("Jump".to_string());
        controls.add_button(jump);
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/input.rs
        if engine.input.virtual_controls.is_visible(engine.input.last_device_used()) {
            engine.input.virtual_controls.draw(l);
        }
        let snapshot = l.publish();
        engine.submit(10, snapshot);
    }
```

**Watch for.** `VirtualOutput::Button(GamepadButton::A)` would make the button act as a pad's A
for every binding of it; `Action` keeps it a binding of its own. A stick can be `floating`
(re-centres where touched).

### Lay out on-screen touch controls per screen on the engine's virtual controls

**When you want this.** On a touch screen the game needs a stick and buttons
in play and a direction pad with OK and BACK in the menus, shown only while
touch is the device in use, feeding the same actions as the keyboard and
pads.

**The shape.** The engine's `VirtualControls` (on `engine.input`) holds
virtual sticks and buttons, styled with one of the game's fonts. A function
replaces them with one of two layouts, in playfield coordinates; the buttons'
ids are bound in the action map's profiles. The fixed step applies the layout
for each new screen when it differs from the current one. The engine draws the
controls itself, at its own z-order.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/input/touch.rs
/// The layout a screen uses.
pub fn layout_for(screen: GameScreen) -> TouchLayout {
    match screen {
        GameScreen::Playing => TouchLayout::Play,
        _ => TouchLayout::Menus,
    }
}

fn button(id: &str, x: f32, y: f32, radius: f32, label: &str) -> VirtualButton {
    let mut b = VirtualButton::new(id, Vector2::new(x, y), radius, VirtualOutput::Action);
    b.label = Some(label.to_string());
    b
}

/// Replaces the controls with a layout (the visibility setting is kept).
pub fn apply_layout(controls: &mut VirtualControls, layout: TouchLayout) {
    controls.clear();
    controls.style.font = Some(FontKey::new(keys::fonts::FUTURE_THIN));
    controls.style.outline = Color::from_rgba(180, 230, 255, 190);
    match layout {
        TouchLayout::Play => {
            let mut stick = VirtualStick::new(GamepadStick::Left, Vector2::new(150.0, 590.0), 90.0);
            stick.floating = true;
            stick.capture_radius = 260.0;
            controls.add_stick(stick);
            controls.add_button(button(FIRE, 1160.0, 590.0, 72.0, "FIRE"));
            controls.add_button(button(BOMB, 1010.0, 640.0, 50.0, "BOMB"));
            controls.add_button(button(PAUSE, 1225.0, 96.0, 34.0, "II"));
        }
        TouchLayout::Menus => {
            controls.add_button(button(UP, 150.0, 500.0, 44.0, "^"));
            controls.add_button(button(DOWN, 150.0, 650.0, 44.0, "v"));
            controls.add_button(button(LEFT, 75.0, 575.0, 44.0, "<"));
            controls.add_button(button(RIGHT, 225.0, 575.0, 44.0, ">"));
            controls.add_button(button(OK, 1160.0, 590.0, 64.0, "OK"));
            controls.add_button(button(BACK, 1020.0, 645.0, 46.0, "BACK"));
        }
    }
}

/// The current layout of a set of controls (by what is in it).
pub fn current_layout(controls: &VirtualControls) -> Option<TouchLayout> {
    if controls.button(FIRE).is_some() {
        Some(TouchLayout::Play)
    } else if controls.button(OK).is_some() {
        Some(TouchLayout::Menus)
    } else {
        None
    }
}
```

A host test drives the controls with touch pointer events:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/input/touch.rs
    #[test]
    fn the_play_layout_fires_bombs_pauses_and_moves_in_both_profiles() {
        for profile in [GamepadProfile::Classic, GamepadProfile::Shoulder] {
            let (mut input, p, mut map) = rig(TouchLayout::Play, profile);
            touch(&mut input, &p, 1, 1160.0, 590.0);
            touch(&mut input, &p, 2, 1010.0, 640.0);
            touch(&mut input, &p, 3, 150.0, 590.0);
            input.handle_event(&InputEvent::pointer_move(3, PointerKind::Touch, 240.0, 590.0, true), &p);
            map.update(&mut input, 1.0 / 60.0);
            let play = read_play(&map);
            assert!(play.fire() && play.bomb(), "{profile:?}");
            assert!(play.move_axis() > 0.9, "the floating stick pushed right: {}", play.move_axis());
            assert_eq!(map.last_device(), InputDeviceKind::Touch);
            touch(&mut input, &p, 4, 1225.0, 96.0);
            map.update(&mut input, 1.0 / 60.0);
            assert!(read_menu(&map, false).pause);
        }
    }
```

**Watch for.**
- The controls show only while the last device was touch (the engine's `Auto`
  visibility); the test checks `is_visible(Touch)` and not `Gamepad`.
- A floating stick with a capture radius follows the thumb wherever it lands
  in that area.
- A tap anywhere outside the controls stays a tap: the game hit-tests it
  against its overlay's links (see "Open links from overlay hit regions and
  show a message when the browser refuses" in
  BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md).
- The virtual stick reports as the left gamepad stick, so `read_play`'s
  stick reading covers both a real pad and the on-screen stick.
- The self-test taps OK and BACK for real and checks the controls are drawn at
  the engine's `VIRTUAL_CONTROLS_Z_ORDER`.

**See also.** "Add an on-screen stick and button that appear for touch
players" (the virtual controls in their simplest form). The AGENT-README's
section on the on-screen controls.

## Gamepads

### Show a gamepad's live state: its buttons, sticks and triggers

**Also seen in.** games/input.rs (the first pad's pressed buttons and sticks in a read-out)

**When you want this.** A controller test screen, a "press any button" prompt, or analogue
controls (sticks and triggers).

**The shape.** `engine.input.gamepads.connected()` yields `GamepadState`s: `slot`, `index`,
`name`, `mapped` (the W3C standard mapping), `has_rumble`, `is_down(GamepadButton::..)`,
`left_stick` / `right_stick` (`x`, `y` with +1 up, `magnitude()`, `angle()`,
`direction(threshold)`) and `left_trigger` / `right_trigger` (0..1). `BUTTONS` lists every
named `GamepadButton`, so the screen can draw one box per button. The page reads
`e.gamepads_started()` to show whether pads are read yet.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/pads.rs
pub const BUTTONS: [GamepadButton; 15] = [
    GamepadButton::A, GamepadButton::B, GamepadButton::X, GamepadButton::Y, GamepadButton::Back, GamepadButton::Guide, GamepadButton::Start,
    GamepadButton::LeftStick, GamepadButton::RightStick, GamepadButton::LeftShoulder, GamepadButton::RightShoulder,
    GamepadButton::DPadUp, GamepadButton::DPadDown, GamepadButton::DPadLeft, GamepadButton::DPadRight,
];

/// The engine's configuration: 480 x 270, the start gate on the Continue button.
pub fn configuration() -> EngineConfiguration {
    let mut c = EngineConfiguration { render_resolution: RenderResolution::Fixed { width: 480, height: 270 }, clear_color: Color::rgb(10, 14, 22), ..EngineConfiguration::default() };
    c.start_gate.hit_region = Some("continue".to_string());
    c
}

/// The game.
#[derive(Default)]
pub struct PadsGame {
    hud: DrawList,
    /// The start action.
    pub started: Option<StartAction>,
}

fn stick(s: GamepadStickState) -> String {
    format!("x {:+.2} y {:+.2} |{:.2}| {:.0} deg {}", s.x, s.y, s.magnitude(), s.angle(), s.direction(0.5).name())
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/pads.rs
    fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        let l = &mut self.hud;
        l.clear();
        if engine.is_waiting_for_start() {
            hud::line(l, "Click Continue, then press a button on your pad.", 20.0, 100.0, 14.0, Color::WHITE);
            let (x, y, w, h) = CONTINUE;
            l.rectangle(x, y, w, h, Color::rgb(60, 90, 200), RectangleOptions { stroke: Color::WHITE, stroke_width: 1.0, corner_radius: 6.0, ..RectangleOptions::default() });
            l.text("Continue", x, y, &hud::ui(), 14.0, Color::WHITE, TextOptions::default());
            l.hit_region(x, y, w, h, "continue");
        } else {
            let pads: Vec<_> = engine.input.gamepads.connected().cloned().collect();
            if pads.is_empty() {
                hud::line(l, "No pad yet: press a button on it (the browser shows a pad only then).", 10.0, 14.0, 11.0, Color::WHITE);
            }
            let mut y = 12.0;
            for p in pads.iter().take(2) {
                hud::line(l, &format!("slot {}: {}", p.slot, p.name), 10.0, y, 10.0, Color::YELLOW);
                hud::line(l, &format!("standard mapping {}   rumble offered {}", p.mapped, p.has_rumble), 10.0, y + 13.0, 9.0, Color::WHITE);
                let mut x = 10.0;
                for b in BUTTONS {
                    let on = p.is_down(b);
                    let w = 8.0 + b.name().len() as f32 * 4.6;
                    l.rectangle(x + w / 2.0, y + 30.0, w, 13.0, if on { Color::rgb(80, 220, 120) } else { Color::rgb(40, 48, 64) }, RectangleOptions { corner_radius: 3.0, ..RectangleOptions::default() });
                    l.text(b.name(), x + w / 2.0, y + 30.0, &hud::ui(), 8.0, Color::WHITE, TextOptions::default());
                    x += w + 3.0;
                    if x > 440.0 {
                        x = 10.0;
                        y += 16.0;
                    }
                }
                hud::line(l, &format!("left stick  {}", stick(p.left_stick)), 10.0, y + 48.0, 9.0, Color::WHITE);
                hud::line(l, &format!("right stick {}", stick(p.right_stick)), 10.0, y + 60.0, 9.0, Color::WHITE);
                hud::line(l, &format!("triggers L {:.2}  R {:.2}", p.left_trigger, p.right_trigger), 10.0, y + 72.0, 9.0, Color::WHITE);
                y += 100.0;
            }
        }
        let snapshot = l.publish();
        engine.submit(10, snapshot);
    }
```

**Watch for.**
- A browser shows a pad only on a secure page (https, or localhost) and only after a button on
  it was pressed - and the engine reads pads only after the start action, which a pad press
  cannot be.
- A pad without the standard mapping is exposed raw (`mapped == false`, no named buttons)
  unless the game gives it a layout (`set_remap_hook` / `set_layout_for`).
- Up to four pads, in slots by connection order; a press shorter than a frame can be missed.

### Show control prompts in the glyphs of the device used last

**When you want this.** "Press [ENTER]" is wrong for a gamepad player and
for a touch player; and in the shoulder profile the fire button is RB, not A.

**The shape.** One small function per control returns the prompt text for the
device (and, for fire and bomb, the gamepad profile). Painters build footers
from them with the `device` and `profile` in their context; the game keeps
the device current from the action map's last device.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/screens/prompts.rs
fn pick(device: InputDevice, keyboard: &'static str, gamepad: &'static str, touch: &'static str) -> &'static str {
    match device {
        InputDevice::Keyboard => keyboard,
        InputDevice::Gamepad => gamepad,
        InputDevice::Touch => touch,
    }
}

/// The confirm control.
pub fn confirm(device: InputDevice) -> &'static str {
    pick(device, "[ENTER]", "[A]", "[OK]")
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/screens/prompts.rs
/// The fire control.
pub fn fire(device: InputDevice, profile: GamepadProfile) -> &'static str {
    match (device, profile) {
        (InputDevice::Gamepad, GamepadProfile::Shoulder) => "[RB]",
        _ => pick(device, "[SPACE]", "[A]", "[FIRE]"),
    }
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/screens/painters.rs
/// The play footer (`[A/D] Move    [SPACE] Fire    [SHIFT] Bomb    [ESC] Pause` on the keyboard).
pub fn play_footer(context: &PaintContext<'_>) -> String {
    let (d, p) = (context.device, context.profile);
    format!(
        "{} Move    {} Fire    {} Bomb    {} Pause",
        prompts::move_ship(d),
        prompts::fire(d, p),
        prompts::bomb(d, p),
        prompts::pause(d)
    )
}
```

**Watch for.** The settings screen also shows a gamepad status line the game
builds from the engine ("read from the first click or tap", "none found yet -
press a button on it", or the connected pads' names), because a browser shows
a pad only after one of its buttons is pressed:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/game.rs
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
```

### Rumble a gamepad, through the engine and straight through the browser

**Also seen in.** games/first_run.rs and games/input.rs (a short rumble on Sound / Jump)

**When you want this.** Feedback on a hit or a jump, and a way to find out whether rumble works in
this browser with this pad.

**The shape.** `engine.rumble(slot, low, high, seconds)` answers a `RumbleOutcome`: `Accepted`
means the browser took the call; `NotSupported`, `NoSuchPad`, `NotStarted` otherwise. The
Gamepad page also makes the same dual-rumble call through web-sys and awaits the browser's
own answer ("complete", "preempted" or a refusal).

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/first_run.rs
        if self.map.was_pressed("Sound") {
            self.sounds_asked += 1;
            if engine.managers.audio.try_play_sfx(ZAP, 0.8, (self.ship_x / WIDTH - 0.5) * 1.6, 0) {
                self.sounds_played += 1;
            }
            let _ = engine.rumble(0, 0.5, 0.25, 0.12);
        }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/pages/gamepad.rs
/// Plays a dual-rumble effect on the browser's pad of `index` straight through web-sys and waits for the browser's
/// answer.
async fn browser_rumble(index: u32) -> String {
    let Some(window) = web_sys::window() else { return "no window".to_string() };
    let list = match window.navigator().get_gamepads() {
        Ok(l) => l,
        Err(_) => return "navigator.getGamepads() was refused".to_string(),
    };
    let Some(pad) = list.iter().filter_map(|p| p.dyn_into::<Gamepad>().ok()).find(|p| p.index() == index) else { return format!("no pad at index {index}") };
    let actuator = pad.vibration_actuator();
    let value: &wasm_bindgen::JsValue = actuator.as_ref();
    if value.is_undefined() || value.is_null() {
        return format!("the browser gives \"{}\" no vibration actuator", pad.id());
    }
    let params = GamepadEffectParameters::new();
    params.set_duration(600);
    params.set_strong_magnitude(1.0);
    params.set_weak_magnitude(1.0);
    params.set_start_delay(0);
    match wasm_bindgen_futures::JsFuture::from(actuator.play_effect_with_params(GamepadHapticEffectType::DualRumble, &params)).await {
        Ok(answer) => format!("the browser answered {:?} for \"{}\"", answer.as_string().unwrap_or_else(|| format!("{answer:?}")), pad.id()),
        Err(e) => format!("the browser REFUSED the effect: {e:?}"),
    }
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/pages/gamepad.rs
        Row {
            button {
                class: BUTTON,
                disabled: first.is_none(),
                onclick: move |_| {
                    let outcome = h.with_engine(|e| e.rumble(0, 1.0, 1.0, 0.6));
                    engine_answer.set(match outcome {
                        Some(RumbleOutcome::Accepted) => "Accepted: the browser took the call".to_string(),
                        Some(other) => format!("{other:?}"),
                        None => "the host was busy".to_string(),
                    });
                },
                "Rumble (engine)"
            }
```

**Watch for.**
- Rumble is best effort: `low` is the strong motor, `high` the weak one, at most five seconds;
  `Accepted` means asked, and a later refusal is written to the console once.
- The web-sys path needs the `Gamepad`, `GamepadHapticActuator`, `GamepadEffectParameters` and
  `GamepadHapticEffectType` features (the frontend's Cargo.toml lists them).
- Whether the pad shakes is for a person to feel: nothing on the page can tell.

**See also.** "Rumble the gamepads on the events that deserve it, behind an option".

### Rumble the gamepads on the events that deserve it, behind an option

**When you want this.** A hit, a lost ship, a bomb or a defeated boss should
shake the controller where the browser supports it, and the player should be
able to turn it off.

**The shape.** A small module maps a rules-crate event to a `RumbleCue`
(strong motor, weak motor, seconds). The session queues `Rumble` requests
only while the rumble option is on; the game asks the engine to rumble every
connected pad's slot.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/rumble.rs
/// One rumble: the strong (low-frequency) and weak (high-frequency) motor levels, 0..1, and how
/// long.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RumbleCue {
    /// The strong motor.
    pub low: f32,
    /// The weak motor.
    pub high: f32,
    /// Seconds.
    pub seconds: f64,
}

/// The player is hit.
pub const PLAYER_HIT: RumbleCue = RumbleCue { low: 0.35, high: 0.6, seconds: 0.15 };

/// The player's ship is lost.
pub const PLAYER_DESTROYED: RumbleCue = RumbleCue { low: 0.9, high: 0.6, seconds: 0.5 };

/// A bomb goes off.
pub const BOMB: RumbleCue = RumbleCue { low: 0.7, high: 0.4, seconds: 0.35 };

/// A boss is defeated.
pub const BOSS_DEFEATED: RumbleCue = RumbleCue { low: 1.0, high: 0.8, seconds: 0.8 };

/// The rumble an event makes, if any.
pub fn rumble_for(event: &GameEvent) -> Option<RumbleCue> {
    match event.kind {
        GameEventKind::PlayerHit => Some(PLAYER_HIT),
        GameEventKind::PlayerDestroyed => Some(PLAYER_DESTROYED),
        GameEventKind::BombDetonated => Some(BOMB),
        GameEventKind::BossDefeated => Some(BOSS_DEFEATED),
        _ => None,
    }
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/session/game_session.rs
            if self.options.rumble {
                if let Some(cue) = rumble::rumble_for(event) {
                    self.requests.push(SessionRequest::Rumble(cue));
                }
            }
```

The engine call is in "Carry out the session's requests: sounds, levels, music,
links, rumble" (BLUEPRINTS-GameRulesCratesAndState.md): `engine.rumble(slot,
cue.low, cue.high, cue.seconds)` for each connected pad.

**Watch for.**
- Rumble is best effort: the browser may not support it; the engine's
  rumble declarations are among the platform's released web-sys ones
  (AGENT-README, THE RULES OF THE PACKAGE).
- The rumble option is the browser game's own addition, stored beside the
  rules crate's settings (`BrixInvaders.Rumble`), and shown as an extra
  settings row after the rules crate's rows.

**See also.** "Rumble a gamepad, through the engine and straight through the
browser"; "Let a settings menu model change stored values and report what
changed" in BLUEPRINTS-SavesSettingsAndAssets.md (the extra row).

## Menus and text entry without a keyboard

### Enter a three-letter name with menu input from any device

**When you want this.** A high-score name has to be entered with a gamepad or
touch controls as well as a keyboard, so the usual text box is out.

**The shape.** `NameEntry` holds three indices into a fixed alphabet and a
cursor. Up and down cycle the letter under the cursor (wrapping through A..Z
then 0..9), left and right move the cursor, confirm moves right and completes on
the last letter, back moves left. `handle(MenuInput)` applies one frame and says
whether it completed the entry. `normalize` turns any stored or typed text into
a valid name, and the high-score table and the stored last name both use it.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/screens.rs
    /// Normalises any text to a valid three-character name: upper case, characters outside
    /// [`Self::ALPHABET`] become 'A', padded with 'A' or cut to three.
    pub fn normalize(name: &str) -> String {
        let mut chars = name.chars().map(|c| c.to_ascii_uppercase());
        (0..Self::LENGTH)
            .map(|_| match chars.next() {
                Some(c) if Self::ALPHABET.contains(c) => c,
                _ => 'A',
            })
            .collect()
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/screens.rs
    /// Applies one frame of menu input. Returns true when this input completed the entry.
    pub fn handle(&mut self, input: MenuInput) -> bool {
        if self.complete {
            return false;
        }
        if input.up {
            self.up();
        }
        if input.down {
            self.down();
        }
        if input.left || input.back {
            self.left();
        }
        if input.right {
            self.right();
        }
        if input.confirm || input.start {
            self.confirm();
        }
        self.complete
    }

    fn cycle(&mut self, delta: i32) {
        if self.complete {
            return;
        }
        let count = Self::ALPHABET.len() as i32;
        self.letters[self.cursor] = (self.letters[self.cursor] as i32 + delta).rem_euclid(count) as usize;
    }
```

The machine pre-fills the entry with the last name used and submits the result
as command text:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/screens.rs
            GameScreen::HighScoreEntry => {
                if self.name_entry.handle(input) {
                    self.last_name = self.name_entry.name();
                    self.pending_high_score = false;
                    self.high_score_view_difficulty = self.difficulty;
                    let mut command = ScreenCommand::new(ScreenCommandKind::SubmitHighScore);
                    command.text = self.name_entry.name();
                    self.commands.push(command);
                    self.go(GameScreen::HighScores);
                }
            }
```

**Watch for.**
- `rem_euclid` makes "down from A" wrap to the last character instead of going
  negative.
- Normalise at every boundary (a restored last name, a stored table, a new
  entry) and the rest of the code can assume three valid characters.
