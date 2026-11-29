//! Tilesheets: the named store [`TilesheetRegistry`], [`Tilesheet`] with its
//! [`TilesheetRegion`]s, the [`Frame`] view of one cell, the `.gts` definition ([`gts`]) and XML
//! texture atlases in the Kenney form ([`atlas`]).
//!
//! A tilesheet is a TEXTURE the game made (see [`crate::draw::TextureRegistry`]) and the grids of
//! frames cut from it. Tiles and sprites store a [`FrameRef`] - sheet, region index, column, row
//! - and the registry turns it into a picture ([`FrameResolver`]) when the scene is drawn.
//!
//! As the .NET engine: a sheet has a DEFAULT region (index 0, named `"default"`) and any number
//! of named regions, each with its area, tile size, padding, margin, overhang and collision
//! defaults, and per-frame collision overrides. Unlike .NET:
//!
//! - The engine never reads files and never touches pixels: the game decodes the image, applies
//!   the mask / premultiplication (see [`gts::TilesheetMaskDefinition::apply_to_rgba`]), makes the
//!   texture and hands over its id and size. (`ApplyMask`, `GetImage`, `PersistImageToFile` are
//!   therefore not here.)
//! - A new sheet's default region covers the whole image with ONE frame the size of the image
//!   (.NET's default region has no tile size until one is set). Set
//!   `default_region_mut().tile_size` to cut it into a grid.
//! - Region indexes never move: removing a region leaves its index empty, so a [`FrameRef`] never
//!   silently points at another region.

pub mod atlas;
pub mod gts;
mod region;

pub use region::{grid_size_of, RegionOptions, Spacing, TilesheetRegion, DEFAULT_REGION_NAME};

use std::collections::HashMap;

use crate::collision::{CollisionAdjust, TileCollisionType};
use crate::draw::{FrameResolver, ImageRegion};
use crate::error::EngineError;
use crate::handle::HandleArena;
use crate::ids::{FrameRef, TextureId, TilesheetId, TilesheetMarker};
use crate::math::{Rectangle, Size};
use gts::{
    TilesheetDefinition, TilesheetDefinitionSource, TilesheetDefinitionValidator, TilesheetFrameDefinition,
    TilesheetImageDefinition, TilesheetMaskDefinition, TilesheetRegionDefinition,
};

/// Everything about one cell of a tilesheet, resolved (the .NET `Frame`'s read-only view: its
/// collision values with the inheritance applied). Change overrides through the region
/// ([`TilesheetRegistry::frame_region_mut`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    /// The frame.
    pub frame: FrameRef,
    /// The sheet's texture.
    pub texture: TextureId,
    /// The frame's texels.
    pub source: Rectangle,
    /// The frame's size (the region's tile size).
    pub tile_size: Size,
    /// The region's overhang.
    pub overhang: Spacing,
    /// The frame's collision inset (override, else region default).
    pub collision_adjust: CollisionAdjust,
    /// The inset applied to one cell at (0, 0).
    pub collision_area: Rectangle,
    /// Whether the inset is the frame's own override.
    pub has_collision_adjust_override: bool,
    /// The frame's collision type (override, else region default).
    pub collision_type: TileCollisionType,
    /// Whether the type is the frame's own override.
    pub has_collision_type_override: bool,
}

/// One tilesheet: a texture and its regions (the .NET `Tilesheet`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tilesheet {
    id: TilesheetId,
    name: String,
    /// The texture the frames are cut from.
    pub texture: TextureId,
    /// The image's size in texels.
    pub image_size: Size,
    /// Where the image lives (kept from a `.gts`, written back by [`TilesheetRegistry::to_definition`]).
    pub image: TilesheetImageDefinition,
    /// The colour-key mask the image was loaded with (data only: the game applies it).
    pub mask: Option<TilesheetMaskDefinition>,
    /// Whether the image was premultiplied when loaded (data only).
    pub premultiply_alpha: bool,
    /// Where the definition came from.
    pub source: TilesheetDefinitionSource,
    regions: Vec<Option<TilesheetRegion>>,
    names: RegionNames,
}

/// The regions' index by name, so finding a region by name does not search the list. A region
/// handed out to change (its `name` is a public field) is remembered as `touched` and looked at
/// directly until the next change of the region list folds it back in. Never part of equality.
#[derive(Clone, Debug, Default)]
struct RegionNames {
    by_name: HashMap<String, u32>,
    touched: Vec<u32>,
    stale: bool,
}

impl PartialEq for RegionNames {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl Eq for RegionNames {}

/// More regions handed out to change than this between two changes of the list: the index is
/// rebuilt at the next change instead of checked region by region.
const MAX_TOUCHED_REGIONS: usize = 16;

impl Tilesheet {
    fn touch_region(&mut self, index: u32) {
        let n = &mut self.names;
        if n.stale || n.touched.contains(&index) {
            return;
        }
        if n.touched.len() >= MAX_TOUCHED_REGIONS {
            n.stale = true;
            n.touched.clear();
        } else {
            n.touched.push(index);
        }
    }

