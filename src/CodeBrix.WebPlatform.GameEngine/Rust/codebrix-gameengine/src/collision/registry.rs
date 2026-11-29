//! The per-layer [`ColliderRegistry`] (colliders, queries, periodic images) and the solid
//! push-out of one step ([`resolve_solids`]).

//!
//! The rules for fast movers are in the `collision` module's documentation (FAST MOVERS).

use std::collections::{HashMap, HashSet};

use super::{Aabb, CollisionResponseType};
use crate::handle::HandleArena;
use crate::ids::{ColliderId, ColliderMarker, SpriteId, TileRef};
use crate::math::Vector2;

/// What a collider belongs to (the .NET `ICollider.Owner`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ColliderOwner {
    /// A sprite (registered and updated by the sprite manager every step).
    Sprite(SpriteId),
    /// A scene tile.
    Tile(TileRef),
    /// Something of the game's own, by a number the game chooses. Not in .NET.
    Custom(u64),
}

/// One collider: its box in world pixels, its group bit, its collides-with mask and how it
/// responds (the .NET `ICollider`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Collider {
    /// What it belongs to.
    pub owner: ColliderOwner,
    /// Its box in world pixels (collision adjustments already applied).
    pub bounds_world_px: Aabb,
    /// Its group (normally one bit).
    pub collision_group: u32,
    /// The groups it collides with.
    pub collides_with: u32,
    /// Pushed out (solid) or reported only (trigger).
    pub response_type: CollisionResponseType,
    /// Whether it never moves (tiles); static colliders are never pushed.
    pub is_static: bool,
}

impl Collider {
    /// A collider.
    pub fn new(
        owner: ColliderOwner,
        bounds_world_px: Aabb,
        collision_group: u32,
        collides_with: u32,
        response_type: CollisionResponseType,
        is_static: bool,
    ) -> Collider {
        Collider { owner, bounds_world_px, collision_group, collides_with, response_type, is_static }
    }
}

/// Whether two colliders interact: each one's collides-with mask holds the other's group.
pub fn interacts(a: &Collider, b: &Collider) -> bool {
    (a.collides_with & b.collision_group) != 0 && (b.collides_with & a.collision_group) != 0
}

/// One overlapping IMAGE of a canonical collider (on a periodic layer a collider also exists,
/// translated, one period away): the collider and the image's bounds (the .NET
/// `ColliderInstance`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColliderInstance {
    /// The canonical collider.
    pub collider: ColliderId,
    /// The image's bounds in world pixels.
    pub bounds_world_px: Aabb,
}

/// The world-pixel period vectors of a periodic layer: ONE type for the whole engine, the
/// scene's ([`crate::scene::WrapPeriods`]), re-exported here. The scene sets them from the
/// layer's wrapping flags; queries and push-out then see every image. The collision side's
/// searches over the images are the methods below.
pub use crate::scene::WrapPeriods;

impl WrapPeriods {
    /// Whether neither axis wraps (or a period is zero or not finite).
    pub fn is_none(&self) -> bool {
        self.usable_column().is_none() && self.usable_row().is_none()
    }

    fn usable_column(&self) -> Option<Vector2> {
        self.column.filter(|p| p.is_finite() && p.length_squared() > 0.0)
    }

    fn usable_row(&self) -> Option<Vector2> {
        self.row.filter(|p| p.is_finite() && p.length_squared() > 0.0)
    }

    /// The translations worth testing to bring an object at `from` next to `to`: the whole
    /// number of periods nearest `to - from` and its neighbours (just zero when nothing wraps).
    pub fn candidate_offsets(&self, from: Vector2, to: Vector2) -> Vec<Vector2> {
        let d = to - from;
        let column = self.usable_column();
        let row = self.usable_row();
        let (nc, nr) = match (column, row) {
            (None, None) => return vec![Vector2::ZERO],
            (Some(c), None) => ((d.dot(c) / c.length_squared()).round(), 0.0),
            (None, Some(r)) => (0.0, (d.dot(r) / r.length_squared()).round()),
            (Some(c), Some(r)) => {
                let det = c.x * r.y - c.y * r.x;
                if det.abs() < 1e-6 {
                    ((d.dot(c) / c.length_squared()).round(), 0.0)
                } else {
                    (((d.x * r.y - d.y * r.x) / det).round(), ((c.x * d.y - c.y * d.x) / det).round())
                }
            }
        };
        let column_range: Vec<f32> = if column.is_some() { vec![nc - 1.0, nc, nc + 1.0] } else { vec![0.0] };
        let row_range: Vec<f32> = if row.is_some() { vec![nr - 1.0, nr, nr + 1.0] } else { vec![0.0] };
        let mut out = Vec::with_capacity(column_range.len() * row_range.len());
        for i in &column_range {
            for j in &row_range {
                let mut offset = Vector2::ZERO;
                if let Some(c) = column {
                    offset += c * *i;
                }
                if let Some(r) = row {
                    offset += r * *j;
                }
                if offset.is_finite() {
                    out.push(offset);
                }
            }
        }
        out
    }
}

/// The side of one bucket of the static-collider index, in world pixels.
const INDEX_CELL_PX: f32 = 64.0;
/// A static collider covering more buckets than this is kept in one list scanned by every query.
const MAX_BUCKETS_PER_COLLIDER: i64 = 256;

/// The registry's lookup structure: static colliders by 64 px bucket, and the list of dynamic
/// colliders. Kept up to date in place by `register`, `unregister` and `replace`; rebuilt in full
/// only after `get_mut` of a static collider, `clear` or `register_at` (until then queries scan
/// every collider, which gives the same answers).
#[derive(Clone, Debug, Default)]
struct ColliderIndex {
    valid: bool,
    buckets: HashMap<(i32, i32), Vec<ColliderId>>,
    oversized: Vec<ColliderId>,
    statics_bounds: Option<Aabb>,
    dynamic: Vec<ColliderId>,
}

fn bucket_range(b: &Aabb) -> (i32, i32, i32, i32) {
    let f = |v: f32| (v / INDEX_CELL_PX).floor().clamp(i32::MIN as f32, i32::MAX as f32) as i32;
    (f(b.min_x), f(b.min_y), f(b.max_x), f(b.max_y))
}

impl ColliderIndex {
    fn bucket_count(x0: i32, y0: i32, x1: i32, y1: i32) -> i64 {
        (x1 as i64 - x0 as i64 + 1) * (y1 as i64 - y0 as i64 + 1)
    }

    fn add(&mut self, id: ColliderId, c: &Collider) {
        if !c.is_static {
            self.dynamic.push(id);
            return;
        }
        let b = c.bounds_world_px;
        if !b.is_valid() {
            return;
        }
        self.statics_bounds = Some(match self.statics_bounds {
            Some(u) => u.union(&b),
            None => b,
        });
        let (x0, y0, x1, y1) = bucket_range(&b);
        if Self::bucket_count(x0, y0, x1, y1) > MAX_BUCKETS_PER_COLLIDER {
            self.oversized.push(id);
            return;
        }
        for y in y0..=y1 {
            for x in x0..=x1 {
                self.buckets.entry((x, y)).or_default().push(id);
            }
        }
    }

    /// Takes a collider out (the static bounds' union stays as large as it was: it only ever has
    /// to cover every static collider, and a larger one gives the same answers).
    fn remove(&mut self, id: ColliderId, c: &Collider) {
        if !c.is_static {
            if let Some(i) = self.dynamic.iter().position(|d| *d == id) {
                self.dynamic.remove(i);
            }
            return;
        }
        let b = c.bounds_world_px;
        if !b.is_valid() {
            return;
        }
        let (x0, y0, x1, y1) = bucket_range(&b);
        if Self::bucket_count(x0, y0, x1, y1) > MAX_BUCKETS_PER_COLLIDER {
            self.oversized.retain(|o| *o != id);
            return;
        }
        for y in y0..=y1 {
            for x in x0..=x1 {
                if let Some(ids) = self.buckets.get_mut(&(x, y)) {
                    ids.retain(|o| *o != id);
                    if ids.is_empty() {
                        self.buckets.remove(&(x, y));
                    }
                }
            }
        }
    }
}

