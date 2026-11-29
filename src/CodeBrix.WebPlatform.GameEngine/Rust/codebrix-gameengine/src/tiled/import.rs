//! Importing a [`TiledMap`] into a scene the caller owns: one scene layer per tile layer, one
//! registered tilesheet per tile set with a grid image, object layers handed back as DATA.

use std::collections::{BTreeSet, HashMap};

use super::model::*;
use crate::collision::{CollisionAdjust, TileCollisionType};
use crate::engine::Managers;
use crate::error::EngineError;
use crate::ids::{FrameRef, LayerId, SceneId, TextureId, TileRef, TilesheetId};
use crate::math::{Point, Rectangle, Size, SizeF, Vector2};
use crate::scene::{CoordinateSystemType, LayerOptions, Scene, TileArtFit, MAX_LAYER_CELLS};
use crate::tilesheet::{RegionOptions, Spacing, TilesheetRegistry};

/// The name of the region every imported tile set's grid is in.
pub const TILES_REGION: &str = "tiles";

/// Decides a cell's collision type from its tile ([`TiledMapImportOptions::collision_selector`]).
pub type CollisionSelector = Box<dyn Fn(&TiledTileInfo) -> TileCollisionType>;

/// Decides by name whether a layer is imported ([`TiledMapImportOptions::layer_filter`]).
pub type LayerFilter = Box<dyn Fn(&str) -> bool>;

/// Hands over the texture the game made from a tile set's image, and its size
/// ([`TiledMap::import_into`]).
pub type TilesetTextureFn<'a> = dyn FnMut(&TiledTileset) -> Result<(TextureId, Size), EngineError> + 'a;

/// The map knobs (.NET `TiledMapImportOptions`).
pub struct TiledMapImportOptions {
    /// Each layer takes `z_order_base` + its position among ALL the map's layers (default 0).
    pub z_order_base: i32,
    /// The parallax of a layer that declares none (Tiled's 1, 1; default 1).
    pub parallax: f32,
    /// Decides each cell's collision type from its tile (`None`: the `collision` property rule).
    pub collision_selector: Option<CollisionSelector>,
    /// The collision profile of every imported layer's tiles (`None`: the layer's default,
    /// "World").
    pub collision_profile_name: Option<String>,
    /// Which layers to import, by name (`None`: all).
    pub layer_filter: Option<LayerFilter>,
    /// Whether object layers come back as data (default true).
    pub import_object_layers: bool,
}

impl Default for TiledMapImportOptions {
    fn default() -> Self {
        TiledMapImportOptions {
            z_order_base: 0,
            parallax: 1.0,
            collision_selector: None,
            collision_profile_name: None,
            layer_filter: None,
            import_object_layers: true,
        }
    }
}

/// An animated tile of a tile set, and the cells that show it (the engine imports the cells with
/// the tile's FIRST frame; attaching animators is the game's call, with the animation module's animators).
#[derive(Clone, Debug, PartialEq)]
pub struct TiledAnimatedTile {
    /// The tile set's tilesheet.
    pub tilesheet: TilesheetId,
    /// The tile's local id.
    pub local_id: u32,
    /// The frames and their lengths in seconds.
    pub frames: Vec<(FrameRef, f64)>,
    /// The imported cells that show it.
    pub cells: Vec<TileRef>,
}

/// A cell whose tile Tiled MIRRORS (one flip alone, or all three): the engine's tiles have a
/// rotation but no mirror, so it is imported unmirrored and listed here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TiledMirroredCell {
    /// The imported cell.
    pub tile: TileRef,
    /// Flipped left to right.
    pub flip_horizontal: bool,
    /// Flipped top to bottom.
    pub flip_vertical: bool,
    /// Flipped across the anti-diagonal.
    pub flip_diagonal: bool,
}

