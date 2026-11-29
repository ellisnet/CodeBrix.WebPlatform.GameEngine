//! The BrixInvaders application, served at the site root: ONE page whose whole purpose is the game. While the game's
//! files load (by the game's asset manifest, through the generated client of the backend's file source) the page
//! shows a loading screen with the progress; then a game canvas fills the window and the game shows its own
//! "Game loaded... click Continue to begin" splash. That click (or tap, or key) is the engine's START ACTION: it
//! starts the sound and the gamepads in the same event, and from then on the keyboard, a gamepad or the on-screen
//! touch controls drive the game. The settings and the per-difficulty high scores are kept in the browser's local
//! storage (`storage`).
//!
//! With `?selftest` in the address the page runs its self-test (`selftest`): the same game, driven by real input that
//! a driver over the browser's debugging protocol performs, with one PASS or FAIL line per check in the console and
//! the summary in the page's title.

mod files;
mod game_page;
mod generated;
mod loading;
mod selftest;
mod storage;
mod web;

use dioxus::prelude::*;

/// The stylesheet the platform generates with Tailwind (build output, in assets/generated/).
const TAILWIND_CSS: Asset = asset!("/assets/generated/tailwind.css");
/// The site icon (the CodeBrix icon as an .ico file). Served without a hash suffix, at the fixed path `index.html`
/// also links, so the browser finds it before the application has started.
const FAVICON: Asset = asset!("/assets/favicon.ico", AssetOptions::builder().with_hash_suffix(false));

fn main() {
    web::keep_start_query();
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    // The platform's REST client, set up for this backend, on the first render.
    use_hook(generated::configure_platform);
    rsx! {
        document::Stylesheet { href: TAILWIND_CSS }
        document::Link { rel: "icon", r#type: "image/x-icon", href: FAVICON }
        game_page::GamePage {}
    }
}
