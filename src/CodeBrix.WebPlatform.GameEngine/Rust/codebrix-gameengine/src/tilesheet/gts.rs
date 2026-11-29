//! The `.gts` tilesheet definition: the .NET `TilesheetDefinition` model, read and written as the
//! SAME JSON the .NET engine reads and writes ([`TilesheetDefinitionSerializer`]), and its
//! authoring validator ([`TilesheetDefinitionValidator`]).
//!
//! THE JSON SHAPE (the .NET serializer's, so a `.gts` written by either engine reads in the
//! other): PascalCase member names; `Area` as the string `"x, y, width, height"` and `TileSize` as
//! `"width, height"` (System.Drawing's string form); `TilePadding`, `RegionMargin` and `Overhang`
//! as objects with lower-case `left`, `top`, `right`, `bottom`; `CollisionAdjust` as an object with
//! `Top`, `Bottom`, `Left`, `Right`; `CollisionType` as a STRING (`"None"`, `"Blocking"`,
//! `"Trigger"`); `Source.Kind` as a number. Written indented, with `null` members left out and
//! default values written. Reading is tolerant as the .NET reader is: unknown members are
//! ignored, member names match in any case, a missing `Frames` list is empty, missing collision
//! values are `None`; `Area` / `TileSize` are also accepted as objects (`X`, `Y`, `Width`,
//! `Height`) and a collision type as its number. A `null` entry in `Regions` (or `Frames`) is
//! refused, as .NET refuses it.
//!
//! A `.gts` holds no pixels: `Image` names where they live (a loose file or an asset-pack entry),
//! for the game to fetch and decode. The engine never reads a path itself (no file system, no
//! fetching): the game hands the decoded image over as a texture
//! ([`super::TilesheetRegistry::load_from_definition`]). The colour-key `Mask` is applied to the
//! pixels BEFORE they become a texture ([`TilesheetMaskDefinition::apply_to_rgba`]).
//! `PremultiplyAlpha` is read and written so that a `.gts` round-trips, but textures handed to
//! the engine's `TextureRegistry` stay STRAIGHT alpha whatever it says (the renderer contract in
//! [`crate::draw`]: the sprite batch premultiplies as it draws); [`premultiply_rgba`] is for
//! pixels a game uses in some other way.

use super::region::{grid_size_of, Spacing};
use crate::collision::{CollisionAdjust, TileCollisionType};
use crate::error::EngineError;
use crate::json::{self, JsonValue};
use crate::math::{Rectangle, Size};

/// Where a tilesheet's image lives (the .NET `TilesheetImageDefinition`): a loose `file_path`, or
/// an asset-pack `assets_file_path` + `asset_entry_name` (an entry name alone means "in the same
/// pack as the definition"). Plain data: the engine never opens these paths.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TilesheetImageDefinition {
    /// A loose image file, relative to the `.gts` file's folder.
    pub file_path: Option<String>,
    /// An asset pack holding the image.
    pub assets_file_path: Option<String>,
    /// The image's entry in an asset pack.
    pub asset_entry_name: Option<String>,
}

impl TilesheetImageDefinition {
    /// A loose image file.
    pub fn file(path: &str) -> TilesheetImageDefinition {
        TilesheetImageDefinition { file_path: Some(path.to_string()), ..TilesheetImageDefinition::default() }
    }
}

/// The per-frame record of a region (the .NET `TilesheetFrameDefinition`): `None` collision values
/// inherit the region's default; a present value is an explicit override.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TilesheetFrameDefinition {
    /// The frame's column.
    pub x_tile: i32,
    /// The frame's row.
    pub y_tile: i32,
    /// The frame's own collision inset (`None` = inherit).
    pub collision_adjust: Option<CollisionAdjust>,
    /// The frame's own collision type (`None` = inherit).
    pub collision_type: Option<TileCollisionType>,
}

/// One region of a definition (the .NET `TilesheetRegionDefinition`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TilesheetRegionDefinition {
    /// The region's name (`"default"` for the default region).
    pub name: String,
    /// The part of the image the region covers.
    pub area: Rectangle,
    /// The size of every frame.
    pub tile_size: Size,
    /// Pixels reserved around every frame.
    pub tile_padding: Spacing,
    /// Pixels reserved once around the outside of the grid.
    pub region_margin: Spacing,
    /// How far a frame is drawn beyond its cell.
    pub overhang: Spacing,
    /// The region's default collision inset.
    pub collision_adjust: CollisionAdjust,
    /// The region's default collision type.
    pub collision_type: TileCollisionType,
    /// Per-frame records.
    pub frames: Vec<TilesheetFrameDefinition>,
}

impl Default for TilesheetRegionDefinition {
    fn default() -> Self {
        TilesheetRegionDefinition {
            name: super::region::DEFAULT_REGION_NAME.to_string(),
            area: Rectangle::new(0, 0, 0, 0),
            tile_size: Size::new(0, 0),
            tile_padding: Spacing::NONE,
            region_margin: Spacing::NONE,
            overhang: Spacing::NONE,
            collision_adjust: CollisionAdjust::NONE,
            collision_type: TileCollisionType::None,
            frames: Vec::new(),
        }
    }
}

/// The colour-key mask of a definition (the .NET `TilesheetMaskDefinition`): pixels within
/// `tolerance` of the colour on every channel become fully transparent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TilesheetMaskDefinition {
    /// Red.
    pub red: u8,
    /// Green.
    pub green: u8,
    /// Blue.
    pub blue: u8,
    /// Alpha (default 255).
    pub alpha: u8,
    /// How far each channel may differ (default 5).
    pub tolerance: u8,
}

