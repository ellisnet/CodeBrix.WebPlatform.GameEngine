//! Scene rendering into draw lists: every view of the active scene, layers by z order with
//! parallax and wrapping, tiles culled to the view, the layer contributors (sprites, particles,
//! lights, health bars), the view overlays (view particle surfaces, splashes), debug grid lines
//! and collision boxes, and the display-effect state of each view and layer.
//!
//! WHAT ONE VIEW DRAWS, in order:
//!
//! 1. A clip to the view's screen rectangle (narrowed by a fill / erase effect's clip).
//! 2. Each VISIBLE layer of the scene by z order (equal z: insertion order), through the
//!    transform `world -> (camera * parallax) -> zoom -> layer effect -> view effect -> screen`.
//!    The effects' zoom is about the view's centre; their offset and shake move the drawing;
//!    their opacity multiplies every command's alpha.
//! 3. Per layer: its tiles (only cells whose box meets the visible world; on a periodic layer
//!    every translated image that does, sorted by on-screen position so isometric art overlaps
//!    back to front), then every contributor once per image (`LayerDrawContext::world_to_screen`
//!    already includes the image's translation) - in the engine: sprites, particles, lighting,
//!    then health bars (after the lighting, so bars stay readable over darkness) - then the fog,
//!    grid lines and collision boxes (the tiles' own, then the sprites' and the game's own
//!    colliders' with [`CollisionBoxSource`]).
//! 4. After every layer, still inside the view's clip and through the VIEW's effect (not a
//!    layer's): the view overlays ([`ViewOverlayContributor`]) - in the engine the view's particle
//!    surfaces, then its splashes, over everything in the view. They draw in playfield pixels.
//!
//! A PIXEL LAYER draws no tiles (as .NET): only its contributors and overlays. At most
//! one million cells of one layer are considered per view (the .NET cap); beyond that the rest
//! are left out with a warning.
//!
//! Commands are in SCREEN (playfield) pixels; around a layer nothing pushes a transform, so hit
//! regions a contributor adds keep their screen bounds (view overlays are drawn inside one pushed
//! transform when the view has an effect that moves or zooms it). A tile whose frame the resolver
//! does not know is drawn as nothing (warned once).
//!
//! FOG covers the cell's exact footprint: a rectangle on orthogonal layers, a polygon (diamond,
//! parallelogram, hexagon) on the others. Grid lines are drawn per cell, so an inner edge is
//! drawn twice (once per cell that shares it); tile collision boxes show the tile's own type and
//! insets (frame-defined ones are the collision system's and are drawn as blocking boxes without
//! the frame's insets).

use crate::collision::{ColliderOwner, CollisionManager, CollisionResponseType, TileCollisionType};
use crate::components::ComponentManager;
use crate::draw::{
    DrawCommand, DrawImageFit, DrawList, FrameResolver, ImageOptions, LayerDrawContext, LayerDrawContributor, PolygonOptions,
    RectangleOptions,
};
use crate::effects::{EffectState, EffectsManager};
use crate::engine::Managers;
use crate::ids::{LayerId, SceneId, ViewId};
use crate::math::{clamp01, Color, Point, RectangleF, SizeF, Transform2D, Vector2};
use crate::particles::ParticleManager;
use crate::scene::wrapping::MAX_WRAPPED_INSTANCES;
use crate::scene::{CoordinateSystemType, Scene, SceneLayer, SceneLayerTile, TileArtFit};
use crate::sprite::SpriteManager;
use crate::view::{View, ViewManager};

/// What scene rendering asks of the display effects (the effects manager answers it; tests and
/// a game's own renderer may give their own).
pub trait EffectStateSource {
    /// The effects on a view now.
    fn view_effect_state(&self, view: ViewId) -> EffectState;
    /// The effects on a layer now.
    fn layer_effect_state(&self, layer: LayerId) -> EffectState;
}

impl EffectStateSource for EffectsManager {
    fn view_effect_state(&self, view: ViewId) -> EffectState {
        EffectsManager::view_effect_state(self, view)
    }

    fn layer_effect_state(&self, layer: LayerId) -> EffectState {
        EffectsManager::layer_effect_state(self, layer)
    }
}

/// No display effects (every state is the identity).
#[derive(Clone, Copy, Debug, Default)]
pub struct NoEffects;

impl EffectStateSource for NoEffects {
    fn view_effect_state(&self, _view: ViewId) -> EffectState {
        EffectState::IDENTITY
    }

    fn layer_effect_state(&self, _layer: LayerId) -> EffectState {
        EffectState::IDENTITY
    }
}

/// Something drawn over a whole VIEW after its layers, in playfield pixels (view particle
/// surfaces, splashes). Not in .NET as a trait.
pub trait ViewOverlayContributor {
    /// Adds this contributor's commands for one view whose rectangle is `view_rect_px`.
    fn draw_view_overlay(&self, view: ViewId, view_rect_px: RectangleF, out: &mut DrawList);
}

impl ViewOverlayContributor for ParticleManager {
    fn draw_view_overlay(&self, view: ViewId, _view_rect_px: RectangleF, out: &mut DrawList) {
        self.draw_view(view, out);
    }
}

impl ViewOverlayContributor for ComponentManager {
    fn draw_view_overlay(&self, view: ViewId, view_rect_px: RectangleF, out: &mut DrawList) {
        self.draw_view(view, view_rect_px, out);
    }
}

/// One collision box for the debug drawing of a layer with `show_collision_boxes`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DebugCollisionBox {
    /// The box in the layer's world pixels.
    pub bounds_world_px: RectangleF,
    /// A trigger (drawn in the trigger colour) rather than a solid box.
    pub trigger: bool,
}

/// Collision boxes beyond the layer's own tiles, for the debug drawing (the engine's: every
/// colliding sprite of the layer and the game's own colliders registered on it).
pub trait CollisionBoxSource {
    /// Adds the boxes of a layer to `out`.
    fn collision_boxes(&self, layer: LayerId, out: &mut Vec<DebugCollisionBox>);
}

/// The engine's [`CollisionBoxSource`]: each sprite's current collision area (when it collides)
/// and every collider of the game's own (`ColliderOwner::Custom`) registered on the layer. Tile
/// colliders are left out (the tiles' own boxes are drawn from the scene).
#[derive(Clone, Copy, Debug)]
pub struct WorldCollisionBoxes<'a> {
    /// The sprites.
    pub sprites: &'a SpriteManager,
    /// The collision state.
    pub collisions: &'a CollisionManager,
}

