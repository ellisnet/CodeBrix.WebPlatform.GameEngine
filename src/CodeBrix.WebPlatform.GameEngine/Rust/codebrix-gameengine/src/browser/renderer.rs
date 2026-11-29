//! [`GameRenderer`]: the renderer contract of [`crate::draw`] carried out over the graphics
//! crate's `SpriteBatch`. All the decisions are the browser-free
//! [`crate::browser_support::render_plan`]; this file keeps the GPU textures (one per texture of
//! the engine's registry, one per render target, one for the glyph atlas) and records the plan's
//! passes and batches into the canvas frame's encoder.

use std::collections::{HashMap, HashSet};

use codebrix_webgpu::glam::{Affine2, Vec2};
use codebrix_webgpu::{wgpu, CanvasFrame};
use codebrix_webgpu_graphics::{BlendPreset, CircleOptions, Color4, GpuTexture, GraphicsContext, GraphicsException, RectangleF as GfxRect, RenderTextureOptions, RgbaTextureOptions, SpriteBatch, SpriteBatchBeginOptions};

use super::text::GameFonts;
use crate::browser_support::render_plan::{PassTarget, PlanBlend, PlanItem, PlanScreen, PlanTexture, RenderPlan};
use crate::browser_support::text_atlas::{build_consistent_render_plan, TextAtlasPolicy};
use crate::engine::Engine;
use crate::ids::{RenderTargetId, TextureId};
use crate::logging;
use crate::math::{RectangleF, Size, Transform2D, Vector2};

/// The format of the engine's render targets (premultiplied linear colour, stored sRGB-encoded).
pub const RENDER_TARGET_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

/// What one frame drew (for a self-test or a statistics line).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RenderStats {
    /// Render passes recorded.
    pub passes: usize,
    /// Sprite-batch runs (begin / end pairs).
    pub batches: usize,
    /// Items drawn.
    pub items: usize,
    /// Indexed draws the batch recorded.
    pub draw_calls: usize,
    /// Textures uploaded this frame.
    pub uploads: usize,
}

/// The engine's renderer over the sprite batch (made by the engine layer when the canvas is
/// prepared).
pub struct GameRenderer {
    context: GraphicsContext,
    batch: SpriteBatch,
    textures: HashMap<TextureId, GpuTexture>,
    targets: HashMap<RenderTargetId, (GpuTexture, Size)>,
    fresh_targets: HashSet<RenderTargetId>,
    glyphs: Option<GpuTexture>,
    text_policy: TextAtlasPolicy,
    last: RenderStats,
}

fn rect(r: RectangleF) -> GfxRect {
    GfxRect::new(r.x, r.y, r.width, r.height)
}

fn v(p: Vector2) -> Vec2 {
    Vec2::new(p.x, p.y)
}

fn color(c: [f32; 4]) -> Color4 {
    Color4::new(c[0], c[1], c[2], c[3])
}

/// The engine's row-vector transform as glam's `Affine2` (the same mapping of points).
pub fn affine(t: Transform2D) -> Affine2 {
    Affine2::from_cols_array(&[t.m11, t.m12, t.m21, t.m22, t.dx, t.dy])
}

fn preset(blend: PlanBlend) -> BlendPreset {
    match blend {
        PlanBlend::Alpha => BlendPreset::AlphaBlend,
        PlanBlend::PremultipliedAlpha => BlendPreset::PremultipliedAlpha,
        PlanBlend::Additive => BlendPreset::Additive,
        PlanBlend::Multiply => BlendPreset::Multiply,
        PlanBlend::PremultipliedAdditive => BlendPreset::PremultipliedAdditive,
        PlanBlend::PremultipliedMultiply => BlendPreset::PremultipliedMultiply,
    }
}

impl GameRenderer {
    /// A renderer on the canvas's device.
    pub fn new(context: GraphicsContext) -> Result<GameRenderer, GraphicsException> {
        let batch = SpriteBatch::new(&context)?;
        Ok(GameRenderer { context, batch, textures: HashMap::new(), targets: HashMap::new(), fresh_targets: HashSet::new(), glyphs: None, text_policy: TextAtlasPolicy::default(), last: RenderStats::default() })
    }

    /// The graphics context it draws with.
    pub fn context(&self) -> &GraphicsContext {
        &self.context
    }

    /// What the last frame drew.
    pub fn last_stats(&self) -> RenderStats {
        self.last
    }

    /// The text raster policy (its factor falls below 1 when a frame's text did not fit the
    /// glyph atlas; frames drawn without their text are counted).
    pub fn text_policy(&self) -> TextAtlasPolicy {
        self.text_policy
    }

    /// The GPU texture of an engine texture (a game that draws with the graphics crate itself can
    /// reuse what the engine uploaded).
    pub fn texture(&self, id: TextureId) -> Option<&GpuTexture> {
        self.textures.get(&id)
    }

