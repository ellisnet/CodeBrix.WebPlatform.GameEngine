//! Sprites: [`SpriteManager`], [`Sprite`] with resize / pulse / jiggle, and the layer
//! grid seam ([`LayerGrid`], [`LayerGeometry`]).
//!
//! As the .NET engine: sprites are made only through the manager, live on a LAYER, and their
//! POSITION is in grid cells of that layer; render size, nudges and collision boxes are pixels.
//! A sprite stands on the bottom-centre of its cell by default (`horiz_align`, `vert_align`,
//! nudges). New sprites are sized to the layer's tile size (`size_new_sprites_to_scene_layer`,
//! default true; off = the frame's own size) and take the `"Actor"` collision profile
//! (`default_collision_profile`). Rotation is drawing only; jiggle and pulse are visual effects
//! on top. Every step the engine plays sprite animators, moves sprites (follow, script, physics,
//! wrap; resize and jiggle), then resolves their collisions.
//!
//! WHERE A LAYER'S GRID COMES FROM. The manager keeps each layer's [`LayerGrid`] (tile size,
//! origin, axis vectors, size, wrapping): the scene's geometry ([`LayerGeometry`]) fills it
//! through [`SpriteManager::sync_layer_grids`], and a game without scenes sets it with
//! [`SpriteManager::set_layer_grid`]. A layer with no grid uses [`LayerGrid::default`].
//!
//! Differences from .NET, on purpose: events are a queue ([`SpriteManager::take_events`]);
//! removal is immediate (Rust's borrows make a mid-frame removal safe, so .NET's deferral is not
//! needed - its collider leaves the layer's registry at the next collision step); a clone gets no
//! name (names stay unique). The tile animators and the cycle library are the engine's
//! `managers.animations`, the collision state `managers.collisions`.

mod entity;
mod grid;

pub use entity::{
    HorizontalAlignment, JiggleOptions, JiggleState, PulseState, ResizeState, Sprite, SpriteEventKind, VerticalAlignment,
};
pub use grid::{LayerGeometry, LayerGrid};

use std::collections::{HashMap, HashSet};

use crate::animation::CycleLibrary;
use crate::collision::{Aabb, Collider, ColliderOwner, CollisionManager, CollisionProfileNames};
use crate::draw::{DrawImageFit, DrawList, FrameResolver, ImageOptions, LayerDrawContext, LayerDrawContributor};
use crate::error::EngineError;
use crate::handle::HandleArena;
use crate::ids::{ColliderId, FrameRef, LayerId, SpriteId, SpriteMarker};
use crate::math::{RectangleF, SizeF, Transform2D, Vector2};
use crate::movement::FollowTarget;
use crate::scene::SceneManager;
use crate::tilesheet::TilesheetRegistry;
use crate::view::{FollowTargetPosition, FollowTargetSource};

/// One sprite event, with the sprite it came from.
#[derive(Clone, Debug, PartialEq)]
pub struct SpriteEvent {
    /// The sprite.
    pub sprite: SpriteId,
    /// What happened.
    pub kind: SpriteEventKind,
}

/// The sprites of the engine (the .NET `SpriteManager`; `engine.managers.sprites`). It draws them
/// on their layers ([`LayerDrawContributor`]).
#[derive(Clone, Debug)]
pub struct SpriteManager {
    sprites: HandleArena<Sprite, SpriteMarker>,
    layer_grids: HashMap<LayerId, LayerGrid>,
    next_sequence: u64,
    colliders: HashMap<SpriteId, (LayerId, ColliderId)>,
    /// Size new sprites to their layer's tile size (default true; false = the frame's own size).
    pub size_new_sprites_to_scene_layer: bool,
    /// The collision profile new sprites take (default `"Actor"`).
    pub default_collision_profile: String,
    removed_colliders: Vec<(LayerId, ColliderId)>,
}

