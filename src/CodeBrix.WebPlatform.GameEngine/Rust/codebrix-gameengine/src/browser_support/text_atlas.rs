//! THE GLYPH ATLAS AND ONE FRAME'S TEXT: how large a line's glyphs are rasterised, and how a
//! frame's plan is built so that it never draws a glyph quad that names a cell of an atlas that was
//! started again (cleared) after the quad was laid out.
//!
//! - The raster size of a line is its size times the presentation's scale (so text stays crisp on
//!   a scaled-up playfield) times the policy's factor, CAPPED at [`MAX_RASTER_EM`] device pixels: a
//!   320 x 180 playfield on a 3840 x 2160 canvas is scale 12, and 32-pixel text would otherwise be
//!   rasterised at 384 pixels - a 2048-pixel atlas then holds about two dozen glyphs. Above the cap
//!   the quads are scaled up (the glyph is a little softer, never wrong).
//! - [`build_consistent_render_plan`]: the plan is built; when the atlas was cleared during the
//!   build (it filled up), it is built again - the atlas now holds what this frame needs. When it
//!   fills up again, the frame's text does not fit at that raster size: the factor is halved and
//!   the frame laid out once more, down to [`MIN_RASTER_FACTOR`]. Should even that not fit, the
//!   frame is drawn WITHOUT its text (warned once) rather than with glyphs of a cleared atlas. The
//!   factor that worked is kept for the next frames and raised again, one step at a time, every
//!   [`RAISE_AFTER_FRAMES`] frames.

use crate::browser_support::render_plan::{build_render_plan, PlanItem, PlanScreen, PlanTexture, RenderPlan};
use crate::draw::text::TextLayout;
use crate::draw::{FrameOutput, FrameResolver};
use crate::ids::RenderTargetId;
use crate::logging;
use crate::math::Size;

/// The largest em a glyph is rasterised at, in device pixels.
pub const MAX_RASTER_EM: f32 = 128.0;

/// The smallest raster factor the policy falls back to.
pub const MIN_RASTER_FACTOR: f32 = 1.0 / 16.0;

/// How many frames the policy keeps a lowered factor before it tries the next higher one.
pub const RAISE_AFTER_FRAMES: u32 = 300;

/// The em, in device pixels, a line of `size` (playfield pixels) is rasterised at, on a
/// presentation of `scale` device pixels per playfield pixel, with the policy's `factor`: its size
/// on the device, at most [`MAX_RASTER_EM`], times the factor; at least 1 (a number that is not
/// positive reads 1).
pub fn raster_em(size: f32, scale: f32, factor: f32) -> f32 {
    let safe = |v: f32| if v.is_finite() && v > 0.0 { v } else { 1.0 };
    ((safe(size) * safe(scale)).min(MAX_RASTER_EM) * safe(factor).min(1.0)).max(1.0)
}

/// A text layout over ONE glyph atlas that can be started again (the engine's fonts in a browser
/// are one).
pub trait AtlasText: TextLayout {
    /// Changes whenever the atlas is cleared (every quad laid out before then names stale cells).
    fn atlas_generation(&self) -> u64;
    /// The raster factor lines are laid out with (1 = full size, see [`raster_em`]).
    fn raster_factor(&self) -> f32;
    /// Changes the raster factor (lines laid out before are laid out again).
    fn set_raster_factor(&mut self, factor: f32);
}

/// The raster factor a renderer keeps from frame to frame (see the module documentation).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextAtlasPolicy {
    factor: f32,
    frames_at_factor: u32,
    /// Frames drawn without their text since the policy was made (nothing fitted).
    pub frames_without_text: u64,
    /// Plans built again because the atlas was cleared during a build.
    pub rebuilds: u64,
}

impl Default for TextAtlasPolicy {
    fn default() -> Self {
        TextAtlasPolicy { factor: 1.0, frames_at_factor: 0, frames_without_text: 0, rebuilds: 0 }
    }
}

impl TextAtlasPolicy {
    /// The factor in use.
    pub fn factor(&self) -> f32 {
        self.factor
    }
}

