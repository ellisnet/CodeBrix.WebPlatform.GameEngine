//! Reading a TMX map and TSX tile sets from the crate's [`XmlElement`] tree.

use super::data::{decode_base64, decode_csv};
use super::model::*;
use crate::error::EngineError;
use crate::math::{Color, Point, RectangleF, Vector2};
use crate::scene::MAX_LAYER_CELLS;
use crate::xml::{parse_xml, parse_xml_bytes_with, XmlElement, XmlParser};

/// The most tile-layer cells one map may hold in all its layers together (each layer is also
/// limited to [`MAX_LAYER_CELLS`]): a broken or hostile file is refused before anything that size
/// is allocated.
pub const MAX_MAP_CELLS: usize = 2 * MAX_LAYER_CELLS;

fn err(message: impl Into<String>) -> EngineError {
    EngineError::format("Tiled map", message)
}

fn attr_u32(e: &XmlElement, name: &str) -> Result<Option<u32>, EngineError> {
    match e.attribute(name) {
        None => Ok(None),
        Some(v) => v.trim().parse::<u32>().map(Some).map_err(|_| err(format!("<{}> has {name}=\"{v}\", which is not a whole number of 0 or more", e.name))),
    }
}

fn attr_i32(e: &XmlElement, name: &str) -> Result<Option<i32>, EngineError> {
    match e.attribute(name) {
        None => Ok(None),
        Some(v) => v.trim().parse::<i32>().map(Some).map_err(|_| err(format!("<{}> has {name}=\"{v}\", which is not a whole number", e.name))),
    }
}

fn attr_f32(e: &XmlElement, name: &str) -> Result<Option<f32>, EngineError> {
    match e.attribute(name) {
        None => Ok(None),
        Some(v) => match v.trim().parse::<f32>() {
            Ok(x) if x.is_finite() => Ok(Some(x)),
            _ => Err(err(format!("<{}> has {name}=\"{v}\", which is not a number", e.name))),
        },
    }
}

fn attr_bool(e: &XmlElement, name: &str, default: bool) -> bool {
    match e.attribute(name).map(str::trim) {
        Some("1") | Some("true") => true,
        Some("0") | Some("false") => false,
        _ => default,
    }
}

fn required_positive(e: &XmlElement, name: &str) -> Result<u32, EngineError> {
    match attr_u32(e, name)? {
        Some(v) if v > 0 => Ok(v),
        Some(_) => Err(err(format!("<{}> has {name}=0; it must be at least 1", e.name))),
        None => Err(err(format!("<{}> has no {name}", e.name))),
    }
}

/// Reads a Tiled colour: `#AARRGGBB`, `#RRGGBB` (the `#` optional); `None` for an empty value.
pub fn parse_color(text: &str) -> Result<Option<Color>, EngineError> {
    let t = text.trim().trim_start_matches('#');
    if t.is_empty() {
        return Ok(None);
    }
    let v = u32::from_str_radix(t, 16).map_err(|_| err(format!("\"{text}\" is not a colour")))?;
    match t.len() {
        6 => Ok(Some(Color::from_argb(0xFF00_0000 | v))),
        8 => Ok(Some(Color::from_argb(v))),
        _ => Err(err(format!("\"{text}\" is not a colour (#RRGGBB or #AARRGGBB)"))),
    }
}

fn attr_color(e: &XmlElement, name: &str) -> Result<Option<Color>, EngineError> {
    e.attribute(name).map_or(Ok(None), parse_color)
}

