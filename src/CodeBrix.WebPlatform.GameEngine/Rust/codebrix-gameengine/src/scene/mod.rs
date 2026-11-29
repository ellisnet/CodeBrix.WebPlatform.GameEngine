//! Scenes, layers and tiles: [`SceneManager`], [`Scene`], [`SceneLayer`], [`SceneLayerTile`],
//! pixel layers, the seven coordinate systems ([`coordinates`]), wrapping and parallax
//! ([`wrapping`]), and scene rendering into draw lists ([`render`]).
//!
//! THE SCENE GRAPH, as the .NET engine's: `Scene -> SceneLayer (a 2D tile grid) ->
//! SceneLayerTile`. The engine owns a [`SceneManager`] (`engine.managers.scenes`); ONE scene is
//! ACTIVE and is the one drawn through the views:
//!
//! ```
//! use codebrix_gameengine::scene::{CoordinateSystemType, SceneManager};
//!
//! let mut scenes = SceneManager::default();
//! let scene = scenes.create_scene(); // the first scene becomes the active one
//! let layer = scenes.scene_mut(scene).unwrap().add_layer(8, 8, 64.0, 64.0, 0, 1.0, CoordinateSystemType::Orthogonal);
//! let tile = scenes.layer_mut(layer).unwrap().tile_mut(0, 0).unwrap();
//! tile.visible = true; // and `tile.frame = Some(sheet_frame)` places a picture
//! ```
//!
//! LAYER IDS are unique in the whole program (not only within their scene), so sprites,
//! particles and lights name a layer by its [`LayerId`] alone; [`SceneManager::layer`] finds it
//! in any scene.
//!
//! Differences from .NET: no global scene list and no `Dispose` (the manager owns the scenes;
//! removing one drops it); no dirty-region refresh flags (every frame is drawn whole); scenes are
//! drawn by [`render::render_world`] through the engine's views instead of being bound to a host.

pub mod coordinates;
pub mod layer;
pub mod render;
pub mod tile;
pub mod wrapping;

pub use coordinates::{CardinalDirection, CellRange, CoordinateSystemType};
pub use layer::{LayerDebugStyle, LayerOptions, SceneLayer, TileArtFit, DEFAULT_FOG_COLOR, DEFAULT_TILE_COLLISION_PROFILE, MAX_LAYER_CELLS, MAX_TILE_CHANGE_LOG};
pub use tile::SceneLayerTile;
pub use wrapping::WrapPeriods;

use crate::error::EngineError;
use crate::handle::HandleArena;
use crate::ids::{LayerId, SceneId, SceneMarker};
use crate::math::RectangleF;
use crate::value_bag::TypedValueBag;

/// One scene: an ordered set of layers (the .NET `Scene`). Layers keep the order they were added
/// in (the "insertion order" the camera's wrap topology uses); [`layers_by_z`](Self::layers_by_z)
/// gives drawing order.
#[derive(Clone, Debug, Default)]
pub struct Scene {
    name: Option<String>,
    layers: Vec<SceneLayer>,
    value_bag: TypedValueBag,
}

impl Scene {
    /// An empty scene.
    pub fn new() -> Scene {
        Scene::default()
    }

    /// The game's name for the scene, if any. Not in .NET.
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// Names the scene (or clears the name).
    pub fn set_name(&mut self, name: Option<&str>) {
        self.name = name.map(str::to_string);
    }

    /// Adds a tile layer of `columns x rows` empty tiles (the .NET `AddLayer`, every argument
    /// written out) and gives its id. A tile size that is not a finite number above zero is
    /// replaced by 32.
    #[allow(clippy::too_many_arguments)]
    pub fn add_layer(
        &mut self,
        columns: u32,
        rows: u32,
        tile_width: f32,
        tile_height: f32,
        z_order: i32,
        parallax: f32,
        coordinate_system: CoordinateSystemType,
    ) -> LayerId {
        self.add_layer_with(columns, rows, LayerOptions { tile_width, tile_height, z_order, parallax, coordinate_system })
    }