impl CollisionBoxSource for WorldCollisionBoxes<'_> {
    fn collision_boxes(&self, layer: LayerId, out: &mut Vec<DebugCollisionBox>) {
        for id in self.sprites.sprites_on_layer(layer) {
            let Some(s) = self.sprites.get(id) else { continue };
            if !s.collisions_enabled() {
                continue;
            }
            let Some(response) = s.collision_type().response() else { continue };
            if let Some(bounds) = self.sprites.collision_area_world(id) {
                out.push(DebugCollisionBox { bounds_world_px: bounds, trigger: response == CollisionResponseType::Trigger });
            }
        }
        if let Some(registry) = self.collisions.layer(layer) {
            for (_, c) in registry.iter() {
                if let ColliderOwner::Custom(_) = c.owner {
                    let b = c.bounds_world_px;
                    out.push(DebugCollisionBox {
                        bounds_world_px: RectangleF::from_ltrb(b.min_x, b.min_y, b.max_x, b.max_y),
                        trigger: c.response_type == CollisionResponseType::Trigger,
                    });
                }
            }
        }
    }
}

/// Everything [`render_scene`] draws a scene with.
#[derive(Clone, Copy)]
pub struct SceneRenderInputs<'a> {
    /// The views, drawn lower z first.
    pub views: &'a ViewManager,
    /// Resolves tile and sprite frames.
    pub frames: &'a dyn FrameResolver,
    /// Asked for every layer, in this order, after the layer's tiles.
    pub contributors: &'a [&'a dyn LayerDrawContributor],
    /// Asked for every view after its layers, in this order.
    pub view_overlays: &'a [&'a dyn ViewOverlayContributor],
    /// Extra collision boxes for layers with `show_collision_boxes` (`None`: tiles only).
    pub collision_boxes: Option<&'a dyn CollisionBoxSource>,
    /// The display effects.
    pub effects: &'a dyn EffectStateSource,
    /// The time handed to contributors.
    pub time: f64,
}

/// Draws every view of the active scene into `out` (the engine calls it once
/// per frame before the game's own drawing). Layer contributors: `m.sprites`, `m.particles`,
/// `m.lighting`, `m.components` (health bars), in that order; view overlays: `m.particles`
/// (view surfaces), `m.components` (splashes); collision boxes from `m.sprites` and
/// `m.collisions`; effects from `m.effects`; time from `m.views.time()`.
pub fn render_world(m: &Managers, frames: &dyn FrameResolver, out: &mut DrawList) {
    let Some(scene_id) = m.scenes.active_scene() else {
        return;
    };
    let Some(scene) = m.scenes.scene(scene_id) else {
        return;
    };
    let contributors: [&dyn LayerDrawContributor; 4] = [&m.sprites, &m.particles, &m.lighting, &m.components];
    let overlays: [&dyn ViewOverlayContributor; 2] = [&m.particles, &m.components];
    let boxes = WorldCollisionBoxes { sprites: &m.sprites, collisions: &m.collisions };
    let inputs = SceneRenderInputs {
        views: &m.views,
        frames,
        contributors: &contributors,
        view_overlays: &overlays,
        collision_boxes: Some(&boxes),
        effects: &m.effects,
        time: m.views.time(),
    };
    render_scene(scene_id, scene, &inputs, out);
}

/// Draws one scene through every view (lower z first) - what [`render_world`] does for the
/// active scene, open for a game's own use and for tests.
pub fn render_scene(scene_id: SceneId, scene: &Scene, inputs: &SceneRenderInputs, out: &mut DrawList) {
    let layers = scene.layers_by_z();
    for (view_id, view) in inputs.views.views_by_z() {
        render_view(scene_id, &layers, view_id, view, inputs, out);
    }
}

fn effect_transform(state: &EffectState, view_center: Vector2) -> Transform2D {
    let zoom = if state.zoom.is_finite() && state.zoom > 0.0 { state.zoom } else { 1.0 };
    let mut shift = state.offset_px + state.shake_px;
    if !shift.is_finite() {
        shift = Vector2::ZERO;
    }
    Transform2D::translation(-view_center)
        .then(Transform2D::scale(Vector2::splat(zoom)))
        .then(Transform2D::translation(view_center + shift))
}


fn intersect_clip(clip: RectangleF, extra: Option<RectangleF>) -> Option<RectangleF> {
    match extra {
        None => (!clip.is_empty()).then_some(clip),
        Some(e) => clip.intersection(e),
    }
}