/// Reads a `<properties>` element (or nothing, when the element has none).
pub fn parse_properties(parent: &XmlElement) -> Result<TiledProperties, EngineError> {
    let Some(props) = parent.child("properties") else { return Ok(TiledProperties::default()) };
    let mut items = Vec::new();
    for p in props.children_named("property") {
        let name = p.attribute("name").ok_or_else(|| err("a <property> has no name"))?.to_string();
        let kind = p.attribute("type").unwrap_or("string");
        let raw = p.attribute("value").map(str::to_string).unwrap_or_else(|| p.text.clone());
        let bad = |what: &str| err(format!("the property \"{name}\" is a {what} but holds \"{raw}\""));
        let value = match kind {
            "int" => TiledPropertyValue::Int(raw.trim().parse::<f64>().ok().filter(|v| v.fract() == 0.0).map(|v| v as i64).ok_or_else(|| bad("int"))?),
            "float" => TiledPropertyValue::Float(raw.trim().parse().map_err(|_| bad("float"))?),
            "bool" => TiledPropertyValue::Bool(match raw.trim() {
                "true" | "1" => true,
                "false" | "0" | "" => false,
                _ => return Err(bad("bool")),
            }),
            "color" => TiledPropertyValue::Color(parse_color(&raw)?),
            "file" => TiledPropertyValue::File(raw),
            "object" => TiledPropertyValue::Object(if raw.trim().is_empty() { 0 } else { raw.trim().parse().map_err(|_| bad("object"))? }),
            "class" => TiledPropertyValue::Class(parse_properties(p)?),
            _ => TiledPropertyValue::String(raw),
        };
        items.push(TiledProperty { name, value, custom_type: p.attribute("propertytype").map(str::to_string) });
    }
    Ok(TiledProperties { items })
}

fn parse_image(e: &XmlElement) -> Result<TiledImage, EngineError> {
    Ok(TiledImage {
        source: e.attribute("source").unwrap_or_default().to_string(),
        width: attr_u32(e, "width")?,
        height: attr_u32(e, "height")?,
        transparent_color: attr_color(e, "trans")?,
    })
}

fn parse_points(text: &str) -> Result<Vec<Vector2>, EngineError> {
    text.split_whitespace()
        .map(|pair| {
            let (x, y) = pair.split_once(',').ok_or_else(|| err(format!("\"{pair}\" is not a point (x,y)")))?;
            let x: f32 = x.trim().parse().map_err(|_| err(format!("\"{pair}\" is not a point")))?;
            let y: f32 = y.trim().parse().map_err(|_| err(format!("\"{pair}\" is not a point")))?;
            Ok(Vector2::new(x, y))
        })
        .collect()
}

fn parse_object(e: &XmlElement, warnings: &mut Vec<String>) -> Result<TiledObject, EngineError> {
    let id = attr_u32(e, "id")?.unwrap_or(0);
    let mut shape = TiledShape::Rectangle;
    if e.child("ellipse").is_some() {
        shape = TiledShape::Ellipse;
    } else if e.child("point").is_some() {
        shape = TiledShape::Point;
    } else if let Some(p) = e.child("polygon") {
        shape = TiledShape::Polygon(parse_points(p.attribute("points").unwrap_or_default())?);
    } else if let Some(p) = e.child("polyline") {
        shape = TiledShape::Polyline(parse_points(p.attribute("points").unwrap_or_default())?);
    } else if let Some(t) = e.child("text") {
        shape = TiledShape::Text(TiledText {
            text: t.text.clone(),
            font_family: t.attribute("fontfamily").map(str::to_string),
            pixel_size: attr_f32(t, "pixelsize")?.unwrap_or(16.0),
            wrap: attr_bool(t, "wrap", false),
            color: attr_color(t, "color")?.unwrap_or(Color::BLACK),
            bold: attr_bool(t, "bold", false),
            italic: attr_bool(t, "italic", false),
            halign: t.attribute("halign").unwrap_or("left").to_string(),
            valign: t.attribute("valign").unwrap_or("top").to_string(),
        });
    }
    let gid = attr_u32(e, "gid")?;
    if gid.is_some() {
        shape = TiledShape::Tile;
    }
    let template = e.attribute("template").map(str::to_string);
    if let Some(t) = &template {
        warnings.push(format!("object {id} is made from the template \"{t}\", which is not read; only the values written on the object are imported"));
    }
    Ok(TiledObject {
        id,
        name: e.attribute("name").unwrap_or_default().to_string(),
        object_type: e.attribute("type").or_else(|| e.attribute("class")).unwrap_or_default().to_string(),
        bounds: RectangleF::new(
            attr_f32(e, "x")?.unwrap_or(0.0),
            attr_f32(e, "y")?.unwrap_or(0.0),
            attr_f32(e, "width")?.unwrap_or(0.0),
            attr_f32(e, "height")?.unwrap_or(0.0),
        ),
        rotation: attr_f32(e, "rotation")?.unwrap_or(0.0),
        visible: attr_bool(e, "visible", true),
        properties: parse_properties(e)?,
        shape,
        gid,
        tile: None,
        template,
    })
}

