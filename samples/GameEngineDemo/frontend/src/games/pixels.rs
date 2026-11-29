//! PIXELS: test patches whose colours are known in advance, for the self-test to READ off the canvas - a tinted
//! image, alpha, Additive and Multiply, render targets (premultiplied pictures) drawn under each blend and with a
//! tint, a target drawn into only ONCE (it must still be there later: after the canvas is mounted again too), and a
//! clip under a transform. Nothing here is a look: each patch is one flat colour the arithmetic predicts.
//!
//! The playfield is 160 x 90, NearestNeighbor with whole-number scaling, so a patch's centre is many device pixels
//! from its edges. Every patch is 12 x 12 at a known centre ([`PATCHES`]) on its own background.

use codebrix_gameengine::draw::{BlendMode, DrawList, ImageOptions, ImageRegion, RectangleOptions};
use codebrix_gameengine::ids::{RenderTargetId, TextureId};
use codebrix_gameengine::math::{Color, RectangleF, Transform2D, Vector2};
use codebrix_gameengine::presentation::{RenderResolution, RenderScalingFilter};
use codebrix_gameengine::{Engine, EngineConfiguration, FixedUpdateStep, FrameTime, Game};

/// The playfield's width.
pub const WIDTH: u32 = 160;
/// Its height.
pub const HEIGHT: u32 = 90;

/// A patch: its name, its centre, and the colour expected there (sRGB, 0..255).
pub type Patch = (&'static str, f32, f32);

/// The patches the self-test reads, by name and centre (row 1: plain drawing; row 2: render targets; row 3: the clip).
pub const PATCHES: [Patch; 11] = [
    ("tint", 15.0, 15.0),
    ("alpha", 35.0, 15.0),
    ("additive", 55.0, 15.0),
    ("multiply", 75.0, 15.0),
    ("target-alpha", 15.0, 40.0),
    ("target-additive", 35.0, 40.0),
    ("target-multiply", 55.0, 40.0),
    ("target-additive-tint", 75.0, 40.0),
    ("target-once", 95.0, 40.0),
    ("clip-inside", 14.0, 64.0),
    ("clip-outside", 27.0, 72.0),
];

/// The tint of the tinted image.
pub const TINT: Color = Color::rgb(200, 100, 50);
/// The grey the additive patches are drawn on (sRGB 124 is linear 0.2).
pub const ADD_BACKGROUND: u8 = 124;

/// The engine's configuration: 160 x 90, hard pixel edges, starts at once.
pub fn configuration() -> EngineConfiguration {
    EngineConfiguration {
        render_resolution: RenderResolution::Fixed { width: WIDTH, height: HEIGHT },
        scaling_filter: RenderScalingFilter::NearestNeighbor,
        integer_scaling: true,
        wait_for_start_action: false,
        clear_color: Color::rgb(0, 0, 0),
        ..EngineConfiguration::default()
    }
}

/// The game.
#[derive(Default)]
pub struct Pixels {
    list: DrawList,
    white: Option<TextureId>,
    /// Half-covered white (premultiplied 0.5 everywhere), drawn into every frame.
    half_white: Option<RenderTargetId>,
    /// Half-covered black.
    half_black: Option<RenderTargetId>,
    /// Opaque white, drawn into in ONE frame only.
    once: Option<RenderTargetId>,
    once_drawn: bool,
    /// A host clone, for the self-test's check that host calls made from inside a callback answer (never panic).
    pub host: Option<codebrix_gameengine::browser::GameHost>,
    /// What those calls answered: (calls, layers seen, audio seen, fonts with "ui").
    pub host_calls: (u32, bool, bool, bool),
}

const SIDE: f32 = 12.0;

impl Pixels {
    fn patch(l: &mut DrawList, x: f32, y: f32, background: Color) {
        l.rectangle(x, y, SIDE + 4.0, SIDE + 4.0, background, RectangleOptions::default());
    }
}

impl Game for Pixels {
    fn on_fixed_update(&mut self, engine: &mut Engine, _step: FixedUpdateStep) {
        let t = &mut engine.managers.textures;
        if self.white.is_none() {
            self.white = t.register_rgba("pixels-white", 4, 4, vec![255; 64]).ok();
            self.half_white = t.create_render_target(16, 16).ok();
            self.half_black = t.create_render_target(16, 16).ok();
            self.once = t.create_render_target(16, 16).ok();
        }
        if let Some(host) = self.host.as_ref() {
            // Called while the host runs this very callback (it is busy): they must answer, not panic.
            let layers = host.layers().is_some();
            let audio = host.audio().is_some();
            let fonts = host.fonts().contains("ui");
            let _ = host.stats();
            self.host_calls = (self.host_calls.0 + 1, layers, audio, fonts);
        }
    }

    fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        let (Some(white), Some(hw), Some(hb), Some(once)) = (self.white, self.half_white, self.half_black, self.once) else { return };
        let l = &mut self.list;
        l.clear();
        let full = |l: &mut DrawList, c: Color, alpha: f32| l.rectangle(8.0, 8.0, 16.0, 16.0, c, RectangleOptions { alpha, ..RectangleOptions::default() });
        // The targets: half-covered white and black, every frame; opaque white ONCE.
        l.begin_target(hw, Some(Color::TRANSPARENT));
        full(l, Color::WHITE, 0.5);
        l.end_target();
        l.begin_target(hb, Some(Color::TRANSPARENT));
        full(l, Color::BLACK, 0.5);
        l.end_target();
        if !self.once_drawn {
            l.begin_target(once, Some(Color::TRANSPARENT));
            full(l, Color::WHITE, 1.0);
            l.end_target();
            self.once_drawn = true;
        }
        let grey = Color::rgb(ADD_BACKGROUND, ADD_BACKGROUND, ADD_BACKGROUND);
        let region = ImageRegion::new(white, RectangleF::new(0.0, 0.0, 4.0, 4.0));
        let at = |name: &str| PATCHES.iter().find(|p| p.0 == name).map(|p| (p.1, p.2)).unwrap_or_default();
        // Row 1.
        let (x, y) = at("tint");
        Self::patch(l, x, y, Color::BLACK);
        l.image_region(region, x, y, SIDE, SIDE, ImageOptions { tint: TINT, ..ImageOptions::default() });
        let (x, y) = at("alpha");
        Self::patch(l, x, y, Color::BLACK);
        l.rectangle(x, y, SIDE, SIDE, Color::WHITE, RectangleOptions { alpha: 0.5, ..RectangleOptions::default() });
        let (x, y) = at("additive");
        Self::patch(l, x, y, grey);
        l.set_blend(BlendMode::Additive);
        l.rectangle(x, y, SIDE, SIDE, Color::rgb(255, 0, 0), RectangleOptions { alpha: 0.5, ..RectangleOptions::default() });
        l.set_blend(BlendMode::Alpha);
        let (x, y) = at("multiply");
        Self::patch(l, x, y, Color::WHITE);
        l.set_blend(BlendMode::Multiply);
        // sRGB 188 is linear 0.5; the alpha 0.3 must NOT fade a multiply.
        l.rectangle(x, y, SIDE, SIDE, Color::rgb(188, 188, 188), RectangleOptions { alpha: 0.3, ..RectangleOptions::default() });
        l.set_blend(BlendMode::Alpha);
        // Row 2: the targets' premultiplied pictures.
        let (x, y) = at("target-alpha");
        Self::patch(l, x, y, Color::BLACK);
        l.image_target(hw, x, y, SIDE, SIDE, ImageOptions::default());
        let (x, y) = at("target-additive");
        Self::patch(l, x, y, grey);
        l.set_blend(BlendMode::Additive);
        l.image_target(hw, x, y, SIDE, SIDE, ImageOptions::default());
        l.set_blend(BlendMode::Alpha);
        let (x, y) = at("target-multiply");
        Self::patch(l, x, y, Color::WHITE);
        l.set_blend(BlendMode::Multiply);
        l.image_target(hb, x, y, SIDE, SIDE, ImageOptions::default());
        l.set_blend(BlendMode::Alpha);
        let (x, y) = at("target-additive-tint");
        Self::patch(l, x, y, Color::BLACK);
        l.set_blend(BlendMode::Additive);
        l.image_target(hw, x, y, SIDE, SIDE, ImageOptions { alpha: 0.5, ..ImageOptions::default() });
        l.set_blend(BlendMode::Alpha);
        let (x, y) = at("target-once");
        Self::patch(l, x, y, Color::BLACK);
        l.image_target(once, x, y, SIDE, SIDE, ImageOptions::default());
        // Row 3: a clip under a transform - x2 about (10, 60): the clip (0..4, 0..4 local) covers 10..18, 60..68; a
        // white square of local -4..12 would cover 2..34, 52..84 without it.
        l.rectangle(20.0, 70.0, 40.0, 40.0, Color::BLACK, RectangleOptions::default());
        l.push_transform(Transform2D::scale(Vector2::new(2.0, 2.0)).then(Transform2D::translation(Vector2::new(10.0, 60.0))));
        l.push_clip(RectangleF::new(0.0, 0.0, 4.0, 4.0));
        l.rectangle(4.0, 4.0, 16.0, 16.0, Color::WHITE, RectangleOptions::default());
        l.pop_clip();
        l.pop_transform();
        let snapshot = l.publish();
        engine.submit(0, snapshot);
    }
}

