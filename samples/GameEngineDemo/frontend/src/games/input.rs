//! INPUT: the keyboard by PHYSICAL key (W-A-S-D on any layout; the key's name for display), modifiers, auto-repeat
//! and claimed keys; the mouse (position in playfield pixels, buttons, wheel); touch (active contacts) with the tap,
//! swipe and pinch recognisers; ON-SCREEN CONTROLS (a stick and a button, shown when the last device used was
//! touch); gamepads (the W3C standard mapping under the .NET button names); and the ACTION MAP over all of them:
//! "Move" axes from keys, D-pad, sticks and the on-screen stick, "Jump" from Space, a pad's A, the on-screen button
//! and a tap, "Down" with repeat while held, the last device used.

use codebrix_gameengine::draw::{DrawList, RectangleOptions};
use codebrix_gameengine::engine::StartAction;
use codebrix_gameengine::input::actions::{InputActionMap, InputBinding, InputBindingProfile, InputRepeat};
use codebrix_gameengine::input::gamepad::{GamepadButton, GamepadStick, StickDirection};
use codebrix_gameengine::input::gestures::{GestureEvent, SwipeDirection};
use codebrix_gameengine::input::keyboard::{KeyAction, KeyCode};
use codebrix_gameengine::input::mouse::MouseButton;
use codebrix_gameengine::input::virtual_controls::{VirtualButton, VirtualControlsVisibility, VirtualOutput, VirtualStick};
use codebrix_gameengine::math::{Color, Vector2};
use codebrix_gameengine::presentation::RenderResolution;
use codebrix_gameengine::{Engine, EngineConfiguration, FixedUpdateStep, FrameTime, Game};

use super::hud;

/// The playfield.
pub const WIDTH: f32 = 320.0;
/// Its height.
pub const HEIGHT: f32 = 180.0;
/// The on-screen stick's centre and radius.
pub const STICK: (f32, f32, f32) = (38.0, 138.0, 26.0);
/// The on-screen button's centre and radius.
pub const JUMP_BUTTON: (f32, f32, f32) = (284.0, 140.0, 18.0);

/// The engine's configuration: 320 x 180; any click, tap or key starts it.
pub fn configuration() -> EngineConfiguration {
    EngineConfiguration { render_resolution: RenderResolution::Fixed { width: WIDTH as u32, height: HEIGHT as u32 }, clear_color: Color::rgb(14, 22, 30), ..EngineConfiguration::default() }
}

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

/// The game.
pub struct InputGame {
    hud: DrawList,
    /// The action map (read by the page and the self-test).
    pub map: InputActionMap,
    /// The dot the "Move" axes steer.
    pub dot: Vector2,
    /// How often each action was pressed: Jump, Swipe, and how often "Down" TRIGGERED (press + repeats).
    pub jumps: u32,
    /// Swipe-right presses through the action map.
    pub swipe_actions: u32,
    /// Down triggers (press and repeats).
    pub down_triggers: u32,
    /// The last key: physical code and the key's name.
    pub last_key: Option<(String, String)>,
    /// The modifiers held at the last key press.
    pub last_modifiers: String,
    /// The wheel's total (CSS pixels).
    pub wheel: Vector2,
    /// The last gesture, as text.
    pub last_gesture: String,
    /// The largest pinch scale seen.
    pub pinch_scale: f32,
    /// Contacts that began and ended (as the engine's touch state reported them).
    pub touches_began: u32,
    /// Contacts that ended.
    pub touches_ended: u32,
    /// The start action.
    pub started: Option<StartAction>,
}

impl Default for InputGame {
    fn default() -> Self {
        let mut map = InputActionMap::new(profile());
        map.set_repeat("Down", InputRepeat::new(0.3, 0.1));
        InputGame { hud: DrawList::new(), map, dot: Vector2::new(WIDTH / 2.0, 70.0), jumps: 0, swipe_actions: 0, down_triggers: 0, last_key: None, last_modifiers: String::new(), wheel: Vector2::ZERO, last_gesture: "-".to_string(), pinch_scale: 1.0, touches_began: 0, touches_ended: 0, started: None }
    }
}

impl Game for InputGame {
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
        // Keys the game uses do not scroll the page while the canvas has the focus.
        for k in [KeyCode::Space, KeyCode::ArrowUp, KeyCode::ArrowDown, KeyCode::ArrowLeft, KeyCode::ArrowRight] {
            engine.input.keyboard.claim_key(k);
        }
    }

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
        for e in engine.input.keyboard.key_events() {
            if e.action == KeyAction::Pressed {
                self.last_key = Some((e.code.code().to_string(), e.key.clone()));
                let m = e.modifiers;
                self.last_modifiers = [("Shift", m.shift), ("Ctrl", m.ctrl), ("Alt", m.alt), ("Meta", m.meta)].iter().filter(|(_, on)| *on).map(|(n, _)| *n).collect::<Vec<_>>().join("+");
            }
        }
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
    }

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
        if engine.input.virtual_controls.is_visible(engine.input.last_device_used()) {
            engine.input.virtual_controls.draw(l);
        }
        let snapshot = l.publish();
        engine.submit(10, snapshot);
    }
}
