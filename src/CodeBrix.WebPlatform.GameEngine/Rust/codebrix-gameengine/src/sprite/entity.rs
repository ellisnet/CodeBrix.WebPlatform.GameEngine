//! [`Sprite`]: one picture on a layer, with its movement, animator, collision settings and the
//! visual-only resize, pulse and jiggle.

use super::grid::LayerGrid;
use crate::animation::{Animator, AnimatorEvent};
use crate::collision::{CollisionAdjust, TileCollisionType};
use crate::error::EngineError;
use crate::ids::{FrameRef, LayerId};
use crate::math::{Color, RectangleF, SizeF, Transform2D, Vector2};
use crate::movement::{MovementController, MovementEvent};
use crate::value_bag::TypedValueBag;

/// Where a sprite sits across its cell (the .NET `HorizAlign`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum HorizontalAlignment {
    /// At the cell's left edge.
    Left,
    /// Centred (the default).
    #[default]
    Center,
    /// At the cell's right edge.
    Right,
}

/// Where a sprite sits down its cell (the .NET `VertAlign`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum VerticalAlignment {
    /// At the cell's top.
    Top,
    /// Centred.
    Center,
    /// Standing on the cell's bottom (the default).
    #[default]
    Bottom,
}

/// A resize in progress (`ResizeTo`, `ScaleBy`, or one leg of a pulse); every field readable and
/// settable.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResizeState {
    /// The size the leg started at.
    pub from: SizeF,
    /// The size it ends at.
    pub to: SizeF,
    /// The leg's length.
    pub duration_seconds: f64,
    /// The leg's time so far.
    pub elapsed_seconds: f64,
    /// The pulse this leg belongs to, if any.
    pub pulse: Option<PulseState>,
}

/// A pulse (`PulseTo` / `PulseBy`): grow to a peak, shrink back, perhaps for ever.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PulseState {
    /// The size before the pulse (it shrinks back to this).
    pub base: SizeF,
    /// The size at the top of the pulse.
    pub peak: SizeF,
    /// The growing leg's length.
    pub grow_seconds: f64,
    /// The shrinking leg's length.
    pub shrink_seconds: f64,
    /// Whether it repeats until stopped.
    pub looping: bool,
    /// Whether the leg running is the growing one.
    pub growing: bool,
}

/// How to jiggle (a visual-only shake: never moves the position, the render size or the collision
/// box).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JiggleOptions {
    /// Pixels of horizontal shake (default 2).
    pub intensity_x: f32,
    /// Pixels of vertical shake (default 2).
    pub intensity_y: f32,
    /// Shakes per second (default 10).
    pub speed: f32,
    /// How long it lasts (default 0.25 s; not read when looping).
    pub duration_seconds: f64,
    /// Whether it lasts until stopped (default false).
    pub looping: bool,
    /// Whether a timed jiggle dies away over its duration (default true).
    pub fade_out: bool,
}

impl Default for JiggleOptions {
    fn default() -> Self {
        JiggleOptions { intensity_x: 2.0, intensity_y: 2.0, speed: 10.0, duration_seconds: 0.25, looping: false, fade_out: true }
    }
}

/// A jiggle in progress.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JiggleState {
    /// How it jiggles.
    pub options: JiggleOptions,
    /// Its time so far.
    pub elapsed_seconds: f64,
}

impl JiggleState {
    /// The visual offset now, in world pixels.
    pub fn offset(&self) -> Vector2 {
        let o = &self.options;
        let t = self.elapsed_seconds;
        let amplitude = if o.looping || !o.fade_out || o.duration_seconds <= 0.0 {
            1.0
        } else {
            (1.0 - t / o.duration_seconds).clamp(0.0, 1.0)
        } as f32;
        let phase = (std::f64::consts::TAU * o.speed as f64 * t) as f32;
        Vector2::new(o.intensity_x * phase.sin(), o.intensity_y * (phase * 1.31 + 0.7).sin()) * amplitude
    }
}

/// What a sprite reports.
#[derive(Clone, Debug, PartialEq)]
pub enum SpriteEventKind {
    /// A resize finished, a pulse leg finished, or a resize or pulse was cancelled (the .NET
    /// `ResizeComplete`).
    ResizeComplete,
    /// From its movement controller.
    Movement(MovementEvent),
    /// From its animator.
    Animator(AnimatorEvent),
}

