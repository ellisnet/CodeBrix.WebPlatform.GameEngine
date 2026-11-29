//! The one page: the game, filling the window.
//!
//! - Inside a WebGPU boundary (the WebGPU library's own "WebGPU is not available" message where the browser has no
//!   WebGPU - nothing is downloaded and no sound is set up then).
//! - The page's game host is made at once (the engine with the game's own configuration: the 1280 x 720 playfield
//!   letterboxed into the window, the start gate on the splash's Continue button), with the BrixInvaders game in it
//!   over the browser's local storage.
//! - While the files load, a loading screen shows the progress; then the game canvas fills the window. The game
//!   draws its own "Game loaded... click Continue to begin" splash: that click, tap or key is the start action, and
//!   the engine starts the sound and the gamepads inside that very event.
//! - The game offers no full-screen action of its own: a small line says that the browser's F11 shows it full screen.

use brixinvaders_game::BrixInvadersGame;
use codebrix_gameengine::browser::codebrix_webgpu::{WebGpuBoundary, WebGpuUnavailable};
use codebrix_gameengine::browser::{GameCanvas, GameHost, GameHostOptions};
use dioxus::prelude::*;

use crate::loading::{self, LoadStage};
use crate::selftest;
use crate::storage::LocalStorage;

/// The class of the element around the canvas (the element taken full screen).
const GAME_BOX: &str = "h-full w-full";

/// The class of the canvas: the whole window (the engine letterboxes the playfield into it).
const GAME_CANVAS: &str = "block h-full w-full bg-black outline-none";

/// Makes the page's game host with the game in it, over the browser's local storage: the game is made OVER the
/// host's own engine (it registers its sounds with the engine's sound facade, makes its particle surface and lays out
/// the on-screen touch controls as it is made).
fn make_host() -> GameHost {
    let seed = crate::web::time_seed();
    GameHost::with_game_factory(BrixInvadersGame::engine_configuration(), GameHostOptions::default(), move |engine| BrixInvadersGame::new(engine, Box::new(LocalStorage), seed))
}

/// The page.
#[component]
pub fn GamePage() -> Element {
    let fallback = move |reason| {
        rsx! {
            WebGpuUnavailable {
                reason,
                class: "mx-auto mt-24 max-w-xl rounded-lg border border-amber-400/60 bg-slate-900 p-6 text-amber-100",
                heading_class: "text-xl font-semibold",
                text_class: "mt-2 text-sm leading-relaxed",
            }
        }
    };
    rsx! {
        div { class: "relative h-dvh w-screen overflow-hidden bg-black",
            WebGpuBoundary { fallback, GameArea {} }
        }
    }
}

/// The game: its host, the loading of its files, then its canvas (and the self-test, when asked for).
#[component]
fn GameArea() -> Element {
    // The self-test empties the game's keys BEFORE the game reads them, so that it starts from a known store.
    let mode = use_hook(selftest::mode);
    let host = use_hook(move || {
        if mode == Some(selftest::Phase::First) {
            LocalStorage::clear_game_keys();
        }
        make_host()
    });
    let mut stage = use_signal(|| LoadStage::Listing);
    {
        let host = host.clone();
        use_future(move || {
            let host = host.clone();
            async move {
                match loading::load_all(host.clone(), |s| stage.set(s)).await {
                    Ok(summary) => {
                        stage.set(LoadStage::Ready);
                        if let Some(phase) = mode {
                            spawn(selftest::run(phase, host, summary));
                        }
                    }
                    Err(message) => {
                        crate::web::console_log(&format!("BrixInvaders: loading failed: {message}"));
                        if let Some(phase) = mode {
                            spawn(selftest::run_after_failed_load(phase, message.clone()));
                        }
                        stage.set(LoadStage::Failed(message));
                    }
                }
            }
        });
    }
    let current = stage();
    match current {
        LoadStage::Ready => rsx! {
            GameCanvas { host, class: GAME_BOX, canvas_class: GAME_CANVAS, label: "BrixInvaders: click Continue to begin" }
            p { class: "pointer-events-none absolute bottom-1 right-2 select-none text-xs text-slate-500", "F11: full screen" }
        },
        LoadStage::Failed(message) => rsx! {
            div { role: "alert", class: "mx-auto mt-24 max-w-xl rounded-lg border border-red-400/60 bg-slate-900 p-6 text-red-100",
                h2 { class: "text-xl font-semibold", "The game could not be loaded" }
                p { class: "mt-2 text-sm leading-relaxed", "{message}" }
                p { class: "mt-2 text-sm leading-relaxed", "Reload the page to try again." }
            }
        },
        other => rsx! { LoadingScreen { stage: other } },
    }
}

/// The loading screen: the game's name, what is loading and how far it is.
#[component]
fn LoadingScreen(stage: LoadStage) -> Element {
    let (line, value, max) = match &stage {
        LoadStage::Listing => ("Asking for the game's files...".to_string(), 0.0, 1.0),
        LoadStage::Downloading { done, total, bytes, expected } => (
            format!("Downloading the game's files: {done} of {total} ({:.1} of {:.1} MB)", *bytes as f64 / 1_000_000.0, *expected as f64 / 1_000_000.0),
            *bytes as f64,
            (*expected).max(1) as f64,
        ),
        LoadStage::Preparing { done, total, what } => (format!("Preparing {done} of {total}: {what}"), *done as f64, (*total).max(1) as f64),
        _ => (String::new(), 1.0, 1.0),
    };
    rsx! {
        div { id: "loading", class: "flex h-full w-full flex-col items-center justify-center gap-4",
            h1 { class: "text-4xl font-semibold tracking-widest text-sky-300", "BRIXINVADERS" }
            p { class: "text-sm text-slate-300", "{line}" }
            progress { class: "h-2 w-80 accent-sky-400", value: "{value}", max: "{max}" }
        }
    }
}
