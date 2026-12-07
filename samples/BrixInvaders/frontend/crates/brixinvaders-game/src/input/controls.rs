//! The game's controls over the engine's [`InputActionMap`]: its action names, the two binding
//! profiles (Classic and Shoulder), the numbers of its feel (dead zone, menu repeat timing, stick
//! thresholds), and the reads that turn one step of the map into the rules' [`GameInput`] and
//! [`MenuInput`]. The map itself latches short taps, repeats held menu directions, reads the
//! stick as a direction, remembers the last device and claims the keys.
//!
//! Keys are PHYSICAL positions (A / D are the keys there on any layout). The on-screen touch
//! controls ([`super::touch`]) are bound to the same actions by their button ids, in both
//! profiles.

use brixinvaders_rules::{GameInput, GamepadProfile, InputDevice, MenuInput};
use codebrix_gameengine::input::actions::{InputActionMap, InputBinding, InputBindingProfile, InputRepeat};
use codebrix_gameengine::input::gamepad::{GamepadButton, GamepadStick, StickDirection};
use codebrix_gameengine::input::keyboard::KeyCode;
use codebrix_gameengine::input::InputDeviceKind;

use super::touch;

/// Move left in play (A, Left, D-pad left; the left stick is added by [`read_play`]).
pub const MOVE_LEFT: &str = "MoveLeft";
/// Move right in play (D, Right, D-pad right).
pub const MOVE_RIGHT: &str = "MoveRight";
/// Fire (Space; A, or the right shoulder in the Shoulder profile).
pub const FIRE: &str = "Fire";
/// Drop a bomb (either Shift; B, or the left shoulder in the Shoulder profile).
pub const BOMB: &str = "Bomb";
/// Menu up (Up, D-pad up, left stick up); repeats while held.
pub const MENU_UP: &str = "MenuUp";
/// Menu down; repeats while held.
pub const MENU_DOWN: &str = "MenuDown";
/// Menu left; repeats while held.
pub const MENU_LEFT: &str = "MenuLeft";
/// Menu right; repeats while held.
pub const MENU_RIGHT: &str = "MenuRight";
/// Menu confirm (Enter, A).
pub const CONFIRM: &str = "Confirm";
/// Menu back (Escape, B).
pub const BACK: &str = "Back";
/// Pause (Escape; a hidden page presses it too).
pub const PAUSE: &str = "Pause";
/// The gamepad Start button.
pub const START: &str = "Start";
/// Open the Kenney link on the cards (K, Y).
pub const KENNEY_LINK: &str = "KenneyLink";
/// Every other watched key and button: it counts as input (it wakes the title from attract).
pub const OTHER: &str = "Other";

/// Seconds from a menu-direction press to its first repeat while held.
pub const REPEAT_DELAY: f64 = 0.35;
/// Seconds between menu-direction repeats while held (menus).
pub const REPEAT_INTERVAL: f64 = 0.1;
/// Seconds between repeats on the high-score name entry (a little slower, so letters read).
pub const NAME_ENTRY_REPEAT_INTERVAL: f64 = 0.12;
/// The left-stick dead zone for movement.
pub const DEAD_ZONE: f32 = 0.15;
/// How far the stick must be pushed to count as a menu direction.
pub const STICK_MENU_THRESHOLD: f32 = 0.5;
/// How far the stick must come back before a menu direction counts as released.
pub const STICK_MENU_RELEASE: f32 = 0.3;
/// Seconds after a stick release during which that axis cannot act again (spring-back).
pub const STICK_SETTLE_SECONDS: f64 = 0.08;

const MENU_DIRECTIONS: [&str; 4] = [MENU_UP, MENU_DOWN, MENU_LEFT, MENU_RIGHT];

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

/// The binding profile of a settings choice.
pub fn profile_for(profile: GamepadProfile) -> InputBindingProfile {
    match profile {
        GamepadProfile::Classic => classic(),
        GamepadProfile::Shoulder => shoulder(),
    }
}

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