fn render_view(scene_id: SceneId, layers: &[&SceneLayer], view_id: ViewId, view: &View, inputs: &SceneRenderInputs, out: &mut DrawList) {
    let effects = inputs.effects;
    let view_effect = effects.view_effect_state(view_id);
    let view_opacity = clamp01(view_effect.opacity);
    if view_opacity <= 0.0 {
        return;
    }
    let target = view.viewport().target_rect_px().to_rectangle_f();
    let Some(view_clip) = intersect_clip(target, view_effect.clip) else {
        return;
    };
    let size = view.viewport().size_px();
    let center = Vector2::new(size.width / 2.0, size.height / 2.0);
    let r = view.viewport().target_rect_px();
    let to_screen = Transform2D::translation(Vector2::new(r.x as f32, r.y as f32) + view.viewport().screen_offset_px());
    let view_fx = effect_transform(&view_effect, center);
    let view_zoom = view.viewport().zoom() * if view_effect.zoom.is_finite() && view_effect.zoom > 0.0 { view_effect.zoom } else { 1.0 };

    out.push_clip(view_clip);
    let mut temp = DrawList::new();
    let mut boxes = Vec::new();
    for layer in layers {
        if !layer.visible() {
            continue;
        }
        let layer_effect = effects.layer_effect_state(layer.id());
        let opacity = view_opacity * clamp01(layer_effect.opacity);
        if opacity <= 0.0 {
            continue;
        }
        let clip = match layer_effect.clip {
            None => Some(view_clip),
            Some(c) => view_clip.intersection(c),
        };
        let Some(clip) = clip else {
            continue;
        };
        let base = crate::scene::wrapping::layer_world_to_view(view.camera().position_px(), layer.parallax(), view.viewport().zoom());
        let full = base.then(effect_transform(&layer_effect, center)).then(view_fx).then(to_screen);
        let Some(inverse) = full.inverse() else {
            continue;
        };
        let visible_world = inverse.transform_rect_bounds(clip);
        let layer_zoom = view_zoom * if layer_effect.zoom.is_finite() && layer_effect.zoom > 0.0 { layer_effect.zoom } else { 1.0 };
        let pass = LayerPass { layer, full, visible_world, opacity };
        let offsets = pass.image_offsets();
        if layer_effect.clip.is_some() {
            out.push_clip(clip);
        }
        let items = pass.visible_items(&offsets, inputs.frames);
        pass.draw_tiles(&items, inputs.frames, out);
        if !inputs.contributors.is_empty() {
            for (index, offset) in offsets.iter().enumerate() {
                let ctx = LayerDrawContext {
                    scene: scene_id,
                    layer: layer.id(),
                    view: view_id,
                    world_to_screen: Transform2D::translation(*offset).then(full),
                    visible_world: visible_world.offset(-*offset),
                    zoom: layer_zoom,
                    time: inputs.time,
                    image_index: index,
                    image_offsets: &offsets,
                };
                for c in inputs.contributors {
                    temp.clear();
                    c.draw_layer(&ctx, inputs.frames, &mut temp);
                    copy_with_opacity(&temp, opacity, out);
                }
            }
        }
        pass.draw_overlays(&items, out);
        if layer.show_collision_boxes() {
            if let Some(source) = inputs.collision_boxes {
                boxes.clear();
                source.collision_boxes(layer.id(), &mut boxes);
                pass.draw_collision_boxes(&boxes, &offsets, out);
            }
        }
        if layer_effect.clip.is_some() {
            out.pop_clip();
        }
    }
    if !inputs.view_overlays.is_empty() {
        // The view's effect in playfield pixels: undo the view's placement, apply the effect
        // about the view's centre, place it again.
        let overlay_fx = match to_screen.inverse() {
            Some(back) => back.then(view_fx).then(to_screen),
            None => Transform2D::IDENTITY,
        };
        let moved = !overlay_fx.is_identity();
        if moved {
            out.push_transform(overlay_fx);
        }
        for o in inputs.view_overlays {
            temp.clear();
            o.draw_view_overlay(view_id, target, &mut temp);
            copy_with_opacity(&temp, view_opacity, out);
        }
        if moved {
            out.pop_transform();
        }
    }
    out.pop_clip();
}

/// Copies a contributor's commands into `out`, alpha multiplied by `opacity`, and closes any
/// transform, clip or render target it left open.
fn copy_with_opacity(from: &DrawList, opacity: f32, out: &mut DrawList) {
    for region in from.hit_regions() {
        let c = region.bounds.center();
        out.hit_region(c.x, c.y, region.bounds.width, region.bounds.height, &region.id);
    }
    let mut transforms = 0i32;
    let mut clips = 0i32;
    let mut targets = 0i32;
    for command in from.commands() {
        let mut command = command.clone();
        match &mut command {
            DrawCommand::Image(c) => c.alpha *= opacity,
            DrawCommand::Rectangle(c) => c.alpha *= opacity,
            DrawCommand::Circle(c) => c.alpha *= opacity,
            DrawCommand::Line(c) => c.alpha *= opacity,
            DrawCommand::Text(c) => c.alpha *= opacity,
            DrawCommand::Polygon(c) => c.alpha *= opacity,
            DrawCommand::PushTransform(_) => transforms += 1,
            DrawCommand::PopTransform => transforms -= 1,
            DrawCommand::PushClip(_) => clips += 1,
            DrawCommand::PopClip => clips -= 1,
            DrawCommand::BeginTarget { .. } => targets += 1,
            DrawCommand::EndTarget => targets -= 1,
            _ => {}
        }
        out.add(command);
    }
    if transforms > 0 || clips > 0 || targets > 0 {
        crate::logging::warn_once("scene-contributor-unbalanced", "A layer contributor left a transform, clip or render target open; scene rendering closed it.");
    }
    for _ in 0..transforms.max(0) {
        out.pop_transform();
    }
    for _ in 0..clips.max(0) {
        out.pop_clip();
    }
    for _ in 0..targets.max(0) {
        out.end_target();
    }
}

struct LayerPass<'a> {
    layer: &'a SceneLayer,
    full: Transform2D,
    visible_world: RectangleF,
    opacity: f32,
}

struct TileItem<'a> {
    cell: Point,
    tile: &'a SceneLayerTile,
    bounds: RectangleF,
}

impl<'a> LayerPass<'a> {
    fn scale(&self) -> f32 {
        self.full.transform_vector(Vector2::UNIT_X).length()
    }

    /// The translations of the layer's images that can be seen ([ZERO] on a layer that does not
    /// wrap). A bad wrap configuration draws the canonical image only, with a warning.
    fn image_offsets(&self) -> Vec<Vector2> {
        if !self.layer.is_wrapping() {
            return vec![Vector2::ZERO];
        }
        let t = self.layer.tile_size();
        // Room for art and sprites that overhang the layer's edge.
        let content = self.layer.layer_bounds_world_px().inflate(t.width, t.height * 2.0);
        match self.layer.wrapped_offsets(content, self.visible_world) {
            Ok(v) => v,
            Err(e) => {
                crate::logging::warn_once(&format!("scene-wrap:{:?}", self.layer.id()), &format!("A layer is drawn without wrapping: {e}"));
                vec![Vector2::ZERO]
            }
        }
    }

