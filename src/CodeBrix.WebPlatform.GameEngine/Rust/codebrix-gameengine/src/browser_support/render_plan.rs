//! [`RenderPlan`]: one frame's drawing worked out WITHOUT a GPU - the renderer contract of
//! [`crate::draw`] turned into render passes, batches and plain sprite-batch items in the pixels
//! of each pass's target. The browser module's renderer only carries a plan out over the
//! graphics crate's `SpriteBatch` (one `begin` / `end` per [`PlanBatch`], one render pass per
//! [`PlanPass`]); everything that decides WHAT is drawn, in which order, with which blend and
//! clip, is here and tested on the host.
//!
//! THE SHAPE OF A PLAN:
//! - passes in order; each draws into the screen (the canvas) or one render target, the first
//!   pass of a target optionally clearing it; a pass on the screen always LOADS (the canvas host
//!   clears, and the letterbox colour is drawn as the frame's first item);
//! - within a pass, batches in order; a new batch starts only when the blend preset or the
//!   scissor rectangle changes, so a frame with no blend change, no clip and no render target is
//!   ONE pass and ONE batch;
//! - every item carries its own complete transform (item space to the target's pixels): the
//!   renderer pushes it, draws the item in item space, and pops it.

use std::collections::BTreeMap;

use crate::draw::text::{place_text, place_text_box, TextLayout};
use crate::draw::{fitted_size, BlendMode, DrawCommand, FrameOutput, FrameResolver, ImageSource};
use crate::ids::{RenderTargetId, TextureId};
use crate::logging;
use crate::math::{Color, RectangleF, Size, SizeF, Transform2D, Vector2};
use crate::presentation::{PresentationTransform, RenderScalingFilter};

/// The corner segments of a rounded rectangle (each corner is this many straight pieces).
pub const ROUNDED_CORNER_SEGMENTS: usize = 6;

/// What a plan item samples.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PlanTexture {
    /// A texture of the engine's texture registry (straight-alpha sRGB RGBA8).
    Texture(TextureId),
    /// A glyph atlas texture of the text facility (ids at or above
    /// [`crate::draw::text::TEXT_TEXTURE_ID_BASE`]).
    Glyphs(TextureId),
    /// A render target (premultiplied linear colour).
    Target(RenderTargetId),
}

/// How a batch blends (the graphics crate's blend presets of the same names).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlanBlend {
    /// Straight alpha (`BlendPreset::AlphaBlend`): ordinary drawing.
    Alpha,
    /// Premultiplied alpha (`BlendPreset::PremultipliedAlpha`): a render target drawn under
    /// [`BlendMode::Alpha`].
    PremultipliedAlpha,
    /// `dst + src * a` (`BlendPreset::Additive`).
    Additive,
    /// `dst * src` (`BlendPreset::Multiply`).
    Multiply,
    /// `dst + src` for a premultiplied source (`BlendPreset::PremultipliedAdditive`): a render
    /// target drawn under [`BlendMode::Additive`], with a premultiplied tint.
    PremultipliedAdditive,
    /// `dst * src + dst * (1 - a)` for a premultiplied source
    /// (`BlendPreset::PremultipliedMultiply`): a render target drawn under
    /// [`BlendMode::Multiply`] (where the target is transparent the pixel below stays).
    PremultipliedMultiply,
}

/// A scissor rectangle in whole pixels of a pass's target.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ScissorRect {
    /// Left.
    pub x: u32,
    /// Top.
    pub y: u32,
    /// Width (at least 1).
    pub width: u32,
    /// Height (at least 1).
    pub height: u32,
}

impl ScissorRect {
    /// The whole-pixel rectangle that covers `rect` (rounded outwards), cut to a target of
    /// `target_width` x `target_height`; `None` when nothing of it is left.
    pub fn covering(rect: RectangleF, target_width: u32, target_height: u32) -> Option<ScissorRect> {
        if !(rect.x.is_finite() && rect.y.is_finite() && rect.width.is_finite() && rect.height.is_finite()) {
            return None;
        }
        let left = rect.left().floor().max(0.0);
        let top = rect.top().floor().max(0.0);
        let right = rect.right().ceil().min(target_width as f32);
        let bottom = rect.bottom().ceil().min(target_height as f32);
        if right <= left || bottom <= top {
            return None;
        }
        Some(ScissorRect { x: left as u32, y: top as u32, width: (right - left) as u32, height: (bottom - top) as u32 })
    }