/// What an import made (.NET `TiledMapImport`).
#[derive(Clone, Debug, PartialEq)]
pub struct TiledMapImport {
    /// The scene layers made, in Tiled order (bottom-most first).
    pub layers: Vec<LayerId>,
    /// Their Tiled names, in the same order.
    pub layer_names: Vec<String>,
    /// One entry per tile set of the map (the list does not change with a layer filter): its
    /// tilesheet, or `None` for an image collection (not imported).
    pub tilesheets: Vec<Option<TilesheetId>>,
    /// The tilesheets' registry names, `<map key>#<tile set name>` (`-2`, `-3` for a repeated
    /// name); empty for an image collection.
    pub tilesheet_keys: Vec<String>,
    /// The object layers, as data (with `import_object_layers`).
    pub object_groups: Vec<TiledObjectGroup>,
    /// The image layers, as data (the engine draws none).
    pub image_layers: Vec<TiledImageLayer>,
    /// The map's size in pixels, as Tiled lays it out.
    pub map_size_px: SizeF,
    /// The map's grid cell size.
    pub tile_size: Size,
    /// The coordinate system the tile layers were given.
    pub coordinate_system: CoordinateSystemType,
    /// The animated tiles in use.
    pub animated_tiles: Vec<TiledAnimatedTile>,
    /// The mirrored cells.
    pub mirrored_cells: Vec<TiledMirroredCell>,
    /// What was imported differently from Tiled, or not at all, in plain words.
    pub warnings: Vec<String>,
}

/// How Tiled cells land on the engine's grid.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Remap {
    /// Same cell.
    Identity,
    /// Zig-zag isometric rows onto the axial basis.
    StaggeredRows { even: bool, q_min: i32 },
    /// Every column one to the right (even-staggered flat-top hexagons).
    ShiftColumn,
    /// Every row one down (even-staggered pointed-top hexagons).
    ShiftRow,
}

#[derive(Clone, Copy, Debug)]
struct GridPlan {
    system: CoordinateSystemType,
    remap: Remap,
    extra_columns: u32,
    extra_rows: u32,
    origin: Vector2,
}

impl GridPlan {
    fn cell(&self, column: u32, row: u32) -> (i32, i32) {
        let (c, r) = (column as i32, row as i32);
        match self.remap {
            Remap::Identity => (c, r),
            Remap::StaggeredRows { even, q_min } => {
                let half = if even { (r + 1) / 2 } else { r / 2 };
                (c - half - q_min, r)
            }
            Remap::ShiftColumn => (c + 1, r),
            Remap::ShiftRow => (c, r + 1),
        }
    }
}

