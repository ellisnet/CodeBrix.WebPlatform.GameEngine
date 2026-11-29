//! [`DrawList`], its commands and its immutable [`DrawListSnapshot`].

use std::sync::Arc;

use super::images::{DrawImageFit, DrawImageLibrary, ImageRegion};
use crate::ids::{FontKey, FrameRef, RenderTargetId};
use crate::math::{clamp01, Color, RectangleF, Transform2D, Vector2};

/// Where an image command's picture comes from.
#[derive(Clone, Debug, PartialEq)]
pub enum ImageSource {
    /// A picture already resolved (an asset key + frame through the library, or a region the
    /// game made itself).
    Region(ImageRegion),
    /// A tilesheet frame, resolved by the renderer through a `FrameResolver`.
    Frame(FrameRef),
    /// A render target's texture (lighting and compositing).
    Target(RenderTargetId),
}

/// Draw an image.
#[derive(Clone, Debug, PartialEq)]
pub struct ImageCommand {
    /// The picture.
    pub source: ImageSource,
    /// The centre of the box.
    pub center: Vector2,
    /// The box's width.
    pub width: f32,
    /// The box's height.
    pub height: f32,
    /// Clockwise degrees about the centre.
    pub rotation: f32,
    /// 0..1.
    pub alpha: f32,
    /// How the picture fills the box.
    pub fit: DrawImageFit,
    /// A colour the picture is multiplied by (white = unchanged).
    pub tint: Color,
}

/// Draw a rectangle.
#[derive(Clone, Debug, PartialEq)]
pub struct RectangleCommand {
    /// The centre.
    pub center: Vector2,
    /// The width.
    pub width: f32,
    /// The height.
    pub height: f32,
    /// The fill (transparent = no fill).
    pub fill: Color,
    /// The outline colour (transparent = none).
    pub stroke: Color,
    /// The outline's width in pixels (0 = none).
    pub stroke_width: f32,
    /// The corner radius in pixels (0 = square corners).
    pub corner_radius: f32,
    /// 0..1.
    pub alpha: f32,
    /// Clockwise degrees about the centre.
    pub rotation: f32,
}

/// Draw a circle.
#[derive(Clone, Debug, PartialEq)]
pub struct CircleCommand {
    /// The centre.
    pub center: Vector2,
    /// The radius.
    pub radius: f32,
    /// The fill (transparent = no fill).
    pub fill: Color,
    /// The outline colour (transparent = none).
    pub stroke: Color,
    /// The outline's width (0 = none).
    pub stroke_width: f32,
    /// 0..1.
    pub alpha: f32,
}

/// Draw a line (not in .NET's draw lists; the sprite batch has it).
#[derive(Clone, Debug, PartialEq)]
pub struct LineCommand {
    /// One end.
    pub from: Vector2,
    /// The other end.
    pub to: Vector2,
    /// The colour.
    pub color: Color,
    /// The thickness in pixels.
    pub thickness: f32,
    /// 0..1.
    pub alpha: f32,
}

/// Draw a filled (and optionally outlined) polygon: a triangle, a diamond, a star, an L - any simple
/// outline, convex or concave.
/// Not in .NET's draw lists; the sprite batch's triangles draw it (a fan from the first point).
/// Scene rendering uses it for fog and debug shapes on isometric, hex and oblique layers.
#[derive(Clone, Debug, PartialEq)]
pub struct PolygonCommand {
    /// The corners in order (clockwise or counter-clockwise), at least three; the outline closes
    /// from the last back to the first.
    pub points: Vec<Vector2>,
    /// The fill (transparent = no fill).
    pub fill: Color,
    /// The outline colour (transparent = none).
    pub stroke: Color,
    /// The outline's width in pixels (0 = none).
    pub stroke_width: f32,
    /// 0..1.
    pub alpha: f32,
}

/// Horizontal alignment of a text line at its point.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextAlign {
    /// The line starts at the point.
    Left,
    /// The line is centred on the point (the default, as .NET).
    #[default]
    Center,
    /// The line ends at the point.
    Right,
}

/// Draw one line of text.
#[derive(Clone, Debug, PartialEq)]
pub struct TextCommand {
    /// The text (one line).
    pub text: String,
    /// The alignment point; its y is the MIDDLE of the line.
    pub position: Vector2,
    /// The font.
    pub font: FontKey,
    /// The size in pixels.
    pub size: f32,
    /// The colour.
    pub color: Color,
    /// The alignment at the point.
    pub align: TextAlign,
    /// 0..1.
    pub alpha: f32,
    /// Clockwise degrees about the point.
    pub rotation: f32,
}