    /// Adds a tile layer, or refuses (nothing added) a grid of more than
    /// [`MAX_LAYER_CELLS`] cells - for sizes that come from level data. Not in .NET.
    pub fn try_add_layer(&mut self, columns: u32, rows: u32, options: LayerOptions) -> Result<LayerId, EngineError> {
        let layer = SceneLayer::try_new(columns, rows, options)?;
        let id = layer.id();
        self.layers.push(layer);
        Ok(id)
    }

    /// Adds a tile layer with the .NET defaults in `options` (32 x 32, z 0, parallax 1,
    /// orthogonal). A grid of more than [`MAX_LAYER_CELLS`] cells is made with no cells and the
    /// refusal logged (see [`try_add_layer`](Self::try_add_layer)).
    pub fn add_layer_with(&mut self, columns: u32, rows: u32, options: LayerOptions) -> LayerId {
        let layer = SceneLayer::new(columns, rows, options);
        let id = layer.id();
        self.layers.push(layer);
        id
    }

    /// Adds a PIXEL LAYER of `width_px x height_px` world pixels (the .NET `AddPixelLayer`).
    pub fn add_pixel_layer(&mut self, width_px: f32, height_px: f32, z_order: i32, parallax: f32) -> LayerId {
        let layer = SceneLayer::new_pixel(width_px, height_px, z_order, parallax);
        let id = layer.id();
        self.layers.push(layer);
        id
    }

    /// Adds a layer built elsewhere (the .NET `AddLayer(SceneLayer)`), keeping its id. A layer
    /// with an id already in this scene is refused.
    pub fn insert_layer(&mut self, layer: SceneLayer) -> Result<LayerId, EngineError> {
        if self.layer(layer.id()).is_some() {
            return Err(EngineError::invalid(format!("The scene already has a layer with id {:?}.", layer.id())));
        }
        let id = layer.id();
        self.layers.push(layer);
        Ok(id)
    }

    /// Removes a layer and gives it back.
    pub fn remove_layer(&mut self, id: LayerId) -> Option<SceneLayer> {
        let i = self.layers.iter().position(|l| l.id() == id)?;
        Some(self.layers.remove(i))
    }

    /// Removes every layer (the .NET `RemoveAllLayers`).
    pub fn remove_all_layers(&mut self) {
        self.layers.clear();
    }

    /// A layer of this scene.
    pub fn layer(&self, id: LayerId) -> Option<&SceneLayer> {
        self.layers.iter().find(|l| l.id() == id)
    }

    /// A layer of this scene, to change.
    pub fn layer_mut(&mut self, id: LayerId) -> Option<&mut SceneLayer> {
        self.layers.iter_mut().find(|l| l.id() == id)
    }

    /// The layer at a position in insertion order (the .NET `scene[index]`).
    pub fn layer_at(&self, index: usize) -> Option<&SceneLayer> {
        self.layers.get(index)
    }

    /// The layer at a position in insertion order, to change.
    pub fn layer_at_mut(&mut self, index: usize) -> Option<&mut SceneLayer> {
        self.layers.get_mut(index)
    }

    /// The first layer with a name. Not in .NET.
    pub fn layer_named(&self, name: &str) -> Option<&SceneLayer> {
        self.layers.iter().find(|l| l.name() == Some(name))
    }

    /// The layers in insertion order (the .NET `SceneLayers`).
    pub fn layers(&self) -> &[SceneLayer] {
        &self.layers
    }

