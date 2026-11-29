//! The few pieces of page every page uses (Tailwind classes only: the site's policy allows no inline styles).

use dioxus::prelude::*;

/// A page's title and what it shows.
#[component]
pub fn PageHead(title: String, children: Element) -> Element {
    rsx! {
        h1 { class: "text-2xl font-semibold", "{title}" }
        div { class: "mt-2 max-w-3xl space-y-1 text-sm text-slate-700", {children} }
    }
}

/// The class of the element around a game canvas (the element taken fullscreen).
pub const GAME_BOX: &str = "mt-4 w-full max-w-4xl";

/// The class of a game canvas: a 16:9 box as wide as the page allows (the engine letterboxes its playfield into it).
pub const GAME_CANVAS: &str = "block aspect-video w-full rounded bg-black outline-none";

/// The class of the "WebGPU is not available" message.
pub const UNAVAILABLE: &str = "mt-4 rounded border border-amber-300 bg-amber-50 p-4 text-amber-900";

/// The class of a button.
pub const BUTTON: &str = "rounded bg-indigo-600 px-3 py-1 text-sm text-white hover:bg-indigo-500 disabled:bg-slate-400";

/// The class of a line of numbers.
pub const READOUT: &str = "font-mono text-xs text-slate-700";

/// The class of a quieter button.
pub const BUTTON_QUIET: &str = "rounded border border-slate-300 px-3 py-1 text-sm text-slate-800 hover:bg-slate-100";

/// A row of controls.
#[component]
pub fn Row(children: Element) -> Element {
    rsx! { div { class: "mt-3 flex flex-wrap items-center gap-2", {children} } }
}

/// The game canvas of a page, in the page's standard box, once its font is in (`demo::use_font`).
#[component]
pub fn PageCanvas(host: codebrix_gameengine::browser::GameHost, label: String, font: Signal<Option<Result<(), String>>>) -> Element {
    match font() {
        Some(Ok(())) => rsx! {
            codebrix_gameengine::browser::GameCanvas { host, class: GAME_BOX, canvas_class: GAME_CANVAS, label, unavailable_class: UNAVAILABLE }
        },
        Some(Err(e)) => rsx! { p { class: "mt-4 text-red-700", "The demo's font could not be loaded: {e}" } },
        None => rsx! { div { class: "{GAME_BOX} {GAME_CANVAS} flex items-center justify-center text-slate-300", "loading..." } },
    }
}