/// The most sub-steps one fast mover is swept in per step (see the module documentation).
pub const MAX_SWEEP_SUBSTEPS: u32 = 64;

/// The default [`ColliderRegistry::teleport_distance_px`].
pub const DEFAULT_TELEPORT_DISTANCE_PX: f32 = 512.0;

impl WrapPeriods {
    /// Every whole-period translation that can make a copy of `content` meet `area` (exact: the
    /// range of period counts is taken from the corners of both boxes), or `None` when there are
    /// more than `max` of them. Just zero when nothing wraps.
    pub fn offsets_between(&self, content: &Aabb, area: &Aabb, max: usize) -> Option<Vec<Vector2>> {
        let column = self.usable_column();
        let row = self.usable_row();
        if column.is_none() && row.is_none() {
            return Some(vec![Vector2::ZERO]);
        }
        let mut diffs = Vec::with_capacity(16);
        for a in [Vector2::new(area.min_x, area.min_y), Vector2::new(area.max_x, area.min_y), Vector2::new(area.min_x, area.max_y), Vector2::new(area.max_x, area.max_y)] {
            for c in [Vector2::new(content.min_x, content.min_y), Vector2::new(content.max_x, content.min_y), Vector2::new(content.min_x, content.max_y), Vector2::new(content.max_x, content.max_y)] {
                diffs.push(a - c);
            }
        }
        // The coordinates of each difference in the period basis.
        let coords: Vec<(f32, f32)> = match (column, row) {
            (Some(c), None) => diffs.iter().map(|d| (d.dot(c) / c.length_squared(), 0.0)).collect(),
            (None, Some(r)) => diffs.iter().map(|d| (0.0, d.dot(r) / r.length_squared())).collect(),
            (Some(c), Some(r)) => {
                let det = c.x * r.y - c.y * r.x;
                if det.abs() < 1e-6 {
                    diffs.iter().map(|d| (d.dot(c) / c.length_squared(), 0.0)).collect()
                } else {
                    diffs.iter().map(|d| ((d.x * r.y - d.y * r.x) / det, (c.x * d.y - c.y * d.x) / det)).collect()
                }
            }
            (None, None) => unreachable!("handled above"),
        };
        let range = |sel: fn(&(f32, f32)) -> f32| {
            let lo = coords.iter().map(sel).fold(f32::INFINITY, f32::min).floor();
            let hi = coords.iter().map(sel).fold(f32::NEG_INFINITY, f32::max).ceil();
            (lo, hi)
        };
        let (i0, i1) = if column.is_some() { range(|c| c.0) } else { (0.0, 0.0) };
        let (j0, j1) = if row.is_some() { range(|c| c.1) } else { (0.0, 0.0) };
        if !(i0.is_finite() && i1.is_finite() && j0.is_finite() && j1.is_finite()) {
            return None;
        }
        let count = ((i1 - i0 + 1.0) as f64) * ((j1 - j0 + 1.0) as f64);
        if count > max as f64 {
            return None;
        }
        let mut out = Vec::with_capacity(count as usize);
        let mut i = i0;
        while i <= i1 {
            let mut j = j0;
            while j <= j1 {
                let mut o = Vector2::ZERO;
                if let Some(c) = column {
                    o += c * i;
                }
                if let Some(r) = row {
                    o += r * j;
                }
                out.push(o);
                j += 1.0;
            }
            i += 1.0;
        }
        Some(out)
    }
}

/// The most image offsets an indexed static query tries before it scans every collider instead.
const MAX_INDEXED_OFFSETS: usize = 64;

/// The colliders of one layer (the .NET `ColliderRegistry`, one per scene layer): static
/// colliders (tiles) and dynamic ones (sprites, the game's own), and the queries game logic uses.
/// Static colliders are found through a bucket index, so a large tile map costs a query only the
/// tiles near it.
#[derive(Clone, Debug)]
pub struct ColliderRegistry {
    colliders: HandleArena<Collider, ColliderMarker>,
    wrap_periods: WrapPeriods,
    index: ColliderIndex,
    previous: HashMap<ColliderId, Aabb>,
    teleport_distance_px: f32,
    index_rebuilds: u64,
    swept_moves: u64,
}

impl Default for ColliderRegistry {
    fn default() -> Self {
        ColliderRegistry {
            colliders: HandleArena::default(),
            wrap_periods: WrapPeriods::default(),
            index: ColliderIndex::default(),
            previous: HashMap::new(),
            teleport_distance_px: DEFAULT_TELEPORT_DISTANCE_PX,
            index_rebuilds: 0,
            swept_moves: 0,
        }
    }
}

impl ColliderRegistry {
    /// An empty registry.
    pub fn new() -> ColliderRegistry {
        ColliderRegistry::default()
    }

    /// Adds a collider and returns its id.
    pub fn register(&mut self, collider: Collider) -> ColliderId {
        let id = self.colliders.insert(collider);
        if self.index.valid {
            self.index.add(id, &collider);
        }
        id
    }

    /// Adds a collider at a known id (to restore a developer's own save); returns what that slot
    /// held. Not in .NET.
    pub fn register_at(&mut self, id: ColliderId, collider: Collider) -> Option<Collider> {
        self.index.valid = false;
        self.previous.remove(&id);
        self.colliders.insert_at(id, collider)
    }

    /// Removes a collider; returns it.
    pub fn unregister(&mut self, id: ColliderId) -> Option<Collider> {
        let removed = self.colliders.remove(id);
        if let Some(c) = &removed {
            if self.index.valid {
                self.index.remove(id, c);
            }
            self.previous.remove(&id);
        }
        removed
    }

    /// Replaces a registered collider (keeping the lookup structure up to date in place, unlike
    /// [`get_mut`](Self::get_mut) of a static one); false when the id is not registered. Not in
    /// .NET.
    pub fn replace(&mut self, id: ColliderId, collider: Collider) -> bool {
        let Some(old) = self.colliders.get(id).copied() else { return false };
        if old == collider {
            return true;
        }
        if self.index.valid && (old.is_static || collider.is_static) {
            // (a dynamic collider that stays dynamic keeps its place in the resolution order)
            self.index.remove(id, &old);
            self.index.add(id, &collider);
        }
        if let Some(slot) = self.colliders.get_mut(id) {
            *slot = collider;
        }
        true
    }

    /// A dynamic collider's bounds as they were resolved at the end of the previous step (what
    /// its direction of motion is measured from); `None` before its first resolution or after
    /// [`forget_motion`](Self::forget_motion). Not in .NET.
    pub fn previous_bounds(&self, id: ColliderId) -> Option<Aabb> {
        self.previous.get(&id).copied()
    }

    /// Sets (or clears) a collider's previous bounds - a developer's own restore, or a game that
    /// knows where a mover came from. Not in .NET.
    pub fn set_previous_bounds(&mut self, id: ColliderId, bounds: Option<Aabb>) {
        match bounds {
            Some(b) => {
                self.previous.insert(id, b);
            }
            None => {
                self.previous.remove(&id);
            }
        }
    }

    /// Forgets where a collider came from, so its next move is a TELEPORT (resolved where it
    /// lands, not swept): call it after placing a mover somewhere new. Not in .NET.
    pub fn forget_motion(&mut self, id: ColliderId) {
        self.previous.remove(&id);
    }

    /// A move longer than this (world pixels, between two resolutions) is a teleport, not swept
    /// (default 512).
    pub fn teleport_distance_px(&self) -> f32 {
        self.teleport_distance_px
    }

    /// Sets the teleport distance (a value that is not a finite number above zero turns sweeping
    /// off).
    pub fn set_teleport_distance_px(&mut self, distance: f32) {
        self.teleport_distance_px = if distance.is_finite() && distance > 0.0 { distance } else { 0.0 };
    }