    /// The layers in insertion order, to change.
    pub fn layers_mut(&mut self) -> impl Iterator<Item = &mut SceneLayer> + '_ {
        self.layers.iter_mut()
    }

    /// The layer ids in insertion order.
    pub fn layer_ids(&self) -> Vec<LayerId> {
        self.layers.iter().map(|l| l.id()).collect()
    }

    /// The layers in DRAWING order: by z order, lower first; equal z keeps insertion order.
    pub fn layers_by_z(&self) -> Vec<&SceneLayer> {
        let mut v: Vec<&SceneLayer> = self.layers.iter().collect();
        v.sort_by_key(|l| l.z_order());
        v
    }

    /// The number of layers.
    pub fn layer_count(&self) -> usize {
        self.layers.len()
    }

    /// Moves a layer to a position in insertion order (clamped to the end). False when the layer
    /// is not in the scene. Not in .NET.
    pub fn move_layer(&mut self, id: LayerId, index: usize) -> bool {
        match self.layers.iter().position(|l| l.id() == id) {
            Some(i) => {
                let layer = self.layers.remove(i);
                let at = index.min(self.layers.len());
                self.layers.insert(at, layer);
                true
            }
            None => false,
        }
    }

    /// The world bounds of the whole scene: the union of every layer's bounds (the .NET
    /// `GetWorldBoundsPx`; hand it to a camera to keep it inside the world). Empty when no layer
    /// has cells.
    pub fn world_bounds_px(&self) -> RectangleF {
        self.layers.iter().fold(RectangleF::default(), |acc, l| acc.union(l.layer_bounds_world_px()))
    }

    /// The scene's value bag (the game's own per-scene data).
    pub fn value_bag(&self) -> &TypedValueBag {
        &self.value_bag
    }

    /// The scene's value bag, to change.
    pub fn value_bag_mut(&mut self) -> &mut TypedValueBag {
        &mut self.value_bag
    }
}

/// The scenes of the engine (`engine.managers.scenes`): every scene by its [`SceneId`], and the
/// ACTIVE one (drawn through the views, and the one the cameras' wrap topology comes from).
#[derive(Debug, Default)]
pub struct SceneManager {
    scenes: HandleArena<Scene, SceneMarker>,
    order: Vec<SceneId>,
    active: Option<SceneId>,
}

impl SceneManager {
    /// No scenes.
    pub fn new() -> SceneManager {
        SceneManager::default()
    }

    /// Makes an empty scene. When no scene is active, it becomes the active one (not in .NET,
    /// where a scene is bound to a host).
    pub fn create_scene(&mut self) -> SceneId {
        self.add_scene(Scene::new())
    }

    /// Adds a scene built elsewhere (same activation rule as [`create_scene`](Self::create_scene)).
    pub fn add_scene(&mut self, scene: Scene) -> SceneId {
        let id = self.scenes.insert(scene);
        self.order.push(id);
        if self.active.is_none() {
            self.active = Some(id);
        }
        id
    }

    /// Puts a scene back under a known id (for a developer's own save); replaces any scene with
    /// that id and gives the old one back. It does not change the active scene.
    pub fn insert_scene_at(&mut self, id: SceneId, scene: Scene) -> Option<Scene> {
        let old = self.scenes.insert_at(id, scene);
        if !self.order.contains(&id) {
            self.order.push(id);
        }
        old
    }

    /// A scene.
    pub fn scene(&self, id: SceneId) -> Option<&Scene> {
        self.scenes.get(id)
    }

    /// A scene, to change.
    pub fn scene_mut(&mut self, id: SceneId) -> Option<&mut Scene> {
        self.scenes.get_mut(id)
    }

    /// Removes a scene (and stops it being active) and gives it back.
    pub fn remove_scene(&mut self, id: SceneId) -> Option<Scene> {
        let scene = self.scenes.remove(id)?;
        self.order.retain(|s| *s != id);
        if self.active == Some(id) {
            self.active = None;
        }
        Some(scene)
    }

    /// Removes every scene.
    pub fn clear(&mut self) {
        self.scenes.clear();
        self.order.clear();
        self.active = None;
    }

