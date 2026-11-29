//! [`CollisionManager`]: the collision state of the engine - groups, profiles, one collider
//! registry per layer - and the contacts each step reports ([`CollisionContact`]).

use std::collections::{BTreeMap, HashMap, VecDeque};

use super::profiles::{CollisionGroupRegistry, CollisionProfileRegistry};
use super::registry::{resolve_solids, Collider, ColliderOwner, ColliderRegistry, ContactKind, PushOut, RawContact, WrapPeriods};
use super::Aabb;
use crate::ids::{ColliderId, LayerId, TileRef};
use crate::math::{Point, Vector2};
use crate::scene::{SceneLayer, SceneLayerTile, SceneManager};
use crate::tilesheet::TilesheetRegistry;

/// One interacting overlap found by a step's resolution (Not in .NET: the .NET engine keeps
/// overlap events internal).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CollisionContact {
    /// The layer it happened on.
    pub layer: LayerId,
    /// The dynamic side (the one that was being resolved).
    pub first: ColliderOwner,
    /// What it overlapped.
    pub second: ColliderOwner,
    /// The first side's collider.
    pub first_collider: ColliderId,
    /// The second side's collider.
    pub second_collider: ColliderId,
    /// Solid push-out or trigger report.
    pub kind: ContactKind,
    /// The world-pixel offset the first side was pushed by (zero for a trigger).
    pub push: Vector2,
}

/// The collision state of the engine (`engine.managers.collisions`):
/// the group and profile registries (one set for the engine - .NET keeps one per scene), one
/// [`ColliderRegistry`] per layer, and the queue of contacts.
#[derive(Clone, Debug)]
pub struct CollisionManager {
    /// Whether the automatic resolution runs (default true).
    pub enabled: bool,
    /// The named group bits.
    pub groups: CollisionGroupRegistry,
    /// The named profiles.
    pub profiles: CollisionProfileRegistry,
    layers: BTreeMap<LayerId, ColliderRegistry>,
    contacts: VecDeque<CollisionContact>,
    max_pending_contacts: usize,
    dropped_contacts: u64,
    tile_colliders: HashMap<TileRef, ColliderId>,
    tile_sync: HashMap<LayerId, LayerSync>,
    synced_active: Vec<LayerId>,
    synced_tilesheets: u64,
    synced_rules: Option<(CollisionGroupRegistry, CollisionProfileRegistry)>,
    tiles_examined: u64,
    full_tile_syncs: u64,
}

/// What the tile sync last read of one layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct LayerSync {
    revision: u64,
    change_count: u64,
}

impl Default for CollisionManager {
    fn default() -> Self {
        CollisionManager {
            enabled: true,
            groups: CollisionGroupRegistry::new(),
            profiles: CollisionProfileRegistry::new(),
            layers: BTreeMap::new(),
            contacts: VecDeque::new(),
            max_pending_contacts: Self::DEFAULT_MAX_PENDING_CONTACTS,
            dropped_contacts: 0,
            tile_colliders: HashMap::new(),
            tile_sync: HashMap::new(),
            synced_active: Vec::new(),
            synced_tilesheets: 0,
            synced_rules: None,
            tiles_examined: 0,
            full_tile_syncs: 0,
        }
    }
}

impl CollisionManager {
    /// How many contacts wait for [`take_contacts`](Self::take_contacts) before the oldest are
    /// dropped (a game that never takes them does not grow without end).
    pub const DEFAULT_MAX_PENDING_CONTACTS: usize = 4096;

    /// A manager with the standard groups and profiles and no colliders.
    pub fn new() -> CollisionManager {
        CollisionManager::default()
    }

    /// A layer's registry, if it has one.
    pub fn layer(&self, layer: LayerId) -> Option<&ColliderRegistry> {
        self.layers.get(&layer)
    }

