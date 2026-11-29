//! XML texture atlases in the Kenney form ([`TextureAtlas`]): a `<TextureAtlas imagePath="..">`
//! document with one `<SubTexture name=".." x=".." y=".." width=".." height=".."/>` per picture,
//! read from the crate's [`XmlElement`] tree. The optional TexturePacker trim attributes
//! (`frameX`, `frameY`, `frameWidth`, `frameHeight`) are kept as data.
//!
//! An atlas becomes either a TILESHEET with ONE REGION PER SUB-TEXTURE, named after it, each a
//! single frame ([`TextureAtlas::add_to_registry`]; `sheet.frame_in("beam0.png", 0, 0)`), or the
//! frames of an asset key in the draw-list image library ([`TextureAtlas::add_to_library`];
//! `list.image(&images, "kenney-space-shooter:sheet", Some("beam0.png"), ..)`), as the .NET engine's
//! Kenney reader does. Problems that do not stop the atlas - a sub-texture without a name or a
//! size, two sub-textures with one name (the first wins), a picture outside the sheet image - are
//! listed in [`TextureAtlas::warnings`] and the picture is left out.

use super::{RegionOptions, TilesheetRegistry};
use crate::draw::{DrawImageLibrary, ImageRegion};
use crate::error::EngineError;
use crate::ids::{TextureId, TilesheetId};
use crate::math::{Rectangle, RectangleF, Size};
use crate::xml::{parse_xml, parse_xml_bytes_with, XmlElement, XmlParser};

/// One picture of an atlas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubTexture {
    /// The picture's name (Kenney writes the original file name, `"beam0.png"`).
    pub name: String,
    /// Its texels in the sheet image.
    pub rect: Rectangle,
    /// The TexturePacker trim offset and untrimmed size (`frameX`, `frameY`, `frameWidth`,
    /// `frameHeight`), when the document has them.
    pub trim: Option<Rectangle>,
}

/// A parsed texture atlas.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextureAtlas {
    /// The sheet image the document names (`imagePath`), for the game to fetch and decode.
    pub image_path: String,
    /// The pictures, in document order.
    pub sub_textures: Vec<SubTexture>,
    /// What was left out, and why.
    pub warnings: Vec<String>,
}

fn int_attribute(e: &XmlElement, name: &str) -> Option<i32> {
    let v = e.attribute_f64(name)?;
    if v.is_finite() && v.fract() == 0.0 && v.abs() <= i32::MAX as f64 {
        Some(v as i32)
    } else {
        None
    }
}

impl TextureAtlas {
    /// Reads an atlas document from its bytes (UTF-8) through the XML parser seam
    /// ([`crate::xml::parse_xml`], the platform's XML reader; [`from_bytes_with_parser`](Self::from_bytes_with_parser)
    /// takes a parser of the caller's, [`from_xml`](Self::from_xml) a tree).
    pub fn from_bytes(bytes: &[u8]) -> Result<TextureAtlas, EngineError> {
        TextureAtlas::from_bytes_with_parser(bytes, parse_xml)
    }

    /// Reads an atlas document from its bytes with a parser of the caller's.
    pub fn from_bytes_with_parser(bytes: &[u8], parser: XmlParser) -> Result<TextureAtlas, EngineError> {
        TextureAtlas::from_xml(&parse_xml_bytes_with(bytes, parser)?)
    }

    /// Reads an atlas document's root element. Fails only when the root is not a `TextureAtlas`.
    pub fn from_xml(root: &XmlElement) -> Result<TextureAtlas, EngineError> {
        if root.name != "TextureAtlas" {
            return Err(EngineError::format(
                "texture atlas",
                format!("The root element is <{}>, not <TextureAtlas>.", root.name),
            ));
        }
        let mut atlas = TextureAtlas { image_path: root.attribute("imagePath").unwrap_or_default().to_string(), ..TextureAtlas::default() };
        if atlas.image_path.is_empty() {
            atlas.warnings.push("The atlas names no imagePath.".to_string());
        }
        let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
        for (i, e) in root.children_named("SubTexture").enumerate() {
            let name = e.attribute("name").unwrap_or_default().trim().to_string();
            if name.is_empty() {
                atlas.warnings.push(format!("SubTexture {i} has no name and was left out."));
                continue;
            }
            let (Some(x), Some(y), Some(w), Some(h)) =
                (int_attribute(e, "x"), int_attribute(e, "y"), int_attribute(e, "width"), int_attribute(e, "height"))
            else {
                atlas.warnings.push(format!("SubTexture \"{name}\" lacks a whole-number x, y, width or height and was left out."));
                continue;
            };
            if w <= 0 || h <= 0 {
                atlas.warnings.push(format!("SubTexture \"{name}\" has a size of {w} x {h} and was left out."));
                continue;
            }
            if !seen.insert(name.clone()) {
                atlas.warnings.push(format!("SubTexture \"{name}\" appears more than once; the first is kept."));
                continue;
            }
            let trim = match (int_attribute(e, "frameX"), int_attribute(e, "frameY"), int_attribute(e, "frameWidth"), int_attribute(e, "frameHeight")) {
                (Some(fx), Some(fy), Some(fw), Some(fh)) => Some(Rectangle::new(fx, fy, fw, fh)),
                _ => None,
            };
            atlas.sub_textures.push(SubTexture { name, rect: Rectangle::new(x, y, w, h), trim });
        }
        Ok(atlas)
    }

