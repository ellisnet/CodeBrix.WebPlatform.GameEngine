//! How a piece of artwork is fitted into its texture: the rule for SVG files that state no size.
//!
//! FACT (the SVG survey of the bundled art): every file under `symbols/info/` and
//! `symbols/kenney/` has no `width`, no `height` and no `viewBox`, and most of them draw around
//! (0, 0), partly at negative coordinates. An SVG reader sizes such a document from (0, 0) to the
//! far corner of what it draws, so drawn as the document says, the card would show only its
//! bottom-right quarter. The .NET engine fits such art by its DRAWN BOUNDS joined with the origin
//! (drawing entirely at negative coordinates is pulled in; drawing across the origin is kept
//! whole; drawing offset to the positive side stays where the document puts it). The renderer
//! applies that rule to every entry whose [`ArtworkFit`] is [`ArtworkFit::NaturalSource`], with
//! [`natural_source`] doing the arithmetic over the drawn bounds the SVG reader measures.

use crate::geometry::{RectangleExt, RectangleF, Vector2};

/// How the renderer fits a piece of artwork into its texture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArtworkFit {
    /// The document states its size (`width` / `height` / `viewBox`): fit the document box.
    Document,
    /// The document states no size: fit its drawn bounds joined with the origin
    /// ([`natural_source`]).
    NaturalSource,
}

/// The folders of the bundled art whose files state no size (FACT: all of them, and only them,
/// among the bundled SVG files).
pub const NATURAL_SOURCE_PREFIXES: [&str; 2] = ["symbols/info/", "symbols/kenney/"];

/// The fit of a BUNDLED artwork key, by folder. For artwork of the game's own, use
/// [`fit_for_svg`] on its text.
pub fn bundled_fit(key: &str) -> ArtworkFit {
    if NATURAL_SOURCE_PREFIXES.iter().any(|p| key.starts_with(p)) {
        ArtworkFit::NaturalSource
    } else {
        ArtworkFit::Document
    }
}

/// The fit of any SVG text: [`ArtworkFit::Document`] when its root element states a `width`, a
/// `height` or a `viewBox`, else [`ArtworkFit::NaturalSource`].
pub fn fit_for_svg(svg: &str) -> ArtworkFit {
    if svg_states_size(svg) {
        ArtworkFit::Document
    } else {
        ArtworkFit::NaturalSource
    }
}

/// Whether the root element of an SVG document has a `width`, `height` or `viewBox` attribute
/// (exact names: `stroke-width` does not count). A quick scan of the root's start tag, skipping
/// the XML declaration, comments, a DOCTYPE and processing instructions; false when no element is
/// found.
pub fn svg_states_size(svg: &str) -> bool {
    let Some(tag) = root_start_tag(svg) else {
        return false;
    };

    root_attribute_names(tag)
        .iter()
        .any(|n| matches!(*n, "width" | "height" | "viewBox"))
}

/// The source rectangle for art that states no size: its drawn bounds joined with the point
/// (0, 0) (the .NET `SvgResource` rule). `None` when nothing is drawn or the bounds are not finite.
pub fn natural_source(drawn_bounds: Option<RectangleF>) -> Option<RectangleF> {
    let bounds = drawn_bounds?;
    if !(bounds.x.is_finite()
        && bounds.y.is_finite()
        && bounds.right().is_finite()
        && bounds.bottom().is_finite())
    {
        return None;
    }

    let source = bounds.union_point(Vector2::ZERO);
    if source.width <= 0.0 || source.height <= 0.0 {
        return None;
    }

    Some(source)
}

fn root_start_tag(svg: &str) -> Option<&str> {
    let mut rest = svg.trim_start_matches('\u{feff}');
    loop {
        let open = rest.find('<')?;
        rest = &rest[open..];
        if let Some(after) = rest.strip_prefix("<!--") {
            rest = &after[after.find("-->")? + 3..];
        } else if rest.starts_with("<?") {
            rest = &rest[rest.find("?>")? + 2..];
        } else if rest.starts_with("<!") {
            rest = &rest[end_of_declaration(rest)?..];
        } else {
            let end = end_of_tag(rest)?;
            return Some(&rest[1..end]);
        }
    }
}

/// The index just past a `<!DOCTYPE ...>` declaration, allowing an internal subset in brackets.
fn end_of_declaration(text: &str) -> Option<usize> {
    let mut depth = 0i32;
    for (i, c) in text.char_indices() {
        match c {
            '[' => depth += 1,
            ']' => depth -= 1,
            '>' if depth <= 0 => return Some(i + 1),
            _ => {}
        }
    }

    None
}