    /// A layer's registry, made empty when it has none yet (for registering the game's own
    /// colliders, or setting the layer's wrap periods).
    pub fn layer_mut(&mut self, layer: LayerId) -> &mut ColliderRegistry {
        self.layers.entry(layer).or_default()
    }

    /// Removes a layer's registry (when the layer goes); returns it.
    pub fn remove_layer(&mut self, layer: LayerId) -> Option<ColliderRegistry> {
        self.tile_colliders.retain(|k, _| k.layer != layer);
        self.tile_sync.remove(&layer);
        self.layers.remove(&layer)
    }

    /// Every layer that has a registry.
    pub fn layers(&self) -> Vec<LayerId> {
        self.layers.keys().copied().collect()
    }

    /// Removes every registry and every waiting contact (groups and profiles stay).
    pub fn clear(&mut self) {
        self.layers.clear();
        self.contacts.clear();
        self.tile_colliders.clear();
        self.tile_sync.clear();
        self.synced_active.clear();
    }

    /// How many tiles the tile sync has examined, ever (a work counter: a step in which no tile
    /// changed examines none). Not in .NET.
    pub fn tiles_examined(&self) -> u64 {
        self.tiles_examined
    }

    /// How many times the tile sync has re-read a whole layer, ever (a work counter: the first
    /// step, a layer's new revision, a tilesheet or profile change). Not in .NET.
    pub fn full_tile_syncs(&self) -> u64 {
        self.full_tile_syncs
    }

    /// The collider registered for a scene tile (by [`sync_scene_tiles`](Self::sync_scene_tiles)).
    pub fn tile_collider(&self, tile: TileRef) -> Option<ColliderId> {
        self.tile_colliders.get(&tile).copied()
    }

    /// Brings the static colliders of the ACTIVE scene's tiles up to date (the engine does this
    /// every collision step): a tile collides when its collisions are enabled and its collision
    /// type - its own, or its frame's with `collision_type_by_frame` - is not `None`; its box is
    /// its cell's bounding box with its inset (its own, or its frame's with
    /// `collision_adjust_by_frame`); its profile is its own or the layer's default ("World"). A
    /// layer's periodic images come from its wrapping. Tiles of layers that are no longer in the
    /// active scene lose their colliders. A tile whose profile is not defined does not collide
    /// (warned once).
    ///
    /// INCREMENTAL: only the tiles touched since the previous sync are examined (the layer logs
    /// them: [`SceneLayer::tile_changes_since`]); a whole layer is re-read only when it starts a
    /// new revision (resized, re-tiled, moved, ...), when the tilesheets or the collision groups
    /// and profiles changed, or when it (re)joins the active scene. See
    /// [`tiles_examined`](Self::tiles_examined).
    pub fn sync_scene_tiles(&mut self, scenes: &SceneManager, tilesheets: &TilesheetRegistry) {
        let active: Vec<&SceneLayer> = scenes.active().map(|s| s.layers().iter().collect()).unwrap_or_default();
        let rules_same = self.synced_rules.as_ref().is_some_and(|(g, p)| *g == self.groups && *p == self.profiles);
        if !rules_same || tilesheets.generation() != self.synced_tilesheets {
            // Frame settings or profiles may have changed under every tile: re-read every layer.
            self.tile_sync.clear();
            self.synced_rules = Some((self.groups.clone(), self.profiles.clone()));
            self.synced_tilesheets = tilesheets.generation();
        }
        let ids: Vec<LayerId> = active.iter().map(|l| l.id()).collect();
        if ids != self.synced_active {
            // Layers that left the active scene (another scene active, a layer removed) lose
            // their tile colliders.
            let layers = &mut self.layers;
            self.tile_colliders.retain(|key, cid| {
                let keep = ids.contains(&key.layer);
                if !keep {
                    if let Some(r) = layers.get_mut(&key.layer) {
                        r.unregister(*cid);
                    }
                }
                keep
            });
            self.tile_sync.retain(|id, _| ids.contains(id));
            self.synced_active = ids;
        }
        for layer in &active {
            let id = layer.id();
            let changes = self
                .tile_sync
                .get(&id)
                .filter(|s| s.revision == layer.tile_revision())
                .and_then(|s| layer.tile_changes_since(s.change_count));
            match changes {
                Some(list) => {
                    if !list.is_empty() {
                        let mut cells: Vec<u32> = list.to_vec();
                        cells.sort_unstable();
                        cells.dedup();
                        for index in cells {
                            self.sync_cell(layer, index as usize, tilesheets);
                        }
                    }
                }
                None => self.sync_whole_layer(layer, tilesheets),
            }
            self.tile_sync.insert(id, LayerSync { revision: layer.tile_revision(), change_count: layer.tile_change_count() });
        }
    }