/// The engine's device kind of the rules'.
pub fn kind_of(device: InputDevice) -> InputDeviceKind {
    match device {
        InputDevice::Keyboard => InputDeviceKind::KeyboardMouse,
        InputDevice::Gamepad => InputDeviceKind::Gamepad,
        InputDevice::Touch => InputDeviceKind::Touch,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use codebrix_gameengine::input::gamepad::SimulatedGamepadSource;
    use codebrix_gameengine::input::gamepad_mapping::{RawButton, RawGamepadSnapshot};
    use codebrix_gameengine::input::{Input, InputEvent};
    use codebrix_gameengine::presentation::{Presentation, RenderResolution};

    const FRAME: f64 = 1.0 / 60.0;

    /// A keyboard and one standard gamepad, driving a map with the game's bindings.
    struct Devices {
        input: Input,
        presentation: Presentation,
        pads: SimulatedGamepadSource,
        held: Vec<KeyCode>,
    }

    impl Devices {
        fn new() -> Devices {
            let mut presentation = Presentation::new(RenderResolution::Fixed { width: 1280, height: 720 });
            presentation.update_canvas(1280.0, 720.0, 1.0);
            let mut pads = SimulatedGamepadSource::default();
            pads.pads.push(RawGamepadSnapshot::standard(0, "fake pad"));
            Devices { input: Input::new(), presentation, pads, held: Vec::new() }
        }

        fn keys(&mut self, keys: &[KeyCode]) {
            for code in self.held.clone() {
                if !keys.contains(&code) {
                    self.input.handle_event(&InputEvent::key_up(code), &self.presentation);
                }
            }
            for code in keys {
                if !self.held.contains(code) {
                    self.input.handle_event(&InputEvent::key_down(*code), &self.presentation);
                }
            }
            self.held = keys.to_vec();
        }

        fn pad(&mut self, buttons: &[usize], stick_x: f64, stick_up: f64) {
            let pad = &mut self.pads.pads[0];
            for (i, b) in pad.buttons.iter_mut().enumerate() {
                *b = RawButton::digital(buttons.contains(&i));
            }
            pad.axes[0] = stick_x;
            pad.axes[1] = -stick_up;
            pad.timestamp += 1.0;
        }

        fn none(&mut self) {
            self.keys(&[]);
            self.pad(&[], 0.0, 0.0);
        }

        fn update(&mut self, map: &mut InputActionMap) {
            self.input.poll_gamepads(&mut self.pads);
            map.update(&mut self.input, FRAME);
        }
    }

    fn started(profile: GamepadProfile) -> (Devices, InputActionMap) {
        let mut devices = Devices::new();
        let mut map = new_map(profile);
        devices.update(&mut map);
        (devices, map)
    }

    const A: usize = 0;
    const B: usize = 1;
    const Y: usize = 3;
    const LB: usize = 4;
    const RB: usize = 5;
    const START_BUTTON: usize = 9;

    #[test]
    fn the_keyboard_moves_the_ship() {
        for (code, expected) in [(KeyCode::ArrowLeft, -1.0), (KeyCode::KeyA, -1.0), (KeyCode::ArrowRight, 1.0), (KeyCode::KeyD, 1.0)] {
            let (mut devices, mut map) = started(GamepadProfile::Classic);
            devices.keys(&[code]);
            devices.update(&mut map);
            assert_eq!(read_play(&map).move_axis(), expected, "{code:?}");
        }
    }

    #[test]
    fn the_stick_moves_the_ship_outside_the_dead_zone() {
        for (x, expected) in [(0.1, 0.0), (0.5, 0.5), (-1.0, -1.0)] {
            let (mut devices, mut map) = started(GamepadProfile::Classic);
            devices.pad(&[], x, 0.0);
            devices.update(&mut map);
            assert!((read_play(&map).move_axis() - expected).abs() < 1e-6, "{x}");
        }
    }

    #[test]
    fn each_profile_fires_and_bombs_with_its_own_buttons() {
        for (profile, fire, bomb) in [(GamepadProfile::Classic, A, B), (GamepadProfile::Shoulder, RB, LB)] {
            let (mut devices, mut map) = started(profile);
            devices.pad(&[fire, bomb], 0.0, 0.0);
            devices.update(&mut map);
            let play = read_play(&map);
            assert!(play.fire() && play.bomb(), "{profile:?}");
        }
    }

    #[test]
    fn the_shoulder_profile_leaves_a_and_b_to_confirm_and_back() {
        let (mut devices, mut map) = started(GamepadProfile::Shoulder);
        devices.pad(&[A, B], 0.0, 0.0);
        devices.update(&mut map);
        let menu = read_menu(&map, false);
        assert!(!read_play(&map).has_any_input());
        assert!(menu.confirm && menu.back);
    }

    #[test]
    fn the_keyboard_fires_and_bombs() {
        for (code, fire, bomb) in [(KeyCode::Space, true, false), (KeyCode::ShiftLeft, false, true), (KeyCode::ShiftRight, false, true)] {
            let (mut devices, mut map) = started(GamepadProfile::Classic);
            devices.keys(&[code]);
            devices.update(&mut map);
            assert_eq!((read_play(&map).fire(), read_play(&map).bomb()), (fire, bomb), "{code:?}");
        }
    }

    #[test]
    fn keys_map_to_menu_actions() {
        for (code, confirm, back, pause, link) in
            [(KeyCode::Enter, true, false, false, false), (KeyCode::Escape, false, true, true, false), (KeyCode::KeyK, false, false, false, true)]
        {
            let (mut devices, mut map) = started(GamepadProfile::Classic);
            devices.keys(&[code]);
            devices.update(&mut map);
            let menu = read_menu(&map, false);
            assert_eq!((menu.confirm, menu.back, menu.pause, menu.kenney_link), (confirm, back, pause, link), "{code:?}");
        }
    }

    #[test]
    fn gamepad_buttons_map_to_menu_actions() {
        for (b, confirm, back, start, link) in
            [(A, true, false, false, false), (B, false, true, false, false), (START_BUTTON, false, false, true, false), (Y, false, false, false, true)]
        {
            let (mut devices, mut map) = started(GamepadProfile::Classic);
            devices.pad(&[b], 0.0, 0.0);
            devices.update(&mut map);
            let menu = read_menu(&map, false);
            assert_eq!((menu.confirm, menu.back, menu.start, menu.kenney_link), (confirm, back, start, link), "button {b}");
            assert!(!menu.pause);
        }
    }

    #[test]
    fn other_watched_keys_and_a_click_count_as_input_without_a_menu_action() {
        let (mut devices, mut map) = started(GamepadProfile::Classic);
        devices.keys(&[KeyCode::KeyW]);
        devices.update(&mut map);
        let key = read_menu(&map, false);
        devices.none();
        devices.update(&mut map);
        let click = read_menu(&map, true);
        assert!(key.has_any_input() && !key.confirm);
        assert!(click.has_any_input());
    }

    #[test]
    fn a_tap_shorter_than_a_step_still_fires_and_confirms() {
        let (mut devices, mut map) = started(GamepadProfile::Classic);
        devices.keys(&[KeyCode::Space, KeyCode::Enter]);
        devices.none();
        devices.update(&mut map);
        assert!(read_play(&map).fire());
        assert!(read_menu(&map, false).confirm);
    }

    #[test]
    fn menu_directions_repeat_after_the_delay_slower_on_the_name_entry() {
        let hold = |interval: f64| {
            let (mut devices, mut map) = started(GamepadProfile::Classic);
            set_menu_repeat(&mut map, interval);
            devices.keys(&[KeyCode::ArrowDown]);
            let mut count = 0;
            let mut t = 0.0;
            while t < REPEAT_DELAY + 1.2 {
                devices.update(&mut map);
                count += usize::from(read_menu(&map, false).down);
                t += FRAME;
            }
            count
        };
        let menus = hold(REPEAT_INTERVAL);
        let names = hold(NAME_ENTRY_REPEAT_INTERVAL);
        assert!((12..=14).contains(&menus), "{menus}");
        assert!((10..=12).contains(&names), "{names}");
    }

    #[test]
    fn the_last_device_follows_the_device_that_pressed_last() {
        let (mut devices, mut map) = started(GamepadProfile::Classic);
        devices.pad(&[A], 0.0, 0.0);
        devices.update(&mut map);
        let after_pad = map.last_device();
        devices.keys(&[KeyCode::Space]);
        devices.update(&mut map);
        assert_eq!(after_pad, InputDeviceKind::Gamepad);
        assert_eq!(map.last_device(), InputDeviceKind::KeyboardMouse);
        assert_eq!(device_of(map.last_device()), InputDevice::Keyboard);
        assert_eq!(kind_of(InputDevice::Touch), InputDeviceKind::Touch);
    }

    #[test]
    fn the_stick_navigates_menus_with_its_thresholds() {
        let (mut devices, mut map) = started(GamepadProfile::Classic);
        devices.pad(&[], 0.0, 0.4);
        devices.update(&mut map);
        assert!(!read_menu(&map, false).up, "under the press threshold");
        devices.pad(&[], 0.0, 0.8);
        devices.update(&mut map);
        assert!(read_menu(&map, false).up);
    }
}
