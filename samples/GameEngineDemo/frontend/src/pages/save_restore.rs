//! The Save page: saving and restoring a running game with the engine's public API only.

use codebrix_gameengine::browser::GameHost;
use dioxus::prelude::*;

use crate::demo::{use_demo, use_ticker, Demo};
use crate::games::save_restore::{self, SavedWorld};
use crate::games::scenes::{self, ScenesGame};
use crate::ui::{PageCanvas, PageHead, Row, BUTTON, READOUT};

/// A host of the Scenes world with the save demo's timer and value.
pub fn new_world_host(demo: &Demo) -> GameHost {
    GameHost::with_game_factory(scenes::configuration(), demo.host_options(), |e| {
        let mut g = ScenesGame::default();
        if let Some(frames) = scenes::load_sheet(e) {
            g.world = scenes::build_world(e, frames);
        }
        save_restore::add_extras(e);
        g
    })
}

/// Saves the host's game (the value bag first gets the runner's x as the "best distance").
pub fn save_host(host: &GameHost) -> Option<SavedWorld> {
    host.with_game(|g: &mut ScenesGame, e| {
        if let Some(x) = g.world.and_then(|w| e.managers.sprites.get(w.runner)).map(|s| s.position().x) {
            let best = e.managers.values.get(&save_restore::best_key(), 0.0).max(x);
            e.managers.values.set(&save_restore::best_key(), best);
        }
        save_restore::save(g, e)
    })
    .flatten()
}

/// Restores a save into a FRESH host; the host and what differs between the save and the restored game read back.
pub fn restore_host(demo: &Demo, saved: &SavedWorld) -> (GameHost, Vec<String>) {
    let saved2 = saved.clone();
    let host = GameHost::with_game_factory(scenes::configuration(), demo.host_options(), move |e| save_restore::restore(e, &saved2));
    let back = host.with_game(|g: &mut ScenesGame, e| save_restore::save(g, e)).flatten();
    let differences = match back {
        Some(b) => save_restore::differences(saved, &b),
        None => vec!["nothing to read back".to_string()],
    };
    // The player had started the game before: the restored one runs at once.
    host.start_now();
    (host, differences)
}

/// The page.
#[component]
pub fn SaveRestorePage() -> Element {
    let demo = use_demo();
    let mut host = use_signal({
        let demo = demo.clone();
        move || new_world_host(&demo)
    });
    let mut generation = use_signal(|| 0u32);
    let mut saved = use_signal(|| None::<SavedWorld>);
    let mut note = use_signal(|| "-".to_string());
    let font = use_signal(|| None::<Result<(), String>>);
    {
        let demo = demo.clone();
        use_effect(move || {
            let h = host();
            let demo = demo.clone();
            let mut font = font;
            spawn(async move {
                font.set(Some(demo.add_font(&h).await));
            });
        });
    }
    let _ = use_ticker(250.0);
    let current = host();
    let line = current.with_game(|g: &mut ScenesGame, e| format!("runner {:?}, jumps {}, best distance {:.1}", g.world.and_then(|w| e.managers.sprites.get(w.runner)).map(|s| s.position()), g.jumps, e.managers.values.get(&save_restore::best_key(), 0.0))).unwrap_or_default();
    let demo2 = demo.clone();
    rsx! {
        PageHead { title: "Save and restore - with the public API only",
            p { "The engine has no save or load of its own: where a game keeps its saves (the browser's local storage, a backend) is the developer's. What the engine owes is that nothing stands in the way: every piece of state is readable and settable through its public API. This page proves it on the Scenes world: SAVE reads the tiles, the runner (position, velocity, gravity, frame, animation), the camera and zoom, a timer, a value in the engine's value bag and the game's counters into a plain struct of the page's own; RESTORE makes a FRESH engine and game and puts it all back through public setters - then reads the restored game back and compares." }
            p { "Click the canvas, run and jump about (arrows, Space; B the collision boxes), Save, keep playing, then Restore." }
        }
        for n in [generation()] {
            div { key: "{n}",
                PageCanvas { host: current.clone(), font, label: "The save and restore demo" }
            }
        }
        Row {
            button { class: BUTTON, onclick: move |_| { let s = save_host(&host()); note.set(match &s { Some(w) => format!("saved: {} tiles, runner at {:?}, time {:.2} s", w.ground.len(), w.position, w.time), None => "nothing to save".to_string() }); saved.set(s); }, "Save" }
            button {
                class: BUTTON,
                disabled: saved().is_none(),
                onclick: move |_| {
                    if let Some(s) = saved() {
                        let (h, diff) = restore_host(&demo2, &s);
                        note.set(if diff.is_empty() { "restored into a fresh engine: it reads back exactly as saved".to_string() } else { format!("restored, but differs: {diff:?}") });
                        host.set(h);
                        generation += 1;
                    }
                },
                "Restore"
            }
        }
        p { id: "save-note", class: "mt-2 {READOUT}", "{note}" }
        p { id: "save-state", class: READOUT, "{line}" }
    }
}