    fn sync_whole_layer(&mut self, layer: &SceneLayer, tilesheets: &TilesheetRegistry) {
        self.full_tile_syncs += 1;
        let id = layer.id();
        let registry = self.layers.entry(id).or_default();
        match layer.wrap_periods() {
            Ok(p) => registry.set_wrap_periods(p),
            Err(e) => {
                registry.set_wrap_periods(WrapPeriods::NONE);
                crate::logging::warn_once(&format!("collision-wrap:{id:?}"), &format!("A layer's wrapping is not usable for collisions: {e}"));
            }
        }
        // Cells that are no longer in the grid (made smaller).
        let layers = &mut self.layers;
        self.tile_colliders.retain(|key, cid| {
            let keep = key.layer != id || layer.contains_cell(key.column, key.row);
            if !keep {
                if let Some(r) = layers.get_mut(&key.layer) {
                    r.unregister(*cid);
                }
            }
            keep
        });
        for index in 0..layer.cell_count() {
            self.sync_cell(layer, index, tilesheets);
        }
    }

    fn sync_cell(&mut self, layer: &SceneLayer, index: usize, tilesheets: &TilesheetRegistry) {
        let columns = layer.columns().max(1) as usize;
        let cell = Point::new((index % columns) as i32, (index / columns) as i32);
        let Some(tile) = layer.tile_at(cell) else { return };
        self.tiles_examined += 1;
        let id = layer.id();
        let key = TileRef { layer: id, column: cell.x, row: cell.y };
        let wanted = tile_collider(layer, cell, tile, key, layer.default_tile_collision_profile(), tilesheets, &self.profiles, &self.groups);
        let registry = self.layers.entry(id).or_default();
        match (self.tile_colliders.get(&key).copied(), wanted) {
            (Some(cid), Some(c)) => {
                if !registry.replace(cid, c) {
                    let cid = registry.register(c);
                    self.tile_colliders.insert(key, cid);
                }
            }
            (None, Some(c)) => {
                let cid = registry.register(c);
                self.tile_colliders.insert(key, cid);
            }
            (Some(cid), None) => {
                registry.unregister(cid);
                self.tile_colliders.remove(&key);
            }
            (None, None) => {}
        }
    }

    /// Makes the next move of an owner's collider a TELEPORT (resolved where it lands, not swept
    /// from where it was): call it after placing a sprite somewhere new on purpose - a respawn, a
    /// door to another room - closer than the teleport distance. False when no layer has a
    /// collider of that owner. Not in .NET.
    pub fn forget_motion(&mut self, owner: ColliderOwner) -> bool {
        let mut found = false;
        for registry in self.layers.values_mut() {
            if let Some(id) = registry.find_owner(owner) {
                registry.forget_motion(id);
                found = true;
            }
        }
        found
    }

    /// A profile's group bit and collides-with mask (`None` when the profile or its group is not
    /// defined).
    pub fn resolve_profile(&self, name: &str) -> Option<(u32, u32)> {
        self.profiles.resolve(name, &self.groups)
    }

