//! The Tiled map model: plain values for everything a TMX / TSX document says that the engine
//! reads. Every field is `pub`, readable and settable.

use super::data::TiledCell;
use crate::math::{Color, Point, RectangleF, Vector2};

/// A map's orientation (the TMX `orientation`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TiledOrientation {
    /// A plain grid.
    #[default]
    Orthogonal,
    /// Diamond isometric.
    Isometric,
    /// Staggered (zig-zag) isometric.
    Staggered,
    /// Hexagonal (staggered).
    Hexagonal,
}

impl TiledOrientation {
    /// The TMX name.
    pub fn name(self) -> &'static str {
        match self {
            TiledOrientation::Orthogonal => "orthogonal",
            TiledOrientation::Isometric => "isometric",
            TiledOrientation::Staggered => "staggered",
            TiledOrientation::Hexagonal => "hexagonal",
        }
    }

    /// The orientation of a TMX name.
    pub fn from_name(name: &str) -> Option<TiledOrientation> {
        [TiledOrientation::Orthogonal, TiledOrientation::Isometric, TiledOrientation::Staggered, TiledOrientation::Hexagonal]
            .into_iter()
            .find(|o| o.name() == name)
    }
}

/// Which axis a staggered or hexagonal map staggers (the TMX `staggeraxis`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TiledStaggerAxis {
    /// Columns are staggered (flat-top hexagons).
    X,
    /// Rows are staggered (pointed-top hexagons; zig-zag isometric). The default.
    #[default]
    Y,
}

/// Whether the odd or the even rows / columns are shifted (the TMX `staggerindex`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TiledStaggerIndex {
    /// The odd ones (default).
    #[default]
    Odd,
    /// The even ones.
    Even,
}

/// The order tiles are drawn in (the TMX `renderorder`; orthogonal maps only).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TiledRenderOrder {
    /// Right then down (default).
    #[default]
    RightDown,
    /// Right then up.
    RightUp,
    /// Left then down.
    LeftDown,
    /// Left then up.
    LeftUp,
}

impl TiledRenderOrder {
    /// The order of a TMX name (`right-down`, ...).
    pub fn from_name(name: &str) -> Option<TiledRenderOrder> {
        match name {
            "right-down" => Some(TiledRenderOrder::RightDown),
            "right-up" => Some(TiledRenderOrder::RightUp),
            "left-down" => Some(TiledRenderOrder::LeftDown),
            "left-up" => Some(TiledRenderOrder::LeftUp),
            _ => None,
        }
    }
}

/// A custom property's value, by its declared type.
#[derive(Clone, Debug, PartialEq)]
pub enum TiledPropertyValue {
    /// `string` (the default type).
    String(String),
    /// `int`.
    Int(i64),
    /// `float`.
    Float(f64),
    /// `bool`.
    Bool(bool),
    /// `color` (`None` for an empty colour).
    Color(Option<Color>),
    /// `file` (a path relative to the document).
    File(String),
    /// `object` (an object id; 0 = none).
    Object(u32),
    /// `class`: the members.
    Class(TiledProperties),
}

/// One custom property.
#[derive(Clone, Debug, PartialEq)]
pub struct TiledProperty {
    /// Its name.
    pub name: String,
    /// Its value.
    pub value: TiledPropertyValue,
    /// The custom type's name (the TMX `propertytype`), for class and enum properties.
    pub custom_type: Option<String>,
}

/// A list of custom properties, in document order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TiledProperties {
    /// The properties.
    pub items: Vec<TiledProperty>,
}

impl TiledProperties {
    /// A property by name.
    pub fn get(&self, name: &str) -> Option<&TiledPropertyValue> {
        self.items.iter().find(|p| p.name == name).map(|p| &p.value)
    }

    /// A property by name ignoring case.
    pub fn get_ignore_case(&self, name: &str) -> Option<&TiledPropertyValue> {
        self.items.iter().find(|p| p.name.eq_ignore_ascii_case(name)).map(|p| &p.value)
    }