    /// Folds the touched regions back into the index (or rebuilds it).
    fn refresh_names(&mut self) {
        if self.names.stale {
            self.names.by_name = self.regions.iter().enumerate().filter_map(|(i, r)| r.as_ref().map(|r| (r.name.clone(), i as u32))).collect();
            self.names.stale = false;
            self.names.touched.clear();
            return;
        }
        for i in std::mem::take(&mut self.names.touched) {
            self.names.by_name.retain(|_, v| *v != i);
            if let Some(r) = self.regions.get(i as usize).and_then(|r| r.as_ref()) {
                self.names.by_name.insert(r.name.clone(), i);
            }
        }
    }

    /// A sheet (not yet in a registry: its id is a placeholder until added) with a default region
    /// covering the whole image as one frame.
    pub fn new(name: &str, texture: TextureId, image_size: Size) -> Tilesheet {
        Tilesheet {
            id: TilesheetId::from_parts(u32::MAX, u32::MAX),
            name: name.to_string(),
            texture,
            image_size,
            image: TilesheetImageDefinition::default(),
            mask: None,
            premultiply_alpha: false,
            source: TilesheetDefinitionSource::none(),
            regions: vec![Some(TilesheetRegion::new(
                DEFAULT_REGION_NAME,
                Rectangle::new(0, 0, image_size.width, image_size.height),
                image_size,
            ))],
            names: RegionNames { by_name: HashMap::from([(DEFAULT_REGION_NAME.to_string(), 0)]), touched: Vec::new(), stale: false },
        }
    }

    /// The sheet's id in its registry.
    pub fn id(&self) -> TilesheetId {
        self.id
    }

    /// The sheet's name in its registry.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The default region (index 0).
    pub fn default_region(&self) -> &TilesheetRegion {
        self.regions[0].as_ref().expect("the default region always exists")
    }

    /// The default region, to change it.
    pub fn default_region_mut(&mut self) -> &mut TilesheetRegion {
        self.touch_region(0);
        self.regions[0].as_mut().expect("the default region always exists")
    }

    /// Adds a named region and returns its index. Fails for an empty or taken name.
    pub fn add_region(&mut self, name: &str, area: Rectangle, tile_size: Size, options: RegionOptions) -> Result<u32, EngineError> {
        self.add_region_value(TilesheetRegion::with_options(name, area, tile_size, options))
    }

    /// Adds a region value and returns its index. Fails for an empty or taken name.
    pub fn add_region_value(&mut self, region: TilesheetRegion) -> Result<u32, EngineError> {
        if region.name.trim().is_empty() {
            return Err(EngineError::invalid(format!("Tilesheet \"{}\": a region needs a name.", self.name)));
        }
        self.refresh_names();
        if self.region_index(&region.name).is_some() {
            return Err(EngineError::invalid(format!("Tilesheet \"{}\" already has a region \"{}\".", self.name, region.name)));
        }
        let index = self.regions.len() as u32;
        self.names.by_name.insert(region.name.clone(), index);
        self.regions.push(Some(region));
        Ok(index)
    }

    /// Puts a region at exactly an index (to restore a developer's own save), replacing what was
    /// there; empty indexes below it are made. Fails for index 0 unless the region is named
    /// `"default"`, and for a name another index has.
    pub fn insert_region_at(&mut self, index: u32, region: TilesheetRegion) -> Result<(), EngineError> {
        if index == 0 && region.name != DEFAULT_REGION_NAME {
            return Err(EngineError::invalid("Region 0 is the default region; its name must be \"default\"."));
        }
        self.refresh_names();
        if let Some(other) = self.region_index(&region.name) {
            if other != index {
                return Err(EngineError::invalid(format!("Tilesheet \"{}\" already has a region \"{}\".", self.name, region.name)));
            }
        }
        while self.regions.len() <= index as usize {
            self.regions.push(None);
        }
        self.regions[index as usize] = Some(region);
        self.touch_region(index);
        self.refresh_names();
        Ok(())
    }

    /// Removes a named region (never the default); its index stays empty. Returns it.
    pub fn remove_region(&mut self, name: &str) -> Option<TilesheetRegion> {
        let index = self.region_index(name)?;
        if index == 0 {
            return None;
        }
        let removed = self.regions[index as usize].take();
        self.touch_region(index);
        self.refresh_names();
        removed
    }