impl Default for TilesheetMaskDefinition {
    fn default() -> Self {
        TilesheetMaskDefinition { red: 0, green: 0, blue: 0, alpha: 255, tolerance: 5 }
    }
}

impl TilesheetMaskDefinition {
    /// Makes every pixel of tightly packed straight-alpha RGBA bytes that matches the mask
    /// transparent (all four bytes 0); returns how many were. Apply it to the decoded image
    /// before it becomes a texture (the .NET `ApplyMask`, which works on the engine's own bitmap).
    /// A trailing partial pixel is left alone.
    // `as_chunks_mut` would need a newer Rust than an application may build with.
    #[allow(clippy::chunks_exact_to_as_chunks)]
    pub fn apply_to_rgba(&self, rgba: &mut [u8]) -> usize {
        let key = [self.red, self.green, self.blue, self.alpha];
        let mut count = 0;
        for px in rgba.chunks_exact_mut(4) {
            if px.iter().zip(key.iter()).all(|(a, b)| a.abs_diff(*b) <= self.tolerance) {
                px.copy_from_slice(&[0, 0, 0, 0]);
                count += 1;
            }
        }
        count
    }
}

/// Turns tightly packed straight-alpha RGBA bytes into premultiplied alpha, in place. NOT for
/// pixels that become a texture of the engine's `TextureRegistry` (those stay straight - the
/// renderer contract); for a game's own use of the pixels.
// `as_chunks_mut` would need a newer Rust than an application may build with.
#[allow(clippy::chunks_exact_to_as_chunks)]
pub fn premultiply_rgba(rgba: &mut [u8]) {
    for px in rgba.chunks_exact_mut(4) {
        let a = px[3] as u32;
        for c in &mut px[..3] {
            *c = ((*c as u32 * a + 127) / 255) as u8;
        }
    }
}

/// Where a definition itself came from (the .NET `TilesheetDefinitionSourceKind`; written as its
/// number).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TilesheetDefinitionSourceKind {
    /// Not known (0).
    #[default]
    None,
    /// A loose `.gts` file (1).
    LooseDefinitionFile,
    /// A `.gts` entry in an asset pack (2).
    PackedDefinitionFile,
    /// Made in memory, from a runtime tilesheet or a tool (3).
    Generated,
}

impl TilesheetDefinitionSourceKind {
    /// The .NET enum number.
    pub fn number(self) -> i64 {
        match self {
            TilesheetDefinitionSourceKind::None => 0,
            TilesheetDefinitionSourceKind::LooseDefinitionFile => 1,
            TilesheetDefinitionSourceKind::PackedDefinitionFile => 2,
            TilesheetDefinitionSourceKind::Generated => 3,
        }
    }

    /// The kind of a .NET enum number.
    pub fn from_number(number: i64) -> Option<TilesheetDefinitionSourceKind> {
        match number {
            0 => Some(TilesheetDefinitionSourceKind::None),
            1 => Some(TilesheetDefinitionSourceKind::LooseDefinitionFile),
            2 => Some(TilesheetDefinitionSourceKind::PackedDefinitionFile),
            3 => Some(TilesheetDefinitionSourceKind::Generated),
            _ => None,
        }
    }

    /// The .NET name.
    pub fn name(self) -> &'static str {
        match self {
            TilesheetDefinitionSourceKind::None => "None",
            TilesheetDefinitionSourceKind::LooseDefinitionFile => "LooseDefinitionFile",
            TilesheetDefinitionSourceKind::PackedDefinitionFile => "PackedDefinitionFile",
            TilesheetDefinitionSourceKind::Generated => "Generated",
        }
    }

    /// The kind of a .NET name.
    pub fn from_name(name: &str) -> Option<TilesheetDefinitionSourceKind> {
        [
            TilesheetDefinitionSourceKind::None,
            TilesheetDefinitionSourceKind::LooseDefinitionFile,
            TilesheetDefinitionSourceKind::PackedDefinitionFile,
            TilesheetDefinitionSourceKind::Generated,
        ]
        .into_iter()
        .find(|k| k.name().eq_ignore_ascii_case(name))
    }
}

/// The provenance of a definition (the .NET `TilesheetDefinitionSource`): descriptive only.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TilesheetDefinitionSource {
    /// The kind.
    pub kind: TilesheetDefinitionSourceKind,
    /// The loose `.gts` file.
    pub gts_file_path: Option<String>,
    /// The asset pack holding the `.gts`.
    pub assets_file_path: Option<String>,
    /// The `.gts` entry in that pack.
    pub asset_entry_name: Option<String>,
}

impl TilesheetDefinitionSource {
    /// No known origin.
    pub fn none() -> TilesheetDefinitionSource {
        TilesheetDefinitionSource::default()
    }

    /// Made in memory.
    pub fn generated() -> TilesheetDefinitionSource {
        TilesheetDefinitionSource { kind: TilesheetDefinitionSourceKind::Generated, ..TilesheetDefinitionSource::default() }
    }

    /// A loose `.gts` file.
    pub fn loose_definition_file(gts_file_path: &str) -> TilesheetDefinitionSource {
        TilesheetDefinitionSource {
            kind: TilesheetDefinitionSourceKind::LooseDefinitionFile,
            gts_file_path: Some(gts_file_path.to_string()),
            ..TilesheetDefinitionSource::default()
        }
    }

