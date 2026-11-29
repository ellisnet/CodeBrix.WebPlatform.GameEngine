//! Inlining one SVG picture into another (the desktop game's `SvgInliner`): its root's children go under a
//! `<g transform="translate(..) scale(..)">` that fits its view box into a target box, the header comment is dropped,
//! the root's presentation attributes move to the group, and every id (and every `url(#id)` or `#id` reference) gets
//! a prefix so that two inlined pictures never collide. The pictures are read with roxmltree (the platform's XML
//! reader, which reads and does not write): the output is written here, element by element.

use roxmltree::{Document, Node, NodeType, ParsingOptions};

/// The SVG namespace.
pub const SVG_NAMESPACE: &str = "http://www.w3.org/2000/svg";

const ROOT_ONLY_ATTRIBUTES: [&str; 7] = ["viewBox", "width", "height", "x", "y", "version", "preserveAspectRatio"];

/// One attribute as written out: its name (with its prefix, if any) and its value.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Attribute {
    name: String,
    value: String,
}

/// One element, as read: its name, attributes and children (text is kept, comments are not).
#[derive(Debug, Clone, PartialEq, Eq)]
enum Item {
    Element { name: String, attributes: Vec<Attribute>, children: Vec<Item> },
    Text(String),
}

/// A parsed picture: its view box and its root's attributes and children (comments dropped).
#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    /// The view box's left.
    pub min_x: f64,
    /// The view box's top.
    pub min_y: f64,
    /// The view box's width.
    pub width: f64,
    /// The view box's height.
    pub height: f64,
    root_attributes: Vec<Attribute>,
    children: Vec<Item>,
}

fn attribute_name(node: &Node, a: &roxmltree::Attribute) -> String {
    match a.namespace() {
        Some("http://www.w3.org/1999/xlink") => format!("xlink:{}", a.name()),
        Some("http://www.w3.org/XML/1998/namespace") => format!("xml:{}", a.name()),
        Some(ns) if Some(ns) != node.tag_name().namespace() => a.name().to_string(),
        _ => a.name().to_string(),
    }
}

fn read(node: Node) -> Option<Item> {
    match node.node_type() {
        NodeType::Element => Some(Item::Element {
            name: node.tag_name().name().to_string(),
            attributes: node.attributes().map(|a| Attribute { name: attribute_name(&node, &a), value: a.value().to_string() }).collect(),
            children: node.children().filter_map(read).collect(),
        }),
        NodeType::Text => node.text().map(|t| Item::Text(t.to_string())),
        _ => None,
    }
}

/// The number of a length such as "400" or "400px" (0 when it has none).
fn length(value: Option<&str>) -> f64 {
    let Some(value) = value else { return 0.0 };
    let digits: String = value.trim().chars().take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-').collect();
    digits.parse().unwrap_or(0.0)
}

impl Picture {
    /// Parses SVG text. Refused when it is not an SVG document with a usable size.
    pub fn parse(svg: &str) -> Result<Picture, String> {
        if svg.trim().is_empty() {
            return Err("The SVG text is empty.".to_string());
        }
        let options = ParsingOptions { allow_dtd: true, ..ParsingOptions::default() };
        let document = Document::parse_with_options(svg, options).map_err(|e| e.to_string())?;
        let root = document.root_element();
        if root.tag_name().name() != "svg" {
            return Err("Not an SVG document.".to_string());
        }
        let (mut min_x, mut min_y, mut width, mut height) = (0.0, 0.0, 0.0, 0.0);
        if let Some(view_box) = root.attribute("viewBox") {
            let parts: Vec<f64> = view_box.split([' ', ',']).filter(|p| !p.is_empty()).filter_map(|p| p.parse().ok()).collect();
            if parts.len() == 4 {
                (min_x, min_y, width, height) = (parts[0], parts[1], parts[2], parts[3]);
            }
        }
        if width <= 0.0 || height <= 0.0 {
            width = length(root.attribute("width"));
            height = length(root.attribute("height"));
        }
        if width <= 0.0 || height <= 0.0 {
            return Err("The SVG document has no usable size.".to_string());
        }
        Ok(Picture {
            min_x,
            min_y,
            width,
            height,
            root_attributes: root.attributes().map(|a| Attribute { name: attribute_name(&root, &a), value: a.value().to_string() }).collect(),
            children: root.children().filter_map(read).collect(),
        })
    }