    /// The whole-pixel rectangle INSIDE `rect` (rounded inwards: a pixel only part covered is
    /// left out), cut to the target; `None` when no whole pixel is left. The playfield's own clip
    /// is this, so that nothing is drawn into a letterbox bar's pixels.
    pub fn inside(rect: RectangleF, target_width: u32, target_height: u32) -> Option<ScissorRect> {
        if !(rect.x.is_finite() && rect.y.is_finite() && rect.width.is_finite() && rect.height.is_finite()) {
            return None;
        }
        // A hair of tolerance: an edge computed as 49.99997 is the pixel edge 50.
        let left = (rect.left() - 1e-3).ceil().max(0.0);
        let top = (rect.top() - 1e-3).ceil().max(0.0);
        let right = (rect.right() + 1e-3).floor().min(target_width as f32);
        let bottom = (rect.bottom() + 1e-3).floor().min(target_height as f32);
        if right <= left || bottom <= top {
            return None;
        }
        Some(ScissorRect { x: left as u32, y: top as u32, width: (right - left) as u32, height: (bottom - top) as u32 })
    }

    /// The part both rectangles cover, `None` when they do not meet.
    pub fn intersection(self, other: ScissorRect) -> Option<ScissorRect> {
        let left = self.x.max(other.x);
        let top = self.y.max(other.y);
        let right = (self.x + self.width).min(other.x + other.width);
        let bottom = (self.y + self.height).min(other.y + other.height);
        (right > left && bottom > top).then(|| ScissorRect { x: left, y: top, width: right - left, height: bottom - top })
    }
}

/// One thing the sprite batch draws. Every position is in ITEM space; `transform` takes item
/// space to the pixels of the pass's target. Colours are LINEAR floats `[r, g, b, a]`: straight
/// alpha, except the tint of a [`PlanTexture::Target`] image, which is premultiplied under
/// [`PlanBlend::PremultipliedAlpha`] and [`PlanBlend::PremultipliedAdditive`] and has alpha 1
/// under [`PlanBlend::PremultipliedMultiply`] (a command's alpha does not fade a multiply).
#[derive(Clone, Debug, PartialEq)]
pub enum PlanItem {
    /// `source` (texels) of a texture into `destination` (`SpriteBatch::draw_region`).
    Image {
        /// The texture.
        texture: PlanTexture,
        /// Item space to target pixels.
        transform: Transform2D,
        /// Where it lands, in item space.
        destination: RectangleF,
        /// The texels drawn.
        source: RectangleF,
        /// The colour the texels are multiplied by.
        tint: [f32; 4],
    },
    /// A filled rectangle (`fill_rectangle`).
    FillRect {
        /// Item space to target pixels.
        transform: Transform2D,
        /// The rectangle.
        rect: RectangleF,
        /// The colour.
        color: [f32; 4],
    },
    /// A rectangle's outline inside its edge (`draw_rectangle`).
    StrokeRect {
        /// Item space to target pixels.
        transform: Transform2D,
        /// The rectangle.
        rect: RectangleF,
        /// The colour.
        color: [f32; 4],
        /// The outline's thickness.
        thickness: f32,
    },
    /// A filled triangle (`fill_triangle`).
    Triangle {
        /// Item space to target pixels.
        transform: Transform2D,
        /// The corners.
        points: [Vector2; 3],
        /// The colour.
        color: [f32; 4],
    },
    /// A line segment with butt ends (`draw_line`).
    Line {
        /// Item space to target pixels.
        transform: Transform2D,
        /// One end.
        from: Vector2,
        /// The other end.
        to: Vector2,
        /// The colour.
        color: [f32; 4],
        /// The width.
        thickness: f32,
    },
    /// A filled circle (`fill_circle`, segments from the radius).
    FillCircle {
        /// Item space to target pixels.
        transform: Transform2D,
        /// The centre.
        center: Vector2,
        /// The radius.
        radius: f32,
        /// The colour.
        color: [f32; 4],
    },
    /// A circle's outline centred on the radius (`draw_circle`).
    StrokeCircle {
        /// Item space to target pixels.
        transform: Transform2D,
        /// The centre.
        center: Vector2,
        /// The radius.
        radius: f32,
        /// The colour.
        color: [f32; 4],
        /// The outline's thickness.
        thickness: f32,
    },
}