    /// A `.gts` entry in an asset pack.
    pub fn packed_definition_file(assets_file_path: &str, asset_entry_name: &str) -> TilesheetDefinitionSource {
        TilesheetDefinitionSource {
            kind: TilesheetDefinitionSourceKind::PackedDefinitionFile,
            assets_file_path: Some(assets_file_path.to_string()),
            asset_entry_name: Some(asset_entry_name.to_string()),
            ..TilesheetDefinitionSource::default()
        }
    }
}

/// A whole `.gts` definition (the .NET `TilesheetDefinition`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TilesheetDefinition {
    /// The tilesheet's name in the registry.
    pub name: String,
    /// Where the image lives.
    pub image: TilesheetImageDefinition,
    /// The regions.
    pub regions: Vec<TilesheetRegionDefinition>,
    /// The optional colour-key mask.
    pub mask: Option<TilesheetMaskDefinition>,
    /// Whether the image is premultiplied when loaded.
    pub premultiply_alpha: bool,
    /// Where the definition came from.
    pub source: TilesheetDefinitionSource,
}

// ---------------------------------------------------------------------------------------------
// JSON

fn gts_error(message: impl Into<String>) -> EngineError {
    EngineError::format(".gts", message)
}

/// A member of an object, by name in any case.
fn member<'a>(object: &'a [(String, JsonValue)], name: &str) -> Option<&'a JsonValue> {
    object.iter().find(|(k, _)| k == name).or_else(|| object.iter().find(|(k, _)| k.eq_ignore_ascii_case(name))).map(|(_, v)| v)
}

/// A member that is present and not `null`.
fn present<'a>(object: &'a [(String, JsonValue)], name: &str) -> Option<&'a JsonValue> {
    member(object, name).filter(|v| !v.is_null())
}

fn as_object<'a>(value: &'a JsonValue, what: &str) -> Result<&'a [(String, JsonValue)], EngineError> {
    value.as_object().ok_or_else(|| gts_error(format!("{what} must be a JSON object.")))
}

fn read_string(object: &[(String, JsonValue)], name: &str, what: &str) -> Result<Option<String>, EngineError> {
    match present(object, name) {
        None => Ok(None),
        Some(v) => v.as_str().map(|s| Some(s.to_string())).ok_or_else(|| gts_error(format!("{what}.{name} must be a string."))),
    }
}

fn read_int(object: &[(String, JsonValue)], name: &str, what: &str) -> Result<Option<i64>, EngineError> {
    match present(object, name) {
        None => Ok(None),
        Some(v) => match v.as_f64() {
            Some(n) if n.fract() == 0.0 && n.abs() <= i32::MAX as f64 => Ok(Some(n as i64)),
            _ => Err(gts_error(format!("{what}.{name} must be a whole number."))),
        },
    }
}

fn read_i32(object: &[(String, JsonValue)], name: &str, what: &str) -> Result<i32, EngineError> {
    Ok(read_int(object, name, what)?.unwrap_or(0) as i32)
}

fn read_u8(object: &[(String, JsonValue)], name: &str, what: &str, default: u8) -> Result<u8, EngineError> {
    match read_int(object, name, what)? {
        None => Ok(default),
        Some(n) if (0..=255).contains(&n) => Ok(n as u8),
        Some(n) => Err(gts_error(format!("{what}.{name} must be 0 to 255, not {n}."))),
    }
}

fn read_bool(object: &[(String, JsonValue)], name: &str, what: &str) -> Result<bool, EngineError> {
    match present(object, name) {
        None => Ok(false),
        Some(v) => v.as_bool().ok_or_else(|| gts_error(format!("{what}.{name} must be true or false."))),
    }
}

/// Whole numbers from a System.Drawing string form ("1, 2, 3, 4"; a semicolon also separates).
fn parse_number_list(text: &str, count: usize, what: &str) -> Result<Vec<i32>, EngineError> {
    let parts: Vec<&str> = text.split([',', ';']).map(str::trim).collect();
    if parts.len() != count {
        return Err(gts_error(format!("{what} \"{text}\" must hold {count} whole numbers separated by commas.")));
    }
    parts
        .iter()
        .map(|p| p.parse::<i32>().map_err(|_| gts_error(format!("{what} \"{text}\": \"{p}\" is not a whole number."))))
        .collect()
}

fn read_rectangle(value: &JsonValue, what: &str) -> Result<Rectangle, EngineError> {
    if let Some(text) = value.as_str() {
        let n = parse_number_list(text, 4, what)?;
        return Ok(Rectangle::new(n[0], n[1], n[2], n[3]));
    }
    let o = value.as_object().ok_or_else(|| gts_error(format!("{what} must be a string \"x, y, width, height\".")))?;
    Ok(Rectangle::new(read_i32(o, "X", what)?, read_i32(o, "Y", what)?, read_i32(o, "Width", what)?, read_i32(o, "Height", what)?))
}

fn read_size(value: &JsonValue, what: &str) -> Result<Size, EngineError> {
    if let Some(text) = value.as_str() {
        let n = parse_number_list(text, 2, what)?;
        return Ok(Size::new(n[0], n[1]));
    }
    let o = value.as_object().ok_or_else(|| gts_error(format!("{what} must be a string \"width, height\".")))?;
    Ok(Size::new(read_i32(o, "Width", what)?, read_i32(o, "Height", what)?))
}