fn parse_object_group(e: &XmlElement, ctx: &LayerContext, document_index: usize, warnings: &mut Vec<String>) -> Result<TiledObjectGroup, EngineError> {
    Ok(TiledObjectGroup {
        id: attr_u32(e, "id")?.unwrap_or(0),
        name: e.attribute("name").unwrap_or_default().to_string(),
        objects: e.children_named("object").map(|o| parse_object(o, warnings)).collect::<Result<_, _>>()?,
        offset: ctx.offset + offset_of(e)?,
        visible: ctx.visible && attr_bool(e, "visible", true),
        opacity: ctx.opacity * attr_f32(e, "opacity")?.unwrap_or(1.0),
        color: attr_color(e, "color")?,
        draw_order: e.attribute("draworder").map(str::to_string),
        properties: parse_properties(e)?,
        document_index,
        group_path: ctx.path.clone(),
    })
}

fn offset_of(e: &XmlElement) -> Result<Vector2, EngineError> {
    Ok(Vector2::new(attr_f32(e, "offsetx")?.unwrap_or(0.0), attr_f32(e, "offsety")?.unwrap_or(0.0)))
}

fn parallax_of(e: &XmlElement) -> Result<Vector2, EngineError> {
    Ok(Vector2::new(attr_f32(e, "parallaxx")?.unwrap_or(1.0), attr_f32(e, "parallaxy")?.unwrap_or(1.0)))
}

impl TiledTileset {
    /// Reads a tile set: an embedded `<tileset>` of a map, or the root of a TSX document.
    /// `first_gid` is the map's `firstgid` for it; `source` the TSX file it came from.
    pub fn from_tsx(e: &XmlElement, first_gid: u32, source: Option<&str>) -> Result<TiledTileset, EngineError> {
        if e.name != "tileset" {
            return Err(err(format!("a tile set document starts with <tileset>, not <{}>", e.name)));
        }
        let name = match e.attribute("name").filter(|n| !n.is_empty()) {
            Some(n) => n.to_string(),
            None => source.map(file_stem).unwrap_or_default(),
        };
        let tile_width = required_positive(e, "tilewidth")?;
        let tile_height = required_positive(e, "tileheight")?;
        let spacing = attr_u32(e, "spacing")?.unwrap_or(0);
        let margin = attr_u32(e, "margin")?.unwrap_or(0);
        let image = e.child("image").map(parse_image).transpose()?;
        let mut columns = attr_u32(e, "columns")?.unwrap_or(0);
        let mut tile_count = attr_u32(e, "tilecount")?.unwrap_or(0);
        if let Some(img) = &image {
            if let (Some(w), Some(h)) = (img.width, img.height) {
                // In 64 bits: a hostile spacing or margin must not overflow (the result is capped).
                let fit = |size: u32, tile: u32| {
                    let n = (size as u64 + spacing as u64).saturating_sub(2 * margin as u64) / (tile as u64 + spacing as u64);
                    u32::try_from(n).unwrap_or(u32::MAX)
                };
                if columns == 0 {
                    columns = fit(w, tile_width);
                }
                if tile_count == 0 {
                    tile_count = columns.saturating_mul(fit(h, tile_height));
                }
            }
        }
        let mut tiles = Vec::new();
        let mut ignored = Vec::new();
        for t in e.children_named("tile") {
            let id = attr_u32(t, "id")?.ok_or_else(|| err(format!("a <tile> of the tile set \"{name}\" has no id")))?;
            let animation = match t.child("animation") {
                Some(a) => a
                    .children_named("frame")
                    .map(|f| {
                        Ok(TiledFrame {
                            tile_id: attr_u32(f, "tileid")?.ok_or_else(|| err("an animation <frame> has no tileid"))?,
                            duration_seconds: attr_u32(f, "duration")?.unwrap_or(0) as f64 / 1000.0,
                        })
                    })
                    .collect::<Result<_, EngineError>>()?,
                None => Vec::new(),
            };
            let collision = t.child("objectgroup").map(|g| parse_object_group(g, &LayerContext::root(), 0, &mut ignored)).transpose()?;
            tiles.push(TiledTile {
                id,
                tile_type: t.attribute("type").or_else(|| t.attribute("class")).map(str::to_string),
                probability: attr_f32(t, "probability")?.map(f64::from),
                properties: parse_properties(t)?,
                image: t.child("image").map(parse_image).transpose()?,
                animation,
                collision,
            });
        }
        if image.is_none() && tile_count == 0 {
            tile_count = tiles.iter().map(|t| t.id.saturating_add(1)).max().unwrap_or(0);
        }
        let tile_offset = match e.child("tileoffset") {
            Some(o) => Point::new(attr_i32(o, "x")?.unwrap_or(0), attr_i32(o, "y")?.unwrap_or(0)),
            None => Point::new(0, 0),
        };
        Ok(TiledTileset {
            first_gid,
            name,
            source: source.map(str::to_string),
            tile_width,
            tile_height,
            spacing,
            margin,
            tile_count,
            columns,
            tile_offset,
            object_alignment: e.attribute("objectalignment").map(str::to_string),
            image,
            tiles,
            properties: parse_properties(e)?,
        })
    }
}