/// Draw a PARAGRAPH in a box of a given width: the text wraps (after spaces, or anywhere), each
/// line aligned in the box, with an optional limit of lines or height and an optional shrink to
/// fit. Laid out through [`crate::draw::text::TextLayout::layout_box`].
#[derive(Clone, Debug, PartialEq)]
pub struct TextBoxCommand {
    /// The text (`\n` breaks a line).
    pub text: String,
    /// The box's TOP-LEFT corner (unlike [`TextCommand`], whose point is the middle of its line).
    pub position: Vector2,
    /// The box's width: no line is wider (but a single character wider than the box).
    pub width: f32,
    /// The font.
    pub font: FontKey,
    /// The size in pixels (the largest size when shrinking to fit).
    pub size: f32,
    /// The colour.
    pub color: Color,
    /// How the box is laid out, its alpha and its rotation (clockwise degrees about the box's
    /// top-left corner).
    pub options: TextBoxOptions,
}

/// The options of [`DrawList::text_box`]: how the paragraph is laid out in its box. Write literals
/// with `..TextBoxOptions::default()`: fields are added as the engine grows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextBoxOptions {
    /// How each line sits in the box's width (default [`TextAlign::Left`]).
    pub align: TextAlign,
    /// 0..1 (default 1).
    pub alpha: f32,
    /// Clockwise degrees about the box's top-left corner (default 0).
    pub rotation: f32,
    /// Allow a break between ANY two characters, not only after spaces (for scripts written
    /// without spaces). Default false.
    pub break_anywhere: bool,
    /// At most this many lines; the rest of the text is cut ([`crate::draw::text::TextBoxLayout::truncated`]).
    pub max_lines: Option<usize>,
    /// At most this height in pixels, from the box's top to the last line's descent; a line
    /// that would end below it is cut, with the rest of the text.
    pub max_height: Option<f32>,
    /// SHRINK TO FIT: `Some(min_size)` makes the text as large as it can be, up to the command's
    /// size and down to `min_size`, so that the whole of it fits the box (its width and its line
    /// or height limit, without breaking a word); below `min_size` it is laid out at `min_size`
    /// and cut ([`crate::draw::text::TextBoxLayout::fits`] is false). None: the size as given.
    pub shrink_to_fit: Option<f32>,
}

impl Default for TextBoxOptions {
    fn default() -> Self {
        TextBoxOptions { align: TextAlign::Left, alpha: 1.0, rotation: 0.0, break_anywhere: false, max_lines: None, max_height: None, shrink_to_fit: None }
    }
}

/// How later commands are blended with what is under them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BlendMode {
    /// Ordinary alpha blending (the default).
    #[default]
    Alpha,
    /// Added (light).
    Additive,
    /// Multiplied (darkness).
    Multiply,
}

/// One draw command. Match with `..` and a wildcard arm: commands are added without a major
/// version.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum DrawCommand {
    /// An image.
    Image(ImageCommand),
    /// A rectangle.
    Rectangle(RectangleCommand),
    /// A circle.
    Circle(CircleCommand),
    /// A line.
    Line(LineCommand),
    /// A line of text.
    Text(TextCommand),
    /// A paragraph wrapped in a box.
    TextBox(TextBoxCommand),
    /// A polygon (simple: convex or concave).
    Polygon(PolygonCommand),
    /// Later commands are drawn through this transform, applied BEFORE the ones already pushed
    /// (the transform pushed last is innermost).
    PushTransform(Transform2D),
    /// Undoes the last `PushTransform`.
    PopTransform,
    /// Later commands are clipped to this rectangle (in the coordinates of the transforms
    /// pushed at the time), intersected with the clips already pushed.
    PushClip(RectangleF),
    /// Undoes the last `PushClip`.
    PopClip,
    /// Later commands blend this way.
    SetBlend(BlendMode),
    /// Later commands draw INTO a render target, cleared first when a colour is given.
    BeginTarget {
        /// The target.
        target: RenderTargetId,
        /// The clear colour, or `None` to keep what it holds.
        clear: Option<Color>,
    },
    /// Later commands draw to the screen again.
    EndTarget,
}

/// A region of a published list that answers a pointer (a button, a link).
#[derive(Clone, Debug, PartialEq)]
pub struct DrawHitRegion {
    /// The game's name for it.
    pub id: String,
    /// Its bounds in playfield pixels (through the transforms pushed when it was added, and cut
    /// to the clips pushed then: a region of a scrolled list answers only where it is shown).
    pub bounds: RectangleF,
}

/// The options of [`DrawList::image`] (the .NET defaults: no rotation, alpha 1, Contain).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImageOptions {
    /// Clockwise degrees about the centre.
    pub rotation: f32,
    /// 0..1.
    pub alpha: f32,
    /// How the picture fills the box.
    pub fit: DrawImageFit,
    /// A colour the picture is multiplied by.
    pub tint: Color,
}

