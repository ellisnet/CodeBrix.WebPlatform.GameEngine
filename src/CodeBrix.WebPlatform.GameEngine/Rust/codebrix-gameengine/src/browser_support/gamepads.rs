//! The browser's gamepads as plain numbers: what `navigator.getGamepads()` reports, turned into
//! the engine's [`RawGamepadSnapshot`] (the standard mapping itself is the engine's
//! [`crate::input::gamepad_mapping::GamepadLayout::standard`]), and a rumble request turned into
//! the numbers of the browser's `dual-rumble` effect.

use crate::input::gamepad::RumbleEffect;
use crate::input::gamepad_mapping::{RawButton, RawGamepadSnapshot, RawMapping};

/// The most buttons and axes read from one pad (a browser reports about 17 buttons and 4 axes
/// for a standard pad; anything beyond this is ignored).
pub const MAX_RAW_BUTTONS: usize = 64;

/// The most axes read from one pad.
pub const MAX_RAW_AXES: usize = 16;

/// A finite number in `min..=max`, NaN and infinities as 0.
fn sane(value: f64, min: f64, max: f64) -> f64 {
    if value.is_finite() {
        value.clamp(min, max)
    } else {
        0.0
    }
}

/// The mapping a browser names: `"standard"` (any case) or anything else.
pub fn mapping_of(name: &str) -> RawMapping {
    if name.trim().eq_ignore_ascii_case("standard") {
        RawMapping::Standard
    } else {
        RawMapping::Unknown
    }
}

/// One pad as the browser reports it: its index, id, mapping name, connection, timestamp
/// (milliseconds), buttons as `(pressed, value)` and axes, and whether it has a vibration
/// actuator. Values are made safe: button values 0..1 (a pressed button with no analog value
/// reads 1), axes -1..1, NaN as 0; at most [`MAX_RAW_BUTTONS`] buttons and [`MAX_RAW_AXES`] axes.
#[allow(clippy::too_many_arguments)]
pub fn snapshot_from_browser(index: u32, id: &str, mapping: &str, connected: bool, timestamp: f64, buttons: &[(bool, f64)], axes: &[f64], has_rumble: bool) -> RawGamepadSnapshot {
    let buttons = buttons
        .iter()
        .take(MAX_RAW_BUTTONS)
        .map(|&(pressed, value)| {
            let value = sane(value, 0.0, 1.0);
            RawButton { pressed, value: if pressed && value == 0.0 { 1.0 } else { value } }
        })
        .collect();
    let axes = axes.iter().take(MAX_RAW_AXES).map(|&a| sane(a, -1.0, 1.0)).collect();
    RawGamepadSnapshot {
        index,
        id: id.trim().to_string(),
        mapping: mapping_of(mapping),
        connected,
        timestamp: sane(timestamp, 0.0, f64::MAX),
        buttons,
        axes,
        has_rumble,
    }
}

/// The numbers of the browser's `dual-rumble` effect (`GamepadEffectParameters`): duration in
/// milliseconds, the strong (low-frequency) and the weak (high-frequency) motor's magnitude.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RumbleParameters {
    /// How long, in milliseconds (whole).
    pub duration_ms: u32,
    /// The strong motor, 0..1.
    pub strong_magnitude: f64,
    /// The weak motor, 0..1.
    pub weak_magnitude: f64,
}