    /// A group holding the picture's content, fitted (aspect kept, centred) into the box at (`x`, `y`) of the given
    /// size; `stretch` fills the box exactly; `clip` clips the content to the picture's own view box (art that bleeds
    /// past its edge). Every id gets `id_prefix`.
    #[allow(clippy::too_many_arguments)]
    pub fn fit(&self, id_prefix: &str, x: f64, y: f64, width: f64, height: f64, stretch: bool, clip: bool) -> String {
        let (mut sx, mut sy) = (width / self.width, height / self.height);
        let (tx, ty);
        if stretch {
            tx = x - self.min_x * sx;
            ty = y - self.min_y * sy;
        } else {
            sx = sx.min(sy);
            sy = sx;
            tx = x + (width - self.width * sx) / 2.0 - self.min_x * sx;
            ty = y + (height - self.height * sy) / 2.0 - self.min_y * sy;
        }
        let mut out = String::new();
        out.push_str(&format!("<g transform=\"translate({},{}) scale({},{})\"", fixed(tx, 3), fixed(ty, 3), fixed(sx, 5), fixed(sy, 5)));
        for a in &self.root_attributes {
            if a.name.starts_with("xmlns") || ROOT_ONLY_ATTRIBUTES.contains(&a.name.as_str()) {
                continue;
            }
            write_attribute(&mut out, &a.name, &a.value);
        }
        let clip_id = format!("{id_prefix}viewbox-clip");
        if clip {
            write_attribute(&mut out, "clip-path", &format!("url(#{clip_id})"));
        }
        out.push('>');
        if clip {
            out.push_str(&format!(
                "<clipPath id=\"{}\"><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"/></clipPath>",
                escape(&clip_id),
                plain(self.min_x),
                plain(self.min_y),
                plain(self.width),
                plain(self.height)
            ));
        }
        for child in &self.children {
            if matches!(child, Item::Element { .. }) {
                write_item(&mut out, child, id_prefix);
            }
        }
        out.push_str("</g>");
        out
    }

    /// The picture as a document of its own whose view box is `(x, y, width, height)` (a crop to the drawn part),
    /// its size that of the box.
    pub fn cropped(&self, x: f64, y: f64, width: f64, height: f64) -> String {
        let mut out = format!(
            "<svg xmlns=\"{SVG_NAMESPACE}\" viewBox=\"{} {} {} {}\" width=\"{}\" height=\"{}\"",
            plain(x),
            plain(y),
            plain(width),
            plain(height),
            plain(width),
            plain(height)
        );
        for a in &self.root_attributes {
            if a.name.starts_with("xmlns") || ROOT_ONLY_ATTRIBUTES.contains(&a.name.as_str()) {
                continue;
            }
            write_attribute(&mut out, &a.name, &a.value);
        }
        out.push('>');
        for child in &self.children {
            write_item(&mut out, child, "");
        }
        out.push_str("</svg>");
        out
    }
}

fn write_item(out: &mut String, item: &Item, prefix: &str) {
    match item {
        Item::Text(text) => out.push_str(&escape(text)),
        Item::Element { name, attributes, children } => {
            out.push('<');
            out.push_str(name);
            for a in attributes {
                let value = if prefix.is_empty() {
                    a.value.clone()
                } else if a.name == "id" {
                    format!("{prefix}{}", a.value)
                } else if a.name == "href" || a.name == "xlink:href" {
                    match a.value.strip_prefix('#') {
                        Some(rest) => format!("#{prefix}{rest}"),
                        None => a.value.clone(),
                    }
                } else if a.value.contains("url(#") {
                    a.value.replace("url(#", &format!("url(#{prefix}"))
                } else {
                    a.value.clone()
                };
                write_attribute(out, &a.name, &value);
            }
            if children.is_empty() {
                out.push_str("/>");
            } else {
                out.push('>');
                for child in children {
                    write_item(out, child, prefix);
                }
                out.push_str("</");
                out.push_str(name);
                out.push('>');
            }
        }
    }
}