    /// How many times the lookup structure has been rebuilt in full (work counter, for tests and
    /// profiling). Not in .NET.
    pub fn index_rebuilds(&self) -> u64 {
        self.index_rebuilds
    }

    /// How many moves have been swept in sub-steps (work counter). Not in .NET.
    pub fn swept_moves(&self) -> u64 {
        self.swept_moves
    }

    /// A collider.
    pub fn get(&self, id: ColliderId) -> Option<&Collider> {
        self.colliders.get(id)
    }

    /// A collider, to change it (changing a STATIC collider rebuilds the index at the next
    /// resolution; read with [`get`](Self::get) first when it may not need changing).
    pub fn get_mut(&mut self, id: ColliderId) -> Option<&mut Collider> {
        if self.colliders.get(id).is_some_and(|c| c.is_static) {
            self.index.valid = false;
        }
        self.colliders.get_mut(id)
    }

    /// The collider of an owner, if one is registered.
    pub fn find_owner(&self, owner: ColliderOwner) -> Option<ColliderId> {
        self.colliders.iter().find(|(_, c)| c.owner == owner).map(|(id, _)| id)
    }

    /// The number of colliders.
    pub fn len(&self) -> usize {
        self.colliders.len()
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.colliders.is_empty()
    }

    /// Every collider, in slot order.
    pub fn iter(&self) -> impl Iterator<Item = (ColliderId, &Collider)> {
        self.colliders.iter()
    }

    /// The static colliders (the .NET `StaticColliders`).
    pub fn static_colliders(&self) -> Vec<ColliderId> {
        self.colliders.iter().filter(|(_, c)| c.is_static).map(|(id, _)| id).collect()
    }

    /// The dynamic colliders (the .NET `DynamicColliders`).
    pub fn dynamic_colliders(&self) -> Vec<ColliderId> {
        self.colliders.iter().filter(|(_, c)| !c.is_static).map(|(id, _)| id).collect()
    }

    /// Removes every collider.
    pub fn clear(&mut self) {
        self.colliders.clear();
        self.previous.clear();
        self.index.valid = false;
    }

    /// The layer's period vectors.
    pub fn wrap_periods(&self) -> WrapPeriods {
        self.wrap_periods
    }

    /// Sets the layer's period vectors (the scene does this from the layer's wrapping flags).
    pub fn set_wrap_periods(&mut self, periods: WrapPeriods) {
        self.wrap_periods = periods;
    }

    /// Builds the lookup structure now if it is out of date (resolution does this itself;
    /// queries made before it scan every collider instead).
    pub fn rebuild_index(&mut self) {
        if self.index.valid {
            return;
        }
        let mut index = ColliderIndex { valid: true, ..ColliderIndex::default() };
        for (id, c) in self.colliders.iter() {
            index.add(id, c);
        }
        self.index = index;
        self.index_rebuilds += 1;
    }

    fn passes(c: &Collider, layer_mask: u32, collides_with_mask: u32) -> bool {
        (c.collision_group & layer_mask) != 0 && (c.collides_with & collides_with_mask) != 0
    }

    /// Calls `f(offset)` for every whole-period translation that can make a copy of `content`
    /// meet `area` (just zero when nothing wraps; beyond a thousand, the nearest ones only).
    fn each_offset(&self, content: &Aabb, area: &Aabb, mut f: impl FnMut(Vector2)) {
        if self.wrap_periods.is_none() {
            f(Vector2::ZERO);
            return;
        }
        let offsets = self
            .wrap_periods
            .offsets_between(content, area, 1000)
            .unwrap_or_else(|| self.wrap_periods.candidate_offsets(content.center(), area.center()));
        for o in offsets {
            f(o);
        }
    }

    /// Every (collider, image offset) whose image overlaps `area`, sorted by collider (slot order)
    /// then offset, each pair once.
    fn overlapping_images(&self, area: &Aabb, out: &mut Vec<(ColliderId, Vector2)>) {
        out.clear();
        if !self.index.valid {
            for (id, c) in self.colliders.iter() {
                self.each_offset(&c.bounds_world_px, area, |o| {
                    if c.bounds_world_px.translated(o).intersects(area) {
                        out.push((id, o));
                    }
                });
            }
            Self::sort_images(out);
            return;
        }
        if let Some(statics) = self.index.statics_bounds {
            let Some(offsets) = self.wrap_periods.offsets_between(&statics, area, MAX_INDEXED_OFFSETS) else {
                // Far too many images to look up one by one: scan the statics.
                for (id, c) in self.colliders.iter().filter(|(_, c)| c.is_static) {
                    self.each_offset(&c.bounds_world_px, area, |o| {
                        if c.bounds_world_px.translated(o).intersects(area) {
                            out.push((id, o));
                        }
                    });
                }
                self.dynamic_images(area, out);
                Self::sort_images(out);
                return;
            };
            let mut candidates: Vec<ColliderId> = Vec::new();
            for o in offsets {
                let q = area.translated(-o);
                let (x0, y0, x1, y1) = bucket_range(&q);
                candidates.clear();
                if (x1 as i64 - x0 as i64 + 1) * (y1 as i64 - y0 as i64 + 1) > self.index.buckets.len() as i64 {
                    candidates.extend(self.index.buckets.values().flatten().copied());
                } else {
                    for y in y0..=y1 {
                        for x in x0..=x1 {
                            if let Some(ids) = self.index.buckets.get(&(x, y)) {
                                candidates.extend_from_slice(ids);
                            }
                        }
                    }
                }
                candidates.extend_from_slice(&self.index.oversized);
                for &id in candidates.iter() {
                    if let Some(c) = self.colliders.get(id) {
                        if c.bounds_world_px.translated(o).intersects(area) {
                            out.push((id, o));
                        }
                    }
                }
            }
        }
        self.dynamic_images(area, out);
        Self::sort_images(out);
    }

    fn dynamic_images(&self, area: &Aabb, out: &mut Vec<(ColliderId, Vector2)>) {
        for &id in &self.index.dynamic {
            if let Some(c) = self.colliders.get(id) {
                self.each_offset(&c.bounds_world_px, area, |o| {
                    if c.bounds_world_px.translated(o).intersects(area) {
                        out.push((id, o));
                    }
                });
            }
        }
    }

