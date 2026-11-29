use super::data::base64_encode;
use super::*;
use crate::collision::{CollisionAdjust, TileCollisionType};
use crate::engine::Managers;
use crate::error::EngineError;
use crate::ids::TextureId;
use crate::math::{Color, Point, Rectangle, RectangleF, Size, SizeF, Vector2};
use crate::scene::{CoordinateSystemType, Scene, TileArtFit};
use crate::tilesheet::TilesheetRegistry;
use crate::xml::test_support::parse_for_tests;

const ORTHO: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<map version="1.10" tiledversion="1.11.0" orientation="orthogonal" renderorder="right-down" width="4" height="3" tilewidth="16" tileheight="16" infinite="0" backgroundcolor="#203040" nextlayerid="5" nextobjectid="9">
 <properties><property name="music" value="sector1.ogg"/><property name="gravity" type="float" value="9.8"/></properties>
 <tileset firstgid="1" name="terrain" tilewidth="16" tileheight="16" spacing="1" margin="1" tilecount="8" columns="4">
  <image source="terrain.png" width="69" height="35"/>
  <properties><property name="kind" value="ground"/></properties>
  <tile id="1"><properties><property name="collision" value="Blocking "/></properties>
   <objectgroup draworder="index"><object id="1" x="2" y="4" width="12" height="12"/></objectgroup></tile>
  <tile id="2" type="water"><properties><property name="collision" value="trigger"/></properties>
   <animation><frame tileid="2" duration="200"/><frame tileid="3" duration="200"/></animation></tile>
  <tile id="3"><properties><property name="collision" value="nope"/></properties></tile>
 </tileset>
 <layer id="1" name="ground" width="4" height="3" offsetx="8" offsety="-4">
  <data encoding="csv">
1,2,3,4,
0,2147483650,3221225475,0,
5,1610612737,2684354561,8
</data>
 </layer>
 <objectgroup id="2" name="spawns" offsetx="3" offsety="5">
  <object id="1" name="player" type="spawn" x="20" y="30"><point/><properties><property name="facing" value="right"/></properties></object>
  <object id="2" name="zone" x="0" y="0" width="32" height="16" rotation="45"/>
  <object id="3" x="1" y="2" width="10" height="5"><ellipse/></object>
  <object id="4" x="5" y="5"><polygon points="0,0 10,0 5,8"/></object>
  <object id="5" x="5" y="5"><polyline points="0,0 4,4"/></object>
  <object id="6" x="0" y="40" width="64" height="20"><text fontfamily="Space" pixelsize="12" wrap="1" color="#ff0000" halign="center">Hello &amp; welcome</text></object>
  <object id="7" gid="2147483651" x="16" y="48" width="16" height="16" visible="0"/>
  <object id="8" template="door.tx" x="0" y="0"/>
 </objectgroup>
 <imagelayer id="3" name="sky" repeatx="1"><image source="sky.png" width="320" height="200"/></imagelayer>
 <layer id="4" name="deco" width="4" height="3" opacity="0.5" tintcolor="#80ff0000" visible="1" parallaxx="0.5" parallaxy="0.25">
  <data><tile gid="4"/><tile/><tile gid="1"/></data>
 </layer>
</map>"##;

fn textures() -> impl FnMut(&TiledTileset) -> Result<(TextureId, Size), EngineError> {
    let mut next = 0;
    move |set: &TiledTileset| {
        next += 1;
        let img = set.image.as_ref().unwrap();
        Ok((TextureId(next), Size::new(img.width.unwrap_or(64) as i32, img.height.unwrap_or(64) as i32)))
    }
}

fn import(map: &TiledMap, options: &TiledMapImportOptions) -> (Scene, TilesheetRegistry, TiledMapImport) {
    let mut scene = Scene::new();
    let mut sheets = TilesheetRegistry::new();
    let mut tex = textures();
    let result = map.import_into("level", &mut scene, &mut sheets, &mut tex, options).unwrap();
    (scene, sheets, result)
}

#[test]
fn an_orthogonal_map_is_read_completely() {
    let map = TiledMap::from_xml(&parse_for_tests(ORTHO)).unwrap();
    assert_eq!(map.orientation, TiledOrientation::Orthogonal);
    assert_eq!((map.width, map.height, map.tile_width, map.tile_height), (4, 3, 16, 16));
    assert_eq!(map.version.as_deref(), Some("1.10"));
    assert_eq!(map.background_color, Some(Color::from_argb(0xFF203040)));
    assert_eq!(map.properties.get_str("music").as_deref(), Some("sector1.ogg"));
    assert_eq!(map.properties.get_f64("gravity"), Some(9.8));
    assert_eq!(map.layers.len(), 4);
    let ground = map.tile_layers().next().unwrap();
    assert_eq!(ground.cells.len(), 12);
    assert_eq!(ground.offset, Vector2::new(8.0, -4.0));
    assert_eq!(ground.cell(1, 1).unwrap().gid, 2);
    assert!(ground.cell(1, 1).unwrap().flip_horizontal);
    assert_eq!(ground.cell(0, 1), None);
    assert_eq!(ground.cell(9, 9), None);
    assert_eq!(ground.occupied().count(), 10);
    let deco = map.tile_layers().nth(1).unwrap();
    assert_eq!(deco.cells[..3], [4, 0, 1]);
    assert!(map.warnings.iter().any(|w| w.contains("holds 3 of its 12 cells")));
    assert_eq!(deco.document_index, 3);
    assert_eq!(deco.tint, Some(Color::from_argb(0x80FF0000)));
    assert!(map.warnings.iter().any(|w| w.contains("door.tx")));
    let sky = map.image_layers().next().unwrap();
    assert!(sky.repeat_x && !sky.repeat_y);
    assert_eq!(sky.image.as_ref().unwrap().source, "sky.png");
    assert!(map.layer_named("spawns").is_some());
    assert!(map.layer_named("nope").is_none());
}

