//! The on-screen control prompts, in the glyph set of the last device used: keyboard, gamepad
//! (with the profile's fire and bomb buttons) or the on-screen touch controls.

use brixinvaders_rules::{GamepadProfile, InputDevice};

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

/// The back control.
pub fn back(device: InputDevice) -> &'static str {
    pick(device, "[ESC]", "[B]", "[BACK]")
}

/// The pause control.
pub fn pause(device: InputDevice) -> &'static str {
    pick(device, "[ESC]", "[START]", "[II]")
}

/// The Kenney link control.
pub fn link(device: InputDevice) -> &'static str {
    pick(device, "[K]", "[Y]", "[TAP]")
}

/// The navigation controls.
pub fn navigate(device: InputDevice) -> &'static str {
    pick(device, "[ARROWS]", "[D-PAD]", "[PAD]")
}

/// The move control.
pub fn move_ship(device: InputDevice) -> &'static str {
    pick(device, "[A/D]", "[STICK]", "[STICK]")
}

/// The fire control.
pub fn fire(device: InputDevice, profile: GamepadProfile) -> &'static str {
    match (device, profile) {
        (InputDevice::Gamepad, GamepadProfile::Shoulder) => "[RB]",
        _ => pick(device, "[SPACE]", "[A]", "[FIRE]"),
    }
}

/// The bomb control.
pub fn bomb(device: InputDevice, profile: GamepadProfile) -> &'static str {
    match (device, profile) {
        (InputDevice::Gamepad, GamepadProfile::Shoulder) => "[LB]",
        _ => pick(device, "[SHIFT]", "[B]", "[BOMB]"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prompts_follow_the_device_and_the_profile() {
        assert_eq!(confirm(InputDevice::Keyboard), "[ENTER]");
        assert_eq!(confirm(InputDevice::Gamepad), "[A]");
        assert_eq!(confirm(InputDevice::Touch), "[OK]");
        assert_eq!(fire(InputDevice::Gamepad, GamepadProfile::Classic), "[A]");
        assert_eq!(fire(InputDevice::Gamepad, GamepadProfile::Shoulder), "[RB]");
        assert_eq!(bomb(InputDevice::Gamepad, GamepadProfile::Shoulder), "[LB]");
        assert_eq!(bomb(InputDevice::Keyboard, GamepadProfile::Shoulder), "[SHIFT]");
        assert_eq!(fire(InputDevice::Touch, GamepadProfile::Shoulder), "[FIRE]");
        assert_eq!((back(InputDevice::Gamepad), pause(InputDevice::Gamepad), link(InputDevice::Gamepad)), ("[B]", "[START]", "[Y]"));
        assert_eq!((navigate(InputDevice::Keyboard), move_ship(InputDevice::Keyboard)), ("[ARROWS]", "[A/D]"));
    }
}