fn file_stem(path: &str) -> String {
    let file = path.rsplit(['/', '\\']).next().unwrap_or(path);
    file.rsplit_once('.').map_or(file, |(s, _)| s).to_string()
}

#[derive(Clone)]
struct LayerContext {
    offset: Vector2,
    opacity: f32,
    visible: bool,
    parallax: Vector2,
    path: Vec<String>,
}

impl LayerContext {
    fn root() -> LayerContext {
        LayerContext { offset: Vector2::ZERO, opacity: 1.0, visible: true, parallax: Vector2::ONE, path: Vec::new() }
    }
}

fn read_data(data: &XmlElement, count: usize, what: &str, warnings: &mut Vec<String>) -> Result<Vec<u32>, EngineError> {
    match data.attribute("encoding").map(str::trim) {
        Some("csv") => decode_csv(&data.text, count),
        Some("base64") => decode_base64(&data.text, data.attribute("compression"), count),
        Some(other) => Err(EngineError::Unsupported(format!("Tiled layer data encoding \"{other}\" is not known"))),
        None => {
            if data.attribute("compression").is_some_and(|c| !c.trim().is_empty()) {
                return Err(EngineError::Unsupported("compressed Tiled layer data without an encoding".into()));
            }
            let mut values: Vec<u32> = data.children_named("tile").map(|t| attr_u32(t, "gid").map(|g| g.unwrap_or(0))).collect::<Result<_, _>>()?;
            if values.len() > count {
                return Err(err(format!("the XML layer data of {what} holds {} tiles; the layer has {count} cells", values.len())));
            }
            if values.len() < count {
                warnings.push(format!("the layer data of {what} holds {} of its {count} cells; the rest are empty", values.len()));
                values.resize(count, 0);
            }
            Ok(values)
        }
    }
}

/// The cell count of a `w x h` grid, refused (an error naming `what`) beyond
/// [`MAX_LAYER_CELLS`] or beyond what the map may still hold.
fn checked_cells(w: u64, h: u64, budget: &mut usize, what: &str) -> Result<usize, EngineError> {
    let count = w.checked_mul(h).filter(|n| *n <= MAX_LAYER_CELLS as u64).ok_or_else(|| {
        err(format!("{what} is {w} x {h} cells, more than the {MAX_LAYER_CELLS} cells the engine reads into one layer"))
    })? as usize;
    *budget = budget
        .checked_sub(count)
        .ok_or_else(|| err(format!("the map's tile layers hold more than the {MAX_MAP_CELLS} cells the engine reads from one map")))?;
    Ok(count)
}