    /// The GPU texture of a render target (once it was drawn into or from).
    pub fn render_target(&self, id: RenderTargetId) -> Option<&GpuTexture> {
        self.targets.get(&id).map(|(t, _)| t)
    }

    /// Takes the registry's uploads and removals (the renderer contract, step 1).
    fn sync_textures(&mut self, engine: &mut Engine) -> usize {
        let registry = &mut engine.managers.textures;
        for id in registry.take_removed() {
            if let Some(t) = self.textures.remove(&id) {
                self.batch.forget(&t);
            }
        }
        for id in registry.take_removed_render_targets() {
            if let Some((t, _)) = self.targets.remove(&id) {
                self.batch.forget(&t);
            }
            self.fresh_targets.remove(&id);
        }
        let uploads = registry.take_uploads();
        let count = uploads.len();
        for u in uploads {
            if let Some(existing) = self.textures.get(&u.id) {
                if existing.width() == u.width && existing.height() == u.height {
                    if let Err(e) = existing.write_rgba(&u.rgba) {
                        logging::warn(&format!("texture {} could not be updated: {e}", u.id.0));
                    }
                    continue;
                }
            }
            match self.context.create_texture_from_rgba(u.width, u.height, &u.rgba, RgbaTextureOptions { mipmaps: false, srgb: true, label: Some(format!("engine texture {}", u.id.0)) }) {
                Ok(t) => {
                    if let Some(old) = self.textures.insert(u.id, t) {
                        self.batch.forget(&old);
                    }
                }
                Err(e) => logging::warn(&format!("texture {} ({} x {}) could not be made: {e}", u.id.0, u.width, u.height)),
            }
        }
        count
    }

    /// Takes the textures handed over with [`super::adopt_render_target`] as the GPU textures of
    /// their render targets (kept until the target is removed or resized).
    fn sync_adopted(&mut self, engine: &mut Engine) {
        for (id, texture) in super::adopted::take_adopted(engine) {
            let Some(size) = engine.managers.textures.render_target_size(id) else { continue };
            self.fresh_targets.remove(&id);
            if let Some((old, _)) = self.targets.insert(id, (texture, size)) {
                self.batch.forget(&old);
            }
        }
    }

    /// Makes (or makes again, at a new size) the GPU render targets the plan uses.
    fn sync_targets(&mut self, plan: &RenderPlan) {
        for (&id, &size) in &plan.targets {
            let ok = self.targets.get(&id).is_some_and(|(_, s)| *s == size);
            if ok {
                continue;
            }
            match self.context.create_render_texture(size.width as u32, size.height as u32, RenderTextureOptions { format: RENDER_TARGET_FORMAT, label: Some(format!("engine render target {}", id.0)) }) {
                Ok(t) => {
                    if let Some((old, _)) = self.targets.insert(id, (t, size)) {
                        self.batch.forget(&old);
                    }
                    self.fresh_targets.insert(id);
                }
                Err(e) => {
                    logging::warn_once(&format!("render-target-make-{}", id.0), &format!("render target {} ({} x {}) could not be made: {e}", id.0, size.width, size.height));
                }
            }
        }
    }

    /// Keeps the glyph atlas texture current.
    fn sync_glyphs(&mut self, fonts: &GameFonts) {
        let context = self.context.clone();
        let mut remade = None;
        fonts.with_atlas(|atlas| {
            if atlas.glyph_count() == 0 && self.glyphs.is_none() {
                return;
            }
            let fits = self.glyphs.as_ref().is_some_and(|t| t.width() == atlas.width() && t.height() == atlas.height());
            if fits {
                if let Some(t) = self.glyphs.as_ref() {
                    if let Err(e) = atlas.upload_to(context.queue(), t.handle()) {
                        logging::warn_once("glyph-atlas-upload", &format!("the glyph atlas could not be uploaded: {e}"));
                    }
                }
            } else {
                match context.create_texture_from_rgba(atlas.width(), atlas.height(), atlas.pixels(), RgbaTextureOptions { mipmaps: false, srgb: false, label: Some("engine glyph atlas".to_string()) }) {
                    Ok(t) => {
                        let _ = atlas.take_dirty();
                        remade = Some(t);
                    }
                    Err(e) => {
                        logging::warn_once("glyph-atlas-make", &format!("the glyph atlas texture could not be made: {e}"));
                    }
                }
            }
        });
        if let Some(t) = remade {
            if let Some(old) = self.glyphs.replace(t) {
                self.batch.forget(&old);
            }
        }
    }