impl Default for SpriteManager {
    fn default() -> Self {
        SpriteManager {
            sprites: HandleArena::new(),
            layer_grids: HashMap::new(),
            next_sequence: 0,
            colliders: HashMap::new(),
            size_new_sprites_to_scene_layer: true,
            default_collision_profile: CollisionProfileNames::ACTOR.to_string(),
            removed_colliders: Vec::new(),
        }
    }
}

impl SpriteManager {
    /// An empty manager.
    pub fn new() -> SpriteManager {
        SpriteManager::default()
    }

    // ---- layers -----------------------------------------------------------------------------

    /// A layer's grid ([`LayerGrid::default`] when none was set).
    pub fn layer_grid(&self, layer: LayerId) -> LayerGrid {
        self.layer_grids.get(&layer).copied().unwrap_or_default()
    }

    /// Whether a layer's grid was set.
    pub fn has_layer_grid(&self, layer: LayerId) -> bool {
        self.layer_grids.contains_key(&layer)
    }

    /// Sets a layer's grid.
    pub fn set_layer_grid(&mut self, layer: LayerId, grid: LayerGrid) {
        self.layer_grids.insert(layer, grid);
    }

    /// Forgets a layer's grid.
    pub fn remove_layer_grid(&mut self, layer: LayerId) -> Option<LayerGrid> {
        self.layer_grids.remove(&layer)
    }