/// The axis-aligned box enclosing a rectangle rotated by `rotation` degrees clockwise about its
/// centre.
pub(crate) fn rotated_bounds(r: RectangleF, rotation: f32) -> RectangleF {
    if rotation == 0.0 {
        return r;
    }
    let t = Transform2D::rotation_degrees_about(rotation, r.center());
    let corners = [
        Vector2::new(r.left(), r.top()),
        Vector2::new(r.right(), r.top()),
        Vector2::new(r.left(), r.bottom()),
        Vector2::new(r.right(), r.bottom()),
    ]
    .map(|p| t.transform_point(p));
    let min = corners.iter().fold(corners[0], |m, p| m.min(*p));
    let max = corners.iter().fold(corners[0], |m, p| m.max(*p));
    RectangleF::from_ltrb(min.x, min.y, max.x, max.y)
}

pub(crate) use crate::engine::push_bounded;

fn valid_size(size: SizeF) -> Option<SizeF> {
    (size.width.is_finite() && size.height.is_finite()).then(|| SizeF::new(size.width.max(0.0), size.height.max(0.0)))
}

fn lerp_size(a: SizeF, b: SizeF, t: f32) -> SizeF {
    SizeF::new(a.width + (b.width - a.width) * t, a.height + (b.height - a.height) * t)
}

/// One sprite (the .NET `Sprite`; made only by [`super::SpriteManager::create_sprite`]). Its
/// POSITION is in grid cells of its layer; render size, nudges and collision boxes are pixels.
#[derive(Clone, Debug)]
pub struct Sprite {
    pub(crate) name: Option<String>,
    pub(crate) layer: LayerId,
    pub(crate) sequence: u64,
    position: Vector2,
    /// Whether it is drawn.
    pub visible: bool,
    frame: FrameRef,
    render_size: SizeF,
    rotation: f32,
    /// Where it sits across its cell.
    pub horiz_align: HorizontalAlignment,
    /// Where it sits down its cell.
    pub vert_align: VerticalAlignment,
    /// A pixel offset across (visual placement, not movement).
    pub nudge_x: f32,
    /// A pixel offset down.
    pub nudge_y: f32,
    /// Its drawing order among the layer's sprites (lower first; equal keeps creation order).
    /// Not in .NET as a sprite property.
    pub z_order: i32,
    /// Its opacity, 0..1. Not in .NET.
    pub alpha: f32,
    /// A colour its picture is multiplied by (white = as drawn). Not in .NET.
    pub tint: Color,
    /// Its movement.
    pub movement: MovementController,
    /// Its animator (.NET `TileAnimator`), if it animates.
    pub animator: Option<Animator>,
    /// The game's own values.
    pub value_bag: TypedValueBag,
    collision_profile: String,
    collision_adjust: CollisionAdjust,
    collision_type: TileCollisionType,
    /// Let each new frame set the collision inset (.NET `AdjustCollisionAreaByFrame`).
    pub adjust_collision_area_by_frame: bool,
    /// Let each new frame set the collision type (.NET `CollisionTypeByFrame`).
    pub collision_type_by_frame: bool,
    pub(crate) adjust_seeded: bool,
    pub(crate) type_seeded: bool,
    pub(crate) frame_dirty: bool,
    pub(crate) size_from_frame: bool,
    pub(crate) size_from_layer: bool,
    resize: Option<ResizeState>,
    jiggle: Option<JiggleState>,
    pub(crate) events: Vec<SpriteEventKind>,
}

impl Sprite {
    pub(crate) fn new(layer: LayerId, frame: FrameRef, name: Option<String>, profile: String, render_size: SizeF, sequence: u64) -> Sprite {
        Sprite {
            name,
            layer,
            sequence,
            position: Vector2::ZERO,
            visible: true,
            frame,
            render_size,
            rotation: 0.0,
            horiz_align: HorizontalAlignment::default(),
            vert_align: VerticalAlignment::default(),
            nudge_x: 0.0,
            nudge_y: 0.0,
            z_order: 0,
            alpha: 1.0,
            tint: Color::WHITE,
            movement: MovementController::new(),
            animator: None,
            value_bag: TypedValueBag::default(),
            collision_profile: profile,
            collision_adjust: CollisionAdjust::NONE,
            collision_type: TileCollisionType::None,
            adjust_collision_area_by_frame: false,
            collision_type_by_frame: false,
            adjust_seeded: false,
            type_seeded: false,
            frame_dirty: true,
            size_from_frame: false,
            size_from_layer: false,
            resize: None,
            jiggle: None,
            events: Vec::new(),
        }
    }

