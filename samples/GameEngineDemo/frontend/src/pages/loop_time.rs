//! The Loop page: the fixed step, time, pause and the start gate.

use codebrix_gameengine::engine::EngineState;
use dioxus::prelude::*;

use crate::demo::{use_font, use_page_host, use_ticker};
use crate::games::loop_time::{self, LoopGame};
use crate::ui::{PageCanvas, PageHead, Row, BUTTON, BUTTON_QUIET, READOUT};

/// The page.
#[component]
pub fn LoopTime() -> Element {
    let host = use_page_host(loop_time::configuration, LoopGame::default);
    let font = use_font(&host);
    let _ = use_ticker(250.0);
    let h = host.clone();
    let (state, paused, rate) = h.with_engine(|e| (e.state(), e.is_paused(), e.step_clock().rate())).unwrap_or((EngineState::WaitingForStart, false, 60.0));
    let (pause, stop, r30, r60, r120) = (host.clone(), host.clone(), host.clone(), host.clone(), host.clone());
    let events = host.with_game(|g: &mut LoopGame, _| format!("{:?}", g.events)).unwrap_or_default();
    rsx! {
        PageHead { title: "Loop, time and pause",
            p { "The engine runs its game in FIXED STEPS (60 a second by default) from the browser's animation frames, with a cap on catch-up steps, then draws once a frame. The yellow hand turns with the simulation's time and stops when the engine is paused; the blue hand turns with the frame clock and never stops: a paused game is still drawn." }
            p { "It waits for the START ACTION first (any click on the canvas or key, here: this game has no button). It pauses itself while the page is hidden (another tab in front) and comes back without a burst of catch-up steps." }
        }
        PageCanvas { host: host.clone(), font, label: "The loop and pause demo: click to start" }
        Row {
            button { class: BUTTON, onclick: move |_| { pause.with_engine(|e| if e.is_paused() { e.resume() } else { e.pause() }); }, if paused { "Resume" } else { "Pause" } }
            button { class: BUTTON_QUIET, onclick: move |_| { stop.with_engine(|e| if e.state() == EngineState::Stopped { e.start() } else { e.stop() }); }, if state == EngineState::Stopped { "Start again" } else { "Stop" } }
            span { class: READOUT, "steps per second:" }
            button { class: BUTTON_QUIET, onclick: move |_| { r30.with_engine(|e| e.set_fixed_update_rate(30.0)); }, "30" }
            button { class: BUTTON_QUIET, onclick: move |_| { r60.with_engine(|e| e.set_fixed_update_rate(60.0)); }, "60" }
            button { class: BUTTON_QUIET, onclick: move |_| { r120.with_engine(|e| e.set_fixed_update_rate(120.0)); }, "120" }
        }
        p { id: "loop-state", class: "mt-2 {READOUT}", "state {state:?}, paused {paused}, rate {rate:.0}" }
        p { id: "loop-events", class: READOUT, "events: {events}" }
    }
}