    /// A property as text (strings and files as written, numbers and booleans formatted).
    pub fn get_str(&self, name: &str) -> Option<String> {
        Some(match self.get(name)? {
            TiledPropertyValue::String(s) | TiledPropertyValue::File(s) => s.clone(),
            TiledPropertyValue::Int(i) => i.to_string(),
            TiledPropertyValue::Float(f) => f.to_string(),
            TiledPropertyValue::Bool(b) => b.to_string(),
            TiledPropertyValue::Object(o) => o.to_string(),
            TiledPropertyValue::Color(Some(c)) => format!("#{:08x}", c.to_argb()),
            TiledPropertyValue::Color(None) => String::new(),
            TiledPropertyValue::Class(_) => return None,
        })
    }

    /// A `bool` property.
    pub fn get_bool(&self, name: &str) -> Option<bool> {
        match self.get(name)? {
            TiledPropertyValue::Bool(b) => Some(*b),
            _ => None,
        }
    }

    /// An `int` property.
    pub fn get_i64(&self, name: &str) -> Option<i64> {
        match self.get(name)? {
            TiledPropertyValue::Int(i) => Some(*i),
            _ => None,
        }
    }

    /// A number property (`int` or `float`).
    pub fn get_f64(&self, name: &str) -> Option<f64> {
        match self.get(name)? {
            TiledPropertyValue::Int(i) => Some(*i as f64),
            TiledPropertyValue::Float(f) => Some(*f),
            _ => None,
        }
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

/// An image a tile set (or a tile, or an image layer) names. The engine never reads it: the game
/// decodes the file it names and makes the texture.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TiledImage {
    /// The file, relative to the document that names it.
    pub source: String,
    /// Its width in pixels, when the document says.
    pub width: Option<u32>,
    /// Its height in pixels, when the document says.
    pub height: Option<u32>,
    /// The colour to treat as transparent (the TMX `trans`), when set.
    pub transparent_color: Option<Color>,
}

/// One frame of a tile's animation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TiledFrame {
    /// The local tile id shown.
    pub tile_id: u32,
    /// For how long, in seconds.
    pub duration_seconds: f64,
}

/// What a tile set says about one of its tiles.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TiledTile {
    /// The local tile id.
    pub id: u32,
    /// The tile's type / class, when set.
    pub tile_type: Option<String>,
    /// The terrain probability, when set.
    pub probability: Option<f64>,
    /// The tile's custom properties.
    pub properties: TiledProperties,
    /// The tile's own image (an image-collection tile set).
    pub image: Option<TiledImage>,
    /// The tile's animation (empty: none).
    pub animation: Vec<TiledFrame>,
    /// The tile's collision shapes (an object group inside the tile), when drawn.
    pub collision: Option<TiledObjectGroup>,
}

/// A tile set (embedded in the map, or an external TSX).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TiledTileset {
    /// The first global tile id of this set in the map.
    pub first_gid: u32,
    /// Its name.
    pub name: String,
    /// The TSX file it came from, for an external set.
    pub source: Option<String>,
    /// The tile width in pixels.
    pub tile_width: u32,
    /// The tile height in pixels.
    pub tile_height: u32,
    /// Pixels between tiles in the image.
    pub spacing: u32,
    /// Pixels around the tiles in the image.
    pub margin: u32,
    /// How many tiles.
    pub tile_count: u32,
    /// How many columns of tiles the image has (0 for an image collection).
    pub columns: u32,
    /// The drawing offset of every tile (the TMX `tileoffset`).
    pub tile_offset: Point,
    /// The object alignment (`unspecified`, `topleft`, `bottom`, ...), when set.
    pub object_alignment: Option<String>,
    /// The set's one image (`None` for an image collection: one image per tile).
    pub image: Option<TiledImage>,
    /// The tiles the set says something about.
    pub tiles: Vec<TiledTile>,
    /// The set's custom properties.
    pub properties: TiledProperties,
}