    /// Its name (the .NET `ID`), if it has one.
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// Its layer.
    pub fn layer(&self) -> LayerId {
        self.layer
    }

    /// Its creation number (drawing order among equal z orders).
    pub fn sequence(&self) -> u64 {
        self.sequence
    }

    /// Its position, in grid cells.
    pub fn position(&self) -> Vector2 {
        self.position
    }

    /// Moves it to a position in grid cells (.NET `SetPosition`); a position that is not finite
    /// is refused.
    pub fn set_position(&mut self, grid: Vector2) -> Result<(), EngineError> {
        if !grid.is_finite() {
            return Err(EngineError::invalid("A sprite position must be finite."));
        }
        self.position = grid;
        Ok(())
    }

    /// The frame it shows.
    pub fn frame(&self) -> FrameRef {
        self.frame
    }

    /// Shows another frame. The first frame seeds the collision inset and type from the tilesheet
    /// (unless they were set first); later frames move them only with the by-frame flags. The
    /// tilesheet is read at the next engine step (or
    /// [`super::SpriteManager::refresh_frame_metadata`]).
    pub fn set_frame(&mut self, frame: FrameRef) {
        if frame != self.frame {
            self.frame = frame;
            self.frame_dirty = true;
        }
    }

    /// The size it is drawn at, in pixels.
    pub fn render_size(&self) -> SizeF {
        self.render_size
    }

    /// Sets the size it is drawn at (negative becomes 0; not finite is refused).
    pub fn set_render_size(&mut self, size: SizeF) -> Result<(), EngineError> {
        let size = valid_size(size).ok_or_else(|| EngineError::invalid("A render size must be finite."))?;
        self.render_size = size;
        self.size_from_frame = false;
        self.size_from_layer = false;
        Ok(())
    }

    /// Its rotation in degrees, clockwise about the centre of its picture, 0 <= r < 360 (drawing
    /// only: the collision box stays axis-aligned).
    pub fn rotation(&self) -> f32 {
        self.rotation
    }

    /// Sets the rotation (normalised to 0..360; not finite is refused, as .NET refuses it).
    pub fn set_rotation(&mut self, degrees: f32) -> Result<(), EngineError> {
        if !degrees.is_finite() {
            return Err(EngineError::invalid("A sprite rotation must be finite."));
        }
        let r = degrees.rem_euclid(360.0);
        self.rotation = if r >= 360.0 { 0.0 } else { r };
        Ok(())
    }

    /// The name of its collision profile.
    pub fn collision_profile(&self) -> &str {
        &self.collision_profile
    }

    /// Sets its collision profile (.NET `SetCollisionProfile`).
    pub fn set_collision_profile(&mut self, name: &str) {
        self.collision_profile = name.to_string();
    }

    /// Its collision inset (.NET `AdjustCollisionArea`).
    pub fn collision_adjust(&self) -> CollisionAdjust {
        self.collision_adjust
    }

    /// Sets its collision inset (from then on the first frame no longer seeds it).
    pub fn set_collision_adjust(&mut self, adjust: CollisionAdjust) {
        self.collision_adjust = adjust;
        self.adjust_seeded = true;
    }

    /// Its collision type: it collides when this is not `None`.
    pub fn collision_type(&self) -> TileCollisionType {
        self.collision_type
    }

    /// Sets its collision type (from then on the first frame no longer seeds it).
    pub fn set_collision_type(&mut self, collision_type: TileCollisionType) {
        self.collision_type = collision_type;
        self.type_seeded = true;
    }

    /// Whether it collides (a projection of the collision type, as .NET's `CollisionsEnabled`).
    pub fn collisions_enabled(&self) -> bool {
        self.collision_type != TileCollisionType::None
    }