    /// A region's index by name.
    pub fn region_index(&self, name: &str) -> Option<u32> {
        let named = |i: u32| self.regions.get(i as usize).and_then(|r| r.as_ref()).is_some_and(|r| r.name == name);
        if self.names.stale {
            return self.regions.iter().position(|r| r.as_ref().is_some_and(|r| r.name == name)).map(|i| i as u32);
        }
        // A region handed out to change may have been renamed: look at those first (the lowest
        // index wins, as a search of the list would give).
        let touched = self.names.touched.iter().copied().filter(|i| named(*i)).min();
        let indexed = self.names.by_name.get(name).copied().filter(|i| named(*i));
        match (touched, indexed) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }

    /// A region by name (.NET `GetRegion` / `this[regionName]`).
    pub fn region(&self, name: &str) -> Option<&TilesheetRegion> {
        self.region_at(self.region_index(name)?)
    }

    /// A region by name, to change it.
    pub fn region_mut(&mut self, name: &str) -> Option<&mut TilesheetRegion> {
        let index = self.region_index(name)?;
        self.region_at_mut(index)
    }

    /// How the name index stands (for tests): (names indexed, regions touched, stale).
    #[cfg(test)]
    fn name_index_state(&self) -> (usize, usize, bool) {
        (self.names.by_name.len(), self.names.touched.len(), self.names.stale)
    }

    /// A region by index.
    pub fn region_at(&self, index: u32) -> Option<&TilesheetRegion> {
        self.regions.get(index as usize).and_then(|r| r.as_ref())
    }

    /// A region by index, to change it.
    pub fn region_at_mut(&mut self, index: u32) -> Option<&mut TilesheetRegion> {
        if self.regions.get(index as usize).is_some_and(|r| r.is_some()) {
            self.touch_region(index);
        }
        self.regions.get_mut(index as usize).and_then(|r| r.as_mut())
    }

    /// Every region with its index, in index order.
    pub fn regions(&self) -> impl Iterator<Item = (u32, &TilesheetRegion)> {
        self.regions.iter().enumerate().filter_map(|(i, r)| r.as_ref().map(|r| (i as u32, r)))
    }

    /// The number of regions.
    pub fn region_count(&self) -> usize {
        self.regions.iter().filter(|r| r.is_some()).count()
    }

    /// A frame of the default region (.NET `sheet[x, y]` / `GetFrame(x, y)`). The reference is
    /// made even outside the grid; it then resolves to nothing.
    pub fn frame(&self, x: u32, y: u32) -> FrameRef {
        FrameRef { tilesheet: self.id, region: 0, x, y }
    }

    /// A frame of a named region (.NET `sheet[regionName, x, y]`); `None` for an unknown region.
    pub fn frame_in(&self, region_name: &str, x: u32, y: u32) -> Option<FrameRef> {
        Some(FrameRef { tilesheet: self.id, region: self.region_index(region_name)?, x, y })
    }

