//! Drawing as plain data: draw lists ([`DrawList`], [`DrawCommand`], [`DrawListSnapshot`],
//! hit regions), the pictures they name ([`DrawImageLibrary`], [`ImageRegion`],
//! [`TextureRegistry`]), the text seam ([`text::TextLayout`]), and the seams a renderer and the
//! scene use ([`DrawListConsumer`], [`FrameResolver`], [`LayerDrawContributor`],
//! [`FrameOutput`]).
//!
//! THE PATTERN (as the .NET engine's draw lists): build a list of commands every frame from game
//! state, `publish()` it, and let the renderer paint the last published snapshot. Painters are
//! tested by reading draw lists - no GPU needed.
//!
//! COORDINATES are playfield pixels (the render resolution), y down. `x, y` is the CENTRE of an
//! image, a rectangle and a hit region, the centre of a circle, and the alignment point of a text
//! line whose `y` is the MIDDLE of the line. Rotation is in degrees clockwise about that point;
//! alpha is 0..1; commands are drawn back to front in the order added.
//!
//! # THE RENDERER CONTRACT
//!
//! What a renderer of [`FrameOutput`] must do (the browser module's renderer over the graphics
//! crate's `SpriteBatch` implements it as [`DrawListConsumer`]). Everything the engine draws -
//! the world, the game's lists, the on-screen controls - reaches the screen through this and
//! nothing else, so a renderer written from this section draws every manager correctly.
//!
//! ## 1. One frame
//! 1. Take [`TextureRegistry::take_uploads`] and make (or REPLACE, same id) a GPU texture per
//!    upload; drop those in [`TextureRegistry::take_removed`] and the render targets in
//!    [`TextureRegistry::take_removed_render_targets`]. Do this before drawing, every frame.
//! 2. Clear the whole canvas to `FrameOutput::clear_color` (the letterbox bars).
//! 3. Draw [`FrameOutput::in_draw_order`]: lower `z_order` first, equal z in submission order (the
//!    world is at z 0; the on-screen controls at the engine's `VIRTUAL_CONTROLS_Z_ORDER`). EVERY
//!    LIST STARTS FRESH: identity transform, no clip (the playfield), [`BlendMode::Alpha`], drawing
//!    to the screen. Nothing carries from one list to the next.
//! 4. Within a list, commands are drawn strictly in order; a later one covers an earlier one.
//!    Hit regions are never drawn.
//!
//! ## 2. Coordinate spaces
//! - PLAYFIELD pixels: what every command is written in (`engine.render_size()`, origin top-left,
//!   y down). The picture is fitted into the canvas by the presentation's transform
//!   (`engine.presentation().device_transform()`: a uniform scale and an offset, centred, aspect
//!   kept, the offset on a WHOLE device pixel): a playfield point `p` lands on the canvas's device
//!   pixel `destination.xy + p * scale`, and nothing is drawn outside `destination` - not even into
//!   a device pixel the destination covers only in part (the playfield's scissor is rounded
//!   INWARDS; such a pixel shows the clear colour). A renderer may draw straight to the
//!   canvas through that transform, or into a render-resolution texture presented afterwards;
//!   the result must be the same. `FrameOutput::filter` is how the playfield is scaled:
//!   `NearestNeighbor` means hard pixel edges (sample every texture with nearest filtering too),
//!   `Linear` smooth.
//! - TEXELS: an image region's `source` rectangle is in texels of its texture (top-left origin).
//! - Inside a render target (section 5): the TARGET's pixels.
//!
//! ## 3. The transform and clip stacks
//! - `PushTransform(t)`: later points go through `t` FIRST, then the transforms already pushed
//!   (the stack's total is `t.then(outer)`; [`Transform2D::then`] is the System.Numerics
//!   row-vector order). `PopTransform` undoes the last push; a pop of an empty stack is ignored.
//!   A command's points (centres, corners, line ends, polygon points, glyph corners) are
//!   transformed; sizes, radii and thicknesses scale with the transform (a rotated or sheared
//!   transform rotates or shears the shapes).
//! - `PushClip(r)`: later drawing is limited to `r`, given in the coordinates of the transforms
//!   pushed AT THAT MOMENT, intersected with the clips already pushed. Under a rotating transform
//!   the clip is the axis-aligned bounding box of the transformed rectangle (a scissor
//!   rectangle). `PopClip` restores the previous clip; a pop of an empty stack is ignored. The
//!   engine itself pushes clips only under the identity transform (exact).
//!
//! ## 4. Colour and blending
//! - [`Color`] is 8-bit sRGB-encoded with STRAIGHT alpha. The sprite batch takes LINEAR straight
//!   colour ([`Color::to_linear_straight`]) and, with `BlendPreset::AlphaBlend`, writes the
//!   canvas convention: linear, premultiplied colour into an sRGB view
//!   ([`Color::to_linear_premultiplied`] is that form, for clears).
//! - Textures from [`TextureRegistry`] uploads are straight-alpha, sRGB-encoded RGBA8: make them
//!   as sRGB textures (sampling decodes to linear).
//! - What a command contributes: its colour (an image: texel × `tint`; a shape: its fill or
//!   stroke colour), all four channels straight, with alpha multiplied by the command's `alpha`.
//! - [`BlendMode`] (`SetBlend`) holds until changed or the list ends:
//!   - `Alpha` - ordinary "over" blending (`BlendPreset::AlphaBlend`: `src·a + dst·(1−a)`).
//!   - `Additive` - `dst + src·a` (`BlendPreset::Additive`): lights, glows.
//!   - `Multiply` - `dst × src` per colour channel (`BlendPreset::Multiply`). The source's ALPHA
//!     does NOT fade a multiply (a multiplied picture darkens fully whatever its alpha); the
//!     engine uses it only for opaque light maps, so an opacity effect does not lighten darkness.
//!
//! ## 5. Render targets (`BeginTarget` / `EndTarget`)
//! - `BeginTarget { target, clear }`: later commands draw INTO the render target `target`, whose
//!   size is [`TextureRegistry::render_target_size`] (make the GPU target on first use; make it
//!   again when the size changed). With `clear: Some(c)` it is first cleared to `c` (as linear
//!   premultiplied); with `None` it keeps what it held (targets persist across frames; a new or
//!   resized target starts transparent black).
//! - Between `BeginTarget` and its `EndTarget`, coordinates are the TARGET's pixels, and the
//!   transform and clip stacks START EMPTY; the blend mode starts as `Alpha`. `EndTarget`
//!   restores the stacks and the blend mode that were in force at its `BeginTarget`, and drawing
//!   goes back to where it was (the screen, or the enclosing target - targets may nest).
//!   `EndTarget` without a `BeginTarget` is ignored; a list that ends inside a target ends it.
//! - A target holds premultiplied linear colour. `ImageSource::Target` draws the WHOLE target
//!   (its texels 0, 0 to its size) like any image, with the PREMULTIPLIED form of the list's blend
//!   (its texels are multiplied by their alpha already: the straight presets would multiply them
//!   again):
//!   - `Alpha` - `BlendPreset::PremultipliedAlpha` (`src + dst·(1−a)`), the command's alpha and
//!     tint scaling all four channels;
//!   - `Additive` - `BlendPreset::PremultipliedAdditive` (`dst + src`), the tint premultiplied as
//!     under `Alpha` (a half-covered texel adds half, not a quarter);
//!   - `Multiply` - `BlendPreset::PremultipliedMultiply` (`dst × src + dst·(1−a)`), the tint's
//!     colour with alpha 1: where the target is opaque this is the multiply above, where it is
//!     transparent the pixel below stays (a plain multiply of a transparent premultiplied texel
//!     would make it black), and the command's alpha does not fade it.
//!
//!   A target is never drawn into itself.
//!
//! ## 6. The commands ([`DrawCommand`]; match with a wildcard arm, commands are added in time)
//! - `Image`: the picture (`ImageSource::Region` as given; `ImageSource::Frame` through the
//!   [`FrameResolver`] passed with the snapshot - an unknown frame draws nothing; `ImageSource::
//!   Target` above) fills a BOX of `width` × `height` centred on `center`, rotated `rotation`
//!   degrees clockwise about the centre. `DrawImageFit::Stretch` fills the box;
//!   `DrawImageFit::Contain` draws it at [`fitted_size`] centred in the box (aspect kept). A box
//!   with a zero or negative side draws nothing.
//! - `Rectangle`: centred on `center`, `width` × `height`, rotated about its centre. The fill
//!   (`fill`; alpha 0 = none) first, then the outline (`stroke`, `stroke_width` > 0) lying INSIDE
//!   the edge (`SpriteBatch::draw_rectangle`'s form). `corner_radius` > 0 rounds the corners
//!   (fill and outline; an approximation from triangles is fine), capped at half the shorter
//!   side.
//! - `Circle`: the fill, then the outline CENTRED on the radius (`SpriteBatch::draw_circle`'s
//!   form); segments chosen from the radius.
//! - `Line`: a segment `thickness` wide, centred on the line between the ends (butt ends).
//! - `Polygon`: a SIMPLE polygon, convex or concave, in either winding: the fill exactly its inside
//!   (cut into triangles by ear clipping - a fan from `points[0]` is right only for a convex one),
//!   then the outline as lines `stroke_width` wide through every point, closed. An outline that
//!   crosses itself cannot be filled exactly (warned once).
//! - `TextBox`: a paragraph, through [`text::TextLayout::layout_box`], placed with
//!   [`text::place_text_box`] (the box's top-left corner, its first baseline `ascent` below it,
//!   the rotation about that corner); its quads are drawn like a line's.
//! - `Text`: one line, through the [`text::TextLayout`] passed with the snapshot: measure it,
//!   lay it out, and place the glyph quads with [`text::place_text`] (alignment, the
//!   middle-of-line `y`, the rotation about `position`). Each glyph quad's `source` is drawn into
//!   its `destination` from the glyph atlas texture named by the quad (coverage in the alpha
//!   channel, white colour), tinted by the command's `color` and `alpha`. A font the layout does
//!   not have draws nothing (warned once). GLYPH TEXTURE IDS are the text facility's own:
//!   ids at or above [`text::TEXT_TEXTURE_ID_BASE`]; the texture registry never hands them out.
//! - `PushTransform`, `PopTransform`, `PushClip`, `PopClip`, `SetBlend`, `BeginTarget`,
//!   `EndTarget`: sections 3 to 5.
//! - Commands are never refused by the renderer for their numbers: [`DrawList`] refuses
//!   non-finite numbers when they are added, and clamps alphas to 0..1.
//!
//! ## 7. What the renderer reports back
//! Nothing is required. Pointer mapping uses the engine's own presentation, so the renderer
//! need not report its letterbox; the start gate's hit test reads the engine's last
//! `FrameOutput`.

