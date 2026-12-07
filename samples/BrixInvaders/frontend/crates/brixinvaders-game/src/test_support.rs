//! Test support: a small XML reader for the atlas documents, handed to the engine's atlas reader
//! through its parser seam (`TextureAtlas::from_bytes_with_parser`; the engine's own reader,
//! `TextureAtlas::from_bytes`, reads them on the host too, and a test in `assets/loading.rs`
//! checks that both give the same atlases), the REAL copied atlas documents, and an image
//! library in which every key the catalog knows is a texture of its own, so a test can read back
//! which key each image command drew.

use std::collections::HashMap;

use codebrix_gameengine::draw::{DrawCommand, DrawImageLibrary, DrawList, ImageRegion, ImageSource};
use codebrix_gameengine::error::EngineError;
use codebrix_gameengine::ids::TextureId;
use codebrix_gameengine::math::RectangleF;
use codebrix_gameengine::tilesheet::atlas::TextureAtlas;
use codebrix_gameengine::xml::XmlElement;

use crate::rendering::sprite_catalog;

/// The copied remastered pack's atlas document.
pub const MAIN_ATLAS_XML: &[u8] =
    include_bytes!("../../../../backend/BrixInvaders.Assets/Kenney/space-shooter-remastered/Spritesheet/sheet.xml");

/// The copied extension pack's atlas document.
pub const EXTENSION_ATLAS_XML: &[u8] =
    include_bytes!("../../../../backend/BrixInvaders.Assets/Kenney/space-shooter-extension/Spritesheet/spaceShooter2_spritesheet.xml");

/// The main atlas, read through the engine's atlas reader with [`parse_xml`].
pub fn main_atlas() -> TextureAtlas {
    TextureAtlas::from_bytes_with_parser(MAIN_ATLAS_XML, parse_xml).expect("the main atlas reads")
}

/// The extension atlas, read through the engine's atlas reader with [`parse_xml`].
pub fn extension_atlas() -> TextureAtlas {
    TextureAtlas::from_bytes_with_parser(EXTENSION_ATLAS_XML, parse_xml).expect("the extension atlas reads")
}

/// Reads a document of elements, attributes and text (declarations and comments skipped; the
/// five predefined entities decoded). Enough for the atlas documents; not a general XML reader.
pub fn parse_xml(text: &str) -> Result<XmlElement, EngineError> {
    let mut reader = Reader { s: text.as_bytes(), pos: 0 };
    reader.skip_misc();
    let root = reader.element()?;
    reader.skip_misc();
    if reader.pos != reader.s.len() {
        return Err(reader.error("content after the root element"));
    }
    Ok(root)
}

struct Reader<'a> {
    s: &'a [u8],
    pos: usize,
}