    /// The scene ids in the order the scenes were added.
    pub fn scene_ids(&self) -> Vec<SceneId> {
        self.order.clone()
    }

    /// The number of scenes.
    pub fn len(&self) -> usize {
        self.scenes.len()
    }

    /// Whether there are no scenes.
    pub fn is_empty(&self) -> bool {
        self.scenes.is_empty()
    }

    /// The active scene's id.
    pub fn active_scene(&self) -> Option<SceneId> {
        self.active
    }

    /// Makes a scene the active one (or none). An unknown id is refused.
    pub fn set_active_scene(&mut self, id: Option<SceneId>) -> Result<(), EngineError> {
        if let Some(id) = id {
            if !self.scenes.contains(id) {
                return Err(EngineError::not_found(format!("There is no scene {id:?}.")));
            }
        }
        self.active = id;
        Ok(())
    }

    /// The active scene.
    pub fn active(&self) -> Option<&Scene> {
        self.active.and_then(|id| self.scenes.get(id))
    }

    /// The active scene, to change.
    pub fn active_mut(&mut self) -> Option<&mut Scene> {
        match self.active {
            Some(id) => self.scenes.get_mut(id),
            None => None,
        }
    }

    /// The scene that holds a layer.
    pub fn scene_of_layer(&self, layer: LayerId) -> Option<SceneId> {
        self.order.iter().copied().find(|s| self.scenes.get(*s).is_some_and(|sc| sc.layer(layer).is_some()))
    }

    /// A layer of any scene (layer ids are unique in the program).
    pub fn layer(&self, layer: LayerId) -> Option<&SceneLayer> {
        self.order.iter().find_map(|s| self.scenes.get(*s).and_then(|sc| sc.layer(layer)))
    }

