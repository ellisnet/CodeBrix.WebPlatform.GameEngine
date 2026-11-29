//! [`XmlElement`]: the element tree every XML reader of the crate consumes (XML texture atlases,
//! Tiled maps).
//!
//! THE PARSER SEAM. [`parse_xml`] produces the tree from a document's text with `roxmltree` (the
//! platform's copy: an XML READER - it reads XML, it does not write it). Every reader comes in two
//! forms: one that takes an `&XmlElement`, and a BYTES form (`TextureAtlas::from_bytes`,
//! `TiledMap::from_bytes`) that goes through [`parse_xml`]; the bytes forms also come with a
//! `_with_parser` variant taking any [`XmlParser`] (a game may pass its own).
//!
//! What the tree keeps: element names as written (with any prefix), attributes in document order
//! (names as written, values with entity and character references resolved), child elements in
//! document order, and each element's text - the character data and CDATA directly inside it,
//! joined. Comments, processing instructions and the declaration are dropped. A document type
//! declaration is allowed, but entities it declares are not expanded beyond roxmltree's limits.
//!
//! [`decode_xml_text`] is the bytes-to-text step every bytes form shares: UTF-8, with or without
//! a byte-order mark.

use crate::error::EngineError;

/// A function that turns a whole XML document's text into its root element (the parser seam).
pub type XmlParser = fn(&str) -> Result<XmlElement, EngineError>;

/// Parses an XML document's text into its root element (through the platform's `roxmltree`).
/// Fails with a Format error naming the line and column for text that is not well-formed XML.
pub fn parse_xml(text: &str) -> Result<XmlElement, EngineError> {
    let options = roxmltree::ParsingOptions { allow_dtd: true, ..roxmltree::ParsingOptions::default() };
    let document = roxmltree::Document::parse_with_options(text, options).map_err(|e| EngineError::format("XML", e.to_string()))?;
    Ok(element_from_node(document.root_element()))
}

/// Converts one roxmltree element (and everything under it) into an [`XmlElement`].
fn element_from_node(node: roxmltree::Node<'_, '_>) -> XmlElement {
    let mut element = XmlElement::new(qualified_name(node));
    for attribute in node.attributes() {
        let name = match attribute.namespace().and_then(|ns| node.lookup_prefix(ns)) {
            Some(prefix) if !prefix.is_empty() => format!("{prefix}:{}", attribute.name()),
            _ => attribute.name().to_string(),
        };
        element.attributes.push((name, attribute.value().to_string()));
    }

    for child in node.children() {
        if child.is_element() {
            element.children.push(element_from_node(child));
        } else if child.is_text() {
            if let Some(text) = child.text() {
                element.text.push_str(text);
            }
        }
    }

    element
}

/// An element's name as written: `prefix:local` when its namespace has a prefix in scope.
fn qualified_name(node: roxmltree::Node<'_, '_>) -> String {
    let tag = node.tag_name();
    match tag.namespace().and_then(|ns| node.lookup_prefix(ns)) {
        Some(prefix) if !prefix.is_empty() => format!("{prefix}:{}", tag.name()),
        _ => tag.name().to_string(),
    }
}

/// The text of an XML document's bytes: UTF-8, a leading byte-order mark dropped. Fails (a Format
/// error) for bytes that are not UTF-8.
pub fn decode_xml_text(bytes: &[u8]) -> Result<&str, EngineError> {
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    std::str::from_utf8(bytes).map_err(|e| EngineError::format("XML", format!("the document is not UTF-8 text (at byte {})", e.valid_up_to())))
}

/// Decodes and parses a document's bytes with `parser`.
pub fn parse_xml_bytes_with(bytes: &[u8], parser: XmlParser) -> Result<XmlElement, EngineError> {
    parser(decode_xml_text(bytes)?)
}

/// One XML element: its name, its attributes in document order, its child elements, and its text
/// (the character data directly inside it, entity references resolved, joined).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct XmlElement {
    /// The element's name (with any prefix, as written).
    pub name: String,
    /// The attributes, in document order.
    pub attributes: Vec<(String, String)>,
    /// The child elements, in document order.
    pub children: Vec<XmlElement>,
    /// The text directly inside the element.
    pub text: String,
}

impl XmlElement {
    /// An element with a name and nothing else.
    pub fn new(name: impl Into<String>) -> XmlElement {
        XmlElement { name: name.into(), ..XmlElement::default() }
    }

    /// The same element with an attribute added (for building trees in code).
    pub fn with_attribute(mut self, name: impl Into<String>, value: impl Into<String>) -> XmlElement {
        self.attributes.push((name.into(), value.into()));
        self
    }