/// The effect's parameters, or `None` for a request that asks for nothing (no duration, or
/// both motors at 0: the browser is asked to STOP rumbling instead - `reset()`).
pub fn rumble_parameters(effect: &RumbleEffect) -> Option<RumbleParameters> {
    let effect = RumbleEffect::new(effect.low_frequency, effect.high_frequency, effect.duration_seconds);
    let duration_ms = (effect.duration_seconds * 1000.0).round() as u32;
    if duration_ms == 0 || (effect.low_frequency <= 0.0 && effect.high_frequency <= 0.0) {
        return None;
    }
    Some(RumbleParameters { duration_ms, strong_magnitude: effect.low_frequency as f64, weak_magnitude: effect.high_frequency as f64 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::gamepad::{GamepadButton, Gamepads, SimulatedGamepadSource, MAX_RUMBLE_SECONDS};

    #[test]
    fn a_browser_pad_becomes_a_safe_snapshot() {
        let s = snapshot_from_browser(2, " Xbox Wireless Controller ", "standard", true, 1234.5, &[(true, 0.0), (false, 0.25), (false, f64::NAN), (true, 7.0)], &[0.5, -2.0, f64::INFINITY], true);
        assert_eq!(s.index, 2);
        assert_eq!(s.id, "Xbox Wireless Controller");
        assert_eq!(s.mapping, RawMapping::Standard);
        assert_eq!(s.buttons, vec![RawButton { pressed: true, value: 1.0 }, RawButton { pressed: false, value: 0.25 }, RawButton { pressed: false, value: 0.0 }, RawButton { pressed: true, value: 1.0 }]);
        assert_eq!(s.axes, vec![0.5, -1.0, 0.0]);
        assert!(s.has_rumble && s.connected);
        assert_eq!(s.timestamp, 1234.5);
    }

    #[test]
    fn only_the_standard_name_is_standard_and_huge_pads_are_cut() {
        assert_eq!(mapping_of("Standard"), RawMapping::Standard);
        assert_eq!(mapping_of(""), RawMapping::Unknown);
        assert_eq!(mapping_of("xr-standard"), RawMapping::Unknown);
        let s = snapshot_from_browser(0, "x", "", true, f64::NAN, &vec![(false, 0.0); 200], &vec![0.0; 200], false);
        assert_eq!((s.buttons.len(), s.axes.len(), s.timestamp), (MAX_RAW_BUTTONS, MAX_RAW_AXES, 0.0));
    }

    #[test]
    fn a_standard_browser_pad_reads_as_named_buttons_through_the_engine() {
        // The browser's standard order: 0 A, 12 D-pad up, 16 Guide; axis 1 is the left stick's y (down positive).
        let mut buttons = vec![(false, 0.0); 17];
        buttons[0] = (true, 1.0);
        buttons[12] = (true, 1.0);
        let pad = snapshot_from_browser(0, "pad", "standard", true, 1.0, &buttons, &[0.0, -1.0, 0.0, 0.0], false);
        let mut source = SimulatedGamepadSource { pads: vec![pad], ..SimulatedGamepadSource::default() };
        let mut pads = Gamepads::new();
        pads.update(&mut source);
        let state = pads.pad(0).expect("slot 0");
        assert!(state.is_down(GamepadButton::A) && state.is_down(GamepadButton::DPadUp) && !state.is_down(GamepadButton::B));
        assert!(state.left_stick.y > 0.99, "up is positive in the engine: {}", state.left_stick.y);
    }

    #[test]
    fn rumble_becomes_dual_rumble_numbers_or_a_stop() {
        let p = rumble_parameters(&RumbleEffect::new(0.8, 0.3, 0.25)).unwrap();
        assert_eq!(p.duration_ms, 250);
        assert!((p.strong_magnitude - 0.8).abs() < 1e-6 && (p.weak_magnitude - 0.3).abs() < 1e-6);
        assert_eq!(rumble_parameters(&RumbleEffect::new(1.0, 1.0, 0.0)), None);
        assert_eq!(rumble_parameters(&RumbleEffect::new(0.0, 0.0, 1.0)), None);
        let capped = rumble_parameters(&RumbleEffect { low_frequency: 2.0, high_frequency: -1.0, duration_seconds: 60.0 }).unwrap();
        assert_eq!((capped.duration_ms, capped.strong_magnitude, capped.weak_magnitude), ((MAX_RUMBLE_SECONDS * 1000.0) as u32, 1.0, 0.0));
    }
}
