//! The Page page: fullscreen, pointer lock, the cursor, the wake lock and external links.

use dioxus::prelude::*;

use crate::demo::{use_font, use_page_host, use_ticker};
use crate::games::page_services::{self, PageGame};
use crate::ui::{PageCanvas, PageHead, READOUT};

/// The page.
#[component]
pub fn PageServicesPage() -> Element {
    let host = use_page_host(page_services::configuration, PageGame::default);
    let font = use_font(&host);
    let _ = use_ticker(250.0);
    let stats = host.stats();
    let refused = host.with_game(|g: &mut PageGame, _| g.refused.clone()).unwrap_or_default();
    rsx! {
        PageHead { title: "The page around the game",
            p { "Click the canvas, then press: L opens an external link in a new tab (here the demo's own start page; the new page has no opener); F enters or leaves FULLSCREEN (the element around the canvas); P locks the pointer to the canvas (the mouse then moves relatively - Escape lets it go); C hides the cursor over the canvas; W keeps the screen awake (the screen wake lock)." }
            p { "A browser opens a new tab, enters fullscreen or locks the pointer only within a click, tap or key press: a link asked for at any other time (from a gamepad button, say) is refused, and the game is told so (Game::on_link_refused)." }
        }
        PageCanvas { host: host.clone(), font, label: "The page services demo: click, then L, F, P, C or W" }
        p { id: "page-state", class: "mt-2 {READOUT}", "fullscreen {host.is_fullscreen()}, pointer locked {host.is_pointer_locked()}, links opened {stats.links_opened}, refused {stats.links_refused} {refused:?}" }
    }
}
