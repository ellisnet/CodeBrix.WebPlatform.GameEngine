//! THE ELEMENTS TABLE'S CARDS (the desktop sample's `RegisterElementArt`): 24 faces - fire, water, earth and air, 1 to
//! 6 each - COMPOSED at start-up with the CardsAndDice crate's `CardComposer`: the element's bundled symbol (fetched by
//! its catalog key like any artwork), the value, the title, and a description wrapped in its box, every letter an
//! OUTLINE of the game's own font (Roboto, compiled into the frontend) - no `<text>` element. Each element sets its
//! description with another alignment (fire left, water centred, earth right, air centred), so that every alignment
//! is on the table. The composed documents go into the artwork store with `CardsArtwork::add_svg`, under
//! `custom/<element>-<n>` (the desktop's keys), and become textures like every other artwork.

use codebrix_gameengine_cardsanddice::browser::{CardsArtwork, WebCardFont};
use codebrix_gameengine_cardsanddice::compose::{CardComposer, CardFace, CardTextAlign};

/// The four elements, with the accent colour the desktop gives each, the alignment of its description and the
/// description itself (long enough to wrap).
pub const ELEMENTS: [(&str, &str, CardTextAlign, &str); 4] = [
    ("fire", "#f29b75", CardTextAlign::Left, "Fire warms the hand that holds it and burns the hand that grips it too tightly."),
    ("water", "#80c6dd", CardTextAlign::Center, "Water finds its way around every stone: patient, quiet and certain of the sea."),
    ("earth", "#a2c586", CardTextAlign::Right, "Earth keeps what is planted in it and gives it back a hundredfold in its season."),
    ("air", "#ddccf2", CardTextAlign::Center, "Air carries the seed, the song and the storm, and asks nothing of any of them."),
];

/// The artwork key of one composed card (the desktop's).
pub fn key(element: &str, value: i64) -> String {
    format!("custom/{element}-{value}")
}

/// The catalog key of an element's bundled symbol.
pub fn symbol_key(element: &str) -> String {
    format!("symbols/original/{element}.svg")
}

/// What composing one card gave (the walkthrough reads it).
#[derive(Clone, Debug, PartialEq)]
pub struct ComposedSummary {
    /// The artwork key.
    pub key: String,
    /// The description's alignment.
    pub align: CardTextAlign,
    /// The description's lines.
    pub description_lines: usize,
    /// The size the description was written at (shrunk to fit when needed).
    pub description_size: f32,
    /// The description was cut (it did not fit even shrunk).
    pub description_cut: bool,
    /// Every point of the description's outlines is inside its box (half a unit of slack).
    pub description_inside: bool,
    /// Each description line's edge where its alignment puts it (within a hundredth of a unit).
    pub lines_aligned: bool,
    /// The document holds a `<text` element.
    pub has_text_element: bool,
    /// The document's size in bytes.
    pub bytes: usize,
    /// Characters the font lacks.
    pub missing: Vec<char>,
}

/// Every x, y of a path's data.
fn points(data: &str) -> Vec<(f32, f32)> {
    let numbers: Vec<f32> = data.split(|c: char| c.is_ascii_alphabetic() || c == ' ').filter(|s| !s.is_empty()).filter_map(|s| s.parse().ok()).collect();
    numbers.chunks(2).filter(|p| p.len() == 2).map(|p| (p[0], p[1])).collect()
}

/// Composes the 24 cards in `font` with the four symbols' documents (element, SVG text) and adds them to the artwork
/// store; returns what each came to.
pub fn compose_all(font: &WebCardFont, symbols: &[(String, String)], artwork: &CardsArtwork) -> Result<Vec<ComposedSummary>, String> {
    let composer = CardComposer::new(font);
    let (left, top, width, height) = CardComposer::DESCRIPTION_BOX;
    let mut out = Vec::new();
    for (element, accent, align, description) in ELEMENTS {
        let symbol = symbols.iter().find(|(e, _)| e == element).map(|(_, s)| s.clone()).ok_or_else(|| format!("no symbol for {element}"))?;
        for value in 1..=6 {
            let mut face = CardFace::new(&element.to_uppercase(), Some(value));
            face.symbol_svg = Some(symbol.clone());
            face.description = description.to_string();
            face.accent = accent.to_string();
            face.description_align = align;
            let card = composer.compose(&face).map_err(|e| format!("{element} {value}: {e}"))?;
            let key = key(element, value);
            artwork.add_svg(&key, card.svg.as_bytes()).map_err(|e| format!("{key}: {e}"))?;
            let d = &card.description;
            let inside = points(&d.path_data).iter().all(|(x, y)| *x >= left - 0.5 && *x <= left + width + 0.5 && *y >= top - 0.5 && *y <= top + height + 0.5);
            let aligned = d.layout.lines.iter().all(|l| {
                let expected = match align {
                    CardTextAlign::Left => 0.0,
                    CardTextAlign::Center => (width - l.width) / 2.0,
                    CardTextAlign::Right => width - l.width,
                };
                (l.x - expected).abs() < 0.01
            });
            out.push(ComposedSummary {
                key,
                align,
                description_lines: d.layout.lines.len(),
                description_size: d.size,
                description_cut: card.description_cut(),
                description_inside: inside,
                lines_aligned: aligned,
                has_text_element: card.svg.contains("<text"),
                bytes: card.svg.len(),
                missing: card.missing.clone(),
            });
        }
    }
    Ok(out)
}