impl Reader<'_> {
    fn error(&self, what: &str) -> EngineError {
        EngineError::format("xml", format!("{what} at byte {}", self.pos))
    }

    fn starts(&self, text: &str) -> bool {
        self.s[self.pos..].starts_with(text.as_bytes())
    }

    fn skip_space(&mut self) {
        while self.pos < self.s.len() && self.s[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn skip_until(&mut self, end: &str) {
        while self.pos < self.s.len() && !self.starts(end) {
            self.pos += 1;
        }
        self.pos = (self.pos + end.len()).min(self.s.len());
    }

    fn skip_misc(&mut self) {
        loop {
            self.skip_space();
            if self.starts("<?") {
                self.skip_until("?>");
            } else if self.starts("<!--") {
                self.skip_until("-->");
            } else {
                return;
            }
        }
    }

    fn name(&mut self) -> Result<String, EngineError> {
        let start = self.pos;
        while self.pos < self.s.len() && !self.s[self.pos].is_ascii_whitespace() && !b"/>=".contains(&self.s[self.pos]) {
            self.pos += 1;
        }
        if start == self.pos {
            return Err(self.error("a name was expected"));
        }
        Ok(String::from_utf8_lossy(&self.s[start..self.pos]).into_owned())
    }

    fn element(&mut self) -> Result<XmlElement, EngineError> {
        if !self.starts("<") {
            return Err(self.error("an element was expected"));
        }
        self.pos += 1;
        let mut element = XmlElement::new(self.name()?);
        loop {
            self.skip_space();
            if self.starts("/>") {
                self.pos += 2;
                return Ok(element);
            }
            if self.starts(">") {
                self.pos += 1;
                break;
            }
            let name = self.name()?;
            self.skip_space();
            if !self.starts("=") {
                return Err(self.error("= was expected"));
            }
            self.pos += 1;
            self.skip_space();
            let quote = *self.s.get(self.pos).ok_or_else(|| self.error("a value was expected"))?;
            if quote != b'"' && quote != b'\'' {
                return Err(self.error("a quoted value was expected"));
            }
            self.pos += 1;
            let start = self.pos;
            while self.pos < self.s.len() && self.s[self.pos] != quote {
                self.pos += 1;
            }
            if self.pos >= self.s.len() {
                return Err(self.error("an unterminated value"));
            }
            let value = decode(&String::from_utf8_lossy(&self.s[start..self.pos]));
            self.pos += 1;
            element.attributes.push((name, value));
        }
        loop {
            if self.pos >= self.s.len() {
                return Err(self.error("an unclosed element"));
            }
            if self.starts("<!--") {
                self.skip_until("-->");
            } else if self.starts("</") {
                self.pos += 2;
                let name = self.name()?;
                if name != element.name {
                    return Err(self.error("a mismatched end tag"));
                }
                self.skip_space();
                if !self.starts(">") {
                    return Err(self.error("> was expected"));
                }
                self.pos += 1;
                element.text = decode(element.text.trim());
                return Ok(element);
            } else if self.starts("<") {
                let child = self.element()?;
                element.children.push(child);
            } else {
                let start = self.pos;
                while self.pos < self.s.len() && self.s[self.pos] != b'<' {
                    self.pos += 1;
                }
                element.text.push_str(&String::from_utf8_lossy(&self.s[start..self.pos]));
            }
        }
    }
}

fn decode(text: &str) -> String {
    text.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&")
}

/// An image library over every key the catalog can draw, each a 1 x 1 picture on a texture of
/// its own, with the reverse map from texture to key.
pub struct TestImages {
    /// The library.
    pub images: DrawImageLibrary,
    keys: HashMap<u32, String>,
}

impl TestImages {
    /// The library (see the type's documentation).
    pub fn new() -> TestImages {
        let mut images = DrawImageLibrary::new();
        let mut keys = HashMap::new();
        for (i, key) in sprite_catalog::all_atlas_frames().into_iter().chain(sprite_catalog::loose_pictures()).enumerate() {
            images.add_image(&key, None, ImageRegion::new(TextureId(i as u32 + 1), RectangleF::new(0.0, 0.0, 1.0, 1.0)));
            keys.insert(i as u32 + 1, key);
        }
        TestImages { images, keys }
    }

    /// The keys of every image command of a list, in order.
    pub fn image_keys(&self, list: &DrawList) -> Vec<String> {
        list.commands()
            .iter()
            .filter_map(|c| match c {
                DrawCommand::Image(i) => match &i.source {
                    ImageSource::Region(r) => self.keys.get(&r.texture.0).cloned(),
                    _ => None,
                },
                _ => None,
            })
            .collect()
    }
}

/// Every text of a list's text commands, in order.
pub fn texts(list: &DrawList) -> Vec<String> {
    list.commands()
        .iter()
        .filter_map(|c| match c {
            DrawCommand::Text(t) => Some(t.text.clone()),
            _ => None,
        })
        .collect()
}

/// Whether some text command of a list contains `text`.
pub fn has_text(list: &DrawList, text: &str) -> bool {
    texts(list).iter().any(|t| t.contains(text))
}

#[test]
fn the_test_reader_reads_elements_attributes_and_text() {
    let root = parse_xml("<?xml version=\"1.0\"?><!-- c --><a x='1' y=\"&amp;2\"><b/><c>hi &lt;there&gt;</c></a>").expect("reads");
    assert_eq!(root.name, "a");
    assert_eq!(root.attribute("y"), Some("&2"));
    assert_eq!(root.children.len(), 2);
    assert_eq!(root.child("c").map(|c| c.text.as_str()), Some("hi <there>"));
    assert!(parse_xml("<a><b></a>").is_err());
    assert!(parse_xml("<a/>junk").is_err());
}