    /// The world rectangle whose CELLS may show art in the view: the visible area grown by what
    /// art can reach outside its cell - a rotated tile's corners (up to half its diagonal), and
    /// with native-size art the largest frame the resolver knows (standing on the cell's
    /// bottom-centre: it reaches up and sideways, so cells below and beside the view count);
    /// without a known largest frame, 3 x 3 tiles.
    fn query_rect(&self, max_art: Option<SizeF>) -> RectangleF {
        let t = self.layer.tile_size();
        let slack = |w: f32, h: f32| {
            let half_diagonal = (w * w + h * h).sqrt() / 2.0;
            ((half_diagonal - w / 2.0).max(0.0), (half_diagonal - h / 2.0).max(0.0))
        };
        let v = self.visible_world;
        match self.layer.tile_art_fit() {
            TileArtFit::FillCell => {
                let (sx, sy) = slack(t.width, t.height);
                RectangleF::from_ltrb(v.left() - sx, v.top() - sy, v.right() + sx, v.bottom() + sy)
            }
            TileArtFit::NativeSizeBottomCenter => {
                let art = max_art.filter(|a| a.width.is_finite() && a.height.is_finite()).unwrap_or(SizeF::new(3.0 * t.width, 3.0 * t.height));
                let (aw, ah) = (art.width.max(t.width), art.height.max(t.height));
                let (sx, sy) = slack(aw, ah);
                let side = (aw - t.width) / 2.0 + sx;
                RectangleF::from_ltrb(v.left() - side, v.top() - sy, v.right() + side, v.bottom() + (ah - t.height) + sy)
            }
        }
    }

    /// Where a tile's art is drawn in world pixels (its cell's box, or its native-size frame on
    /// the cell's bottom-centre), grown to the box of its rotation.
    fn drawn_rect(&self, tile: &SceneLayerTile, bounds: RectangleF, frames: &dyn FrameResolver) -> RectangleF {
        let art = match self.layer.tile_art_fit() {
            TileArtFit::FillCell => bounds,
            TileArtFit::NativeSizeBottomCenter => match tile.frame.and_then(|f| frames.resolve_frame(f)).map(|r| r.size()) {
                Some(s) if !s.is_empty() => RectangleF::new(bounds.center().x - s.width / 2.0, bounds.bottom() - s.height, s.width, s.height),
                _ => bounds,
            },
        };
        if tile.rotation == 0.0 || !tile.rotation.is_finite() {
            return art;
        }
        let (sin, cos) = tile.rotation.to_radians().sin_cos();
        let (w, h) = (art.width * cos.abs() + art.height * sin.abs(), art.width * sin.abs() + art.height * cos.abs());
        RectangleF::from_center(art.center(), w, h)
    }

