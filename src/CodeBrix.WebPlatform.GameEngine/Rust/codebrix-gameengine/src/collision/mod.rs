//! Collisions: the collision vocabulary ([`Aabb`], [`CollisionAdjust`],
//! [`TileCollisionType`], [`CollisionResponseType`]), collision groups and profiles
//! ([`CollisionGroupRegistry`], [`CollisionProfileRegistry`], the four standard profiles), the
//! per-layer [`ColliderRegistry`] with its queries, and the automatic resolution of one step:
//! solid push-out against the direction of motion, sweeping of fast movers, and trigger reports
//! ([`CollisionContact`]).
//!
//! THE MODEL, as the .NET engine's. A collider has a GROUP (one bit) and a COLLIDES-WITH mask; two
//! colliders interact when each one's mask holds the other's group (`(a.collides_with & b.group)
//! != 0 && (b.collides_with & a.group) != 0`, the usual rule of 2D physics engines - the .NET
//! profiles are symmetric, so it gives the same pairs there). Games name groups and profiles
//! instead of writing bits. Resolution is AUTOMATIC once per fixed step, per layer, after
//! movement: a movable SOLID collider overlapping another SOLID one is pushed back out of the side
//! it came in by (its direction of motion since the previous step; the axis of least overlap
//! when it has none) and its velocity on that axis is cancelled (so it slides along walls); a
//! mover faster than half its size per step is SWEPT in sub-steps so it cannot pass through a
//! wall (see FAST MOVERS below); when
//! either side is a TRIGGER the overlap is reported and nothing moves. Unlike .NET, the contacts
//! of each step are PUBLIC: [`CollisionManager::take_contacts`] (an event queue, never a
//! callback).
//!
//! Where it lives: the collision state of the engine is a [`CollisionManager`],
//! `engine.managers.collisions`. Tiles and sprites
//! keep their own collision settings; every step the active scene's tiles become static
//! colliders ([`CollisionManager::sync_scene_tiles`]) and the sprites dynamic ones, each in its
//! layer's registry; the game may register colliders of its own
//! ([`ColliderOwner::Custom`]). The engine calls [`cycle_step`].
//!
//! FAST MOVERS (not in .NET, whose push-out has no memory of the previous step): the registry
//! keeps every dynamic collider's bounds as they were RESOLVED at the end of the previous step
//! ([`ColliderRegistry::previous_bounds`]). A solid mover is pushed back AGAINST ITS DIRECTION OF
//! MOTION (out of the side it came in by), not out of whichever side is nearest; and a mover that
//! moved more than half its own width or height in one step is SWEPT: moved from where it was in
//! sub-steps of at most half its size (at most [`MAX_SWEEP_SUBSTEPS`]), stopping at the first
//! solid it meets on each axis. What remains:
//! - a mover faster than `MAX_SWEEP_SUBSTEPS` half-sizes per step takes longer sub-steps and can
//!   still pass a wall thinner than (sub-step - its own size);
//! - a move longer than [`ColliderRegistry::teleport_distance_px`] (512 px by default), or the
//!   first step after a collider is registered or [`ColliderRegistry::forget_motion`] /
//!   [`CollisionManager::forget_motion`] is called, is a TELEPORT: resolved where it lands, by the
//!   least overlap. A game that places a sprite somewhere new on purpose (a respawn) closer than
//!   that calls `forget_motion`, or the sprite is stopped at the first wall on the way;
//! - only the mover is swept: two fast movers can still pass through each other, and a solid the
//!   game moves (a dynamic collider of its own) is not swept against movers;
//! - TRIGGERS are reported along a fast mover's straight path from its previous bounds (a quick
//!   body passing a coin is reported), sampled at most half its size apart.

mod manager;
mod profiles;
mod registry;

pub use manager::{CollisionContact, CollisionManager};
pub use profiles::{CollisionGroupRegistry, CollisionMasks, CollisionProfile, CollisionProfileNames, CollisionProfileRegistry};
pub use registry::{
    interacts, resolve_solids, Collider, ColliderInstance, ColliderOwner, ColliderRegistry, ContactKind, PushOut, RawContact,
    WrapPeriods, DEFAULT_TELEPORT_DISTANCE_PX, MAX_SWEEP_SUBSTEPS,
};