fn parse_tile_layer(
    e: &XmlElement,
    infinite: bool,
    ctx: &LayerContext,
    document_index: usize,
    budget: &mut usize,
    warnings: &mut Vec<String>,
) -> Result<TiledTileLayer, EngineError> {
    let name = e.attribute("name").unwrap_or_default().to_string();
    let what = format!("the layer \"{name}\"");
    let data = e.child("data").ok_or_else(|| err(format!("{what} has no <data>")))?;
    let (start, width, height, cells) = if infinite || data.child("chunk").is_some() {
        let mut chunks = Vec::new();
        // The chunks' cells, counted against a budget of their own: together they must fit one
        // layer, whatever their positions.
        let mut chunk_budget = MAX_LAYER_CELLS;
        for c in data.children_named("chunk") {
            let (cx, cy) = (attr_i32(c, "x")?.unwrap_or(0), attr_i32(c, "y")?.unwrap_or(0));
            let (cw, ch) = (required_positive(c, "width")?, required_positive(c, "height")?);
            let count = checked_cells(cw as u64, ch as u64, &mut chunk_budget, &format!("a chunk of {what}"))?;
            let mut chunk = c.clone();
            for (k, v) in &data.attributes {
                if chunk.attribute(k).is_none() {
                    chunk.attributes.push((k.clone(), v.clone()));
                }
            }
            let values = read_data(&chunk, count, &what, warnings)?;
            chunks.push((cx, cy, cw, ch, values));
        }
        if chunks.is_empty() {
            (Point::new(0, 0), 0, 0, Vec::new())
        } else {
            // The bounding box in 64 bits: chunks far apart must not wrap round.
            let min_x = chunks.iter().map(|c| c.0).min().unwrap_or(0);
            let min_y = chunks.iter().map(|c| c.1).min().unwrap_or(0);
            let max_x = chunks.iter().map(|c| c.0 as i64 + c.2 as i64).max().unwrap_or(0);
            let max_y = chunks.iter().map(|c| c.1 as i64 + c.3 as i64).max().unwrap_or(0);
            let (w64, h64) = ((max_x - min_x as i64) as u64, (max_y - min_y as i64) as u64);
            let count = checked_cells(w64, h64, budget, &format!("{what} (the box round its chunks)"))?;
            let (w, h) = (w64 as u32, h64 as u32);
            let mut cells = vec![0u32; count];
            for (cx, cy, cw, ch, values) in chunks {
                let (ox, oy) = ((cx as i64 - min_x as i64) as usize, (cy as i64 - min_y as i64) as usize);
                for r in 0..ch as usize {
                    for c in 0..cw as usize {
                        if let (Some(slot), Some(v)) = (cells.get_mut((oy + r) * w as usize + ox + c), values.get(r * cw as usize + c)) {
                            *slot = *v;
                        }
                    }
                }
            }
            (Point::new(min_x, min_y), w, h, cells)
        }
    } else {
        let width = required_positive(e, "width")?;
        let height = required_positive(e, "height")?;
        let count = checked_cells(width as u64, height as u64, budget, &what)?;
        (Point::new(0, 0), width, height, read_data(data, count, &what, warnings)?)
    };
    let parallax = parallax_of(e)?;
    Ok(TiledTileLayer {
        id: attr_u32(e, "id")?.unwrap_or(0),
        name,
        width,
        height,
        start,
        offset: ctx.offset + offset_of(e)?,
        opacity: ctx.opacity * attr_f32(e, "opacity")?.unwrap_or(1.0),
        visible: ctx.visible && attr_bool(e, "visible", true),
        parallax: Vector2::new(ctx.parallax.x * parallax.x, ctx.parallax.y * parallax.y),
        tint: attr_color(e, "tintcolor")?,
        properties: parse_properties(e)?,
        cells,
        document_index,
        group_path: ctx.path.clone(),
    })
}