/// Builds a frame's plan whose glyph quads all name cells of the atlas as it is at the end (see
/// the module documentation): the arguments of [`build_render_plan`], the text layout as an
/// [`AtlasText`], and the renderer's policy.
pub fn build_consistent_render_plan<T: AtlasText>(
    output: &FrameOutput,
    screen: PlanScreen,
    frames: &dyn FrameResolver,
    text: &mut T,
    targets: &dyn Fn(RenderTargetId) -> Option<Size>,
    policy: &mut TextAtlasPolicy,
) -> RenderPlan {
    policy.frames_at_factor = policy.frames_at_factor.saturating_add(1);
    if policy.factor < 1.0 && policy.frames_at_factor >= RAISE_AFTER_FRAMES {
        policy.factor = (policy.factor * 2.0).min(1.0);
        policy.frames_at_factor = 0;
    }
    loop {
        if text.raster_factor() != policy.factor {
            text.set_raster_factor(policy.factor);
        }
        let mut plan = None;
        for attempt in 0..2 {
            if attempt > 0 {
                policy.rebuilds += 1;
            }
            let before = text.atlas_generation();
            let built = build_render_plan(output, screen, frames, text, targets);
            if text.atlas_generation() == before {
                return built;
            }
            plan = Some(built);
        }
        if policy.factor <= MIN_RASTER_FACTOR {
            // Nothing fits: no text this frame - never glyphs of a cleared atlas.
            logging::warn_once("glyph-atlas-overflow", "a frame's text does not fit the glyph atlas even at the smallest raster size: that frame is drawn without its text (use fewer different characters or sizes in one frame, or a larger atlas)");
            policy.frames_without_text += 1;
            let mut plan = plan.unwrap_or_default();
            strip_glyphs(&mut plan);
            return plan;
        }
        policy.factor = (policy.factor / 2.0).max(MIN_RASTER_FACTOR);
        policy.frames_at_factor = 0;
    }
}

