//! The slider puzzle page (a sample game).

use dioxus::prelude::*;

use crate::demo::{use_font, use_page_host, use_ticker};
use crate::games::slider::{self, Slider};
use crate::ui::{PageCanvas, PageHead, Row, BUTTON, READOUT};

/// The page.
#[component]
pub fn SliderPage() -> Element {
    let host = use_page_host(slider::configuration, Slider::default);
    let font = use_font(&host);
    let _ = use_ticker(250.0);
    let h = host.clone();
    let line = host.with_game(|g: &mut Slider, _| format!("moves {}, in order {}", g.moves, g.is_solved())).unwrap_or_default();
    rsx! {
        PageHead { title: "Slider puzzle",
            p { "A small sample game: fifteen numbered tiles on a 4 x 4 board, drawn with the draw list's shapes and text; every tile is a HIT REGION. Click a tile next to the gap - or press an arrow key (click the canvas first) - to slide it. Shuffle, then put them in order." }
        }
        PageCanvas { host: host.clone(), font, label: "The slider puzzle: click a tile next to the gap" }
        Row {
            button { class: BUTTON, onclick: move |_| { h.with_game(|g: &mut Slider, _| g.shuffle(200)); }, "Shuffle" }
        }
        p { id: "slider-state", class: "mt-2 {READOUT}", "{line}" }
    }
}