    /// The same element with a child added.
    pub fn with_child(mut self, child: XmlElement) -> XmlElement {
        self.children.push(child);
        self
    }

    /// An attribute's value.
    pub fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str())
    }

    /// An attribute read as a number (`None` when missing or not a number).
    pub fn attribute_f64(&self, name: &str) -> Option<f64> {
        self.attribute(name)?.trim().parse().ok()
    }

    /// An attribute read as a whole number (`None` when missing or not one).
    pub fn attribute_i64(&self, name: &str) -> Option<i64> {
        self.attribute(name)?.trim().parse().ok()
    }

    /// The first child element of that name.
    pub fn child(&self, name: &str) -> Option<&XmlElement> {
        self.children.iter().find(|c| c.name == name)
    }

    /// Every child element of that name.
    pub fn children_named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a XmlElement> + 'a {
        self.children.iter().filter(move |c| c.name == name)
    }
}

/// Test-only support: a small parser for the crate's test documents.
#[cfg(test)]
pub(crate) mod test_support {
    use super::XmlElement;

    /// [`parse_for_tests`] in the [`XmlParser`](super::XmlParser) shape.
    pub(crate) fn test_parser(text: &str) -> Result<XmlElement, crate::error::EngineError> {
        Ok(parse_for_tests(text))
    }

    /// Parses a small, well-formed test document: the declaration, comments, elements,
    /// attributes in single or double quotes, self-closing elements, text and the five
    /// predefined entities plus numeric character references. Panics on anything else (tests
    /// only).
    pub(crate) fn parse_for_tests(text: &str) -> XmlElement {
        let mut p = P { s: text.as_bytes(), t: text, i: 0 };
        p.misc();
        let root = p.element();
        p.misc();
        assert_eq!(p.i, p.s.len(), "text after the root element");
        root
    }

