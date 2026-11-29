//! Input: every check is REAL input through the driver (keys, mouse, wheel, touch), except the gamepad: headless
//! Chrome has no pad, so the engine's SIMULATED gamepad source is put at the state-reading seam (the engine reads it
//! exactly as it reads `navigator.getGamepads()` - the plan's section 8) and the rest of the path - the standard
//! mapping, the .NET names, sticks, triggers, the action map, the last device, rumble - is the engine's own.

use std::cell::RefCell;
use std::rc::Rc;

use codebrix_gameengine::browser::GameHost;
use codebrix_gameengine::input::gamepad::{GamepadButton, RumbleOutcome, SimulatedGamepadSource};
use codebrix_gameengine::input::gamepad_mapping::RawGamepadSnapshot;
use codebrix_gameengine::input::gestures::SwipeDirection;
use codebrix_gameengine::input::keyboard::KeyCode;
use codebrix_gameengine::input::mouse::MouseButton;
use codebrix_gameengine::input::InputDeviceKind;

use super::probe::client_point;
use super::{action, verdict, wait_for, Report, Shown, BOX_ID};
use crate::demo::Demo;
use crate::games::input::{self, InputGame, JUMP_BUTTON, STICK};
use crate::web;

fn g<R: Default>(host: &GameHost, f: impl FnOnce(&mut InputGame, &mut codebrix_gameengine::Engine) -> R) -> R {
    host.with_game(|g: &mut InputGame, e| f(g, e)).unwrap_or_default()
}

fn at(host: &GameHost, x: f32, y: f32) -> String {
    client_point(host, BOX_ID, x, y).map(|(x, y)| format!("{x:.1} {y:.1}")).unwrap_or_else(|| "0 0".to_string())
}

