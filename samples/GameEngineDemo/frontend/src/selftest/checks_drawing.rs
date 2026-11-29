//! Drawing: the render plan on real WebGPU (a render target's own pass, a new batch per blend and clip), a canvas that
//! shows something, hit regions under REAL clicks, the missing glyph reported once, text in the glyph atlas,
//! Linear against NearestNeighbor presentation (measured as the number of distinct colours the scaled picture has,
//! never judged as a look), letterbox bars around a 4:3 playfield, and TEXT BOXES laid out in the real font (line
//! counts, each alignment's line edges, no glyph outside its box, the label shrunk to fit) - numbers, not a look.

use codebrix_gameengine::browser::GameHost;
use codebrix_gameengine::draw::text::TextLayout;
use codebrix_gameengine::logging::LogLevel;
use codebrix_gameengine::presentation::{RenderResolution, RenderScalingFilter};

use super::probe::{canvas_in, client_point, pixel_at, pixels_after_frame};
use super::{action, verdict, wait_for, Report, Shown, BOX_ID};
use crate::demo::{log_lines, Demo};
use crate::games::drawing::{self, Drawing, BACKDROP, BOXES, BOX_WIDTH, LABEL, LABEL_BOX, LABEL_MIN_SIZE, LABEL_SIZE, PARAGRAPH, PARAGRAPH_SIZE, SHAPES};
use codebrix_gameengine::draw::text::TextBoxLayout;
use codebrix_gameengine::draw::TextAlign;
use crate::games::first_run::SHEET;
use crate::web;

fn g<R: Default>(host: &GameHost, f: impl FnOnce(&mut Drawing) -> R) -> R {
    host.with_game(|g: &mut Drawing, _| f(g)).unwrap_or_default()
}

fn set_filter(host: &GameHost, filter: RenderScalingFilter) {
    host.with_engine(|e| {
        let mut c = e.config().clone();
        c.scaling_filter = filter;
        e.set_config(c);
    });
}