    /// A query on one layer (see [`ColliderRegistry::query_aabb`]); an unknown layer finds
    /// nothing.
    pub fn query_aabb(&self, layer: LayerId, area: &Aabb, layer_mask: u32, collides_with_mask: u32, ignore: Option<ColliderId>) -> Vec<ColliderId> {
        let mut out = Vec::new();
        if let Some(r) = self.layers.get(&layer) {
            r.query_aabb(area, layer_mask, collides_with_mask, &mut out, ignore);
        }
        out
    }

    /// Resolves one layer now (the engine's step does every layer; see
    /// [`super::resolve_solids`]): returns the moves made, and queues the contacts.
    pub fn resolve_layer(&mut self, layer: LayerId) -> Vec<PushOut> {
        let Some(registry) = self.layers.get_mut(&layer) else { return Vec::new() };
        let mut raw: Vec<RawContact> = Vec::new();
        let pushes = resolve_solids(registry, &mut raw);
        let resolved: Vec<CollisionContact> = raw
            .into_iter()
            .filter_map(|c| {
                let first = registry.get(c.first)?;
                let second = registry.get(c.second)?;
                Some(CollisionContact {
                    layer,
                    first: first.owner,
                    second: second.owner,
                    first_collider: c.first,
                    second_collider: c.second,
                    kind: c.kind,
                    push: c.push,
                })
            })
            .collect();
        for contact in resolved {
            self.push_contact(contact);
        }
        pushes
    }

    /// Queues a contact (the oldest is dropped beyond the limit).
    pub fn push_contact(&mut self, contact: CollisionContact) {
        if self.max_pending_contacts == 0 {
            self.dropped_contacts += 1;
            return;
        }
        while self.contacts.len() >= self.max_pending_contacts {
            self.contacts.pop_front();
            self.dropped_contacts += 1;
            crate::logging::warn_once(
                "collision-contacts-dropped",
                "Collision contacts are not being taken (take_contacts); the oldest are being dropped.",
            );
        }
        self.contacts.push_back(contact);
    }

    /// Every contact since the last call, oldest first.
    pub fn take_contacts(&mut self) -> Vec<CollisionContact> {
        self.contacts.drain(..).collect()
    }

    /// The contacts waiting, oldest first (nothing is taken).
    pub fn pending_contacts(&self) -> impl Iterator<Item = &CollisionContact> {
        self.contacts.iter()
    }

    /// The contact limit.
    pub fn max_pending_contacts(&self) -> usize {
        self.max_pending_contacts
    }

    /// Sets the contact limit (0 keeps none).
    pub fn set_max_pending_contacts(&mut self, max: usize) {
        self.max_pending_contacts = max;
        while self.contacts.len() > max {
            self.contacts.pop_front();
            self.dropped_contacts += 1;
        }
    }

    /// How many contacts were dropped unread.
    pub fn dropped_contacts(&self) -> u64 {
        self.dropped_contacts
    }
}