impl Default for ImageOptions {
    fn default() -> Self {
        ImageOptions { rotation: 0.0, alpha: 1.0, fit: DrawImageFit::Contain, tint: Color::WHITE }
    }
}

/// The options of [`DrawList::rectangle`] (no outline, square corners, alpha 1, no rotation).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RectangleOptions {
    /// The outline colour.
    pub stroke: Color,
    /// The outline's width.
    pub stroke_width: f32,
    /// The corner radius.
    pub corner_radius: f32,
    /// 0..1.
    pub alpha: f32,
    /// Clockwise degrees about the centre.
    pub rotation: f32,
}

impl Default for RectangleOptions {
    fn default() -> Self {
        RectangleOptions { stroke: Color::TRANSPARENT, stroke_width: 0.0, corner_radius: 0.0, alpha: 1.0, rotation: 0.0 }
    }
}

/// The options of [`DrawList::circle`] (no outline, alpha 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CircleOptions {
    /// The outline colour.
    pub stroke: Color,
    /// The outline's width.
    pub stroke_width: f32,
    /// 0..1.
    pub alpha: f32,
}

impl Default for CircleOptions {
    fn default() -> Self {
        CircleOptions { stroke: Color::TRANSPARENT, stroke_width: 0.0, alpha: 1.0 }
    }
}

/// The options of [`DrawList::polygon`] (no outline, alpha 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PolygonOptions {
    /// The outline colour.
    pub stroke: Color,
    /// The outline's width.
    pub stroke_width: f32,
    /// 0..1.
    pub alpha: f32,
}

impl Default for PolygonOptions {
    fn default() -> Self {
        PolygonOptions { stroke: Color::TRANSPARENT, stroke_width: 0.0, alpha: 1.0 }
    }
}

/// The options of [`DrawList::text`] (centred, alpha 1, no rotation).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextOptions {
    /// The alignment at the point.
    pub align: TextAlign,
    /// 0..1.
    pub alpha: f32,
    /// Clockwise degrees about the point.
    pub rotation: f32,
}

impl Default for TextOptions {
    fn default() -> Self {
        TextOptions { align: TextAlign::Center, alpha: 1.0, rotation: 0.0 }
    }
}

#[derive(Debug, Default)]
struct SnapshotData {
    number: u64,
    commands: Vec<DrawCommand>,
    hit_regions: Vec<DrawHitRegion>,
}

/// An immutable copy of a draw list, as published (cheap to clone; safe to keep).
#[derive(Clone, Debug, Default)]
pub struct DrawListSnapshot {
    data: Arc<SnapshotData>,
}

impl DrawListSnapshot {
    /// The empty snapshot (number 0).
    pub fn empty() -> DrawListSnapshot {
        DrawListSnapshot::default()
    }

    /// Its number: 1 for a list's first publish, then 2, 3, ... (0 for the empty snapshot).
    pub fn number(&self) -> u64 {
        self.data.number
    }

    /// The commands, in drawing order.
    pub fn commands(&self) -> &[DrawCommand] {
        &self.data.commands
    }

    /// The hit regions, in the order added.
    pub fn hit_regions(&self) -> &[DrawHitRegion] {
        &self.data.hit_regions
    }

    /// The hit region under a point: of those that contain it, the one added LAST (the topmost).
    pub fn hit_test(&self, x: f32, y: f32) -> Option<&DrawHitRegion> {
        let point = Vector2::new(x, y);
        self.data.hit_regions.iter().rev().find(|r| r.bounds.contains(point))
    }

    /// The hit region with this id (the last one added under it).
    pub fn hit_region(&self, id: &str) -> Option<&DrawHitRegion> {
        self.data.hit_regions.iter().rev().find(|r| r.id == id)
    }
}

/// A list of draw commands built every frame (the .NET `DrawList`). Build it, `publish()` it,
/// and submit the snapshot to the engine (`engine.submit(z_order, snapshot)`).
#[derive(Debug, Default)]
pub struct DrawList {
    commands: Vec<DrawCommand>,
    hit_regions: Vec<DrawHitRegion>,
    transforms: Vec<Transform2D>,
    saved_transforms: Vec<Vec<Transform2D>>,
    clips: Vec<Option<RectangleF>>,
    saved_clips: Vec<Vec<Option<RectangleF>>>,
    published: DrawListSnapshot,
    publish_count: u64,
    skipped: u64,
}

impl DrawList {
    /// An empty list.
    pub fn new() -> DrawList {
        DrawList::default()
    }