/// Runs the group.
pub async fn run(report: &mut Report, demo: Demo, mut shown: Shown) {
    let host = GameHost::with_options(drawing::configuration(RenderScalingFilter::Linear), Drawing::default(), demo.host_options());
    let _ = demo.add_font(&host).await;
    let sheet = demo.add_sheet(&host, SHEET).await;
    shown.show(&host).await;
    report.check("drawing: the atlas is in", sheet.map(|n| format!("{n} frames")));

    report
        .run("drawing: the render plan on real WebGPU", async {
            wait_for(3.0, || host.stats().last_render.passes >= 2).await;
            web::sleep_ms(300.0).await;
            let r = host.stats().last_render;
            verdict(r.passes >= 2 && r.batches >= 5 && r.items >= 40 && r.draw_calls >= r.batches, format!("{} passes (the render target's and the screen's), {} batches (blends and clips), {} items, {} draw calls", r.passes, r.batches, r.items, r.draw_calls))
        })
        .await;

    report
        .run("drawing: the canvas shows the drawing", async {
            match pixels_after_frame(BOX_ID).await {
                Some(p) => verdict(p.lit_share > 0.05 && p.colours > 100, format!("{} x {}: {:.1} % lit, {} colours", p.width, p.height, p.lit_share * 100.0, p.colours)),
                None => Err("the pixels could not be read".to_string()),
            }
        })
        .await;

    report
        .run("drawing: hit regions under real clicks", async {
            for (_, x, y) in SHAPES {
                let Some((cx, cy)) = client_point(&host, BOX_ID, x, y) else { return Err("no canvas".to_string()) };
                action(&format!("click {cx:.1} {cy:.1}"));
                let n = g(&host, |g| g.hits.len() + g.misses as usize);
                wait_for(3.0, || g(&host, |g| g.hits.len() + g.misses as usize) > n).await;
            }
            let Some((cx, cy)) = client_point(&host, BOX_ID, 160.0, 125.0) else { return Err("no canvas".to_string()) };
            action(&format!("click {cx:.1} {cy:.1}"));
            wait_for(3.0, || g(&host, |g| g.misses) > 0).await;
            let (hits, misses) = (g(&host, |g| g.hits.clone()), g(&host, |g| g.misses));
            verdict(hits == ["red", "green", "blue"] && misses == 1, format!("hits {hits:?}, clicks on nothing {misses}"))
        })
        .await;

    report
        .run("drawing: a missing glyph is drawn as .notdef and reported once", async {
            web::sleep_ms(500.0).await;
            let reports: Vec<String> = log_lines().into_iter().filter(|(l, m)| *l == LogLevel::Warning && m.contains("U+2603")).map(|(_, m)| m).collect();
            verdict(reports.len() == 1 && reports[0].contains(".notdef"), format!("{} report(s) after {} frames: {reports:?}", reports.len(), host.stats().frames))
        })
        .await;

    report
        .run("drawing: text is laid out and rasterised at its size", async {
            let mut fonts = host.fonts();
            let ui = crate::games::hud::ui();
            let small = fonts.layout(&ui, 7.0, "T");
            let big = fonts.layout(&ui, 14.0, "T");
            let (m7, m14) = (fonts.measure(&ui, 7.0, "Text"), fonts.measure(&ui, 14.0, "Text"));
            let glyphs = host.fonts().with_atlas(|a| a.glyph_count());
            match (small.first(), big.first()) {
                (Some(a), Some(b)) => {
                    let ratio = b.destination.height / a.destination.height.max(0.001);
                    let width_ratio = m14.width / m7.width.max(0.001);
                    verdict((ratio - 2.0).abs() < 0.35 && (width_ratio - 2.0).abs() < 0.2 && glyphs >= 30, format!("\"T\" at 7 px is {:.2} high, at 14 px {:.2} (ratio {ratio:.2}); \"Text\" measures {:.2} and {:.2} wide (ratio {width_ratio:.2}); {glyphs} glyphs in the atlas", a.destination.height, b.destination.height, m7.width, m14.width))
                }
                _ => Err(format!("no glyph quads: {} and {}", small.len(), big.len())),
            }
        })
        .await;

    report
        .run("drawing: a paragraph wraps to the same lines in each alignment", async {
            let mut fonts = host.fonts();
            let ui = crate::games::hud::ui();
            let laid: Vec<(TextAlign, TextBoxLayout)> = BOXES.iter().map(|(a, _)| (*a, fonts.layout_box(&ui, PARAGRAPH_SIZE, PARAGRAPH, BOX_WIDTH, &drawing::box_options(*a)))).collect();
            let counts: Vec<usize> = laid.iter().map(|(_, l)| l.line_count()).collect();
            let starts: Vec<Vec<usize>> = laid.iter().map(|(_, l)| l.lines.iter().map(|x| x.text_start).collect()).collect();
            let widest = laid.iter().map(|(_, l)| l.content_width).fold(0.0, f32::max);
            verdict(counts[0] > 1 && counts.iter().all(|c| *c == counts[0]) && starts.iter().all(|s| *s == starts[0]) && widest <= BOX_WIDTH && laid.iter().all(|(_, l)| l.fits && l.missing.is_empty()), format!("lines {counts:?} (the same breaks: {}), the widest {widest:.2} px of {BOX_WIDTH}, all fit", starts.iter().all(|s| *s == starts[0])))
        })
        .await;

    report
        .run("drawing: each alignment puts its lines' edges where they belong", async {
            let mut fonts = host.fonts();
            let ui = crate::games::hud::ui();
            let mut notes = Vec::new();
            let mut ok = true;
            for (align, _) in BOXES {
                let l = fonts.layout_box(&ui, PARAGRAPH_SIZE, PARAGRAPH, BOX_WIDTH, &drawing::box_options(align));
                for (i, line) in l.lines.iter().enumerate() {
                    let expected = match align {
                        TextAlign::Left => 0.0,
                        TextAlign::Right => BOX_WIDTH - line.width,
                        TextAlign::Center => (BOX_WIDTH - line.width) / 2.0,
                    };
                    ok &= (line.x - expected).abs() < 0.01;
                    if align == TextAlign::Right {
                        let edge = line.x + line.width;
                        let ink = l.line_glyphs(i).iter().map(|g| g.destination.right()).fold(f32::MIN, f32::max);
                        ok &= (edge - BOX_WIDTH).abs() < 1.0 && ink <= BOX_WIDTH + 1.0;
                        notes.push(format!("right line {i}: ends at {edge:.3} (ink {ink:.2})"));
                    }
                }
            }
            verdict(ok, format!("box {BOX_WIDTH} px wide; {}", notes.join("; ")))
        })
        .await;

    report
        .run("drawing: no glyph of a text box lies outside its box", async {
            let mut fonts = host.fonts();
            let ui = crate::games::hud::ui();
            let mut out = Vec::new();
            let mut boxes: Vec<(String, TextBoxLayout, f32)> = BOXES.iter().map(|(a, _)| (format!("{a:?}"), fonts.layout_box(&ui, PARAGRAPH_SIZE, PARAGRAPH, BOX_WIDTH, &drawing::box_options(*a)), BOX_WIDTH)).collect();
            boxes.push(("label".to_string(), fonts.layout_box(&ui, LABEL_SIZE, LABEL, LABEL_BOX.2, &drawing::label_options()), LABEL_BOX.2));
            let mut ok = true;
            for (name, l, width) in &boxes {
                // A quad may reach one pixel past the ink for its anti-aliased edge.
                match l.ink_bounds(0.0, 0.0) {
                    Some(ink) => {
                        let inside = ink.x >= -1.0 && ink.right() <= width + 1.0 && ink.y >= -1.0 && ink.bottom() <= l.height + 1.0;
                        ok &= inside;
                        out.push(format!("{name}: ink {:.2}..{:.2} x {:.2}..{:.2} in {width} x {:.2}", ink.x, ink.right(), ink.y, ink.bottom(), l.height));
                    }
                    None => {
                        ok = false;
                        out.push(format!("{name}: no glyphs"));
                    }
                }
            }
            verdict(ok, out.join("; "))
        })
        .await;

    report
        .run("drawing: the label shrinks to fit one line", async {
            let mut fonts = host.fonts();
            let ui = crate::games::hud::ui();
            let l = fonts.layout_box(&ui, LABEL_SIZE, LABEL, LABEL_BOX.2, &drawing::label_options());
            let larger = fonts.layout_box(&ui, l.size + 0.25, LABEL, LABEL_BOX.2, &codebrix_gameengine::draw::TextBoxOptions { shrink_to_fit: None, ..drawing::label_options() });
            verdict(l.fits && l.line_count() == 1 && l.size < LABEL_SIZE && l.size >= LABEL_MIN_SIZE && l.content_width <= LABEL_BOX.2 && !larger.fits, format!("size {:.3} px (asked {LABEL_SIZE}, at least {LABEL_MIN_SIZE}), {} line, {:.2} px of {} wide; a quarter pixel larger does not fit: {}", l.size, l.line_count(), l.content_width, LABEL_BOX.2, !larger.fits))
        })
        .await;

    report
        .run("drawing: Linear and NearestNeighbor presentation differ", async {
            host.with_game(|g: &mut Drawing, _| g.hits.clear());
            set_filter(&host, RenderScalingFilter::Linear);
            web::sleep_ms(200.0).await;
            let linear = pixels_after_frame(BOX_ID).await;
            set_filter(&host, RenderScalingFilter::NearestNeighbor);
            web::sleep_ms(200.0).await;
            let nearest = pixels_after_frame(BOX_ID).await;
            set_filter(&host, RenderScalingFilter::Linear);
            match (linear, nearest) {
                (Some(a), Some(b)) => verdict(b.colours < a.colours, format!("distinct colours: Linear {}, NearestNeighbor {} (nearest keeps the playfield's own colours, linear mixes neighbours)", a.colours, b.colours)),
                _ => Err("the pixels could not be read".to_string()),
            }
        })
        .await;

    report
        .run("drawing: letterbox bars around a 4:3 playfield", async {
            host.with_engine(|e| {
                e.set_render_resolution(RenderResolution::Fixed { width: 240, height: 180 });
            });
            web::sleep_ms(300.0).await;
            let Some(canvas) = canvas_in(BOX_ID) else { return Err("no canvas".to_string()) };
            let (w, h) = (canvas.width(), canvas.height());
            let bar = pixel_at(BOX_ID, 3, h / 2).await;
            let inside = pixel_at(BOX_ID, w / 2 - w / 8, 4).await;
            let bars = host.with_engine(|e| e.presentation().device_transform().bars().len()).unwrap_or(0);
            host.with_engine(|e| {
                e.set_render_resolution(RenderResolution::Fixed { width: drawing::WIDTH, height: drawing::HEIGHT });
            });
            let clear = host.with_engine(|e| e.config().clear_color).unwrap_or_default();
            let near = |p: Option<[u8; 4]>, r: u8, g: u8, b: u8| p.is_some_and(|p| (p[0] as i32 - r as i32).abs() < 12 && (p[1] as i32 - g as i32).abs() < 12 && (p[2] as i32 - b as i32).abs() < 12);
            // The canvas holds sRGB-encoded colours: the clear and backdrop colours are sRGB values too.
            verdict(bars == 2 && near(bar, clear.r, clear.g, clear.b) && near(inside, BACKDROP.r, BACKDROP.g, BACKDROP.b), format!("{bars} bars; a pixel at the left edge {bar:?} (the clear colour {:?}), one inside the playfield {inside:?} (the backdrop {:?})", (clear.r, clear.g, clear.b), (BACKDROP.r, BACKDROP.g, BACKDROP.b)))
        })
        .await;

    shown.hide();
}