/// Runs the group.
pub async fn run(report: &mut Report, demo: Demo, mut shown: Shown) {
    let host = GameHost::with_options(input::configuration(), InputGame::default(), demo.host_options());
    let _ = demo.add_font(&host).await;
    shown.show(&host).await;
    // The start: a click on the canvas (it also gives the canvas the keyboard focus).
    action(&format!("click {}", at(&host, 160.0, 60.0)));
    wait_for(5.0, || g(&host, |g, _| g.started.is_some())).await;

    report
        .run("input: keys by physical code, with the key's name", async {
            action("key KeyW 300");
            let ok = wait_for(3.0, || g(&host, |_, e| e.input.keyboard.press_count(KeyCode::KeyW) >= 1 && e.input.keyboard.release_count(KeyCode::KeyW) >= 1)).await;
            let last = g(&host, |g, _| g.last_key.clone());
            let up = g(&host, |g, _| g.dot.y);
            verdict(ok && last == Some(("KeyW".to_string(), "w".to_string())) && up < 70.0, format!("KeyW pressed and released {ok}; last key {last:?}; the dot moved up to y {up:.1} (from 70)"))
        })
        .await;

    report
        .run("input: modifiers held with a key", async {
            action("key-down ShiftLeft");
            web::sleep_ms(80.0).await;
            action("key KeyD 60");
            web::sleep_ms(200.0).await;
            action("key-up ShiftLeft");
            let ok = wait_for(3.0, || g(&host, |g, _| g.last_key.as_ref().is_some_and(|k| k.0 == "KeyD"))).await;
            let mods = g(&host, |g, _| g.last_modifiers.clone());
            verdict(ok && mods == "Shift", format!("last key {:?}, modifiers \"{mods}\"", g(&host, |g, _| g.last_key.clone())))
        })
        .await;

    report
        .run("input: claimed keys are kept from the page", async {
            let before = host.stats().keys_kept_from_page;
            action("key Space 60");
            let kept = wait_for(3.0, || host.stats().keys_kept_from_page > before).await;
            let claimed = g(&host, |_, e| e.input.keyboard.is_key_claimed(KeyCode::Space));
            let unclaimed = g(&host, |_, e| e.input.keyboard.is_key_claimed(KeyCode::KeyQ));
            verdict(kept && claimed && !unclaimed, format!("Space claimed {claimed} (Q {unclaimed}); presses kept from the page {before} -> {}", host.stats().keys_kept_from_page))
        })
        .await;

    report
        .run("input: auto-repeat and the action map's repeat", async {
            let (r0, t0) = (g(&host, |_, e| e.input.keyboard.repeat_count(KeyCode::ArrowDown)), g(&host, |g, _| g.down_triggers));
            action("key-repeat ArrowDown 8 80");
            web::sleep_ms(1200.0).await;
            let (r1, t1) = (g(&host, |_, e| e.input.keyboard.repeat_count(KeyCode::ArrowDown)), g(&host, |g, _| g.down_triggers));
            // Held about 0.64 s: the press, then a repeat at 0.3 s and every 0.1 s after: 1 + 3 or 4.
            verdict(r1 - r0 >= 8 && (4..=6).contains(&(t1 - t0)), format!("the browser's repeats seen {}; \"Down\" triggered {} times (press + repeats after 0.3 s every 0.1 s)", r1 - r0, t1 - t0))
        })
        .await;

    report
        .run("input: the mouse - position, buttons, wheel", async {
            action(&format!("move {}", at(&host, 200.0, 100.0)));
            let moved = wait_for(3.0, || g(&host, |_, e| (e.input.mouse.position().x - 200.0).abs() < 2.0 && (e.input.mouse.position().y - 100.0).abs() < 2.0)).await;
            let left0 = g(&host, |_, e| e.input.mouse.press_count(MouseButton::Left));
            action(&format!("click {}", at(&host, 200.0, 100.0)));
            let left = wait_for(3.0, || g(&host, |_, e| e.input.mouse.press_count(MouseButton::Left)) > left0).await;
            let jumps0 = g(&host, |g, _| g.jumps);
            action(&format!("right-click {}", at(&host, 200.0, 100.0)));
            let right = wait_for(3.0, || g(&host, |_, e| e.input.mouse.press_count(MouseButton::Right)) >= 1).await;
            let jumped = wait_for(2.0, || g(&host, |g, _| g.jumps) > jumps0).await;
            action(&format!("wheel {} 120", at(&host, 200.0, 100.0)));
            let wheel = wait_for(3.0, || g(&host, |g, _| g.wheel.y) > 50.0).await;
            let p = g(&host, |_, e| e.input.mouse.position());
            verdict(moved && left && right && jumped && wheel, format!("position {:.1},{:.1} (playfield px, asked 200,100) {moved}; left press {left}; right press {right} (bound to Jump: {jumped}); wheel total {:.0}", p.x, p.y, g(&host, |g, _| g.wheel.y)))
        })
        .await;

    report
        .run("input: touch - a tap, the last device becomes touch", async {
            let taps0 = g(&host, |_, e| e.input.gestures.counts().taps);
            action(&format!("tap {}", at(&host, 160.0, 40.0)));
            let tapped = wait_for(3.0, || g(&host, |_, e| e.input.gestures.counts().taps) > taps0).await;
            web::sleep_ms(100.0).await;
            let device = g(&host, |_, e| e.input.last_device_used());
            verdict(tapped && device == InputDeviceKind::Touch, format!("taps {taps0} -> {}, last device {}, gesture \"{}\"", g(&host, |_, e| e.input.gestures.counts().taps), device.name(), g(&host, |g, _| g.last_gesture.clone())))
        })
        .await;

    report
        .run("input: touch - a swipe to the right (and its action)", async {
            let (a, b) = (at(&host, 110.0, 60.0), at(&host, 230.0, 62.0));
            action(&format!("swipe {a} {b} 80"));
            let swiped = wait_for(3.0, || g(&host, |_, e| e.input.gestures.counts().swipes_toward(SwipeDirection::Right)) >= 1).await;
            let acted = wait_for(2.0, || g(&host, |g, _| g.swipe_actions) >= 1).await;
            verdict(swiped && acted, format!("touches began {} ended {}; swipes right {}, the \"Swipe\" action pressed {} times, gesture \"{}\"", g(&host, |g, _| g.touches_began), g(&host, |g, _| g.touches_ended), g(&host, |_, e| e.input.gestures.counts().swipes_toward(SwipeDirection::Right)), g(&host, |g, _| g.swipe_actions), g(&host, |g, _| g.last_gesture.clone())))
        })
        .await;

    report
        .run("input: touch - a pinch with two fingers", async {
            let Some((cx, cy)) = client_point(&host, BOX_ID, 160.0, 80.0) else { return Err("no canvas".to_string()) };
            action(&format!("pinch {cx:.1} {cy:.1} 60 220 300"));
            let ok = wait_for(3.0, || g(&host, |_, e| e.input.gestures.counts().pinches_ended) >= 1).await;
            let scale = g(&host, |g, _| g.pinch_scale);
            verdict(ok && scale > 2.0, format!("pinches begun {} ended {}, largest total scale {scale:.2} (fingers 60 -> 220 CSS px apart)", g(&host, |_, e| e.input.gestures.counts().pinches_began), g(&host, |_, e| e.input.gestures.counts().pinches_ended)))
        })
        .await;

    report
        .run("input: on-screen controls drive the action map", async {
            let visible = g(&host, |_, e| e.input.virtual_controls.is_visible(e.input.last_device_used()));
            // The stick: a finger down on it, pushed right, held, lifted.
            let x0 = g(&host, |g, _| g.dot.x);
            let (sx, sy) = client_point(&host, BOX_ID, STICK.0, STICK.1).unwrap_or_default();
            let (px, _) = client_point(&host, BOX_ID, STICK.0 + STICK.2, STICK.1).unwrap_or_default();
            action(&format!("touch-down 7 {sx:.1} {sy:.1}"));
            web::sleep_ms(60.0).await;
            action(&format!("touch-move 7 {px:.1} {sy:.1}"));
            let pushed = wait_for(2.0, || g(&host, |_, e| e.input.virtual_controls.sticks.first().map(|s| s.value().x).unwrap_or(0.0)) > 0.8).await;
            web::sleep_ms(400.0).await;
            let x1 = g(&host, |g, _| g.dot.x);
            action("touch-up 7");
            let released = wait_for(2.0, || g(&host, |_, e| e.input.virtual_controls.sticks.first().map(|s| s.value().x).unwrap_or(1.0)) == 0.0).await;
            // The button: a tap on it presses "Jump".
            let jumps0 = g(&host, |g, _| g.jumps);
            action(&format!("tap {}", at(&host, JUMP_BUTTON.0, JUMP_BUTTON.1)));
            let jumped = wait_for(2.0, || g(&host, |g, _| g.jumps) > jumps0).await;
            verdict(visible && pushed && x1 > x0 + 10.0 && released && jumped, format!("shown after touch {visible}; the stick pushed right {pushed} (the dot x {x0:.0} -> {x1:.0}), let go {released}; the Jump button pressed the action {jumped}"))
        })
        .await;

    // ---- the gamepad, through the simulated source at the state-reading seam ----
    let pads = Rc::new(RefCell::new(SimulatedGamepadSource { rumble_supported: true, ..SimulatedGamepadSource::default() }));
    host.with_engine(|e| e.set_gamepad_source(Box::new(pads.clone())));
    pads.borrow_mut().pads.push(RawGamepadSnapshot::standard(0, "Xbox Wireless Controller (STANDARD GAMEPAD Vendor: 045e Product: 0b13)"));

    report
        .run("input: a standard pad connects under the .NET names", async {
            let connected = wait_for(2.0, || g(&host, |_, e| e.input.gamepads.count()) == 1).await;
            // Standard mapping: 0 A, 1 B, 3 Y, 9 Start, 12 D-pad up, 16 the logo button.
            for i in [0usize, 1, 3, 9, 12, 16] {
                pads.borrow_mut().pads[0].buttons[i].pressed = true;
            }
            web::sleep_ms(150.0).await;
            let held = g(&host, |_, e| e.input.gamepads.pad(0).map(|p| p.pressed_buttons()).unwrap_or_default());
            for b in pads.borrow_mut().pads[0].buttons.iter_mut() {
                b.pressed = false;
            }
            web::sleep_ms(100.0).await;
            let want = vec![GamepadButton::A, GamepadButton::B, GamepadButton::Y, GamepadButton::Guide, GamepadButton::Start, GamepadButton::DPadUp];
            let mut sorted = held.clone();
            sorted.sort_by_key(|b| b.name());
            let mut want_sorted = want.clone();
            want_sorted.sort_by_key(|b| b.name());
            verdict(connected && sorted == want_sorted, format!("connected {connected}; held {:?}", held.iter().map(|b| b.name()).collect::<Vec<_>>()))
        })
        .await;

    report
        .run("input: pad A presses Jump; the last device becomes the gamepad", async {
            let jumps0 = g(&host, |g, _| g.jumps);
            pads.borrow_mut().pads[0].buttons[0].pressed = true;
            web::sleep_ms(120.0).await;
            pads.borrow_mut().pads[0].buttons[0].pressed = false;
            let jumped = wait_for(2.0, || g(&host, |g, _| g.jumps) > jumps0).await;
            let device = g(&host, |g, _| g.map.last_device());
            let rumbled = pads.borrow().rumble_log.len();
            verdict(jumped && device == InputDeviceKind::Gamepad && rumbled >= 1, format!("jumps {jumps0} -> {}, last device {}, rumble requests at the seam {rumbled}", g(&host, |g, _| g.jumps), device.name()))
        })
        .await;

    report
        .run("input: sticks, dead zone and triggers", async {
            let x0 = g(&host, |g, _| g.dot.x);
            {
                let mut p = pads.borrow_mut();
                p.pads[0].axes[0] = -0.9;
                p.pads[0].axes[3] = 0.05; // inside the dead zone
                p.pads[0].buttons[7].value = 0.75;
                p.pads[0].buttons[7].pressed = true;
            }
            web::sleep_ms(400.0).await;
            let (left, right, trigger) = g(&host, |_, e| e.input.gamepads.pad(0).map(|p| (p.left_stick, p.right_stick, p.right_trigger)).unwrap_or_default());
            let x1 = g(&host, |g, _| g.dot.x);
            {
                let mut p = pads.borrow_mut();
                p.pads[0].axes[0] = 0.0;
                p.pads[0].axes[3] = 0.0;
                p.pads[0].buttons[7].value = 0.0;
                p.pads[0].buttons[7].pressed = false;
            }
            // The pad's state keeps the browser's numbers; the action map applies its dead zone.
            let mapped = g(&host, |g, _| g.map.get_stick(codebrix_gameengine::input::gamepad::GamepadStick::Right));
            verdict(left.x < -0.8 && (right.y + 0.05).abs() < 0.01 && mapped.y == 0.0 && (trigger - 0.75).abs() < 0.01 && x1 < x0 - 10.0, format!("left stick x {:.2} (magnitude {:.2}, {}); right stick y {:.2} as read, {:.2} through the action map's dead zone; right trigger {trigger:.2}; the dot x {x0:.0} -> {x1:.0}", left.x, left.magnitude(), left.direction(0.5).name(), right.y, mapped.y))
        })
        .await;

    report
        .run("input: rumble through the engine's one call", async {
            let outcome = host.with_engine(|e| e.rumble(0, 0.8, 0.4, 0.25));
            let log = pads.borrow().rumble_log.last().copied();
            pads.borrow_mut().rumble_supported = false;
            let refused = host.with_engine(|e| e.rumble(0, 0.8, 0.4, 0.25));
            let missing = host.with_engine(|e| e.rumble(3, 0.8, 0.4, 0.25));
            verdict(outcome == Some(RumbleOutcome::Accepted) && log.is_some() && refused == Some(RumbleOutcome::NotSupported) && missing.is_some_and(|m| m != RumbleOutcome::Accepted), format!("accepted {outcome:?} (the seam got {log:?}); a pad without rumble {refused:?}; no pad in slot 3 {missing:?}"))
        })
        .await;

    report
        .run("input: the pad disconnects", async {
            pads.borrow_mut().pads.clear();
            let gone = wait_for(2.0, || g(&host, |_, e| e.input.gamepads.count()) == 0).await;
            verdict(gone, format!("pads now {}", g(&host, |_, e| e.input.gamepads.count())))
        })
        .await;

    shown.hide();

    // ---- the Gamepad page's game, on the browser's real pads (headless Chrome has none) ----
    let host = GameHost::with_options(crate::games::pads::configuration(), crate::games::pads::PadsGame::default(), demo.host_options());
    let _ = demo.add_font(&host).await;
    shown.show(&host).await;
    report
        .run("input: the Gamepad page's game reads the browser's pads after Continue", async {
            let before = host.with_engine(|e| e.gamepads_started()).unwrap_or(true);
            let (x, y, _, _) = crate::games::pads::CONTINUE;
            let Some((cx, cy)) = client_point(&host, BOX_ID, x, y) else { return Err("no canvas".to_string()) };
            action(&format!("click {cx:.1} {cy:.1}"));
            let started = wait_for(3.0, || host.with_engine(|e| e.gamepads_started()).unwrap_or(false)).await;
            web::sleep_ms(300.0).await;
            let pads = host.with_engine(|e| e.input.gamepads.count()).unwrap_or(99);
            let rumble = host.with_engine(|e| e.rumble(0, 1.0, 1.0, 0.2));
            verdict(!before && started && pads == 0 && rumble == Some(RumbleOutcome::NoSuchPad), format!("pads read before the click {before}, after {started}; pads the browser shows {pads} (headless Chrome has none: Jeremy's controller is for the page itself); rumble with no pad {rumble:?}"))
        })
        .await;

    report
        .run("input: the browser's pad conversion on browser-shaped data", async {
            // An object of the shape navigator.getGamepads() hands out (no real pad in headless Chrome), read by the
            // SAME conversion BrowserGamepads uses for a real pad, then through the engine's standard mapping.
            let json = r#"{"index": 1, "id": " Xbox Wireless Controller (STANDARD GAMEPAD) ", "mapping": "standard", "connected": true, "timestamp": 1234.5,
                "buttons": [{"pressed": true, "value": 1}, {"pressed": false, "value": 0.25}, {"pressed": false, "value": 0}, {"pressed": false, "value": 0},
                            {"pressed": false, "value": 0}, {"pressed": false, "value": 0}, {"pressed": false, "value": 0.6}, {"pressed": true, "value": 0},
                            {"pressed": false, "value": 0}, {"pressed": false, "value": 0}, {"pressed": false, "value": 0}, {"pressed": false, "value": 0},
                            {"pressed": true, "value": 1}, {"pressed": false, "value": 0}, {"pressed": false, "value": 0}, {"pressed": false, "value": 0},
                            {"pressed": false, "value": 0}],
                "axes": [0.5, -1.0, 0.0, 2.0]}"#;
            let Ok(value) = js_sys::JSON::parse(json) else { return Err("JSON.parse failed".to_string()) };
            let pad: web_sys::Gamepad = wasm_bindgen::JsCast::unchecked_into(value);
            let snap = codebrix_gameengine::browser::BrowserGamepads::snapshot_of(&pad);
            let mut source = SimulatedGamepadSource { pads: vec![RawGamepadSnapshot { index: 0, ..snap.clone() }], ..SimulatedGamepadSource::default() };
            let mut pads = codebrix_gameengine::input::gamepad::Gamepads::new();
            pads.update(&mut source);
            let Some(state) = pads.pad(0) else { return Err(format!("no pad from {snap:?}")) };
            let named = state.is_down(GamepadButton::A) && state.is_down(GamepadButton::DPadUp) && !state.is_down(GamepadButton::B);
            let ok = snap.index == 1 && snap.id == "Xbox Wireless Controller (STANDARD GAMEPAD)" && snap.mapping == codebrix_gameengine::input::gamepad_mapping::RawMapping::Standard
                && snap.buttons.len() == 17 && (snap.buttons[1].value - 0.25).abs() < 1e-6 && snap.buttons[7].value == 1.0 && snap.axes == vec![0.5, -1.0, 0.0, 1.0] && !snap.has_rumble && snap.connected
                && named && state.left_stick.y > 0.99;
            verdict(ok, format!("snapshot: index {}, id {:?}, {:?}, {} buttons (B value {:.2}, the pressed RT without a value reads {:.1}), axes {:?}, rumble {}; through the standard mapping: A and D-pad up held {named}, left stick y {:.2} (up is positive)", snap.index, snap.id, snap.mapping, snap.buttons.len(), snap.buttons[1].value, snap.buttons.get(7).map(|b| b.value).unwrap_or(-1.0), snap.axes, snap.has_rumble, state.left_stick.y))
        })
        .await;
    shown.hide();
}
