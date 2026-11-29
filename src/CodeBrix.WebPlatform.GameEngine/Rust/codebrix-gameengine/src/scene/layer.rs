//! [`SceneLayer`]: a grid of tiles in one coordinate system, or a PIXEL LAYER with no grid.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use super::coordinates::{self, CardinalDirection, CellRange, CoordinateSystemType};
use super::tile::SceneLayerTile;
use super::wrapping::{self, WrapPeriods};
use crate::error::EngineError;
use crate::handle::Handle;
use crate::ids::LayerId;
use crate::math::{Color, Point, RectangleF, SizeF, Vector2};
use crate::value_bag::TypedValueBag;

/// The next free layer index. Layer ids are unique in the whole program (not only in their
/// scene), so sprites, particles and lights can name a layer by its id alone.
static NEXT_LAYER_INDEX: AtomicU32 = AtomicU32::new(0);

fn fresh_layer_id() -> LayerId {
    Handle::from_parts(NEXT_LAYER_INDEX.fetch_add(1, Ordering::Relaxed), 0)
}

fn note_layer_id(id: LayerId) {
    NEXT_LAYER_INDEX.fetch_max(id.index().saturating_add(1), Ordering::Relaxed);
}

/// The next tile revision (unique in the program, so a revision never repeats between two layer
/// objects, even ones with the same id).
static NEXT_TILE_REVISION: AtomicU64 = AtomicU64::new(1);

fn fresh_tile_revision() -> u64 {
    NEXT_TILE_REVISION.fetch_add(1, Ordering::Relaxed)
}

/// The most cells a layer may have (2048 x 2048). A tile is about a hundred bytes, so this is
/// already some 400 MB of tiles - more than a WebAssembly page can usually spare; a larger grid
/// is refused ([`SceneLayer::try_new`], [`SceneLayer::resize`]) instead of overflowing or failing
/// to allocate.
pub const MAX_LAYER_CELLS: usize = 1 << 22;

/// How many single-tile changes a layer logs for its observers (the collision sync) before it
/// gives up the list and starts a new revision (observers then re-read the whole layer once).
pub const MAX_TILE_CHANGE_LOG: usize = 8192;

fn checked_cell_count(columns: u32, rows: u32) -> Result<usize, EngineError> {
    (columns as usize)
        .checked_mul(rows as usize)
        .filter(|n| *n <= MAX_LAYER_CELLS)
        .ok_or_else(|| EngineError::invalid(format!("A layer of {columns} x {rows} cells is larger than the {MAX_LAYER_CELLS} cells a layer may have.")))
}

/// The name of the default collision profile of a layer's fixed tiles (the .NET
/// `DefaultTileCollisionProfile` default).
pub const DEFAULT_TILE_COLLISION_PROFILE: &str = "World";

/// How a tile's art is placed in its cell. Not in .NET (which draws tile art into the cell).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TileArtFit {
    /// The art is stretched over the cell's bounding box (the tile size). The default.
    #[default]
    FillCell,
    /// The art keeps its own size and stands on the bottom-centre of the cell's bounding box -
    /// for isometric blocks and walls taller than the tile.
    NativeSizeBottomCenter,
}

/// The defaulted arguments of [`SceneLayer::new`] and `Scene::add_layer_with` (the .NET
/// `AddLayer` defaults: 32 x 32 tiles, z order 0, parallax 1, orthogonal).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayerOptions {
    /// The tile width in world pixels.
    pub tile_width: f32,
    /// The tile height in world pixels.
    pub tile_height: f32,
    /// Lower draws behind.
    pub z_order: i32,
    /// 1 moves with the camera; less is a background, more a foreground.
    pub parallax: f32,
    /// The coordinate system.
    pub coordinate_system: CoordinateSystemType,
}

impl Default for LayerOptions {
    fn default() -> Self {
        LayerOptions { tile_width: 32.0, tile_height: 32.0, z_order: 0, parallax: 1.0, coordinate_system: CoordinateSystemType::Orthogonal }
    }
}

/// How a layer's debug overlays are drawn (grid lines and collision boxes). Not in .NET, which
/// has fixed colours.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayerDebugStyle {
    /// The colour of grid lines (default white at about 40%).
    pub grid_color: Color,
    /// The thickness of grid lines in screen pixels (default 1).
    pub grid_thickness: f32,
    /// The outline colour of blocking collision boxes (default red).
    pub blocking_color: Color,
    /// The outline colour of trigger collision boxes (default yellow).
    pub trigger_color: Color,
    /// The thickness of collision-box outlines in screen pixels (default 1).
    pub box_thickness: f32,
}

impl Default for LayerDebugStyle {
    fn default() -> Self {
        LayerDebugStyle {
            grid_color: Color::from_rgba(255, 255, 255, 100),
            grid_thickness: 1.0,
            blocking_color: Color::RED,
            trigger_color: Color::YELLOW,
            box_thickness: 1.0,
        }
    }
}

/// The default fog colour (pale blue, about half transparent).
pub const DEFAULT_FOG_COLOR: Color = Color::from_rgba(220, 230, 255, 120);

fn usable_size(v: f32) -> bool {
    v.is_finite() && v > 0.0
}