    /// Everything about a frame of this sheet (`None` when the region or cell does not exist).
    pub fn frame_info(&self, frame: FrameRef) -> Option<Frame> {
        let region = self.region_at(frame.region)?;
        let source = region.frame_source_rect(frame.x, frame.y)?;
        let adjust_override = region.try_get_frame_collision_adjust_override(frame.x, frame.y);
        let type_override = region.try_get_frame_collision_type_override(frame.x, frame.y);
        Some(Frame {
            frame,
            texture: self.texture,
            source,
            tile_size: region.tile_size,
            overhang: region.overhang,
            collision_adjust: region.get_frame_collision_adjust(frame.x, frame.y),
            collision_area: region.get_frame_collision_area(frame.x, frame.y),
            has_collision_adjust_override: adjust_override.is_some(),
            collision_type: region.get_frame_collision_type(frame.x, frame.y),
            has_collision_type_override: type_override.is_some(),
        })
    }
}

/// The named store of tilesheets (the .NET `TilesheetRegistry`; `engine.managers.tilesheets`).
/// It is also the [`FrameResolver`] scene rendering draws frames through.
#[derive(Debug)]
pub struct TilesheetRegistry {
    sheets: HandleArena<Tilesheet, TilesheetMarker>,
    by_name: HashMap<String, TilesheetId>,
    generation: u64,
}

static NEXT_TILESHEET_GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

fn fresh_generation() -> u64 {
    NEXT_TILESHEET_GENERATION.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

impl Default for TilesheetRegistry {
    fn default() -> Self {
        TilesheetRegistry { sheets: HandleArena::default(), by_name: HashMap::new(), generation: fresh_generation() }
    }
}

impl Clone for TilesheetRegistry {
    /// A copy with a new [`generation`](TilesheetRegistry::generation).
    fn clone(&self) -> Self {
        TilesheetRegistry { sheets: self.sheets.clone(), by_name: self.by_name.clone(), generation: fresh_generation() }
    }
}

impl TilesheetRegistry {
    /// An empty registry.
    pub fn new() -> TilesheetRegistry {
        TilesheetRegistry::default()
    }

    /// A number that changes whenever a sheet may have changed (any `&mut` access: adding,
    /// replacing, removing, `get_mut`, `frame_region_mut`, ...). Unique in the program; the
    /// tile-collider sync re-reads the tiles that use frame collision settings only when it
    /// changes. Not in .NET.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    fn touch(&mut self) {
        self.generation = fresh_generation();
    }

    /// Adds a sheet for a texture the game made (the .NET `LoadFromBitmap` / `LoadFromImageFile`,
    /// minus the decoding): a default region covering the whole image. A sheet already registered
    /// under the name is REPLACED: its id dies, and frames that named it resolve to nothing.
    pub fn add(&mut self, name: &str, texture: TextureId, image_size: Size) -> TilesheetId {
        self.add_sheet(Tilesheet::new(name, texture, image_size))
    }

    /// Adds a sheet value (replacing one of the same name) and returns its new id.
    pub fn add_sheet(&mut self, mut sheet: Tilesheet) -> TilesheetId {
        self.touch();
        if let Some(old) = self.by_name.remove(&sheet.name) {
            self.sheets.remove(old);
        }
        let name = sheet.name.clone();
        let id = self.sheets.insert(sheet.clone());
        sheet.id = id;
        *self.sheets.get_mut(id).expect("just inserted") = sheet;
        self.by_name.insert(name, id);
        id
    }

    /// Puts a sheet at exactly an id (to restore a developer's own save), replacing what that id
    /// or that name held. Not in .NET.
    pub fn insert_at(&mut self, id: TilesheetId, mut sheet: Tilesheet) {
        self.touch();
        if let Some(old) = self.by_name.remove(&sheet.name) {
            if old != id {
                self.sheets.remove(old);
            }
        }
        if let Some(previous) = self.sheets.get(id) {
            let previous_name = previous.name.clone();
            self.by_name.remove(&previous_name);
        }
        sheet.id = id;
        self.by_name.insert(sheet.name.clone(), id);
        self.sheets.insert_at(id, sheet);
    }

    /// Builds a sheet from a `.gts` definition and the texture the game made from its image (the
    /// .NET `LoadFromDefinition`). The definition is validated first, against the image size, and
    /// refused with every problem listed. A region named `"default"` sets the default region;
    /// the others are added in order; frame records become per-frame overrides.
    pub fn load_from_definition(&mut self, def: &TilesheetDefinition, texture: TextureId, image_size: Size) -> Result<TilesheetId, EngineError> {
        if def.name.trim().is_empty() {
            return Err(EngineError::format(".gts", "The definition has no Name."));
        }
        let problems = TilesheetDefinitionValidator::validate(def, Some(image_size.width), Some(image_size.height));
        if !problems.is_empty() {
            return Err(EngineError::format(".gts", format!("Tilesheet \"{}\" cannot be loaded: {}", def.name, problems.join(" "))));
        }
        let mut sheet = Tilesheet::new(&def.name, texture, image_size);
        sheet.image = def.image.clone();
        sheet.mask = def.mask;
        sheet.premultiply_alpha = def.premultiply_alpha;
        sheet.source = def.source.clone();
        for r in &def.regions {
            let mut region = TilesheetRegion::with_options(
                &r.name,
                r.area,
                r.tile_size,
                RegionOptions {
                    tile_padding: r.tile_padding,
                    region_margin: r.region_margin,
                    overhang: r.overhang,
                    collision_adjust: r.collision_adjust,
                    collision_type: r.collision_type,
                },
            );
            for f in &r.frames {
                let (x, y) = (f.x_tile as u32, f.y_tile as u32);
                if let Some(a) = f.collision_adjust {
                    region.set_frame_collision_adjust(x, y, a);
                }
                if let Some(t) = f.collision_type {
                    region.set_frame_collision_type(x, y, t);
                }
            }
            if r.name == DEFAULT_REGION_NAME {
                *sheet.default_region_mut() = region;
            } else {
                sheet.add_region_value(region)?;
            }
        }
        Ok(self.add_sheet(sheet))
    }

    /// The definition of a sheet (the .NET `FromTilesheet`): every region, ONE frame record per
    /// frame coordinate (overrides written, inherited values left out), source `Generated`.
    pub fn to_definition(&self, id: TilesheetId) -> Option<TilesheetDefinition> {
        let sheet = self.sheets.get(id)?;
        let regions = sheet
            .regions()
            .map(|(_, r)| {
                let mut frames = Vec::new();
                for y in 0..r.rows() {
                    for x in 0..r.columns() {
                        frames.push(TilesheetFrameDefinition {
                            x_tile: x as i32,
                            y_tile: y as i32,
                            collision_adjust: r.try_get_frame_collision_adjust_override(x, y),
                            collision_type: r.try_get_frame_collision_type_override(x, y),
                        });
                    }
                }
                TilesheetRegionDefinition {
                    name: r.name.clone(),
                    area: r.area,
                    tile_size: r.tile_size,
                    tile_padding: r.tile_padding,
                    region_margin: r.region_margin,
                    overhang: r.overhang,
                    collision_adjust: r.collision_adjust,
                    collision_type: r.collision_type,
                    frames,
                }
            })
            .collect();
        Some(TilesheetDefinition {
            name: sheet.name.clone(),
            image: sheet.image.clone(),
            regions,
            mask: sheet.mask,
            premultiply_alpha: sheet.premultiply_alpha,
            source: TilesheetDefinitionSource::generated(),
        })
    }

    /// A sheet's id by name (.NET `TryGet`).
    pub fn try_get(&self, name: &str) -> Option<TilesheetId> {
        self.by_name.get(name).copied()
    }

    /// A sheet by id.
    pub fn get(&self, id: TilesheetId) -> Option<&Tilesheet> {
        self.sheets.get(id)
    }

    /// A sheet by id, to change it.
    pub fn get_mut(&mut self, id: TilesheetId) -> Option<&mut Tilesheet> {
        self.touch();
        self.sheets.get_mut(id)
    }

    /// A sheet by name (.NET `GetOrNull` / `this[name]`).
    pub fn get_by_name(&self, name: &str) -> Option<&Tilesheet> {
        self.get(self.try_get(name)?)
    }

    /// A sheet by name, to change it.
    pub fn get_by_name_mut(&mut self, name: &str) -> Option<&mut Tilesheet> {
        let id = self.try_get(name)?;
        self.get_mut(id)
    }

    /// Removes a sheet by name; returns it.
    pub fn remove(&mut self, name: &str) -> Option<Tilesheet> {
        self.touch();
        let id = self.by_name.remove(name)?;
        self.sheets.remove(id)
    }

    /// Every name, sorted.
    pub fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.by_name.keys().cloned().collect();
        names.sort();
        names
    }