fn grid_plan(map: &TiledMap, layer: &TiledTileLayer) -> Result<GridPlan, EngineError> {
    let (w, h) = (map.tile_width as f32, map.tile_height as f32);
    if map.infinite && map.orientation != TiledOrientation::Orthogonal {
        return Err(EngineError::Unsupported(format!("an infinite {} Tiled map (only infinite orthogonal maps are imported)", map.orientation.name())));
    }
    let plain = |system| GridPlan { system, remap: Remap::Identity, extra_columns: 0, extra_rows: 0, origin: Vector2::ZERO };
    Ok(match map.orientation {
        TiledOrientation::Orthogonal => {
            GridPlan { origin: Vector2::new(layer.start.x as f32 * w, layer.start.y as f32 * h), ..plain(CoordinateSystemType::Orthogonal) }
        }
        TiledOrientation::Isometric => GridPlan {
            // Tiled puts the top of tile (0, 0) at x = height * W / 2: the box's left is half a tile less.
            origin: Vector2::new((layer.height.max(1) - 1) as f32 * w / 2.0, 0.0),
            ..plain(CoordinateSystemType::IsometricRhombic)
        },
        TiledOrientation::Staggered => {
            if map.stagger_axis == TiledStaggerAxis::X {
                return Err(EngineError::Unsupported(
                    "a staggered isometric Tiled map staggered along x (the engine's axial isometric layers stagger rows: \
                     save the map with the stagger axis y)"
                        .into(),
                ));
            }
            let even = map.stagger_index == TiledStaggerIndex::Even;
            let last = layer.height.max(1) as i32 - 1;
            let q_min = -(if even { (last + 1) / 2 } else { last / 2 });
            GridPlan {
                system: CoordinateSystemType::IsometricAxial,
                remap: Remap::StaggeredRows { even, q_min },
                extra_columns: (-q_min) as u32,
                extra_rows: 0,
                origin: Vector2::new(q_min as f32 * w + if even { w / 2.0 } else { 0.0 }, 0.0),
            }
        }
        TiledOrientation::Hexagonal => {
            let side = map.hex_side_length.ok_or_else(|| EngineError::format("Tiled map", "a hexagonal map has no hexsidelength"))? as f32;
            let even = map.stagger_index == TiledStaggerIndex::Even;
            match map.stagger_axis {
                TiledStaggerAxis::X => {
                    if side * 2.0 != w {
                        return Err(EngineError::Unsupported(format!(
                            "a flat-top hexagonal Tiled map whose hexagon side is {side} pixels: the engine's flat-top hexagons \
                             have sides of half the tile width ({})",
                            w / 2.0
                        )));
                    }
                    if even {
                        GridPlan { remap: Remap::ShiftColumn, extra_columns: 1, origin: Vector2::new(-0.75 * w, 0.0), ..plain(CoordinateSystemType::HexAxialFlatTop) }
                    } else {
                        plain(CoordinateSystemType::HexAxialFlatTop)
                    }
                }
                TiledStaggerAxis::Y => {
                    if side * 2.0 != h {
                        return Err(EngineError::Unsupported(format!(
                            "a pointed-top hexagonal Tiled map whose hexagon side is {side} pixels: the engine's pointed-top \
                             hexagons have sides of half the tile height ({})",
                            h / 2.0
                        )));
                    }
                    if even {
                        GridPlan { remap: Remap::ShiftRow, extra_rows: 1, origin: Vector2::new(0.0, -0.75 * h), ..plain(CoordinateSystemType::HexAxialPointedTop) }
                    } else {
                        plain(CoordinateSystemType::HexAxialPointedTop)
                    }
                }
            }
        }
    })
}

fn map_size_px(map: &TiledMap) -> SizeF {
    let (mw, mh) = (map.width as f32, map.height as f32);
    let (w, h) = (map.tile_width as f32, map.tile_height as f32);
    match (map.orientation, map.stagger_axis) {
        (TiledOrientation::Orthogonal, _) => SizeF::new(mw * w, mh * h),
        (TiledOrientation::Isometric, _) => SizeF::new((mw + mh) * w / 2.0, (mw + mh) * h / 2.0),
        (TiledOrientation::Staggered, _) => SizeF::new(mw * w + w / 2.0, (mh + 1.0) * h / 2.0),
        (TiledOrientation::Hexagonal, TiledStaggerAxis::X) => SizeF::new(mw * 0.75 * w + 0.25 * w, mh * h + h / 2.0),
        (TiledOrientation::Hexagonal, TiledStaggerAxis::Y) => SizeF::new(mw * w + w / 2.0, mh * 0.75 * h + 0.25 * h),
    }
}

/// The `collision` property rule (.NET): "blocking" or "true" -> Blocking, "trigger" -> Trigger,
/// anything else -> None, matched ignoring case and surrounding space. A property ON THE TILE
/// answers for that tile even when its value is none of those; else the tile set's. `None` when
/// neither has the property.
pub fn collision_from_properties(tile: &TiledProperties, tileset: &TiledProperties) -> Option<TileCollisionType> {
    let value = |p: &TiledProperties| {
        p.items.iter().find(|x| x.name.eq_ignore_ascii_case("collision")).map(|x| match &x.value {
            TiledPropertyValue::Bool(true) => TileCollisionType::Blocking,
            TiledPropertyValue::String(s) => match s.trim().to_ascii_lowercase().as_str() {
                "blocking" | "true" => TileCollisionType::Blocking,
                "trigger" => TileCollisionType::Trigger,
                _ => TileCollisionType::None,
            },
            _ => TileCollisionType::None,
        })
    };
    value(tile).or_else(|| value(tileset))
}