fn write_attribute(out: &mut String, name: &str, value: &str) {
    out.push(' ');
    out.push_str(name);
    out.push_str("=\"");
    out.push_str(&escape(value));
    out.push('"');
}

/// Text made safe for an attribute or element content.
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}

/// A number with at most `decimals` decimals and no trailing zeros (.NET's "0.###" form).
pub fn fixed(value: f64, decimals: usize) -> String {
    let text = format!("{value:.decimals$}");
    let text = if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.').to_string() } else { text };
    if text == "-0" {
        "0".to_string()
    } else {
        text
    }
}

/// A number written as .NET's invariant `ToString()` writes a double: the shortest form, no exponent for the sizes
/// pictures have.
pub fn plain(value: f64) -> String {
    format!("{value}")
}

/// The Title, Subject and "Sources consulted" lines of an art file's header comment (the desktop `ArtInfo.Parse`).
pub fn header_lines(svg: &str) -> (Option<String>, Option<String>, Option<String>) {
    let (mut title, mut subject, mut sources) = (None, None, None);
    if let Some(start) = svg.find("<!--") {
        if let Some(end) = svg[start..].find("-->") {
            for raw in svg[start + 4..start + end].split('\n') {
                let line = raw.trim();
                if title.is_none() {
                    title = line.strip_prefix("Title:").map(|s| s.trim().to_string());
                }
                if subject.is_none() {
                    subject = line.strip_prefix("Subject:").map(|s| s.trim().to_string());
                }
                if sources.is_none() {
                    sources = line.strip_prefix("Sources consulted:").map(|s| s.trim().to_string());
                }
            }
        }
    }
    (title, subject, sources)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ART: &str = "<!--\n  Title: A Test\n  Subject: Shapes\n  Sources consulted: none\n-->\n<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 400 200\" fill=\"#123456\"><defs><linearGradient id=\"g\"/></defs><rect x=\"1\" y=\"2\" width=\"3\" height=\"4\" fill=\"url(#g)\"/><use href=\"#g\"/></svg>";

    #[test]
    fn a_picture_is_read_with_its_view_box() {
        let picture = Picture::parse(ART).unwrap();

        assert_eq!((picture.min_x, picture.min_y, picture.width, picture.height), (0.0, 0.0, 400.0, 200.0));
    }

    #[test]
    fn fitting_keeps_the_aspect_centres_and_prefixes_every_id_and_reference() {
        let picture = Picture::parse(ART).unwrap();

        let group = picture.fit("p1-", 10.0, 20.0, 100.0, 100.0, false, true);

        assert!(group.starts_with("<g transform=\"translate(10,45) scale(0.25,0.25)\" fill=\"#123456\" clip-path=\"url(#p1-viewbox-clip)\">"), "{group}");
        assert!(group.contains("id=\"p1-g\""));
        assert!(group.contains("fill=\"url(#p1-g)\""));
        assert!(group.contains("href=\"#p1-g\""));
        assert!(!group.contains("<!--"));
        assert!(!group.contains("viewBox"));
    }

    #[test]
    fn stretching_fills_the_box() {
        let picture = Picture::parse(ART).unwrap();

        let group = picture.fit("", 0.0, 0.0, 250.0, 400.0, true, false);

        assert!(group.starts_with("<g transform=\"translate(0,0) scale(0.625,2)\""), "{group}");
    }

    #[test]
    fn a_document_that_is_not_svg_is_refused() {
        assert!(Picture::parse("<html/>").is_err());
        assert!(Picture::parse("<svg/>").is_err());
        assert!(Picture::parse("not xml").is_err());
    }

    #[test]
    fn the_header_comment_gives_title_subject_and_sources() {
        assert_eq!(header_lines(ART), (Some("A Test".into()), Some("Shapes".into()), Some("none".into())));
    }

    #[test]
    fn a_crop_is_a_document_of_its_own() {
        let picture = Picture::parse(ART).unwrap();

        let svg = picture.cropped(10.0, 20.0, 30.5, 40.0);

        assert!(svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"10 20 30.5 40\" width=\"30.5\" height=\"40\" fill=\"#123456\">"), "{svg}");
        assert!(Picture::parse(&svg).is_ok());
    }
}