impl TiledTileset {
    /// What the set says about a tile.
    pub fn tile(&self, local_id: u32) -> Option<&TiledTile> {
        self.tiles.iter().find(|t| t.id == local_id)
    }

    /// Whether the set is an image collection (one image per tile, no grid image).
    pub fn is_image_collection(&self) -> bool {
        self.image.is_none()
    }

    /// The last global tile id of the set.
    pub fn last_gid(&self) -> u32 {
        self.first_gid.saturating_add(self.tile_count.max(1)).saturating_sub(1)
    }

    /// The grid cell (column, row) of a local tile id in the set's image.
    pub fn grid_of(&self, local_id: u32) -> Option<(u32, u32)> {
        (self.columns > 0).then(|| (local_id % self.columns, local_id / self.columns))
    }
}

/// One tile layer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TiledTileLayer {
    /// The layer's id.
    pub id: u32,
    /// Its name.
    pub name: String,
    /// Its width in cells.
    pub width: u32,
    /// Its height in cells.
    pub height: u32,
    /// The cell (column, row) of the first value: (0, 0), or the top-left chunk of an infinite map.
    pub start: Point,
    /// Its drawing offset in pixels (with its groups' offsets added).
    pub offset: Vector2,
    /// Its opacity 0..1 (with its groups' multiplied in).
    pub opacity: f32,
    /// Whether it is shown (and its groups).
    pub visible: bool,
    /// Its parallax factors (with its groups' multiplied in).
    pub parallax: Vector2,
    /// Its tint colour, when set.
    pub tint: Option<Color>,
    /// Its custom properties.
    pub properties: TiledProperties,
    /// The raw cell values, row by row (`width * height`; 0 = empty; flags included).
    pub cells: Vec<u32>,
    /// Its position among ALL the map's layers (tile, object and image layers, in document order).
    pub document_index: usize,
    /// The names of the groups it sits in, outermost first.
    pub group_path: Vec<String>,
}

impl TiledTileLayer {
    /// The cell at a column and row of the layer's own grid (0-based from its start); `None` for
    /// an empty cell or outside the layer.
    pub fn cell(&self, column: u32, row: u32) -> Option<TiledCell> {
        if column >= self.width || row >= self.height {
            return None;
        }
        let index = usize::try_from(row as u64 * self.width as u64 + column as u64).ok()?;
        TiledCell::from_raw(*self.cells.get(index)?)
    }

    /// Every non-empty cell with its column and row (0-based from the layer's start).
    pub fn occupied(&self) -> impl Iterator<Item = (u32, u32, TiledCell)> + '_ {
        let w = self.width.max(1) as usize;
        self.cells.iter().enumerate().filter_map(move |(i, raw)| TiledCell::from_raw(*raw).map(|c| ((i % w) as u32, (i / w) as u32, c)))
    }
}

/// The text of a text object.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TiledText {
    /// The text.
    pub text: String,
    /// The font family, when set.
    pub font_family: Option<String>,
    /// The size in pixels (Tiled's default 16).
    pub pixel_size: f32,
    /// Whether it wraps.
    pub wrap: bool,
    /// Its colour (Tiled's default black).
    pub color: Color,
    /// Bold.
    pub bold: bool,
    /// Italic.
    pub italic: bool,
    /// The horizontal alignment (`left`, `center`, `right`, `justify`).
    pub halign: String,
    /// The vertical alignment (`top`, `center`, `bottom`).
    pub valign: String,
}

/// What shape an object is.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum TiledShape {
    /// A rectangle (the bounds).
    #[default]
    Rectangle,
    /// An ellipse in the bounds.
    Ellipse,
    /// A point (the bounds' position).
    Point,
    /// A closed polygon, points relative to the object's position.
    Polygon(Vec<Vector2>),
    /// An open polyline, points relative to the object's position.
    Polyline(Vec<Vector2>),
    /// Text in the bounds.
    Text(TiledText),
    /// A tile (see [`TiledObject::tile`]).
    Tile,
}