    /// An empty list with room for `capacity` commands.
    pub fn with_capacity(capacity: usize) -> DrawList {
        DrawList { commands: Vec::with_capacity(capacity), ..DrawList::default() }
    }

    /// Removes every command and hit region (the published snapshot stays).
    pub fn clear(&mut self) {
        self.commands.clear();
        self.hit_regions.clear();
        self.transforms.clear();
        self.saved_transforms.clear();
        self.clips.clear();
        self.saved_clips.clear();
    }

    /// Copies the list into a new immutable snapshot, which becomes [`published`](Self::published)
    /// (latest wins). The list keeps its contents until [`clear`](Self::clear).
    pub fn publish(&mut self) -> DrawListSnapshot {
        self.publish_count += 1;
        self.published = DrawListSnapshot {
            data: Arc::new(SnapshotData {
                number: self.publish_count,
                commands: self.commands.clone(),
                hit_regions: self.hit_regions.clone(),
            }),
        };
        self.published.clone()
    }

    /// The last published snapshot (the empty snapshot before the first publish).
    pub fn published(&self) -> &DrawListSnapshot {
        &self.published
    }

    /// The number of commands.
    pub fn count(&self) -> usize {
        self.commands.len()
    }

    /// The commands so far.
    pub fn commands(&self) -> &[DrawCommand] {
        &self.commands
    }

    /// The hit regions so far.
    pub fn hit_regions(&self) -> &[DrawHitRegion] {
        &self.hit_regions
    }

    /// How many commands were refused so far because a number in them was not finite.
    pub fn skipped_count(&self) -> u64 {
        self.skipped
    }

    /// Adds a command as it is (a transform, clip or target command keeps the hit regions'
    /// transform and clip in step).
    pub fn add(&mut self, command: DrawCommand) {
        match &command {
            DrawCommand::PushTransform(t) => {
                let combined = match self.transforms.last() {
                    Some(outer) => t.then(*outer),
                    None => *t,
                };
                self.transforms.push(combined);
            }
            DrawCommand::PopTransform => {
                self.transforms.pop();
            }
            // A clip is in the transforms of its moment (its box, as the scissor), cut to the
            // clip already in force; `None` = nothing is shown.
            DrawCommand::PushClip(clip) => {
                let local = match self.transforms.last() {
                    None => *clip,
                    Some(t) => t.transform_rect_bounds(*clip),
                };
                let combined = match self.clips.last() {
                    None => Some(local),
                    Some(None) => None,
                    Some(Some(outer)) => outer.intersection(local),
                };
                self.clips.push(combined);
            }
            DrawCommand::PopClip => {
                self.clips.pop();
            }
            // A render target starts with empty stacks; the outer ones come back at its end (the
            // renderer contract).
            DrawCommand::BeginTarget { .. } => {
                self.saved_transforms.push(std::mem::take(&mut self.transforms));
                self.saved_clips.push(std::mem::take(&mut self.clips));
            }
            DrawCommand::EndTarget => {
                self.transforms = self.saved_transforms.pop().unwrap_or_default();
                self.clips = self.saved_clips.pop().unwrap_or_default();
            }
            _ => {}
        }
        self.commands.push(command);
    }

    fn refuse(&mut self, what: &str) {
        self.skipped += 1;
        crate::logging::warn_once(&format!("draw-list-non-finite:{what}"), &format!("A {what} command with a number that is not finite was not drawn."));
    }

    /// Draws a named picture: an asset key and a frame name through the library (`None` frame =
    /// the key's loose picture). Returns false - and draws nothing - when the library has no such
    /// picture (it records the miss and warns once).
    #[allow(clippy::too_many_arguments)]
    pub fn image(&mut self, images: &DrawImageLibrary, asset_key: &str, frame_name: Option<&str>, x: f32, y: f32, width: f32, height: f32, options: ImageOptions) -> bool {
        match images.get(asset_key, frame_name) {
            Some(region) => self.image_region(region, x, y, width, height, options),
            None => false,
        }
    }

    /// Draws a picture the game resolved itself. Returns false when a number is not finite.
    pub fn image_region(&mut self, region: ImageRegion, x: f32, y: f32, width: f32, height: f32, options: ImageOptions) -> bool {
        self.push_image(ImageSource::Region(region), x, y, width, height, options)
    }

    /// Draws a tilesheet frame (resolved by the renderer).
    pub fn image_frame(&mut self, frame: FrameRef, x: f32, y: f32, width: f32, height: f32, options: ImageOptions) -> bool {
        self.push_image(ImageSource::Frame(frame), x, y, width, height, options)
    }