fn read_spacing(object: &[(String, JsonValue)], name: &str, what: &str) -> Result<Spacing, EngineError> {
    let Some(v) = present(object, name) else { return Ok(Spacing::NONE) };
    let what = format!("{what}.{name}");
    let o = as_object(v, &what)?;
    Ok(Spacing::new(read_i32(o, "left", &what)?, read_i32(o, "top", &what)?, read_i32(o, "right", &what)?, read_i32(o, "bottom", &what)?))
}

fn read_adjust(value: &JsonValue, what: &str) -> Result<CollisionAdjust, EngineError> {
    let o = as_object(value, what)?;
    Ok(CollisionAdjust::new(read_i32(o, "Top", what)?, read_i32(o, "Bottom", what)?, read_i32(o, "Left", what)?, read_i32(o, "Right", what)?))
}

fn read_collision_type(value: &JsonValue, what: &str) -> Result<TileCollisionType, EngineError> {
    if let Some(text) = value.as_str() {
        return TileCollisionType::ALL
            .into_iter()
            .find(|t| t.name().eq_ignore_ascii_case(text.trim()))
            .ok_or_else(|| gts_error(format!("{what} \"{text}\" is not a collision type (None, Blocking or Trigger).")));
    }
    match value.as_f64() {
        Some(n) if n.fract() == 0.0 => TileCollisionType::from_number(n as i64)
            .ok_or_else(|| gts_error(format!("{what} {n} is not a collision type (0, 1 or 2)."))),
        _ => Err(gts_error(format!("{what} must be \"None\", \"Blocking\" or \"Trigger\"."))),
    }
}

fn read_frame(value: &JsonValue, what: &str) -> Result<TilesheetFrameDefinition, EngineError> {
    if value.is_null() {
        return Err(gts_error("GTS Frames cannot contain null entries."));
    }
    let o = as_object(value, what)?;
    Ok(TilesheetFrameDefinition {
        x_tile: read_i32(o, "XTile", what)?,
        y_tile: read_i32(o, "YTile", what)?,
        collision_adjust: present(o, "CollisionAdjust").map(|v| read_adjust(v, &format!("{what}.CollisionAdjust"))).transpose()?,
        collision_type: present(o, "CollisionType").map(|v| read_collision_type(v, &format!("{what}.CollisionType"))).transpose()?,
    })
}

fn read_region(value: &JsonValue, index: usize) -> Result<TilesheetRegionDefinition, EngineError> {
    if value.is_null() {
        return Err(gts_error("GTS Regions cannot contain null entries."));
    }
    let what = format!("Regions[{index}]");
    let o = as_object(value, &what)?;
    let mut region = TilesheetRegionDefinition {
        name: read_string(o, "Name", &what)?.unwrap_or_default(),
        ..TilesheetRegionDefinition::default()
    };
    if let Some(v) = present(o, "Area") {
        region.area = read_rectangle(v, &format!("{what}.Area"))?;
    }
    if let Some(v) = present(o, "TileSize") {
        region.tile_size = read_size(v, &format!("{what}.TileSize"))?;
    }
    region.tile_padding = read_spacing(o, "TilePadding", &what)?;
    region.region_margin = read_spacing(o, "RegionMargin", &what)?;
    region.overhang = read_spacing(o, "Overhang", &what)?;
    if let Some(v) = present(o, "CollisionAdjust") {
        region.collision_adjust = read_adjust(v, &format!("{what}.CollisionAdjust"))?;
    }
    if let Some(v) = present(o, "CollisionType") {
        region.collision_type = read_collision_type(v, &format!("{what}.CollisionType"))?;
    }
    if let Some(v) = present(o, "Frames") {
        let items = v.as_array().ok_or_else(|| gts_error(format!("{what}.Frames must be a JSON array.")))?;
        for (i, item) in items.iter().enumerate() {
            region.frames.push(read_frame(item, &format!("{what}.Frames[{i}]"))?);
        }
    }
    Ok(region)
}

fn spacing_json(s: Spacing) -> JsonValue {
    JsonValue::Object(vec![
        ("left".into(), (s.left as f64).into()),
        ("top".into(), (s.top as f64).into()),
        ("right".into(), (s.right as f64).into()),
        ("bottom".into(), (s.bottom as f64).into()),
    ])
}

fn adjust_json(a: CollisionAdjust) -> JsonValue {
    JsonValue::Object(vec![
        ("Top".into(), (a.top as f64).into()),
        ("Bottom".into(), (a.bottom as f64).into()),
        ("Left".into(), (a.left as f64).into()),
        ("Right".into(), (a.right as f64).into()),
    ])
}

fn push_opt(members: &mut Vec<(String, JsonValue)>, name: &str, value: &Option<String>) {
    if let Some(v) = value {
        members.push((name.to_string(), v.as_str().into()));
    }
}

/// Reads and writes `.gts` JSON (the .NET `TilesheetDefinitionSerializer`; its file and stream
/// overloads are the game's: it reads the bytes, this reads the text).
#[derive(Clone, Copy, Debug)]
pub struct TilesheetDefinitionSerializer;

impl TilesheetDefinitionSerializer {
    /// Reads a definition from `.gts` JSON.
    pub fn from_json(text: &str) -> Result<TilesheetDefinition, EngineError> {
        let root = json::parse(text)?;
        Self::from_json_value(&root)
    }

    /// Reads a definition from bytes holding `.gts` JSON (UTF-8, an optional byte-order mark).
    pub fn from_bytes(bytes: &[u8]) -> Result<TilesheetDefinition, EngineError> {
        let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
        let text = std::str::from_utf8(bytes).map_err(|_| gts_error("The .gts bytes are not UTF-8 text."))?;
        Self::from_json(text)
    }