    /// Every layer grid that was set.
    pub fn layer_grids(&self) -> impl Iterator<Item = (LayerId, LayerGrid)> + '_ {
        self.layer_grids.iter().map(|(k, v)| (*k, *v))
    }

    /// Asks `geometry` for the grid of every layer that has sprites or a grid already, and keeps
    /// what it answers (layers it does not know keep what they had). Sprites waiting for their
    /// layer's tile size ([`Sprite::is_size_from_layer`]) take it now. The engine calls it every
    /// step and before every render (also while paused or waiting for the start action).
    pub fn sync_layer_grids(&mut self, geometry: &dyn LayerGeometry) {
        let mut layers: HashSet<LayerId> = self.layer_grids.keys().copied().collect();
        layers.extend(self.sprites.iter().map(|(_, s)| s.layer));
        for layer in layers {
            if let Some(grid) = geometry.layer_grid(layer) {
                self.layer_grids.insert(layer, grid);
            }
        }
        let grids = &self.layer_grids;
        for (_, s) in self.sprites.iter_mut() {
            if s.size_from_layer {
                if let Some(grid) = grids.get(&s.layer) {
                    s.set_render_size_internal(grid.tile_size);
                    s.size_from_layer = false;
                }
            }
        }
    }

    // ---- making and finding sprites ---------------------------------------------------------

    fn check_name(&self, name: &str, except: Option<SpriteId>) -> Result<(), EngineError> {
        if name.trim().is_empty() {
            return Err(EngineError::invalid("A sprite name cannot be empty."));
        }
        if let Some(other) = self.sprite_by_name(name) {
            if Some(other) != except {
                return Err(EngineError::invalid(format!("A sprite named \"{name}\" already exists.")));
            }
        }
        Ok(())
    }

    /// Makes a sprite on a layer showing a frame, at grid (0, 0) (the .NET `CreateSprite`). `id`
    /// is its unique name (optional); `collision_profile` overrides the default profile. Fails
    /// for an empty or taken name. Sized to the layer's tile size (by default): when the manager
    /// does not know the layer's grid yet, the size is taken at the next sync
    /// ([`SpriteManager::sync_layer_grids`], every step and render) - call it yourself to read the
    /// size at once.
    pub fn create_sprite(&mut self, layer: LayerId, frame: FrameRef, id: Option<&str>, collision_profile: Option<&str>) -> Result<SpriteId, EngineError> {
        if let Some(name) = id {
            self.check_name(name, None)?;
        }
        let grid = self.layer_grid(layer);
        let size = if self.size_new_sprites_to_scene_layer { grid.tile_size } else { SizeF::new(0.0, 0.0) };
        self.next_sequence += 1;
        let mut sprite = Sprite::new(
            layer,
            frame,
            id.map(str::to_string),
            collision_profile.unwrap_or(&self.default_collision_profile).to_string(),
            size,
            self.next_sequence,
        );
        sprite.set_size_from_frame(!self.size_new_sprites_to_scene_layer);
        // The layer's grid is not known yet (made before the first step): take its tile size at
        // the next sync.
        sprite.size_from_layer = self.size_new_sprites_to_scene_layer && !self.has_layer_grid(layer);
        Ok(self.sprites.insert(sprite))
    }

    /// A copy of a sprite on the same layer (no name; movement, animator, collision settings,
    /// resize and jiggle copied).
    pub fn clone_sprite(&mut self, id: SpriteId) -> Option<SpriteId> {
        let layer = self.sprites.get(id)?.layer;
        self.clone_sprite_to_layer(id, layer)
    }

    /// A copy of a sprite on another layer (.NET `CloneSprite(sprite, layer)`).
    pub fn clone_sprite_to_layer(&mut self, id: SpriteId, layer: LayerId) -> Option<SpriteId> {
        let mut copy = self.sprites.get(id)?.clone();
        copy.name = None;
        copy.layer = layer;
        copy.events.clear();
        self.next_sequence += 1;
        copy.sequence = self.next_sequence;
        Some(self.sprites.insert(copy))
    }

    /// Puts a sprite at exactly an id (to restore a developer's own save); its name must not
    /// belong to another sprite.
    pub fn insert_at(&mut self, id: SpriteId, sprite: Sprite) -> Result<Option<Sprite>, EngineError> {
        if let Some(name) = &sprite.name {
            self.check_name(name, Some(id))?;
        }
        self.next_sequence = self.next_sequence.max(sprite.sequence);
        Ok(self.sprites.insert_at(id, sprite))
    }

    /// Moves a sprite to another layer IN PLACE (same id; its position is now in grid cells of
    /// the new layer; its collider moves to the new layer's registry at the next collision step,
    /// as a teleport). False when there is no such sprite. Not in .NET (which clones).
    pub fn move_to_layer(&mut self, id: SpriteId, layer: LayerId) -> bool {
        let Some(sprite) = self.sprites.get_mut(id) else { return false };
        sprite.layer = layer;
        true
    }

    /// Sets a sprite's creation number (its drawing order among sprites of equal z order), for a
    /// developer's own restore; sprites made later still get higher numbers. False when there is
    /// no such sprite. Not in .NET.
    pub fn set_sequence(&mut self, id: SpriteId, sequence: u64) -> bool {
        let Some(sprite) = self.sprites.get_mut(id) else { return false };
        sprite.sequence = sequence;
        self.next_sequence = self.next_sequence.max(sequence);
        true
    }

    /// The next creation number minus one (the highest given out); settable with
    /// [`set_sequence`](Self::set_sequence). Not in .NET.
    pub fn last_sequence(&self) -> u64 {
        self.next_sequence
    }

    /// A sprite by name (.NET `GetSpriteByID`).
    pub fn sprite_by_name(&self, name: &str) -> Option<SpriteId> {
        self.sprites.iter().find(|(_, s)| s.name.as_deref() == Some(name)).map(|(id, _)| id)
    }

    /// Names or renames a sprite (`None` takes the name away). Fails for an empty or taken name.
    pub fn set_sprite_name(&mut self, id: SpriteId, name: Option<&str>) -> Result<(), EngineError> {
        if let Some(n) = name {
            self.check_name(n, Some(id))?;
        }
        let sprite = self.sprites.get_mut(id).ok_or_else(|| EngineError::not_found("No such sprite."))?;
        sprite.name = name.map(str::to_string);
        Ok(())
    }

    /// A sprite.
    pub fn get(&self, id: SpriteId) -> Option<&Sprite> {
        self.sprites.get(id)
    }

    /// A sprite, to change it.
    pub fn get_mut(&mut self, id: SpriteId) -> Option<&mut Sprite> {
        self.sprites.get_mut(id)
    }

    /// Removes a sprite at once and returns it; its collider leaves its layer's registry at the
    /// next collision step.
    pub fn remove(&mut self, id: SpriteId) -> Option<Sprite> {
        if let Some(entry) = self.colliders.remove(&id) {
            self.removed_colliders.push(entry);
        }
        self.sprites.remove(id)
    }

    /// Removes every sprite.
    pub fn clear(&mut self) {
        for id in self.sprites.handles() {
            self.remove(id);
        }
    }

    /// The number of sprites.
    pub fn len(&self) -> usize {
        self.sprites.len()
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.sprites.is_empty()
    }

    /// Every sprite with its id, in slot order.
    pub fn iter(&self) -> impl Iterator<Item = (SpriteId, &Sprite)> {
        self.sprites.iter()
    }

    /// Every sprite with its id, to change them.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = (SpriteId, &mut Sprite)> {
        self.sprites.iter_mut()
    }

    /// The sprites of a layer in drawing order (z order, then creation).
    pub fn sprites_on_layer(&self, layer: LayerId) -> Vec<SpriteId> {
        let mut list: Vec<(i32, u64, SpriteId)> =
            self.sprites.iter().filter(|(_, s)| s.layer == layer).map(|(id, s)| (s.z_order, s.sequence, id)).collect();
        list.sort();
        list.into_iter().map(|(_, _, id)| id).collect()
    }

    /// The collider a sprite has in its layer's registry (registered at the collision step while
    /// its collisions are enabled).
    pub fn collider_of(&self, id: SpriteId) -> Option<(LayerId, ColliderId)> {
        self.colliders.get(&id).copied()
    }

    // ---- geometry ---------------------------------------------------------------------------

    /// A sprite's draw location in world pixels (see [`Sprite::draw_location_world`]).
    pub fn draw_location_world(&self, id: SpriteId) -> Option<RectangleF> {
        let s = self.sprites.get(id)?;
        Some(s.draw_location_world(&self.layer_grid(s.layer)))
    }

    /// A sprite's collision box in world pixels.
    pub fn collision_area_world(&self, id: SpriteId) -> Option<RectangleF> {
        let s = self.sprites.get(id)?;
        Some(s.collision_area_world(&self.layer_grid(s.layer)))
    }

    /// A sprite's visual bounds in world pixels (rotation and jiggle included; the .NET
    /// `VisualBoundsWorld`). Its shape is `components::SpriteBoundsResolver`, so health bars can
    /// follow sprites with `components.set_sprite_bounds_resolver(SpriteManager::visual_bounds_world)`.
    pub fn visual_bounds_world(&self, id: SpriteId) -> Option<RectangleF> {
        let s = self.sprites.get(id)?;
        Some(s.visual_bounds_world(&self.layer_grid(s.layer)))
    }

    /// A sprite's position as world pixels (the top-left of its cell's box).
    pub fn world_position(&self, id: SpriteId) -> Option<Vector2> {
        let s = self.sprites.get(id)?;
        Some(self.layer_grid(s.layer).grid_to_world_px(s.position()))
    }

    fn drawn(s: &Sprite) -> bool {
        s.visible && !s.is_hidden_by_animator()
    }

    /// The visible sprites whose visual bounds contain a world point, TOPMOST FIRST (on one
    /// layer, or on every layer with `None`).
    pub fn sprites_at_world_point(&self, layer: Option<LayerId>, point: Vector2) -> Vec<SpriteId> {
        let mut hits: Vec<(i32, u64, SpriteId)> = self
            .sprites
            .iter()
            .filter(|(_, s)| Self::drawn(s) && layer.is_none_or(|l| s.layer == l))
            .filter(|(_, s)| s.visual_bounds_world(&self.layer_grid(s.layer)).contains(point))
            .map(|(id, s)| (s.z_order, s.sequence, id))
            .collect();
        hits.sort();
        hits.into_iter().rev().map(|(_, _, id)| id).collect()
    }

    /// The visible sprites whose visual bounds overlap a world rectangle, in drawing order (the
    /// .NET `GetSpritesInWorldRectRange`).
    pub fn sprites_in_world_rect(&self, layer: Option<LayerId>, rect: RectangleF) -> Vec<SpriteId> {
        let mut hits: Vec<(i32, u64, SpriteId)> = self
            .sprites
            .iter()
            .filter(|(_, s)| Self::drawn(s) && layer.is_none_or(|l| s.layer == l))
            .filter(|(_, s)| s.visual_bounds_world(&self.layer_grid(s.layer)).intersects(rect))
            .map(|(id, s)| (s.z_order, s.sequence, id))
            .collect();
        hits.sort();
        hits.into_iter().map(|(_, _, id)| id).collect()
    }

    /// The visible sprites of a layer under a SCREEN point, topmost first, given the layer's
    /// world-to-screen transform (a view's, as scene rendering hands it to layers - the .NET
    /// `GetSpritesAtViewPixel`). Nothing when the transform cannot be inverted.
    pub fn sprites_at_screen_px(&self, layer: LayerId, world_to_screen: Transform2D, screen_px: Vector2) -> Vec<SpriteId> {
        match world_to_screen.inverse() {
            Some(inv) => self.sprites_at_world_point(Some(layer), inv.transform_point(screen_px)),
            None => Vec::new(),
        }
    }

    // ---- events -----------------------------------------------------------------------------

    /// Every event of every sprite since the last call - resize completions, movement and
    /// animator events - grouped by sprite in slot order. (A sprite's controller events can also
    /// be taken from `sprite.movement` / `sprite.animator` directly; each event is handed out
    /// once.)
    pub fn take_events(&mut self) -> Vec<SpriteEvent> {
        let mut out = Vec::new();
        for (id, s) in self.sprites.iter_mut() {
            for kind in std::mem::take(&mut s.events) {
                out.push(SpriteEvent { sprite: id, kind });
            }
            for e in s.movement.take_events() {
                out.push(SpriteEvent { sprite: id, kind: SpriteEventKind::Movement(e) });
            }
            if let Some(a) = &mut s.animator {
                for e in a.take_events() {
                    out.push(SpriteEvent { sprite: id, kind: SpriteEventKind::Animator(e) });
                }
            }
        }
        out
    }

    // ---- the engine's steps -----------------------------------------------------------------

    /// Reads the tilesheet for every sprite whose frame changed: seeds or (with the by-frame
    /// flags) moves its collision values, and takes its render size from the frame when it waits
    /// for one. The engine does this every step; call it to see the values at once.
    pub fn refresh_frame_metadata(&mut self, tilesheets: &TilesheetRegistry) {
        for (_, s) in self.sprites.iter_mut() {
            if !s.frame_dirty && !s.is_size_from_frame() {
                continue;
            }
            if let Some(info) = tilesheets.frame_info(s.frame()) {
                if s.frame_dirty {
                    s.seed_from_frame(info.collision_adjust, info.collision_type);
                }
                if s.is_size_from_frame() {
                    s.set_render_size_internal(SizeF::new(info.tile_size.width as f32, info.tile_size.height as f32));
                    s.set_size_from_frame(false);
                }
                s.frame_dirty = false;
            }
        }
    }

    /// Plays every sprite animator by `delta_seconds` (the engine's animation step); `cycles`
    /// resolves next cycles named by key.
    pub fn step_animations(&mut self, delta_seconds: f64, tilesheets: &TilesheetRegistry, cycles: &CycleLibrary) {
        let library = cycles;
        for (_, s) in self.sprites.iter_mut() {
            let frame = match &mut s.animator {
                Some(a) => {
                    a.advance(delta_seconds, library);
                    a.current_frame()
                }
                None => None,
            };
            if let Some(f) = frame {
                s.set_frame_internal(f);
            }
        }
        self.refresh_frame_metadata(tilesheets);
    }

    /// Moves every sprite by `delta_seconds` (the engine's movement step): follow, script or
    /// physics, wrap; then resize / pulse and jiggle.
    pub fn step_movement(&mut self, delta_seconds: f64) {
        if !(delta_seconds.is_finite() && delta_seconds > 0.0) {
            return;
        }
        // Where every followed sprite is, in the follower's grid units.
        let mut targets: HashMap<SpriteId, Vector2> = HashMap::new();
        for (id, s) in self.sprites.iter() {
            if let Some(f) = s.movement.follow() {
                if let FollowTarget::Sprite(other) = f.target {
                    if let Some(o) = self.sprites.get(other) {
                        let p = if o.layer == s.layer {
                            Some(o.position())
                        } else {
                            let world = self.layer_grid(o.layer).grid_to_world_px(o.position());
                            self.layer_grid(s.layer).world_px_to_grid(world)
                        };
                        if let Some(p) = p {
                            targets.insert(id, p);
                        }
                    }
                }
            }
        }
        let grids = &self.layer_grids;
        for (id, s) in self.sprites.iter_mut() {
            let grid = grids.get(&s.layer).copied().unwrap_or_default();
            let next = s.movement.step(s.position(), delta_seconds, targets.get(&id).copied(), Some(grid.wrap_range()));
            if next.is_finite() {
                let _ = s.set_position(next);
            }
            s.advance_resize(delta_seconds);
            s.advance_jiggle(delta_seconds);
        }
    }

    /// Brings every sprite's collider up to date and resolves every layer (the engine's collision
    /// step): solid push-out moves the sprites (velocity cancelled on the pushed axis) and the
    /// contacts are queued in `collisions`. A sprite whose profile is not defined does not
    /// collide (warned once).
    pub fn resolve_collisions(&mut self, tilesheets: &TilesheetRegistry, collisions: &mut CollisionManager) {
        self.refresh_frame_metadata(tilesheets);
        for (l, cid) in self.removed_colliders.drain(..) {
            collisions.layer_mut(l).unregister(cid);
        }
        if !collisions.enabled {
            return;
        }
        // Sync the sprites' colliders.
        let mut live: HashSet<SpriteId> = HashSet::new();
        let mut wanted: Vec<(SpriteId, LayerId, Collider)> = Vec::new();
        for (id, s) in self.sprites.iter() {
            let Some(response) = s.collision_type().response() else { continue };
            let Some((group, mask)) = collisions.resolve_profile(s.collision_profile()) else {
                crate::logging::warn_once(
                    &format!("sprite-profile:{}", s.collision_profile()),
                    &format!("Collision profile \"{}\" is not defined; sprites using it do not collide.", s.collision_profile()),
                );
                continue;
            };
            let grid = self.layer_grid(s.layer);
            let bounds = Aabb::from_rectangle(s.collision_area_world(&grid));
            live.insert(id);
            wanted.push((id, s.layer, Collider::new(ColliderOwner::Sprite(id), bounds, group, mask, response, false)));
        }
        for (id, layer, collider) in wanted {
            match self.colliders.get(&id).copied() {
                Some((l, cid)) if l == layer && collisions.layer(l).is_some_and(|r| r.get(cid).is_some()) => {
                    if let Some(c) = collisions.layer_mut(l).get_mut(cid) {
                        *c = collider;
                    }
                }
                previous => {
                    if let Some((l, cid)) = previous {
                        collisions.layer_mut(l).unregister(cid);
                    }
                    let cid = collisions.layer_mut(layer).register(collider);
                    self.colliders.insert(id, (layer, cid));
                }
            }
        }
        let stale: Vec<SpriteId> = self.colliders.keys().filter(|id| !live.contains(id)).copied().collect();
        for id in stale {
            if let Some((l, cid)) = self.colliders.remove(&id) {
                collisions.layer_mut(l).unregister(cid);
            }
        }
        // Periodic layers.
        for (layer, grid) in self.layer_grids.iter() {
            let periods = grid.wrap_periods();
            if !periods.is_none() {
                collisions.layer_mut(*layer).set_wrap_periods(periods);
            }
        }
        // Resolve and push.
        for layer in collisions.layers() {
            let pushes = collisions.resolve_layer(layer);
            let grid = self.layer_grid(layer);
            for p in pushes {
                let owner = collisions.layer(layer).and_then(|r| r.get(p.collider)).map(|c| c.owner);
                if let Some(ColliderOwner::Sprite(sid)) = owner {
                    if let Some(s) = self.sprites.get_mut(sid) {
                        s.translate_world(&grid, p.offset, p.cancel_x, p.cancel_y);
                    }
                }
            }
        }
    }
}