    /// Draws a render target's picture.
    pub fn image_target(&mut self, target: RenderTargetId, x: f32, y: f32, width: f32, height: f32, options: ImageOptions) -> bool {
        self.push_image(ImageSource::Target(target), x, y, width, height, options)
    }

    fn push_image(&mut self, source: ImageSource, x: f32, y: f32, width: f32, height: f32, options: ImageOptions) -> bool {
        if ![x, y, width, height, options.rotation, options.alpha].iter().all(|v| v.is_finite()) {
            self.refuse("image");
            return false;
        }
        self.commands.push(DrawCommand::Image(ImageCommand {
            source,
            center: Vector2::new(x, y),
            width,
            height,
            rotation: options.rotation,
            alpha: clamp01(options.alpha),
            fit: options.fit,
            tint: options.tint,
        }));
        true
    }

    /// Draws a rectangle centred on x, y.
    pub fn rectangle(&mut self, x: f32, y: f32, width: f32, height: f32, fill: Color, options: RectangleOptions) {
        if ![x, y, width, height, options.stroke_width, options.corner_radius, options.alpha, options.rotation].iter().all(|v| v.is_finite()) {
            self.refuse("rectangle");
            return;
        }
        self.commands.push(DrawCommand::Rectangle(RectangleCommand {
            center: Vector2::new(x, y),
            width,
            height,
            fill,
            stroke: options.stroke,
            stroke_width: options.stroke_width.max(0.0),
            corner_radius: options.corner_radius.max(0.0),
            alpha: clamp01(options.alpha),
            rotation: options.rotation,
        }));
    }

    /// Draws a rectangle given by its edges (the .NET SKRect form).
    pub fn rectangle_rect(&mut self, rect: RectangleF, fill: Color, options: RectangleOptions) {
        let c = rect.center();
        self.rectangle(c.x, c.y, rect.width, rect.height, fill, options);
    }

    /// Draws a circle.
    pub fn circle(&mut self, x: f32, y: f32, radius: f32, fill: Color, options: CircleOptions) {
        if ![x, y, radius, options.stroke_width, options.alpha].iter().all(|v| v.is_finite()) {
            self.refuse("circle");
            return;
        }
        self.commands.push(DrawCommand::Circle(CircleCommand {
            center: Vector2::new(x, y),
            radius: radius.max(0.0),
            fill,
            stroke: options.stroke,
            stroke_width: options.stroke_width.max(0.0),
            alpha: clamp01(options.alpha),
        }));
    }

    /// Draws a line.
    pub fn line(&mut self, from: Vector2, to: Vector2, color: Color, thickness: f32, alpha: f32) {
        if !(from.is_finite() && to.is_finite() && thickness.is_finite() && alpha.is_finite()) {
            self.refuse("line");
            return;
        }
        self.commands.push(DrawCommand::Line(LineCommand { from, to, color, thickness: thickness.max(0.0), alpha: clamp01(alpha) }));
    }

    /// Draws a polygon (convex or concave, not crossing itself) through `points` (at least three, in order). Returns false - and
    /// draws nothing - for fewer than three points or a number that is not finite. Not in .NET.
    pub fn polygon(&mut self, points: &[Vector2], fill: Color, options: PolygonOptions) -> bool {
        if points.len() < 3 {
            crate::logging::warn_once("draw-list-polygon-points", "A polygon command with fewer than three points was not drawn.");
            return false;
        }
        if !(points.iter().all(|p| p.is_finite()) && options.stroke_width.is_finite() && options.alpha.is_finite()) {
            self.refuse("polygon");
            return false;
        }
        self.commands.push(DrawCommand::Polygon(PolygonCommand {
            points: points.to_vec(),
            fill,
            stroke: options.stroke,
            stroke_width: options.stroke_width.max(0.0),
            alpha: clamp01(options.alpha),
        }));
        true
    }

    /// Draws one line of text; y is the MIDDLE of the line.
    #[allow(clippy::too_many_arguments)]
    pub fn text(&mut self, text: &str, x: f32, y: f32, font: &FontKey, size: f32, color: Color, options: TextOptions) {
        if ![x, y, size, options.alpha, options.rotation].iter().all(|v| v.is_finite()) {
            self.refuse("text");
            return;
        }
        self.commands.push(DrawCommand::Text(TextCommand {
            text: text.to_string(),
            position: Vector2::new(x, y),
            font: font.clone(),
            size: size.max(0.0),
            color,
            align: options.align,
            alpha: clamp01(options.alpha),
            rotation: options.rotation,
        }));
    }