    fn sort_images(out: &mut Vec<(ColliderId, Vector2)>) {
        out.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(a.1.x.total_cmp(&b.1.x)).then(a.1.y.total_cmp(&b.1.y)));
        out.dedup();
    }

    /// The images of one collider that overlap `area` (one at most when nothing wraps).
    pub fn images_overlapping(&self, id: ColliderId, area: &Aabb) -> Vec<Aabb> {
        let Some(c) = self.colliders.get(id) else { return Vec::new() };
        let mut out = Vec::new();
        self.each_offset(&c.bounds_world_px, area, |o| {
            let b = c.bounds_world_px.translated(o);
            if b.intersects(area) {
                out.push(b);
            }
        });
        out
    }

    /// Fills `results` (cleared first) with every collider overlapping `area` whose group is in
    /// `layer_mask` and whose collides-with mask meets `collides_with_mask`, except `ignore`, in
    /// slot order. Each collider is reported ONCE (its canonical identity), even when several of
    /// its periodic images overlap. Pass `CollisionMasks::ALL` for both masks to find everything
    /// (a collider that collides with nothing at all is then still left out).
    pub fn query_aabb(
        &self,
        area: &Aabb,
        layer_mask: u32,
        collides_with_mask: u32,
        results: &mut Vec<ColliderId>,
        ignore: Option<ColliderId>,
    ) {
        let mut images = Vec::new();
        self.overlapping_images(area, &mut images);
        results.clear();
        for (id, _) in images {
            if Some(id) == ignore || results.last() == Some(&id) {
                continue;
            }
            if self.colliders.get(id).is_some_and(|c| Self::passes(c, layer_mask, collides_with_mask)) {
                results.push(id);
            }
        }
    }

    /// The same as [`query_aabb`](Self::query_aabb), but every overlapping IMAGE is reported with
    /// its translated bounds (for queries that must be accurate across a periodic layer's seam).
    pub fn query_instances(
        &self,
        area: &Aabb,
        layer_mask: u32,
        collides_with_mask: u32,
        results: &mut Vec<ColliderInstance>,
        ignore: Option<ColliderId>,
    ) {
        let mut images = Vec::new();
        self.overlapping_images(area, &mut images);
        results.clear();
        for (id, o) in images {
            if Some(id) == ignore {
                continue;
            }
            if let Some(c) = self.colliders.get(id).filter(|c| Self::passes(c, layer_mask, collides_with_mask)) {
                results.push(ColliderInstance { collider: id, bounds_world_px: c.bounds_world_px.translated(o) });
            }
        }
    }

    /// Every collider containing a point (slot order). Not in .NET.
    pub fn query_point(&self, point: Vector2, layer_mask: u32, collides_with_mask: u32) -> Vec<ColliderId> {
        let mut images = Vec::new();
        // A zero-size area overlaps nothing, so look in a small box and test containment.
        self.overlapping_images(&Aabb::new(point.x - 0.5, point.y - 0.5, point.x + 0.5, point.y + 0.5), &mut images);
        let mut out: Vec<ColliderId> = Vec::new();
        for (id, o) in images {
            let Some(c) = self.colliders.get(id) else { continue };
            let b = c.bounds_world_px.translated(o);
            let inside = point.x >= b.min_x && point.x < b.max_x && point.y >= b.min_y && point.y < b.max_y;
            if inside && Self::passes(c, layer_mask, collides_with_mask) && out.last() != Some(&id) {
                out.push(id);
            }
        }
        out
    }
}

/// How an overlap was handled.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ContactKind {
    /// Both colliders are solid: the movable one(s) were pushed apart.
    Solid,
    /// At least one is a trigger: reported, nothing moved.
    Trigger,
}

/// A move one step's resolution applied to a dynamic collider (in world pixels), and the axes on
/// which its owner's velocity must be cancelled.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PushOut {
    /// The collider moved.
    pub collider: ColliderId,
    /// The total offset applied to its bounds.
    pub offset: Vector2,
    /// Cancel the owner's horizontal velocity.
    pub cancel_x: bool,
    /// Cancel the owner's vertical velocity.
    pub cancel_y: bool,
}

/// One interacting overlap found in a step, by collider id (the manager adds the owners).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RawContact {
    /// The dynamic collider that was being resolved.
    pub first: ColliderId,
    /// What it overlapped.
    pub second: ColliderId,
    /// Solid push-out or trigger report.
    pub kind: ContactKind,
    /// The offset `first` was pushed by for this contact (zero for a trigger).
    pub push: Vector2,
}

/// The push that takes `mover` out of `other`, and whether it is on the x axis. `motion` is how
/// far the mover came since it was last clear of everything: it is pushed back out of the side it
/// came in by (on the axis it crossed last, for a diagonal entry); without motion, or when it was
/// already inside on both axes, out of the side of least overlap, as before.
fn push_axis(mover: &Aabb, other: &Aabb, motion: Vector2) -> Option<(Vector2, bool)> {
    let overlap = mover.overlap(other);
    if !(overlap.x > 0.0 && overlap.y > 0.0) {
        return None;
    }
    let push_x = |before: &Aabb| {
        if before.max_x <= other.min_x {
            Vector2::new(other.min_x - mover.max_x, 0.0)
        } else {
            Vector2::new(other.max_x - mover.min_x, 0.0)
        }
    };
    let push_y = |before: &Aabb| {
        if before.max_y <= other.min_y {
            Vector2::new(0.0, other.min_y - mover.max_y)
        } else {
            Vector2::new(0.0, other.max_y - mover.min_y)
        }
    };
    if motion.is_finite() && motion != Vector2::ZERO {
        let before = mover.translated(-motion);
        let clear_x = before.max_x <= other.min_x || before.min_x >= other.max_x;
        let clear_y = before.max_y <= other.min_y || before.min_y >= other.max_y;
        match (clear_x, clear_y) {
            (true, false) => return Some((push_x(&before), true)),
            (false, true) => return Some((push_y(&before), false)),
            (true, true) => {
                // Entered diagonally: the axis whose gap closed LAST is the one it hit.
                let entry = |gap_lo: f32, gap_hi: f32, m: f32| {
                    if m > 0.0 {
                        gap_lo / m
                    } else if m < 0.0 {
                        gap_hi / -m
                    } else {
                        f32::NEG_INFINITY
                    }
                };
                let tx = entry(other.min_x - before.max_x, before.min_x - other.max_x, motion.x);
                let ty = entry(other.min_y - before.max_y, before.min_y - other.max_y, motion.y);
                return if tx >= ty { Some((push_x(&before), true)) } else { Some((push_y(&before), false)) };
            }
            (false, false) => {}
        }
    }
    let mc = mover.center();
    let oc = other.center();
    if overlap.x < overlap.y {
        let dir = if mc.x > oc.x { 1.0 } else { -1.0 };
        Some((Vector2::new(overlap.x * dir, 0.0), true))
    } else {
        let dir = if mc.y > oc.y { 1.0 } else { -1.0 };
        Some((Vector2::new(0.0, overlap.y * dir), false))
    }
}

fn add_push(pushes: &mut Vec<PushOut>, id: ColliderId, offset: Vector2, on_x: bool) {
    match pushes.iter_mut().find(|p| p.collider == id) {
        Some(p) => {
            p.offset += offset;
            p.cancel_x |= on_x;
            p.cancel_y |= !on_x;
        }
        None => pushes.push(PushOut { collider: id, offset, cancel_x: on_x, cancel_y: !on_x }),
    }
}

fn pair_key(a: ColliderId, b: ColliderId) -> (ColliderId, ColliderId) {
    if a < b {
        (a, b)
    } else {
        (b, a)
    }
}