impl FollowTargetSource for SpriteManager {
    /// A followed sprite's position for cameras: the centre of its draw location (jiggle left
    /// out, so a shaking sprite does not shake the camera) in its layer's world pixels - through
    /// the scene layer's own grid when the scene has the layer, else the grid kept here.
    fn follow_target_position(&self, sprite: SpriteId, scenes: &SceneManager) -> Option<FollowTargetPosition> {
        let s = self.sprites.get(sprite)?;
        let grid = scenes.layer(s.layer).map(LayerGrid::from_scene_layer).unwrap_or_else(|| self.layer_grid(s.layer));
        Some(FollowTargetPosition { layer: Some(s.layer), world_px: s.draw_location_world(&grid).center() })
    }
}

impl LayerDrawContributor for SpriteManager {
    /// Draws the visible sprites of `ctx.layer` in drawing order, culled to `ctx.visible_world`,
    /// as draw-list frame images in SCREEN pixels (rotation, alpha and tint carried; jiggle
    /// included). On a periodic layer scene rendering calls this once per image, with the
    /// image's translation in `ctx.world_to_screen`, so every image of a sprite is drawn.
    fn draw_layer(&self, ctx: &LayerDrawContext, frames: &dyn FrameResolver, out: &mut DrawList) {
        let grid = self.layer_grid(ctx.layer);
        let t = ctx.world_to_screen;
        let sx = t.transform_vector(Vector2::UNIT_X).length();
        let sy = t.transform_vector(Vector2::UNIT_Y).length();
        for id in self.sprites_on_layer(ctx.layer) {
            let Some(s) = self.sprites.get(id) else { continue };
            if !Self::drawn(s) {
                continue;
            }
            let mut size = s.render_size();
            if s.is_size_from_frame() {
                // Not sized yet (the next step takes the size from the frame): draw at the
                // frame's own size.
                if let Some(image) = frames.resolve_frame(s.frame()) {
                    size = image.size();
                }
            }
            let rect = s.draw_location_with_size(&grid, size).offset(s.jiggle_offset());
            let bounds = entity::rotated_bounds(rect, s.rotation());
            if !ctx.visible_world.is_empty() && !bounds.intersects(ctx.visible_world) {
                continue;
            }
            let c = t.transform_point(rect.center());
            out.image_frame(
                s.frame(),
                c.x,
                c.y,
                rect.width * sx,
                rect.height * sy,
                ImageOptions { rotation: s.rotation(), alpha: s.alpha, fit: DrawImageFit::Stretch, tint: s.tint },
            );
        }
    }
}

#[cfg(test)]
mod tests;