/// Takes every glyph quad out of a plan (empty batches go too).
fn strip_glyphs(plan: &mut RenderPlan) {
    for pass in &mut plan.passes {
        for batch in &mut pass.batches {
            let before = batch.items.len();
            batch.items.retain(|i| !matches!(i, PlanItem::Image { texture: PlanTexture::Glyphs(_), .. }));
            plan.stats.items -= before - batch.items.len();
        }
        pass.batches.retain(|b| !b.items.is_empty());
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::draw::text::{GlyphQuad, TextMetrics};
    use crate::draw::{DrawList, NoFrames, SubmittedList, TextOptions};
    use crate::ids::{FontKey, TextureId};
    use crate::math::{Color, RectangleF};
    use crate::presentation::PresentationTransform;

    /// A glyph atlas of `side` x `side` texels whose cells are one raster em square (the real
    /// atlas packs tighter; the shape of the problem is the same), laid out the way the browser's
    /// fonts lay out a line: at `raster_em(size, scale, factor)`, cleared and retried once when
    /// full. Each quad carries the atlas generation in `source.y` so that a stale one is seen.
    struct EmAtlas {
        side: f32,
        scale: f32,
        factor: f32,
        generation: u64,
        cells: HashMap<(char, u32), usize>,
        clears: u32,
    }

    impl EmAtlas {
        fn new(side: f32, scale: f32) -> EmAtlas {
            EmAtlas { side, scale, factor: 1.0, generation: 0, cells: HashMap::new(), clears: 0 }
        }

        fn capacity(&self, em: f32) -> usize {
            let per_row = (self.side / em.ceil()).floor() as usize;
            per_row * per_row
        }

        fn line(&mut self, size: f32, text: &str) -> Option<Vec<GlyphQuad>> {
            let em = raster_em(size, self.scale, self.factor);
            let mut out = Vec::new();
            for (n, c) in text.chars().enumerate() {
                let key = (c, em.to_bits());
                let cell = match self.cells.get(&key) {
                    Some(i) => *i,
                    None => {
                        if self.cells.len() >= self.capacity(em) {
                            return None;
                        }
                        let i = self.cells.len();
                        self.cells.insert(key, i);
                        i
                    }
                };
                let k = size / em;
                out.push(GlyphQuad { texture: TextureId(0x8000_0000), source: RectangleF::new(cell as f32, self.generation as f32, em, em), destination: RectangleF::new(n as f32 * em * 0.6 * k, -em * 0.8 * k, em * 0.6 * k, em * k) });
            }
            Some(out)
        }
    }

    impl TextLayout for EmAtlas {
        fn has_font(&self, _font: &FontKey) -> bool {
            true
        }
        fn measure(&mut self, _font: &FontKey, size: f32, text: &str) -> TextMetrics {
            TextMetrics { width: text.chars().count() as f32 * 0.6 * size, ascent: 0.8 * size, descent: 0.2 * size, line_height: size }
        }
        fn layout(&mut self, _font: &FontKey, size: f32, text: &str) -> Vec<GlyphQuad> {
            match self.line(size, text) {
                Some(q) => q,
                None => {
                    self.cells.clear();
                    self.generation += 1;
                    self.clears += 1;
                    self.line(size, text).unwrap_or_default()
                }
            }
        }
    }

    impl AtlasText for EmAtlas {
        fn atlas_generation(&self) -> u64 {
            self.generation
        }
        fn raster_factor(&self) -> f32 {
            self.factor
        }
        fn set_raster_factor(&mut self, factor: f32) {
            self.factor = factor;
        }
    }

    /// A menu of `lines` lines, each `per_line` different characters (none repeated across lines).
    fn menu(lines: usize, per_line: usize, size: f32) -> FrameOutput {
        let mut l = DrawList::new();
        let font = FontKey::new("ui");
        let mut next = 0x4E00u32;
        for i in 0..lines {
            let text: String = (0..per_line).map(|_| {
                next += 1;
                char::from_u32(next).unwrap()
            }).collect();
            l.text(&text, 160.0, 20.0 + i as f32 * 10.0, &font, size, Color::WHITE, TextOptions::default());
        }
        let mut out = FrameOutput { clear_color: Color::BLACK, ..FrameOutput::default() };
        out.lists.push(SubmittedList { z_order: 0, snapshot: l.publish() });
        out
    }

    /// A 320 x 180 playfield on a 3840 x 2160 canvas: scale 12.
    fn four_k() -> PlanScreen {
        PlanScreen::new(3840, 2160, PresentationTransform::fit(320, 180, 3840.0, 2160.0))
    }

    fn stale(plan: &RenderPlan, generation: u64) -> usize {
        plan.items().filter(|i| matches!(i, PlanItem::Image { texture: PlanTexture::Glyphs(_), source, .. } if source.y as u64 != generation)).count()
    }

    fn glyphs(plan: &RenderPlan) -> usize {
        plan.items().filter(|i| matches!(i, PlanItem::Image { texture: PlanTexture::Glyphs(_), .. })).count()
    }

    fn none(_: RenderTargetId) -> Option<Size> {
        None
    }

    #[test]
    fn the_raster_em_follows_the_scale_and_is_capped() {
        assert_eq!(raster_em(16.0, 2.0, 1.0), 32.0);
        assert_eq!(raster_em(32.0, 12.0, 1.0), MAX_RASTER_EM, "32-px text on a 4K canvas showing 320 x 180");
        assert_eq!(raster_em(32.0, 12.0, 0.25), 32.0, "the factor applies to the capped em");
        assert_eq!(raster_em(8.0, 2.0, 0.5), 8.0);
        assert_eq!(raster_em(f32::NAN, 0.0, -1.0), 1.0);
        assert_eq!(raster_em(0.2, 1.0, 1.0), 1.0);
    }

    #[test]
    fn a_menu_on_a_4k_canvas_fits_the_atlas_at_the_capped_raster_size() {
        let screen = four_k();
        assert_eq!(screen.presentation.scale, 12.0);
        // 60 different characters at 32 px: rasterised at 384 px a 2048 atlas holds 25 of them.
        let out = menu(6, 10, 32.0);
        let mut atlas = EmAtlas::new(2048.0, screen.presentation.scale);
        let mut policy = TextAtlasPolicy::default();
        let plan = build_consistent_render_plan(&out, screen, &NoFrames, &mut atlas, &none, &mut policy);
        assert_eq!(glyphs(&plan), 60);
        assert_eq!(stale(&plan, atlas.generation), 0);
        assert_eq!((atlas.clears, policy.factor(), policy.rebuilds), (0, 1.0, 0), "the cap alone makes it fit: no clear, full factor");
        // The glyphs are drawn at their size: a 32-px line's em is 32 playfield pixels (scaled 12x by the plan).
        let first = plan.items().find(|i| matches!(i, PlanItem::Image { texture: PlanTexture::Glyphs(_), .. })).unwrap();
        let PlanItem::Image { destination, .. } = first else { unreachable!() };
        assert!((destination.height - 32.0).abs() < 1e-3, "{destination:?}");
    }

    #[test]
    fn a_frame_that_overflows_the_atlas_falls_back_to_a_smaller_raster_and_draws_no_stale_glyph() {
        let screen = four_k();
        // 400 different characters at 32 px: at the cap (128) the atlas holds 256 -> overflow.
        let out = menu(20, 20, 32.0);
        let mut atlas = EmAtlas::new(2048.0, screen.presentation.scale);
        let mut policy = TextAtlasPolicy::default();
        let plan = build_consistent_render_plan(&out, screen, &NoFrames, &mut atlas, &none, &mut policy);
        assert_eq!(stale(&plan, atlas.generation), 0, "no quad of a cleared atlas generation");
        assert_eq!(glyphs(&plan), 400);
        assert_eq!(policy.factor(), 0.5, "em 64: 1024 cells");
        // The next frame keeps the factor and needs no clear at all.
        let clears = atlas.clears;
        let again = build_consistent_render_plan(&out, screen, &NoFrames, &mut atlas, &none, &mut policy);
        assert_eq!((atlas.clears, stale(&again, atlas.generation), glyphs(&again)), (clears, 0, 400));
    }

    #[test]
    fn the_old_single_rebuild_drew_quads_of_a_cleared_atlas() {
        // What the renderer did before: build, and once more if the atlas was cleared.
        let screen = four_k();
        let out = menu(20, 20, 32.0);
        let mut atlas = EmAtlas::new(2048.0, 12.0);
        let mut plan = build_render_plan(&out, screen, &NoFrames, &mut atlas, &none);
        if atlas.clears > 0 {
            plan = build_render_plan(&out, screen, &NoFrames, &mut atlas, &none);
        }
        assert!(stale(&plan, atlas.generation) > 0, "the case the consistent build exists for");
    }

    #[test]
    fn text_that_never_fits_is_left_out_of_the_frame_and_the_rest_is_drawn() {
        let mut out = menu(4, 10, 32.0);
        let mut l = DrawList::new();
        l.rectangle(10.0, 10.0, 4.0, 4.0, Color::WHITE, crate::draw::RectangleOptions::default());
        out.lists.push(SubmittedList { z_order: 1, snapshot: l.publish() });
        // An atlas with room for ONE glyph at the smallest em (and none at a larger one): no line fits.
        let mut atlas = EmAtlas::new(raster_em(32.0, 12.0, MIN_RASTER_FACTOR).ceil(), 12.0);
        let mut policy = TextAtlasPolicy::default();
        let plan = build_consistent_render_plan(&out, four_k(), &NoFrames, &mut atlas, &none, &mut policy);
        assert_eq!(glyphs(&plan), 0);
        assert_eq!(policy.frames_without_text, 1);
        assert_eq!(policy.factor(), MIN_RASTER_FACTOR);
        assert!(plan.items().any(|i| matches!(i, PlanItem::FillRect { .. })), "the rest of the frame is drawn");
        assert_eq!(plan.stats.items, plan.items().count());
    }

    #[test]
    fn a_lowered_factor_is_raised_again_after_a_while() {
        let screen = four_k();
        let big = menu(20, 20, 32.0);
        let small = menu(1, 5, 32.0);
        let mut atlas = EmAtlas::new(2048.0, 12.0);
        let mut policy = TextAtlasPolicy::default();
        build_consistent_render_plan(&big, screen, &NoFrames, &mut atlas, &none, &mut policy);
        assert_eq!(policy.factor(), 0.5);
        for _ in 0..RAISE_AFTER_FRAMES {
            build_consistent_render_plan(&small, screen, &NoFrames, &mut atlas, &none, &mut policy);
        }
        assert_eq!(policy.factor(), 1.0);
    }
}