#[test]
fn objects_are_data_with_their_shapes_and_tiles() {
    let map = TiledMap::from_xml(&parse_for_tests(ORTHO)).unwrap();
    let g = map.object_groups().next().unwrap();
    assert_eq!(g.offset, Vector2::new(3.0, 5.0));
    assert_eq!(g.document_index, 1);
    let o = |id: u32| g.objects.iter().find(|o| o.id == id).unwrap();
    assert_eq!(o(1).shape, TiledShape::Point);
    assert_eq!(o(1).object_type, "spawn");
    assert_eq!(o(1).properties.get_str("facing").as_deref(), Some("right"));
    assert_eq!(o(1).bounds, RectangleF::new(20.0, 30.0, 0.0, 0.0), "the group's offset is NOT folded in");
    assert_eq!(o(2).rotation, 45.0);
    assert_eq!(o(2).shape, TiledShape::Rectangle);
    assert_eq!(o(3).shape, TiledShape::Ellipse);
    assert_eq!(o(4).shape, TiledShape::Polygon(vec![Vector2::new(0.0, 0.0), Vector2::new(10.0, 0.0), Vector2::new(5.0, 8.0)]));
    assert_eq!(o(5).shape, TiledShape::Polyline(vec![Vector2::new(0.0, 0.0), Vector2::new(4.0, 4.0)]));
    let TiledShape::Text(t) = &o(6).shape else { panic!() };
    assert_eq!((t.text.as_str(), t.pixel_size, t.wrap, t.halign.as_str()), ("Hello & welcome", 12.0, true, "center"));
    assert_eq!(t.color, Color::from_argb(0xFFFF0000));
    let tile = o(7).tile.as_ref().unwrap();
    assert_eq!(o(7).shape, TiledShape::Tile);
    assert!(!o(7).visible);
    assert_eq!((tile.tileset_name.as_str(), tile.global_id, tile.local_id), ("terrain", 3, 2));
    assert!(tile.flip_horizontal && !tile.flip_vertical);
    assert_eq!(tile.tile_type.as_deref(), Some("water"));
    assert_eq!(tile.tileset_properties.get_str("kind").as_deref(), Some("ground"));
    assert_eq!(o(8).template.as_deref(), Some("door.tx"));
}

#[test]
fn an_orthogonal_map_imports_into_layers_and_sheets() {
    let map = TiledMap::from_xml(&parse_for_tests(ORTHO)).unwrap();
    let (scene, sheets, r) = import(&map, &TiledMapImportOptions { z_order_base: 10, ..Default::default() });
    assert_eq!(r.layer_names, vec!["ground".to_string(), "deco".to_string()]);
    assert_eq!(r.tilesheet_keys, vec!["level#terrain".to_string()]);
    assert_eq!(r.tile_size, Size::new(16, 16));
    assert_eq!(r.map_size_px, SizeF::new(64.0, 48.0));
    assert_eq!(r.coordinate_system, CoordinateSystemType::Orthogonal);
    assert_eq!(r.object_groups.len(), 1);
    assert_eq!(r.image_layers.len(), 1);
    assert!(r.warnings.iter().any(|w| w.contains("image layer \"sky\"")));
    let sheet = sheets.get(r.tilesheets[0].unwrap()).unwrap();
    let tiles = sheet.region(TILES_REGION).unwrap();
    assert_eq!((tiles.columns(), tiles.rows()), (4, 2), "spacing and margin as Tiled counts them");
    assert_eq!(tiles.frame_source_rect(1, 1), Some(Rectangle::new(1 + 17, 1 + 17, 16, 16)));
    assert_eq!(tiles.frame_source_rect(3, 0), Some(Rectangle::new(1 + 51, 1, 16, 16)));

    let ground = scene.layer(r.layers[0]).unwrap();
    assert_eq!((ground.columns(), ground.rows()), (4, 3));
    assert_eq!(ground.z_order(), 10);
    assert_eq!(ground.origin_px(), Vector2::new(8.0, -4.0));
    assert_eq!(ground.name(), Some("ground"));
    let t = |c, r| ground.tile(c, r).unwrap();
    assert_eq!(t(0, 0).frame.map(|f| (f.x, f.y)), Some((0, 0)));
    assert_eq!(t(3, 0).frame.map(|f| (f.x, f.y)), Some((3, 0)));
    assert_eq!(t(0, 2).frame.map(|f| (f.x, f.y)), Some((0, 1)), "local 4 = column 0, row 1");
    assert_eq!(t(0, 1).frame, None);
    // Collisions: tile 1 (gid 2) Blocking by its own property, with its rectangle as insets.
    assert_eq!(t(1, 0).collision_type, TileCollisionType::Blocking);
    assert!(t(1, 0).collision_type_by_frame);
    assert_eq!(t(1, 0).collision_adjust, CollisionAdjust::new(4, 0, 2, 2));
    assert_eq!(tiles.get_frame_collision_type(1, 0), TileCollisionType::Blocking);
    assert_eq!(tiles.get_frame_collision_adjust(1, 0), CollisionAdjust::new(4, 0, 2, 2));
    assert_eq!(t(2, 0).collision_type, TileCollisionType::Trigger);
    assert_eq!(t(3, 0).collision_type, TileCollisionType::None, "a tile's own unknown value answers None");
    assert_eq!(t(0, 0).collision_type, TileCollisionType::None);
    // Flips: H (gid 2) mirrors; H+V (3) is 180; V+D (1) is 270; H+D (1) is 90.
    assert_eq!(t(2, 1).rotation, 180.0);
    assert_eq!(t(1, 2).rotation, 270.0);
    assert_eq!(t(2, 2).rotation, 90.0);
    assert_eq!(r.mirrored_cells.len(), 1);
    assert_eq!((r.mirrored_cells[0].tile.column, r.mirrored_cells[0].tile.row), (1, 1));
    assert!(r.mirrored_cells[0].flip_horizontal);
    // The animated tile 2, shown at (2, 0) and (1, 1).
    assert_eq!(r.animated_tiles.len(), 1);
    let a = &r.animated_tiles[0];
    assert_eq!(a.frames.iter().map(|(f, s)| (f.x, f.y, *s)).collect::<Vec<_>>(), vec![(2, 0, 0.2), (3, 0, 0.2)]);
    assert_eq!(a.cells.len(), 2);

    let deco = scene.layer(r.layers[1]).unwrap();
    assert_eq!(deco.z_order(), 13);
    assert_eq!(deco.parallax(), 0.5);
    assert!(r.warnings.iter().any(|w| w.contains("parallax 0.5 across and 0.25 down")));
    assert_eq!(deco.tile(0, 0).unwrap().alpha, 0.5);
    assert_eq!(deco.tile(0, 0).unwrap().tint, Color::from_argb(0x80FF0000));
}