    /// Reads a definition from an already parsed JSON value.
    pub fn from_json_value(root: &JsonValue) -> Result<TilesheetDefinition, EngineError> {
        let o = as_object(root, "A .gts definition")?;
        let mut def = TilesheetDefinition { name: read_string(o, "Name", "Definition")?.unwrap_or_default(), ..TilesheetDefinition::default() };
        if let Some(v) = present(o, "Image") {
            let image = as_object(v, "Image")?;
            def.image = TilesheetImageDefinition {
                file_path: read_string(image, "FilePath", "Image")?,
                assets_file_path: read_string(image, "AssetsFilePath", "Image")?,
                asset_entry_name: read_string(image, "AssetEntryName", "Image")?,
            };
        }
        if let Some(v) = present(o, "Regions") {
            let items = v.as_array().ok_or_else(|| gts_error("Regions must be a JSON array."))?;
            for (i, item) in items.iter().enumerate() {
                def.regions.push(read_region(item, i)?);
            }
        }
        if let Some(v) = present(o, "Mask") {
            let m = as_object(v, "Mask")?;
            def.mask = Some(TilesheetMaskDefinition {
                red: read_u8(m, "Red", "Mask", 0)?,
                green: read_u8(m, "Green", "Mask", 0)?,
                blue: read_u8(m, "Blue", "Mask", 0)?,
                alpha: read_u8(m, "Alpha", "Mask", 255)?,
                tolerance: read_u8(m, "Tolerance", "Mask", 5)?,
            });
        }
        def.premultiply_alpha = read_bool(o, "PremultiplyAlpha", "Definition")?;
        if let Some(v) = present(o, "Source") {
            let s = as_object(v, "Source")?;
            let kind = match present(s, "Kind") {
                None => TilesheetDefinitionSourceKind::None,
                Some(k) => match (k.as_f64(), k.as_str()) {
                    (Some(n), _) if n.fract() == 0.0 => TilesheetDefinitionSourceKind::from_number(n as i64)
                        .ok_or_else(|| gts_error(format!("Source.Kind {n} is not a source kind (0 to 3).")))?,
                    (_, Some(name)) => TilesheetDefinitionSourceKind::from_name(name)
                        .ok_or_else(|| gts_error(format!("Source.Kind \"{name}\" is not a source kind.")))?,
                    _ => return Err(gts_error("Source.Kind must be a number.")),
                },
            };
            def.source = TilesheetDefinitionSource {
                kind,
                gts_file_path: read_string(s, "GtsFilePath", "Source")?,
                assets_file_path: read_string(s, "AssetsFilePath", "Source")?,
                asset_entry_name: read_string(s, "AssetEntryName", "Source")?,
            };
        }
        Ok(def)
    }

    /// The definition as a JSON value, in the .NET member order.
    pub fn to_json_value(def: &TilesheetDefinition) -> JsonValue {
        let mut image = Vec::new();
        push_opt(&mut image, "FilePath", &def.image.file_path);
        push_opt(&mut image, "AssetsFilePath", &def.image.assets_file_path);
        push_opt(&mut image, "AssetEntryName", &def.image.asset_entry_name);
        let regions = def
            .regions
            .iter()
            .map(|r| {
                let frames = r
                    .frames
                    .iter()
                    .map(|f| {
                        let mut m = vec![("XTile".to_string(), (f.x_tile as f64).into()), ("YTile".to_string(), (f.y_tile as f64).into())];
                        if let Some(a) = f.collision_adjust {
                            m.push(("CollisionAdjust".into(), adjust_json(a)));
                        }
                        if let Some(t) = f.collision_type {
                            m.push(("CollisionType".into(), t.name().into()));
                        }
                        JsonValue::Object(m)
                    })
                    .collect();
                JsonValue::Object(vec![
                    ("Name".into(), r.name.as_str().into()),
                    ("Area".into(), format!("{}, {}, {}, {}", r.area.x, r.area.y, r.area.width, r.area.height).into()),
                    ("TileSize".into(), format!("{}, {}", r.tile_size.width, r.tile_size.height).into()),
                    ("TilePadding".into(), spacing_json(r.tile_padding)),
                    ("RegionMargin".into(), spacing_json(r.region_margin)),
                    ("Overhang".into(), spacing_json(r.overhang)),
                    ("CollisionAdjust".into(), adjust_json(r.collision_adjust)),
                    ("CollisionType".into(), r.collision_type.name().into()),
                    ("Frames".into(), JsonValue::Array(frames)),
                ])
            })
            .collect();
        let mut members = vec![
            ("Name".to_string(), def.name.as_str().into()),
            ("Image".to_string(), JsonValue::Object(image)),
            ("Regions".to_string(), JsonValue::Array(regions)),
        ];
        if let Some(mask) = def.mask {
            members.push((
                "Mask".into(),
                JsonValue::Object(vec![
                    ("Red".into(), (mask.red as f64).into()),
                    ("Green".into(), (mask.green as f64).into()),
                    ("Blue".into(), (mask.blue as f64).into()),
                    ("Alpha".into(), (mask.alpha as f64).into()),
                    ("Tolerance".into(), (mask.tolerance as f64).into()),
                ]),
            ));
        }
        members.push(("PremultiplyAlpha".into(), def.premultiply_alpha.into()));
        let mut source = vec![("Kind".to_string(), (def.source.kind.number() as f64).into())];
        push_opt(&mut source, "GtsFilePath", &def.source.gts_file_path);
        push_opt(&mut source, "AssetsFilePath", &def.source.assets_file_path);
        push_opt(&mut source, "AssetEntryName", &def.source.asset_entry_name);
        members.push(("Source".into(), JsonValue::Object(source)));
        JsonValue::Object(members)
    }