    /// Turns collisions on (a `None` type becomes `Blocking`; a type already set stays) or off
    /// (the type becomes `None`).
    pub fn set_collisions_enabled(&mut self, enabled: bool) {
        if enabled && self.collision_type == TileCollisionType::None {
            self.set_collision_type(TileCollisionType::Blocking);
        } else if !enabled {
            self.set_collision_type(TileCollisionType::None);
        }
    }

    /// Restores the collision values and whether the first frame may still seed them (for a
    /// developer's own save; no tilesheet is read).
    pub fn restore_collision(&mut self, adjust: CollisionAdjust, collision_type: TileCollisionType, adjust_seeded: bool, type_seeded: bool) {
        self.collision_adjust = adjust;
        self.collision_type = collision_type;
        self.adjust_seeded = adjust_seeded;
        self.type_seeded = type_seeded;
    }

    /// Whether the collision inset was set or seeded (`false`: the next frame seeds it).
    pub fn is_collision_adjust_seeded(&self) -> bool {
        self.adjust_seeded
    }

    /// Whether the collision type was set or seeded.
    pub fn is_collision_type_seeded(&self) -> bool {
        self.type_seeded
    }

    /// Whether its render size waits to be taken from its frame (the manager's
    /// `size_new_sprites_to_scene_layer` off).
    pub fn is_size_from_frame(&self) -> bool {
        self.size_from_frame
    }

    /// Whether its render size waits to be taken from its LAYER's tile size: a sprite made on a
    /// layer whose grid the manager did not know yet (the scene's grids are read at the next
    /// step or render, [`super::SpriteManager::sync_layer_grids`]). Setting a render size ends
    /// the wait.
    pub fn is_size_from_layer(&self) -> bool {
        self.size_from_layer
    }

    /// Sets whether its render size waits for its frame and for its layer (restoring a saved
    /// sprite exactly; normally the manager sets them). Not in .NET.
    pub fn set_size_waits(&mut self, from_frame: bool, from_layer: bool) {
        self.size_from_frame = from_frame;
        self.size_from_layer = from_layer;
    }

    // ---- placement --------------------------------------------------------------------------

    /// Where it is drawn on its layer, in world pixels, before any jiggle and rotation (the .NET
    /// `DrawLocationWorld`): its cell's box from `grid`, its render size aligned in it, plus the
    /// nudges.
    pub fn draw_location_world(&self, grid: &LayerGrid) -> RectangleF {
        self.draw_location_with_size(grid, self.render_size)
    }

    /// The draw location the sprite would have at another render size.
    pub(crate) fn draw_location_with_size(&self, grid: &LayerGrid, size: SizeF) -> RectangleF {
        let cell = grid.cell_box(self.position);
        let (w, h) = (size.width, size.height);
        let x = match self.horiz_align {
            HorizontalAlignment::Left => cell.x,
            HorizontalAlignment::Center => cell.x + (cell.width - w) / 2.0,
            HorizontalAlignment::Right => cell.x + cell.width - w,
        };
        let y = match self.vert_align {
            VerticalAlignment::Top => cell.y,
            VerticalAlignment::Center => cell.y + (cell.height - h) / 2.0,
            VerticalAlignment::Bottom => cell.y + cell.height - h,
        };
        RectangleF::new(x + self.nudge_x, y + self.nudge_y, w, h)
    }

    /// Its collision box in world pixels (the inset applied to the draw location; jiggle and
    /// rotation never change it).
    pub fn collision_area_world(&self, grid: &LayerGrid) -> RectangleF {
        self.collision_adjust.apply_to_f(self.draw_location_world(grid))
    }

    /// The axis-aligned box that encloses it as drawn - jiggle and rotation included (the .NET
    /// `VisualBoundsWorld`).
    pub fn visual_bounds_world(&self, grid: &LayerGrid) -> RectangleF {
        rotated_bounds(self.draw_location_world(grid).offset(self.jiggle_offset()), self.rotation)
    }

    // ---- resize and pulse -------------------------------------------------------------------