/// What a tile reference (a cell or a tile object) points at.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TiledTileInfo {
    /// The tile set's name.
    pub tileset_name: String,
    /// The tile set's index in the map's list.
    pub tileset_index: usize,
    /// The global tile id (flags off).
    pub global_id: u32,
    /// The local tile id in its set.
    pub local_id: u32,
    /// The tile's type / class, when set.
    pub tile_type: Option<String>,
    /// The tile's custom properties.
    pub tile_properties: TiledProperties,
    /// The tile set's custom properties.
    pub tileset_properties: TiledProperties,
    /// Flipped left to right.
    pub flip_horizontal: bool,
    /// Flipped top to bottom.
    pub flip_vertical: bool,
    /// Flipped across the anti-diagonal.
    pub flip_diagonal: bool,
}

/// One object of an object layer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TiledObject {
    /// Its id.
    pub id: u32,
    /// Its name.
    pub name: String,
    /// Its type / class.
    pub object_type: String,
    /// The UNROTATED rectangle as the map wrote it, in pixels (for a TILE object Tiled's `y` is
    /// the BOTTOM of the tile - orthogonal maps - as written; the group's offset is NOT added).
    pub bounds: RectangleF,
    /// Clockwise degrees about the object's position.
    pub rotation: f32,
    /// Whether it is shown.
    pub visible: bool,
    /// Its custom properties.
    pub properties: TiledProperties,
    /// Its shape.
    pub shape: TiledShape,
    /// For a tile object: the raw global tile id as written (flags included).
    pub gid: Option<u32>,
    /// For a tile object: the tile.
    pub tile: Option<TiledTileInfo>,
    /// The object template file it was made from, when one is named (not read: its values are
    /// those written on the object).
    pub template: Option<String>,
}

/// An object layer (an object group): DATA, never scene objects.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TiledObjectGroup {
    /// The layer's id.
    pub id: u32,
    /// Its name.
    pub name: String,
    /// The objects.
    pub objects: Vec<TiledObject>,
    /// Its offset in pixels (NOT folded into the objects' bounds; groups' offsets added).
    pub offset: Vector2,
    /// Whether it is shown (and its groups).
    pub visible: bool,
    /// Its opacity 0..1.
    pub opacity: f32,
    /// Its display colour, when set.
    pub color: Option<Color>,
    /// The draw order (`topdown` or `index`), when set.
    pub draw_order: Option<String>,
    /// Its custom properties.
    pub properties: TiledProperties,
    /// Its position among ALL the map's layers.
    pub document_index: usize,
    /// The names of the groups it sits in, outermost first.
    pub group_path: Vec<String>,
}

/// An image layer (data: the engine draws none; see the import's warnings).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TiledImageLayer {
    /// The layer's id.
    pub id: u32,
    /// Its name.
    pub name: String,
    /// Its image.
    pub image: Option<TiledImage>,
    /// Its offset in pixels (groups' offsets added).
    pub offset: Vector2,
    /// Its opacity.
    pub opacity: f32,
    /// Whether it is shown.
    pub visible: bool,
    /// Whether it repeats across.
    pub repeat_x: bool,
    /// Whether it repeats down.
    pub repeat_y: bool,
    /// Its parallax factors.
    pub parallax: Vector2,
    /// Its custom properties.
    pub properties: TiledProperties,
    /// Its position among ALL the map's layers.
    pub document_index: usize,
    /// The names of the groups it sits in.
    pub group_path: Vec<String>,
}

/// One layer of a map, in document order (groups are flattened: their offsets, opacities,
/// visibility and parallax are folded into their layers).
#[derive(Clone, Debug, PartialEq)]
pub enum TiledLayer {
    /// A tile layer.
    Tiles(TiledTileLayer),
    /// An object layer.
    Objects(TiledObjectGroup),
    /// An image layer.
    Image(TiledImageLayer),
}

