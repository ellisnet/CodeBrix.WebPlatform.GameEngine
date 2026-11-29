//! The Mode B page: the pixel-frame presenter.

use dioxus::prelude::*;

use crate::demo::{use_font, use_page_host, use_ticker};
use crate::games::pixel_frames::{self, PixelGame};
use crate::ui::{PageCanvas, PageHead, READOUT};

/// The page.
#[component]
pub fn PixelFramesPage() -> Element {
    let host = use_page_host(pixel_frames::configuration, PixelGame::default);
    let font = use_font(&host);
    let _ = use_ticker(250.0);
    let line = host.with_game(|g: &mut PixelGame, _| format!("frames handed over {}, uploads {}, {} format", g.frames_presented, g.uploads, if g.rgba { "RGBA" } else { "indexed" })).unwrap_or_default();
    rsx! {
        PageHead { title: "Mode B: pixel frames",
            p { "The engine's second way to show a game (the .NET engine's Mode B): the GAME draws every pixel itself into a byte buffer - here a 160 x 100 plasma, 256 colours from a palette that cycles - and hands a frame over 35 times a second; the engine uploads it into one texture and letterboxes it with NearestNeighbor presentation. Click the canvas, then P switches the palette and F the format (indexed or RGBA)." }
        }
        PageCanvas { host: host.clone(), font, label: "The pixel-frame presenter: a plasma the game draws pixel by pixel" }
        p { id: "pixels-state", class: "mt-2 {READOUT}", "{line}" }
    }
}