    /// The definition as indented `.gts` JSON (two spaces).
    pub fn to_json(def: &TilesheetDefinition) -> String {
        Self::to_json_value(def).to_json_pretty()
    }
}

// ---------------------------------------------------------------------------------------------
// Validation

/// Authoring diagnostics for a definition (the .NET `TilesheetDefinitionValidator`): no runtime
/// cost, no image decoded.
#[derive(Clone, Copy, Debug)]
pub struct TilesheetDefinitionValidator;

impl TilesheetDefinitionValidator {
    /// The frame grid a region definition gives, `(columns, rows)` (the loader's arithmetic: the
    /// region margin is taken off the area first, then tile size plus padding per frame).
    pub fn grid_size(region: &TilesheetRegionDefinition) -> (i64, i64) {
        grid_size_of(region.area, region.tile_size, region.tile_padding, region.region_margin)
    }

    /// Every problem found, in plain words (empty = none): duplicate or empty region names, a
    /// non-positive area or tile size, an area outside the image (when its size is given),
    /// negative padding, margin or overhang, inverted collision geometry on a region or a frame,
    /// frames outside the region's grid and duplicate frame coordinates. NEGATIVE collision
    /// insets are legal (they grow the box); only an inverted box is reported.
    pub fn validate(def: &TilesheetDefinition, image_width: Option<i32>, image_height: Option<i32>) -> Vec<String> {
        let mut problems = Vec::new();
        let mut names: Vec<&str> = Vec::new();
        for (i, r) in def.regions.iter().enumerate() {
            let label = if r.name.trim().is_empty() { format!("Region {i}") } else { format!("Region \"{}\"", r.name) };
            if r.name.trim().is_empty() {
                problems.push(format!("Region {i} has an empty name."));
            } else if names.contains(&r.name.as_str()) {
                problems.push(format!("{label} is defined more than once."));
            } else {
                names.push(&r.name);
            }
            if r.area.width <= 0 || r.area.height <= 0 {
                problems.push(format!("{label} has an area of {} x {}; both must be positive.", r.area.width, r.area.height));
            }
            if r.tile_size.width <= 0 || r.tile_size.height <= 0 {
                problems.push(format!("{label} has a tile size of {} x {}; both must be positive.", r.tile_size.width, r.tile_size.height));
            }
            if r.area.x < 0 || r.area.y < 0 {
                problems.push(format!("{label} starts outside the image at ({}, {}).", r.area.x, r.area.y));
            }
            if let Some(w) = image_width {
                if r.area.x as i64 + r.area.width as i64 > w as i64 {
                    problems.push(format!("{label} reaches x = {}, beyond the image width {w}.", r.area.x as i64 + r.area.width as i64));
                }
            }
            if let Some(h) = image_height {
                if r.area.y as i64 + r.area.height as i64 > h as i64 {
                    problems.push(format!("{label} reaches y = {}, beyond the image height {h}.", r.area.y as i64 + r.area.height as i64));
                }
            }
            for (what, s) in [("tile padding", r.tile_padding), ("region margin", r.region_margin), ("overhang", r.overhang)] {
                if s.has_negative() {
                    problems.push(format!("{label} has a negative {what} ({}, {}, {}, {}).", s.left, s.top, s.right, s.bottom));
                }
            }
            if inverted(r.collision_adjust, r.tile_size) {
                problems.push(format!("{label} has a collision adjustment that inverts its collision box."));
            }
            let (columns, rows) = Self::grid_size(r);
            let mut seen: Vec<(i32, i32)> = Vec::new();
            for f in &r.frames {
                if f.x_tile < 0 || f.y_tile < 0 || f.x_tile as i64 >= columns || f.y_tile as i64 >= rows {
                    problems.push(format!("{label} has a frame at ({}, {}) outside its {columns} x {rows} grid.", f.x_tile, f.y_tile));
                }
                if seen.contains(&(f.x_tile, f.y_tile)) {
                    problems.push(format!("{label} has more than one frame record at ({}, {}).", f.x_tile, f.y_tile));
                } else {
                    seen.push((f.x_tile, f.y_tile));
                }
                if let Some(a) = f.collision_adjust {
                    if inverted(a, r.tile_size) {
                        problems.push(format!("{label} frame ({}, {}) has a collision adjustment that inverts its collision box.", f.x_tile, f.y_tile));
                    }
                }
            }
        }
        problems
    }
}