impl TiledLayer {
    /// The layer's name.
    pub fn name(&self) -> &str {
        match self {
            TiledLayer::Tiles(l) => &l.name,
            TiledLayer::Objects(l) => &l.name,
            TiledLayer::Image(l) => &l.name,
        }
    }
}

/// A whole map (TMX).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TiledMap {
    /// The format version, as written.
    pub version: Option<String>,
    /// The Tiled version that wrote it, as written.
    pub tiled_version: Option<String>,
    /// The orientation.
    pub orientation: TiledOrientation,
    /// The render order.
    pub render_order: TiledRenderOrder,
    /// The width in cells (of an infinite map: as written).
    pub width: u32,
    /// The height in cells.
    pub height: u32,
    /// The grid's cell width in pixels.
    pub tile_width: u32,
    /// The grid's cell height in pixels.
    pub tile_height: u32,
    /// The hexagon side length (hexagonal maps).
    pub hex_side_length: Option<u32>,
    /// The stagger axis (staggered and hexagonal maps).
    pub stagger_axis: TiledStaggerAxis,
    /// The stagger index.
    pub stagger_index: TiledStaggerIndex,
    /// Whether the map is infinite (its tile layers come in chunks).
    pub infinite: bool,
    /// The background colour, when set.
    pub background_color: Option<Color>,
    /// The map's custom properties.
    pub properties: TiledProperties,
    /// The tile sets, in document order.
    pub tilesets: Vec<TiledTileset>,
    /// The layers, in document order (bottom-most first).
    pub layers: Vec<TiledLayer>,
    /// What the reader noticed but read anyway.
    pub warnings: Vec<String>,
}

impl TiledMap {
    /// The tile set that owns a global tile id (flags off), with its index.
    pub fn tileset_for_gid(&self, gid: u32) -> Option<(usize, &TiledTileset)> {
        self.tilesets.iter().enumerate().filter(|(_, t)| t.first_gid <= gid).max_by_key(|(_, t)| t.first_gid)
    }

    /// What a raw cell value (flags included) points at; `None` for an empty value or a stray id
    /// no tile set owns.
    pub fn tile_info(&self, raw: u32) -> Option<TiledTileInfo> {
        let cell = TiledCell::from_raw(raw)?;
        let (index, set) = self.tileset_for_gid(cell.gid)?;
        let local_id = cell.gid - set.first_gid;
        if set.tile_count > 0 && local_id >= set.tile_count {
            return None;
        }
        let tile = set.tile(local_id);
        Some(TiledTileInfo {
            tileset_name: set.name.clone(),
            tileset_index: index,
            global_id: cell.gid,
            local_id,
            tile_type: tile.and_then(|t| t.tile_type.clone()),
            tile_properties: tile.map(|t| t.properties.clone()).unwrap_or_default(),
            tileset_properties: set.properties.clone(),
            flip_horizontal: cell.flip_horizontal,
            flip_vertical: cell.flip_vertical,
            flip_diagonal: cell.flip_diagonal,
        })
    }

    /// The tile layers, in order.
    pub fn tile_layers(&self) -> impl Iterator<Item = &TiledTileLayer> {
        self.layers.iter().filter_map(|l| match l {
            TiledLayer::Tiles(t) => Some(t),
            _ => None,
        })
    }

    /// The object layers, in order.
    pub fn object_groups(&self) -> impl Iterator<Item = &TiledObjectGroup> {
        self.layers.iter().filter_map(|l| match l {
            TiledLayer::Objects(o) => Some(o),
            _ => None,
        })
    }

    /// The image layers, in order.
    pub fn image_layers(&self) -> impl Iterator<Item = &TiledImageLayer> {
        self.layers.iter().filter_map(|l| match l {
            TiledLayer::Image(i) => Some(i),
            _ => None,
        })
    }

    /// A layer by name.
    pub fn layer_named(&self, name: &str) -> Option<&TiledLayer> {
        self.layers.iter().find(|l| l.name() == name)
    }
}
