//! Gamepad mapping as DATA: the raw state a browser reports ([`RawGamepadSnapshot`]), and the
//! table that names its buttons and axes ([`GamepadLayout`]), with the W3C "standard" mapping
//! ([`GamepadLayout::standard`]).
//!
//! A pad the browser maps to the standard layout gets the standard table. A pad it does not map
//! is exposed RAW and flagged (no named buttons) unless the game's remap hook gives it a layout
//! (see [`crate::input::gamepad::Gamepads::set_remap_hook`]). There is no database of pads.

use super::gamepad::{GamepadButton, GamepadButtons};

/// Whether the browser mapped the pad to its "standard" layout.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RawMapping {
    /// `gamepad.mapping == "standard"`.
    Standard,
    /// Anything else (the empty string).
    #[default]
    Unknown,
}

/// One raw button.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RawButton {
    /// Whether the browser says it is pressed.
    pub pressed: bool,
    /// Its analog value, 0..1.
    pub value: f64,
}

impl RawButton {
    /// A digital button.
    pub fn digital(pressed: bool) -> RawButton {
        RawButton { pressed, value: if pressed { 1.0 } else { 0.0 } }
    }
}

/// One pad as the browser reports it in one frame (`navigator.getGamepads()[index]`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RawGamepadSnapshot {
    /// The browser's index for the pad (stable while it stays connected).
    pub index: u32,
    /// The browser's id string (names the device; differs by browser).
    pub id: String,
    /// The mapping the browser applied.
    pub mapping: RawMapping,
    /// Whether it is connected.
    pub connected: bool,
    /// The browser's timestamp of its last change (milliseconds).
    pub timestamp: f64,
    /// The buttons.
    pub buttons: Vec<RawButton>,
    /// The axes, -1..1 (the browser's y axes point DOWN).
    pub axes: Vec<f64>,
    /// Whether the pad has a vibration actuator the browser exposes.
    pub has_rumble: bool,
}

impl RawGamepadSnapshot {
    /// What the remap hook is shown of a pad.
    pub fn info(&self) -> RawGamepadInfo {
        RawGamepadInfo {
            index: self.index,
            id: self.id.clone(),
            mapping: self.mapping,
            button_count: self.buttons.len(),
            axis_count: self.axes.len(),
            has_rumble: self.has_rumble,
        }
    }

    /// A standard-mapped pad with every button up and the sticks centred (for tests and the
    /// simulated source).
    pub fn standard(index: u32, id: &str) -> RawGamepadSnapshot {
        RawGamepadSnapshot {
            index,
            id: id.to_string(),
            mapping: RawMapping::Standard,
            connected: true,
            timestamp: 0.0,
            buttons: vec![RawButton::default(); 17],
            axes: vec![0.0; 4],
            has_rumble: true,
        }
    }
}

/// What the remap hook is told about a newly connected pad.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawGamepadInfo {
    /// The browser's index.
    pub index: u32,
    /// The browser's id string.
    pub id: String,
    /// The mapping the browser applied.
    pub mapping: RawMapping,
    /// How many buttons it reports.
    pub button_count: usize,
    /// How many axes it reports.
    pub axis_count: usize,
    /// Whether it can rumble.
    pub has_rumble: bool,
}

/// Where a stick axis comes from.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum AxisSource {
    /// Nothing (always 0).
    #[default]
    None,
    /// A raw axis; `invert` flips its sign.
    Axis {
        /// The raw axis index.
        index: usize,
        /// Whether to flip the sign.
        invert: bool,
    },
    /// Two raw buttons (negative and positive).
    Buttons {
        /// The button for -1.
        negative: usize,
        /// The button for +1.
        positive: usize,
    },
}

/// Where a trigger comes from.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum TriggerSource {
    /// Nothing (always 0).
    #[default]
    None,
    /// A raw button's analog value.
    Button(usize),
    /// A raw axis; `full_range` when it runs -1 (released) .. 1 (pulled) instead of 0 .. 1.
    Axis {
        /// The raw axis index.
        index: usize,
        /// Whether the axis rests at -1.
        full_range: bool,
    },
}

/// The table that names a pad's raw buttons and axes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GamepadLayout {
    /// Raw button index -> named button.
    pub buttons: Vec<(usize, GamepadButton)>,
    /// The left stick's x (+1 right).
    pub left_x: AxisSource,
    /// The left stick's y, AFTER the source's inversion: +1 UP (the .NET convention).
    pub left_y: AxisSource,
    /// The right stick's x.
    pub right_x: AxisSource,
    /// The right stick's y (+1 up).
    pub right_y: AxisSource,
    /// The left trigger (0..1).
    pub left_trigger: TriggerSource,
    /// The right trigger (0..1).
    pub right_trigger: TriggerSource,
    /// A raw axis carrying the D-pad as one "hat" value (-1 up, then clockwise in steps of 2/7;
    /// outside -1..1 = centred), as some browsers report pads they do not map.
    pub dpad_hat_axis: Option<usize>,
    /// The analog value at which a button whose `pressed` flag is false counts as pressed.
    pub button_threshold: f64,
}

