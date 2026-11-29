//! The Scenes page, and the coordinate-system test (a sample game).

use dioxus::prelude::*;

use crate::demo::{use_font, use_page_host, use_ticker};
use crate::games::coordinates::{self, CoordinatesGame};
use crate::games::scenes::{self, ScenesGame};
use crate::ui::{PageCanvas, PageHead, Row, BUTTON_QUIET, READOUT};

/// The page.
#[component]
pub fn ScenesPage() -> Element {
    let host = use_page_host(scenes::configuration, ScenesGame::default);
    let font = use_font(&host);
    {
        let host = host.clone();
        use_hook(move || {
            host.with_game(|g: &mut ScenesGame, e| {
                if let Some(frames) = scenes::load_sheet(e) {
                    g.world = scenes::build_world(e, frames);
                }
            });
        });
    }
    let _ = use_ticker(250.0);
    let (b, v) = (host.clone(), host.clone());
    let line = host.with_game(|g: &mut ScenesGame, e| format!("world {}; runner {:?}; jumps {}; coin contacts {}; views {}", g.world.is_some(), g.world.and_then(|w| e.managers.sprites.get(w.runner)).map(|s| s.position()), g.jumps, g.coins, e.managers.views.views().len())).unwrap_or_default();
    rsx! {
        PageHead { title: "Scenes",
            p { "The engine draws the WORLD itself: a scene of tile layers (here from a 16 px tile sheet the page makes in code), the far layer at PARALLAX 0.5 and WRAPPING sideways, the ground layer with blocking tiles and a coin that is a trigger. The runner is a SPRITE with an ANIMATION (three frames), MOVEMENT (velocity, gravity) and COLLISIONS; the CAMERA follows it within the world's bounds." }
            p { "Click to begin, then: arrows or A / D run, Space jumps, Z and X zoom, B shows the collision boxes, V splits the view in two (the right camera looks at the world's start, zoomed 2x). A pad works too after the click (D-pad or stick, A, the shoulders)." }
        }
        PageCanvas { host: host.clone(), font, label: "The scene demo: click to begin, then run and jump" }
        Row {
            button { class: BUTTON_QUIET, onclick: move |_| { b.with_game(|g: &mut ScenesGame, e| g.toggle_boxes(e)); }, "Collision boxes" }
            button { class: BUTTON_QUIET, onclick: move |_| { v.with_game(|g: &mut ScenesGame, e| g.toggle_split(e)); }, "Split view" }
        }
        p { id: "scenes-state", class: "mt-2 {READOUT}", "{line}" }
    }
}

/// The coordinate-system test page.
#[component]
pub fn CoordinatesPage() -> Element {
    let host = use_page_host(coordinates::configuration, CoordinatesGame::default);
    let font = use_font(&host);
    let _ = use_ticker(250.0);
    let line = host.with_game(|g: &mut CoordinatesGame, _| format!("{:?}", g.picked)).unwrap_or_default();
    rsx! {
        PageHead { title: "Coordinate-system test",
            p { "A small sample game: a 5 x 5 layer in each of the engine's SEVEN coordinate systems - orthogonal, two isometric, two hexagonal, two oblique - one at a time (keys 1 to 7, or Tab: click the canvas first so it has the keyboard). Click a cell: the view's screen-to-cell mapping picks it and it lights up yellow." }
        }
        PageCanvas { host: host.clone(), font, label: "The coordinate-system test: keys 1 to 7, click a cell" }
        p { id: "coordinates-picked", class: "mt-2 {READOUT}", "picked {line}" }
    }
}