/// One layer of a scene (the .NET `SceneLayer`): a `columns x rows` grid of
/// [`SceneLayerTile`]s in one [`CoordinateSystemType`], or a PIXEL LAYER (no grid: one cell the
/// size of the layer, for a game that has no tile map - sprites, particles and lights still live
/// on it).
///
/// TILE ACCESS ([`tile`](Self::tile)) is bounds-checked and NEVER wraps; on a periodic layer use
/// [`resolve_wrapped_tile`](Self::resolve_wrapped_tile) or [`wrap_grid`](Self::wrap_grid)
/// first. Every property is readable and settable (getters and `set_*`), so a developer's own
/// save can rebuild a layer exactly ([`set_id`](Self::set_id) restores its id).
///
/// TILE CHANGES ARE OBSERVABLE: every mutable access to one tile ([`tile_mut`](Self::tile_mut)
/// and the methods built on it) is logged, and every change to the grid as a whole (size, tile
/// size, coordinate system, origin, wrapping, the default collision profile, `tiles_mut`, `fill`,
/// `clear_tiles`, a new id, a clone) starts a new [`tile_revision`](Self::tile_revision). The
/// engine's tile-collider sync reads this, so a step costs the tiles that changed, not the map.
#[derive(Debug)]
pub struct SceneLayer {
    id: LayerId,
    name: Option<String>,
    columns: u32,
    rows: u32,
    tile_size: SizeF,
    z_order: i32,
    parallax: f32,
    visible: bool,
    coordinate_system: CoordinateSystemType,
    pixel_layer: bool,
    wrap_horizontally: bool,
    wrap_vertically: bool,
    origin_px: Vector2,
    show_grid_lines: bool,
    show_collision_boxes: bool,
    default_tile_collision_profile: String,
    tile_art_fit: TileArtFit,
    fog_color: Color,
    debug_style: LayerDebugStyle,
    tiles: Vec<SceneLayerTile>,
    value_bag: TypedValueBag,
    tile_revision: u64,
    change_log: Vec<u32>,
    change_log_start: u64,
}

impl Clone for SceneLayer {
    /// A copy with a NEW tile revision (an observer never takes the copy for the original).
    fn clone(&self) -> Self {
        SceneLayer {
            id: self.id,
            name: self.name.clone(),
            columns: self.columns,
            rows: self.rows,
            tile_size: self.tile_size,
            z_order: self.z_order,
            parallax: self.parallax,
            visible: self.visible,
            coordinate_system: self.coordinate_system,
            pixel_layer: self.pixel_layer,
            wrap_horizontally: self.wrap_horizontally,
            wrap_vertically: self.wrap_vertically,
            origin_px: self.origin_px,
            show_grid_lines: self.show_grid_lines,
            show_collision_boxes: self.show_collision_boxes,
            default_tile_collision_profile: self.default_tile_collision_profile.clone(),
            tile_art_fit: self.tile_art_fit,
            fog_color: self.fog_color,
            debug_style: self.debug_style,
            tiles: self.tiles.clone(),
            value_bag: self.value_bag.clone(),
            tile_revision: fresh_tile_revision(),
            change_log: Vec::new(),
            change_log_start: self.change_log_start + self.change_log.len() as u64,
        }
    }
}

impl SceneLayer {
    /// A tile layer of `columns x rows` empty tiles, with a new id. A tile width or height that is
    /// not a finite number above zero is replaced by 32 (and logged); a parallax that is not
    /// finite by 1. A grid of more than [`MAX_LAYER_CELLS`] cells is REFUSED: the layer is made
    /// with no cells (0 x 0) and the refusal is logged as an error - use
    /// [`try_new`](Self::try_new) to get the error instead.
    pub fn new(columns: u32, rows: u32, options: LayerOptions) -> SceneLayer {
        match SceneLayer::try_new(columns, rows, options) {
            Ok(layer) => layer,
            Err(e) => {
                crate::logging::log(crate::logging::LogLevel::Error, &format!("{e} The layer is made with no cells."));
                SceneLayer::try_new(0, 0, options).expect("an empty layer always fits")
            }
        }
    }

    /// A tile layer of `columns x rows` empty tiles, or an error when the grid has more than
    /// [`MAX_LAYER_CELLS`] cells (as [`new`](Self::new) otherwise). Not in .NET.
    pub fn try_new(columns: u32, rows: u32, options: LayerOptions) -> Result<SceneLayer, EngineError> {
        let count = checked_cell_count(columns, rows)?;
        let mut width = options.tile_width;
        let mut height = options.tile_height;
        if !usable_size(width) || !usable_size(height) {
            crate::logging::warn(&format!("A layer's tile size {width} x {height} is not usable; 32 x 32 is used instead."));
            if !usable_size(width) {
                width = 32.0;
            }
            if !usable_size(height) {
                height = 32.0;
            }
        }
        Ok(SceneLayer {
            id: fresh_layer_id(),
            name: None,
            columns,
            rows,
            tile_size: SizeF::new(width, height),
            z_order: options.z_order,
            parallax: if options.parallax.is_finite() { options.parallax } else { 1.0 },
            visible: true,
            coordinate_system: options.coordinate_system,
            pixel_layer: false,
            wrap_horizontally: false,
            wrap_vertically: false,
            origin_px: Vector2::ZERO,
            show_grid_lines: false,
            show_collision_boxes: false,
            default_tile_collision_profile: DEFAULT_TILE_COLLISION_PROFILE.to_string(),
            tile_art_fit: TileArtFit::FillCell,
            fog_color: DEFAULT_FOG_COLOR,
            debug_style: LayerDebugStyle::default(),
            tiles: vec![SceneLayerTile::default(); count],
            value_bag: TypedValueBag::default(),
            tile_revision: fresh_tile_revision(),
            change_log: Vec::new(),
            change_log_start: 0,
        })
    }

    // ---- change tracking ----------------------------------------------------------------

    /// The layer's tile revision: it changes whenever the grid changes as a whole (see the type's
    /// documentation); single-tile changes are listed by
    /// [`tile_changes_since`](Self::tile_changes_since) instead. Unique in the program. Not in .NET.
    pub fn tile_revision(&self) -> u64 {
        self.tile_revision
    }