use crate::engine::{CycleContext, Managers};
use crate::math::{Rectangle, RectangleF};

/// How a tile takes part in collisions (the .NET names; written as a string in `.gts`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TileCollisionType {
    /// No collisions.
    #[default]
    None,
    /// Solid: movers are pushed out.
    Blocking,
    /// A trigger: overlaps are reported, nothing is pushed.
    Trigger,
}

impl TileCollisionType {
    /// The .NET name.
    pub fn name(self) -> &'static str {
        match self {
            TileCollisionType::None => "None",
            TileCollisionType::Blocking => "Blocking",
            TileCollisionType::Trigger => "Trigger",
        }
    }

    /// The type of a .NET name.
    pub fn from_name(name: &str) -> Option<TileCollisionType> {
        match name {
            "None" => Some(TileCollisionType::None),
            "Blocking" => Some(TileCollisionType::Blocking),
            "Trigger" => Some(TileCollisionType::Trigger),
            _ => None,
        }
    }

    /// The response of a collider of this type: `Blocking` is solid, `Trigger` a trigger, `None`
    /// takes no part (the .NET engine keeps the collider's response type in step with the tile's
    /// collision type the same way).
    pub fn response(self) -> Option<CollisionResponseType> {
        match self {
            TileCollisionType::None => None,
            TileCollisionType::Blocking => Some(CollisionResponseType::Solid),
            TileCollisionType::Trigger => Some(CollisionResponseType::Trigger),
        }
    }

    /// Every type, in the .NET order (None 0, Blocking 1, Trigger 2).
    pub const ALL: [TileCollisionType; 3] = [TileCollisionType::None, TileCollisionType::Blocking, TileCollisionType::Trigger];

    /// The type of a .NET enum number (0, 1, 2).
    pub fn from_number(number: i64) -> Option<TileCollisionType> {
        match number {
            0 => Some(TileCollisionType::None),
            1 => Some(TileCollisionType::Blocking),
            2 => Some(TileCollisionType::Trigger),
            _ => None,
        }
    }
}

/// How a collider responds (the .NET `CollisionResponseType`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CollisionResponseType {
    /// Pushed out of what it hits.
    #[default]
    Solid,
    /// Overlaps are reported only.
    Trigger,
}

impl CollisionResponseType {
    /// The .NET name.
    pub fn name(self) -> &'static str {
        match self {
            CollisionResponseType::Solid => "Solid",
            CollisionResponseType::Trigger => "Trigger",
        }
    }

    /// The type of a .NET name.
    pub fn from_name(name: &str) -> Option<CollisionResponseType> {
        match name {
            "Solid" => Some(CollisionResponseType::Solid),
            "Trigger" => Some(CollisionResponseType::Trigger),
            _ => None,
        }
    }
}

/// Pixel INSETS of a collision box, each on its own edge (positive shrinks the box), as .NET's
/// `CollisionAdjust(top, bottom, left, right)`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct CollisionAdjust {
    /// The inset of the top edge.
    pub top: i32,
    /// The inset of the bottom edge.
    pub bottom: i32,
    /// The inset of the left edge.
    pub left: i32,
    /// The inset of the right edge.
    pub right: i32,
}

impl CollisionAdjust {
    /// No insets.
    pub const NONE: CollisionAdjust = CollisionAdjust { top: 0, bottom: 0, left: 0, right: 0 };

    /// Insets in the .NET argument order (top, bottom, left, right).
    pub const fn new(top: i32, bottom: i32, left: i32, right: i32) -> CollisionAdjust {
        CollisionAdjust { top, bottom, left, right }
    }