#[allow(clippy::too_many_arguments)]
fn tile_collider(
    layer: &SceneLayer,
    cell: Point,
    tile: &SceneLayerTile,
    key: TileRef,
    default_profile: &str,
    tilesheets: &TilesheetRegistry,
    profiles: &CollisionProfileRegistry,
    groups: &CollisionGroupRegistry,
) -> Option<Collider> {
    if !tile.collisions_enabled {
        return None;
    }
    let info = tile.frame.and_then(|f| tilesheets.frame_info(f));
    let collision_type = match (tile.collision_type_by_frame, info) {
        (true, Some(i)) => i.collision_type,
        _ => tile.collision_type,
    };
    let response = collision_type.response()?;
    let adjust = match (tile.collision_adjust_by_frame, info) {
        (true, Some(i)) => i.collision_adjust,
        _ => tile.collision_adjust,
    };
    let profile = tile.effective_collision_profile(default_profile);
    let Some((group, mask)) = profiles.resolve(profile, groups) else {
        crate::logging::warn_once(
            &format!("tile-profile:{profile}"),
            &format!("Collision profile \"{profile}\" is not defined; tiles using it do not collide."),
        );
        return None;
    };
    let bounds = Aabb::from_rectangle(adjust.apply_to_f(layer.cell_bounds_world_px(cell)));
    Some(Collider::new(ColliderOwner::Tile(key), bounds, group, mask, response, true))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collision::{Collider, CollisionMasks, CollisionResponseType};
    use crate::handle::Handle;

    fn layer(i: u32) -> LayerId {
        Handle::from_parts(i, 0)
    }

    #[test]
    fn resolve_layer_queues_owner_contacts() {
        let mut m = CollisionManager::new();
        let (g, w) = m.resolve_profile("Actor").unwrap();
        let (wg, ww) = m.resolve_profile("World").unwrap();
        let r = m.layer_mut(layer(1));
        r.register(Collider::new(ColliderOwner::Custom(7), Aabb::new(0.0, 10.0, 100.0, 20.0), wg, ww, CollisionResponseType::Solid, true));
        r.register(Collider::new(ColliderOwner::Custom(8), Aabb::new(10.0, 2.0, 20.0, 12.0), g, w, CollisionResponseType::Solid, false));
        let pushes = m.resolve_layer(layer(1));
        assert_eq!(pushes[0].offset, Vector2::new(0.0, -2.0));
        let contacts = m.take_contacts();
        assert_eq!(contacts.len(), 1);
        assert_eq!(contacts[0].first, ColliderOwner::Custom(8));
        assert_eq!(contacts[0].second, ColliderOwner::Custom(7));
        assert_eq!(contacts[0].layer, layer(1));
        assert!(m.take_contacts().is_empty());
        assert!(m.resolve_layer(layer(9)).is_empty());
        assert_eq!(m.query_aabb(layer(1), &Aabb::new(0.0, 0.0, 200.0, 200.0), CollisionMasks::ALL, CollisionMasks::ALL, None).len(), 2);
        assert!(m.query_aabb(layer(2), &Aabb::new(0.0, 0.0, 1.0, 1.0), CollisionMasks::ALL, CollisionMasks::ALL, None).is_empty());
    }

    #[test]
    fn contact_queue_is_bounded() {
        let mut m = CollisionManager::new();
        m.set_max_pending_contacts(2);
        let c = CollisionContact {
            layer: layer(0),
            first: ColliderOwner::Custom(1),
            second: ColliderOwner::Custom(2),
            first_collider: Handle::from_parts(0, 0),
            second_collider: Handle::from_parts(1, 0),
            kind: ContactKind::Trigger,
            push: Vector2::ZERO,
        };
        for i in 0..5 {
            m.push_contact(CollisionContact { first: ColliderOwner::Custom(i), ..c });
        }
        let kept: Vec<ColliderOwner> = m.pending_contacts().map(|c| c.first).collect();
        assert_eq!(kept, vec![ColliderOwner::Custom(3), ColliderOwner::Custom(4)]);
        assert_eq!(m.dropped_contacts(), 3);
        m.set_max_pending_contacts(0);
        m.push_contact(c);
        assert_eq!(m.pending_contacts().count(), 0);
        assert_eq!(m.max_pending_contacts(), 0);
    }

    #[test]
    fn manager_state_round_trips_through_the_public_api() {
        let mut m = CollisionManager::new();
        m.enabled = false;
        m.groups.define("Water").unwrap();
        m.profiles.define("Swimmer", "Actors", &["Water"], false).unwrap();
        let id = m.layer_mut(layer(3)).register(Collider::new(ColliderOwner::Custom(1), Aabb::new(0.0, 0.0, 1.0, 1.0), 1, 1, CollisionResponseType::Solid, true));

        let mut copy = CollisionManager::new();
        copy.enabled = m.enabled;
        copy.groups = m.groups.clone();
        copy.profiles = m.profiles.clone();
        for l in m.layers() {
            let source = m.layer(l).unwrap();
            let target = copy.layer_mut(l);
            target.set_wrap_periods(source.wrap_periods());
            for (cid, c) in source.iter() {
                target.register_at(cid, *c);
            }
        }
        assert!(!copy.enabled);
        assert_eq!(copy.resolve_profile("Swimmer"), m.resolve_profile("Swimmer"));
        assert_eq!(copy.layer(layer(3)).unwrap().get(id), m.layer(layer(3)).unwrap().get(id));
        assert!(copy.remove_layer(layer(3)).is_some());
        copy.clear();
        assert!(copy.layers().is_empty());
    }

    #[test]
    fn the_tile_sync_examines_only_the_tiles_that_changed() {
        use crate::collision::TileCollisionType;
        use crate::engine::{CycleContext, Managers};
        use crate::scene::CoordinateSystemType;
        let mut m = Managers::default();
        let s = m.scenes.create_scene();
        let l = m.scenes.scene_mut(s).unwrap().add_layer(512, 512, 16.0, 16.0, 0, 1.0, CoordinateSystemType::Orthogonal);
        for (_, t) in m.scenes.layer_mut(l).unwrap().tiles_mut() {
            t.collision_type = TileCollisionType::Blocking;
        }
        let ctx = CycleContext { delta_seconds: 1.0 / 60.0, time: 0.0, frame_number: 1, step: None };
        m.step(&ctx);
        let cells = 512 * 512;
        assert_eq!(m.collisions.tiles_examined(), cells, "the first step reads the whole map once");
        assert_eq!(m.collisions.layer(l).unwrap().len(), cells as usize);
        let rebuilds = m.collisions.layer(l).unwrap().index_rebuilds();
        for _ in 0..10 {
            m.step(&ctx);
        }
        assert_eq!(m.collisions.tiles_examined(), cells, "steps with no tile change examine no tile");
        assert_eq!(m.collisions.layer(l).unwrap().index_rebuilds(), rebuilds, "and rebuild no index");
        // One tile changes: one tile is examined, the index is updated in place.
        m.scenes.layer_mut(l).unwrap().tile_mut(3, 4).unwrap().collision_type = TileCollisionType::None;
        m.step(&ctx);
        assert_eq!(m.collisions.tiles_examined(), cells + 1);
        assert_eq!(m.collisions.layer(l).unwrap().len(), cells as usize - 1);
        assert_eq!(m.collisions.tile_collider(TileRef { layer: l, column: 3, row: 4 }), None);
        assert_eq!(m.collisions.layer(l).unwrap().index_rebuilds(), rebuilds);
        // Changes to what tiles depend on re-read the layer: the profiles, the tilesheets, the grid.
        let full = m.collisions.full_tile_syncs();
        m.collisions.profiles.define("Extra", "World", &["World"], false).unwrap();
        m.step(&ctx);
        assert_eq!(m.collisions.full_tile_syncs(), full + 1);
        let _ = m.tilesheets.get_mut(Handle::from_parts(0, 0));
        m.step(&ctx);
        assert_eq!(m.collisions.full_tile_syncs(), full + 2);
        m.scenes.layer_mut(l).unwrap().resize(10, 10).unwrap();
        m.step(&ctx);
        assert_eq!(m.collisions.full_tile_syncs(), full + 3);
        assert_eq!(m.collisions.layer(l).unwrap().len(), 100 - 1, "the cells outside the new grid lost their colliders");
        // Another scene active: the old scene's tiles lose their colliders.
        let other = m.scenes.create_scene();
        m.scenes.set_active_scene(Some(other)).unwrap();
        m.step(&ctx);
        assert_eq!(m.collisions.layer(l).unwrap().len(), 0);
        m.scenes.set_active_scene(Some(s)).unwrap();
        m.step(&ctx);
        assert_eq!(m.collisions.layer(l).unwrap().len(), 99, "and get them back when it is active again");
    }
}