    /// How many single-tile changes have been logged, ever (an observer keeps this number and
    /// asks for the changes since it). Not in .NET.
    pub fn tile_change_count(&self) -> u64 {
        self.change_log_start + self.change_log.len() as u64
    }

    /// The cells (row-major indices) touched since an observer read `count` (from
    /// [`tile_change_count`](Self::tile_change_count)) in this same revision; `None` when the log
    /// no longer reaches back that far (re-read the whole layer). A cell may be listed more than
    /// once. Not in .NET.
    pub fn tile_changes_since(&self, count: u64) -> Option<&[u32]> {
        let from = count.checked_sub(self.change_log_start)?;
        let from = usize::try_from(from).ok()?;
        self.change_log.get(from..)
    }

    fn note_tile_change(&mut self, index: usize) {
        if self.change_log.len() >= MAX_TILE_CHANGE_LOG {
            self.new_tile_revision();
        } else {
            self.change_log.push(index as u32);
        }
    }

    fn new_tile_revision(&mut self) {
        self.tile_revision = fresh_tile_revision();
        self.change_log_start += self.change_log.len() as u64;
        self.change_log.clear();
    }

    /// A PIXEL LAYER of `width_px x height_px` world pixels (the .NET `AddPixelLayer`): one
    /// orthogonal cell the size of the layer, so grid conversions keep working (a grid position
    /// is a FRACTION of the layer) and `tile_size` reports the layer's size. It draws no tiles.
    pub fn new_pixel(width_px: f32, height_px: f32, z_order: i32, parallax: f32) -> SceneLayer {
        let mut layer = SceneLayer::new(1, 1, LayerOptions { tile_width: width_px, tile_height: height_px, z_order, parallax, ..LayerOptions::default() });
        layer.pixel_layer = true;
        layer
    }

    /// The layer's id (unique in the program).
    pub fn id(&self) -> LayerId {
        self.id
    }

    /// Gives the layer a known id (for a developer's own save; later new layers never reuse it).
    /// Change it only before the layer goes into a scene.
    pub fn set_id(&mut self, id: LayerId) {
        note_layer_id(id);
        self.id = id;
        self.new_tile_revision();
    }

    /// The game's name for the layer, if any. Not in .NET.
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// Names the layer (or clears the name).
    pub fn set_name(&mut self, name: Option<&str>) {
        self.name = name.map(str::to_string);
    }

    /// The number of columns.
    pub fn columns(&self) -> u32 {
        self.columns
    }

    /// The number of rows.
    pub fn rows(&self) -> u32 {
        self.rows
    }

    /// The number of cells.
    pub fn cell_count(&self) -> usize {
        self.tiles.len()
    }

    /// Changes the grid's size; tiles inside both the old and the new size keep their place, new
    /// cells are empty. A pixel layer always has one cell, and a grid may have at most
    /// [`MAX_LAYER_CELLS`] cells (both refused with an error, nothing changed).
    pub fn resize(&mut self, columns: u32, rows: u32) -> Result<(), EngineError> {
        if self.pixel_layer {
            return Err(EngineError::InvalidState("A pixel layer has no grid to resize; change its size with set_tile_size.".into()));
        }
        let count = checked_cell_count(columns, rows)?;
        self.new_tile_revision();
        let mut tiles = vec![SceneLayerTile::default(); count];
        for r in 0..rows.min(self.rows) {
            for c in 0..columns.min(self.columns) {
                tiles[r as usize * columns as usize + c as usize] = std::mem::take(&mut self.tiles[r as usize * self.columns as usize + c as usize]);
            }
        }
        self.columns = columns;
        self.rows = rows;
        self.tiles = tiles;
        Ok(())
    }

    /// The tile size in world pixels (a pixel layer's size).
    pub fn tile_size(&self) -> SizeF {
        self.tile_size
    }

    /// The tile width.
    pub fn tile_width(&self) -> f32 {
        self.tile_size.width
    }

    /// The tile height.
    pub fn tile_height(&self) -> f32 {
        self.tile_size.height
    }

    /// Sets the tile size (a pixel layer's size); both must be finite and above zero.
    pub fn set_tile_size(&mut self, width: f32, height: f32) -> Result<(), EngineError> {
        if !usable_size(width) || !usable_size(height) {
            return Err(EngineError::invalid(format!("A tile size must be finite and above zero; {width} x {height} is not.")));
        }
        self.tile_size = SizeF::new(width, height);
        self.new_tile_revision();
        Ok(())
    }

    /// The z order (lower draws behind).
    pub fn z_order(&self) -> i32 {
        self.z_order
    }

    /// Sets the z order.
    pub fn set_z_order(&mut self, z_order: i32) {
        self.z_order = z_order;
    }

    /// The parallax factor (1 moves with the camera; less is a background, more a foreground).
    pub fn parallax(&self) -> f32 {
        self.parallax
    }

    /// Sets the parallax factor; it must be finite (0 is allowed: the layer stays put on screen).
    pub fn set_parallax(&mut self, parallax: f32) -> Result<(), EngineError> {
        if !parallax.is_finite() {
            return Err(EngineError::invalid("A parallax factor must be a finite number."));
        }
        self.parallax = parallax;
        Ok(())
    }

    /// Whether the layer is drawn (default true).
    pub fn visible(&self) -> bool {
        self.visible
    }