#[test]
fn the_collision_selector_and_the_profile_are_honoured() {
    let map = TiledMap::from_xml(&parse_for_tests(ORTHO)).unwrap();
    let options = TiledMapImportOptions {
        collision_selector: Some(Box::new(|t: &TiledTileInfo| if t.local_id == 0 { TileCollisionType::Trigger } else { TileCollisionType::None })),
        collision_profile_name: Some("Walls".into()),
        layer_filter: Some(Box::new(|name: &str| name != "deco")),
        import_object_layers: false,
        ..Default::default()
    };
    let (scene, _, r) = import(&map, &options);
    assert_eq!(r.layers.len(), 1);
    assert!(r.object_groups.is_empty());
    let ground = scene.layer(r.layers[0]).unwrap();
    assert_eq!(ground.tile(0, 0).unwrap().collision_type, TileCollisionType::Trigger);
    assert_eq!(ground.tile(1, 0).unwrap().collision_type, TileCollisionType::None);
    assert_eq!(ground.default_tile_collision_profile(), "Walls");
    assert_eq!(r.tilesheets.len(), 1, "the sheet list does not change with a filter");
    let mut tex = textures();
    let bad = TiledMapImportOptions { collision_profile_name: Some(" ".into()), ..Default::default() };
    assert!(map.import_into("x", &mut Scene::new(), &mut TilesheetRegistry::new(), &mut tex, &bad).is_err());
}