    /// Draws a PARAGRAPH in a box `width` wide whose TOP-LEFT corner is at x, y: the text wraps
    /// to the width (after spaces; anywhere with `break_anywhere`), each line aligned in the box,
    /// cut at a line or height limit, or shrunk to fit; faded and rotated (see [`TextBoxOptions`]).
    /// Lay the same
    /// text out with [`crate::draw::text::TextLayout::layout_box`] (the game's fonts implement it)
    /// to know its lines, its height and its bounds before drawing (for a hit region:
    /// [`DrawList::hit_region_rect`]).
    #[allow(clippy::too_many_arguments)]
    pub fn text_box(&mut self, text: &str, x: f32, y: f32, width: f32, font: &FontKey, size: f32, color: Color, options: TextBoxOptions) {
        let numbers = [x, y, width, size, options.alpha, options.rotation, options.max_height.unwrap_or(0.0), options.shrink_to_fit.unwrap_or(0.0)];
        if !numbers.iter().all(|v| v.is_finite()) {
            self.refuse("text box");
            return;
        }
        self.commands.push(DrawCommand::TextBox(TextBoxCommand {
            text: text.to_string(),
            position: Vector2::new(x, y),
            width: width.max(0.0),
            font: font.clone(),
            size: size.max(0.0),
            color,
            options: TextBoxOptions {
                alpha: clamp01(options.alpha),
                max_height: options.max_height.map(|h| h.max(0.0)),
                shrink_to_fit: options.shrink_to_fit.map(|m| m.max(0.0)),
                ..options
            },
        }));
    }

    /// Adds a hit region covering a rectangle (its top-left corner and size), as
    /// [`DrawList::hit_region`] does for a centre: for the bounds of a text box
    /// ([`crate::draw::text::TextBoxLayout::bounds`]) or of anything else known by its corner.
    pub fn hit_region_rect(&mut self, rect: RectangleF, id: &str) {
        self.hit_region(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0, rect.width, rect.height, id);
    }

    /// Adds a hit region centred on x, y (through the transforms pushed now: its bounds are the
    /// box around the transformed rectangle, cut to the clips pushed now - a region wholly
    /// clipped away is not added). A region added while drawing INTO A RENDER TARGET
    /// (between `begin_target` and `end_target`) is not on the screen and is not added (warned
    /// once): add it outside the target, where the target's picture is drawn.
    pub fn hit_region(&mut self, x: f32, y: f32, width: f32, height: f32, id: &str) {
        if ![x, y, width, height].iter().all(|v| v.is_finite()) {
            self.refuse("hit region");
            return;
        }
        if !self.saved_transforms.is_empty() {
            crate::logging::warn_once(
                &format!("hit-region-in-target:{id}"),
                &format!("The hit region \"{id}\" was added inside a render target, where nothing can be clicked; it is left out."),
            );
            return;
        }
        let local = RectangleF::from_center(Vector2::new(x, y), width, height);
        let bounds = match self.transforms.last() {
            None => local,
            Some(t) => t.transform_rect_bounds(local),
        };
        let bounds = match self.clips.last() {
            None => Some(bounds),
            Some(None) => None,
            Some(Some(clip)) => clip.intersection(bounds),
        };
        if let Some(bounds) = bounds {
            self.hit_regions.push(DrawHitRegion { id: id.to_string(), bounds });
        }
    }

    /// Pushes a transform (see [`DrawCommand::PushTransform`]).
    pub fn push_transform(&mut self, transform: Transform2D) {
        self.add(DrawCommand::PushTransform(transform));
    }

    /// Pops the last transform.
    pub fn pop_transform(&mut self) {
        self.add(DrawCommand::PopTransform);
    }

    /// Pushes a clip rectangle.
    pub fn push_clip(&mut self, clip: RectangleF) {
        self.add(DrawCommand::PushClip(clip));
    }

    /// Pops the last clip rectangle.
    pub fn pop_clip(&mut self) {
        self.add(DrawCommand::PopClip);
    }

    /// Sets how later commands blend.
    pub fn set_blend(&mut self, blend: BlendMode) {
        self.add(DrawCommand::SetBlend(blend));
    }

    /// Later commands draw into a render target.
    pub fn begin_target(&mut self, target: RenderTargetId, clear: Option<Color>) {
        self.add(DrawCommand::BeginTarget { target, clear });
    }

