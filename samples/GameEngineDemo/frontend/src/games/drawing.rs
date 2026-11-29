//! DRAWING: everything a draw list can hold, drawn through the renderer over the sprite batch - pictures from
//! Kenney's texture atlas (rotated, tinted, faded), rectangles (rounded, outlined), circles, lines, polygons,
//! transforms, a clip, the three blend modes, a render target drawn into and then shown twice, text at several
//! sizes (and a character the font lacks: its `.notdef` box, reported once), letterboxing with Linear or
//! NearestNeighbor presentation, HIT REGIONS: a click on one of the three coloured shapes names it, and
//! TEXT BOXES under the rest: one paragraph wrapped in three boxes (left, centre and right aligned) and a
//! label shrunk to fit its box.

use codebrix_gameengine::draw::{BlendMode, CircleOptions, DrawList, ImageOptions, PolygonOptions, RectangleOptions, TextAlign, TextBoxOptions, TextOptions};
use codebrix_gameengine::ids::RenderTargetId;
use codebrix_gameengine::input::mouse::{MouseButton, MouseEventKind};
use codebrix_gameengine::math::{Color, RectangleF, Transform2D, Vector2};
use codebrix_gameengine::presentation::{RenderResolution, RenderScalingFilter};
use codebrix_gameengine::{Engine, EngineConfiguration, FixedUpdateStep, FrameTime, Game};

use super::hud;
use crate::games::first_run::SHEET;

/// The playfield (small on purpose: the presentation scales it up, so Linear and NearestNeighbor differ).
pub const WIDTH: u32 = 320;
/// Its height (the text boxes are below y 180).
pub const HEIGHT: u32 = 256;
/// The paragraph each of the three text boxes wraps.
pub const PARAGRAPH: &str = "A text box wraps its words to the width of the box, measured in the real font, and sets each line left, centre or right.";
/// The paragraph's size in pixels.
pub const PARAGRAPH_SIZE: f32 = 7.0;
/// The three text boxes: alignment and left edge (all at y [`BOX_TOP`], [`BOX_WIDTH`] wide).
pub const BOXES: [(TextAlign, f32); 3] = [(TextAlign::Left, 8.0), (TextAlign::Center, 112.0), (TextAlign::Right, 216.0)];
/// The text boxes' top.
pub const BOX_TOP: f32 = 184.0;
/// The text boxes' width.
pub const BOX_WIDTH: f32 = 96.0;
/// The label shrunk to fit its box (one line).
pub const LABEL: &str = "This label shrinks until it fits on one line";
/// The label's box: left, top, width; asked for at [`LABEL_SIZE`], never smaller than [`LABEL_MIN_SIZE`].
pub const LABEL_BOX: (f32, f32, f32) = (8.0, 232.0, 150.0);
/// The size the label asks for.
pub const LABEL_SIZE: f32 = 16.0;
/// The smallest size it may shrink to.
pub const LABEL_MIN_SIZE: f32 = 5.0;

/// The options of the paragraph box of one alignment.
pub fn box_options(align: TextAlign) -> TextBoxOptions {
    TextBoxOptions { align, ..TextBoxOptions::default() }
}

/// The options of the shrink-to-fit label.
pub fn label_options() -> TextBoxOptions {
    TextBoxOptions { align: TextAlign::Center, max_lines: Some(1), shrink_to_fit: Some(LABEL_MIN_SIZE), ..TextBoxOptions::default() }
}
/// The text with a character Roboto has no glyph for (U+2603 SNOWMAN).
pub const MISSING_GLYPH_TEXT: &str = "Missing: \u{2603}";
/// The three shapes with hit regions: id and centre.
pub const SHAPES: [(&str, f32, f32); 3] = [("red", 30.0, 150.0), ("green", 75.0, 150.0), ("blue", 120.0, 150.0)];

/// The playfield's backdrop colour.
pub const BACKDROP: Color = Color::rgb(16, 24, 48);

/// The engine's configuration: 320 x 180 letterboxed into the canvas; starts at once (no sound on this page).
pub fn configuration(filter: RenderScalingFilter) -> EngineConfiguration {
    EngineConfiguration { render_resolution: RenderResolution::Fixed { width: WIDTH, height: HEIGHT }, scaling_filter: filter, wait_for_start_action: false, clear_color: Color::rgb(40, 20, 50), ..EngineConfiguration::default() }
}