/// Items drawn with one blend preset and one scissor rectangle (one `SpriteBatch` begin / end).
#[derive(Clone, Debug, PartialEq)]
pub struct PlanBatch {
    /// The blend preset.
    pub blend: PlanBlend,
    /// The scissor rectangle, in the target's pixels.
    pub scissor: ScissorRect,
    /// The items, in drawing order.
    pub items: Vec<PlanItem>,
}

/// Where a pass draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PassTarget {
    /// The canvas.
    Screen,
    /// A render target.
    Target(RenderTargetId),
}

/// One render pass.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanPass {
    /// Where it draws.
    pub target: PassTarget,
    /// The colour it clears its target to first (linear, premultiplied), or `None` to load what
    /// is there. Only a render target is ever cleared.
    pub clear: Option<[f32; 4]>,
    /// The batches, in order.
    pub batches: Vec<PlanBatch>,
}

/// What a plan counts (for tests and a frame's statistics).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlanStats {
    /// Commands read.
    pub commands: usize,
    /// Items made.
    pub items: usize,
    /// Commands that drew nothing (an unknown frame or font, an empty box, a clip with nothing
    /// left, a target drawn into itself, ...).
    pub skipped: usize,
}

/// One frame's drawing (see the module documentation).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderPlan {
    /// The passes, in order.
    pub passes: Vec<PlanPass>,
    /// Sample every texture with nearest filtering ([`RenderScalingFilter::NearestNeighbor`]).
    pub nearest_filtering: bool,
    /// Every render target the plan draws into or from, with its size: the renderer makes (or
    /// makes again, when the size changed) each GPU target before carrying the plan out.
    pub targets: BTreeMap<RenderTargetId, Size>,
    /// The counts.
    pub stats: PlanStats,
}

impl RenderPlan {
    /// Every batch of every pass, in order.
    pub fn batches(&self) -> impl Iterator<Item = &PlanBatch> {
        self.passes.iter().flat_map(|p| p.batches.iter())
    }

    /// Every item, in drawing order.
    pub fn items(&self) -> impl Iterator<Item = &PlanItem> {
        self.batches().flat_map(|b| b.items.iter())
    }
}

/// The canvas a plan draws on: its size in device pixels, and the presentation's fit of the
/// playfield into it (`engine.presentation().device_transform()`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanScreen {
    /// The canvas's width in device pixels.
    pub width: u32,
    /// The canvas's height in device pixels.
    pub height: u32,
    /// The playfield's fit into the canvas, in device pixels.
    pub presentation: PresentationTransform,
}

impl PlanScreen {
    /// A screen whose surface is exactly the presentation's device pixels.
    pub fn new(width: u32, height: u32, presentation: PresentationTransform) -> PlanScreen {
        PlanScreen { width, height, presentation }
    }
}

/// The playfield-to-device transform of a presentation: the uniform scale, then the offset of
/// the destination rectangle.
pub fn presentation_matrix(presentation: &PresentationTransform) -> Transform2D {
    let s = if presentation.scale.is_finite() && presentation.scale > 0.0 { presentation.scale } else { 1.0 };
    Transform2D::scale(Vector2::new(s, s)).then(Transform2D::translation(Vector2::new(presentation.destination.x, presentation.destination.y)))
}


/// A colour with its alpha multiplied by `alpha`, as linear straight floats.
fn straight(color: Color, alpha: f32) -> [f32; 4] {
    let mut c = color.to_linear_straight();
    c[3] *= alpha.clamp(0.0, 1.0);
    c
}

/// The state of drawing inside one list (or one render target of it).
#[derive(Clone, Debug)]
struct ListState {
    base: Transform2D,
    transforms: Vec<Transform2D>,
    base_clip: RectangleF,
    /// The whole pixels drawing may reach at all (the playfield rounded INWARDS, or the whole
    /// target): a clip's scissor is rounded outwards, then cut to this.
    bound: Option<ScissorRect>,
    clips: Vec<RectangleF>,
    blend: BlendMode,
    target: PassTarget,
    target_size: (u32, u32),
}