    /// The number of sheets.
    pub fn count(&self) -> usize {
        self.sheets.len()
    }

    /// Every sheet with its id, in slot order (.NET `GetAll`).
    pub fn iter(&self) -> impl Iterator<Item = (TilesheetId, &Tilesheet)> {
        self.sheets.iter()
    }

    /// Removes every sheet.
    pub fn clear(&mut self) {
        self.touch();
        self.sheets.clear();
        self.by_name.clear();
    }

    /// Everything about a frame (`None` when its sheet, region or cell does not exist).
    pub fn frame_info(&self, frame: FrameRef) -> Option<Frame> {
        self.get(frame.tilesheet)?.frame_info(frame)
    }

    /// The region a frame belongs to, to change its defaults or the frame's overrides.
    pub fn frame_region_mut(&mut self, frame: FrameRef) -> Option<&mut TilesheetRegion> {
        self.get_mut(frame.tilesheet)?.region_at_mut(frame.region)
    }

    /// A frame by sheet name, region name and cell (`None` when the sheet or region is unknown).
    pub fn frame_named(&self, sheet: &str, region: &str, x: u32, y: u32) -> Option<FrameRef> {
        self.get_by_name(sheet)?.frame_in(region, x, y)
    }

    /// The picture a frame is DRAWN with, overhang included, and the overhang itself (so a
    /// renderer grows the cell's box by the same amounts). `None` when the frame does not exist.
    pub fn resolve_frame_with_overhang(&self, frame: FrameRef) -> Option<(ImageRegion, Spacing)> {
        let sheet = self.get(frame.tilesheet)?;
        let region = sheet.region_at(frame.region)?;
        let r = region.frame_draw_source_rect(frame.x, frame.y)?;
        Some((ImageRegion::new(sheet.texture, r.to_rectangle_f()), region.overhang))
    }
}

impl FrameResolver for TilesheetRegistry {
    fn resolve_frame(&self, frame: FrameRef) -> Option<ImageRegion> {
        let info = self.frame_info(frame)?;
        Some(ImageRegion::new(info.texture, info.source.to_rectangle_f()))
    }

