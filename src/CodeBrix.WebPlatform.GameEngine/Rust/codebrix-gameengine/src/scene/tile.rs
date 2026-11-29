//! [`SceneLayerTile`]: one cell of a scene layer.

use crate::collision::{CollisionAdjust, TileCollisionType};
use crate::ids::{AnimatorId, FrameRef};
use crate::math::Color;

/// One cell of a scene layer (the .NET `SceneLayerTile`). Cells are made with the layer; placing
/// a tilesheet frame on one draws it. A plain value: every field is `pub`, readable and
/// settable.
///
/// Not carried here, unlike .NET: a value bag per tile (keep per-tile game data in the layer's
/// or the game's own tables, keyed by the cell).
#[derive(Clone, Debug, PartialEq)]
pub struct SceneLayerTile {
    /// The tilesheet frame drawn in the cell (the .NET `CurrentFrame`), or `None` for an empty
    /// cell.
    pub frame: Option<FrameRef>,
    /// Whether the tile is drawn (default true).
    pub visible: bool,
    /// Whether the tile takes part in collisions at all (default true; it collides only when its
    /// collision type is not `None` as well).
    pub collisions_enabled: bool,
    /// How the tile collides (default `None`).
    pub collision_type: TileCollisionType,
    /// Take the collision type from the frame's tilesheet data instead (the .NET
    /// `CollisionTypeByFrame`; resolved by the collision system).
    pub collision_type_by_frame: bool,
    /// The insets of the tile's collision box inside its cell's bounding box.
    pub collision_adjust: CollisionAdjust,
    /// Take the insets from the frame's tilesheet data instead (the .NET
    /// `AdjustCollisionAreaByFrame`; resolved by the collision system).
    pub collision_adjust_by_frame: bool,
    /// The tile's collision profile, or `None` for the layer's
    /// [`default_tile_collision_profile`](crate::scene::SceneLayer::default_tile_collision_profile)
    /// ("World").
    pub collision_profile_name: Option<String>,
    /// The animator that changes this tile's frame over time (the animation module's), if any.
    pub animator: Option<AnimatorId>,
    /// Clockwise degrees about the cell's centre (default 0).
    pub rotation: f32,
    /// A colour the art is multiplied by (default white: unchanged).
    pub tint: Color,
    /// 0..1, multiplied into the art (default 1). Not in .NET.
    pub alpha: f32,
    /// Whether the layer's fog colour is drawn over the cell (the .NET `EnableFog`; default
    /// false).
    pub fog: bool,
}

impl Default for SceneLayerTile {
    fn default() -> Self {
        SceneLayerTile {
            frame: None,
            visible: true,
            collisions_enabled: true,
            collision_type: TileCollisionType::None,
            collision_type_by_frame: false,
            collision_adjust: CollisionAdjust::NONE,
            collision_adjust_by_frame: false,
            collision_profile_name: None,
            animator: None,
            rotation: 0.0,
            tint: Color::WHITE,
            alpha: 1.0,
            fog: false,
        }
    }
}

impl SceneLayerTile {
    /// An empty, visible tile (the default).
    pub fn new() -> SceneLayerTile {
        SceneLayerTile::default()
    }

    /// A tile showing a frame.
    pub fn with_frame(frame: FrameRef) -> SceneLayerTile {
        SceneLayerTile { frame: Some(frame), ..SceneLayerTile::default() }
    }

    /// Whether the tile has a frame (the .NET `CurrentFrame != null`).
    pub fn has_frame(&self) -> bool {
        self.frame.is_some()
    }

    /// Whether the tile collides: collisions enabled and a type other than `None` (or a type
    /// taken from the frame).
    pub fn collides(&self) -> bool {
        self.collisions_enabled && (self.collision_type != TileCollisionType::None || self.collision_type_by_frame)
    }

    /// Sets the tile's own collision profile (the .NET `SetCollisionProfile(name)`); an empty
    /// name goes back to the layer's default.
    pub fn set_collision_profile(&mut self, name: &str) {
        self.collision_profile_name = if name.is_empty() { None } else { Some(name.to_string()) };
    }

    /// The tile's profile, or `layer_default` when it has none of its own.
    pub fn effective_collision_profile<'a>(&'a self, layer_default: &'a str) -> &'a str {
        self.collision_profile_name.as_deref().unwrap_or(layer_default)
    }

    /// Empties the cell: no frame, no animator, everything else back to the defaults.
    pub fn clear(&mut self) {
        *self = SceneLayerTile::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handle::Handle;

    fn frame() -> FrameRef {
        FrameRef { tilesheet: Handle::from_parts(1, 0), region: 2, x: 3, y: 4 }
    }

    #[test]
    fn defaults_match_the_documented_ones() {
        let t = SceneLayerTile::new();
        assert!(t.visible && t.collisions_enabled && !t.fog);
        assert!(!t.has_frame());
        assert!(!t.collides());
        assert_eq!(t.tint, Color::WHITE);
        assert_eq!(t.alpha, 1.0);
        assert_eq!(t.effective_collision_profile("World"), "World");
    }

    #[test]
    fn collides_needs_a_type_and_enabled() {
        let mut t = SceneLayerTile::with_frame(frame());
        t.collision_type = TileCollisionType::Blocking;
        assert!(t.collides());
        t.collisions_enabled = false;
        assert!(!t.collides());
        t.collisions_enabled = true;
        t.collision_type = TileCollisionType::None;
        t.collision_type_by_frame = true;
        assert!(t.collides());
    }

    #[test]
    fn profiles_and_clear() {
        let mut t = SceneLayerTile::with_frame(frame());
        t.set_collision_profile("Ladder");
        assert_eq!(t.effective_collision_profile("World"), "Ladder");
        t.set_collision_profile("");
        assert_eq!(t.collision_profile_name, None);
        t.rotation = 90.0;
        t.clear();
        assert_eq!(t, SceneLayerTile::default());
    }

    #[test]
    fn state_round_trips_through_the_public_fields() {
        let original = SceneLayerTile {
            frame: Some(frame()),
            visible: false,
            collisions_enabled: false,
            collision_type: TileCollisionType::Trigger,
            collision_type_by_frame: true,
            collision_adjust: CollisionAdjust::new(1, 2, 3, 4),
            collision_adjust_by_frame: true,
            collision_profile_name: Some("Water".into()),
            animator: Some(Handle::from_parts(9, 1)),
            rotation: 45.0,
            tint: Color::RED,
            alpha: 0.5,
            fog: true,
        };
        let mut copy = SceneLayerTile::new();
        copy.frame = original.frame;
        copy.visible = original.visible;
        copy.collisions_enabled = original.collisions_enabled;
        copy.collision_type = original.collision_type;
        copy.collision_type_by_frame = original.collision_type_by_frame;
        copy.collision_adjust = original.collision_adjust;
        copy.collision_adjust_by_frame = original.collision_adjust_by_frame;
        copy.collision_profile_name = original.collision_profile_name.clone();
        copy.animator = original.animator;
        copy.rotation = original.rotation;
        copy.tint = original.tint;
        copy.alpha = original.alpha;
        copy.fog = original.fog;
        assert_eq!(copy, original);
    }
}