/// A tile's single unrotated rectangle collision shape as insets of its tile (`None` when it
/// has none, or shapes the engine's box cannot hold).
fn single_box(tile: &TiledTile, tile_w: u32, tile_h: u32) -> Option<Result<CollisionAdjust, ()>> {
    let group = tile.collision.as_ref()?;
    if group.objects.is_empty() {
        return None;
    }
    match group.objects.as_slice() {
        [o] if o.shape == TiledShape::Rectangle && o.rotation == 0.0 && o.bounds.width > 0.0 && o.bounds.height > 0.0 => {
            let b = o.bounds;
            Some(Ok(CollisionAdjust::new(
                b.y.round() as i32,
                (tile_h as f32 - (b.y + b.height)).round() as i32,
                b.x.round() as i32,
                (tile_w as f32 - (b.x + b.width)).round() as i32,
            )))
        }
        _ => Some(Err(())),
    }
}

impl TiledMap {
    /// Imports the map into `scene` (layers added; import a map once per scene: a second import
    /// adds its layers again) and `tilesheets` (one sheet per tile set with a grid image, keyed
    /// `<map_key>#<tile set name>`). `texture_for` hands over the texture the GAME made from a
    /// tile set's image (it decoded the file the set names; see `crate::assets::decode_texture`)
    /// and its size.
    ///
    /// Everything that would refuse the import is checked BEFORE anything is changed, and every
    /// texture is asked for before the first sheet is added, so a refusal leaves the scene and
    /// the registry as they were. Refused ([`EngineError::Unsupported`], naming the feature):
    /// staggered-isometric maps staggered along x; infinite maps other than orthogonal ones;
    /// hexagonal maps whose hexagon side is not half the tile (the engine's hexagon); a tile
    /// layer using an image-collection tile set. (Compressed layer data was refused when the map
    /// was read.)
    pub fn import_into(
        &self,
        map_key: &str,
        scene: &mut Scene,
        tilesheets: &mut TilesheetRegistry,
        texture_for: &mut TilesetTextureFn<'_>,
        options: &TiledMapImportOptions,
    ) -> Result<TiledMapImport, EngineError> {
        let mut warnings = self.warnings.clone();
        if let Some(profile) = &options.collision_profile_name {
            if profile.trim().is_empty() {
                return Err(EngineError::invalid("the collision profile name of a Tiled import must not be empty"));
            }
        }
        let wanted = |name: &str| options.layer_filter.as_ref().is_none_or(|f| f(name));
        let layers: Vec<&TiledTileLayer> = self.tile_layers().filter(|l| wanted(&l.name)).collect();

        // ---- Phase 1: everything that can refuse, nothing changed yet.
        let mut plans = Vec::with_capacity(layers.len());
        for layer in &layers {
            for (_, _, cell) in layer.occupied() {
                if let Some((_, set)) = self.tileset_for_gid(cell.gid) {
                    if set.is_image_collection() {
                        return Err(EngineError::Unsupported(format!(
                            "the tile layer \"{}\" uses the tile set \"{}\", which holds one image per tile (an image collection); \
                             only tile sets cut from one grid image are imported",
                            layer.name, set.name
                        )));
                    }
                }
            }
            let plan = grid_plan(self, layer)?;
            // The engine layer's size, checked here (the map's fields are public: a map built by
            // a game, not read from a file, may hold anything).
            let columns = layer.width.checked_add(plan.extra_columns);
            let rows = layer.height.checked_add(plan.extra_rows);
            match (columns, rows) {
                (Some(c), Some(r)) if (c as u64) * (r as u64) <= MAX_LAYER_CELLS as u64 => {}
                _ => {
                    return Err(EngineError::invalid(format!(
                        "the tile layer \"{}\" ({} x {} cells) is larger than the {MAX_LAYER_CELLS} cells an engine layer may have",
                        layer.name, layer.width, layer.height
                    )))
                }
            }
            plans.push(plan);
        }
        let mut textures = Vec::with_capacity(self.tilesets.len());
        for set in &self.tilesets {
            if set.is_image_collection() {
                textures.push(None);
                continue;
            }
            if set.columns == 0 {
                return Err(EngineError::format("Tiled map", format!("the tile set \"{}\" has no column count and no image size to work one out", set.name)));
            }
            for (what, value) in [("tilewidth", set.tile_width), ("tileheight", set.tile_height), ("spacing", set.spacing), ("margin", set.margin)] {
                if value > i16::MAX as u32 {
                    return Err(EngineError::format("Tiled map", format!("the tile set \"{}\" has {what}=\"{value}\", more than a tilesheet can hold", set.name)));
                }
            }
            let (texture, size) = texture_for(set)?;
            if size.width <= 0 || size.height <= 0 || size.width > i16::MAX as i32 || size.height > i16::MAX as i32 {
                return Err(EngineError::invalid(format!("the texture of the tile set \"{}\" has no size", set.name)));
            }
            textures.push(Some((texture, size)));
        }

        // ---- Phase 2: tilesheets.
        let mut sheet_ids: Vec<Option<TilesheetId>> = Vec::new();
        let mut sheet_keys = Vec::new();
        let mut regions = Vec::new();
        let mut used_names = BTreeSet::new();
        let mut animated: Vec<TiledAnimatedTile> = Vec::new();
        for (index, (set, tex)) in self.tilesets.iter().zip(&textures).enumerate() {
            let Some((texture, size)) = *tex else {
                warnings.push(format!("the tile set \"{}\" is an image collection (one image per tile): no tilesheet is made for it", set.name));
                sheet_ids.push(None);
                sheet_keys.push(String::new());
                regions.push(0);
                continue;
            };
            let base = if set.name.is_empty() { format!("tileset-{index}") } else { set.name.clone() };
            let mut name = base.clone();
            let mut n = 2;
            while !used_names.insert(name.clone()) {
                name = format!("{base}-{n}");
                n += 1;
            }
            let key = format!("{map_key}#{name}");
            let id = tilesheets.add(&key, texture, size);
            let sheet = tilesheets.get_mut(id).expect("just added");
            let spacing = set.spacing as i32;
            let tile_size = Size::new(set.tile_width as i32, set.tile_height as i32);
            let region = sheet.add_region(
                TILES_REGION,
                Rectangle::new(0, 0, size.width + spacing, size.height + spacing),
                tile_size,
                RegionOptions {
                    tile_padding: Spacing::new(0, 0, spacing, spacing),
                    region_margin: Spacing::uniform(set.margin as i32),
                    collision_type: collision_from_properties(&TiledProperties::default(), &set.properties).unwrap_or_default(),
                    ..RegionOptions::default()
                },
            )?;
            let r = sheet.region_at_mut(region).expect("just added");
            if r.columns() < set.columns {
                warnings.push(format!(
                    "the tile set \"{}\" says it has {} columns, but its image holds {}: tiles past the image are drawn as nothing",
                    set.name,
                    set.columns,
                    r.columns()
                ));
            }
            let mut shapes_dropped = 0;
            for tile in &set.tiles {
                let Some((fx, fy)) = set.grid_of(tile.id) else { continue };
                if options.collision_selector.is_none() {
                    if let Some(kind) = collision_from_properties(&tile.properties, &TiledProperties::default()) {
                        r.set_frame_collision_type(fx, fy, kind);
                    }
                }
                match single_box(tile, set.tile_width, set.tile_height) {
                    Some(Ok(adjust)) => r.set_frame_collision_adjust(fx, fy, adjust),
                    Some(Err(())) => shapes_dropped += 1,
                    None => {}
                }
                if !tile.animation.is_empty() {
                    let frames = tile
                        .animation
                        .iter()
                        .filter_map(|f| set.grid_of(f.tile_id).map(|(x, y)| (FrameRef { tilesheet: id, region, x, y }, f.duration_seconds)))
                        .collect();
                    animated.push(TiledAnimatedTile { tilesheet: id, local_id: tile.id, frames, cells: Vec::new() });
                }
            }
            if shapes_dropped > 0 {
                warnings.push(format!(
                    "{shapes_dropped} tile(s) of the tile set \"{}\" have collision shapes other than one plain rectangle; \
                     the engine's tile collision box is a rectangle, so those shapes are not honoured",
                    set.name
                ));
            }
            if set.tile_offset != Point::new(0, 0) {
                warnings.push(format!("the tile offset ({}, {}) of the tile set \"{}\" is not honoured", set.tile_offset.x, set.tile_offset.y, set.name));
            }
            sheet_ids.push(Some(id));
            sheet_keys.push(key);
            regions.push(region);
        }

        // ---- Phase 3: layers.
        let animated_at: HashMap<(TilesheetId, u32), usize> = animated.iter().enumerate().map(|(i, a)| ((a.tilesheet, a.local_id), i)).collect();
        let (gw, gh) = (self.tile_width as f32, self.tile_height as f32);
        let mut made = Vec::new();
        let mut names = Vec::new();
        let mut mirrored = Vec::new();
        for (layer, plan) in layers.iter().zip(&plans) {
            let declared = layer.parallax != Vector2::ONE;
            let parallax = if declared { layer.parallax.x } else { options.parallax };
            if declared && layer.parallax.x != layer.parallax.y {
                warnings.push(format!(
                    "the layer \"{}\" has parallax {} across and {} down; the engine has one parallax per layer, so {} is used",
                    layer.name, layer.parallax.x, layer.parallax.y, layer.parallax.x
                ));
            }
            let z = options.z_order_base.saturating_add(layer.document_index as i32);
            let id = scene.try_add_layer(
                layer.width + plan.extra_columns,
                layer.height + plan.extra_rows,
                LayerOptions { tile_width: gw, tile_height: gh, z_order: z, parallax, coordinate_system: plan.system },
            )?;
            let l = scene.layer_mut(id).expect("just added");
            l.set_name(Some(&layer.name));
            l.set_origin_px(plan.origin + layer.offset);
            l.set_visible(layer.visible && layer.opacity > 0.0);
            if let Some(profile) = &options.collision_profile_name {
                l.set_default_tile_collision_profile(profile);
            }
            let mut sizes_differ = false;
            let mut stray = 0;
            let mut hex_rotations = 0;
            // What each tile id points at, worked out once per id, not once per cell.
            let mut infos: HashMap<u32, Option<TiledTileInfo>> = HashMap::new();
            for (c, r, cell) in layer.occupied() {
                let raw = cell.to_raw();
                let Some(info) = infos.entry(raw).or_insert_with(|| self.tile_info(raw)).clone() else {
                    stray += 1;
                    continue;
                };
                let set = &self.tilesets[info.tileset_index];
                let Some(sheet) = sheet_ids[info.tileset_index] else { continue };
                let Some((fx, fy)) = set.grid_of(info.local_id) else { continue };
                if set.tile_width != self.tile_width || set.tile_height != self.tile_height {
                    sizes_differ = true;
                }
                let (bc, br) = plan.cell(c, r);
                let tile_ref = TileRef { layer: id, column: bc, row: br };
                let Some(tile) = l.tile_mut(bc, br) else { continue };
                tile.frame = Some(FrameRef { tilesheet: sheet, region: regions[info.tileset_index], x: fx, y: fy });
                tile.alpha = layer.opacity.clamp(0.0, 1.0);
                if let Some(tint) = layer.tint {
                    tile.tint = tint;
                }
                match cell.rotation_degrees() {
                    Some(degrees) => tile.rotation = degrees,
                    None => mirrored.push(TiledMirroredCell {
                        tile: tile_ref,
                        flip_horizontal: cell.flip_horizontal,
                        flip_vertical: cell.flip_vertical,
                        flip_diagonal: cell.flip_diagonal,
                    }),
                }
                if cell.rotated_hex_120 {
                    hex_rotations += 1;
                }
                match &options.collision_selector {
                    Some(select) => tile.collision_type = select(&info),
                    None => {
                        if let Some(kind) = collision_from_properties(&info.tile_properties, &info.tileset_properties) {
                            tile.collision_type = kind;
                            tile.collision_type_by_frame = true;
                        }
                    }
                }
                if let Some(Ok(adjust)) = set.tile(info.local_id).and_then(|t| single_box(t, set.tile_width, set.tile_height)) {
                    tile.collision_adjust = adjust;
                    tile.collision_adjust_by_frame = true;
                }
                if let Some(&i) = animated_at.get(&(sheet, info.local_id)) {
                    animated[i].cells.push(tile_ref);
                }
            }
            if sizes_differ {
                l.set_tile_art_fit(TileArtFit::NativeSizeBottomCenter);
                if self.orientation == TiledOrientation::Orthogonal {
                    warnings.push(format!(
                        "the layer \"{}\" uses tiles of another size than the map's grid: they keep their own size and stand on the \
                         bottom-centre of their cell (Tiled anchors them at the bottom-left)",
                        layer.name
                    ));
                }
            }
            if stray > 0 {
                warnings.push(format!("the layer \"{}\" has {stray} cell(s) with a tile id no tile set holds; they are left empty", layer.name));
            }
            if hex_rotations > 0 {
                warnings.push(format!("the layer \"{}\" has {hex_rotations} cell(s) rotated by 120 degrees, which is not honoured", layer.name));
            }
            made.push(id);
            names.push(layer.name.clone());
        }
        if !mirrored.is_empty() {
            warnings.push(format!(
                "{} cell(s) use a mirrored tile (one flip alone, or all three): the engine's tiles rotate but do not mirror, \
                 so they are imported unmirrored (listed in mirrored_cells)",
                mirrored.len()
            ));
        }
        let mut image_layers = Vec::new();
        for il in self.image_layers().filter(|l| wanted(&l.name)) {
            warnings.push(format!("the image layer \"{}\" is not drawn by the engine; it is handed back as data", il.name));
            image_layers.push(il.clone());
        }
        let object_groups = if options.import_object_layers { self.object_groups().filter(|g| wanted(&g.name)).cloned().collect() } else { Vec::new() };
        let coordinate_system = plans.first().map(|p| p.system).unwrap_or(match self.orientation {
            TiledOrientation::Orthogonal => CoordinateSystemType::Orthogonal,
            TiledOrientation::Isometric => CoordinateSystemType::IsometricRhombic,
            TiledOrientation::Staggered => CoordinateSystemType::IsometricAxial,
            TiledOrientation::Hexagonal if self.stagger_axis == TiledStaggerAxis::X => CoordinateSystemType::HexAxialFlatTop,
            TiledOrientation::Hexagonal => CoordinateSystemType::HexAxialPointedTop,
        });
        animated.retain(|a| !a.cells.is_empty());
        Ok(TiledMapImport {
            layers: made,
            layer_names: names,
            tilesheets: sheet_ids,
            tilesheet_keys: sheet_keys,
            object_groups,
            image_layers,
            map_size_px: map_size_px(self),
            tile_size: Size::new(self.tile_width as i32, self.tile_height as i32),
            coordinate_system,
            animated_tiles: animated,
            mirrored_cells: mirrored,
            warnings,
        })
    }

    /// [`TiledMap::import_into`] the engine's own scene manager and tilesheet registry.
    pub fn import_into_managers(
        &self,
        map_key: &str,
        managers: &mut Managers,
        scene: SceneId,
        texture_for: &mut TilesetTextureFn<'_>,
        options: &TiledMapImportOptions,
    ) -> Result<TiledMapImport, EngineError> {
        let Managers { scenes, tilesheets, .. } = managers;
        let scene = scenes.scene_mut(scene).ok_or_else(|| EngineError::not_found(format!("the scene {scene:?}")))?;
        self.import_into(map_key, scene, tilesheets, texture_for, options)
    }
}

/// The cell of a Tiled map's tile layer cell after import (the remapping staggered and
/// even-staggered hexagonal maps need), for a game that places things by Tiled cell.
pub fn engine_cell(map: &TiledMap, layer: &TiledTileLayer, column: u32, row: u32) -> Result<Point, EngineError> {
    let (c, r) = grid_plan(map, layer)?.cell(column, row);
    Ok(Point::new(c, r))
}