fn inverted(a: CollisionAdjust, tile: Size) -> bool {
    (a.left as i64 + a.right as i64) > tile.width as i64 || (a.top as i64 + a.bottom as i64) > tile.height as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A definition in the documented `.gts` form (written for these tests).
    const SAMPLE: &str = r#"{
  "Name": "Terrain",
  "Image": { "FilePath": "terrain.png" },
  "Regions": [
    {
      "Name": "default",
      "Area": "0, 0, 32, 16",
      "TileSize": "16, 16",
      "TilePadding": { "left": 0, "top": 0, "right": 0, "bottom": 0 },
      "RegionMargin": { "left": 0, "top": 0, "right": 0, "bottom": 0 },
      "Overhang": { "left": 0, "top": 4, "right": 0, "bottom": 0 },
      "CollisionAdjust": { "Top": 1, "Bottom": 1, "Left": 2, "Right": 2 },
      "CollisionType": "Blocking",
      "Frames": [
        { "XTile": 0, "YTile": 0 },
        { "XTile": 1, "YTile": 0, "CollisionAdjust": { "Top": 3, "Bottom": 1, "Left": 1, "Right": 1 }, "CollisionType": "None" }
      ]
    }
  ],
  "PremultiplyAlpha": false,
  "Source": { "Kind": 0 }
}"#;

    #[test]
    fn reads_the_documented_shape() {
        let def = TilesheetDefinitionSerializer::from_json(SAMPLE).unwrap();
        assert_eq!(def.name, "Terrain");
        assert_eq!(def.image.file_path.as_deref(), Some("terrain.png"));
        let r = &def.regions[0];
        assert_eq!(r.area, Rectangle::new(0, 0, 32, 16));
        assert_eq!(r.tile_size, Size::new(16, 16));
        assert_eq!(r.overhang, Spacing::new(0, 4, 0, 0));
        assert_eq!(r.collision_adjust, CollisionAdjust::new(1, 1, 2, 2));
        assert_eq!(r.collision_type, TileCollisionType::Blocking);
        assert_eq!(r.frames[0], TilesheetFrameDefinition { x_tile: 0, y_tile: 0, collision_adjust: None, collision_type: None });
        assert_eq!(r.frames[1].collision_adjust, Some(CollisionAdjust::new(3, 1, 1, 1)));
        assert_eq!(r.frames[1].collision_type, Some(TileCollisionType::None));
        assert!(TilesheetDefinitionValidator::validate(&def, Some(32), Some(16)).is_empty());
    }

    #[test]
    fn writes_what_it_reads_and_the_dotnet_member_names() {
        let mut def = TilesheetDefinitionSerializer::from_json(SAMPLE).unwrap();
        def.mask = Some(TilesheetMaskDefinition { red: 255, green: 0, blue: 255, ..TilesheetMaskDefinition::default() });
        def.source = TilesheetDefinitionSource::packed_definition_file("game.gaf", "sheets/terrain.gts");
        let text = TilesheetDefinitionSerializer::to_json(&def);
        for needle in [
            "\"Area\": \"0, 0, 32, 16\"",
            "\"TileSize\": \"16, 16\"",
            "\"left\": 0",
            "\"Top\": 1",
            "\"CollisionType\": \"Blocking\"",
            "\"XTile\": 1",
            "\"Kind\": 2",
            "\"Tolerance\": 5",
            "\"PremultiplyAlpha\": false",
        ] {
            assert!(text.contains(needle), "missing {needle} in\n{text}");
        }
        assert!(!text.contains("null"), "null members are left out");
        assert!(!text.contains("\"GtsFilePath\""));
        let back = TilesheetDefinitionSerializer::from_json(&text).unwrap();
        assert_eq!(back, def);
        assert_eq!(TilesheetDefinitionSerializer::from_bytes(text.as_bytes()).unwrap(), def);
        let mut bom = vec![0xEF, 0xBB, 0xBF];
        bom.extend_from_slice(text.as_bytes());
        assert_eq!(TilesheetDefinitionSerializer::from_bytes(&bom).unwrap(), def);
        assert!(TilesheetDefinitionSerializer::from_bytes(&[0xFF, 0xFE]).is_err());
    }

    #[test]
    fn older_files_without_collision_members_load_with_defaults() {
        let text = r#"{"Name":"Legacy","Image":{"FilePath":"legacy.png"},"Regions":[{"Name":"default","Area":"0, 0, 16, 16","TileSize":"16, 16"}]}"#;
        let def = TilesheetDefinitionSerializer::from_json(text).unwrap();
        let r = &def.regions[0];
        assert_eq!(r.collision_adjust, CollisionAdjust::NONE);
        assert_eq!(r.collision_type, TileCollisionType::None);
        assert!(r.frames.is_empty());
        assert_eq!(r.tile_padding, Spacing::NONE);
        assert_eq!(def.source.kind, TilesheetDefinitionSourceKind::None);
        assert!(def.mask.is_none());
    }

    #[test]
    fn tolerant_reading() {
        let text = r#"{"name":"x","regions":[{"name":"a","area":{"X":1,"Y":2,"Width":30,"Height":40},
            "tileSize":{"Width":10,"Height":20},"collisionType":1,"Frames":null,"Unknown":[1,2]}],
            "Mask":{"Red":1},"Source":{"Kind":"Generated"},"Extra":true}"#;
        let def = TilesheetDefinitionSerializer::from_json(text).unwrap();
        assert_eq!(def.regions[0].area, Rectangle::new(1, 2, 30, 40));
        assert_eq!(def.regions[0].tile_size, Size::new(10, 20));
        assert_eq!(def.regions[0].collision_type, TileCollisionType::Blocking);
        assert_eq!(def.mask.unwrap(), TilesheetMaskDefinition { red: 1, green: 0, blue: 0, alpha: 255, tolerance: 5 });
        assert_eq!(def.source.kind, TilesheetDefinitionSourceKind::Generated);
        assert_eq!(TilesheetDefinitionSerializer::from_json(r#"{"Regions":[{"Area":"1;2;3;4","TileSize":" 5 , 6 "}]}"#).unwrap().regions[0].area, Rectangle::new(1, 2, 3, 4));
    }

    #[test]
    fn refuses_what_dotnet_refuses() {
        let null_region = r#"{"Name":"x","Regions":[null]}"#;
        let e = TilesheetDefinitionSerializer::from_json(null_region).unwrap_err();
        assert!(e.to_string().contains("GTS Regions cannot contain null entries."), "{e}");
        let null_frame = r#"{"Regions":[{"Name":"a","Frames":[null]}]}"#;
        assert!(TilesheetDefinitionSerializer::from_json(null_frame).is_err());
        for bad in [
            r#"[]"#,
            r#"{"Regions":{}}"#,
            r#"{"Regions":[{"Area":"1, 2, 3"}]}"#,
            r#"{"Regions":[{"Area":"1, 2, x, 4"}]}"#,
            r#"{"Regions":[{"TileSize":5}]}"#,
            r#"{"Regions":[{"CollisionType":"Solid"}]}"#,
            r#"{"Regions":[{"CollisionType":7}]}"#,
            r#"{"Regions":[{"TilePadding":{"left":1.5}}]}"#,
            r#"{"Mask":{"Red":300}}"#,
            r#"{"Source":{"Kind":9}}"#,
            r#"{"PremultiplyAlpha":"yes"}"#,
            r#"{"Name":5}"#,
            r#"{"Name":"x""#,
        ] {
            assert!(TilesheetDefinitionSerializer::from_json(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn validator_reports_each_problem() {
        let region = |name: &str| TilesheetRegionDefinition {
            name: name.into(),
            area: Rectangle::new(0, 0, 32, 16),
            tile_size: Size::new(16, 16),
            ..TilesheetRegionDefinition::default()
        };
        let mut def = TilesheetDefinition { name: "t".into(), regions: vec![region("a"), region("a"), region(" ")], ..TilesheetDefinition::default() };
        def.regions[0].area = Rectangle::new(-1, 0, 0, 16);
        def.regions[1].tile_size = Size::new(0, 16);
        def.regions[1].tile_padding = Spacing::new(-1, 0, 0, 0);
        def.regions[1].overhang = Spacing::new(0, 0, 0, -2);
        def.regions[2].collision_adjust = CollisionAdjust::new(10, 10, 0, 0);
        def.regions[2].collision_type = TileCollisionType::Trigger;
        def.regions[2].frames = vec![
            TilesheetFrameDefinition { x_tile: 2, y_tile: 0, ..Default::default() },
            TilesheetFrameDefinition { x_tile: 0, y_tile: 0, collision_adjust: Some(CollisionAdjust::new(0, 0, 9, 9)), collision_type: None },
            TilesheetFrameDefinition { x_tile: 0, y_tile: 0, ..Default::default() },
            TilesheetFrameDefinition { x_tile: 1, y_tile: 0, collision_adjust: Some(CollisionAdjust::new(-5, -5, -5, -5)), ..Default::default() },
        ];
        let problems = TilesheetDefinitionValidator::validate(&def, Some(16), Some(8));
        let all = problems.join("\n");
        for needle in [
            "area of 0 x 16",
            "starts outside the image",
            "defined more than once",
            "tile size of 0 x 16",
            "negative tile padding",
            "negative overhang",
            "empty name",
            "inverts its collision box",
            "frame at (2, 0) outside its 2 x 1 grid",
            "more than one frame record at (0, 0)",
            "frame (0, 0) has a collision adjustment",
            "beyond the image width 16",
            "beyond the image height 8",
        ] {
            assert!(all.contains(needle), "missing \"{needle}\" in\n{all}");
        }
        assert!(!all.contains("frame (1, 0)"), "negative insets are legal");
        assert_eq!(TilesheetDefinitionValidator::grid_size(&def.regions[1]), (0, 1));
        assert!(TilesheetDefinitionValidator::validate(&TilesheetDefinition::default(), None, None).is_empty());
    }

    #[test]
    fn mask_and_premultiply_work_on_rgba_bytes() {
        let mask = TilesheetMaskDefinition { red: 255, green: 0, blue: 255, alpha: 255, tolerance: 5 };
        let mut px = vec![255, 0, 255, 255, 252, 3, 250, 255, 240, 0, 255, 255, 1, 2];
        assert_eq!(mask.apply_to_rgba(&mut px), 2);
        assert_eq!(&px[..8], &[0; 8]);
        assert_eq!(&px[8..12], &[240, 0, 255, 255]);
        assert_eq!(&px[12..], &[1, 2], "a partial pixel is left alone");
        let mut p = vec![200, 100, 50, 128, 10, 20, 30, 0, 9, 9, 9, 255];
        premultiply_rgba(&mut p);
        assert_eq!(p, vec![100, 50, 25, 128, 0, 0, 0, 0, 9, 9, 9, 255]);
    }

    #[test]
    fn source_kinds_and_factories() {
        for n in 0..4 {
            let k = TilesheetDefinitionSourceKind::from_number(n).unwrap();
            assert_eq!(k.number(), n);
            assert_eq!(TilesheetDefinitionSourceKind::from_name(k.name()), Some(k));
        }
        assert_eq!(TilesheetDefinitionSourceKind::from_number(4), None);
        assert_eq!(TilesheetDefinitionSource::loose_definition_file("a.gts").gts_file_path.as_deref(), Some("a.gts"));
        assert_eq!(TilesheetDefinitionSource::generated().kind, TilesheetDefinitionSourceKind::Generated);
        assert_eq!(TilesheetDefinitionSource::none(), TilesheetDefinitionSource::default());
        assert_eq!(TilesheetImageDefinition::file("x.png").file_path.as_deref(), Some("x.png"));
    }
}