/// Resolves one step on a registry: every dynamic SOLID collider overlapping an interacting
/// SOLID collider is pushed out - back against its direction of motion since the previous step
/// (see the module documentation), else on the axis of least overlap; the deepest overlaps first,
/// so a body sliding over a row of tiles does not catch on their seams; a mover that moved more
/// than half its size is swept in sub-steps from where it was; two dynamic solids share the push
/// half each; static colliders never move. Then every interacting overlap of a dynamic collider
/// with a TRIGGER (or of a dynamic TRIGGER with anything) is reported. The registry's bounds are
/// updated (and remembered as the previous bounds of the next step); the moves are returned for
/// the owners to apply (velocity cancelled on the pushed axis), and every contact is appended to
/// `contacts` (each pair once).
pub fn resolve_solids(registry: &mut ColliderRegistry, contacts: &mut Vec<RawContact>) -> Vec<PushOut> {
    registry.rebuild_index();
    let mut pushes: Vec<PushOut> = Vec::new();
    let mut seen: HashSet<(ColliderId, ColliderId)> = HashSet::new();
    let dynamic = registry.index.dynamic.clone();
    let mut images: Vec<(ColliderId, Vector2)> = Vec::new();

    for &mover_id in &dynamic {
        let Some(mover) = registry.get(mover_id).copied() else { continue };
        if mover.is_static || mover.response_type != CollisionResponseType::Solid || !mover.bounds_world_px.is_valid() {
            continue;
        }
        let landed = mover.bounds_world_px;
        let motion = match registry.previous.get(&mover_id) {
            Some(p) if p.is_valid() => landed.center() - p.center(),
            _ => Vector2::ZERO,
        };
        let motion = if motion.is_finite() && motion.length() <= registry.teleport_distance_px { motion } else { Vector2::ZERO };
        let half_w = (landed.width() / 2.0).max(0.5);
        let half_h = (landed.height() / 2.0).max(0.5);
        let ratio = (motion.x.abs() / half_w).max(motion.y.abs() / half_h);
        if ratio > 1.0 {
            // SWEPT: back to where it was, then forward in sub-steps of at most half its size,
            // each axis stopping at the first solid it meets.
            registry.swept_moves += 1;
            let substeps = (ratio.ceil() as u32).clamp(2, MAX_SWEEP_SUBSTEPS);
            let per = motion / substeps as f32;
            if let Some(c) = registry.colliders.get_mut(mover_id) {
                c.bounds_world_px = landed.translated(-motion);
            }
            let (mut blocked_x, mut blocked_y) = (false, false);
            let mut cancel = (false, false);
            for _ in 0..substeps {
                let step = Vector2::new(if blocked_x { 0.0 } else { per.x }, if blocked_y { 0.0 } else { per.y });
                if step == Vector2::ZERO {
                    break;
                }
                if let Some(c) = registry.colliders.get_mut(mover_id) {
                    c.bounds_world_px = c.bounds_world_px.translated(step);
                }
                let mut sub: Vec<PushOut> = Vec::new();
                resolve_mover(registry, mover_id, step, &mut images, &mut sub, &mut seen, contacts);
                for p in sub {
                    if p.collider == mover_id {
                        if p.cancel_x && p.offset.x != 0.0 {
                            blocked_x = true;
                        }
                        if p.cancel_y && p.offset.y != 0.0 {
                            blocked_y = true;
                        }
                        cancel.0 |= p.cancel_x;
                        cancel.1 |= p.cancel_y;
                    } else {
                        add_push_out(&mut pushes, p);
                    }
                }
            }
            let end = registry.get(mover_id).map(|c| c.bounds_world_px).unwrap_or(landed);
            let offset = Vector2::new(end.min_x - landed.min_x, end.min_y - landed.min_y);
            if offset != Vector2::ZERO || cancel.0 || cancel.1 {
                add_push_out(&mut pushes, PushOut { collider: mover_id, offset, cancel_x: cancel.0, cancel_y: cancel.1 });
            }
        } else {
            resolve_mover(registry, mover_id, motion, &mut images, &mut pushes, &mut seen, contacts);
        }
    }

    // Triggers: every interacting overlap of a dynamic collider where either side is a trigger -
    // along the whole path of a fast mover (a quick body passing a coin, a quick trigger passing
    // an enemy), sampled at most half its size apart.
    for &a_id in &dynamic {
        let Some(a) = registry.get(a_id).copied() else { continue };
        if a.is_static || !a.bounds_world_px.is_valid() {
            continue;
        }
        let end = a.bounds_world_px;
        let path = match registry.previous.get(&a_id) {
            Some(p) if p.is_valid() => end.center() - p.center(),
            _ => Vector2::ZERO,
        };
        let path = if path.is_finite() && path.length() <= registry.teleport_distance_px { path } else { Vector2::ZERO };
        let ratio = (path.x.abs() / (end.width() / 2.0).max(0.5)).max(path.y.abs() / (end.height() / 2.0).max(0.5));
        let samples = if ratio > 1.0 { (ratio.ceil() as u32).clamp(2, MAX_SWEEP_SUBSTEPS) } else { 1 };
        for i in 1..=samples {
            let at = end.translated(-path * ((samples - i) as f32 / samples as f32));
            registry.overlapping_images(&at, &mut images);
            for &(b_id, _) in &images {
                if b_id == a_id {
                    continue;
                }
                let Some(b) = registry.get(b_id) else { continue };
                if (a.response_type != CollisionResponseType::Trigger && b.response_type != CollisionResponseType::Trigger)
                    || !b.bounds_world_px.is_valid()
                    || !interacts(&a, b)
                {
                    continue;
                }
                if seen.insert(pair_key(a_id, b_id)) {
                    contacts.push(RawContact { first: a_id, second: b_id, kind: ContactKind::Trigger, push: Vector2::ZERO });
                }
            }
        }
    }
    // Where every dynamic collider ended: the next step measures its motion from here.
    for &id in &dynamic {
        if let Some(c) = registry.colliders.get(id) {
            if c.bounds_world_px.is_valid() {
                registry.previous.insert(id, c.bounds_world_px);
            }
        }
    }
    pushes
}

fn add_push_out(pushes: &mut Vec<PushOut>, p: PushOut) {
    match pushes.iter_mut().find(|q| q.collider == p.collider) {
        Some(q) => {
            q.offset += p.offset;
            q.cancel_x |= p.cancel_x;
            q.cancel_y |= p.cancel_y;
        }
        None => pushes.push(p),
    }
}