impl ListState {
    fn new(target: PassTarget, base: Transform2D, base_clip: RectangleF, target_size: (u32, u32)) -> ListState {
        let bound = ScissorRect::inside(base_clip, target_size.0, target_size.1);
        ListState { base, transforms: Vec::new(), base_clip, bound, clips: Vec::new(), blend: BlendMode::Alpha, target, target_size }
    }

    fn transform(&self) -> Transform2D {
        self.transforms.last().copied().unwrap_or(self.base)
    }

    fn clip(&self) -> Option<RectangleF> {
        let clip = self.clips.last().copied().unwrap_or(self.base_clip);
        (clip.width > 0.0 && clip.height > 0.0).then_some(clip)
    }

    fn scissor(&self) -> Option<ScissorRect> {
        ScissorRect::covering(self.clip()?, self.target_size.0, self.target_size.1)?.intersection(self.bound?)
    }
}

/// Builds the plan of a frame. `targets` gives the size of a render target (the texture
/// registry's `render_target_size`); `frames` resolves tilesheet frames; `text` measures and lays
/// out text lines.
pub fn build_render_plan(
    output: &FrameOutput,
    screen: PlanScreen,
    frames: &dyn FrameResolver,
    text: &mut dyn TextLayout,
    targets: &dyn Fn(RenderTargetId) -> Option<Size>,
) -> RenderPlan {
    let mut builder = PlanBuilder { plan: RenderPlan { nearest_filtering: output.filter == RenderScalingFilter::NearestNeighbor, ..RenderPlan::default() }, current: PassTarget::Screen };
    let screen_rect = RectangleF::new(0.0, 0.0, screen.width as f32, screen.height as f32);
    let screen_size = (screen.width, screen.height);
    // The letterbox colour over the whole canvas, before anything else (a transparent clear
    // colour draws nothing: layers of the game's own UNDER the engine's then show through).
    if let Some(scissor) = ScissorRect::covering(screen_rect, screen.width, screen.height).filter(|_| output.clear_color.a > 0) {
        builder.add(PassTarget::Screen, PlanBlend::Alpha, scissor, PlanItem::FillRect { transform: Transform2D::IDENTITY, rect: screen_rect, color: output.clear_color.to_linear_straight() });
    }
    let playfield = presentation_matrix(&screen.presentation);
    let playfield_clip = screen.presentation.destination.intersection(screen_rect).unwrap_or(RectangleF::new(0.0, 0.0, 0.0, 0.0));
    for list in output.in_draw_order() {
        let mut state = ListState::new(PassTarget::Screen, playfield, playfield_clip, screen_size);
        let mut saved: Vec<Option<ListState>> = Vec::new();
        // `None` on the saved stack marks a BeginTarget whose target is unknown: its commands are
        // dropped until the matching EndTarget.
        let mut discarding = 0usize;
        for command in list.snapshot.commands() {
            builder.plan.stats.commands += 1;
            match command {
                DrawCommand::BeginTarget { target, clear } => {
                    let size = targets(*target).filter(|s| s.width > 0 && s.height > 0);
                    if discarding > 0 || size.is_none() {
                        if discarding == 0 {
                            logging::warn_once(&format!("render-target-unknown-{}", target.0), &format!("render target {} is not in the texture registry (or has no size): what is drawn into it is dropped", target.0));
                        }
                        discarding += 1;
                        saved.push(None);
                        builder.plan.stats.skipped += 1;
                        continue;
                    }
                    let size = size.unwrap_or_default();
                    builder.plan.targets.insert(*target, size);
                    let (w, h) = (size.width as u32, size.height as u32);
                    let pass_target = PassTarget::Target(*target);
                    saved.push(Some(std::mem::replace(&mut state, ListState::new(pass_target, Transform2D::IDENTITY, RectangleF::new(0.0, 0.0, w as f32, h as f32), (w, h)))));
                    builder.begin_pass(pass_target, clear.map(|c| c.to_linear_premultiplied()));
                }
                DrawCommand::EndTarget => match saved.pop() {
                    Some(None) => discarding = discarding.saturating_sub(1),
                    Some(Some(outer)) => state = outer,
                    None => {}
                },
                _ if discarding > 0 => builder.plan.stats.skipped += 1,
                DrawCommand::PushTransform(t) => {
                    let total = t.then(state.transform());
                    state.transforms.push(total);
                }
                DrawCommand::PopTransform => {
                    state.transforms.pop();
                }
                DrawCommand::PushClip(r) => {
                    let device = state.transform().transform_rect_bounds(*r);
                    let clip = state.clip().and_then(|c| c.intersection(device)).unwrap_or(RectangleF::new(0.0, 0.0, 0.0, 0.0));
                    state.clips.push(clip);
                }
                DrawCommand::PopClip => {
                    state.clips.pop();
                }
                DrawCommand::SetBlend(b) => state.blend = *b,
                other => {
                    let before = builder.plan.stats.items;
                    builder.command(other, &state, frames, text, targets);
                    if builder.plan.stats.items == before {
                        builder.plan.stats.skipped += 1;
                    }
                }
            }
        }
    }
    builder.plan
}