impl GamepadLayout {
    /// The W3C "standard" mapping, named with the .NET button names: buttons 0 A, 1 B, 2 X, 3 Y,
    /// 4 LeftShoulder, 5 RightShoulder, 6 left trigger, 7 right trigger, 8 Back, 9 Start,
    /// 10 LeftStick, 11 RightStick, 12 DPadUp, 13 DPadDown, 14 DPadLeft, 15 DPadRight, 16 Guide;
    /// axes 0 / 1 the left stick, 2 / 3 the right stick (the browser's y points down, so it is
    /// inverted to +1 up).
    pub fn standard() -> GamepadLayout {
        GamepadLayout {
            buttons: vec![
                (0, GamepadButton::A),
                (1, GamepadButton::B),
                (2, GamepadButton::X),
                (3, GamepadButton::Y),
                (4, GamepadButton::LeftShoulder),
                (5, GamepadButton::RightShoulder),
                (8, GamepadButton::Back),
                (9, GamepadButton::Start),
                (10, GamepadButton::LeftStick),
                (11, GamepadButton::RightStick),
                (12, GamepadButton::DPadUp),
                (13, GamepadButton::DPadDown),
                (14, GamepadButton::DPadLeft),
                (15, GamepadButton::DPadRight),
                (16, GamepadButton::Guide),
            ],
            left_x: AxisSource::Axis { index: 0, invert: false },
            left_y: AxisSource::Axis { index: 1, invert: true },
            right_x: AxisSource::Axis { index: 2, invert: false },
            right_y: AxisSource::Axis { index: 3, invert: true },
            left_trigger: TriggerSource::Button(6),
            right_trigger: TriggerSource::Button(7),
            dpad_hat_axis: None,
            button_threshold: 0.5,
        }
    }

    /// Reads a snapshot through the table. Missing raw buttons and axes read as released and 0;
    /// values that are not numbers read as 0; everything is clamped to its range.
    pub fn apply(&self, raw: &RawGamepadSnapshot) -> MappedGamepad {
        let mut buttons = GamepadButtons::NONE;
        for (index, button) in &self.buttons {
            if let Some(b) = raw.buttons.get(*index) {
                if b.pressed || finite(b.value) >= self.button_threshold {
                    buttons.insert(*button);
                }
            }
        }
        if let Some(hat) = self.dpad_hat_axis.and_then(|i| raw.axes.get(i)).copied() {
            buttons = buttons.union(hat_buttons(hat));
        }
        MappedGamepad {
            buttons,
            left: (self.axis(raw, self.left_x), self.axis(raw, self.left_y)),
            right: (self.axis(raw, self.right_x), self.axis(raw, self.right_y)),
            left_trigger: self.trigger(raw, self.left_trigger),
            right_trigger: self.trigger(raw, self.right_trigger),
        }
    }

    fn pressed(&self, raw: &RawGamepadSnapshot, index: usize) -> bool {
        raw.buttons.get(index).map(|b| b.pressed || finite(b.value) >= self.button_threshold).unwrap_or(false)
    }

    fn axis(&self, raw: &RawGamepadSnapshot, source: AxisSource) -> f32 {
        let value = match source {
            AxisSource::None => 0.0,
            AxisSource::Axis { index, invert } => {
                let v = raw.axes.get(index).copied().map(finite).unwrap_or(0.0);
                if invert {
                    -v
                } else {
                    v
                }
            }
            AxisSource::Buttons { negative, positive } => {
                (self.pressed(raw, positive) as i32 - self.pressed(raw, negative) as i32) as f64
            }
        };
        value.clamp(-1.0, 1.0) as f32
    }

    fn trigger(&self, raw: &RawGamepadSnapshot, source: TriggerSource) -> f32 {
        let value = match source {
            TriggerSource::None => 0.0,
            TriggerSource::Button(index) => raw.buttons.get(index).map(|b| finite(b.value)).unwrap_or(0.0),
            TriggerSource::Axis { index, full_range } => {
                let v = raw.axes.get(index).copied().map(finite).unwrap_or(if full_range { -1.0 } else { 0.0 });
                if full_range {
                    (v + 1.0) / 2.0
                } else {
                    v
                }
            }
        };
        value.clamp(0.0, 1.0) as f32
    }
}

/// A pad read through its layout.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MappedGamepad {
    /// The named buttons held.
    pub buttons: GamepadButtons,
    /// The left stick (x right, y UP).
    pub left: (f32, f32),
    /// The right stick (x right, y UP).
    pub right: (f32, f32),
    /// The left trigger, 0..1.
    pub left_trigger: f32,
    /// The right trigger, 0..1.
    pub right_trigger: f32,
}