mod images;
mod list;
pub mod text;
mod texture;

pub use images::{fitted_size, DrawImageFit, DrawImageLibrary, ImageRegion};
pub use list::{
    BlendMode, CircleCommand, CircleOptions, DrawCommand, DrawHitRegion, DrawList, DrawListSnapshot, ImageCommand,
    ImageOptions, ImageSource, LineCommand, PolygonCommand, PolygonOptions, RectangleCommand, RectangleOptions, TextAlign,
    TextBoxCommand, TextBoxOptions, TextCommand, TextOptions,
};
pub use texture::{TextureInfo, TextureRegistry, TextureUpload, MAX_TEXTURE_DIMENSION};

use crate::ids::{FrameRef, LayerId, SceneId, ViewId};
use crate::math::SizeF;
use crate::math::{Color, RectangleF, Transform2D};
use crate::presentation::{PresentationTransform, RenderScalingFilter};

/// Turns a tilesheet frame into a picture (the tilesheet registry implements it).
pub trait FrameResolver {
    /// The picture of a frame, or `None` when the sheet, region or frame does not exist.
    fn resolve_frame(&self, frame: FrameRef) -> Option<ImageRegion>;

    /// The largest picture size any frame may have, when the resolver knows it (scene rendering
    /// grows its culling by it, so tall art standing on cells below the view is not cut off).
    /// The default: not known (a fixed allowance is used). Not in .NET.
    fn max_frame_size(&self) -> Option<SizeF> {
        None
    }
}