struct PlanBuilder {
    plan: RenderPlan,
    current: PassTarget,
}

impl PlanBuilder {
    /// Starts a pass (always, so that a clear happens even with nothing drawn after it).
    fn begin_pass(&mut self, target: PassTarget, clear: Option<[f32; 4]>) {
        self.plan.passes.push(PlanPass { target, clear, batches: Vec::new() });
        self.current = target;
    }

    fn add(&mut self, target: PassTarget, blend: PlanBlend, scissor: ScissorRect, item: PlanItem) {
        let need_pass = match self.plan.passes.last() {
            Some(p) => p.target != target,
            None => true,
        };
        if need_pass {
            self.begin_pass(target, None);
        }
        let pass = self.plan.passes.last_mut().expect("a pass was just made");
        match pass.batches.last_mut() {
            Some(batch) if batch.blend == blend && batch.scissor == scissor => batch.items.push(item),
            _ => pass.batches.push(PlanBatch { blend, scissor, items: vec![item] }),
        }
        self.plan.stats.items += 1;
    }

    fn blend_of(state: &ListState) -> PlanBlend {
        match state.blend {
            BlendMode::Alpha => PlanBlend::Alpha,
            BlendMode::Additive => PlanBlend::Additive,
            BlendMode::Multiply => PlanBlend::Multiply,
        }
    }