#[test]
fn base64_and_compressed_data() {
    let raw: Vec<u8> = [1u32, 2, 0, 1].iter().flat_map(|v| v.to_le_bytes()).collect();
    let tmx = |data: &str| {
        format!(
            r#"<map orientation="orthogonal" width="2" height="2" tilewidth="8" tileheight="8">
<tileset firstgid="1" name="t" tilewidth="8" tileheight="8" tilecount="2" columns="2"><image source="t.png" width="16" height="8"/></tileset>
<layer id="1" name="l" width="2" height="2">{data}</layer></map>"#
        )
    };
    let ok = TiledMap::from_xml(&parse_for_tests(&tmx(&format!(r#"<data encoding="base64">{}</data>"#, base64_encode(&raw))))).unwrap();
    assert_eq!(ok.tile_layers().next().unwrap().cells, vec![1, 2, 0, 1]);
    for c in ["zlib", "gzip", "zstd"] {
        // "eJw=" is the start of a zlib stream and nothing else: cut short for every kind.
        let e = TiledMap::from_xml(&parse_for_tests(&tmx(&format!(r#"<data encoding="base64" compression="{c}">eJw=</data>"#)))).unwrap_err();
        assert!(matches!(e, EngineError::Format { .. }), "{c}: {e}");
    }
    // A real zlib stream of the layer (Python's zlib.compress of the four cells above).
    let zlib = "eNpjZGBgYGKAAEYgBgAAPAAF";
    let ok = TiledMap::from_xml(&parse_for_tests(&tmx(&format!(r#"<data encoding="base64" compression="zlib">{zlib}</data>"#)))).unwrap();
    assert_eq!(ok.tile_layers().next().unwrap().cells, vec![1, 2, 0, 1]);
    let e = TiledMap::from_xml(&parse_for_tests(&tmx(r#"<data encoding="base64" compression="lz4">eJw=</data>"#))).unwrap_err();
    assert!(matches!(e, EngineError::Unsupported(_)), "{e}");
    assert!(TiledMap::from_xml(&parse_for_tests(&tmx(r#"<data encoding="csv">1,2,0</data>"#))).is_err());
    assert!(TiledMap::from_xml(&parse_for_tests(&tmx(r#"<data encoding="hex">00</data>"#))).is_err());
    assert!(TiledMap::from_xml(&parse_for_tests(&tmx(r#"<data><tile gid="1"/><tile/><tile/><tile/><tile/></data>"#))).is_err());
    assert!(TiledMap::from_xml(&parse_for_tests(&tmx(""))).is_err(), "no <data>");
}

#[test]
fn external_tile_sets_are_handed_in() {
    let tmx = r#"<map orientation="orthogonal" width="1" height="1" tilewidth="8" tileheight="8">
<tileset firstgid="1" source="sets/a.tsx"/><tileset firstgid="5" source="sets/a.tsx"/>
<layer id="1" name="l" width="1" height="1"><data encoding="csv">6</data></layer></map>"#;
    let root = parse_for_tests(tmx);
    let e = TiledMap::from_xml(&root).unwrap_err();
    assert!(matches!(e, EngineError::NotFound(_)) && e.to_string().contains("sets/a.tsx"));
    let tsx = parse_for_tests(r#"<tileset tilewidth="8" tileheight="8" tilecount="4" columns="2"><image source="a.png" width="16" height="16"/></tileset>"#);
    let mut asked = Vec::new();
    let map = TiledMap::from_xml_with(&root, &mut |s: &str| {
        asked.push(s.to_string());
        Ok(tsx.clone())
    })
    .unwrap();
    assert_eq!(asked, vec!["sets/a.tsx", "sets/a.tsx"]);
    assert_eq!(map.tilesets[0].name, "a");
    assert_eq!(map.tilesets[1].source.as_deref(), Some("sets/a.tsx"));
    assert_eq!(map.tileset_for_gid(6).unwrap().0, 1);
    let (_, _, r) = import(&map, &TiledMapImportOptions::default());
    assert_eq!(r.tilesheet_keys, vec!["level#a".to_string(), "level#a-2".to_string()], "a repeated name gets a suffix");
    assert!(TiledMap::from_xml_with(&root, &mut |_| Err(EngineError::not_found("gone"))).is_err());
    // The same through the bytes form and the parser seam.
    let tsx_text = r#"<tileset tilewidth="8" tileheight="8" tilecount="4" columns="2"><image source="a.png" width="16" height="16"/></tileset>"#;
    let from_bytes = TiledMap::from_bytes_with_parser(tmx.as_bytes(), &mut |_| Ok(tsx_text.as_bytes().to_vec()), crate::xml::test_support::test_parser).unwrap();
    assert_eq!(from_bytes, map);
    assert_eq!(TiledMap::from_bytes(tmx.as_bytes(), &mut |_| Ok(tsx_text.as_bytes().to_vec())).unwrap(), map, "the real XML reader reads it as the test parser does");
    assert!(matches!(TiledMap::from_bytes(tmx.as_bytes(), &mut |_| Ok(Vec::new())), Err(EngineError::Format { .. })), "an empty TSX file is not XML");
}

/// The top-left of a tile's box as Tiled lays it out (`stagger(i)`: whether row / column i is
/// the shifted one).
fn tiled_box(map: &TiledMap, height: u32, c: u32, r: u32) -> Vector2 {
    let (w, h) = (map.tile_width as f32, map.tile_height as f32);
    let shifted = |i: u32| (i % 2 == 1) == (map.stagger_index == TiledStaggerIndex::Odd);
    let (c, r) = (c as f32, r as f32);
    match (map.orientation, map.stagger_axis) {
        (TiledOrientation::Orthogonal, _) => Vector2::new(c * w, r * h),
        (TiledOrientation::Isometric, _) => Vector2::new((c - r) * w / 2.0 + (height as f32 - 1.0) * w / 2.0, (c + r) * h / 2.0),
        (TiledOrientation::Staggered, _) => Vector2::new(c * w + if shifted(r as u32) { w / 2.0 } else { 0.0 }, r * h / 2.0),
        (TiledOrientation::Hexagonal, TiledStaggerAxis::X) => Vector2::new(c * 0.75 * w, r * h + if shifted(c as u32) { h / 2.0 } else { 0.0 }),
        (TiledOrientation::Hexagonal, TiledStaggerAxis::Y) => Vector2::new(c * w + if shifted(r as u32) { w / 2.0 } else { 0.0 }, r * 0.75 * h),
    }
}

fn projected(orientation: &str, extra: &str, w: u32, h: u32) -> TiledMap {
    let n = (5 * 4) as usize;
    let csv: Vec<String> = (0..n).map(|i| ((i % 4) + 1).to_string()).collect();
    let tmx = format!(
        r#"<map orientation="{orientation}" {extra} width="5" height="4" tilewidth="{w}" tileheight="{h}">
<tileset firstgid="1" name="t" tilewidth="{w}" tileheight="{h}" tilecount="4" columns="4"><image source="t.png" width="{}" height="{h}"/></tileset>
<layer id="1" name="l" width="5" height="4" offsetx="10" offsety="20"><data encoding="csv">{}</data></layer></map>"#,
        4 * w,
        csv.join(",")
    );
    TiledMap::from_xml(&parse_for_tests(&tmx)).unwrap()
}

fn assert_every_cell_lands_where_tiled_draws_it(map: &TiledMap, system: CoordinateSystemType) {
    let (scene, _, r) = import(map, &TiledMapImportOptions::default());
    assert_eq!(r.coordinate_system, system);
    let layer = scene.layer(r.layers[0]).unwrap();
    assert_eq!(layer.coordinate_system(), system);
    let tl = map.tile_layers().next().unwrap();
    let mut count = 0;
    for (c, row, _) in tl.occupied() {
        let cell = engine_cell(map, tl, c, row).unwrap();
        let tile = layer.tile(cell.x, cell.y).unwrap_or_else(|| panic!("cell ({c}, {row}) -> {cell:?} is outside the layer"));
        assert!(tile.frame.is_some());
        let got = layer.grid_to_world_px(Vector2::new(cell.x as f32, cell.y as f32));
        let want = tiled_box(map, tl.height, c, row) + Vector2::new(10.0, 20.0);
        assert!((got - want).length() < 1e-3, "{system:?} cell ({c}, {row}): engine {got:?}, Tiled {want:?}");
        count += 1;
    }
    assert_eq!(count, 20);
    assert_eq!(layer.tiles().filter(|(_, t)| t.frame.is_some()).count(), 20, "no cell lost or doubled");
}

#[test]
fn isometric_maps_land_where_tiled_draws_them() {
    let map = projected("isometric", "", 64, 32);
    assert_every_cell_lands_where_tiled_draws_it(&map, CoordinateSystemType::IsometricRhombic);
    let (_, _, r) = import(&map, &TiledMapImportOptions::default());
    assert_eq!(r.map_size_px, SizeF::new(288.0, 144.0));
}

#[test]
fn staggered_maps_land_where_tiled_draws_them_both_parities() {
    for index in ["odd", "even"] {
        let map = projected("staggered", &format!(r#"staggeraxis="y" staggerindex="{index}""#), 64, 32);
        assert_every_cell_lands_where_tiled_draws_it(&map, CoordinateSystemType::IsometricAxial);
    }
    let x = projected("staggered", r#"staggeraxis="x""#, 64, 32);
    let mut tex = textures();
    let mut scene = Scene::new();
    let mut sheets = TilesheetRegistry::new();
    let e = x.import_into("m", &mut scene, &mut sheets, &mut tex, &TiledMapImportOptions::default()).unwrap_err();
    assert!(matches!(e, EngineError::Unsupported(_)));
    assert_eq!(scene.layer_count(), 0, "a refusal changes nothing");
    assert_eq!(sheets.count(), 0);
}

#[test]
fn hexagonal_maps_land_where_tiled_draws_them_both_axes_and_parities() {
    for index in ["odd", "even"] {
        let flat = projected("hexagonal", &format!(r#"staggeraxis="x" staggerindex="{index}" hexsidelength="16""#), 32, 28);
        assert_every_cell_lands_where_tiled_draws_it(&flat, CoordinateSystemType::HexAxialFlatTop);
        let pointed = projected("hexagonal", &format!(r#"staggeraxis="y" staggerindex="{index}" hexsidelength="16""#), 28, 32);
        assert_every_cell_lands_where_tiled_draws_it(&pointed, CoordinateSystemType::HexAxialPointedTop);
    }
    let wrong = projected("hexagonal", r#"staggeraxis="x" hexsidelength="10""#, 32, 28);
    let mut tex = textures();
    let e = wrong.import_into("m", &mut Scene::new(), &mut TilesheetRegistry::new(), &mut tex, &TiledMapImportOptions::default()).unwrap_err();
    assert!(matches!(e, EngineError::Unsupported(_)) && e.to_string().contains("half the tile width"));
    let none = projected("hexagonal", r#"staggeraxis="y""#, 28, 32);
    assert!(none.import_into("m", &mut Scene::new(), &mut TilesheetRegistry::new(), &mut tex, &TiledMapImportOptions::default()).is_err());
}

#[test]
fn an_infinite_orthogonal_map_starts_at_its_top_left_chunk() {
    let tmx = r#"<map orientation="orthogonal" width="10" height="10" tilewidth="8" tileheight="8" infinite="1">
<tileset firstgid="1" name="t" tilewidth="8" tileheight="8" tilecount="4" columns="2"><image source="t.png" width="16" height="16"/></tileset>
<layer id="1" name="l" width="4" height="4"><data encoding="csv">
<chunk x="-2" y="-2" width="2" height="2">1,0,0,2</chunk>
<chunk x="0" y="0" width="2" height="2">3,0,0,4</chunk>
</data></layer></map>"#;
    let map = TiledMap::from_xml(&parse_for_tests(tmx)).unwrap();
    assert!(map.infinite);
    let l = map.tile_layers().next().unwrap();
    assert_eq!((l.start, l.width, l.height), (Point::new(-2, -2), 4, 4));
    assert_eq!(l.cell(0, 0).unwrap().gid, 1);
    assert_eq!(l.cell(3, 3).unwrap().gid, 4);
    assert_eq!(l.cell(2, 0), None);
    let (scene, _, r) = import(&map, &TiledMapImportOptions::default());
    let layer = scene.layer(r.layers[0]).unwrap();
    assert_eq!(layer.origin_px(), Vector2::new(-16.0, -16.0));
    assert_eq!(layer.grid_to_world_px(Vector2::new(2.0, 2.0)), Vector2::new(0.0, 0.0), "Tiled cell (0, 0) at world (0, 0)");
    let iso = tmx.replace("orthogonal", "isometric");
    let map = TiledMap::from_xml(&parse_for_tests(&iso)).unwrap();
    let mut tex = textures();
    assert!(matches!(
        map.import_into("m", &mut Scene::new(), &mut TilesheetRegistry::new(), &mut tex, &TiledMapImportOptions::default()),
        Err(EngineError::Unsupported(_))
    ));
}

#[test]
fn groups_are_flattened() {
    let tmx = r#"<map orientation="orthogonal" width="1" height="1" tilewidth="8" tileheight="8">
<tileset firstgid="1" name="t" tilewidth="8" tileheight="8" tilecount="1" columns="1"><image source="t.png" width="8" height="8"/></tileset>
<group id="9" name="outer" offsetx="5" offsety="6" opacity="0.5" parallaxx="0.5" parallaxy="0.5">
 <group id="10" name="inner" offsetx="1" visible="0">
  <layer id="1" name="deep" width="1" height="1" opacity="0.5" parallaxx="0.5" parallaxy="0.5"><data encoding="csv">1</data></layer>
 </group>
 <objectgroup id="2" name="things" offsety="1"/>
</group>
<layer id="3" name="top" width="1" height="1"><data encoding="csv">1</data></layer>
</map>"#;
    let map = TiledMap::from_xml(&parse_for_tests(tmx)).unwrap();
    let deep = map.tile_layers().next().unwrap();
    assert_eq!(deep.offset, Vector2::new(6.0, 6.0));
    assert_eq!(deep.opacity, 0.25);
    assert!(!deep.visible);
    assert_eq!(deep.parallax, Vector2::new(0.25, 0.25));
    assert_eq!(deep.group_path, vec!["outer".to_string(), "inner".to_string()]);
    let things = map.object_groups().next().unwrap();
    assert_eq!(things.offset, Vector2::new(5.0, 7.0));
    assert_eq!(things.document_index, 1);
    let (scene, _, r) = import(&map, &TiledMapImportOptions { parallax: 0.8, ..Default::default() });
    let deep_layer = scene.layer(r.layers[0]).unwrap();
    assert!(!deep_layer.visible());
    assert_eq!(deep_layer.parallax(), 0.25);
    assert_eq!(deep_layer.z_order(), 0);
    let top = scene.layer(r.layers[1]).unwrap();
    assert_eq!(top.parallax(), 0.8, "a layer that declares none takes the option");
    assert_eq!(top.z_order(), 2);
}

#[test]
fn image_collections_are_refused_in_tile_layers_and_skipped_otherwise() {
    let tmx = |data: &str| {
        format!(
            r#"<map orientation="orthogonal" width="1" height="1" tilewidth="8" tileheight="8">
<tileset firstgid="1" name="grid" tilewidth="8" tileheight="8" tilecount="1" columns="1"><image source="g.png" width="8" height="8"/></tileset>
<tileset firstgid="2" name="props" tilewidth="32" tileheight="32" tilecount="1" columns="0"><tile id="0"><image source="tree.png" width="32" height="32"/></tile></tileset>
<layer id="1" name="l" width="1" height="1"><data encoding="csv">{data}</data></layer>
<objectgroup id="2" name="o"><object id="1" gid="2" x="0" y="32" width="32" height="32"/></objectgroup></map>"#
        )
    };
    let map = TiledMap::from_xml(&parse_for_tests(&tmx("1"))).unwrap();
    let (_, sheets, r) = import(&map, &TiledMapImportOptions::default());
    assert_eq!(r.tilesheets.len(), 2);
    assert!(r.tilesheets[1].is_none());
    assert_eq!(r.tilesheet_keys[1], "");
    assert_eq!(sheets.count(), 1);
    assert!(r.warnings.iter().any(|w| w.contains("\"props\" is an image collection")));
    assert_eq!(r.object_groups[0].objects[0].tile.as_ref().unwrap().tileset_name, "props");

    let used = TiledMap::from_xml(&parse_for_tests(&tmx("2"))).unwrap();
    let mut scene = Scene::new();
    let mut sheets = TilesheetRegistry::new();
    let mut tex = textures();
    let e = used.import_into("m", &mut scene, &mut sheets, &mut tex, &TiledMapImportOptions::default()).unwrap_err();
    assert!(matches!(e, EngineError::Unsupported(_)) && e.to_string().contains("image collection"));
    assert_eq!((scene.layer_count(), sheets.count()), (0, 0));
}

#[test]
fn bigger_tiles_stand_on_their_cell_and_stray_ids_are_reported() {
    let tmx = r#"<map orientation="orthogonal" width="2" height="1" tilewidth="18" tileheight="18">
<tileset firstgid="1" name="chars" tilewidth="24" tileheight="24" tilecount="1" columns="1"><tileoffset x="0" y="2"/><image source="c.png" width="24" height="24"/></tileset>
<layer id="1" name="l" width="2" height="1"><data encoding="csv">1,9</data></layer></map>"#;
    let map = TiledMap::from_xml(&parse_for_tests(tmx)).unwrap();
    let (scene, _, r) = import(&map, &TiledMapImportOptions::default());
    let l = scene.layer(r.layers[0]).unwrap();
    assert_eq!(l.tile_art_fit(), TileArtFit::NativeSizeBottomCenter);
    assert_eq!(l.tile(1, 0).unwrap().frame, None);
    let w = r.warnings.join("\n");
    assert!(w.contains("bottom-centre") && w.contains("tile offset (0, 2)") && w.contains("1 cell(s) with a tile id no tile set holds"), "{w}");
}

#[test]
fn bad_documents_are_refused_plainly() {
    let refuse = |t: &str| TiledMap::from_xml(&parse_for_tests(t)).unwrap_err();
    assert!(refuse("<tileset/>").to_string().contains("<map>"));
    assert!(matches!(refuse(r#"<map orientation="spiral" width="1" height="1" tilewidth="1" tileheight="1"/>"#), EngineError::Unsupported(_)));
    assert!(refuse(r#"<map orientation="orthogonal" height="1" tilewidth="1" tileheight="1"/>"#).to_string().contains("width"));
    assert!(refuse(r#"<map orientation="orthogonal" width="1" height="1" tilewidth="0" tileheight="1"/>"#).to_string().contains("tilewidth"));
    assert!(refuse(r#"<map orientation="orthogonal" width="x" height="1" tilewidth="1" tileheight="1"/>"#).to_string().contains("not a whole number"));
    assert!(refuse(r#"<map width="1" height="1" tilewidth="1" tileheight="1"><tileset firstgid="0" name="t" tilewidth="1" tileheight="1"/></map>"#)
        .to_string()
        .contains("firstgid"));
    let m = TiledMap::from_xml(&parse_for_tests(r#"<map width="1" height="1" tilewidth="1" tileheight="1" renderorder="zigzag"/>"#)).unwrap();
    assert!(m.warnings.iter().any(|w| w.contains("zigzag")));
    assert_eq!(TiledOrientation::from_name("hexagonal"), Some(TiledOrientation::Hexagonal));
    assert_eq!(TiledRenderOrder::from_name("left-up"), Some(TiledRenderOrder::LeftUp));
}

#[test]
fn the_collision_rule() {
    let props = |v: Option<TiledPropertyValue>| TiledProperties {
        items: v.map(|value| vec![TiledProperty { name: "Collision".into(), value, custom_type: None }]).unwrap_or_default(),
    };
    let s = |t: &str| Some(TiledPropertyValue::String(t.into()));
    assert_eq!(collision_from_properties(&props(s(" TRUE ")), &props(None)), Some(TileCollisionType::Blocking));
    assert_eq!(collision_from_properties(&props(s("trigger")), &props(None)), Some(TileCollisionType::Trigger));
    assert_eq!(collision_from_properties(&props(Some(TiledPropertyValue::Bool(true))), &props(None)), Some(TileCollisionType::Blocking));
    assert_eq!(collision_from_properties(&props(s("x")), &props(s("blocking"))), Some(TileCollisionType::None), "the tile answers first");
    assert_eq!(collision_from_properties(&props(None), &props(s("blocking"))), Some(TileCollisionType::Blocking));
    assert_eq!(collision_from_properties(&props(None), &props(None)), None);
}

#[test]
fn the_engines_managers_take_an_import() {
    let map = TiledMap::from_xml(&parse_for_tests(ORTHO)).unwrap();
    let mut m = Managers::default();
    let scene = m.scenes.create_scene();
    let mut tex = textures();
    let r = map.import_into_managers("level", &mut m, scene, &mut tex, &TiledMapImportOptions::default()).unwrap();
    assert_eq!(m.scenes.scene(scene).unwrap().layer_count(), 2);
    assert!(m.tilesheets.try_get("level#terrain").is_some());
    assert!(m.scenes.layer(r.layers[0]).is_some());
    let gone = m.scenes.create_scene();
    m.scenes.remove_scene(gone);
    assert!(map.import_into_managers("level", &mut m, gone, &mut tex, &TiledMapImportOptions::default()).is_err());
}

#[test]
fn the_model_round_trips_through_the_public_api() {
    let map = TiledMap::from_xml(&parse_for_tests(ORTHO)).unwrap();
    // Read every field and set it on a fresh value.
    let fresh = TiledMap {
        version: map.version.clone(),
        tiled_version: map.tiled_version.clone(),
        orientation: map.orientation,
        render_order: map.render_order,
        width: map.width,
        height: map.height,
        tile_width: map.tile_width,
        tile_height: map.tile_height,
        hex_side_length: map.hex_side_length,
        stagger_axis: map.stagger_axis,
        stagger_index: map.stagger_index,
        infinite: map.infinite,
        background_color: map.background_color,
        properties: TiledProperties { items: map.properties.items.clone() },
        tilesets: map.tilesets.clone(),
        layers: map.layers.clone(),
        warnings: map.warnings.clone(),
    };
    assert_eq!(fresh, map);
    // A changed model imports changed: the public fields are the import's only input.
    let mut edited = map.clone();
    if let TiledLayer::Tiles(l) = &mut edited.layers[0] {
        l.cells[0] = 0;
        l.name = "renamed".into();
    }
    let (scene, _, r) = import(&edited, &TiledMapImportOptions::default());
    assert_eq!(r.layer_names[0], "renamed");
    assert_eq!(scene.layer(r.layers[0]).unwrap().tile(0, 0).unwrap().frame, None);
}

// ---- broken and hostile files: an error, never a panic or a huge allocation -------------------

mod hostile {
    use super::*;

    fn map(layer: &str) -> String {
        format!(
            r#"<map version="1.10" orientation="orthogonal" renderorder="right-down" width="4" height="3" tilewidth="16" tileheight="16" infinite="1"><tileset firstgid="1" name="t" tilewidth="16" tileheight="16" tilecount="8" columns="4"><image source="t.png" width="64" height="32"/></tileset>{layer}</map>"#
        )
    }

    fn read(text: &str) -> Result<TiledMap, EngineError> {
        let root = parse_for_tests(text);
        std::panic::catch_unwind(|| TiledMap::from_xml(&root)).expect("the reader must not panic")
    }

    #[test]
    fn chunks_two_to_the_32_columns_apart_are_refused() {
        let ones = vec!["1"; 16].join(",");
        let layer = format!(
            r#"<layer id="1" name="g" width="16" height="1"><data encoding="csv"><chunk x="-2147483648" y="0" width="16" height="1">{ones}</chunk><chunk x="2147483632" y="0" width="16" height="1">{ones}</chunk></data></layer>"#
        );
        let e = read(&map(&layer)).unwrap_err();
        assert!(e.to_string().contains("box round its chunks"), "{e}");
    }

    #[test]
    fn a_huge_chunk_is_refused_before_anything_is_allocated() {
        for (w, h) in [("65536", "65536"), ("65535", "65535"), ("4294967295", "1")] {
            let layer = format!(r#"<layer id="1" name="g" width="16" height="1"><data encoding="csv"><chunk x="0" y="0" width="{w}" height="{h}">1</chunk></data></layer>"#);
            let e = read(&map(&layer)).unwrap_err();
            assert!(e.to_string().contains("cells the engine reads into one layer"), "{w} x {h}: {e}");
        }
    }

    #[test]
    fn chunks_that_together_exceed_a_layer_are_refused() {
        // Each chunk fits; together they hold more than one layer may.
        let chunk = |x: i64| format!(r#"<chunk x="{x}" y="0" width="2048" height="1500">1</chunk>"#);
        let layer = format!(r#"<layer id="1" name="g"><data encoding="csv">{}{}</data></layer>"#, chunk(0), chunk(4096));
        assert!(read(&map(&layer)).is_err());
    }

    #[test]
    fn a_map_whose_layers_together_are_too_large_is_refused() {
        // (XML layer data with fewer tiles than cells is read, the rest empty.)
        let layer = |i: u32| format!(r#"<layer id="{i}" name="l{i}" width="2048" height="2048"><data></data></layer>"#);
        let text = format!(
            r#"<map orientation="orthogonal" width="2048" height="2048" tilewidth="16" tileheight="16"><tileset firstgid="1" name="t" tilewidth="16" tileheight="16"/>{}{}{}</map>"#,
            layer(1),
            layer(2),
            layer(3)
        );
        let e = read(&text).unwrap_err();
        assert!(e.to_string().contains("from one map"), "{e}");
    }

    #[test]
    fn the_largest_ids_spacings_and_margins_do_not_overflow() {
        let text = r#"<map version="1.10" orientation="orthogonal" width="1" height="1" tilewidth="16" tileheight="16"><tileset firstgid="1" name="t" tilewidth="16" tileheight="16"><tile id="4294967295"/></tileset><layer id="1" name="g" width="1" height="1"><data encoding="csv">0</data></layer></map>"#;
        assert_eq!(read(text).unwrap().tilesets[0].tile_count, u32::MAX);
        let text = r#"<map version="1.10" orientation="orthogonal" width="1" height="1" tilewidth="16" tileheight="16"><tileset firstgid="1" name="t" tilewidth="16" tileheight="16" spacing="4294967295" margin="4294967295"><image source="t.png" width="4294967295" height="32"/></tileset><layer id="1" name="g" width="1" height="1"><data encoding="csv">0</data></layer></map>"#;
        let m = read(text).unwrap();
        // ... and the import refuses such a tile set in plain words.
        let mut tex = |_: &TiledTileset| Ok((TextureId(1), Size::new(64, 32)));
        let mut scene = Scene::new();
        let mut sheets = TilesheetRegistry::new();
        let e = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| m.import_into("m", &mut scene, &mut sheets, &mut tex, &TiledMapImportOptions::default())));
        assert!(e.expect("no panic").is_err());
        assert!(scene.layers().is_empty(), "nothing was added");
    }

    #[test]
    fn csv_data_never_allocates_more_than_its_text_can_fill() {
        assert!(data::decode_csv("1,2", 1 << 30).is_err());
        assert!(data::decode_csv("1,2,3", 2).unwrap_err().to_string().contains("more than"));
        assert_eq!(data::decode_csv("1,2", 2).unwrap(), vec![1, 2]);
    }

    #[test]
    fn a_map_built_by_hand_with_impossible_sizes_is_refused_by_the_import() {
        let mut m = read(&map(r#"<layer id="1" name="g"><data encoding="csv"><chunk x="0" y="0" width="2" height="1">1,1</chunk></data></layer>"#)).unwrap();
        if let TiledLayer::Tiles(t) = &mut m.layers[0] {
            t.width = u32::MAX;
            t.height = 3;
            assert_eq!(t.cell(u32::MAX - 1, 2), None, "a cell beyond the data is none, not a panic");
        }
        let mut tex = textures();
        let mut scene = Scene::new();
        let mut sheets = TilesheetRegistry::new();
        assert!(m.import_into("m", &mut scene, &mut sheets, &mut tex, &TiledMapImportOptions::default()).is_err());
        assert!(scene.layers().is_empty());
    }
}