    struct P<'a> {
        s: &'a [u8],
        t: &'a str,
        i: usize,
    }

    impl<'a> P<'a> {
        fn starts(&self, x: &str) -> bool {
            self.s[self.i..].starts_with(x.as_bytes())
        }

        fn skip_ws(&mut self) {
            while self.i < self.s.len() && self.s[self.i].is_ascii_whitespace() {
                self.i += 1;
            }
        }

        fn skip_past(&mut self, end: &str) {
            let rest = &self.t[self.i..];
            let at = rest.find(end).expect("unclosed construct");
            self.i += at + end.len();
        }

        fn misc(&mut self) {
            loop {
                self.skip_ws();
                if self.starts("<?") {
                    self.skip_past("?>");
                } else if self.starts("<!--") {
                    self.skip_past("-->");
                } else {
                    return;
                }
            }
        }

        fn name(&mut self) -> String {
            let start = self.i;
            while self.i < self.s.len() && !self.s[self.i].is_ascii_whitespace() && !b"/>=".contains(&self.s[self.i]) {
                self.i += 1;
            }
            self.t[start..self.i].to_string()
        }

        fn element(&mut self) -> XmlElement {
            assert!(self.starts("<"), "expected an element");
            self.i += 1;
            let mut element = XmlElement::new(self.name());
            loop {
                self.skip_ws();
                if self.starts("/>") {
                    self.i += 2;
                    return element;
                }
                if self.starts(">") {
                    self.i += 1;
                    break;
                }
                let name = self.name();
                self.skip_ws();
                assert!(self.starts("="), "expected '=' after an attribute name");
                self.i += 1;
                self.skip_ws();
                let quote = self.s[self.i];
                assert!(quote == b'"' || quote == b'\'', "expected a quoted attribute value");
                self.i += 1;
                let start = self.i;
                while self.s[self.i] != quote {
                    self.i += 1;
                }
                let value = unescape(&self.t[start..self.i]);
                self.i += 1;
                element.attributes.push((name, value));
            }
            loop {
                if self.starts("</") {
                    self.skip_past(">");
                    return element;
                } else if self.starts("<!--") {
                    self.skip_past("-->");
                } else if self.starts("<![CDATA[") {
                    self.i += 9;
                    let rest = &self.t[self.i..];
                    let at = rest.find("]]>").expect("unclosed CDATA");
                    element.text.push_str(&rest[..at]);
                    self.i += at + 3;
                } else if self.starts("<") {
                    element.children.push(self.element());
                } else {
                    let start = self.i;
                    while self.i < self.s.len() && self.s[self.i] != b'<' {
                        self.i += 1;
                    }
                    element.text.push_str(&unescape(&self.t[start..self.i]));
                }
            }
        }
    }

    fn unescape(raw: &str) -> String {
        let mut out = String::new();
        let mut rest = raw;
        while let Some(at) = rest.find('&') {
            out.push_str(&rest[..at]);
            let end = rest[at..].find(';').expect("unclosed entity") + at;
            let entity = &rest[at + 1..end];
            match entity {
                "lt" => out.push('<'),
                "gt" => out.push('>'),
                "amp" => out.push('&'),
                "quot" => out.push('"'),
                "apos" => out.push('\''),
                e if e.starts_with("#x") => out.push(char::from_u32(u32::from_str_radix(&e[2..], 16).unwrap()).unwrap()),
                e if e.starts_with('#') => out.push(char::from_u32(e[1..].parse().unwrap()).unwrap()),
                _ => panic!("unknown entity {entity}"),
            }
            rest = &rest[end + 1..];
        }
        out.push_str(rest);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::test_support::parse_for_tests;
    use super::*;

    #[test]
    fn the_test_parser_reads_an_atlas() {
        let root = parse_for_tests(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!-- created by hand -->
<TextureAtlas imagePath="sheet.png">
    <SubTexture name="a.png" x="0" y="0" width="10" height="12"/>
    <SubTexture name='b &amp; c.png' x="10" y="0" width="10" height="12" />
    <note>Text &lt;1&gt; &#65;&#x42;<![CDATA[<raw>]]></note>
</TextureAtlas>"#,
        );
        assert_eq!(root.name, "TextureAtlas");
        assert_eq!(root.attribute("imagePath"), Some("sheet.png"));
        let subs: Vec<&XmlElement> = root.children_named("SubTexture").collect();
        assert_eq!(subs.len(), 2);
        assert_eq!(subs[1].attribute("name"), Some("b & c.png"));
        assert_eq!(subs[0].attribute_i64("height"), Some(12));
        assert_eq!(subs[0].attribute_f64("width"), Some(10.0));
        assert_eq!(subs[0].attribute("missing"), None);
        assert_eq!(root.child("note").unwrap().text, "Text <1> AB<raw>");
        assert!(root.child("none").is_none());
    }

    const ATLAS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!-- created by hand -->
<TextureAtlas imagePath="sheet.png">
    <SubTexture name="a.png" x="0" y="0" width="10" height="12"/>
    <SubTexture name='b &amp; c.png' x="10" y="0" width="10" height="12" />
    <note>Text &lt;1&gt; &#65;&#x42;<![CDATA[<raw>]]></note>
</TextureAtlas>"#;

    #[test]
    fn parse_xml_reads_a_document_as_the_test_parser_does() {
        assert_eq!(parse_xml(ATLAS).unwrap(), parse_for_tests(ATLAS));
    }

    #[test]
    fn parse_xml_keeps_prefixes_drops_comments_and_joins_text() {
        let root = parse_xml(r#"<m:map xmlns:m="urn:x" xmlns:p="urn:p" p:kind="iso">a<!-- c --><?pi x?>b<m:layer/>c</m:map>"#).unwrap();
        assert_eq!(root.name, "m:map");
        assert_eq!(root.attribute("p:kind"), Some("iso"));
        assert_eq!(root.children.len(), 1);
        assert_eq!(root.children[0].name, "m:layer");
        assert_eq!(root.text, "abc");
    }

    #[test]
    fn parse_xml_reads_bytes_with_a_byte_order_mark() {
        let mut bytes = vec![0xEF, 0xBB, 0xBF];
        bytes.extend_from_slice(b"<map width=\"4\"/>");
        let root = parse_xml_bytes_with(&bytes, parse_xml).unwrap();
        assert_eq!(root.attribute_i64("width"), Some(4));
    }

    #[test]
    fn parse_xml_refuses_text_that_is_not_well_formed_with_a_format_error() {
        for bad in ["", "<a>", "<a></b>", "text only", "<a x=1/>", "<a/><b/>"] {
            assert!(matches!(parse_xml(bad), Err(EngineError::Format { .. })), "{bad:?}");
        }
        let message = parse_xml("<a>\n<b></c></a>").unwrap_err().to_string();
        assert!(message.contains("2:"), "the position is named: {message}");
    }

    #[test]
    fn parse_xml_allows_a_document_type_declaration() {
        let root = parse_xml("<!DOCTYPE map SYSTEM \"map.dtd\"><map/>").unwrap();
        assert_eq!(root.name, "map");
    }

    #[test]
    fn trees_can_be_built_in_code() {
        let e = XmlElement::new("map").with_attribute("width", "4").with_child(XmlElement::new("layer"));
        assert_eq!(e.attribute_i64("width"), Some(4));
        assert_eq!(e.children.len(), 1);
        assert_eq!(e.attribute_i64("nope"), None);
    }
}