    /// Grows or shrinks the render size to `size` over `seconds` (0 or below: at once); ends a
    /// pulse. Linear in time.
    pub fn resize_to(&mut self, size: SizeF, seconds: f64) -> Result<(), EngineError> {
        let size = valid_size(size).ok_or_else(|| EngineError::invalid("A resize target must be finite."))?;
        self.size_from_frame = false;
        if !(seconds.is_finite() && seconds > 0.0) {
            self.resize = None;
            self.render_size = size;
            push_bounded(&mut self.events, SpriteEventKind::ResizeComplete);
            return Ok(());
        }
        self.resize = Some(ResizeState { from: self.render_size, to: size, duration_seconds: seconds, elapsed_seconds: 0.0, pulse: None });
        Ok(())
    }

    /// Scales the render size by `factor` over `seconds`.
    pub fn scale_by(&mut self, factor: f32, seconds: f64) -> Result<(), EngineError> {
        let s = self.render_size;
        self.resize_to(SizeF::new(s.width * factor, s.height * factor), seconds)
    }

    /// Pulses: grows to `peak` over `grow_seconds`, shrinks back over `shrink_seconds`, again and
    /// again with `looping`. A leg of 0 or below takes one step.
    pub fn pulse_to(&mut self, peak: SizeF, grow_seconds: f64, shrink_seconds: f64, looping: bool) -> Result<(), EngineError> {
        let peak = valid_size(peak).ok_or_else(|| EngineError::invalid("A pulse size must be finite."))?;
        self.size_from_frame = false;
        let base = match self.resize.and_then(|r| r.pulse) {
            Some(p) => p.base,
            None => self.render_size,
        };
        let pulse = PulseState {
            base,
            peak,
            grow_seconds: if grow_seconds.is_finite() { grow_seconds.max(0.0) } else { 0.0 },
            shrink_seconds: if shrink_seconds.is_finite() { shrink_seconds.max(0.0) } else { 0.0 },
            looping,
            growing: true,
        };
        self.resize = Some(ResizeState { from: self.render_size, to: peak, duration_seconds: pulse.grow_seconds, elapsed_seconds: 0.0, pulse: Some(pulse) });
        Ok(())
    }

    /// Pulses to the render size times `factor`.
    pub fn pulse_by(&mut self, factor: f32, grow_seconds: f64, shrink_seconds: f64, looping: bool) -> Result<(), EngineError> {
        let base = match self.resize.and_then(|r| r.pulse) {
            Some(p) => p.base,
            None => self.render_size,
        };
        self.pulse_to(SizeF::new(base.width * factor, base.height * factor), grow_seconds, shrink_seconds, looping)
    }

    /// Stops a pulse; with `snap_back` the size returns to where the pulse began, else it stays.
    /// Reports `ResizeComplete` when a pulse was running.
    pub fn stop_pulse(&mut self, snap_back: bool) {
        if let Some(p) = self.resize.and_then(|r| r.pulse) {
            if snap_back {
                self.render_size = p.base;
            }
            self.resize = None;
            push_bounded(&mut self.events, SpriteEventKind::ResizeComplete);
        }
    }

    /// Stops a resize or pulse at the size it has reached; reports `ResizeComplete` when one was
    /// running.
    pub fn cancel_resize(&mut self) {
        if self.resize.take().is_some() {
            push_bounded(&mut self.events, SpriteEventKind::ResizeComplete);
        }
    }

    /// The resize in progress.
    pub fn resize_state(&self) -> Option<ResizeState> {
        self.resize
    }

    /// Sets the resize in progress directly (no event; to restore a developer's own save).
    pub fn set_resize_state(&mut self, state: Option<ResizeState>) {
        self.resize = state;
    }

    pub(crate) fn advance_resize(&mut self, dt: f64) {
        let Some(mut r) = self.resize else { return };
        r.elapsed_seconds += dt;
        let t = if r.duration_seconds > 0.0 { (r.elapsed_seconds / r.duration_seconds).min(1.0) } else { 1.0 };
        self.render_size = lerp_size(r.from, r.to, t as f32);
        if t < 1.0 {
            self.resize = Some(r);
            return;
        }
        push_bounded(&mut self.events, SpriteEventKind::ResizeComplete);
        self.resize = match r.pulse {
            None => None,
            Some(mut p) if p.growing => {
                p.growing = false;
                Some(ResizeState { from: p.peak, to: p.base, duration_seconds: p.shrink_seconds, elapsed_seconds: 0.0, pulse: Some(p) })
            }
            Some(mut p) if p.looping => {
                p.growing = true;
                Some(ResizeState { from: p.base, to: p.peak, duration_seconds: p.grow_seconds, elapsed_seconds: 0.0, pulse: Some(p) })
            }
            Some(_) => None,
        };
    }