    fn command(&mut self, command: &DrawCommand, state: &ListState, frames: &dyn FrameResolver, text: &mut dyn TextLayout, targets: &dyn Fn(RenderTargetId) -> Option<Size>) {
        let Some(scissor) = state.scissor() else { return };
        let total = state.transform();
        let blend = Self::blend_of(state);
        let target = state.target;
        match command {
            DrawCommand::Image(c) => {
                let (texture, source, size) = match c.source {
                    ImageSource::Region(r) => (PlanTexture::Texture(r.texture), r.source, r.size()),
                    ImageSource::Frame(f) => match frames.resolve_frame(f) {
                        Some(r) => (PlanTexture::Texture(r.texture), r.source, r.size()),
                        None => return,
                    },
                    ImageSource::Target(id) => {
                        if target == PassTarget::Target(id) {
                            logging::warn_once(&format!("render-target-into-itself-{}", id.0), &format!("render target {} was drawn into itself: skipped", id.0));
                            return;
                        }
                        let Some(s) = targets(id).filter(|s| s.width > 0 && s.height > 0) else { return };
                        self.plan.targets.insert(id, s);
                        (PlanTexture::Target(id), RectangleF::new(0.0, 0.0, s.width as f32, s.height as f32), SizeF::new(s.width as f32, s.height as f32))
                    }
                };
                if c.width <= 0.0 || c.height <= 0.0 || source.width <= 0.0 || source.height <= 0.0 {
                    return;
                }
                let fitted = fitted_size(c.fit, c.width, c.height, size);
                if fitted.width <= 0.0 || fitted.height <= 0.0 {
                    return;
                }
                let destination = RectangleF::from_center(c.center, fitted.width, fitted.height);
                let transform = rotated(c.rotation, c.center).then(total);
                let tint = straight(c.tint, c.alpha);
                let (blend, tint) = match texture {
                    PlanTexture::Target(_) => target_blend(blend, tint),
                    _ => (blend, tint),
                };
                self.add(target, blend, scissor, PlanItem::Image { texture, transform, destination, source, tint });
            }
            DrawCommand::Rectangle(c) => {
                if c.width <= 0.0 || c.height <= 0.0 {
                    return;
                }
                let transform = rotated(c.rotation, c.center).then(total);
                let rect = RectangleF::from_center(c.center, c.width, c.height);
                let radius = c.corner_radius.min(c.width.min(c.height) / 2.0);
                if radius > 0.0 {
                    if c.fill.a > 0 {
                        let points = rounded_rect_points(rect, radius);
                        for t in fan(&points) {
                            self.add(target, blend, scissor, PlanItem::Triangle { transform, points: t, color: straight(c.fill, c.alpha) });
                        }
                    }
                    if c.stroke_width > 0.0 && c.stroke.a > 0 {
                        // The outline lies INSIDE the edge: centred half its (capped) width in.
                        let half = c.stroke_width.min(c.width.min(c.height) / 2.0) / 2.0;
                        let inner = RectangleF::new(rect.x + half, rect.y + half, rect.width - 2.0 * half, rect.height - 2.0 * half);
                        let points = rounded_rect_points(inner, (radius - half).max(0.0));
                        for (a, b) in closed_edges(&points) {
                            self.add(target, blend, scissor, PlanItem::Line { transform, from: a, to: b, color: straight(c.stroke, c.alpha), thickness: 2.0 * half });
                        }
                    }
                } else {
                    if c.fill.a > 0 {
                        self.add(target, blend, scissor, PlanItem::FillRect { transform, rect, color: straight(c.fill, c.alpha) });
                    }
                    if c.stroke_width > 0.0 && c.stroke.a > 0 {
                        self.add(target, blend, scissor, PlanItem::StrokeRect { transform, rect, color: straight(c.stroke, c.alpha), thickness: c.stroke_width });
                    }
                }
            }
            DrawCommand::Circle(c) => {
                if c.radius <= 0.0 {
                    return;
                }
                if c.fill.a > 0 {
                    self.add(target, blend, scissor, PlanItem::FillCircle { transform: total, center: c.center, radius: c.radius, color: straight(c.fill, c.alpha) });
                }
                if c.stroke_width > 0.0 && c.stroke.a > 0 {
                    self.add(target, blend, scissor, PlanItem::StrokeCircle { transform: total, center: c.center, radius: c.radius, color: straight(c.stroke, c.alpha), thickness: c.stroke_width });
                }
            }
            DrawCommand::Line(c) => {
                if c.thickness <= 0.0 || c.color.a == 0 {
                    return;
                }
                self.add(target, blend, scissor, PlanItem::Line { transform: total, from: c.from, to: c.to, color: straight(c.color, c.alpha), thickness: c.thickness });
            }
            DrawCommand::Polygon(c) => {
                if c.points.len() < 3 {
                    return;
                }
                if c.fill.a > 0 {
                    for t in triangulate(&c.points) {
                        self.add(target, blend, scissor, PlanItem::Triangle { transform: total, points: t, color: straight(c.fill, c.alpha) });
                    }
                }
                if c.stroke_width > 0.0 && c.stroke.a > 0 {
                    for (a, b) in closed_edges(&c.points) {
                        self.add(target, blend, scissor, PlanItem::Line { transform: total, from: a, to: b, color: straight(c.stroke, c.alpha), thickness: c.stroke_width });
                    }
                }
            }
            DrawCommand::Text(c) => {
                if c.text.is_empty() || c.size <= 0.0 || c.color.a == 0 {
                    return;
                }
                if !text.has_font(&c.font) {
                    logging::warn_once(&format!("font-missing-{}", c.font.0), &format!("the font \"{}\" was never given to the text facility (as bytes): its text is not drawn", c.font.0));
                    return;
                }
                let metrics = text.measure(&c.font, c.size, &c.text);
                let quads = text.layout(&c.font, c.size, &c.text);
                let placed = place_text(c, &metrics, &quads);
                let transform = placed.transform.then(total);
                let tint = straight(c.color, c.alpha);
                for q in placed.glyphs {
                    if q.destination.width <= 0.0 || q.destination.height <= 0.0 {
                        continue;
                    }
                    self.add(target, blend, scissor, PlanItem::Image { texture: PlanTexture::Glyphs(q.texture), transform, destination: q.destination, source: q.source, tint });
                }
            }
            DrawCommand::TextBox(c) => {
                if c.text.is_empty() || c.size <= 0.0 || c.color.a == 0 {
                    return;
                }
                if !text.has_font(&c.font) {
                    logging::warn_once(&format!("font-missing-{}", c.font.0), &format!("the font \"{}\" was never given to the text facility (as bytes): its text is not drawn", c.font.0));
                    return;
                }
                let laid = text.layout_box(&c.font, c.size, &c.text, c.width, &c.options);
                let placed = place_text_box(c, &laid);
                let transform = placed.transform.then(total);
                let tint = straight(c.color, c.options.alpha);
                for q in placed.glyphs {
                    if q.destination.width <= 0.0 || q.destination.height <= 0.0 {
                        continue;
                    }
                    self.add(target, blend, scissor, PlanItem::Image { texture: PlanTexture::Glyphs(q.texture), transform, destination: q.destination, source: q.source, tint });
                }
            }
            _ => {}
        }
    }
}