    /// The rectangle with the insets applied (a width or height below 0 becomes 0).
    pub fn apply_to(self, rect: Rectangle) -> Rectangle {
        // In 64 bits, held to the i32 range: insets may come from a file.
        let c = |v: i64| v.clamp(i32::MIN as i64, i32::MAX as i64) as i32;
        let x = c(rect.x as i64 + self.left as i64);
        let y = c(rect.y as i64 + self.top as i64);
        let width = c(rect.width as i64 - self.left as i64 - self.right as i64).max(0);
        let height = c(rect.height as i64 - self.top as i64 - self.bottom as i64).max(0);
        Rectangle::new(x, y, width, height)
    }

    /// The same for an `f32` rectangle.
    pub fn apply_to_f(self, rect: RectangleF) -> RectangleF {
        let x = rect.x + self.left as f32;
        let y = rect.y + self.top as f32;
        let width = (rect.width - (self.left + self.right) as f32).max(0.0);
        let height = (rect.height - (self.top + self.bottom) as f32).max(0.0);
        RectangleF::new(x, y, width, height)
    }
}

/// An axis-aligned box in world pixels, by its min and max corners (the .NET `Aabb`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Aabb {
    /// The left edge.
    pub min_x: f32,
    /// The top edge.
    pub min_y: f32,
    /// The right edge.
    pub max_x: f32,
    /// The bottom edge.
    pub max_y: f32,
}

impl Aabb {
    /// A box from its edges (in the .NET argument order).
    pub const fn new(min_x: f32, min_y: f32, max_x: f32, max_y: f32) -> Aabb {
        Aabb { min_x, min_y, max_x, max_y }
    }

    /// The box of a rectangle.
    pub fn from_rectangle(rect: RectangleF) -> Aabb {
        Aabb::new(rect.left(), rect.top(), rect.right(), rect.bottom())
    }

    /// Whether the boxes overlap (touching edges do not count).
    pub fn intersects(&self, other: &Aabb) -> bool {
        self.min_x < other.max_x && other.min_x < self.max_x && self.min_y < other.max_y && other.min_y < self.max_y
    }

    /// The centre.
    pub fn center(&self) -> crate::math::Vector2 {
        crate::math::Vector2::new((self.min_x + self.max_x) / 2.0, (self.min_y + self.max_y) / 2.0)
    }

    /// The box as a rectangle.
    pub fn to_rectangle(&self) -> RectangleF {
        RectangleF::from_ltrb(self.min_x, self.min_y, self.max_x, self.max_y)
    }

    /// The box of a whole-pixel rectangle (the .NET `FromRectangle(Rectangle)`).
    pub fn from_rectangle_i(rect: Rectangle) -> Aabb {
        Aabb::from_rectangle(rect.to_rectangle_f())
    }

    /// The width (0 for an inverted box).
    pub fn width(&self) -> f32 {
        (self.max_x - self.min_x).max(0.0)
    }

    /// The height (0 for an inverted box).
    pub fn height(&self) -> f32 {
        (self.max_y - self.min_y).max(0.0)
    }

    /// Whether every edge is a finite number and the box is not inverted (zero size is valid).
    pub fn is_valid(&self) -> bool {
        [self.min_x, self.min_y, self.max_x, self.max_y].iter().all(|v| v.is_finite())
            && self.min_x <= self.max_x
            && self.min_y <= self.max_y
    }

    /// The box moved by an offset. Not in .NET.
    pub fn translated(&self, by: crate::math::Vector2) -> Aabb {
        Aabb::new(self.min_x + by.x, self.min_y + by.y, self.max_x + by.x, self.max_y + by.y)
    }

    /// How far the boxes overlap on each axis (both > 0 only when they intersect). Not in .NET.
    pub fn overlap(&self, other: &Aabb) -> crate::math::Vector2 {
        crate::math::Vector2::new(
            self.max_x.min(other.max_x) - self.min_x.max(other.min_x),
            self.max_y.min(other.max_y) - self.min_y.max(other.min_y),
        )
    }

    /// The smallest box holding both. Not in .NET.
    pub fn union(&self, other: &Aabb) -> Aabb {
        Aabb::new(self.min_x.min(other.min_x), self.min_y.min(other.min_y), self.max_x.max(other.max_x), self.max_y.max(other.max_y))
    }
}