fn finite(value: f64) -> f64 {
    if value.is_finite() {
        value
    } else {
        0.0
    }
}

fn hat_buttons(value: f64) -> GamepadButtons {
    if !value.is_finite() || !(-1.001..=1.001).contains(&value) {
        return GamepadButtons::NONE;
    }
    // -1 = up, then clockwise in steps of 2/7: up, up-right, right, down-right, down, down-left,
    // left, up-left.
    let step = ((value + 1.0) / (2.0 / 7.0)).round() as i32;
    let mut b = GamepadButtons::NONE;
    let (up, right, down, left) = match step {
        0 => (true, false, false, false),
        1 => (true, true, false, false),
        2 => (false, true, false, false),
        3 => (false, true, true, false),
        4 => (false, false, true, false),
        5 => (false, false, true, true),
        6 => (false, false, false, true),
        7 => (true, false, false, true),
        _ => (false, false, false, false),
    };
    if up {
        b.insert(GamepadButton::DPadUp);
    }
    if right {
        b.insert(GamepadButton::DPadRight);
    }
    if down {
        b.insert(GamepadButton::DPadDown);
    }
    if left {
        b.insert(GamepadButton::DPadLeft);
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_standard_table_names_buttons_and_inverts_y() {
        let mut raw = RawGamepadSnapshot::standard(0, "pad");
        raw.buttons[0] = RawButton::digital(true);
        raw.buttons[16] = RawButton::digital(true);
        raw.buttons[12] = RawButton::digital(true);
        raw.buttons[7] = RawButton { pressed: true, value: 0.75 };
        raw.axes = vec![0.5, -1.0, 0.0, 0.25];
        let mapped = GamepadLayout::standard().apply(&raw);
        assert!(mapped.buttons.contains(GamepadButton::A));
        assert!(mapped.buttons.contains(GamepadButton::Guide));
        assert!(mapped.buttons.contains(GamepadButton::DPadUp));
        assert!(!mapped.buttons.contains(GamepadButton::B));
        assert_eq!(mapped.left, (0.5, 1.0), "stick pushed up reads +1");
        assert_eq!(mapped.right, (0.0, -0.25));
        assert_eq!(mapped.right_trigger, 0.75);
        assert_eq!(mapped.left_trigger, 0.0);
    }

    #[test]
    fn short_or_bad_data_reads_as_released() {
        let raw = RawGamepadSnapshot {
            buttons: vec![RawButton { pressed: false, value: f64::NAN }],
            axes: vec![f64::INFINITY, 3.0],
            ..RawGamepadSnapshot::default()
        };
        let mapped = GamepadLayout::standard().apply(&raw);
        assert!(mapped.buttons.is_empty());
        assert_eq!(mapped.left, (0.0, -1.0));
        assert_eq!(mapped.right, (0.0, 0.0));
    }

    #[test]
    fn analog_values_past_the_threshold_count_as_pressed() {
        let mut raw = RawGamepadSnapshot::standard(0, "pad");
        raw.buttons[1] = RawButton { pressed: false, value: 0.6 };
        assert!(GamepadLayout::standard().apply(&raw).buttons.contains(GamepadButton::B));
    }

    #[test]
    fn a_custom_layout_with_buttons_axes_and_a_hat() {
        let layout = GamepadLayout {
            buttons: vec![(3, GamepadButton::Start)],
            left_x: AxisSource::Buttons { negative: 0, positive: 1 },
            left_y: AxisSource::Axis { index: 0, invert: false },
            left_trigger: TriggerSource::Axis { index: 1, full_range: true },
            right_trigger: TriggerSource::Axis { index: 1, full_range: false },
            dpad_hat_axis: Some(2),
            button_threshold: 0.5,
            ..GamepadLayout::default()
        };
        let raw = RawGamepadSnapshot {
            buttons: vec![RawButton::digital(false), RawButton::digital(true), RawButton::default(), RawButton::digital(true)],
            axes: vec![0.3, 0.0, 3.0 / 7.0],
            ..RawGamepadSnapshot::default()
        };
        let mapped = layout.apply(&raw);
        assert_eq!(mapped.left.0, 1.0);
        assert!((mapped.left.1 - 0.3).abs() < 1e-6);
        assert_eq!(mapped.left_trigger, 0.5);
        assert_eq!(mapped.right_trigger, 0.0);
        assert!(mapped.buttons.contains(GamepadButton::Start));
        assert!(mapped.buttons.contains(GamepadButton::DPadDown) && mapped.buttons.contains(GamepadButton::DPadLeft));
        assert_eq!(hat_buttons(-1.0), {
            let mut b = GamepadButtons::NONE;
            b.insert(GamepadButton::DPadUp);
            b
        });
        assert!(hat_buttons(1.2857).is_empty());
        assert!(hat_buttons(f64::NAN).is_empty());
        assert_eq!(raw.info().button_count, 4);
    }
}
