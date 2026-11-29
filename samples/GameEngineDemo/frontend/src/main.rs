//! The GameEngineDemo application, served at the site root: the CodeBrix.WebPlatform game engine
//! (`codebrix-gameengine`) shown one feature group per page, each page a game canvas of its own with a short
//! description and read-outs, small sample games, and a self-test page that runs every check without a person when
//! the address carries `?selftest` (one PASS or FAIL line per check, in the page and the console, and a summary in
//! the page's title, "DONE n passed, m failed").
//!
//! ONE audio engine for the whole page (`demo::Demo`), made at start-up without starting: the first page's START
//! ACTION (the click on a game's own Continue button) starts it, inside that click's event handler. Every page's game
//! host uses it.

mod demo;
mod files;
mod games;
mod generated;
mod layout;
mod pages;
mod routes;
mod selftest;
mod ui;
mod web;

use dioxus::prelude::*;

use crate::demo::Demo;
use crate::routes::Route;

/// The stylesheet the platform generates with Tailwind (build output, in assets/generated/).
const TAILWIND_CSS: Asset = asset!("/assets/generated/tailwind.css");
/// The site icon (the CodeBrix icon as an .ico file). Served without a hash suffix, at the fixed path `index.html`
/// also links, so the browser finds it before the application has started.
const FAVICON: Asset = asset!("/assets/favicon.ico", AssetOptions::builder().with_hash_suffix(false));

fn main() {
    web::keep_start_query();
    demo::install_log();
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    // The platform's REST client, set up for this backend, on the first render.
    use_hook(generated::configure_platform);
    let demo = use_hook(Demo::new);
    use_context_provider(|| demo.clone());
    rsx! {
        document::Stylesheet { href: TAILWIND_CSS }
        document::Link { rel: "icon", r#type: "image/x-icon", href: FAVICON }
        Router::<Route> {}
    }
}