    /// A picture by name.
    pub fn get(&self, name: &str) -> Option<&SubTexture> {
        self.sub_textures.iter().find(|s| s.name == name)
    }

    /// The pictures that lie wholly inside an image of `image_size`; those that do not are
    /// returned as warnings.
    fn inside(&self, image_size: Size) -> (Vec<&SubTexture>, Vec<String>) {
        let mut kept = Vec::new();
        let mut warnings = Vec::new();
        for s in &self.sub_textures {
            let r = s.rect;
            if r.x < 0 || r.y < 0 || r.x as i64 + r.width as i64 > image_size.width as i64 || r.y as i64 + r.height as i64 > image_size.height as i64 {
                warnings.push(format!(
                    "SubTexture \"{}\" ({}, {}, {} x {}) lies outside the {} x {} sheet and was left out.",
                    s.name, r.x, r.y, r.width, r.height, image_size.width, image_size.height
                ));
            } else {
                kept.push(s);
            }
        }
        (kept, warnings)
    }

    /// Registers the atlas as a tilesheet: the default region is the whole image, then one
    /// single-frame region per picture, named after it. Returns the sheet id and the pictures left
    /// out because they lie outside the image.
    pub fn add_to_registry(&self, registry: &mut TilesheetRegistry, name: &str, texture: TextureId, image_size: Size) -> (TilesheetId, Vec<String>) {
        let (kept, warnings) = self.inside(image_size);
        let id = registry.add(name, texture, image_size);
        let sheet = registry.get_mut(id).expect("just added");
        let mut warnings = warnings;
        for s in kept {
            if let Err(e) = sheet.add_region(&s.name, s.rect, s.rect.size(), RegionOptions::default()) {
                warnings.push(e.to_string());
            }
        }
        (id, warnings)
    }

    /// Registers the atlas's pictures under one asset key of the draw-list image library (frame
    /// name = picture name). Returns the pictures left out because they lie outside the image.
    pub fn add_to_library(&self, library: &mut DrawImageLibrary, asset_key: &str, texture: TextureId, image_size: Size) -> Vec<String> {
        let (kept, warnings) = self.inside(image_size);
        library.add_atlas(asset_key, kept.into_iter().map(|s| (s.name.as_str(), ImageRegion::new(texture, s.rect.to_rectangle_f()))));
        warnings
    }