    /// The largest frame size of any region of any sheet.
    fn max_frame_size(&self) -> Option<crate::math::SizeF> {
        let mut best: Option<crate::math::SizeF> = None;
        for (_, sheet) in self.iter() {
            for (_, region) in sheet.regions() {
                let (w, h) = (region.tile_size.width.max(0) as f32, region.tile_size.height.max(0) as f32);
                best = Some(match best {
                    Some(b) => crate::math::SizeF::new(b.width.max(w), b.height.max(h)),
                    None => crate::math::SizeF::new(w, h),
                });
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::RectangleF;
    use gts::TilesheetDefinitionSerializer;

    fn registry_with_terrain() -> (TilesheetRegistry, TilesheetId) {
        let mut reg = TilesheetRegistry::new();
        let id = reg.add("terrain", TextureId(7), Size::new(64, 48));
        reg.get_mut(id).unwrap().default_region_mut().tile_size = Size::new(16, 16);
        (reg, id)
    }

    #[test]
    fn a_new_sheet_is_one_frame_until_cut() {
        let mut reg = TilesheetRegistry::new();
        let id = reg.add("logo", TextureId(1), Size::new(100, 50));
        let sheet = reg.get(id).unwrap();
        assert_eq!(sheet.id(), id);
        assert_eq!(sheet.name(), "logo");
        assert_eq!(sheet.default_region().grid_size(), (1, 1));
        assert_eq!(reg.resolve_frame(sheet.frame(0, 0)), Some(ImageRegion::new(TextureId(1), RectangleF::new(0.0, 0.0, 100.0, 50.0))));
        assert_eq!(reg.resolve_frame(sheet.frame(1, 0)), None);
    }

    #[test]
    fn frames_resolve_through_the_registry() {
        let (reg, id) = registry_with_terrain();
        let f = reg.get(id).unwrap().frame(3, 2);
        assert_eq!(reg.resolve_frame(f).unwrap().source, RectangleF::new(48.0, 32.0, 16.0, 16.0));
        assert_eq!(reg.resolve_frame(FrameRef { region: 5, ..f }), None);
        assert_eq!(reg.resolve_frame(FrameRef { x: 4, ..f }), None);
        assert_eq!(reg.resolve_frame(FrameRef { tilesheet: TilesheetId::from_parts(9, 0), ..f }), None);
        assert_eq!(reg.try_get("terrain"), Some(id));
        assert_eq!(reg.frame_named("terrain", "default", 1, 1), Some(FrameRef { tilesheet: id, region: 0, x: 1, y: 1 }));
        assert_eq!(reg.frame_named("terrain", "nope", 1, 1), None);
        assert_eq!(reg.frame_named("nope", "default", 1, 1), None);
    }

    #[test]
    fn named_regions_keep_their_indexes() {
        let (mut reg, id) = registry_with_terrain();
        let sheet = reg.get_mut(id).unwrap();
        let actors = sheet
            .add_region("actors", Rectangle::new(0, 16, 64, 32), Size::new(32, 32), RegionOptions { collision_type: TileCollisionType::Blocking, ..Default::default() })
            .unwrap();
        let fx = sheet.add_region("fx", Rectangle::new(0, 0, 16, 16), Size::new(8, 8), RegionOptions::default()).unwrap();
        assert_eq!((actors, fx), (1, 2));
        assert!(sheet.add_region("fx", Rectangle::new(0, 0, 1, 1), Size::new(1, 1), RegionOptions::default()).is_err());
        assert!(sheet.add_region(" ", Rectangle::new(0, 0, 1, 1), Size::new(1, 1), RegionOptions::default()).is_err());
        assert!(sheet.remove_region("default").is_none(), "the default region stays");
        assert!(sheet.remove_region("actors").is_some());
        assert_eq!(sheet.region_index("fx"), Some(2), "indexes never move");
        assert_eq!(sheet.region_count(), 2);
        assert!(sheet.frame_in("actors", 0, 0).is_none());
        let f = sheet.frame_in("fx", 1, 1).unwrap();
        assert_eq!(reg.resolve_frame(f).unwrap().source, RectangleF::new(8.0, 8.0, 8.0, 8.0));
        assert_eq!(reg.resolve_frame(FrameRef { region: 1, ..f }), None, "a removed region resolves to nothing");
    }

    #[test]
    fn frame_info_applies_inheritance() {
        let (mut reg, id) = registry_with_terrain();
        let f = reg.get(id).unwrap().frame(1, 0);
        {
            let region = reg.frame_region_mut(f).unwrap();
            region.collision_adjust = CollisionAdjust::new(2, 0, 0, 0);
            region.collision_type = TileCollisionType::Blocking;
            region.set_frame_collision_type(1, 0, TileCollisionType::Trigger);
        }
        let info = reg.frame_info(f).unwrap();
        assert_eq!(info.collision_adjust, CollisionAdjust::new(2, 0, 0, 0));
        assert!(!info.has_collision_adjust_override);
        assert_eq!(info.collision_area, Rectangle::new(0, 2, 16, 14));
        assert_eq!(info.collision_type, TileCollisionType::Trigger);
        assert!(info.has_collision_type_override);
        assert_eq!(info.source, Rectangle::new(16, 0, 16, 16));
        assert_eq!(reg.frame_info(FrameRef { x: 0, ..f }).unwrap().collision_type, TileCollisionType::Blocking);
    }

    #[test]
    fn adding_a_name_again_replaces_the_sheet() {
        let (mut reg, old) = registry_with_terrain();
        let new = reg.add("terrain", TextureId(8), Size::new(32, 32));
        assert_ne!(old, new);
        assert!(reg.get(old).is_none());
        assert_eq!(reg.count(), 1);
        assert_eq!(reg.get_by_name("terrain").unwrap().texture, TextureId(8));
        assert_eq!(reg.names(), vec!["terrain".to_string()]);
        assert!(reg.remove("terrain").is_some());
        assert!(reg.remove("terrain").is_none());
        assert_eq!(reg.count(), 0);
    }

    #[test]
    fn overhang_is_drawn_from_the_grown_source() {
        let (mut reg, id) = registry_with_terrain();
        reg.get_mut(id).unwrap().default_region_mut().overhang = Spacing::new(0, 4, 0, 0);
        let f = reg.get(id).unwrap().frame(1, 1);
        let (image, overhang) = reg.resolve_frame_with_overhang(f).unwrap();
        assert_eq!(image.source, RectangleF::new(16.0, 12.0, 16.0, 20.0));
        assert_eq!(overhang, Spacing::new(0, 4, 0, 0));
        assert_eq!(reg.resolve_frame(f).unwrap().source, RectangleF::new(16.0, 16.0, 16.0, 16.0));
    }

    #[test]
    fn gts_definitions_load_and_write_back() {
        let text = r#"{
          "Name": "world",
          "Image": { "FilePath": "world.png" },
          "Regions": [
            { "Name": "default", "Area": "0, 0, 64, 32", "TileSize": "32, 32", "CollisionType": "Blocking",
              "Frames": [ { "XTile": 1, "YTile": 0, "CollisionType": "None" } ] },
            { "Name": "water", "Area": "0, 32, 64, 16", "TileSize": "16, 16",
              "CollisionAdjust": { "Top": 2, "Bottom": 0, "Left": 0, "Right": 0 },
              "Frames": [ { "XTile": 3, "YTile": 0, "CollisionAdjust": { "Top": 0, "Bottom": 0, "Left": 0, "Right": 0 } } ] }
          ],
          "Mask": { "Red": 255, "Green": 0, "Blue": 255 },
          "PremultiplyAlpha": true,
          "Source": { "Kind": 1, "GtsFilePath": "world.gts" }
        }"#;
        let def = TilesheetDefinitionSerializer::from_json(text).unwrap();
        let mut reg = TilesheetRegistry::new();
        let id = reg.load_from_definition(&def, TextureId(3), Size::new(64, 48)).unwrap();
        let sheet = reg.get(id).unwrap();
        assert_eq!(sheet.region_count(), 2);
        assert_eq!(sheet.default_region().grid_size(), (2, 1));
        assert!(sheet.premultiply_alpha);
        assert_eq!(sheet.mask.unwrap().red, 255);
        assert_eq!(reg.frame_info(sheet.frame(0, 0)).unwrap().collision_type, TileCollisionType::Blocking);
        assert_eq!(reg.frame_info(sheet.frame(1, 0)).unwrap().collision_type, TileCollisionType::None);
        let water = sheet.frame_in("water", 3, 0).unwrap();
        assert_eq!(reg.frame_info(water).unwrap().collision_adjust, CollisionAdjust::NONE);
        assert!(reg.frame_info(water).unwrap().has_collision_adjust_override);
        assert_eq!(reg.frame_info(FrameRef { x: 2, ..water }).unwrap().collision_adjust, CollisionAdjust::new(2, 0, 0, 0));

        let written = reg.to_definition(id).unwrap();
        assert_eq!(written.source, TilesheetDefinitionSource::generated());
        assert_eq!(written.regions[0].frames.len(), 2, "one record per frame coordinate");
        assert_eq!(written.regions[1].frames.len(), 4);
        assert_eq!(written.regions[1].frames[3].collision_adjust, Some(CollisionAdjust::NONE));
        assert_eq!(written.regions[1].frames[2].collision_adjust, None);
        // And it loads again into the same sheet.
        let json = TilesheetDefinitionSerializer::to_json(&written);
        let again = TilesheetDefinitionSerializer::from_json(&json).unwrap();
        let mut reg2 = TilesheetRegistry::new();
        let id2 = reg2.load_from_definition(&again, TextureId(3), Size::new(64, 48)).unwrap();
        let (a, b) = (reg.get(id).unwrap(), reg2.get(id2).unwrap());
        assert_eq!(a.regions().map(|(i, r)| (i, r.clone())).collect::<Vec<_>>(), b.regions().map(|(i, r)| (i, r.clone())).collect::<Vec<_>>());
    }

    #[test]
    fn bad_definitions_are_refused_with_their_problems() {
        let mut reg = TilesheetRegistry::new();
        let def = TilesheetDefinitionSerializer::from_json(r#"{"Name":"x","Regions":[{"Name":"a","Area":"0, 0, 64, 64","TileSize":"16, 16"}]}"#).unwrap();
        let e = reg.load_from_definition(&def, TextureId(1), Size::new(32, 32)).unwrap_err();
        assert!(e.to_string().contains("beyond the image width 32"), "{e}");
        let unnamed = TilesheetDefinition::default();
        assert!(reg.load_from_definition(&unnamed, TextureId(1), Size::new(32, 32)).is_err());
        assert_eq!(reg.count(), 0);
    }

    #[test]
    fn registry_round_trips_through_the_public_api() {
        let (mut reg, id) = registry_with_terrain();
        {
            let sheet = reg.get_mut(id).unwrap();
            sheet.add_region("a", Rectangle::new(0, 0, 32, 32), Size::new(16, 16), RegionOptions::default()).unwrap();
            sheet.add_region("b", Rectangle::new(32, 0, 32, 32), Size::new(16, 16), RegionOptions::default()).unwrap();
            sheet.remove_region("a");
            sheet.region_mut("b").unwrap().set_frame_collision_type(1, 1, TileCollisionType::Trigger);
            sheet.image = TilesheetImageDefinition::file("t.png");
        }
        let other = reg.add("other", TextureId(2), Size::new(8, 8));

        let mut copy = TilesheetRegistry::new();
        for (sid, sheet) in reg.iter() {
            let mut fresh = Tilesheet::new(sheet.name(), sheet.texture, sheet.image_size);
            fresh.image = sheet.image.clone();
            fresh.mask = sheet.mask;
            fresh.premultiply_alpha = sheet.premultiply_alpha;
            fresh.source = sheet.source.clone();
            for (index, region) in sheet.regions() {
                fresh.insert_region_at(index, region.clone()).unwrap();
            }
            copy.insert_at(sid, fresh);
        }
        assert_eq!(copy.get(id), reg.get(id));
        assert_eq!(copy.get(other), reg.get(other));
        assert_eq!(copy.try_get("other"), Some(other));
        let f = copy.get(id).unwrap().frame_in("b", 1, 1).unwrap();
        assert_eq!(f.region, 2);
        assert_eq!(copy.resolve_frame(f), reg.resolve_frame(f));
        let sheet = copy.get_mut(id).unwrap();
        assert!(sheet.insert_region_at(0, TilesheetRegion::new("zero", Rectangle::new(0, 0, 1, 1), Size::new(1, 1))).is_err());
        assert!(sheet.insert_region_at(5, TilesheetRegion::new("b", Rectangle::new(0, 0, 1, 1), Size::new(1, 1))).is_err());
        copy.clear();
        assert_eq!(copy.count(), 0);
        assert!(copy.try_get("terrain").is_none());
    }

    #[test]
    fn regions_are_found_by_name_through_an_index_that_follows_renames() {
        let mut sheet = Tilesheet::new("big", TextureId(1), Size::new(4096, 4096));
        for i in 0..5000 {
            sheet.add_region(&format!("r{i}"), Rectangle::new(0, 0, 8, 8), Size::new(8, 8), RegionOptions::default()).unwrap();
        }
        assert_eq!(sheet.name_index_state(), (5001, 0, false), "every name indexed, nothing searched");
        assert!(sheet.add_region("r17", Rectangle::new(0, 0, 8, 8), Size::new(8, 8), RegionOptions::default()).is_err());
        assert_eq!(sheet.region_index("r4999"), Some(5000));
        // Renamed through region_mut (its name is a public field): found by the new name only.
        sheet.region_mut("r10").unwrap().name = "renamed".into();
        assert_eq!(sheet.region_index("renamed"), Some(11));
        assert_eq!(sheet.region_index("r10"), None);
        sheet.add_region("r10", Rectangle::new(0, 0, 8, 8), Size::new(8, 8), RegionOptions::default()).unwrap();
        assert_eq!(sheet.region_index("r10"), Some(5001));
        assert_eq!(sheet.region_index("renamed"), Some(11));
        // Many regions changed at once: the index is rebuilt at the next change.
        for i in 0..40 {
            sheet.region_at_mut(100 + i).unwrap().name = format!("n{i}");
        }
        assert_eq!(sheet.region_index("n39"), Some(139));
        assert_eq!(sheet.region_index("r120"), None);
        assert!(sheet.remove_region("n0").is_some());
        assert_eq!(sheet.region_index("n0"), None);
        assert_eq!(sheet.region_index("n1"), Some(101));
        assert!(!sheet.name_index_state().2, "rebuilt");
        let copy = sheet.clone();
        assert_eq!(copy, sheet);
    }
}