/// A resolver that knows no frames (for drawing that uses none).
#[derive(Clone, Copy, Debug, Default)]
pub struct NoFrames;

impl FrameResolver for NoFrames {
    fn resolve_frame(&self, _frame: FrameRef) -> Option<ImageRegion> {
        None
    }
}

/// What a scene layer is drawn with, through one view (scene rendering fills it).
///
/// A WRAPPING layer is seen as several translated IMAGES; scene rendering calls each contributor
/// once per visible image, with `world_to_screen` already including that image's translation
/// (`image_offsets[image_index]`, in world pixels). A contributor that draws something ONCE per
/// view whatever the wrapping (a view's darkness overlay) draws it on image 0 and places what lies
/// in the other images by the differences of the offsets. A layer that does not wrap has one
/// image, offset zero.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayerDrawContext<'a> {
    /// The scene.
    pub scene: SceneId,
    /// The layer being drawn.
    pub layer: LayerId,
    /// The view it is drawn through.
    pub view: ViewId,
    /// World pixels of the layer to playfield (screen) pixels: camera, zoom and parallax.
    pub world_to_screen: Transform2D,
    /// The part of the layer's world that the view shows (for culling), in world pixels.
    pub visible_world: RectangleF,
    /// The view's zoom.
    pub zoom: f32,
    /// The engine's simulated time, in seconds.
    pub time: f64,
    /// Which image of the layer this call draws (0 for a layer that does not wrap).
    pub image_index: usize,
    /// The translations (world pixels) of every image drawn through this view, this call's at
    /// `image_index`.
    pub image_offsets: &'a [crate::math::Vector2],
}