    // ---- jiggle -----------------------------------------------------------------------------

    /// Starts a jiggle (replacing one running).
    pub fn start_jiggle(&mut self, options: JiggleOptions) {
        let sane = |v: f32| if v.is_finite() { v } else { 0.0 };
        let options = JiggleOptions {
            intensity_x: sane(options.intensity_x),
            intensity_y: sane(options.intensity_y),
            speed: sane(options.speed),
            duration_seconds: if options.duration_seconds.is_finite() { options.duration_seconds } else { 0.0 },
            ..options
        };
        if !options.looping && options.duration_seconds <= 0.0 {
            self.jiggle = None;
            return;
        }
        self.jiggle = Some(JiggleState { options, elapsed_seconds: 0.0 });
    }

    /// One timed jiggle that dies away (.NET `JiggleOnce`).
    pub fn jiggle_once(&mut self, intensity_x: f32, intensity_y: f32, speed: f32, duration_seconds: f64) {
        self.start_jiggle(JiggleOptions { intensity_x, intensity_y, speed, duration_seconds, looping: false, fade_out: true });
    }

    /// Stops jiggling.
    pub fn stop_jiggle(&mut self) {
        self.jiggle = None;
    }

    /// The jiggle in progress.
    pub fn jiggle_state(&self) -> Option<JiggleState> {
        self.jiggle
    }

    /// Sets the jiggle in progress directly (to restore a developer's own save).
    pub fn set_jiggle_state(&mut self, state: Option<JiggleState>) {
        self.jiggle = state;
    }

    /// The jiggle's offset now, in world pixels (zero when not jiggling).
    pub fn jiggle_offset(&self) -> Vector2 {
        self.jiggle.map_or(Vector2::ZERO, |j| j.offset())
    }

    pub(crate) fn advance_jiggle(&mut self, dt: f64) {
        if let Some(j) = &mut self.jiggle {
            j.elapsed_seconds += dt;
            if !j.options.looping && j.elapsed_seconds >= j.options.duration_seconds {
                self.jiggle = None;
            }
        }
    }

    /// Whether its animator hid it at the end of a cycle.
    pub fn is_hidden_by_animator(&self) -> bool {
        self.animator.as_ref().is_some_and(|a| a.is_hidden())
    }

    pub(crate) fn set_frame_internal(&mut self, frame: FrameRef) {
        self.set_frame(frame);
    }

    pub(crate) fn set_size_from_frame(&mut self, v: bool) {
        self.size_from_frame = v;
    }

    pub(crate) fn set_render_size_internal(&mut self, size: SizeF) {
        self.render_size = size;
    }

    pub(crate) fn seed_from_frame(&mut self, adjust: CollisionAdjust, collision_type: TileCollisionType) {
        if !self.adjust_seeded || self.adjust_collision_area_by_frame {
            self.collision_adjust = adjust;
            self.adjust_seeded = true;
        }
        if !self.type_seeded || self.collision_type_by_frame {
            self.collision_type = collision_type;
            self.type_seeded = true;
        }
    }

    pub(crate) fn translate_world(&mut self, grid: &LayerGrid, offset: Vector2, cancel_x: bool, cancel_y: bool) {
        if let Some(p) = grid.world_px_to_grid(grid.grid_to_world_px(self.position) + offset) {
            if p.is_finite() {
                self.position = p;
            }
        }
        if cancel_x || cancel_y {
            let v = self.movement.velocity();
            let mut w = grid.grid_delta_to_world(v);
            if cancel_x {
                w.x = 0.0;
            }
            if cancel_y {
                w.y = 0.0;
            }
            let back = grid.world_delta_to_grid(w).unwrap_or(Vector2::ZERO);
            let a = self.movement.acceleration();
            self.movement.restore_velocity(back, a);
        }
    }
}