/// The index of the `>` that closes a start tag, skipping quoted attribute values.
fn end_of_tag(text: &str) -> Option<usize> {
    let mut quote: Option<char> = None;
    for (i, c) in text.char_indices() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, '>') => return Some(i),
            _ => {}
        }
    }

    None
}

fn root_attribute_names(tag: &str) -> Vec<&str> {
    let mut names = Vec::new();
    let bytes = tag.as_bytes();
    let mut i = 0;
    // The element name.
    while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'/' {
        i += 1;
    }

    loop {
        while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == b'/') {
            i += 1;
        }

        if i >= bytes.len() {
            break;
        }

        let start = i;
        while i < bytes.len()
            && !bytes[i].is_ascii_whitespace()
            && bytes[i] != b'='
            && bytes[i] != b'/'
        {
            i += 1;
        }

        names.push(&tag[start..i]);
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }

        if i < bytes.len() && bytes[i] == b'=' {
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }

            if i < bytes.len() && (bytes[i] == b'"' || bytes[i] == b'\'') {
                let q = bytes[i];
                i += 1;
                while i < bytes.len() && bytes[i] != q {
                    i += 1;
                }

                i += 1;
            } else {
                while i < bytes.len() && !bytes[i].is_ascii_whitespace() {
                    i += 1;
                }
            }
        }
    }

    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_symbol_folders_without_a_size_need_the_natural_source() {
        assert_eq!(
            bundled_fit("symbols/info/ages.svg"),
            ArtworkFit::NaturalSource
        );
        assert_eq!(
            bundled_fit("symbols/kenney/tag_1.svg"),
            ArtworkFit::NaturalSource
        );
        assert_eq!(
            bundled_fit("symbols/original/sun.svg"),
            ArtworkFit::Document
        );
        assert_eq!(
            bundled_fit("symbols/values/value-3.svg"),
            ArtworkFit::Document
        );
        assert_eq!(
            bundled_fit("playing/traditional/AS.svg"),
            ArtworkFit::Document
        );
        assert_eq!(bundled_fit("my/symbols/info/x.svg"), ArtworkFit::Document);
    }

    #[test]
    fn the_root_element_decides_whether_a_size_is_stated() {
        let sized = [
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100"><rect/></svg>"#,
            r#"<?xml version="1.0"?><!-- a > comment --><svg viewBox="0 0 10 10"/>"#,
            "<!DOCTYPE svg [ <!ENTITY a \"b>\"> ]>\n<svg\n  height='4'>",
            "\u{feff}<svg data-x=\"a>b\" width=\"3\">",
        ];
        for svg in sized {
            assert!(svg_states_size(svg), "{svg}");
            assert_eq!(fit_for_svg(svg), ArtworkFit::Document);
        }

        let no_size = [
            r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink"><g><path d="M-48 -64"/></g></svg>"#,
            r#"<svg stroke-width="2"><rect width="10" height="10"/></svg>"#,
            r#"<svg data-viewBox="0 0 1 1" widthx="3">"#,
            "no element here",
            "<!-- only a comment -->",
            "<svg",
        ];
        for svg in no_size {
            assert!(!svg_states_size(svg), "{svg}");
        }

        assert_eq!(fit_for_svg(no_size[0]), ArtworkFit::NaturalSource);
    }

    #[test]
    fn natural_source_joins_the_drawn_bounds_with_the_origin() {
        // Drawing entirely at negative coordinates is pulled into the box.
        assert_eq!(
            natural_source(Some(RectangleF::from_ltrb(-30.0, -20.0, -10.0, -5.0))),
            Some(RectangleF::from_ltrb(-30.0, -20.0, 0.0, 0.0))
        );
        // Drawing across the origin is kept whole.
        assert_eq!(
            natural_source(Some(RectangleF::from_ltrb(-64.0, -64.0, 64.0, 64.0))),
            Some(RectangleF::from_ltrb(-64.0, -64.0, 64.0, 64.0))
        );
        // Drawing offset to the positive side stays where the document puts it.
        assert_eq!(
            natural_source(Some(RectangleF::from_ltrb(10.0, 20.0, 50.0, 60.0))),
            Some(RectangleF::from_ltrb(0.0, 0.0, 50.0, 60.0))
        );
        // Origin-anchored drawing is unchanged.
        assert_eq!(
            natural_source(Some(RectangleF::new(0.0, 0.0, 8.0, 8.0))),
            Some(RectangleF::new(0.0, 0.0, 8.0, 8.0))
        );
        assert_eq!(natural_source(None), None);
        assert_eq!(
            natural_source(Some(RectangleF::new(f32::NAN, 0.0, 1.0, 1.0))),
            None
        );
        assert_eq!(
            natural_source(Some(RectangleF::new(0.0, 0.0, 0.0, 0.0))),
            None
        );
    }
}