/// How a RENDER TARGET's picture (premultiplied texels) is drawn under a list's blend: the
/// premultiplied preset of the same kind, and the command's straight tint (with its alpha already
/// multiplied in) in the form that preset takes - premultiplied for over and additive, and with
/// alpha 1 for a multiply (a command's alpha does not fade a multiply: the target's own coverage
/// does, where it is transparent the pixel below stays).
pub fn target_blend(blend: PlanBlend, tint: [f32; 4]) -> (PlanBlend, [f32; 4]) {
    let premultiplied = [tint[0] * tint[3], tint[1] * tint[3], tint[2] * tint[3], tint[3]];
    match blend {
        PlanBlend::Alpha | PlanBlend::PremultipliedAlpha => (PlanBlend::PremultipliedAlpha, premultiplied),
        PlanBlend::Additive | PlanBlend::PremultipliedAdditive => (PlanBlend::PremultipliedAdditive, premultiplied),
        PlanBlend::Multiply | PlanBlend::PremultipliedMultiply => (PlanBlend::PremultipliedMultiply, [tint[0], tint[1], tint[2], 1.0]),
    }
}

/// The rotation of a command about its point (identity for none).
fn rotated(degrees: f32, center: Vector2) -> Transform2D {
    if degrees == 0.0 {
        Transform2D::IDENTITY
    } else {
        Transform2D::rotation_degrees_about(degrees, center)
    }
}

/// The most points a polygon is cut into triangles by ear clipping (its cost grows with the
/// square of the points); a longer outline is filled as a fan (right for a convex one).
pub const MAX_EAR_CLIPPED_POINTS: usize = 1024;