/// Resolves collisions for one step (the engine calls it once per fixed step,
/// after movement): the active scene's tile colliders and every sprite's collider are brought up
/// to date in their layers' registries, solid
/// overlaps are pushed out and every interacting overlap is reported as a contact (see
/// [`CollisionManager::take_contacts`]). Nothing happens while the manager is switched off
/// ([`CollisionManager::enabled`]).
pub fn cycle_step(m: &mut Managers, ctx: &CycleContext) {
    let _ = ctx;
    if m.collisions.enabled {
        m.sprites.sync_layer_grids(&m.scenes);
        m.collisions.sync_scene_tiles(&m.scenes, &m.tilesheets);
    }
    m.sprites.resolve_collisions(&m.tilesheets, &mut m.collisions);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adjust_insets_each_edge() {
        let r = CollisionAdjust::new(1, 2, 3, 4).apply_to(Rectangle::new(0, 0, 32, 32));
        assert_eq!(r, Rectangle::new(3, 1, 25, 29));
        assert_eq!(CollisionAdjust::new(20, 20, 0, 0).apply_to(Rectangle::new(0, 0, 32, 32)).height, 0);
        assert_eq!(CollisionAdjust::NONE.apply_to_f(RectangleF::new(1.0, 1.0, 2.0, 2.0)), RectangleF::new(1.0, 1.0, 2.0, 2.0));
    }

    #[test]
    fn aabb_overlap_and_names() {
        let a = Aabb::new(0.0, 0.0, 10.0, 10.0);
        assert!(a.intersects(&Aabb::new(5.0, 5.0, 15.0, 15.0)));
        assert!(!a.intersects(&Aabb::new(10.0, 0.0, 20.0, 10.0)));
        assert_eq!(Aabb::from_rectangle(a.to_rectangle()), a);
        assert_eq!(a.center(), crate::math::Vector2::new(5.0, 5.0));
        for t in [TileCollisionType::None, TileCollisionType::Blocking, TileCollisionType::Trigger] {
            assert_eq!(TileCollisionType::from_name(t.name()), Some(t));
        }
        assert_eq!(TileCollisionType::from_name("Solid"), None);
    }

    #[test]
    fn aabb_extras_and_response_mapping() {
        let a = Aabb::new(0.0, 0.0, 10.0, 4.0);
        assert_eq!((a.width(), a.height()), (10.0, 4.0));
        assert_eq!(Aabb::new(5.0, 5.0, 1.0, 1.0).width(), 0.0);
        assert!(a.is_valid());
        assert!(!Aabb::new(5.0, 0.0, 1.0, 1.0).is_valid());
        assert!(!Aabb::new(f32::NAN, 0.0, 1.0, 1.0).is_valid());
        assert_eq!(a.translated(crate::math::Vector2::new(1.0, 2.0)), Aabb::new(1.0, 2.0, 11.0, 6.0));
        assert_eq!(a.overlap(&Aabb::new(8.0, 1.0, 20.0, 2.0)), crate::math::Vector2::new(2.0, 1.0));
        assert_eq!(a.union(&Aabb::new(-1.0, 2.0, 3.0, 9.0)), Aabb::new(-1.0, 0.0, 10.0, 9.0));
        assert_eq!(Aabb::from_rectangle_i(Rectangle::new(1, 2, 3, 4)), Aabb::new(1.0, 2.0, 4.0, 6.0));
        assert_eq!(TileCollisionType::None.response(), None);
        assert_eq!(TileCollisionType::Blocking.response(), Some(CollisionResponseType::Solid));
        assert_eq!(TileCollisionType::Trigger.response(), Some(CollisionResponseType::Trigger));
        for (i, t) in TileCollisionType::ALL.iter().enumerate() {
            assert_eq!(TileCollisionType::from_number(i as i64), Some(*t));
        }
        assert_eq!(TileCollisionType::from_number(3), None);
        for r in [CollisionResponseType::Solid, CollisionResponseType::Trigger] {
            assert_eq!(CollisionResponseType::from_name(r.name()), Some(r));
        }
        assert_eq!(CollisionResponseType::from_name("Blocking"), None);
    }
}