    /// Every picture as an image region of `texture` (no bounds check).
    pub fn image_regions(&self, texture: TextureId) -> Vec<(String, ImageRegion)> {
        self.sub_textures
            .iter()
            .map(|s| (s.name.clone(), ImageRegion::new(texture, RectangleF::new(s.rect.x as f32, s.rect.y as f32, s.rect.width as f32, s.rect.height as f32))))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw::FrameResolver;
    use crate::xml::test_support::parse_for_tests;

    /// The first lines of the atlas `sheet.xml` of Kenney's Space Shooter (Remastered) pack (CC0, www.kenney.nl).
    const KENNEY_SHEET: &str = r#"<TextureAtlas imagePath="sheet.png">
	<SubTexture name="beam0.png" x="143" y="377" width="43" height="31"/>
	<SubTexture name="beam1.png" x="327" y="644" width="40" height="20"/>
	<SubTexture name="beam2.png" x="262" y="907" width="38" height="31"/>
	<SubTexture name="beam3.png" x="396" y="384" width="29" height="29"/>
</TextureAtlas>"#;

    #[test]
    fn reads_the_kenney_form() {
        let atlas = TextureAtlas::from_xml(&parse_for_tests(KENNEY_SHEET)).unwrap();
        assert_eq!(atlas.image_path, "sheet.png");
        assert_eq!(atlas.sub_textures.len(), 4);
        assert_eq!(atlas.get("beam1.png").unwrap().rect, Rectangle::new(327, 644, 40, 20));
        assert!(atlas.get("beam9.png").is_none());
        assert!(atlas.warnings.is_empty());
        assert!(atlas.sub_textures[0].trim.is_none());
    }

    #[test]
    fn reads_from_bytes_through_the_parser_seam() {
        let mut bytes = vec![0xEF, 0xBB, 0xBF];
        bytes.extend_from_slice(KENNEY_SHEET.as_bytes());
        let atlas = TextureAtlas::from_bytes_with_parser(&bytes, crate::xml::test_support::test_parser).unwrap();
        assert_eq!(atlas.sub_textures.len(), 4);
        assert_eq!(TextureAtlas::from_bytes(&bytes).unwrap(), atlas, "the real XML reader reads it as the test parser does");
        assert!(matches!(TextureAtlas::from_bytes_with_parser(&[0xFF, 0xFE], crate::xml::test_support::test_parser), Err(EngineError::Format { .. })));
    }

    #[test]
    fn becomes_a_tilesheet_with_one_region_per_picture() {
        let atlas = TextureAtlas::from_xml(&parse_for_tests(KENNEY_SHEET)).unwrap();
        let mut reg = TilesheetRegistry::new();
        let (id, warnings) = atlas.add_to_registry(&mut reg, "kenney-space-shooter:sheet", TextureId(4), Size::new(1024, 1024));
        assert!(warnings.is_empty());
        let sheet = reg.get(id).unwrap();
        assert_eq!(sheet.region_count(), 5);
        let beam2 = sheet.frame_in("beam2.png", 0, 0).unwrap();
        assert_eq!(beam2.region, 3);
        assert_eq!(reg.resolve_frame(beam2).unwrap(), ImageRegion::new(TextureId(4), RectangleF::new(262.0, 907.0, 38.0, 31.0)));
        assert_eq!(reg.resolve_frame(crate::ids::FrameRef { x: 1, ..beam2 }), None);
    }

    #[test]
    fn becomes_library_frames() {
        let atlas = TextureAtlas::from_xml(&parse_for_tests(KENNEY_SHEET)).unwrap();
        let mut lib = DrawImageLibrary::new();
        // A small sheet: beam2 (y 907) and beam1 (y 644 + 20) do not fit in 1024 x 660.
        let left_out = atlas.add_to_library(&mut lib, "space", TextureId(2), Size::new(1024, 660));
        assert_eq!(left_out.len(), 2);
        assert!(left_out[0].contains("beam1.png"));
        assert!(lib.contains("space", Some("beam0.png")));
        assert!(!lib.contains("space", Some("beam2.png")));
        assert_eq!(atlas.image_regions(TextureId(2)).len(), 4);
    }

    #[test]
    fn problems_are_warnings_not_failures() {
        let doc = r#"<TextureAtlas>
            <SubTexture name="" x="0" y="0" width="1" height="1"/>
            <SubTexture name="a" x="0" y="0" width="0" height="1"/>
            <SubTexture name="b" x="zero" y="0" width="1" height="1"/>
            <SubTexture name="c" x="0" y="0" width="2" height="2" frameX="-1" frameY="-1" frameWidth="4" frameHeight="4"/>
            <SubTexture name="c" x="5" y="5" width="2" height="2"/>
            <Other/>
        </TextureAtlas>"#;
        let atlas = TextureAtlas::from_xml(&parse_for_tests(doc)).unwrap();
        assert_eq!(atlas.sub_textures.len(), 1);
        assert_eq!(atlas.sub_textures[0].trim, Some(Rectangle::new(-1, -1, 4, 4)));
        assert_eq!(atlas.warnings.len(), 5, "{:?}", atlas.warnings);
        assert!(TextureAtlas::from_xml(&parse_for_tests("<map/>")).is_err());
    }

    #[test]
    fn atlas_round_trips_through_the_public_api() {
        let atlas = TextureAtlas::from_xml(&parse_for_tests(KENNEY_SHEET)).unwrap();
        let copy = TextureAtlas { image_path: atlas.image_path.clone(), sub_textures: atlas.sub_textures.clone(), warnings: atlas.warnings.clone() };
        assert_eq!(copy, atlas);
    }
}