fn parse_layers(
    parent: &XmlElement,
    infinite: bool,
    ctx: &LayerContext,
    out: &mut Vec<TiledLayer>,
    budget: &mut usize,
    warnings: &mut Vec<String>,
) -> Result<(), EngineError> {
    for e in &parent.children {
        let index = out.len();
        match e.name.as_str() {
            "layer" => out.push(TiledLayer::Tiles(parse_tile_layer(e, infinite, ctx, index, budget, warnings)?)),
            "objectgroup" => out.push(TiledLayer::Objects(parse_object_group(e, ctx, index, warnings)?)),
            "imagelayer" => {
                let parallax = parallax_of(e)?;
                out.push(TiledLayer::Image(TiledImageLayer {
                    id: attr_u32(e, "id")?.unwrap_or(0),
                    name: e.attribute("name").unwrap_or_default().to_string(),
                    image: e.child("image").map(parse_image).transpose()?,
                    offset: ctx.offset + offset_of(e)?,
                    opacity: ctx.opacity * attr_f32(e, "opacity")?.unwrap_or(1.0),
                    visible: ctx.visible && attr_bool(e, "visible", true),
                    repeat_x: attr_bool(e, "repeatx", false),
                    repeat_y: attr_bool(e, "repeaty", false),
                    parallax: Vector2::new(ctx.parallax.x * parallax.x, ctx.parallax.y * parallax.y),
                    properties: parse_properties(e)?,
                    document_index: index,
                    group_path: ctx.path.clone(),
                }))
            }
            "group" => {
                let parallax = parallax_of(e)?;
                let mut path = ctx.path.clone();
                path.push(e.attribute("name").unwrap_or_default().to_string());
                let inner = LayerContext {
                    offset: ctx.offset + offset_of(e)?,
                    opacity: ctx.opacity * attr_f32(e, "opacity")?.unwrap_or(1.0),
                    visible: ctx.visible && attr_bool(e, "visible", true),
                    parallax: Vector2::new(ctx.parallax.x * parallax.x, ctx.parallax.y * parallax.y),
                    path,
                };
                parse_layers(e, infinite, &inner, out, budget, warnings)?;
            }
            _ => {}
        }
    }
    Ok(())
}

impl TiledMap {
    /// Reads a TMX map from its bytes (UTF-8) through the XML parser seam
    /// ([`crate::xml::parse_xml`], the platform's XML reader; [`from_bytes_with_parser`](Self::from_bytes_with_parser)
    /// takes a parser of the caller's). An external tile set is asked
    /// for by its `source` as written and handed back as the TSX file's BYTES (the game fetched
    /// them; the engine never fetches).
    pub fn from_bytes(tmx: &[u8], resolve_tileset: &mut dyn FnMut(&str) -> Result<Vec<u8>, EngineError>) -> Result<TiledMap, EngineError> {
        TiledMap::from_bytes_with_parser(tmx, resolve_tileset, parse_xml)
    }

    /// [`from_bytes`](Self::from_bytes) with a parser of the caller's (for the map and every
    /// external tile set).
    pub fn from_bytes_with_parser(
        tmx: &[u8],
        resolve_tileset: &mut dyn FnMut(&str) -> Result<Vec<u8>, EngineError>,
        parser: XmlParser,
    ) -> Result<TiledMap, EngineError> {
        let root = parse_xml_bytes_with(tmx, parser)?;
        TiledMap::from_xml_with(&root, &mut |source: &str| {
            let bytes = resolve_tileset(source)?;
            parse_xml_bytes_with(&bytes, parser)
        })
    }

    /// Reads a TMX map whose tile sets are all embedded. A map naming an external TSX tile set
    /// is refused (NotFound, naming the file): read it with [`TiledMap::from_xml_with`].
    pub fn from_xml(root: &XmlElement) -> Result<TiledMap, EngineError> {
        TiledMap::from_xml_with(root, &mut |source: &str| {
            Err(EngineError::not_found(format!(
                "the external tile set \"{source}\": read the map with TiledMap::from_xml_with and hand over the TSX document"
            )))
        })
    }