    /// Later commands draw to the screen again.
    pub fn end_target(&mut self) {
        self.add(DrawCommand::EndTarget);
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::TextureId;

    fn library() -> DrawImageLibrary {
        let mut images = DrawImageLibrary::new();
        images.add_atlas("ships", [("blue.png", ImageRegion::new(TextureId(7), RectangleF::new(0.0, 0.0, 64.0, 64.0)))]);
        images
    }

    #[test]
    fn commands_are_kept_in_order_and_published_as_numbered_snapshots() {
        let images = library();
        let mut list = DrawList::new();
        assert_eq!(list.published().number(), 0);
        assert!(list.image(&images, "ships", Some("blue.png"), 100.0, 50.0, 64.0, 64.0, ImageOptions::default()));
        list.circle(5.0, 5.0, 3.0, Color::WHITE, CircleOptions::default());
        list.rectangle(640.0, 40.0, 400.0, 48.0, Color::from_argb(0xC0101830), RectangleOptions { stroke: Color::CYAN, stroke_width: 2.0, corner_radius: 8.0, ..RectangleOptions::default() });
        list.text("SCORE 10", 640.0, 40.0, &FontKey::new("ui"), 28.0, Color::WHITE, TextOptions::default());
        list.line(Vector2::ZERO, Vector2::ONE, Color::RED, 2.0, 1.0);
        assert_eq!(list.count(), 5);
        let first = list.publish();
        assert_eq!(first.number(), 1);
        assert!(matches!(first.commands()[0], DrawCommand::Image(ImageCommand { source: ImageSource::Region(r), .. }) if r.texture == TextureId(7)));
        assert!(matches!(first.commands()[3], DrawCommand::Text(TextCommand { align: TextAlign::Center, .. })));
        list.clear();
        assert_eq!(list.count(), 0);
        assert_eq!(list.published().commands().len(), 5);
        let second = list.publish();
        assert_eq!(second.number(), 2);
        assert!(second.commands().is_empty());
        assert_eq!(first.commands().len(), 5, "an old snapshot is unchanged");
    }

    #[test]
    fn a_missing_picture_draws_nothing() {
        let images = library();
        let mut list = DrawList::new();
        assert!(!list.image(&images, "ships", Some("nope.png"), 0.0, 0.0, 1.0, 1.0, ImageOptions::default()));
        assert_eq!(list.count(), 0);
        assert_eq!(images.missing(), vec!["ships / nope.png".to_string()]);
    }

    #[test]
    fn non_finite_numbers_are_refused_and_values_clamped() {
        let mut list = DrawList::new();
        list.circle(f32::NAN, 0.0, 1.0, Color::WHITE, CircleOptions::default());
        list.rectangle(0.0, 0.0, f32::INFINITY, 1.0, Color::WHITE, RectangleOptions::default());
        list.text("x", 0.0, f32::NAN, &FontKey::new("f"), 1.0, Color::WHITE, TextOptions::default());
        list.line(Vector2::new(f32::NAN, 0.0), Vector2::ZERO, Color::WHITE, 1.0, 1.0);
        list.hit_region(f32::NAN, 0.0, 1.0, 1.0, "x");
        assert!(!list.image_frame(FrameRef { tilesheet: crate::handle::Handle::from_parts(0, 0), region: 0, x: 0, y: 0 }, 0.0, 0.0, f32::NAN, 1.0, ImageOptions::default()));
        assert_eq!(list.count(), 0);
        assert!(list.hit_regions().is_empty());
        assert_eq!(list.skipped_count(), 6);
        list.circle(0.0, 0.0, -3.0, Color::WHITE, CircleOptions { alpha: 7.0, ..CircleOptions::default() });
        match &list.commands()[0] {
            DrawCommand::Circle(c) => {
                assert_eq!(c.radius, 0.0);
                assert_eq!(c.alpha, 1.0);
            }
            _ => panic!("expected a circle"),
        }
    }

    #[test]
    fn hit_testing_finds_the_topmost_region() {
        let mut list = DrawList::new();
        list.hit_region(640.0, 40.0, 400.0, 48.0, "bar");
        list.hit_region(640.0, 40.0, 40.0, 40.0, "pause-button");
        let snapshot = list.publish();
        assert_eq!(snapshot.hit_test(640.0, 40.0).unwrap().id, "pause-button");
        assert_eq!(snapshot.hit_test(500.0, 40.0).unwrap().id, "bar");
        assert!(snapshot.hit_test(840.0, 40.0).is_none(), "the right edge is outside");
        assert!(snapshot.hit_test(440.0, 40.0).is_some(), "the left edge is inside");
        assert_eq!(snapshot.hit_region("bar").unwrap().bounds, RectangleF::new(440.0, 16.0, 400.0, 48.0));
        assert!(DrawListSnapshot::empty().hit_test(0.0, 0.0).is_none());
    }

    #[test]
    fn hit_regions_follow_pushed_transforms() {
        let mut list = DrawList::new();
        list.push_transform(Transform2D::translation(Vector2::new(100.0, 0.0)));
        list.push_transform(Transform2D::scale(Vector2::new(2.0, 2.0)));
        list.hit_region(10.0, 10.0, 10.0, 10.0, "inner");
        list.pop_transform();
        list.hit_region(10.0, 10.0, 10.0, 10.0, "outer");
        list.pop_transform();
        list.hit_region(10.0, 10.0, 10.0, 10.0, "plain");
        let s = list.publish();
        assert_eq!(s.hit_region("inner").unwrap().bounds, RectangleF::new(110.0, 10.0, 20.0, 20.0));
        assert_eq!(s.hit_region("outer").unwrap().bounds, RectangleF::new(105.0, 5.0, 10.0, 10.0));
        assert_eq!(s.hit_region("plain").unwrap().bounds, RectangleF::new(5.0, 5.0, 10.0, 10.0));
        list.clear();
        list.pop_transform();
        list.hit_region(10.0, 10.0, 10.0, 10.0, "after-clear");
        assert_eq!(list.hit_regions()[0].bounds, RectangleF::new(5.0, 5.0, 10.0, 10.0));
    }

    #[test]
    fn polygons_need_three_finite_points() {
        let mut list = DrawList::new();
        let diamond = [Vector2::new(16.0, 0.0), Vector2::new(32.0, 8.0), Vector2::new(16.0, 16.0), Vector2::new(0.0, 8.0)];
        assert!(list.polygon(&diamond, Color::BLACK, PolygonOptions { alpha: 2.0, ..PolygonOptions::default() }));
        assert!(!list.polygon(&diamond[..2], Color::BLACK, PolygonOptions::default()));
        assert!(!list.polygon(&[Vector2::ZERO, Vector2::ONE, Vector2::new(f32::NAN, 0.0)], Color::BLACK, PolygonOptions::default()));
        assert_eq!(list.count(), 1);
        match &list.commands()[0] {
            DrawCommand::Polygon(p) => {
                assert_eq!(p.points.len(), 4);
                assert_eq!(p.alpha, 1.0);
            }
            _ => panic!("expected a polygon"),
        }
    }

    #[test]
    fn state_commands_are_recorded() {
        let mut list = DrawList::with_capacity(8);
        list.push_clip(RectangleF::new(0.0, 0.0, 10.0, 10.0));
        list.set_blend(BlendMode::Additive);
        list.begin_target(RenderTargetId(1), Some(Color::BLACK));
        assert!(list.image_target(RenderTargetId(2), 5.0, 5.0, 10.0, 10.0, ImageOptions::default()));
        list.end_target();
        list.pop_clip();
        list.rectangle_rect(RectangleF::new(0.0, 0.0, 4.0, 2.0), Color::WHITE, RectangleOptions::default());
        assert_eq!(list.count(), 7);
        assert!(matches!(list.commands()[2], DrawCommand::BeginTarget { target: RenderTargetId(1), clear: Some(_) }));
        assert!(matches!(&list.commands()[6], DrawCommand::Rectangle(r) if r.center == Vector2::new(2.0, 1.0)));
    }

    #[test]
    fn hit_regions_are_cut_to_their_clips_and_left_out_of_render_targets() {
        let mut list = DrawList::new();
        list.push_clip(RectangleF::new(0.0, 0.0, 100.0, 50.0));
        list.hit_region(50.0, 50.0, 40.0, 40.0, "half");
        list.hit_region(50.0, 200.0, 10.0, 10.0, "scrolled away");
        list.push_transform(Transform2D::translation(Vector2::new(10.0, 0.0)));
        list.push_clip(RectangleF::new(0.0, 0.0, 20.0, 20.0));
        list.hit_region(5.0, 5.0, 100.0, 100.0, "inner");
        list.pop_clip();
        list.pop_transform();
        list.pop_clip();
        list.hit_region(500.0, 500.0, 10.0, 10.0, "free");
        list.begin_target(RenderTargetId(1), None);
        list.hit_region(5.0, 5.0, 10.0, 10.0, "in target");
        list.end_target();
        let ids: Vec<&str> = list.hit_regions().iter().map(|r| r.id.as_str()).collect();
        assert_eq!(ids, ["half", "inner", "free"]);
        assert_eq!(list.hit_regions()[0].bounds, RectangleF::new(30.0, 30.0, 40.0, 20.0), "cut to the clip");
        assert_eq!(list.hit_regions()[1].bounds, RectangleF::new(10.0, 0.0, 20.0, 20.0), "cut to the inner clip, in its transform");
        let snapshot = list.publish();
        assert!(snapshot.hit_test(50.0, 60.0).is_none(), "outside the clip nothing answers");
        assert_eq!(snapshot.hit_test(50.0, 40.0).map(|r| r.id.as_str()), Some("half"));
    }
}