/// The colour expected at a patch (sRGB 0..255), from the blending arithmetic in LINEAR light.
pub fn expected(name: &str) -> [u8; 3] {
    let to_srgb = |v: f32| -> u8 {
        let v = v.clamp(0.0, 1.0);
        let s = if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
        (s * 255.0).round() as u8
    };
    let grey = Color::rgb(ADD_BACKGROUND, 0, 0).to_linear_straight()[0];
    let g = |v: f32| [to_srgb(v); 3];
    match name {
        "tint" => [TINT.r, TINT.g, TINT.b],
        // White at alpha 0.5 over black.
        "alpha" => g(0.5),
        // Red at alpha 0.5 added: dst + src * a.
        "additive" => [to_srgb(grey + 0.5), to_srgb(grey), to_srgb(grey)],
        // Linear 0.5 times white, the alpha not fading it.
        "multiply" => g(0.5),
        // The premultiplied half-white target over black: 0.5.
        "target-alpha" => g(0.5),
        // ... added once (a straight Additive would add 0.25).
        "target-additive" => g(grey + 0.5),
        // Half-covered black multiplied over white: half as bright (a plain Multiply of premultiplied texels: black).
        "target-multiply" => g(0.5),
        // The half-white target added with alpha 0.5: 0.25.
        "target-additive-tint" => g(0.25),
        "target-once" => g(1.0),
        "clip-inside" => g(1.0),
        "clip-outside" => g(0.0),
        _ => [0, 0, 0],
    }
}