impl LayerDrawContext<'_> {
    /// This call's image translation (world pixels).
    pub fn image_offset(&self) -> crate::math::Vector2 {
        self.image_offsets.get(self.image_index).copied().unwrap_or(crate::math::Vector2::ZERO)
    }
}

/// Something that draws on a scene layer besides its tiles: sprites, particles,
/// lights and health bars. Scene rendering calls every contributor for every layer, in layer
/// order, after the layer's tiles.
pub trait LayerDrawContributor {
    /// Adds this contributor's commands for one layer, in SCREEN pixels (apply
    /// `ctx.world_to_screen`, or push it as a transform).
    fn draw_layer(&self, ctx: &LayerDrawContext, frames: &dyn FrameResolver, out: &mut DrawList);
}

/// The renderer seam: something that paints a draw-list snapshot (the browser module's renderer
/// over the graphics crate's sprite batch implements it).
pub trait DrawListConsumer {
    /// Paints one snapshot through the presentation's fit (playfield pixels to the target).
    fn consume(
        &mut self,
        snapshot: &DrawListSnapshot,
        frames: &dyn FrameResolver,
        text: &mut dyn text::TextLayout,
        presentation: &PresentationTransform,
    );
}

/// One snapshot handed to the renderer for this frame, with its place in the drawing order.
#[derive(Clone, Debug)]
pub struct SubmittedList {
    /// Lower is drawn first; equal values keep the order they were submitted in.
    pub z_order: i32,
    /// The snapshot.
    pub snapshot: DrawListSnapshot,
}

/// Everything the renderer draws for one frame (the engine's `take_frame_output`).
#[derive(Clone, Debug, Default)]
pub struct FrameOutput {
    /// The submitted snapshots, in the order submitted.
    pub lists: Vec<SubmittedList>,
    /// The colour of the letterbox bars and of the playfield before anything is drawn.
    pub clear_color: Color,
    /// How the playfield is scaled onto the canvas.
    pub filter: RenderScalingFilter,
}

impl FrameOutput {
    /// The submitted snapshots in drawing order (by z order; equal z keeps submission order).
    pub fn in_draw_order(&self) -> Vec<&SubmittedList> {
        let mut lists: Vec<&SubmittedList> = self.lists.iter().collect();
        lists.sort_by_key(|l| l.z_order);
        lists
    }

    /// Hit-tests every submitted list, topmost first: the hit region of the highest z order (and,
    /// within one list, the one added last) that contains the point.
    pub fn hit_test(&self, x: f32, y: f32) -> Option<DrawHitRegion> {
        self.in_draw_order().into_iter().rev().find_map(|l| l.snapshot.hit_test(x, y).cloned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_output_orders_by_z_and_keeps_submission_order() {
        let mut a = DrawList::new();
        a.hit_region(10.0, 10.0, 20.0, 20.0, "a");
        let mut b = DrawList::new();
        b.hit_region(10.0, 10.0, 20.0, 20.0, "b");
        let mut c = DrawList::new();
        c.hit_region(10.0, 10.0, 20.0, 20.0, "c");
        let out = FrameOutput {
            lists: vec![
                SubmittedList { z_order: 5, snapshot: a.publish() },
                SubmittedList { z_order: 0, snapshot: b.publish() },
                SubmittedList { z_order: 5, snapshot: c.publish() },
            ],
            ..FrameOutput::default()
        };
        let order: Vec<u64> = out.in_draw_order().iter().map(|l| l.snapshot.number()).collect();
        assert_eq!(order, [1, 1, 1]);
        let ids: Vec<String> = out.in_draw_order().iter().map(|l| l.snapshot.hit_regions()[0].id.clone()).collect();
        assert_eq!(ids, ["b", "a", "c"]);
        assert_eq!(out.hit_test(10.0, 10.0).unwrap().id, "c");
        assert!(out.hit_test(100.0, 100.0).is_none());
        assert!(NoFrames.resolve_frame(FrameRef { tilesheet: crate::handle::Handle::from_parts(0, 0), region: 0, x: 0, y: 0 }).is_none());
    }
}