/// Pushes one mover out of every interacting solid it overlaps where it is now (deepest first);
/// `motion` is how far it came since it was last clear (see [`push_axis`]).
fn resolve_mover(
    registry: &mut ColliderRegistry,
    mover_id: ColliderId,
    motion: Vector2,
    images: &mut Vec<(ColliderId, Vector2)>,
    pushes: &mut Vec<PushOut>,
    seen: &mut HashSet<(ColliderId, ColliderId)>,
    contacts: &mut Vec<RawContact>,
) {
    let Some(mover) = registry.get(mover_id).copied() else { return };
    registry.overlapping_images(&mover.bounds_world_px, images);
    // Interacting solids, deepest first.
    let mut candidates: Vec<(ColliderId, Vector2, f32)> = Vec::new();
    for &(other_id, offset) in images.iter() {
        let Some(other) = registry.get(other_id) else { continue };
        if other_id == mover_id || other.response_type != CollisionResponseType::Solid || !other.bounds_world_px.is_valid() || !interacts(&mover, other) {
            continue;
        }
        let o = mover.bounds_world_px.overlap(&other.bounds_world_px.translated(offset));
        candidates.push((other_id, offset, o.x * o.y));
    }
    candidates.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));
    for (other_id, offset, _) in candidates {
        let (Some(current), Some(other)) = (registry.get(mover_id).copied(), registry.get(other_id).copied()) else {
            continue;
        };
        let image = other.bounds_world_px.translated(offset);
        let Some((push, on_x)) = push_axis(&current.bounds_world_px, &image, motion) else { continue };
        let mover_share = if other.is_static { push } else { push * 0.5 };
        if let Some(c) = registry.colliders.get_mut(mover_id) {
            c.bounds_world_px = c.bounds_world_px.translated(mover_share);
        }
        add_push(pushes, mover_id, mover_share, on_x);
        if !other.is_static {
            let other_share = -(push * 0.5);
            if let Some(c) = registry.colliders.get_mut(other_id) {
                c.bounds_world_px = c.bounds_world_px.translated(other_share);
            }
            add_push(pushes, other_id, other_share, on_x);
        }
        if seen.insert(pair_key(mover_id, other_id)) {
            contacts.push(RawContact { first: mover_id, second: other_id, kind: ContactKind::Solid, push: mover_share });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collision::CollisionMasks;
    use crate::handle::Handle;

    fn solid(owner: u64, bounds: Aabb, is_static: bool) -> Collider {
        Collider::new(ColliderOwner::Custom(owner), bounds, 1, 1, CollisionResponseType::Solid, is_static)
    }

    #[test]
    fn interaction_needs_both_masks() {
        let a = Collider::new(ColliderOwner::Custom(1), Aabb::default(), 1, 2, CollisionResponseType::Solid, false);
        let b = Collider::new(ColliderOwner::Custom(2), Aabb::default(), 2, 1, CollisionResponseType::Solid, false);
        let c = Collider::new(ColliderOwner::Custom(3), Aabb::default(), 2, 0, CollisionResponseType::Solid, false);
        assert!(interacts(&a, &b));
        assert!(!interacts(&a, &c), "c collides with nothing");
    }

    #[test]
    fn query_filters_by_masks_and_ignore() {
        let mut r = ColliderRegistry::new();
        let a = r.register(Collider::new(ColliderOwner::Custom(1), Aabb::new(0.0, 0.0, 10.0, 10.0), 1, 2, CollisionResponseType::Solid, true));
        let b = r.register(Collider::new(ColliderOwner::Custom(2), Aabb::new(5.0, 5.0, 15.0, 15.0), 2, 1, CollisionResponseType::Trigger, false));
        let _far = r.register(Collider::new(ColliderOwner::Custom(3), Aabb::new(100.0, 100.0, 110.0, 110.0), 1, 1, CollisionResponseType::Solid, true));
        let mut out = Vec::new();
        r.query_aabb(&Aabb::new(4.0, 4.0, 6.0, 6.0), CollisionMasks::ALL, CollisionMasks::ALL, &mut out, None);
        assert_eq!(out, vec![a, b]);
        r.query_aabb(&Aabb::new(4.0, 4.0, 6.0, 6.0), 2, CollisionMasks::ALL, &mut out, None);
        assert_eq!(out, vec![b]);
        r.query_aabb(&Aabb::new(4.0, 4.0, 6.0, 6.0), CollisionMasks::ALL, 2, &mut out, None);
        assert_eq!(out, vec![a]);
        r.query_aabb(&Aabb::new(4.0, 4.0, 6.0, 6.0), CollisionMasks::ALL, CollisionMasks::ALL, &mut out, Some(a));
        assert_eq!(out, vec![b]);
        r.query_aabb(&Aabb::new(10.0, 0.0, 12.0, 4.0), CollisionMasks::ALL, CollisionMasks::ALL, &mut out, None);
        assert!(out.is_empty(), "touching edges do not overlap");
        assert_eq!(r.static_colliders().len(), 2);
        assert_eq!(r.dynamic_colliders(), vec![b]);
        assert_eq!(r.find_owner(ColliderOwner::Custom(2)), Some(b));
        assert_eq!(r.query_point(Vector2::new(7.0, 7.0), CollisionMasks::ALL, CollisionMasks::ALL), vec![a, b]);
        assert_eq!(r.query_point(Vector2::new(10.0, 7.0), CollisionMasks::ALL, CollisionMasks::ALL), vec![b]);
    }

    #[test]
    fn periodic_layer_reports_canonical_once_and_every_image() {
        let mut r = ColliderRegistry::new();
        r.set_wrap_periods(WrapPeriods { column: Some(Vector2::new(100.0, 0.0)), row: None });
        let a = r.register(solid(1, Aabb::new(95.0, 0.0, 105.0, 10.0), true));
        let mut ids = Vec::new();
        // The query straddles the seam at x = 0 / 100: the collider's image at -5..5 overlaps.
        r.query_aabb(&Aabb::new(-2.0, 0.0, 2.0, 10.0), CollisionMasks::ALL, CollisionMasks::ALL, &mut ids, None);
        assert_eq!(ids, vec![a]);
        let mut instances = Vec::new();
        r.query_instances(&Aabb::new(-10.0, 0.0, 110.0, 10.0), CollisionMasks::ALL, CollisionMasks::ALL, &mut instances, None);
        assert_eq!(instances.len(), 2, "the canonical box and its image one period to the left");
        assert!(instances.iter().any(|i| i.bounds_world_px.min_x == -5.0));
        // Far away along the wrapped axis still finds the right image.
        r.query_aabb(&Aabb::new(1000.0, 0.0, 1001.0, 10.0), CollisionMasks::ALL, CollisionMasks::ALL, &mut ids, None);
        assert_eq!(ids, vec![a]);
        // The row axis does not wrap.
        r.query_aabb(&Aabb::new(96.0, 200.0, 97.0, 201.0), CollisionMasks::ALL, CollisionMasks::ALL, &mut ids, None);
        assert!(ids.is_empty());
        assert!(!r.wrap_periods().is_none());
        assert!(WrapPeriods { column: Some(Vector2::ZERO), row: Some(Vector2::new(f32::NAN, 0.0)) }.is_none());
    }

    #[test]
    fn diagonal_periods_find_images() {
        let p = WrapPeriods { column: Some(Vector2::new(64.0, 32.0)), row: Some(Vector2::new(-64.0, 32.0)) };
        let offsets = p.candidate_offsets(Vector2::ZERO, Vector2::new(128.0, 64.0));
        assert!(offsets.contains(&Vector2::new(128.0, 64.0)));
        assert_eq!(offsets.len(), 9);
        assert_eq!(WrapPeriods::NONE.candidate_offsets(Vector2::ZERO, Vector2::new(5.0, 5.0)), vec![Vector2::ZERO]);
    }

    #[test]
    fn exact_offset_ranges() {
        let p = WrapPeriods { column: Some(Vector2::new(100.0, 0.0)), row: None };
        let content = Aabb::new(0.0, 0.0, 10.0, 10.0);
        let offsets = p.offsets_between(&content, &Aabb::new(395.0, 0.0, 405.0, 5.0), 64).unwrap();
        assert!(offsets.contains(&Vector2::new(300.0, 0.0)) && offsets.contains(&Vector2::new(400.0, 0.0)));
        assert!(offsets.iter().all(|o| (o.x / 100.0).fract() == 0.0));
        // A long collider meets a small area through many images.
        let long = Aabb::new(-1000.0, 0.0, 1000.0, 1.0);
        let many = p.offsets_between(&long, &Aabb::new(0.0, 0.0, 1.0, 1.0), 64).unwrap();
        assert!(many.len() >= 20);
        assert!(p.offsets_between(&long, &Aabb::new(0.0, 0.0, 1.0, 1.0), 5).is_none(), "over the cap");
        let both = WrapPeriods { column: Some(Vector2::new(64.0, 32.0)), row: Some(Vector2::new(-64.0, 32.0)) };
        let o = both.offsets_between(&content, &Aabb::new(128.0, 64.0, 138.0, 74.0), 64).unwrap();
        assert!(o.contains(&Vector2::new(128.0, 64.0)));
        assert_eq!(WrapPeriods::NONE.offsets_between(&content, &content, 1), Some(vec![Vector2::ZERO]));
        // A box with a NaN edge gives some offsets but no image of it ever intersects anything.
        let nan = Aabb::new(f32::NAN, 0.0, 1.0, 1.0);
        let offsets = p.offsets_between(&nan, &content, 64).unwrap_or_default();
        assert!(offsets.iter().all(|o| !nan.translated(*o).intersects(&content)));
    }

    #[test]
    fn solid_mover_is_pushed_on_the_axis_of_least_overlap() {
        let mut r = ColliderRegistry::new();
        let wall = r.register(solid(1, Aabb::new(10.0, 0.0, 20.0, 100.0), true));
        let mover = r.register(solid(2, Aabb::new(2.0, 40.0, 12.0, 50.0), false));
        let mut contacts = Vec::new();
        let pushes = resolve_solids(&mut r, &mut contacts);
        assert_eq!(pushes, vec![PushOut { collider: mover, offset: Vector2::new(-2.0, 0.0), cancel_x: true, cancel_y: false }]);
        assert_eq!(r.get(mover).unwrap().bounds_world_px, Aabb::new(0.0, 40.0, 10.0, 50.0));
        assert_eq!(r.get(wall).unwrap().bounds_world_px, Aabb::new(10.0, 0.0, 20.0, 100.0), "static never moves");
        assert_eq!(contacts.len(), 1);
        assert_eq!(contacts[0].kind, ContactKind::Solid);
        assert_eq!((contacts[0].first, contacts[0].second), (mover, wall));
        // Once resolved, a second pass finds nothing.
        let mut again = Vec::new();
        assert!(resolve_solids(&mut r, &mut again).is_empty());
        assert!(again.is_empty());
    }

    #[test]
    fn landing_on_a_row_of_tiles_does_not_catch_on_seams() {
        let mut r = ColliderRegistry::new();
        for i in 0..4 {
            let x = i as f32 * 16.0;
            r.register(solid(10 + i, Aabb::new(x, 32.0, x + 16.0, 48.0), true));
        }
        // Falling a little into the floor, straddling the seam between tiles 1 and 2.
        let mover = r.register(solid(1, Aabb::new(24.0, 18.0, 40.0, 34.0), false));
        let mut contacts = Vec::new();
        let pushes = resolve_solids(&mut r, &mut contacts);
        assert_eq!(pushes.len(), 1);
        assert_eq!(pushes[0].offset, Vector2::new(0.0, -2.0));
        assert!(pushes[0].cancel_y && !pushes[0].cancel_x);
        assert_eq!(r.get(mover).unwrap().bounds_world_px.max_y, 32.0);
        assert_eq!(contacts.len(), 1, "the second tile no longer overlaps once the first push is made");
    }

    #[test]
    fn two_dynamic_solids_share_the_push() {
        let mut r = ColliderRegistry::new();
        let a = r.register(solid(1, Aabb::new(0.0, 0.0, 10.0, 10.0), false));
        let b = r.register(solid(2, Aabb::new(8.0, 0.0, 18.0, 10.0), false));
        let mut contacts = Vec::new();
        let pushes = resolve_solids(&mut r, &mut contacts);
        assert_eq!(pushes.len(), 2);
        assert_eq!(r.get(a).unwrap().bounds_world_px.max_x, 9.0);
        assert_eq!(r.get(b).unwrap().bounds_world_px.min_x, 9.0);
        assert_eq!(contacts.len(), 1, "the pair is reported once");
    }

    #[test]
    fn triggers_report_and_never_push() {
        let mut r = ColliderRegistry::new();
        let zone = r.register(Collider::new(ColliderOwner::Custom(1), Aabb::new(0.0, 0.0, 50.0, 50.0), 1, 1, CollisionResponseType::Trigger, true));
        let mover = r.register(solid(2, Aabb::new(10.0, 10.0, 20.0, 20.0), false));
        let static_solid = r.register(solid(3, Aabb::new(40.0, 40.0, 60.0, 60.0), true));
        let mut contacts = Vec::new();
        let pushes = resolve_solids(&mut r, &mut contacts);
        assert!(pushes.is_empty());
        assert_eq!(contacts, vec![RawContact { first: mover, second: zone, kind: ContactKind::Trigger, push: Vector2::ZERO }]);
        let _ = static_solid; // static trigger vs static solid is never reported
    }

    #[test]
    fn non_interacting_and_invalid_boxes_are_left_alone() {
        let mut r = ColliderRegistry::new();
        r.register(Collider::new(ColliderOwner::Custom(1), Aabb::new(0.0, 0.0, 10.0, 10.0), 1, 1, CollisionResponseType::Solid, true));
        r.register(Collider::new(ColliderOwner::Custom(2), Aabb::new(5.0, 5.0, 15.0, 15.0), 2, 2, CollisionResponseType::Solid, false));
        r.register(solid(3, Aabb::new(f32::NAN, 0.0, 5.0, 5.0), false));
        r.register(solid(4, Aabb::new(5.0, 5.0, 1.0, 1.0), false));
        let mut contacts = Vec::new();
        assert!(resolve_solids(&mut r, &mut contacts).is_empty());
        assert!(contacts.is_empty());
    }

    fn all_answers(r: &ColliderRegistry, areas: &[Aabb]) -> Vec<(Vec<ColliderId>, Vec<ColliderInstance>, Vec<ColliderId>)> {
        areas
            .iter()
            .map(|a| {
                let mut ids = Vec::new();
                let mut inst = Vec::new();
                r.query_aabb(a, CollisionMasks::ALL, CollisionMasks::ALL, &mut ids, None);
                r.query_instances(a, CollisionMasks::ALL, CollisionMasks::ALL, &mut inst, None);
                (ids, inst, r.query_point(a.center(), CollisionMasks::ALL, CollisionMasks::ALL))
            })
            .collect()
    }

    #[test]
    fn the_index_answers_as_the_full_scan_does() {
        for periods in [WrapPeriods::NONE, WrapPeriods { column: Some(Vector2::new(640.0, 0.0)), row: Some(Vector2::new(0.0, 320.0)) }] {
            let mut r = ColliderRegistry::new();
            r.set_wrap_periods(periods);
            for i in 0..20 {
                for j in 0..10 {
                    if (i + j) % 3 != 0 {
                        let (x, y) = (i as f32 * 32.0, j as f32 * 32.0);
                        r.register(solid(i * 100 + j, Aabb::new(x, y, x + 32.0, y + 32.0), true));
                    }
                }
            }
            r.register(solid(9000, Aabb::new(-5000.0, 100.0, 5000.0, 101.0), true)); // oversized
            r.register(solid(9001, Aabb::new(10.0, 10.0, 50.0, 50.0), false));
            let areas: Vec<Aabb> = [(-40.0, -40.0), (0.0, 0.0), (300.0, 150.0), (620.0, 300.0), (-660.0, 5.0), (1290.0, 650.0), (5.0, 99.0)]
                .iter()
                .map(|&(x, y)| Aabb::new(x, y, x + 45.0, y + 37.0))
                .collect();
            let scanned = all_answers(&r, &areas);
            r.rebuild_index();
            assert_eq!(all_answers(&r, &areas), scanned, "{periods:?}");
            // A static collider moved through get_mut is found at its new place.
            let first = r.static_colliders()[0];
            r.get_mut(first).unwrap().bounds_world_px = Aabb::new(2000.0, 2000.0, 2010.0, 2010.0);
            let scanned = all_answers(&r, &areas);
            r.rebuild_index();
            assert_eq!(all_answers(&r, &areas), scanned);
            let mut ids = Vec::new();
            r.query_aabb(&Aabb::new(2001.0, 2001.0, 2002.0, 2002.0), CollisionMasks::ALL, CollisionMasks::ALL, &mut ids, None);
            assert!(ids.contains(&first));
        }
    }

    #[test]
    fn a_large_tile_map_resolves_many_movers() {
        let mut r = ColliderRegistry::new();
        for i in 0..200 {
            for j in 0..100 {
                let (x, y) = (i as f32 * 16.0, j as f32 * 16.0 + 1600.0);
                r.register(solid(1, Aabb::new(x, y, x + 16.0, y + 16.0), true));
            }
        }
        let movers: Vec<ColliderId> = (0..100).map(|k| {
            let x = k as f32 * 30.0;
            r.register(solid(2, Aabb::new(x, 1590.0, x + 12.0, 1602.0), false))
        }).collect();
        let mut contacts = Vec::new();
        for _ in 0..10 {
            for &m in &movers {
                let c = r.get_mut(m).unwrap();
                c.bounds_world_px = c.bounds_world_px.translated(Vector2::new(0.0, 2.0));
            }
            resolve_solids(&mut r, &mut contacts);
        }
        for &m in &movers {
            assert_eq!(r.get(m).unwrap().bounds_world_px.max_y, 1600.0, "every mover stands on the map");
        }
    }

    #[test]
    fn registry_state_round_trips_through_the_public_api() {
        let mut r = ColliderRegistry::new();
        r.set_wrap_periods(WrapPeriods { column: Some(Vector2::new(320.0, 0.0)), row: None });
        let a = r.register(solid(1, Aabb::new(0.0, 0.0, 1.0, 1.0), true));
        let b = r.register(solid(2, Aabb::new(2.0, 2.0, 3.0, 3.0), false));
        r.unregister(a);
        let mut copy = ColliderRegistry::new();
        copy.set_wrap_periods(r.wrap_periods());
        for (id, c) in r.iter() {
            copy.register_at(id, *c);
        }
        assert_eq!(copy.get(b), r.get(b));
        assert_eq!(copy.len(), 1);
        assert!(copy.get(Handle::from_parts(0, 0)).is_none());
        assert_eq!(copy.wrap_periods(), r.wrap_periods());
        copy.get_mut(b).unwrap().response_type = CollisionResponseType::Trigger;
        assert_eq!(copy.get(b).unwrap().response_type, CollisionResponseType::Trigger);
        copy.clear();
        assert!(copy.is_empty());
    }

    // ---- fast movers ----------------------------------------------------------------------

    fn wall_and_mover(mover_at: Aabb) -> (ColliderRegistry, ColliderId) {
        let mut reg = ColliderRegistry::new();
        reg.register(solid(1, Aabb::new(32.0, 0.0, 48.0, 64.0), true));
        let m = reg.register(solid(2, mover_at, false));
        let mut contacts = Vec::new();
        assert!(resolve_solids(&mut reg, &mut contacts).is_empty(), "the mover starts clear");
        (reg, m)
    }

    fn move_to(reg: &mut ColliderRegistry, id: ColliderId, bounds: Aabb) -> Vec<PushOut> {
        reg.get_mut(id).unwrap().bounds_world_px = bounds;
        let mut contacts = Vec::new();
        resolve_solids(reg, &mut contacts)
    }

    #[test]
    fn a_mover_that_entered_deeper_than_half_a_wall_is_pushed_back_the_way_it_came() {
        // 16 px mover at 10..26 moves 24 px right into a 16 px wall at 32..48: it went in more
        // than half way, and the nearest side is the far one.
        let (mut reg, m) = wall_and_mover(Aabb::new(10.0, 20.0, 26.0, 36.0));
        let pushes = move_to(&mut reg, m, Aabb::new(34.0, 20.0, 50.0, 36.0));
        let after = reg.get(m).unwrap().bounds_world_px;
        assert_eq!(after.max_x, 32.0, "ended at {after:?} (pushes {pushes:?})");
        assert!(pushes[0].cancel_x && !pushes[0].cancel_y);
        // The same from the right.
        let (mut reg, m) = wall_and_mover(Aabb::new(54.0, 20.0, 70.0, 36.0));
        move_to(&mut reg, m, Aabb::new(30.0, 20.0, 46.0, 36.0));
        assert_eq!(reg.get(m).unwrap().bounds_world_px.min_x, 48.0);
    }

    #[test]
    fn a_mover_that_jumped_right_over_a_wall_in_one_step_is_stopped_at_it() {
        let (mut reg, m) = wall_and_mover(Aabb::new(0.0, 20.0, 16.0, 36.0));
        // 80 px in one step (4800 px/s at 60 Hz): it would land beyond the wall.
        let pushes = move_to(&mut reg, m, Aabb::new(80.0, 20.0, 96.0, 36.0));
        let after = reg.get(m).unwrap().bounds_world_px;
        assert_eq!(after, Aabb::new(16.0, 20.0, 32.0, 36.0), "swept to the wall's face");
        assert_eq!(pushes[0].offset, Vector2::new(-64.0, 0.0));
        assert!(pushes[0].cancel_x);
        assert_eq!(reg.swept_moves(), 1);
        assert_eq!(reg.previous_bounds(m), Some(after), "the next step measures from here");
    }

    #[test]
    fn a_swept_mover_slides_on_the_free_axis() {
        // A floor at y 64..80; the mover drops 40 px and moves 40 px right in one step.
        let mut reg = ColliderRegistry::new();
        reg.register(solid(1, Aabb::new(-100.0, 64.0, 400.0, 80.0), true));
        let m = reg.register(solid(2, Aabb::new(0.0, 30.0, 16.0, 46.0), false));
        resolve_solids(&mut reg, &mut Vec::new());
        move_to(&mut reg, m, Aabb::new(40.0, 70.0, 56.0, 86.0));
        let after = reg.get(m).unwrap().bounds_world_px;
        assert_eq!(after.max_y, 64.0, "stands on the floor: {after:?}");
        assert!((after.min_x - 40.0).abs() < 1e-3, "and kept all of its sideways move: {after:?}");
    }

    #[test]
    fn a_diagonal_entry_is_pushed_out_on_the_axis_it_crossed_last() {
        let mut reg = ColliderRegistry::new();
        reg.register(solid(1, Aabb::new(32.0, 32.0, 64.0, 64.0), true));
        // From up-left, mostly falling: it was already level with the block's side, so it lands on top.
        let m = reg.register(solid(2, Aabb::new(20.0, 10.0, 36.0, 26.0), false));
        resolve_solids(&mut reg, &mut Vec::new());
        move_to(&mut reg, m, Aabb::new(24.0, 22.0, 40.0, 38.0));
        assert_eq!(reg.get(m).unwrap().bounds_world_px.max_y, 32.0);
    }

    #[test]
    fn a_teleport_and_a_forgotten_motion_are_resolved_where_they_land() {
        let (mut reg, m) = wall_and_mover(Aabb::new(-600.0, 20.0, -584.0, 36.0));
        // More than the teleport distance: resolved by least overlap (out of the near side).
        move_to(&mut reg, m, Aabb::new(44.0, 20.0, 60.0, 36.0));
        assert_eq!(reg.get(m).unwrap().bounds_world_px.min_x, 48.0);
        assert_eq!(reg.swept_moves(), 0);
        let (mut reg, m) = wall_and_mover(Aabb::new(0.0, 20.0, 16.0, 36.0));
        reg.forget_motion(m);
        assert_eq!(reg.previous_bounds(m), None);
        move_to(&mut reg, m, Aabb::new(80.0, 20.0, 96.0, 36.0));
        assert_eq!(reg.get(m).unwrap().bounds_world_px.min_x, 80.0, "placed beyond the wall on purpose");
        reg.set_teleport_distance_px(f32::NAN);
        assert_eq!(reg.teleport_distance_px(), 0.0);
        reg.set_previous_bounds(m, Some(Aabb::new(0.0, 0.0, 1.0, 1.0)));
        assert!(reg.previous_bounds(m).is_some());
    }

    #[test]
    fn a_fast_mover_reports_the_triggers_it_passed() {
        let mut reg = ColliderRegistry::new();
        let coin = reg.register(Collider::new(ColliderOwner::Custom(9), Aabb::new(40.0, 20.0, 44.0, 24.0), 1, 1, CollisionResponseType::Trigger, true));
        let m = reg.register(solid(2, Aabb::new(0.0, 16.0, 8.0, 24.0), false));
        resolve_solids(&mut reg, &mut Vec::new());
        let mut contacts = Vec::new();
        reg.get_mut(m).unwrap().bounds_world_px = Aabb::new(80.0, 16.0, 88.0, 24.0);
        resolve_solids(&mut reg, &mut contacts);
        assert!(contacts.iter().any(|c| c.second == coin && c.kind == ContactKind::Trigger), "{contacts:?}");
    }

    #[test]
    fn the_index_is_kept_up_to_date_in_place() {
        let mut reg = ColliderRegistry::new();
        let a = reg.register(solid(1, Aabb::new(0.0, 0.0, 16.0, 16.0), true));
        reg.rebuild_index();
        assert_eq!(reg.index_rebuilds(), 1);
        let b = reg.register(solid(2, Aabb::new(100.0, 0.0, 116.0, 16.0), true));
        assert!(reg.replace(a, solid(1, Aabb::new(200.0, 0.0, 216.0, 16.0), true)));
        reg.unregister(b);
        let mut found = Vec::new();
        reg.query_aabb(&Aabb::new(190.0, 0.0, 220.0, 10.0), CollisionMasks::ALL, CollisionMasks::ALL, &mut found, None);
        assert_eq!(found, vec![a]);
        reg.query_aabb(&Aabb::new(0.0, 0.0, 120.0, 10.0), CollisionMasks::ALL, CollisionMasks::ALL, &mut found, None);
        assert!(found.is_empty(), "the old place and the removed collider are gone");
        resolve_solids(&mut reg, &mut Vec::new());
        assert_eq!(reg.index_rebuilds(), 1, "no full rebuild for register / replace / unregister");
        assert!(!reg.replace(Handle::from_parts(77, 0), solid(1, Aabb::default(), true)));
    }
}