    /// A layer of any scene, to change.
    pub fn layer_mut(&mut self, layer: LayerId) -> Option<&mut SceneLayer> {
        let scene = self.scene_of_layer(layer)?;
        self.scenes.get_mut(scene).and_then(|sc| sc.layer_mut(layer))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handle::Handle;
    use crate::math::Vector2;

    #[test]
    fn the_first_scene_becomes_active() {
        let mut m = SceneManager::new();
        assert!(m.active().is_none());
        let a = m.create_scene();
        let b = m.create_scene();
        assert_eq!(m.active_scene(), Some(a));
        m.set_active_scene(Some(b)).unwrap();
        assert_eq!(m.active_scene(), Some(b));
        assert!(m.set_active_scene(Some(Handle::from_parts(99, 0))).is_err());
        assert_eq!(m.active_scene(), Some(b));
        m.remove_scene(b).unwrap();
        assert_eq!(m.active_scene(), None);
        assert_eq!(m.scene_ids(), vec![a]);
        assert!(m.remove_scene(b).is_none());
        m.set_active_scene(None).unwrap();
        m.clear();
        assert!(m.is_empty());
    }

    #[test]
    fn layers_by_z_keep_insertion_order_on_ties() {
        let mut s = Scene::new();
        let a = s.add_layer(1, 1, 32.0, 32.0, 5, 1.0, CoordinateSystemType::Orthogonal);
        let b = s.add_layer_with(1, 1, LayerOptions::default());
        let c = s.add_pixel_layer(100.0, 100.0, 5, 1.0);
        let d = s.add_layer(1, 1, 32.0, 32.0, -1, 1.0, CoordinateSystemType::Orthogonal);
        let order: Vec<LayerId> = s.layers_by_z().iter().map(|l| l.id()).collect();
        assert_eq!(order, vec![d, b, a, c]);
        assert_eq!(s.layer_ids(), vec![a, b, c, d]);
        assert_eq!(s.layer_at(2).unwrap().id(), c);
        assert!(s.move_layer(d, 0));
        assert_eq!(s.layer_ids(), vec![d, a, b, c]);
        assert!(s.move_layer(d, 100));
        assert_eq!(s.layer_ids(), vec![a, b, c, d]);
        let removed = s.remove_layer(b).unwrap();
        assert_eq!(removed.id(), b);
        assert!(s.layer(b).is_none());
        assert!(!s.move_layer(b, 0));
        assert!(s.insert_layer(removed.clone()).is_ok());
        assert!(s.insert_layer(removed).is_err());
        s.remove_all_layers();
        assert_eq!(s.layer_count(), 0);
    }

    #[test]
    fn layers_are_found_in_any_scene() {
        let mut m = SceneManager::new();
        let a = m.create_scene();
        let b = m.create_scene();
        let la = m.scene_mut(a).unwrap().add_layer_with(2, 2, LayerOptions::default());
        let lb = m.scene_mut(b).unwrap().add_layer_with(3, 3, LayerOptions::default());
        assert_ne!(la, lb);
        assert_eq!(m.scene_of_layer(lb), Some(b));
        assert_eq!(m.layer(lb).unwrap().columns(), 3);
        m.layer_mut(la).unwrap().set_z_order(9);
        assert_eq!(m.scene(a).unwrap().layer(la).unwrap().z_order(), 9);
        assert!(m.layer(Handle::from_parts(u32::MAX, 7)).is_none());
        m.active_mut().unwrap().set_name(Some("first"));
        assert_eq!(m.active().unwrap().name(), Some("first"));
        let mut named = SceneLayer::new(1, 1, LayerOptions::default());
        named.set_name(Some("hud"));
        let id = m.scene_mut(a).unwrap().insert_layer(named).unwrap();
        assert_eq!(m.scene(a).unwrap().layer_named("hud").unwrap().id(), id);
    }

    #[test]
    fn world_bounds_are_the_union_of_layers() {
        let mut s = Scene::new();
        assert!(s.world_bounds_px().is_empty());
        let a = s.add_layer(10, 5, 64.0, 64.0, 0, 1.0, CoordinateSystemType::Orthogonal);
        s.add_pixel_layer(100.0, 1000.0, 0, 1.0);
        s.layer_mut(a).unwrap().set_origin_px(Vector2::new(-100.0, 0.0));
        assert_eq!(s.world_bounds_px(), RectangleF::from_ltrb(-100.0, 0.0, 540.0, 1000.0));
    }

    #[test]
    fn state_round_trips_through_the_public_api() {
        let mut m = SceneManager::new();
        let s1 = m.create_scene();
        let s2 = m.create_scene();
        m.scene_mut(s1).unwrap().set_name(Some("one"));
        let l1 = m.scene_mut(s1).unwrap().add_layer(3, 2, 16.0, 16.0, 2, 0.5, CoordinateSystemType::HexAxialPointedTop);
        m.scene_mut(s2).unwrap().add_pixel_layer(320.0, 200.0, 0, 1.0);
        m.set_active_scene(Some(s2)).unwrap();

        // Read everything, build a fresh manager, set everything.
        let mut copy = SceneManager::new();
        for id in m.scene_ids() {
            let src = m.scene(id).unwrap();
            let mut scene = Scene::new();
            scene.set_name(src.name());
            for layer in src.layers() {
                scene.insert_layer(layer.clone()).unwrap();
            }
            copy.insert_scene_at(id, scene);
        }
        copy.set_active_scene(m.active_scene()).unwrap();

        assert_eq!(copy.scene_ids(), m.scene_ids());
        assert_eq!(copy.active_scene(), Some(s2));
        assert_eq!(copy.scene(s1).unwrap().name(), Some("one"));
        let l = copy.layer(l1).unwrap();
        assert_eq!((l.columns(), l.rows(), l.z_order(), l.parallax()), (3, 2, 2, 0.5));
        assert_eq!(l.coordinate_system(), CoordinateSystemType::HexAxialPointedTop);
        assert!(copy.scene(s2).unwrap().layer_at(0).unwrap().is_pixel_layer());
    }
}