    /// Shows or hides the layer.
    pub fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
    }

    /// The coordinate system.
    pub fn coordinate_system(&self) -> CoordinateSystemType {
        self.coordinate_system
    }

    /// Sets the coordinate system. A pixel layer is always orthogonal (anything else is refused).
    pub fn set_coordinate_system(&mut self, kind: CoordinateSystemType) -> Result<(), EngineError> {
        if self.pixel_layer && kind != CoordinateSystemType::Orthogonal {
            return Err(EngineError::InvalidState("A pixel layer is always orthogonal.".into()));
        }
        self.coordinate_system = kind;
        self.new_tile_revision();
        Ok(())
    }

    /// Whether this is a pixel layer (the .NET `IsPixelLayer`).
    pub fn is_pixel_layer(&self) -> bool {
        self.pixel_layer
    }

    /// Whether the COLUMN axis repeats (default false).
    pub fn wrap_horizontally(&self) -> bool {
        self.wrap_horizontally
    }

    /// Makes the column axis periodic or not (checked at the first operational use, not here).
    pub fn set_wrap_horizontally(&mut self, wrap: bool) {
        if self.wrap_horizontally != wrap {
            self.wrap_horizontally = wrap;
            self.new_tile_revision();
        }
    }

    /// Whether the ROW axis repeats (default false).
    pub fn wrap_vertically(&self) -> bool {
        self.wrap_vertically
    }

    /// Makes the row axis periodic or not.
    pub fn set_wrap_vertically(&mut self, wrap: bool) {
        if self.wrap_vertically != wrap {
            self.wrap_vertically = wrap;
            self.new_tile_revision();
        }
    }

    /// Whether either axis repeats.
    pub fn is_wrapping(&self) -> bool {
        self.wrap_horizontally || self.wrap_vertically
    }

    /// The world position of the anchor of tile (0, 0) (the .NET `OriginPx`).
    pub fn origin_px(&self) -> Vector2 {
        self.origin_px
    }

    /// Moves the layer's origin.
    pub fn set_origin_px(&mut self, origin: Vector2) {
        if self.origin_px != origin {
            self.origin_px = origin;
            self.new_tile_revision();
        }
    }

    /// Whether grid lines are drawn (a debug overlay; default false).
    pub fn show_grid_lines(&self) -> bool {
        self.show_grid_lines
    }

    /// Shows or hides the grid lines.
    pub fn set_show_grid_lines(&mut self, show: bool) {
        self.show_grid_lines = show;
    }

    /// Whether the tiles' collision boxes are drawn (a debug overlay; default false).
    pub fn show_collision_boxes(&self) -> bool {
        self.show_collision_boxes
    }

    /// Shows or hides the collision boxes.
    pub fn set_show_collision_boxes(&mut self, show: bool) {
        self.show_collision_boxes = show;
    }

    /// The collision profile of tiles that name none ("World" by default).
    pub fn default_tile_collision_profile(&self) -> &str {
        &self.default_tile_collision_profile
    }

    /// Sets the default tile collision profile.
    pub fn set_default_tile_collision_profile(&mut self, name: &str) {
        if self.default_tile_collision_profile != name {
            self.default_tile_collision_profile = name.to_string();
            self.new_tile_revision();
        }
    }

    /// The profile a cell's tile collides with: its own, else the layer's default. `None` outside
    /// the grid.
    pub fn effective_collision_profile(&self, column: i32, row: i32) -> Option<&str> {
        self.tile(column, row).map(|t| t.effective_collision_profile(&self.default_tile_collision_profile))
    }

    /// How tile art is placed in its cell.
    pub fn tile_art_fit(&self) -> TileArtFit {
        self.tile_art_fit
    }

    /// Sets how tile art is placed in its cell.
    pub fn set_tile_art_fit(&mut self, fit: TileArtFit) {
        self.tile_art_fit = fit;
    }

    /// The colour drawn over tiles whose `fog` is set.
    pub fn fog_color(&self) -> Color {
        self.fog_color
    }

    /// Sets the fog colour.
    pub fn set_fog_color(&mut self, color: Color) {
        self.fog_color = color;
    }

    /// The style of the debug overlays.
    pub fn debug_style(&self) -> LayerDebugStyle {
        self.debug_style
    }

    /// Sets the style of the debug overlays.
    pub fn set_debug_style(&mut self, style: LayerDebugStyle) {
        self.debug_style = style;
    }

    /// The layer's value bag (the game's own per-layer data).
    pub fn value_bag(&self) -> &TypedValueBag {
        &self.value_bag
    }

    /// The layer's value bag, to change.
    pub fn value_bag_mut(&mut self) -> &mut TypedValueBag {
        &mut self.value_bag
    }

    // ---- tiles --------------------------------------------------------------------------

    /// Whether a cell is inside the grid.
    pub fn contains_cell(&self, column: i32, row: i32) -> bool {
        column >= 0 && row >= 0 && (column as u32) < self.columns && (row as u32) < self.rows
    }

    fn index(&self, column: i32, row: i32) -> Option<usize> {
        if self.contains_cell(column, row) {
            Some(row as usize * self.columns as usize + column as usize)
        } else {
            None
        }
    }

    /// The tile of a cell, or `None` outside the grid (the .NET indexer: bounds-checked, never
    /// wraps).
    pub fn tile(&self, column: i32, row: i32) -> Option<&SceneLayerTile> {
        self.index(column, row).and_then(|i| self.tiles.get(i))
    }

    /// The tile of a cell, to change (the access is logged as a change: see the type's
    /// documentation).
    pub fn tile_mut(&mut self, column: i32, row: i32) -> Option<&mut SceneLayerTile> {
        let i = self.index(column, row)?;
        self.note_tile_change(i);
        self.tiles.get_mut(i)
    }

    /// The tile of a cell given as a point (column, row).
    pub fn tile_at(&self, cell: Point) -> Option<&SceneLayerTile> {
        self.tile(cell.x, cell.y)
    }

    /// The tile of a cell given as a point, to change.
    pub fn tile_at_mut(&mut self, cell: Point) -> Option<&mut SceneLayerTile> {
        self.tile_mut(cell.x, cell.y)
    }

    /// Replaces a cell's tile; false (and nothing changes) outside the grid.
    pub fn set_tile(&mut self, column: i32, row: i32, tile: SceneLayerTile) -> bool {
        match self.tile_mut(column, row) {
            Some(t) => {
                *t = tile;
                true
            }
            None => false,
        }
    }

    /// Every cell and its tile, row by row.
    pub fn tiles(&self) -> impl Iterator<Item = (Point, &SceneLayerTile)> + '_ {
        let columns = self.columns.max(1) as usize;
        self.tiles.iter().enumerate().map(move |(i, t)| (Point::new((i % columns) as i32, (i / columns) as i32), t))
    }

    /// Every cell and its tile, row by row, to change (starts a new tile revision).
    pub fn tiles_mut(&mut self) -> impl Iterator<Item = (Point, &mut SceneLayerTile)> + '_ {
        self.new_tile_revision();
        let columns = self.columns.max(1) as usize;
        self.tiles.iter_mut().enumerate().map(move |(i, t)| (Point::new((i % columns) as i32, (i / columns) as i32), t))
    }

    /// Sets every cell to a copy of `tile`.
    pub fn fill(&mut self, tile: &SceneLayerTile) {
        self.new_tile_revision();
        for t in &mut self.tiles {
            *t = tile.clone();
        }
    }

    /// Empties every cell.
    pub fn clear_tiles(&mut self) {
        self.new_tile_revision();
        for t in &mut self.tiles {
            t.clear();
        }
    }

    // ---- coordinates --------------------------------------------------------------------

    /// The world anchor (top-left of the tile's bounding box) of a grid position (fractions
    /// allowed), origin included (the .NET `GridToWorldPx`).
    pub fn grid_to_world_px(&self, grid: Vector2) -> Vector2 {
        coordinates::grid_to_world_px(self.coordinate_system, grid, self.tile_size) + self.origin_px
    }

    /// The grid position whose anchor is a world point (the exact inverse of
    /// [`grid_to_world_px`](Self::grid_to_world_px); the .NET `WorldPxToGrid`). On a pixel layer,
    /// the fraction of the layer: give a sprite this position to place it by pixel.
    pub fn world_px_to_grid(&self, world: Vector2) -> Vector2 {
        coordinates::world_px_to_grid(self.coordinate_system, world - self.origin_px, self.tile_size)
    }

    /// The cell whose footprint contains a world point (the cell a pointer picks); not
    /// bounds-checked (see [`cell_at_world_px`](Self::cell_at_world_px)).
    pub fn world_px_to_cell(&self, world: Vector2) -> Point {
        coordinates::world_px_to_cell(self.coordinate_system, world - self.origin_px, self.tile_size)
    }

    /// The cell under a world point inside the grid - on a periodic layer, the canonical cell of
    /// the image under the point - or `None`.
    pub fn cell_at_world_px(&self, world: Vector2) -> Option<Point> {
        let cell = self.world_px_to_cell(world);
        self.resolve_wrapped_cell(cell.x, cell.y)
    }

    /// A cell's bounding box in world pixels (the box its art is drawn into).
    pub fn cell_bounds_world_px(&self, cell: Point) -> RectangleF {
        coordinates::cell_bounds(self.coordinate_system, cell, self.tile_size).offset(self.origin_px)
    }

    /// The centre of a cell in world pixels.
    pub fn cell_center_world_px(&self, cell: Point) -> Vector2 {
        self.cell_bounds_world_px(cell).center()
    }

    /// The corners of a cell's footprint in world pixels, clockwise from the top-left.
    pub fn cell_footprint_world_px(&self, cell: Point) -> Vec<Vector2> {
        coordinates::cell_footprint(self.coordinate_system, cell, self.tile_size).into_iter().map(|p| p + self.origin_px).collect()
    }

    /// The world bounds of the whole layer (the .NET `GetLayerBoundsPx`; a pixel layer's size).
    pub fn layer_bounds_world_px(&self) -> RectangleF {
        coordinates::layer_bounds(self.coordinate_system, self.columns, self.rows, self.tile_size).offset(self.origin_px)
    }

    /// The neighbour of a cell in a direction (the .NET `GetAdjacentTile`), inside the grid, or
    /// `None`. Adjacency FOLLOWS the enabled wrapping axes (the canonical cell is given).
    pub fn adjacent_tile(&self, cell: Point, direction: CardinalDirection) -> Option<Point> {
        let n = coordinates::adjacent_cell(self.coordinate_system, cell, direction)?;
        self.resolve_wrapped_cell(n.x, n.y)
    }

    /// The range of grid cells whose bounding boxes may meet a world rectangle, clamped to the
    /// grid (`None` when none can). Wrapping is not applied: for a periodic layer, ask per
    /// image with the rectangle moved by each of [`wrapped_offsets`](Self::wrapped_offsets).
    pub fn visible_cells(&self, world: RectangleF) -> Option<CellRange> {
        coordinates::cell_range_for_world_rect(self.coordinate_system, world.offset(-self.origin_px), self.tile_size)?.clamped_to(self.columns, self.rows)
    }

    // ---- wrapping -----------------------------------------------------------------------

    /// The validated period vectors of the wrapped axes (see [`crate::scene::wrapping`]); an
    /// error names a bad configuration (odd hex count, empty layer, ...).
    pub fn wrap_periods(&self) -> Result<WrapPeriods, EngineError> {
        wrapping::wrap_periods(self.coordinate_system, self.columns, self.rows, self.tile_size, self.wrap_horizontally, self.wrap_vertically)
    }

    /// The canonical cell of a cell: the ENABLED axes floor-modded into the grid; `None` when a
    /// disabled axis is out of range.
    pub fn resolve_wrapped_cell(&self, column: i32, row: i32) -> Option<Point> {
        let c = if self.wrap_horizontally { wrapping::floor_mod_i32(column, self.columns) } else { column };
        let r = if self.wrap_vertically { wrapping::floor_mod_i32(row, self.rows) } else { row };
        if self.contains_cell(c, r) {
            Some(Point::new(c, r))
        } else {
            None
        }
    }

    /// The canonical tile of a cell (the .NET `ResolveWrappedTile`): floor-mods the ENABLED axes
    /// only, and still gives `None` for an out-of-range disabled axis.
    pub fn resolve_wrapped_tile(&self, column: i32, row: i32) -> Option<&SceneLayerTile> {
        let cell = self.resolve_wrapped_cell(column, row)?;
        self.tile_at(cell)
    }

    /// The canonical tile of a cell, to change.
    pub fn resolve_wrapped_tile_mut(&mut self, column: i32, row: i32) -> Option<&mut SceneLayerTile> {
        let cell = self.resolve_wrapped_cell(column, row)?;
        self.tile_at_mut(cell)
    }

    /// A grid position with the ENABLED axes floor-modded into the grid, fractions kept (the
    /// .NET `WrapGrid`); unchanged when neither axis wraps. A non-finite value, or a periodic
    /// layer that breaks the period rules, is an error.
    pub fn wrap_grid(&self, grid: Vector2) -> Result<Vector2, EngineError> {
        if !grid.is_finite() {
            return Err(EngineError::invalid(format!("A grid position must be finite; {grid:?} is not.")));
        }
        if !self.is_wrapping() {
            return Ok(grid);
        }
        self.wrap_periods()?;
        let x = if self.wrap_horizontally { wrapping::floor_mod_f32(grid.x, self.columns as f32) } else { grid.x };
        let y = if self.wrap_vertically { wrapping::floor_mod_f32(grid.y, self.rows as f32) } else { grid.y };
        Ok(Vector2::new(x, y))
    }

    /// The world translations whose copies of `content` (world bounds of something on this
    /// layer) intersect `query` (the .NET `GetWrappedOffsets`). `[ZERO]` or nothing on a layer
    /// that does not wrap.
    pub fn wrapped_offsets(&self, content: RectangleF, query: RectangleF) -> Result<Vec<Vector2>, EngineError> {
        let periods = self.wrap_periods()?;
        wrapping::wrapped_offsets(&periods, content, query)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collision::TileCollisionType;
    use crate::ids::FrameRef;

    fn frame(x: u32) -> FrameRef {
        FrameRef { tilesheet: Handle::from_parts(0, 0), region: 0, x, y: 0 }
    }

    fn layer(columns: u32, rows: u32) -> SceneLayer {
        SceneLayer::new(columns, rows, LayerOptions { tile_width: 64.0, tile_height: 32.0, ..LayerOptions::default() })
    }

    #[test]
    fn ids_are_unique_and_restorable() {
        let a = layer(1, 1);
        let b = layer(1, 1);
        assert_ne!(a.id(), b.id());
        let mut c = layer(1, 1);
        let far = Handle::from_parts(c.id().index() + 1000, 0);
        c.set_id(far);
        assert_eq!(c.id(), far);
        assert!(layer(1, 1).id().index() > far.index());
    }

    #[test]
    fn defaults_follow_dotnet() {
        let l = SceneLayer::new(8, 8, LayerOptions::default());
        assert_eq!(l.tile_size(), SizeF::new(32.0, 32.0));
        assert_eq!(l.z_order(), 0);
        assert_eq!(l.parallax(), 1.0);
        assert!(l.visible());
        assert!(!l.is_pixel_layer() && !l.wrap_horizontally() && !l.wrap_vertically());
        assert!(!l.show_grid_lines() && !l.show_collision_boxes());
        assert_eq!(l.default_tile_collision_profile(), "World");
        assert_eq!(l.cell_count(), 64);
        assert_eq!(l.coordinate_system(), CoordinateSystemType::Orthogonal);
    }

    #[test]
    fn bad_sizes_and_parallax_are_replaced_or_refused() {
        let l = SceneLayer::new(2, 2, LayerOptions { tile_width: f32::NAN, tile_height: -3.0, parallax: f32::INFINITY, ..LayerOptions::default() });
        assert_eq!(l.tile_size(), SizeF::new(32.0, 32.0));
        assert_eq!(l.parallax(), 1.0);
        let mut l = layer(2, 2);
        assert!(l.set_tile_size(0.0, 5.0).is_err());
        assert!(l.set_tile_size(5.0, f32::NAN).is_err());
        assert_eq!(l.tile_size(), SizeF::new(64.0, 32.0));
        assert!(l.set_parallax(f32::NAN).is_err());
        assert!(l.set_parallax(0.0).is_ok());
    }

    #[test]
    fn tile_access_is_bounds_checked_and_never_wraps() {
        let mut l = layer(3, 2);
        l.set_wrap_horizontally(true);
        assert!(l.tile(0, 0).is_some());
        assert!(l.tile(2, 1).is_some());
        assert!(l.tile(3, 0).is_none());
        assert!(l.tile(-1, 0).is_none());
        assert!(l.tile(0, 2).is_none());
        assert!(l.set_tile(1, 1, SceneLayerTile::with_frame(frame(7))));
        assert!(!l.set_tile(9, 9, SceneLayerTile::default()));
        assert_eq!(l.tile_at(Point::new(1, 1)).unwrap().frame, Some(frame(7)));
        let cells: Vec<Point> = l.tiles().map(|(p, _)| p).collect();
        assert_eq!(cells.len(), 6);
        assert_eq!(cells[4], Point::new(1, 1));
        l.fill(&SceneLayerTile::with_frame(frame(1)));
        assert!(l.tiles().all(|(_, t)| t.frame == Some(frame(1))));
        l.clear_tiles();
        assert!(l.tiles().all(|(_, t)| t.frame.is_none()));
    }

    #[test]
    fn resize_keeps_overlapping_tiles() {
        let mut l = layer(3, 3);
        l.tile_mut(2, 2).unwrap().frame = Some(frame(2));
        l.tile_mut(1, 0).unwrap().frame = Some(frame(1));
        l.resize(2, 4).unwrap();
        assert_eq!((l.columns(), l.rows()), (2, 4));
        assert_eq!(l.tile(1, 0).unwrap().frame, Some(frame(1)));
        assert!(l.tile(2, 2).is_none());
        assert!(l.tile(1, 3).unwrap().frame.is_none());
        l.resize(0, 0).unwrap();
        assert_eq!(l.cell_count(), 0);
        assert!(l.layer_bounds_world_px().is_empty());
        let mut p = SceneLayer::new_pixel(100.0, 50.0, 0, 1.0);
        assert!(p.resize(2, 2).is_err());
    }

    #[test]
    fn the_dotnet_wrapping_examples() {
        // 'world' is a 100-column, 80-row layer.
        let mut world = SceneLayer::new(100, 80, LayerOptions::default());
        world.tile_mut(99, 0).unwrap().frame = Some(frame(5));
        assert!(world.resolve_wrapped_tile(-1, 80).is_none());
        world.set_wrap_horizontally(true);
        world.set_wrap_vertically(true);
        assert_eq!(world.resolve_wrapped_tile(-1, 80).unwrap().frame, Some(frame(5)));
        assert_eq!(world.resolve_wrapped_cell(-1, 80), Some(Point::new(99, 0)));
        assert_eq!(world.wrap_grid(Vector2::new(101.0, -1.0)).unwrap(), Vector2::new(1.0, 79.0));
        assert_eq!(world.wrap_grid(Vector2::new(100.5, 2.25)).unwrap(), Vector2::new(0.5, 2.25));
        assert!(world.wrap_grid(Vector2::new(f32::NAN, 0.0)).is_err());
        // Only enabled axes wrap.
        world.set_wrap_vertically(false);
        assert!(world.resolve_wrapped_tile(-1, 80).is_none());
        assert_eq!(world.resolve_wrapped_cell(-1, 79), Some(Point::new(99, 79)));
        assert_eq!(world.wrap_grid(Vector2::new(101.0, -1.0)).unwrap(), Vector2::new(1.0, -1.0));
        world.set_wrap_horizontally(false);
        assert_eq!(world.wrap_grid(Vector2::new(101.0, -1.0)).unwrap(), Vector2::new(101.0, -1.0));
    }

    #[test]
    fn bad_wrapping_is_reported_at_use() {
        let mut l = SceneLayer::new(5, 4, LayerOptions { coordinate_system: CoordinateSystemType::HexAxialFlatTop, ..LayerOptions::default() });
        l.set_wrap_horizontally(true);
        assert!(l.wrap_periods().is_err());
        assert!(l.wrap_grid(Vector2::new(1.0, 1.0)).is_err());
        assert!(l.wrapped_offsets(RectangleF::new(0.0, 0.0, 1.0, 1.0), RectangleF::new(0.0, 0.0, 1.0, 1.0)).is_err());
        // Grid-only lookups still work.
        assert!(l.resolve_wrapped_tile(-1, 0).is_some());
    }

    #[test]
    fn adjacency_follows_wrapping() {
        let mut l = layer(4, 3);
        assert_eq!(l.adjacent_tile(Point::new(0, 0), CardinalDirection::West), None);
        assert_eq!(l.adjacent_tile(Point::new(0, 0), CardinalDirection::East), Some(Point::new(1, 0)));
        l.set_wrap_horizontally(true);
        assert_eq!(l.adjacent_tile(Point::new(0, 0), CardinalDirection::West), Some(Point::new(3, 0)));
        assert_eq!(l.adjacent_tile(Point::new(0, 0), CardinalDirection::North), None);
    }

    #[test]
    fn coordinates_include_the_origin() {
        let mut l = layer(10, 10);
        l.set_origin_px(Vector2::new(-100.0, -100.0));
        assert_eq!(l.grid_to_world_px(Vector2::new(1.0, 1.0)), Vector2::new(-36.0, -68.0));
        assert_eq!(l.world_px_to_grid(Vector2::new(-36.0, -68.0)), Vector2::new(1.0, 1.0));
        assert_eq!(l.world_px_to_cell(Vector2::new(-99.0, -99.0)), Point::new(0, 0));
        assert_eq!(l.cell_at_world_px(Vector2::new(-101.0, -99.0)), None);
        assert_eq!(l.cell_bounds_world_px(Point::new(0, 0)), RectangleF::new(-100.0, -100.0, 64.0, 32.0));
        assert_eq!(l.cell_center_world_px(Point::new(0, 0)), Vector2::new(-68.0, -84.0));
        assert_eq!(l.cell_footprint_world_px(Point::new(0, 0))[0], Vector2::new(-100.0, -100.0));
        assert_eq!(l.layer_bounds_world_px(), RectangleF::new(-100.0, -100.0, 640.0, 320.0));
        // The cell itself, and at most the neighbours that only touch it.
        let range = l.visible_cells(RectangleF::new(-100.0, -100.0, 64.0, 32.0)).unwrap();
        assert!(range.contains(Point::new(0, 0)) && range.cell_count() <= 4, "{range:?}");
        assert_eq!(l.visible_cells(RectangleF::new(-90.0, -90.0, 10.0, 10.0)), Some(CellRange::new(0, 0, 0, 0)));
        assert_eq!(l.visible_cells(RectangleF::new(1000.0, 1000.0, 10.0, 10.0)), None);
        // A wrapped pick finds the canonical cell.
        l.set_wrap_horizontally(true);
        assert_eq!(l.cell_at_world_px(Vector2::new(-101.0, -99.0)), Some(Point::new(9, 0)));
    }

    #[test]
    fn pixel_layers() {
        let mut p = SceneLayer::new_pixel(1280.0, 720.0, 3, 0.5);
        assert!(p.is_pixel_layer());
        assert_eq!(p.cell_count(), 1);
        assert_eq!(p.tile_size(), SizeF::new(1280.0, 720.0));
        assert_eq!(p.layer_bounds_world_px(), RectangleF::new(0.0, 0.0, 1280.0, 720.0));
        assert_eq!(p.world_px_to_grid(Vector2::new(640.0, 180.0)), Vector2::new(0.5, 0.25));
        assert_eq!(p.z_order(), 3);
        assert_eq!(p.parallax(), 0.5);
        assert!(p.set_coordinate_system(CoordinateSystemType::IsometricAxial).is_err());
        assert!(p.set_coordinate_system(CoordinateSystemType::Orthogonal).is_ok());
    }

    #[test]
    fn collision_profiles_per_cell() {
        let mut l = layer(2, 1);
        l.tile_mut(1, 0).unwrap().set_collision_profile("Ladder");
        l.tile_mut(1, 0).unwrap().collision_type = TileCollisionType::Trigger;
        assert_eq!(l.effective_collision_profile(0, 0), Some("World"));
        assert_eq!(l.effective_collision_profile(1, 0), Some("Ladder"));
        assert_eq!(l.effective_collision_profile(5, 0), None);
        l.set_default_tile_collision_profile("Ground");
        assert_eq!(l.effective_collision_profile(0, 0), Some("Ground"));
    }

    #[test]
    fn state_round_trips_through_the_public_api() {
        let mut a = SceneLayer::new(4, 3, LayerOptions { tile_width: 48.0, tile_height: 24.0, z_order: 7, parallax: 0.25, coordinate_system: CoordinateSystemType::IsometricRhombic });
        a.set_name(Some("ground"));
        a.set_visible(false);
        a.set_wrap_horizontally(true);
        a.set_wrap_vertically(true);
        a.set_origin_px(Vector2::new(5.0, -6.0));
        a.set_show_grid_lines(true);
        a.set_show_collision_boxes(true);
        a.set_default_tile_collision_profile("Ground");
        a.set_tile_art_fit(TileArtFit::NativeSizeBottomCenter);
        a.set_fog_color(Color::GREEN);
        a.set_debug_style(LayerDebugStyle { grid_thickness: 2.0, ..LayerDebugStyle::default() });
        a.tile_mut(3, 2).unwrap().frame = Some(frame(4));
        a.tile_mut(0, 1).unwrap().fog = true;

        // Read everything, build a fresh layer, set everything.
        let mut b = SceneLayer::new(
            a.columns(),
            a.rows(),
            LayerOptions { tile_width: a.tile_width(), tile_height: a.tile_height(), z_order: 0, parallax: 1.0, coordinate_system: CoordinateSystemType::Orthogonal },
        );
        b.set_id(a.id());
        b.set_name(a.name());
        b.set_z_order(a.z_order());
        b.set_parallax(a.parallax()).unwrap();
        b.set_coordinate_system(a.coordinate_system()).unwrap();
        b.set_visible(a.visible());
        b.set_wrap_horizontally(a.wrap_horizontally());
        b.set_wrap_vertically(a.wrap_vertically());
        b.set_origin_px(a.origin_px());
        b.set_show_grid_lines(a.show_grid_lines());
        b.set_show_collision_boxes(a.show_collision_boxes());
        b.set_default_tile_collision_profile(a.default_tile_collision_profile());
        b.set_tile_art_fit(a.tile_art_fit());
        b.set_fog_color(a.fog_color());
        b.set_debug_style(a.debug_style());
        for (cell, tile) in a.tiles() {
            b.set_tile(cell.x, cell.y, tile.clone());
        }

        assert_eq!(b.id(), a.id());
        assert_eq!(b.name(), Some("ground"));
        assert_eq!((b.columns(), b.rows(), b.tile_size()), (a.columns(), a.rows(), a.tile_size()));
        assert_eq!((b.z_order(), b.parallax(), b.coordinate_system()), (7, 0.25, CoordinateSystemType::IsometricRhombic));
        assert_eq!((b.visible(), b.wrap_horizontally(), b.wrap_vertically()), (false, true, true));
        assert_eq!(b.origin_px(), a.origin_px());
        assert_eq!((b.show_grid_lines(), b.show_collision_boxes()), (true, true));
        assert_eq!(b.default_tile_collision_profile(), "Ground");
        assert_eq!(b.tile_art_fit(), TileArtFit::NativeSizeBottomCenter);
        assert_eq!(b.fog_color(), Color::GREEN);
        assert_eq!(b.debug_style(), a.debug_style());
        assert!(a.tiles().zip(b.tiles()).all(|(x, y)| x == y));
        assert_eq!(b.is_pixel_layer(), a.is_pixel_layer());
    }
}
