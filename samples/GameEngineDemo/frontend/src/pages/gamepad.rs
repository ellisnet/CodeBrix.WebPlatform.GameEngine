//! The Gamepad page (for a person with a real controller): the live state of every pad, and RUMBLE - through the
//! engine's one call (which answers whether the browser took the call), and straight through the browser's
//! vibration actuator with its promise awaited (which answers what the browser said: "complete", "preempted" or a
//! refusal). It answers "does rumble work in this browser with this controller, with default settings?".

use codebrix_gameengine::input::gamepad::RumbleOutcome;
use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Gamepad, GamepadEffectParameters, GamepadHapticEffectType};

use crate::demo::{use_font, use_page_host, use_ticker};
use crate::games::pads::{self, PadsGame};
use crate::ui::{PageCanvas, PageHead, Row, BUTTON, BUTTON_QUIET, READOUT};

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

/// The page.
#[component]
pub fn GamepadPage() -> Element {
    let host = use_page_host(pads::configuration, PadsGame::default);
    let font = use_font(&host);
    let _ = use_ticker(100.0);
    let mut engine_answer = use_signal(|| "-".to_string());
    let mut browser_answer = use_signal(|| "-".to_string());
    let pads: Vec<(usize, u32, String, bool)> = host.with_engine(|e| e.input.gamepads.connected().map(|p| (p.slot, p.index, p.name.clone(), p.has_rumble)).collect()).unwrap_or_default();
    let started = host.with_engine(|e| e.gamepads_started()).unwrap_or(false);
    let first = pads.first().cloned();
    let h = host.clone();
    rsx! {
        PageHead { title: "Gamepad",
            p { "For a person with a real controller. Click Continue (that one click starts the gamepads and the sound), then press a button on the pad: the browser shows a pad only after one of its buttons is pressed, and only on a secure page (https, or localhost as here). Every button is shown under its .NET name, both sticks and both triggers live." }
            p { "RUMBLE: \"Rumble (engine)\" is the engine's one call - it answers whether the browser took the call. \"Rumble (browser's answer)\" makes the same dual-rumble call straight through the browser and waits for what the browser says. Whether the pad shakes is for you to feel: nothing on this page can tell." }
        }
        PageCanvas { host: host.clone(), font, label: "The gamepad state: click Continue, then press a button on your pad" }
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
            button {
                class: BUTTON_QUIET,
                disabled: first.is_none(),
                onclick: move |_| {
                    let index = first.as_ref().map(|p| p.1).unwrap_or(0);
                    spawn(async move { browser_answer.set(browser_rumble(index).await); });
                },
                "Rumble (browser's answer)"
            }
        }
        p { id: "gamepad-started", class: "mt-2 {READOUT}", "gamepads read: {started}; pads: {pads.len()}" }
        for p in pads.iter() {
            p { class: READOUT, "slot {p.0} (browser index {p.1}): {p.2}; rumble offered: {p.3}" }
        }
        p { id: "gamepad-rumble-engine", class: READOUT, "engine rumble: {engine_answer}" }
        p { id: "gamepad-rumble-browser", class: READOUT, "browser's answer: {browser_answer}" }
    }
}
