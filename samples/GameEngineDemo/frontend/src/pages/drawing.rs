//! The Drawing page: pictures, atlas regions, shapes, transforms, clips, blend modes, a render target, text, the
//! presentation filter, letterboxing and hit regions.

use codebrix_gameengine::presentation::{RenderResolution, RenderScalingFilter};
use dioxus::prelude::*;

use crate::demo::{use_demo, use_font, use_page_host, use_ticker};
use crate::games::drawing::{self, Drawing};
use crate::games::first_run::SHEET;
use crate::ui::{PageCanvas, PageHead, Row, BUTTON_QUIET, READOUT};

/// The page.
#[component]
pub fn DrawingPage() -> Element {
    let demo = use_demo();
    let host = use_page_host(|| drawing::configuration(RenderScalingFilter::Linear), Drawing::default);
    let font = use_font(&host);
    {
        let (demo, host) = (demo.clone(), host.clone());
        use_future(move || {
            let (demo, host) = (demo.clone(), host.clone());
            async move {
                let _ = demo.add_sheet(&host, SHEET).await;
            }
        });
    }
    let _ = use_ticker(250.0);
    let stats = host.stats();
    let hits = host.with_game(|g: &mut Drawing, _| format!("{:?}, misses {}", g.hits, g.misses)).unwrap_or_default();
    let (filter, resolution) = host.with_engine(|e| (e.config().scaling_filter, e.config().render_resolution)).unwrap_or((RenderScalingFilter::Linear, RenderResolution::default()));
    let (f, r) = (host.clone(), host.clone());
    rsx! {
        PageHead { title: "Drawing",
            p { "A draw list holds pictures (here from Kenney's texture atlas: plain, turning, tinted, faded), rectangles (rounded and outlined), circles, lines, polygons, transforms (the turning squares), clips (the bar sliding through a window), blend modes (additive lights, a multiplied shade), a RENDER TARGET (a small scene drawn into a texture, then shown twice), and text at several sizes - the snowman is a character the font lacks: its empty box is drawn and the console says so once." }
            p { "The playfield is 320 x 256 pixels, scaled up into the canvas: with Linear presentation it is smoothed, with NearestNeighbor every pixel stays a sharp square. A 4:3 playfield shows LETTERBOX bars. The three coloured shapes are HIT REGIONS: click one." }
        }
        PageCanvas { host: host.clone(), font, label: "The drawing demo: click a coloured shape" }
        Row {
            button { class: BUTTON_QUIET, onclick: move |_| { f.with_engine(|e| { let mut c = e.config().clone(); c.scaling_filter = if c.scaling_filter == RenderScalingFilter::Linear { RenderScalingFilter::NearestNeighbor } else { RenderScalingFilter::Linear }; e.set_config(c); }); }, "Presentation: {filter:?}" }
            button { class: BUTTON_QUIET, onclick: move |_| { r.with_engine(|e| { let next = if e.config().render_resolution == (RenderResolution::Fixed { width: 240, height: 180 }) { RenderResolution::Fixed { width: drawing::WIDTH, height: drawing::HEIGHT } } else { RenderResolution::Fixed { width: 240, height: 180 } }; e.set_render_resolution(next); let mut c = e.config().clone(); c.render_resolution = next; e.set_config(c); }); }, "Playfield: {resolution:?}" }
        }
        p { id: "drawing-hits", class: "mt-2 {READOUT}", "hits {hits}" }
        p { id: "drawing-stats", class: READOUT, "last frame: {stats.last_render.passes} passes, {stats.last_render.batches} batches, {stats.last_render.items} items, {stats.last_render.draw_calls} draw calls, {stats.last_render.uploads} uploads" }
    }
}