    /// Draws the engine's frame output into the canvas frame (call it after `run_frame`).
    pub fn draw(&mut self, frame: &mut CanvasFrame<'_>, engine: &mut Engine, fonts: &mut GameFonts) -> RenderStats {
        let uploads = self.sync_textures(engine);
        self.sync_adopted(engine);
        let presentation = engine.presentation().device_transform();
        fonts.set_raster_scale(presentation.scale);
        let screen = PlanScreen::new(frame.info.width, frame.info.height, presentation);
        let plan = {
            let output = engine.frame_output();
            let frames = &engine.managers.tilesheets;
            let registry = &engine.managers.textures;
            let targets = |id: RenderTargetId| registry.render_target_size(id);
            // Laid out again (smaller, if need be) until no glyph names a cell of a cleared atlas.
            let plan = build_consistent_render_plan(output, screen, frames, fonts, &targets, &mut self.text_policy);
            let _ = fonts.take_cleared();
            plan
        };
        self.sync_targets(&plan);
        self.sync_glyphs(fonts);
        self.batch.set_use_nearest_filtering(plan.nearest_filtering);
        let mut stats = RenderStats { uploads, ..RenderStats::default() };
        if let Err(e) = self.record(frame, &plan, &mut stats) {
            logging::warn_once("render-frame", &format!("the frame could not be drawn: {e}"));
        }
        self.last = stats;
        stats
    }

    fn record(&mut self, frame: &mut CanvasFrame<'_>, plan: &RenderPlan, stats: &mut RenderStats) -> Result<(), GraphicsException> {
        let context = self.context.clone();
        let mut graphics = context.begin_canvas_frame(frame, None);
        for pass in &plan.passes {
            let mut render_pass = match pass.target {
                PassTarget::Screen => graphics.begin_render_pass(None, None)?,
                PassTarget::Target(id) => {
                    let Some((texture, _)) = self.targets.get(&id) else { continue };
                    let fresh = self.fresh_targets.remove(&id);
                    let clear = pass.clear.or(if fresh { Some([0.0; 4]) } else { None }).map(color);
                    let view = texture.as_render_target();
                    graphics.begin_render_pass_to(&view, clear, None)?
                }
            };
            stats.passes += 1;
            for batch in &pass.batches {
                render_pass.set_scissor_rect(batch.scissor.x, batch.scissor.y, batch.scissor.width, batch.scissor.height);
                self.batch.begin(&render_pass, SpriteBatchBeginOptions { transform: Affine2::IDENTITY, blend: preset(batch.blend) })?;
                for item in &batch.items {
                    if self.item(item) {
                        stats.items += 1;
                    }
                }
                self.batch.end(&mut render_pass)?;
                stats.batches += 1;
                stats.draw_calls += self.batch.last_draw_call_count();
            }
            drop(render_pass);
        }
        Ok(())
    }

    /// Draws one item; false when its texture is missing.
    fn item(&mut self, item: &PlanItem) -> bool {
        let transform = match item {
            PlanItem::Image { transform, .. }
            | PlanItem::FillRect { transform, .. }
            | PlanItem::StrokeRect { transform, .. }
            | PlanItem::Triangle { transform, .. }
            | PlanItem::Line { transform, .. }
            | PlanItem::FillCircle { transform, .. }
            | PlanItem::StrokeCircle { transform, .. } => *transform,
        };
        let GameRenderer { batch, textures, targets, glyphs, .. } = self;
        let texture = match item {
            PlanItem::Image { texture, .. } => {
                let found = match *texture {
                    PlanTexture::Texture(id) => textures.get(&id),
                    PlanTexture::Glyphs(_) => glyphs.as_ref(),
                    PlanTexture::Target(id) => targets.get(&id).map(|(t, _)| t),
                };
                match found {
                    Some(t) => Some(t),
                    None => {
                        if let PlanTexture::Texture(id) = texture {
                            logging::warn_once(&format!("texture-missing-{}", id.0), &format!("texture {} has no pixels on the GPU (never uploaded): what uses it is not drawn", id.0));
                        }
                        return false;
                    }
                }
            }
            _ => None,
        };
        batch.push_transform(affine(transform));
        match item {
            PlanItem::Image { destination, source, tint, .. } => {
                if let Some(t) = texture {
                    batch.draw_region(t, rect(*destination), rect(*source), color(*tint));
                }
            }
            PlanItem::FillRect { rect: r, color: c, .. } => batch.fill_rectangle(rect(*r), color(*c)),
            PlanItem::StrokeRect { rect: r, color: c, thickness, .. } => batch.draw_rectangle(rect(*r), color(*c), *thickness),
            PlanItem::Triangle { points, color: c, .. } => batch.fill_triangle(v(points[0]), v(points[1]), v(points[2]), color(*c)),
            PlanItem::Line { from, to, color: c, thickness, .. } => batch.draw_line(v(*from), v(*to), color(*c), *thickness),
            PlanItem::FillCircle { center, radius, color: c, .. } => batch.fill_circle(v(*center), *radius, color(*c), 0),
            PlanItem::StrokeCircle { center, radius, color: c, thickness, .. } => batch.draw_circle(v(*center), *radius, color(*c), CircleOptions { thickness: *thickness, segments: 0 }),
        }
        let _ = batch.pop_transform();
        true
    }
}
