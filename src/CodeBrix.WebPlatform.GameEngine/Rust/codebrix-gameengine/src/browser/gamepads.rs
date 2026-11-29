//! [`BrowserGamepads`]: the engine's gamepad seam ([`GamepadSource`]) over the browser's
//! Gamepad API - `navigator.getGamepads()` read once per animation frame (the engine polls only
//! after the start action), and RUMBLE through web-sys's released `GamepadHapticActuator`
//! declarations (`vibrationActuator.playEffect("dual-rumble", ..)`): one call, best effort,
//! answering whether it was ASKED of the browser (`Accepted`: the browser answers later; a refusal
//! then is written to the console once); where the browser has no vibration actuator for the pad
//! it does nothing and answers `NotSupported`.
//!
//! Browsers expose pads only in a secure context (HTTPS or localhost) and only after a button is
//! pressed on the pad. State is read at frame rate: a press shorter than one frame can be missed.

use std::collections::HashMap;

use wasm_bindgen::JsCast;
use web_sys::{Gamepad, GamepadButton, GamepadEffectParameters, GamepadHapticEffectType, GamepadMappingType};

use crate::browser_support::gamepads::{rumble_parameters, snapshot_from_browser};
use crate::input::gamepad::{GamepadSource, RumbleEffect, RumbleOutcome};
use crate::input::gamepad_mapping::RawGamepadSnapshot;
use crate::logging;

/// The browser's pads (see the module documentation).
#[derive(Default)]
pub struct BrowserGamepads {
    pads: HashMap<u32, Gamepad>,
    polls: u64,
}

impl BrowserGamepads {
    /// A source over `navigator.getGamepads()`.
    pub fn new() -> BrowserGamepads {
        BrowserGamepads::default()
    }

    /// How many times the browser was asked (once per animation frame after the start action).
    pub fn polls(&self) -> u64 {
        self.polls
    }
}

fn has_actuator(pad: &Gamepad) -> bool {
    let actuator = pad.vibration_actuator();
    let value: &wasm_bindgen::JsValue = actuator.as_ref();
    !(value.is_undefined() || value.is_null())
}

impl BrowserGamepads {
    /// One pad as the engine's raw snapshot: what [`GamepadSource::poll`] makes of every entry of
    /// `navigator.getGamepads()`. The pad's fields are read BY NAME (`index`, `id`, `mapping`,
    /// `connected`, `timestamp`, `buttons[i].pressed` / `.value`, `axes`, `vibrationActuator`), so
    /// an object of the browser's shape - a test's, made with `JSON.parse` - reads the same as a
    /// real pad; a button entry that is not an object reads as not pressed.
    pub fn snapshot_of(pad: &Gamepad) -> RawGamepadSnapshot {
        snapshot(pad)
    }
}

fn snapshot(pad: &Gamepad) -> RawGamepadSnapshot {
    let buttons: Vec<(bool, f64)> = pad
        .buttons()
        .iter()
        .map(|b| {
            if b.is_object() {
                let b: &GamepadButton = b.unchecked_ref();
                (b.pressed(), b.value())
            } else {
                (false, 0.0)
            }
        })
        .collect();
    let axes: Vec<f64> = pad.axes().iter().map(|a| a.as_f64().unwrap_or(0.0)).collect();
    let mapping = if pad.mapping() == GamepadMappingType::Standard { "standard" } else { "" };
    snapshot_from_browser(pad.index(), &pad.id(), mapping, pad.connected(), pad.timestamp(), &buttons, &axes, has_actuator(pad))
}

impl GamepadSource for BrowserGamepads {
    fn poll(&mut self, out: &mut Vec<RawGamepadSnapshot>) {
        self.polls += 1;
        self.pads.clear();
        let Some(window) = web_sys::window() else { return };
        let list = match window.navigator().get_gamepads() {
            Ok(list) => list,
            Err(_) => {
                logging::warn_once("gamepads-refused", "the browser refused navigator.getGamepads() (pads need a secure context: HTTPS or localhost)");
                return;
            }
        };
        for entry in list.iter() {
            if entry.is_null() || entry.is_undefined() {
                continue;
            }
            if let Ok(pad) = entry.dyn_into::<Gamepad>() {
                out.push(snapshot(&pad));
                self.pads.insert(pad.index(), pad);
            }
        }
    }

    fn rumble(&mut self, index: u32, effect: &RumbleEffect) -> RumbleOutcome {
        let Some(pad) = self.pads.get(&index) else { return RumbleOutcome::NoSuchPad };
        if !has_actuator(pad) {
            logging::warn_once("rumble-unsupported", "this browser gives the pad no vibration actuator: rumble does nothing here");
            return RumbleOutcome::NotSupported;
        }
        let actuator = pad.vibration_actuator();
        match rumble_parameters(effect) {
            Some(p) => {
                let params = GamepadEffectParameters::new();
                params.set_duration(p.duration_ms);
                params.set_strong_magnitude(p.strong_magnitude);
                params.set_weak_magnitude(p.weak_magnitude);
                params.set_start_delay(0);
                let promise = actuator.play_effect_with_params(GamepadHapticEffectType::DualRumble, &params);
                // The answer ("complete" or "preempted") is not needed; a refusal is said once.
                wasm_bindgen_futures::spawn_local(async move {
                    if promise.await.is_err() {
                        logging::warn_once("rumble-refused", "the browser refused a rumble effect (the pad cannot, or the page may not)");
                    }
                });
            }
            None => {
                let promise = actuator.reset();
                wasm_bindgen_futures::spawn_local(async move {
                    let _ = promise.await;
                });
            }
        }
        RumbleOutcome::Accepted
    }
}