    /// Reads a TMX map; an external tile set (`<tileset firstgid source="x.tsx"/>`) is asked
    /// for by its `source` as written (relative to the map) and handed back as its document's
    /// root element (the game fetched and parsed it; the engine never fetches).
    pub fn from_xml_with(root: &XmlElement, resolve_tileset: &mut dyn FnMut(&str) -> Result<XmlElement, EngineError>) -> Result<TiledMap, EngineError> {
        if root.name != "map" {
            return Err(err(format!("a Tiled map document starts with <map>, not <{}>", root.name)));
        }
        let orientation_name = root.attribute("orientation").unwrap_or("orthogonal");
        let orientation = TiledOrientation::from_name(orientation_name)
            .ok_or_else(|| EngineError::Unsupported(format!("the Tiled map orientation \"{orientation_name}\" is not known")))?;
        let infinite = attr_bool(root, "infinite", false);
        let mut warnings = Vec::new();
        let (width, height) = if infinite {
            (attr_u32(root, "width")?.unwrap_or(0), attr_u32(root, "height")?.unwrap_or(0))
        } else {
            (required_positive(root, "width")?, required_positive(root, "height")?)
        };
        let render_order = match root.attribute("renderorder") {
            None => TiledRenderOrder::RightDown,
            Some(r) => TiledRenderOrder::from_name(r).unwrap_or_else(|| {
                warnings.push(format!("the render order \"{r}\" is not known; right-down is used"));
                TiledRenderOrder::RightDown
            }),
        };
        let stagger_axis = match root.attribute("staggeraxis") {
            Some("x") => TiledStaggerAxis::X,
            _ => TiledStaggerAxis::Y,
        };
        let stagger_index = match root.attribute("staggerindex") {
            Some("even") => TiledStaggerIndex::Even,
            _ => TiledStaggerIndex::Odd,
        };
        let mut tilesets = Vec::new();
        for t in root.children_named("tileset") {
            let first_gid = required_positive(t, "firstgid")?;
            let set = match t.attribute("source") {
                Some(source) => {
                    let doc = resolve_tileset(source)?;
                    TiledTileset::from_tsx(&doc, first_gid, Some(source))?
                }
                None => TiledTileset::from_tsx(t, first_gid, None)?,
            };
            tilesets.push(set);
        }
        tilesets.sort_by_key(|t: &TiledTileset| t.first_gid);
        let mut layers = Vec::new();
        let mut budget = MAX_MAP_CELLS;
        parse_layers(root, infinite, &LayerContext::root(), &mut layers, &mut budget, &mut warnings)?;
        let mut map = TiledMap {
            version: root.attribute("version").map(str::to_string),
            tiled_version: root.attribute("tiledversion").map(str::to_string),
            orientation,
            render_order,
            width,
            height,
            tile_width: required_positive(root, "tilewidth")?,
            tile_height: required_positive(root, "tileheight")?,
            hex_side_length: attr_u32(root, "hexsidelength")?,
            stagger_axis,
            stagger_index,
            infinite,
            background_color: attr_color(root, "backgroundcolor")?,
            properties: parse_properties(root)?,
            tilesets,
            layers: Vec::new(),
            warnings: Vec::new(),
        };
        // Tile objects point at tile sets: resolve them once every set is read.
        for layer in &mut layers {
            if let TiledLayer::Objects(group) = layer {
                for o in &mut group.objects {
                    if let Some(raw) = o.gid {
                        o.tile = map.tile_info(raw);
                        if o.tile.is_none() {
                            warnings.push(format!("object {} names the tile id {}, which no tile set holds", o.id, raw & !super::data::FLAG_BITS));
                        }
                    }
                }
            }
        }
        map.layers = layers;
        map.warnings = warnings;
        Ok(map)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::xml::test_support::parse_for_tests;

    #[test]
    fn colours() {
        assert_eq!(parse_color("#ff8000").unwrap(), Some(Color::from_argb(0xFFFF8000)));
        assert_eq!(parse_color("80ff8000").unwrap(), Some(Color::from_argb(0x80FF8000)));
        assert_eq!(parse_color("").unwrap(), None);
        assert!(parse_color("#12345").is_err());
        assert!(parse_color("#gggggg").is_err());
    }

    #[test]
    fn properties_of_every_type() {
        let e = parse_for_tests(
            r##"<x><properties>
              <property name="s" value="hi"/>
              <property name="multi">line one
line two</property>
              <property name="i" type="int" value="-3"/>
              <property name="f" type="float" value="2.5"/>
              <property name="b" type="bool" value="true"/>
              <property name="c" type="color" value="#ff0000ff"/>
              <property name="file" type="file" value="a.png"/>
              <property name="o" type="object" value="12"/>
              <property name="cls" type="class" propertytype="Door"><properties><property name="locked" type="bool" value="false"/></properties></property>
            </properties></x>"##,
        );
        let p = parse_properties(&e).unwrap();
        assert_eq!(p.get_str("s").as_deref(), Some("hi"));
        assert_eq!(p.get_str("multi").as_deref(), Some("line one\nline two"));
        assert_eq!(p.get_i64("i"), Some(-3));
        assert_eq!(p.get_f64("i"), Some(-3.0));
        assert_eq!(p.get_f64("f"), Some(2.5));
        assert_eq!(p.get_bool("b"), Some(true));
        assert_eq!(p.get("c"), Some(&TiledPropertyValue::Color(Some(Color::from_argb(0xFF0000FF)))));
        assert_eq!(p.get_str("c").as_deref(), Some("#ff0000ff"));
        assert_eq!(p.get("file"), Some(&TiledPropertyValue::File("a.png".into())));
        assert_eq!(p.get("o"), Some(&TiledPropertyValue::Object(12)));
        let TiledPropertyValue::Class(inner) = p.get("cls").unwrap() else { panic!() };
        assert_eq!(inner.get_bool("locked"), Some(false));
        assert_eq!(p.items.iter().find(|x| x.name == "cls").unwrap().custom_type.as_deref(), Some("Door"));
        assert!(p.get_ignore_case("S").is_some());
        assert_eq!(p.get_bool("s"), None);
        assert_eq!(p.get_str("cls"), None);
        let bad = parse_for_tests(r#"<x><properties><property name="i" type="int" value="x"/></properties></x>"#);
        assert!(parse_properties(&bad).is_err());
        let nameless = parse_for_tests(r#"<x><properties><property value="x"/></properties></x>"#);
        assert!(parse_properties(&nameless).is_err());
    }

    #[test]
    fn a_tsx_tile_set() {
        let e = parse_for_tests(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<tileset version="1.10" name="" tilewidth="16" tileheight="16" spacing="1" margin="2">
 <tileoffset x="0" y="-4"/>
 <image source="tiles.png" width="71" height="37" trans="ff00ff"/>
 <tile id="1" type="water" probability="0.5">
  <properties><property name="collision" value="trigger"/></properties>
  <animation><frame tileid="1" duration="100"/><frame tileid="2" duration="250"/></animation>
  <objectgroup draworder="index"><object id="1" x="2" y="3" width="10" height="11"/></objectgroup>
 </tile>
</tileset>"#,
        );
        let t = TiledTileset::from_tsx(&e, 5, Some("sets/terrain.tsx")).unwrap();
        assert_eq!(t.name, "terrain", "no name: the file's stem");
        assert_eq!((t.columns, t.tile_count), (4, 8), "worked out from the image: (71 + 1 - 4) / 17 = 4, (37 + 1 - 4) / 17 = 2");
        assert_eq!(t.tile_offset, Point::new(0, -4));
        assert_eq!(t.image.as_ref().unwrap().transparent_color, Some(Color::from_argb(0xFFFF00FF)));
        let tile = t.tile(1).unwrap();
        assert_eq!(tile.tile_type.as_deref(), Some("water"));
        assert_eq!(tile.animation, vec![TiledFrame { tile_id: 1, duration_seconds: 0.1 }, TiledFrame { tile_id: 2, duration_seconds: 0.25 }]);
        assert_eq!(tile.collision.as_ref().unwrap().objects[0].bounds, RectangleF::new(2.0, 3.0, 10.0, 11.0));
        assert_eq!(t.last_gid(), 12);
        assert_eq!(t.grid_of(5), Some((1, 1)));
        assert!(!t.is_image_collection());
        assert!(TiledTileset::from_tsx(&parse_for_tests("<map/>"), 1, None).is_err());
        assert!(TiledTileset::from_tsx(&parse_for_tests(r#"<tileset tilewidth="0" tileheight="2"/>"#), 1, None).is_err());
        assert_eq!(file_stem("a\\b\\c.tsx"), "c");
    }

    #[test]
    fn an_image_collection_counts_its_tiles() {
        let e = parse_for_tests(r#"<tileset name="props" tilewidth="32" tileheight="48" tilecount="0" columns="0"><tile id="0"><image source="a.png" width="32" height="48"/></tile><tile id="3"><image source="b.png"/></tile></tileset>"#);
        let t = TiledTileset::from_tsx(&e, 1, None).unwrap();
        assert!(t.is_image_collection());
        assert_eq!(t.tile_count, 4);
        assert_eq!(t.grid_of(2), None);
        assert_eq!(t.tile(3).unwrap().image.as_ref().unwrap().source, "b.png");
    }
}