/// The game.
#[derive(Default)]
pub struct Drawing {
    list: DrawList,
    target: Option<RenderTargetId>,
    angle: f32,
    /// The hit regions clicked, in order.
    pub hits: Vec<String>,
    /// Clicks that hit no region.
    pub misses: u32,
    /// The last click's playfield position.
    pub last_click: Option<Vector2>,
}

fn star(cx: f32, cy: f32, r: f32, points: usize) -> Vec<Vector2> {
    (0..points * 2).map(|i| {
        let a = i as f32 * std::f32::consts::PI / points as f32 - std::f32::consts::FRAC_PI_2;
        let rr = if i % 2 == 0 { r } else { r * 0.5 };
        Vector2::new(cx + rr * a.cos(), cy + rr * a.sin())
    }).collect()
}

impl Game for Drawing {
    fn on_fixed_update(&mut self, engine: &mut Engine, step: FixedUpdateStep) {
        self.angle += 45.0 * step.delta_seconds as f32;
        if self.target.is_none() {
            self.target = engine.managers.textures.create_render_target(64, 64).ok();
        }
        // A click: which hit region of the last frame's lists is under it.
        for event in engine.input.mouse.events().to_vec() {
            if event.kind == MouseEventKind::ButtonPressed(MouseButton::Left) {
                self.last_click = Some(event.position);
                match engine.frame_output().hit_test(event.position.x, event.position.y) {
                    Some(region) => self.hits.push(region.id),
                    None => self.misses += 1,
                }
            }
        }
    }

    fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        let images = &engine.managers.images;
        let l = &mut self.list;
        l.clear();
        // The playfield's own backdrop (the letterbox bars around it are the clear colour).
        let size = engine.render_size().unwrap_or(codebrix_gameengine::math::Size::new(WIDTH as i32, HEIGHT as i32));
        l.rectangle(size.width as f32 / 2.0, size.height as f32 / 2.0, size.width as f32, size.height as f32, BACKDROP, RectangleOptions::default());
        // Pictures from the atlas: plain, rotated, tinted, faded.
        l.image(images, SHEET, Some("playerShip1_blue.png"), 30.0, 30.0, 40.0, 30.0, ImageOptions::default());
        l.image(images, SHEET, Some("enemyRed1.png"), 75.0, 30.0, 36.0, 30.0, ImageOptions { rotation: self.angle, ..ImageOptions::default() });
        l.image(images, SHEET, Some("meteorBrown_big1.png"), 120.0, 30.0, 40.0, 34.0, ImageOptions { tint: Color::rgb(120, 255, 120), ..ImageOptions::default() });
        l.image(images, SHEET, Some("ufoYellow.png"), 165.0, 30.0, 30.0, 30.0, ImageOptions { alpha: 0.4, ..ImageOptions::default() });
        // Shapes: a rounded, outlined rectangle, circles, a line, a polygon.
        l.rectangle(30.0, 75.0, 44.0, 26.0, Color::rgb(30, 120, 200), RectangleOptions { stroke: Color::WHITE, stroke_width: 2.0, corner_radius: 6.0, ..RectangleOptions::default() });
        l.circle(75.0, 75.0, 13.0, Color::rgb(240, 180, 40), CircleOptions { stroke: Color::rgb(120, 60, 0), stroke_width: 2.0, ..CircleOptions::default() });
        l.line(Vector2::new(100.0, 62.0), Vector2::new(140.0, 88.0), Color::rgb(255, 120, 160), 3.0, 1.0);
        l.polygon(&star(165.0, 75.0, 15.0, 5), Color::rgb(250, 230, 90), PolygonOptions { stroke: Color::rgb(180, 120, 0), stroke_width: 1.0, ..PolygonOptions::default() });
        // A transform: a group of squares turning about a point.
        l.push_transform(Transform2D::rotation_degrees_about(self.angle * 0.5, Vector2::new(215.0, 75.0)));
        for (dx, dy) in [(-10.0, -10.0), (10.0, -10.0), (-10.0, 10.0), (10.0, 10.0)] {
            l.rectangle(215.0 + dx, 75.0 + dy, 12.0, 12.0, Color::rgb(90, 220, 160), RectangleOptions::default());
        }
        l.pop_transform();
        // A clip: a bar sliding through a window shows only inside it.
        l.rectangle(270.0, 75.0, 44.0, 28.0, Color::rgb(20, 20, 30), RectangleOptions { stroke: Color::rgb(150, 150, 150), stroke_width: 1.0, ..RectangleOptions::default() });
        l.push_clip(RectangleF::new(248.0, 61.0, 44.0, 28.0));
        let x = 240.0 + (self.angle * 0.8) % 70.0;
        l.rectangle(x, 75.0, 16.0, 40.0, Color::rgb(255, 80, 80), RectangleOptions::default());
        l.pop_clip();
        // Blend modes: additive lights and a multiplied shade.
        l.set_blend(BlendMode::Additive);
        for (cx, c) in [(205.0, Color::rgb(160, 0, 0)), (219.0, Color::rgb(0, 160, 0)), (212.0, Color::rgb(0, 0, 160))] {
            l.circle(cx, 30.0 + if cx == 212.0 { 10.0 } else { 0.0 }, 13.0, c, CircleOptions::default());
        }
        l.set_blend(BlendMode::Multiply);
        l.rectangle(250.0, 30.0, 30.0, 40.0, Color::rgb(255, 160, 80), RectangleOptions::default());
        l.set_blend(BlendMode::Alpha);
        l.image(images, SHEET, Some("playerShip2_orange.png"), 250.0, 30.0, 24.0, 18.0, ImageOptions::default());
        // A render target: a small scene drawn into it, its picture then drawn twice.
        if let Some(target) = self.target {
            l.begin_target(target, Some(Color::rgb(10, 30, 60)));
            l.circle(32.0, 32.0, 20.0, Color::rgb(80, 160, 255), CircleOptions::default());
            l.push_transform(Transform2D::rotation_degrees_about(-self.angle, Vector2::new(32.0, 32.0)));
            l.rectangle(32.0, 32.0, 30.0, 6.0, Color::WHITE, RectangleOptions::default());
            l.pop_transform();
            l.end_target();
            l.image_target(target, 295.0, 22.0, 32.0, 32.0, ImageOptions::default());
            l.image_target(target, 295.0, 125.0, 48.0, 48.0, ImageOptions { rotation: 15.0, ..ImageOptions::default() });
        }
        // Text at several sizes, and a character the font lacks.
        let ui = hud::ui();
        let mut y = 102.0;
        for size in [7.0, 10.0, 14.0] {
            l.text(&format!("Text {size:.0} px"), 190.0, y, &ui, size, Color::WHITE, TextOptions { align: codebrix_gameengine::draw::TextAlign::Left, ..TextOptions::default() });
            y += size + 3.0;
        }
        l.text("Big 22", 230.0, 160.0, &ui, 22.0, Color::YELLOW, TextOptions { rotation: -8.0, ..TextOptions::default() });
        l.text(MISSING_GLYPH_TEXT, 150.0, 172.0, &ui, 9.0, Color::rgb(255, 200, 200), TextOptions::default());
        // The three shapes with hit regions.
        for (id, cx, cy) in SHAPES {
            let colour = match id { "red" => Color::rgb(220, 60, 60), "green" => Color::rgb(60, 200, 90), _ => Color::rgb(70, 110, 230) };
            let hit = self.hits.last().map(String::as_str) == Some(id);
            l.rectangle(cx, cy, 36.0, 24.0, colour, RectangleOptions { stroke: if hit { Color::WHITE } else { Color::TRANSPARENT }, stroke_width: 2.0, corner_radius: 4.0, ..RectangleOptions::default() });
            l.hit_region(cx, cy, 36.0, 24.0, id);
        }
        hud::line(l, &format!("hit {}", self.hits.last().map(String::as_str).unwrap_or("-")), 6.0, 125.0, 9.0, Color::WHITE);
        // Text boxes: the same paragraph in each alignment (the box outlined), and a label shrunk to fit.
        for (align, x) in BOXES {
            l.rectangle(x + BOX_WIDTH / 2.0, BOX_TOP + 18.0, BOX_WIDTH + 2.0, 38.0, Color::rgb(28, 40, 72), RectangleOptions { stroke: Color::rgb(90, 110, 160), stroke_width: 1.0, ..RectangleOptions::default() });
            l.text_box(PARAGRAPH, x, BOX_TOP, BOX_WIDTH, &ui, PARAGRAPH_SIZE, Color::WHITE, box_options(align));
        }
        let (lx, ly, lw) = LABEL_BOX;
        l.rectangle(lx + lw / 2.0, ly + 9.0, lw + 2.0, 20.0, Color::rgb(28, 40, 72), RectangleOptions { stroke: Color::rgb(90, 110, 160), stroke_width: 1.0, ..RectangleOptions::default() });
        l.text_box(LABEL, lx, ly, lw, &ui, LABEL_SIZE, Color::rgb(255, 220, 120), label_options());
        let snapshot = l.publish();
        engine.submit(10, snapshot);
    }
}