    /// The cells to draw: those whose box the view sees, and those whose art reaches into it
    /// (tall native-size art below the view, rotated tiles beside it).
    fn visible_items(&self, offsets: &[Vector2], frames: &dyn FrameResolver) -> Vec<TileItem<'a>> {
        let query = self.query_rect(frames.max_frame_size());
        let mut items = Vec::new();
        let mut candidates: u64 = 0;
        for offset in offsets {
            let Some(range) = self.layer.visible_cells(query.offset(-*offset)) else {
                continue;
            };
            candidates = candidates.saturating_add(range.cell_count());
            if candidates > MAX_WRAPPED_INSTANCES {
                crate::logging::warn_once(
                    &format!("scene-too-many-cells:{:?}", self.layer.id()),
                    &format!("A view would draw more than {MAX_WRAPPED_INSTANCES} cells of one layer; the rest are left out (zoom in)."),
                );
                break;
            }
            for cell in range.cells() {
                let bounds = self.layer.cell_bounds_world_px(cell).offset(*offset);
                if !bounds.intersects(query) {
                    continue;
                }
                if let Some(tile) = self.layer.tile_at(cell) {
                    if bounds.intersects(self.visible_world) || self.drawn_rect(tile, bounds, frames).intersects(self.visible_world) {
                        items.push(TileItem { cell, tile, bounds });
                    }
                }
            }
        }
        if offsets.len() > 1 || self.layer.coordinate_system() != crate::scene::CoordinateSystemType::Orthogonal {
            items.sort_by(|a, b| a.bounds.y.total_cmp(&b.bounds.y).then(a.bounds.x.total_cmp(&b.bounds.x)));
        }
        items
    }

    fn draw_tiles(&self, items: &[TileItem<'a>], frames: &dyn FrameResolver, out: &mut DrawList) {
        if self.layer.is_pixel_layer() {
            return;
        }
        let scale = self.scale();
        for item in items {
            let tile = item.tile;
            if !tile.visible {
                continue;
            }
            let Some(frame) = tile.frame else {
                continue;
            };
            let Some(region) = frames.resolve_frame(frame) else {
                crate::logging::warn_once(
                    &format!("scene-missing-frame:{frame:?}"),
                    &format!("A tile's frame {frame:?} is not known to the tilesheets; it is drawn as nothing."),
                );
                continue;
            };
            let world = match self.layer.tile_art_fit() {
                TileArtFit::FillCell => item.bounds,
                TileArtFit::NativeSizeBottomCenter => {
                    let s = region.size();
                    let (w, h) = if s.is_empty() { (item.bounds.width, item.bounds.height) } else { (s.width, s.height) };
                    let bc = Vector2::new(item.bounds.center().x, item.bounds.bottom());
                    RectangleF::new(bc.x - w / 2.0, bc.y - h, w, h)
                }
            };
            let c = self.full.transform_point(world.center());
            out.image_region(
                region,
                c.x,
                c.y,
                world.width * scale,
                world.height * scale,
                ImageOptions { rotation: tile.rotation, alpha: clamp01(tile.alpha) * self.opacity, fit: DrawImageFit::Stretch, tint: tile.tint },
            );
        }
    }

    /// Outlines extra collision boxes (sprites, the game's own colliders) on every image of the
    /// layer that the view sees.
    fn draw_collision_boxes(&self, boxes: &[DebugCollisionBox], offsets: &[Vector2], out: &mut DrawList) {
        let style = self.layer.debug_style();
        let scale = self.scale();
        for offset in offsets {
            for b in boxes {
                let bounds = b.bounds_world_px.offset(*offset);
                if !bounds.intersects(self.visible_world) {
                    continue;
                }
                let color = if b.trigger { style.trigger_color } else { style.blocking_color };
                let c = self.full.transform_point(bounds.center());
                out.rectangle(
                    c.x,
                    c.y,
                    bounds.width * scale,
                    bounds.height * scale,
                    Color::TRANSPARENT,
                    RectangleOptions { stroke: color, stroke_width: style.box_thickness, alpha: self.opacity, ..RectangleOptions::default() },
                );
            }
        }
    }

    fn draw_overlays(&self, items: &[TileItem<'a>], out: &mut DrawList) {
        let layer = self.layer;
        let scale = self.scale();
        let style = layer.debug_style();
        let exact_rects = layer.coordinate_system() == CoordinateSystemType::Orthogonal && self.full.m12 == 0.0 && self.full.m21 == 0.0;
        for item in items {
            if item.tile.fog {
                if exact_rects {
                    let c = self.full.transform_point(item.bounds.center());
                    out.rectangle(c.x, c.y, item.bounds.width * scale, item.bounds.height * scale, layer.fog_color(), RectangleOptions { alpha: self.opacity, ..RectangleOptions::default() });
                } else {
                    let shift = item.bounds.location() - layer.cell_bounds_world_px(item.cell).location();
                    let corners: Vec<Vector2> = layer.cell_footprint_world_px(item.cell).into_iter().map(|p| self.full.transform_point(p + shift)).collect();
                    out.polygon(&corners, layer.fog_color(), PolygonOptions { alpha: self.opacity, ..PolygonOptions::default() });
                }
            }
        }
        if layer.show_grid_lines() {
            for item in items {
                let shift = item.bounds.location() - layer.cell_bounds_world_px(item.cell).location();
                let corners: Vec<Vector2> = layer.cell_footprint_world_px(item.cell).into_iter().map(|p| self.full.transform_point(p + shift)).collect();
                for i in 0..corners.len() {
                    out.line(corners[i], corners[(i + 1) % corners.len()], style.grid_color, style.grid_thickness, self.opacity);
                }
            }
        }
        if layer.show_collision_boxes() {
            for item in items {
                let tile = item.tile;
                if !tile.collides() {
                    continue;
                }
                let color: Color = if tile.collision_type == TileCollisionType::Trigger { style.trigger_color } else { style.blocking_color };
                let adjust = if tile.collision_adjust_by_frame { crate::collision::CollisionAdjust::NONE } else { tile.collision_adjust };
                let b = adjust.apply_to_f(item.bounds);
                let c = self.full.transform_point(b.center());
                out.rectangle(
                    c.x,
                    c.y,
                    b.width * scale,
                    b.height * scale,
                    Color::TRANSPARENT,
                    RectangleOptions { stroke: color, stroke_width: style.box_thickness, alpha: self.opacity, ..RectangleOptions::default() },
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collision::CollisionAdjust;
    use crate::draw::{ImageCommand, ImageRegion, ImageSource, NoFrames};
    use crate::handle::Handle;
    use crate::ids::{FrameRef, TextureId};
    use crate::math::{Rectangle, Size};
    use crate::scene::{CoordinateSystemType, SceneManager};
    use std::cell::RefCell;

    /// Every frame resolves to a 10 x 10 region of texture `frame.x`.
    struct AllFrames;

    impl FrameResolver for AllFrames {
        fn resolve_frame(&self, frame: FrameRef) -> Option<ImageRegion> {
            Some(ImageRegion::new(TextureId(frame.x), RectangleF::new(0.0, 0.0, 10.0, 40.0)))
        }
    }

    fn frame(x: u32) -> FrameRef {
        FrameRef { tilesheet: Handle::from_parts(0, 0), region: 0, x, y: 0 }
    }

    fn images(list: &DrawList) -> Vec<ImageCommand> {
        list.commands()
            .iter()
            .filter_map(|c| match c {
                DrawCommand::Image(i) => Some(i.clone()),
                _ => None,
            })
            .collect()
    }

    fn setup(columns: u32, rows: u32, kind: CoordinateSystemType) -> (SceneManager, SceneId, LayerId, ViewManager) {
        let mut scenes = SceneManager::new();
        let s = scenes.create_scene();
        let l = scenes.scene_mut(s).unwrap().add_layer(columns, rows, 32.0, 32.0, 0, 1.0, kind);
        for (_, t) in scenes.layer_mut(l).unwrap().tiles_mut() {
            t.frame = Some(frame(1));
        }
        let mut views = ViewManager::new();
        views.set_surface_size(Size::new(320, 160));
        (scenes, s, l, views)
    }

    fn draw(scenes: &SceneManager, s: SceneId, views: &ViewManager, contributors: &[&dyn LayerDrawContributor], fx: &dyn EffectStateSource) -> DrawList {
        let mut out = DrawList::new();
        let inputs = SceneRenderInputs { views, frames: &AllFrames, contributors, view_overlays: &[], collision_boxes: None, effects: fx, time: 1.5 };
        render_scene(s, scenes.scene(s).unwrap(), &inputs, &mut out);
        out
    }

    #[test]
    fn tiles_are_culled_to_the_view() {
        let (scenes, s, _, views) = setup(100, 100, CoordinateSystemType::Orthogonal);
        let out = draw(&scenes, s, &views, &[], &NoEffects);
        // 320 x 160 shows exactly 10 x 5 cells of 32 px.
        let imgs = images(&out);
        assert_eq!(imgs.len(), 50);
        assert_eq!(imgs[0].center, Vector2::new(16.0, 16.0));
        assert_eq!((imgs[0].width, imgs[0].height), (32.0, 32.0));
        assert_eq!(imgs[0].fit, DrawImageFit::Stretch);
        // Row-major order.
        assert_eq!(imgs[1].center, Vector2::new(48.0, 16.0));
        // Clip first and last.
        assert_eq!(out.commands().first(), Some(&DrawCommand::PushClip(RectangleF::new(0.0, 0.0, 320.0, 160.0))));
        assert_eq!(out.commands().last(), Some(&DrawCommand::PopClip));
    }

    #[test]
    fn camera_zoom_and_parallax_move_the_tiles() {
        let (mut scenes, s, l, mut views) = setup(100, 100, CoordinateSystemType::Orthogonal);
        let v = views.first_view().unwrap();
        views.view_mut(v).unwrap().camera_mut().snap_to(Vector2::new(16.0, 0.0));
        let imgs = images(&draw(&scenes, s, &views, &[], &NoEffects));
        assert_eq!(imgs[0].center, Vector2::new(0.0, 16.0));
        assert_eq!(imgs.len(), 55);
        scenes.layer_mut(l).unwrap().set_parallax(0.5).unwrap();
        let imgs = images(&draw(&scenes, s, &views, &[], &NoEffects));
        assert_eq!(imgs[0].center, Vector2::new(8.0, 16.0));
        scenes.layer_mut(l).unwrap().set_parallax(1.0).unwrap();
        views.view_mut(v).unwrap().camera_mut().snap_to(Vector2::ZERO);
        views.view_mut(v).unwrap().viewport_mut().snap_zoom(2.0);
        let imgs = images(&draw(&scenes, s, &views, &[], &NoEffects));
        assert_eq!(imgs.len(), 5 * 3);
        assert_eq!(imgs[0].center, Vector2::new(32.0, 32.0));
        assert_eq!(imgs[0].width, 64.0);
    }

    #[test]
    fn hidden_layers_tiles_and_missing_frames_draw_nothing() {
        let (mut scenes, s, l, views) = setup(3, 3, CoordinateSystemType::Orthogonal);
        scenes.layer_mut(l).unwrap().tile_mut(0, 0).unwrap().visible = false;
        scenes.layer_mut(l).unwrap().tile_mut(1, 0).unwrap().frame = None;
        assert_eq!(images(&draw(&scenes, s, &views, &[], &NoEffects)).len(), 7);
        let mut out = DrawList::new();
        let inputs = SceneRenderInputs { views: &views, frames: &NoFrames, contributors: &[], view_overlays: &[], collision_boxes: None, effects: &NoEffects, time: 0.0 };
        render_scene(s, scenes.scene(s).unwrap(), &inputs, &mut out);
        assert!(images(&out).is_empty());
        scenes.layer_mut(l).unwrap().set_visible(false);
        assert!(images(&draw(&scenes, s, &views, &[], &NoEffects)).is_empty());
    }

    #[test]
    fn layers_draw_in_z_order() {
        let (mut scenes, s, _, views) = setup(1, 1, CoordinateSystemType::Orthogonal);
        let back = scenes.scene_mut(s).unwrap().add_layer(1, 1, 32.0, 32.0, -5, 1.0, CoordinateSystemType::Orthogonal);
        scenes.layer_mut(back).unwrap().tile_mut(0, 0).unwrap().frame = Some(frame(9));
        let imgs = images(&draw(&scenes, s, &views, &[], &NoEffects));
        let textures: Vec<TextureId> = imgs
            .iter()
            .map(|i| match i.source {
                ImageSource::Region(r) => r.texture,
                _ => TextureId(0),
            })
            .collect();
        assert_eq!(textures, vec![TextureId(9), TextureId(1)]);
    }

    #[test]
    fn wrapped_layers_draw_every_visible_image() {
        let (mut scenes, s, l, mut views) = setup(4, 1, CoordinateSystemType::Orthogonal);
        scenes.layer_mut(l).unwrap().set_wrap_horizontally(true);
        let v = views.first_view().unwrap();
        views.view_mut(v).unwrap().camera_mut().snap_to(Vector2::new(-64.0, 0.0));
        let imgs = images(&draw(&scenes, s, &views, &[], &NoEffects));
        // 320 px of a 128 px period: 10 cells in the one row.
        assert_eq!(imgs.len(), 10);
        let xs: Vec<f32> = imgs.iter().map(|i| i.center.x).collect();
        let expected: Vec<f32> = (0..10).map(|i| 16.0 + 32.0 * i as f32).collect();
        assert_eq!(xs, expected);
        // A bad configuration draws the canonical image only.
        let hex = scenes.scene_mut(s).unwrap().add_layer(3, 1, 32.0, 32.0, 1, 1.0, CoordinateSystemType::HexAxialFlatTop);
        scenes.layer_mut(hex).unwrap().set_wrap_horizontally(true);
        scenes.layer_mut(hex).unwrap().tile_mut(0, 0).unwrap().frame = Some(frame(2));
        let imgs = images(&draw(&scenes, s, &views, &[], &NoEffects));
        assert_eq!(imgs.iter().filter(|i| matches!(i.source, ImageSource::Region(r) if r.texture == TextureId(2))).count(), 1);
    }

    #[test]
    fn isometric_tiles_draw_back_to_front() {
        let (scenes, s, _, mut views) = setup(4, 4, CoordinateSystemType::IsometricRhombic);
        let v = views.first_view().unwrap();
        views.view_mut(v).unwrap().camera_mut().snap_to(Vector2::new(-160.0, -10.0));
        let imgs = images(&draw(&scenes, s, &views, &[], &NoEffects));
        assert_eq!(imgs.len(), 16);
        for pair in imgs.windows(2) {
            assert!(pair[0].center.y <= pair[1].center.y);
        }
    }

    #[test]
    fn native_size_art_stands_on_the_cell() {
        let (mut scenes, s, l, views) = setup(1, 1, CoordinateSystemType::Orthogonal);
        scenes.layer_mut(l).unwrap().set_tile_art_fit(TileArtFit::NativeSizeBottomCenter);
        let imgs = images(&draw(&scenes, s, &views, &[], &NoEffects));
        // A 10 x 40 picture whose bottom-centre is the cell's (16, 32).
        assert_eq!(imgs[0].center, Vector2::new(16.0, 12.0));
        assert_eq!((imgs[0].width, imgs[0].height), (10.0, 40.0));
    }

    #[test]
    fn view_and_layer_effects_apply() {
        struct Fx(LayerId);
        impl EffectStateSource for Fx {
            fn view_effect_state(&self, _view: ViewId) -> EffectState {
                EffectState { opacity: 0.5, offset_px: Vector2::new(10.0, 0.0), zoom: 1.0, clip: Some(RectangleF::new(0.0, 0.0, 100.0, 100.0)), shake_px: Vector2::new(0.0, 2.0) }
            }
            fn layer_effect_state(&self, layer: LayerId) -> EffectState {
                if layer == self.0 {
                    EffectState { opacity: 0.5, ..EffectState::IDENTITY }
                } else {
                    EffectState::IDENTITY
                }
            }
        }
        let (scenes, s, l, views) = setup(20, 20, CoordinateSystemType::Orthogonal);
        let out = draw(&scenes, s, &views, &[], &Fx(l));
        assert_eq!(out.commands().first(), Some(&DrawCommand::PushClip(RectangleF::new(0.0, 0.0, 100.0, 100.0))));
        let imgs = images(&out);
        assert_eq!(imgs[0].alpha, 0.25);
        assert_eq!(imgs[0].center, Vector2::new(26.0, 18.0));
        // Only cells meeting the clipped area are drawn.
        assert!(imgs.len() <= 5 * 5);
        // A fully transparent view draws nothing.
        struct Gone;
        impl EffectStateSource for Gone {
            fn view_effect_state(&self, _view: ViewId) -> EffectState {
                EffectState { opacity: 0.0, ..EffectState::IDENTITY }
            }
            fn layer_effect_state(&self, _layer: LayerId) -> EffectState {
                EffectState::IDENTITY
            }
        }
        assert!(draw(&scenes, s, &views, &[], &Gone).commands().is_empty());
        // A zoom effect scales about the view's centre.
        struct Zoom;
        impl EffectStateSource for Zoom {
            fn view_effect_state(&self, _view: ViewId) -> EffectState {
                EffectState { zoom: 2.0, ..EffectState::IDENTITY }
            }
            fn layer_effect_state(&self, _layer: LayerId) -> EffectState {
                EffectState::IDENTITY
            }
        }
        let imgs = images(&draw(&scenes, s, &views, &[], &Zoom));
        let cell = imgs.iter().find(|i| (i.center - Vector2::new(160.0 + 32.0, 80.0 + 64.0)).length() < 1e-3);
        assert!(cell.is_some(), "the cell centred at world (176, 112) is drawn at twice its distance from the centre");
        assert_eq!(cell.unwrap().width, 64.0);
    }

    #[test]
    fn contributors_get_the_layer_transform_once_per_image() {
        #[derive(Clone, Copy)]
        struct Seen {
            scene: SceneId,
            layer: LayerId,
            view: ViewId,
            time: f64,
            visible_world: RectangleF,
            world_to_screen: Transform2D,
            image_index: usize,
            image_count: usize,
        }
        struct Recorder(RefCell<Vec<Seen>>);
        impl LayerDrawContributor for Recorder {
            fn draw_layer(&self, ctx: &LayerDrawContext, _frames: &dyn FrameResolver, out: &mut DrawList) {
                self.0.borrow_mut().push(Seen {
                    scene: ctx.scene,
                    layer: ctx.layer,
                    view: ctx.view,
                    time: ctx.time,
                    visible_world: ctx.visible_world,
                    world_to_screen: ctx.world_to_screen,
                    image_index: ctx.image_index,
                    image_count: ctx.image_offsets.len(),
                });
                let p = ctx.world_to_screen.transform_point(Vector2::new(5.0, 5.0));
                out.circle(p.x, p.y, 3.0, Color::RED, crate::draw::CircleOptions::default());
                out.hit_region(p.x, p.y, 4.0, 4.0, "dot");
                out.push_transform(Transform2D::IDENTITY);
            }
        }
        let (mut scenes, s, l, mut views) = setup(4, 1, CoordinateSystemType::Orthogonal);
        let v = views.first_view().unwrap();
        views.view_mut(v).unwrap().camera_mut().snap_to(Vector2::new(-64.0, 0.0));
        let rec = Recorder(RefCell::new(Vec::new()));
        let out = draw(&scenes, s, &views, &[&rec], &NoEffects);
        {
            let calls = rec.0.borrow();
            assert_eq!(calls.len(), 1);
            assert_eq!(calls[0].layer, l);
            assert_eq!(calls[0].view, v);
            assert_eq!(calls[0].scene, s);
            assert_eq!(calls[0].time, 1.5);
            assert_eq!(calls[0].visible_world, RectangleF::new(-64.0, 0.0, 320.0, 160.0));
        }
        assert_eq!(out.hit_regions().len(), 1);
        assert_eq!(out.hit_regions()[0].bounds.center(), Vector2::new(69.0, 5.0));
        // The open transform was closed.
        let pushes = out.commands().iter().filter(|c| matches!(c, DrawCommand::PushTransform(_))).count();
        let pops = out.commands().iter().filter(|c| matches!(c, DrawCommand::PopTransform)).count();
        assert_eq!(pushes, pops);
        // A periodic layer asks once per visible image, each moved by a period.
        rec.0.borrow_mut().clear();
        scenes.layer_mut(l).unwrap().set_wrap_horizontally(true);
        draw(&scenes, s, &views, &[&rec], &NoEffects);
        let calls = rec.0.borrow();
        assert!(calls.len() >= 3);
        assert!(calls.iter().enumerate().all(|(i, c)| c.image_index == i && c.image_count == calls.len()));
        let images_at: Vec<f32> = calls.iter().map(|c| c.world_to_screen.transform_point(Vector2::ZERO).x).collect();
        for w in images_at.windows(2) {
            assert_eq!(w[1] - w[0], 128.0);
        }
    }

    #[test]
    fn debug_overlays_and_fog() {
        let (mut scenes, s, l, views) = setup(2, 1, CoordinateSystemType::Orthogonal);
        {
            let layer = scenes.layer_mut(l).unwrap();
            layer.set_show_grid_lines(true);
            layer.set_show_collision_boxes(true);
            let t = layer.tile_mut(0, 0).unwrap();
            t.collision_type = TileCollisionType::Blocking;
            t.collision_adjust = CollisionAdjust::new(2, 2, 4, 4);
            layer.tile_mut(1, 0).unwrap().fog = true;
        }
        let out = draw(&scenes, s, &views, &[], &NoEffects);
        let lines = out.commands().iter().filter(|c| matches!(c, DrawCommand::Line(_))).count();
        assert_eq!(lines, 8);
        let rects: Vec<_> = out
            .commands()
            .iter()
            .filter_map(|c| match c {
                DrawCommand::Rectangle(r) => Some(r.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(rects.len(), 2);
        assert_eq!(rects[0].fill, crate::scene::DEFAULT_FOG_COLOR);
        assert_eq!(rects[0].center, Vector2::new(48.0, 16.0));
        assert_eq!(rects[1].stroke, Color::RED);
        assert_eq!((rects[1].center, rects[1].width, rects[1].height), (Vector2::new(16.0, 16.0), 24.0, 28.0));
    }

    #[test]
    fn several_views_each_draw_with_their_own_clip() {
        let (scenes, s, _, mut views) = setup(50, 50, CoordinateSystemType::Orthogonal);
        let (a, b) = views.configure_vertical_split(1.0, 1.0);
        views.add_view(Rectangle::new(0, 0, 32, 32), 1.0, -1, None);
        let out = draw(&scenes, s, &views, &[], &NoEffects);
        let clips: Vec<RectangleF> = out
            .commands()
            .iter()
            .filter_map(|c| match c {
                DrawCommand::PushClip(r) => Some(*r),
                _ => None,
            })
            .collect();
        assert_eq!(clips, vec![RectangleF::new(0.0, 0.0, 32.0, 32.0), RectangleF::new(0.0, 0.0, 160.0, 160.0), RectangleF::new(160.0, 0.0, 160.0, 160.0)]);
        let _ = (a, b);
    }

    #[test]
    fn pixel_layers_draw_no_tiles_but_ask_contributors() {
        struct Count(RefCell<u32>);
        impl LayerDrawContributor for Count {
            fn draw_layer(&self, _ctx: &LayerDrawContext, _frames: &dyn FrameResolver, _out: &mut DrawList) {
                *self.0.borrow_mut() += 1;
            }
        }
        let mut scenes = SceneManager::new();
        let s = scenes.create_scene();
        let p = scenes.scene_mut(s).unwrap().add_pixel_layer(320.0, 160.0, 0, 1.0);
        scenes.layer_mut(p).unwrap().tile_mut(0, 0).unwrap().frame = Some(frame(1));
        let mut views = ViewManager::new();
        views.set_surface_size(Size::new(320, 160));
        let count = Count(RefCell::new(0));
        let out = draw(&scenes, s, &views, &[&count], &NoEffects);
        assert!(images(&out).is_empty());
        assert_eq!(*count.0.borrow(), 1);
    }

    #[test]
    fn too_many_cells_are_left_out() {
        let mut scenes = SceneManager::new();
        let s = scenes.create_scene();
        let l = scenes.scene_mut(s).unwrap().add_layer(1500, 1000, 1.0, 1.0, 0, 1.0, CoordinateSystemType::Orthogonal);
        scenes.layer_mut(l).unwrap().tile_mut(0, 0).unwrap().frame = Some(frame(1));
        let mut views = ViewManager::new();
        views.set_surface_size(Size::new(320, 160));
        let v = views.first_view().unwrap();
        views.view_mut(v).unwrap().viewport_mut().snap_zoom(0.1);
        let out = draw(&scenes, s, &views, &[], &NoEffects);
        assert!(images(&out).is_empty());
        // Zoomed in, the same layer draws.
        views.view_mut(v).unwrap().viewport_mut().snap_zoom(1.0);
        assert_eq!(images(&draw(&scenes, s, &views, &[], &NoEffects)).len(), 1);
    }

    #[test]
    fn render_world_draws_the_active_scene_only() {
        let mut m = Managers::default();
        let mut out = DrawList::new();
        render_world(&m, &AllFrames, &mut out);
        assert_eq!(out.count(), 0);
        let s = m.scenes.create_scene();
        let l = m.scenes.scene_mut(s).unwrap().add_layer(2, 2, 32.0, 32.0, 0, 1.0, CoordinateSystemType::Orthogonal);
        m.scenes.layer_mut(l).unwrap().tile_mut(0, 0).unwrap().frame = Some(frame(3));
        m.views.set_surface_size(Size::new(64, 64));
        render_world(&m, &AllFrames, &mut out);
        assert_eq!(images(&out).len(), 1);
        m.scenes.set_active_scene(None).unwrap();
        out.clear();
        render_world(&m, &AllFrames, &mut out);
        assert_eq!(out.count(), 0);
    }

    #[test]
    fn tall_native_art_below_the_view_and_rotated_tiles_beside_it_are_drawn() {
        /// Frames of a sheet whose art is 10 x 200 (the resolver says so).
        struct Tall;
        impl FrameResolver for Tall {
            fn resolve_frame(&self, frame: FrameRef) -> Option<ImageRegion> {
                Some(ImageRegion::new(TextureId(frame.x), RectangleF::new(0.0, 0.0, 10.0, 200.0)))
            }
            fn max_frame_size(&self) -> Option<SizeF> {
                Some(SizeF::new(10.0, 200.0))
            }
        }
        let mut scenes = SceneManager::new();
        let s = scenes.create_scene();
        let l = scenes.scene_mut(s).unwrap().add_layer(20, 20, 32.0, 32.0, 0, 1.0, CoordinateSystemType::Orthogonal);
        let mut views = ViewManager::new();
        views.set_surface_size(Size::new(320, 160));
        let draw_with = |scenes: &SceneManager, frames: &dyn FrameResolver| {
            let mut out = DrawList::new();
            let inputs = SceneRenderInputs { views: &views, frames, contributors: &[], view_overlays: &[], collision_boxes: None, effects: &NoEffects, time: 0.0 };
            render_scene(s, scenes.scene(s).unwrap(), &inputs, &mut out);
            images(&out)
        };
        // Row 9 (y 288..320) is far below the 160 px view, but its 200 px art reaches up to y 120.
        scenes.layer_mut(l).unwrap().set_tile_art_fit(TileArtFit::NativeSizeBottomCenter);
        scenes.layer_mut(l).unwrap().tile_mut(0, 9).unwrap().frame = Some(frame(7));
        scenes.layer_mut(l).unwrap().tile_mut(0, 15).unwrap().frame = Some(frame(8));
        let imgs = draw_with(&scenes, &Tall);
        assert!(imgs.iter().any(|i| i.source == ImageSource::Region(ImageRegion::new(TextureId(7), RectangleF::new(0.0, 0.0, 10.0, 200.0)))), "tall art reaching into the view is drawn");
        assert_eq!(imgs.len(), 1, "art that does not reach the view is not");
        // Rotated cell art just right of the view (column 10, x 320..352): its corner reaches in.
        scenes.layer_mut(l).unwrap().set_tile_art_fit(TileArtFit::FillCell);
        scenes.layer_mut(l).unwrap().clear_tiles();
        scenes.layer_mut(l).unwrap().tile_mut(10, 1).unwrap().frame = Some(frame(3));
        assert!(draw_with(&scenes, &AllFrames).is_empty(), "unrotated, it is outside");
        scenes.layer_mut(l).unwrap().tile_mut(10, 1).unwrap().rotation = 45.0;
        assert_eq!(draw_with(&scenes, &AllFrames).len(), 1, "rotated 45 degrees, its corner is in the view");
    }
}