/// The triangles that fill a simple polygon - convex OR concave, either winding - by ear clipping:
/// exactly its inside. Points repeated one after the other are dropped; a polygon with no area
/// gives none. An outline that crosses itself (not a simple polygon) is filled as well as can be:
/// what ear clipping cannot cut is filled as a fan, and a warning is written once.
pub fn triangulate(points: &[Vector2]) -> Vec<[Vector2; 3]> {
    let mut ring: Vec<Vector2> = Vec::with_capacity(points.len());
    for &p in points {
        if ring.last().is_none_or(|q: &Vector2| (q.x - p.x).abs() > 1e-6 || (q.y - p.y).abs() > 1e-6) {
            ring.push(p);
        }
    }
    while ring.len() > 1 && (ring[0].x - ring[ring.len() - 1].x).abs() <= 1e-6 && (ring[0].y - ring[ring.len() - 1].y).abs() <= 1e-6 {
        ring.pop();
    }
    if ring.len() < 3 {
        return Vec::new();
    }
    if ring.len() > MAX_EAR_CLIPPED_POINTS {
        return fan(&ring);
    }
    let cross = |a: Vector2, b: Vector2, c: Vector2| (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
    let area: f32 = (0..ring.len()).map(|i| {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        a.x * b.y - b.x * a.y
    }).sum();
    if area.abs() <= 1e-9 {
        return Vec::new();
    }
    // Turn every corner the same way as the whole outline (positive area: counter-clockwise in
    // y-up terms; the sign only has to agree).
    let sign = area.signum();
    let mut idx: Vec<usize> = (0..ring.len()).collect();
    let mut out = Vec::with_capacity(ring.len() - 2);
    let inside = |p: Vector2, a: Vector2, b: Vector2, c: Vector2| {
        let (d1, d2, d3) = (cross(a, b, p) * sign, cross(b, c, p) * sign, cross(c, a, p) * sign);
        d1 >= -1e-6 && d2 >= -1e-6 && d3 >= -1e-6
    };
    let mut guard = 0usize;
    while idx.len() > 3 {
        guard += 1;
        if guard > 4 * ring.len() * ring.len() + 16 {
            break;
        }
        let n = idx.len();
        let mut cut = None;
        for i in 0..n {
            let (ia, ib, ic) = (idx[(i + n - 1) % n], idx[i], idx[(i + 1) % n]);
            let (a, b, c) = (ring[ia], ring[ib], ring[ic]);
            let turn = cross(a, b, c) * sign;
            if turn <= 1e-9 {
                // A reflex corner (or a straight one) is no ear.
                if turn.abs() <= 1e-9 && n > 3 {
                    // A straight corner adds no area: drop the point.
                    cut = Some((i, None));
                    break;
                }
                continue;
            }
            let blocked = idx.iter().any(|&j| j != ia && j != ib && j != ic && inside(ring[j], a, b, c) && !same(ring[j], a) && !same(ring[j], b) && !same(ring[j], c));
            if !blocked {
                cut = Some((i, Some([a, b, c])));
                break;
            }
        }
        match cut {
            Some((i, triangle)) => {
                if let Some(t) = triangle {
                    out.push(t);
                }
                idx.remove(i);
            }
            None => break,
        }
    }
    if idx.len() == 3 {
        let (a, b, c) = (ring[idx[0]], ring[idx[1]], ring[idx[2]]);
        if cross(a, b, c).abs() > 1e-9 {
            out.push([a, b, c]);
        }
    } else if idx.len() > 3 {
        logging::warn_once("polygon-not-simple", "a polygon's outline crosses itself: it cannot be filled exactly (the part left is filled as a fan)");
        let rest: Vec<Vector2> = idx.iter().map(|&i| ring[i]).collect();
        out.extend(fan(&rest));
    }
    out
}

fn same(a: Vector2, b: Vector2) -> bool {
    (a.x - b.x).abs() <= 1e-6 && (a.y - b.y).abs() <= 1e-6
}

/// The triangles of a fan from the first point (exact for a CONVEX polygon only; a polygon
/// command is cut with [`triangulate`]).
pub fn fan(points: &[Vector2]) -> Vec<[Vector2; 3]> {
    if points.len() < 3 {
        return Vec::new();
    }
    (1..points.len() - 1).map(|i| [points[0], points[i], points[i + 1]]).collect()
}

/// The edges of a closed polygon, the last back to the first.
pub fn closed_edges(points: &[Vector2]) -> Vec<(Vector2, Vector2)> {
    if points.len() < 2 {
        return Vec::new();
    }
    (0..points.len()).map(|i| (points[i], points[(i + 1) % points.len()])).collect()
}

/// The outline of a rectangle with rounded corners, clockwise from the top edge's left end
/// (each corner [`ROUNDED_CORNER_SEGMENTS`] straight pieces; a radius of 0 gives the 4 corners).
pub fn rounded_rect_points(rect: RectangleF, radius: f32) -> Vec<Vector2> {
    let r = radius.max(0.0).min(rect.width.min(rect.height) / 2.0);
    if r <= 0.0 {
        return vec![
            Vector2::new(rect.left(), rect.top()),
            Vector2::new(rect.right(), rect.top()),
            Vector2::new(rect.right(), rect.bottom()),
            Vector2::new(rect.left(), rect.bottom()),
        ];
    }
    // Corner centres and the angle each corner's arc starts at (y down: 270 degrees is up).
    let corners = [
        (Vector2::new(rect.right() - r, rect.top() + r), 270.0f32),
        (Vector2::new(rect.right() - r, rect.bottom() - r), 0.0),
        (Vector2::new(rect.left() + r, rect.bottom() - r), 90.0),
        (Vector2::new(rect.left() + r, rect.top() + r), 180.0),
    ];
    let mut points = Vec::with_capacity(4 * (ROUNDED_CORNER_SEGMENTS + 1));
    for (center, start) in corners {
        for i in 0..=ROUNDED_CORNER_SEGMENTS {
            let a = (start + 90.0 * i as f32 / ROUNDED_CORNER_SEGMENTS as f32).to_radians();
            points.push(Vector2::new(center.x + r * a.cos(), center.y + r * a.sin()));
        }
    }
    points
}

#[cfg(test)]
mod tests;
