//! TEXT ON CARDS: card faces composed as SVG documents whose lettering is LETTER OUTLINES - pure
//! shapes, no `<text>` element - in a font the GAME supplies, with word wrap and left / right /
//! centre alignment inside a box ([`CardComposer`], the .NET `CardComposer`, and
//! [`compose_text_svg`] for text on any artwork of the game's own).
//!
//! WHAT IS DRAWN IS WHAT WAS MEASURED. A text box is laid out ONCE as a paragraph ([`CardFont`]:
//! every glyph with its glyph id and its exact pen position, the lines, the height), and each
//! glyph's outline is written at exactly that position, scaled by `size / units_per_em` with y
//! flipped. In the browser the paragraph and the outlines come from the WebGpu package's text
//! facility over the font's bytes (`browser::WebCardFont`: `layout_paragraph`, `fit_paragraph`,
//! `glyph_outline`); in host tests from [`FixedAdvanceCardFont`]. No font is bundled and no system
//! font is used: no font, no text.
//!
//! THE RULES (the paragraph layout's): lines break at `\n` and wrap after a run of spaces (a
//! no-break space never wraps), or between any two characters with `break_anywhere` (for scripts
//! written without spaces); spaces at a line's end never count towards its width or alignment; a
//! word wider than the box alone is broken inside itself; there is NO hyphenation and no full
//! justification, and mixed-direction text on one line is not reordered. A character the font
//! lacks is drawn as the font's missing-glyph box (glyph 0, `.notdef`) and reported
//! ([`TextSvg::missing`], [`ComposedCard::missing`]).
//!
//! Text never enters the SVG as markup (only as path data), so it needs no escaping; colours are
//! checked to be CSS hex colours before they are written.

use std::collections::HashMap;
use std::fmt::Write as _;

use codebrix_gameengine::xml::{parse_xml, XmlElement};

use crate::error::{CardsError, CardsResult};

#[cfg(test)]
mod tests;

/// One drawing command of a glyph outline, in FONT UNITS with y UP (the font's own coordinates;
/// the origin is the glyph's origin on the baseline).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OutlineCommand {
    /// Starts a contour at a point.
    MoveTo(f32, f32),
    /// A straight line to a point.
    LineTo(f32, f32),
    /// A quadratic curve: the control point, then the end point.
    QuadTo(f32, f32, f32, f32),
    /// A cubic curve: two control points, then the end point.
    CurveTo(f32, f32, f32, f32, f32, f32),
    /// Closes the contour.
    Close,
}

/// How each line of a text box sits in the box's width.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CardTextAlign {
    /// Each line starts at the box's left edge.
    Left,
    /// Each line is centred in the box (the default: the .NET composer centres its text).
    #[default]
    Center,
    /// Each line ends at the box's right edge.
    Right,
}

/// How a paragraph is laid out in its box ([`CardFont::layout`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardTextOptions {
    /// The box's width in pixels (SVG user units).
    pub width: f32,
    /// How each line sits in the width.
    pub align: CardTextAlign,
    /// Allow a break between any two characters, not only after spaces.
    pub break_anywhere: bool,
    /// At most this many lines (the rest is cut).
    pub max_lines: Option<usize>,
    /// At most this height, from the box's top to the last line's descent (the rest is cut).
    pub max_height: Option<f32>,
}

/// One glyph of a laid-out paragraph, at its exact place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardGlyph {
    /// The glyph in the font (0 is the font's missing-glyph box, `.notdef`).
    pub glyph_id: u32,
    /// The glyph's origin, right of the box's left edge (alignment included). Unrounded.
    pub x: f32,
    /// The glyph's origin, DOWN from the box's TOP (its line's baseline plus the glyph's own
    /// offset). Unrounded.
    pub y: f32,
    /// The line it is on.
    pub line: usize,
    /// True for the glyph of a character the font lacks.
    pub is_missing: bool,
}

/// One line of a laid-out paragraph.
#[derive(Clone, Debug, PartialEq)]
pub struct CardTextLine {
    /// Its first byte in the text.
    pub text_start: usize,
    /// One past its last laid-out byte (spaces at its end and the `\n` are not part of it).
    pub text_end: usize,
    /// Where alignment put its left end, right of the box's left edge.
    pub x: f32,
    /// Its baseline, DOWN from the box's top.
    pub baseline: f32,
    /// Its advance width without the spaces at its end.
    pub width: f32,
    /// True when it was broken INSIDE a word (the word alone is wider than the box).
    pub broken_inside_word: bool,
}

/// A paragraph laid out in a box: every glyph at its exact place, positions from the box's TOP-LEFT
/// corner (x right, y down).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CardParagraph {
    /// The size it was laid out at, pixels.
    pub size: f32,
    /// The glyphs, line after line.
    pub glyphs: Vec<CardGlyph>,
    /// The lines.
    pub lines: Vec<CardTextLine>,
    /// The font's ascent at `size`.
    pub ascent: f32,
    /// The font's descent at `size` (positive).
    pub descent: f32,
    /// From one baseline to the next.
    pub line_height: f32,
    /// From the box's top to the last line's descent (0 with no line).
    pub height: f32,
    /// The widest line's width.
    pub content_width: f32,
    /// True when text was cut by the line or height limit.
    pub truncated: bool,
    /// True when the whole text fits: nothing cut, no word broken inside itself, no line wider
    /// than the box.
    pub fits: bool,
    /// One past the last byte laid out.
    pub text_end: usize,
    /// The characters the font lacks, in text order (each once).
    pub missing: Vec<char>,
}

/// THE FONT SEAM of the composer: a paragraph layout and the glyph outlines of ONE font the game
/// supplied. In the browser `browser::WebCardFont` (the WebGpu package's text facility over the
/// font's bytes); [`FixedAdvanceCardFont`] is the host double.
pub trait CardFont {
    /// The font's units per em (outlines are in these units).
    fn units_per_em(&self) -> f32;

    /// Lays `text` out at `size` in a box ([`CardTextOptions`]); positions from the box's top-left.
    fn layout(&self, text: &str, size: f32, options: &CardTextOptions) -> CardParagraph;

    /// The largest size between `min_size` and `max_size` (by 1/64 pixel) at which the WHOLE text
    /// fits the box ([`CardParagraph::fits`]), laid out at it; laid out at `min_size` (not
    /// fitting) when even that is too large. The default searches with [`CardFont::layout`].
    fn fit(
        &self,
        text: &str,
        min_size: f32,
        max_size: f32,
        options: &CardTextOptions,
    ) -> CardParagraph {
        fit_by_layout(self, text, min_size, max_size, options)
    }

    /// The outline of a glyph, in font units with y up (empty for a glyph without ink). Glyph 0 is
    /// the font's missing-glyph box.
    fn outline(&self, glyph_id: u32) -> Vec<OutlineCommand>;
}

/// [`CardFont::fit`]'s default: the halving search of the paragraph layout over `layout`.
pub fn fit_by_layout<F: CardFont + ?Sized>(
    font: &F,
    text: &str,
    min_size: f32,
    max_size: f32,
    options: &CardTextOptions,
) -> CardParagraph {
    let (low_key, high_key) = ((min_size * 64.0).ceil(), (max_size * 64.0).floor());
    if !low_key.is_finite() || !high_key.is_finite() || low_key <= 0.0 || high_key < low_key {
        return font.layout(text, min_size, options);
    }
    let (mut low, mut high) = (low_key as u32, high_key as u32);
    let top = font.layout(text, high as f32 / 64.0, options);
    if top.fits {
        return top;
    }
    let bottom = font.layout(text, low as f32 / 64.0, options);
    if !bottom.fits {
        return bottom;
    }
    let mut best = bottom;
    while high - low > 1 {
        let middle = low + (high - low) / 2;
        let laid = font.layout(text, middle as f32 / 64.0, options);
        if laid.fits {
            low = middle;
            best = laid;
        } else {
            high = middle;
        }
    }
    best
}

/// When a text does not fit its box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TextOverflow {
    /// Shrink the text (by 1/64 pixel) until it all fits, down to this size; below it the text is
    /// laid out at this size and CUT ([`TextSvg::cut`] says so).
    ShrinkTo(f32),
    /// Keep the size and CUT what does not fit ([`TextSvg::cut`] says so).
    Cut,
}

/// A text box on a card: where it is, its size and alignment, and what to do when the text does
/// not fit ([`compose_text_svg`]).
#[derive(Clone, Debug, PartialEq)]
pub struct CardTextBox {
    /// The box's left edge, in the card's SVG user units.
    pub left: f32,
    /// The box's top.
    pub top: f32,
    /// The box's width: no line is wider (but a single character wider than the box).
    pub width: f32,
    /// The box's height: the text ends above its bottom (None: no limit).
    pub height: Option<f32>,
    /// The size of the text (the largest when shrinking).
    pub size: f32,
    /// How each line sits in the box.
    pub align: CardTextAlign,
    /// At most this many lines (None: as many as the height allows).
    pub max_lines: Option<usize>,
    /// Shrink to fit, or cut.
    pub overflow: TextOverflow,
    /// Breaks between any two characters (scripts written without spaces).
    pub break_anywhere: bool,
    /// The letters' fill colour, a CSS hex colour (`#rgb`, `#rrggbb`, `#rgba`, `#rrggbbaa`).
    pub fill: String,
}

impl CardTextBox {
    /// A box at `(left, top)`, `width` wide, of text at `size`: centred, no height or line limit,
    /// cut when too long, black.
    pub fn new(left: f32, top: f32, width: f32, size: f32) -> CardTextBox {
        CardTextBox {
            left,
            top,
            width,
            height: None,
            size,
            align: CardTextAlign::Center,
            max_lines: None,
            overflow: TextOverflow::Cut,
            break_anywhere: false,
            fill: "#000000".to_string(),
        }
    }
}

/// A text box written as SVG: one `<path>` holding every letter's outline ([`TextSvg::element`]),
/// the paragraph it was laid out as, and what was cut or missing.
#[derive(Clone, Debug, PartialEq)]
pub struct TextSvg {
    /// The path data of every glyph (empty when nothing has ink), in the card's user units.
    pub path_data: String,
    /// `<path d="..." fill="..."/>` (empty when nothing has ink): put it in any SVG document.
    pub element: String,
    /// The paragraph, positions from the box's top-left corner.
    pub layout: CardParagraph,
    /// The size the text was written at (smaller than asked for when it was shrunk).
    pub size: f32,
    /// True when text was CUT (it did not fit, even shrunk to its minimum).
    pub cut: bool,
    /// The characters the font lacks (each drawn as its missing-glyph box), each once.
    pub missing: Vec<char>,
}

/// Lays `text` out in `area` with `font` and writes it as SVG LETTER OUTLINES: one `<path>` (no
/// `<text>` element), every glyph's outline at the exact place the paragraph layout gave it - for
/// wrapped, aligned text on ANY card artwork of the game's own (put [`TextSvg::element`] inside its
/// `<svg>`). Refused for a box or size that is not a positive finite number, or a fill that is not
/// a CSS hex colour.
pub fn compose_text_svg(
    font: &dyn CardFont,
    text: &str,
    area: &CardTextBox,
) -> CardsResult<TextSvg> {
    let numbers = [area.left, area.top, area.width, area.size];
    if !numbers.iter().all(|v| v.is_finite()) || area.width <= 0.0 || area.size <= 0.0 {
        return Err(CardsError::invalid(format!(
            "a text box needs a finite position and a positive width and size (got {numbers:?})"
        )));
    }
    if area.height.is_some_and(|h| !h.is_finite() || h < 0.0) {
        return Err(CardsError::invalid(
            "a text box's height must be a finite number, 0 or more",
        ));
    }
    check_colour(&area.fill)?;
    let options = CardTextOptions {
        width: area.width,
        align: area.align,
        break_anywhere: area.break_anywhere,
        max_lines: area.max_lines,
        max_height: area.height,
    };
    let layout = match area.overflow {
        TextOverflow::ShrinkTo(min) if min.is_finite() && min > 0.0 && min < area.size => {
            font.fit(text, min, area.size, &options)
        }
        _ => font.layout(text, area.size, &options),
    };
    let path_data = path_data(font, &layout, area.left, area.top);
    let element = if path_data.is_empty() {
        String::new()
    } else {
        format!("<path d=\"{path_data}\" fill=\"{}\"/>", area.fill)
    };
    let cut = layout.truncated || layout.lines.iter().any(|l| l.broken_inside_word);
    Ok(TextSvg {
        path_data,
        element,
        size: layout.size,
        cut,
        missing: layout.missing.clone(),
        layout,
    })
}

/// The path data of every glyph of a paragraph whose box's top-left corner is `(left, top)`.
fn path_data(font: &dyn CardFont, layout: &CardParagraph, left: f32, top: f32) -> String {
    let upem = font.units_per_em();
    if !(upem.is_finite() && upem > 0.0) || layout.size <= 0.0 {
        return String::new();
    }
    let k = layout.size / upem;
    let mut outlines: HashMap<u32, Vec<OutlineCommand>> = HashMap::new();
    let mut data = String::new();
    for g in &layout.glyphs {
        let outline = outlines
            .entry(g.glyph_id)
            .or_insert_with(|| font.outline(g.glyph_id));
        let (ox, oy) = (left + g.x, top + g.y);
        let px = |x: f32| ox + x * k;
        let py = |y: f32| oy - y * k;
        for command in outline.iter() {
            match *command {
                OutlineCommand::MoveTo(x, y) => push(&mut data, 'M', &[px(x), py(y)]),
                OutlineCommand::LineTo(x, y) => push(&mut data, 'L', &[px(x), py(y)]),
                OutlineCommand::QuadTo(cx, cy, x, y) => {
                    push(&mut data, 'Q', &[px(cx), py(cy), px(x), py(y)])
                }
                OutlineCommand::CurveTo(ax, ay, bx, by, x, y) => push(
                    &mut data,
                    'C',
                    &[px(ax), py(ay), px(bx), py(by), px(x), py(y)],
                ),
                OutlineCommand::Close => data.push('Z'),
            }
        }
    }
    data
}

fn push(data: &mut String, letter: char, numbers: &[f32]) {
    data.push(letter);
    for (i, n) in numbers.iter().enumerate() {
        if i > 0 {
            data.push(' ');
        }
        data.push_str(&number(*n));
    }
}

/// A number as the path data writes it: at most two decimals (a hundredth of a pixel), rounded,
/// without trailing zeros.
pub fn number(value: f32) -> String {
    let value = if value.is_finite() { value } else { 0.0 };
    let rounded = (value * 100.0).round() / 100.0;
    let rounded = if rounded == 0.0 { 0.0 } else { rounded };
    let text = format!("{rounded:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    text.to_string()
}

/// Accepts `#rgb`, `#rgba`, `#rrggbb` and `#rrggbbaa`.
fn check_colour(colour: &str) -> CardsResult<()> {
    let hex = colour.strip_prefix('#').unwrap_or("");
    if matches!(hex.len(), 3 | 4 | 6 | 8) && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        Ok(())
    } else {
        Err(CardsError::invalid(format!(
            "\"{colour}\" is not a CSS hex colour (#rgb, #rgba, #rrggbb or #rrggbbaa)"
        )))
    }
}

/// THE CARD'S SIZE in SVG user units (the .NET composer's): 250 x 400.
pub const CARD_WIDTH: f32 = 250.0;
/// The card's height.
pub const CARD_HEIGHT: f32 = 400.0;

/// The smallest size a description shrinks to by default ([`CardFace::description_overflow`]).
pub const DESCRIPTION_MIN_SIZE: f32 = 7.0;
/// The smallest size a title shrinks to.
pub const TITLE_MIN_SIZE: f32 = 12.0;

/// What a composed card shows ([`CardComposer::compose`]): the .NET composer's title, bundled
/// symbol, value, description and colours, and how the title and description are set.
#[derive(Clone, Debug, PartialEq)]
pub struct CardFace {
    /// The title at the top (one or two lines, shrunk to fit).
    pub title: String,
    /// The symbol's SVG DOCUMENT (a bundled one by its catalog key - such as
    /// `symbols/original/fire.svg` - fetched by the game like any artwork, or the game's own),
    /// drawn in the middle in the accent colour. None: no symbol.
    pub symbol_svg: Option<String>,
    /// The value in the lower part (None: none).
    pub value: Option<i64>,
    /// The description at the bottom, wrapped in its box.
    pub description: String,
    /// The card's background, a CSS hex colour (default `#182638`, the .NET composer's).
    pub background: String,
    /// The frame, the symbol and the text, a CSS hex colour (default `#dfbb70`).
    pub accent: String,
    /// How the title's lines sit (default centred).
    pub title_align: CardTextAlign,
    /// How the description's lines sit (default centred).
    pub description_align: CardTextAlign,
    /// When the description does not fit its box: shrink to [`DESCRIPTION_MIN_SIZE`] by default,
    /// or cut.
    pub description_overflow: TextOverflow,
    /// Break anywhere, not only after spaces (scripts written without spaces).
    pub break_anywhere: bool,
}

impl CardFace {
    /// A face with a title and a value, the .NET composer's colours, centred text, no symbol and
    /// no description.
    pub fn new(title: &str, value: Option<i64>) -> CardFace {
        CardFace {
            title: title.to_string(),
            symbol_svg: None,
            value,
            description: String::new(),
            background: "#182638".to_string(),
            accent: "#dfbb70".to_string(),
            title_align: CardTextAlign::Center,
            description_align: CardTextAlign::Center,
            description_overflow: TextOverflow::ShrinkTo(DESCRIPTION_MIN_SIZE),
            break_anywhere: false,
        }
    }
}

/// A composed card: its SVG document (register it with `CardsArtwork::add_svg` like any artwork)
/// and how each text was set.
#[derive(Clone, Debug, PartialEq)]
pub struct ComposedCard {
    /// The whole SVG document (250 x 400 user units), lettering as outlines, no `<text>`.
    pub svg: String,
    /// The title as written.
    pub title: TextSvg,
    /// The value as written (None without a value).
    pub value: Option<TextSvg>,
    /// The description as written.
    pub description: TextSvg,
    /// Every character the font lacks, over all the card's text, each once.
    pub missing: Vec<char>,
}

impl ComposedCard {
    /// True when the description had to be CUT (it did not fit even at its minimum size, or the
    /// overflow is [`TextOverflow::Cut`]).
    pub fn description_cut(&self) -> bool {
        self.description.cut
    }
}

/// The .NET `CardComposer`, with the game's font: a framed card with a title, a symbol, a value
/// and a description, every letter an outline ([`CardComposer::compose`]). The boxes:
/// [`CardComposer::TITLE_BOX`], [`CardComposer::SYMBOL_BOX`], [`CardComposer::VALUE_BOX`],
/// [`CardComposer::DESCRIPTION_BOX`].
pub struct CardComposer<'a> {
    font: &'a dyn CardFont,
}

impl<'a> CardComposer<'a> {
    /// The title's box: left, top, width, height (two lines at most).
    pub const TITLE_BOX: (f32, f32, f32, f32) = (22.0, 24.0, 206.0, 52.0);
    /// The symbol's box: left, top, width, height (the .NET composer's 140 x 140 at x 55; 7 units
    /// higher than its y 115, to leave room for a two-line title and the wrapped description).
    pub const SYMBOL_BOX: (f32, f32, f32, f32) = (55.0, 108.0, 140.0, 140.0);
    /// The value's box (one line).
    pub const VALUE_BOX: (f32, f32, f32, f32) = (22.0, 254.0, 206.0, 60.0);
    /// The description's box.
    pub const DESCRIPTION_BOX: (f32, f32, f32, f32) = (24.0, 318.0, 202.0, 62.0);
    /// The title's size (the .NET composer's 28).
    pub const TITLE_SIZE: f32 = 28.0;
    /// The value's size (48).
    pub const VALUE_SIZE: f32 = 48.0;
    /// The description's size (12).
    pub const DESCRIPTION_SIZE: f32 = 12.0;

    /// A composer writing in `font` (the game's; the crate bundles none).
    pub fn new(font: &'a dyn CardFont) -> CardComposer<'a> {
        CardComposer { font }
    }

    /// Composes a card. Refused for a colour that is not a CSS hex colour, or a symbol that is not
    /// an SVG document. The title shrinks (to [`TITLE_MIN_SIZE`]) to fit two lines; the value
    /// shrinks to one line; the description follows [`CardFace::description_overflow`].
    pub fn compose(&self, face: &CardFace) -> CardsResult<ComposedCard> {
        check_colour(&face.background)?;
        check_colour(&face.accent)?;
        let symbol = match &face.symbol_svg {
            Some(text) => Some(symbol_element(text, &face.accent)?),
            None => None,
        };
        let boxed = |b: (f32, f32, f32, f32),
                     size: f32,
                     align: CardTextAlign,
                     max_lines: Option<usize>,
                     overflow: TextOverflow| CardTextBox {
            left: b.0,
            top: b.1,
            width: b.2,
            height: Some(b.3),
            size,
            align,
            max_lines,
            overflow,
            break_anywhere: face.break_anywhere,
            fill: face.accent.clone(),
        };
        let title = compose_text_svg(
            self.font,
            &face.title,
            &boxed(
                Self::TITLE_BOX,
                Self::TITLE_SIZE,
                face.title_align,
                Some(2),
                TextOverflow::ShrinkTo(TITLE_MIN_SIZE),
            ),
        )?;
        let value = match face.value {
            Some(v) => Some(compose_text_svg(
                self.font,
                &v.to_string(),
                &boxed(
                    Self::VALUE_BOX,
                    Self::VALUE_SIZE,
                    CardTextAlign::Center,
                    Some(1),
                    TextOverflow::ShrinkTo(16.0),
                ),
            )?),
            None => None,
        };
        let description = compose_text_svg(
            self.font,
            &face.description,
            &boxed(
                Self::DESCRIPTION_BOX,
                Self::DESCRIPTION_SIZE,
                face.description_align,
                None,
                face.description_overflow,
            ),
        )?;

        let mut svg = String::new();
        let _ = write!(
            svg,
            "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" viewBox=\"0 0 250 400\" width=\"250\" height=\"400\">\
             <rect x=\"2\" y=\"2\" width=\"246\" height=\"396\" rx=\"16\" fill=\"{bg}\" stroke=\"{accent}\" stroke-width=\"3\"/>\
             <rect x=\"13\" y=\"13\" width=\"224\" height=\"374\" rx=\"10\" fill=\"none\" stroke=\"{accent}\"/>",
            bg = face.background,
            accent = face.accent
        );
        svg.push_str(&title.element);
        if let Some(symbol) = &symbol {
            svg.push_str(symbol);
        }
        if let Some(v) = &value {
            svg.push_str(&v.element);
        }
        svg.push_str(&description.element);
        svg.push_str("</svg>");

        let mut missing: Vec<char> = Vec::new();
        for c in title
            .missing
            .iter()
            .chain(value.iter().flat_map(|v| v.missing.iter()))
            .chain(description.missing.iter())
        {
            if !missing.contains(c) {
                missing.push(*c);
            }
        }
        Ok(ComposedCard {
            svg,
            title,
            value,
            description,
            missing,
        })
    }
}

/// The symbol document as a nested `<svg>` in [`CardComposer::SYMBOL_BOX`], every `fill` and
/// `stroke` that is not `none` in the accent colour (the .NET composer's rule for monochrome
/// glyphs). Prefixed attributes other than `xlink:` and `xml:` are left out (editor data).
fn symbol_element(text: &str, accent: &str) -> CardsResult<String> {
    let root = parse_xml(text).map_err(|e| CardsError::format("symbol SVG", e.to_string()))?;
    if root.name != "svg" && !root.name.ends_with(":svg") {
        return Err(CardsError::format(
            "symbol SVG",
            format!("the document's root is <{}>, not <svg>", root.name),
        ));
    }
    let (x, y, w, h) = CardComposer::SYMBOL_BOX;
    let mut out = String::new();
    out.push_str("<svg");
    for (name, value) in &root.attributes {
        if matches!(name.as_str(), "x" | "y" | "width" | "height") {
            continue;
        }
        write_attribute(&mut out, name, value, accent);
    }
    let _ = write!(
        out,
        " x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\">",
        number(x),
        number(y),
        number(w),
        number(h)
    );
    for child in &root.children {
        write_element(&mut out, child, accent);
    }
    out.push_str(&escape(&root.text));
    out.push_str("</svg>");
    Ok(out)
}

fn write_element(out: &mut String, e: &XmlElement, accent: &str) {
    let name = local(&e.name);
    out.push('<');
    out.push_str(name);
    for (n, v) in &e.attributes {
        write_attribute(out, n, v, accent);
    }
    if e.children.is_empty() && e.text.is_empty() {
        out.push_str("/>");
        return;
    }
    out.push('>');
    out.push_str(&escape(&e.text));
    for c in &e.children {
        write_element(out, c, accent);
    }
    out.push_str("</");
    out.push_str(name);
    out.push('>');
}

/// An element name without the SVG namespace's prefix (the nested document is in the card's
/// default namespace).
fn local(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

fn write_attribute(out: &mut String, name: &str, value: &str, accent: &str) {
    if let Some((prefix, _)) = name.split_once(':') {
        if prefix != "xlink" && prefix != "xml" {
            return;
        }
    }
    let value = if (name == "fill" || name == "stroke") && value.trim() != "none" {
        accent
    } else {
        value
    };
    let _ = write!(out, " {name}=\"{}\"", escape(value));
}

/// Escapes text for an attribute value or element content.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(c),
        }
    }
    out
}

/// THE HOST DOUBLE of [`CardFont`] (for tests of a game's composed cards without a font file): a
/// 1000-unit em, every character `advance` units wide (a space 250), its outline a box, ascent 800
/// and descent 200, line height 1200; characters in `missing` have no glyph (glyph 0, a smaller
/// box) and are reported. The layout follows the paragraph rules through the engine's own
/// paragraph layout over the same advances (`codebrix_gameengine::draw::text`).
#[derive(Clone, Debug)]
pub struct FixedAdvanceCardFont {
    /// The advance of every character but a space, in font units.
    pub advance: f32,
    /// The characters the font lacks.
    pub missing: Vec<char>,
}

impl Default for FixedAdvanceCardFont {
    fn default() -> Self {
        FixedAdvanceCardFont {
            advance: 600.0,
            missing: Vec::new(),
        }
    }
}

impl FixedAdvanceCardFont {
    fn glyph(&self, c: char) -> u32 {
        if self.missing.contains(&c) {
            0
        } else {
            c as u32
        }
    }

    fn char_advance(&self, c: char) -> f32 {
        if c == ' ' {
            250.0
        } else {
            self.advance
        }
    }
}

/// The engine's paragraph layout over the double's advances: a text layout whose quads carry the
/// glyph id in their source rectangle's x.
struct DoubleLayout<'f>(&'f FixedAdvanceCardFont);

impl codebrix_gameengine::draw::text::TextLayout for DoubleLayout<'_> {
    fn has_font(&self, _font: &codebrix_gameengine::ids::FontKey) -> bool {
        true
    }

    fn measure(
        &mut self,
        _font: &codebrix_gameengine::ids::FontKey,
        size: f32,
        text: &str,
    ) -> codebrix_gameengine::draw::text::TextMetrics {
        let k = size / 1000.0;
        codebrix_gameengine::draw::text::TextMetrics {
            width: text.chars().map(|c| self.0.char_advance(c) * k).sum(),
            ascent: 800.0 * k,
            descent: 200.0 * k,
            line_height: 1200.0 * k,
        }
    }

    fn layout(
        &mut self,
        _font: &codebrix_gameengine::ids::FontKey,
        size: f32,
        text: &str,
    ) -> Vec<codebrix_gameengine::draw::text::GlyphQuad> {
        let k = size / 1000.0;
        let mut pen = 0.0;
        let mut out = Vec::new();
        for c in text.chars() {
            let advance = self.0.char_advance(c) * k;
            if c != ' ' {
                out.push(codebrix_gameengine::draw::text::GlyphQuad {
                    texture: codebrix_gameengine::ids::TextureId(0),
                    source: codebrix_gameengine::math::RectangleF::new(
                        self.0.glyph(c) as f32,
                        0.0,
                        0.0,
                        0.0,
                    ),
                    destination: codebrix_gameengine::math::RectangleF::new(pen, 0.0, advance, 0.0),
                });
            }
            pen += advance;
        }
        out
    }
}

impl CardFont for FixedAdvanceCardFont {
    fn units_per_em(&self) -> f32 {
        1000.0
    }

    fn layout(&self, text: &str, size: f32, options: &CardTextOptions) -> CardParagraph {
        use codebrix_gameengine::draw::text::TextLayout;
        let align = match options.align {
            CardTextAlign::Left => codebrix_gameengine::draw::TextAlign::Left,
            CardTextAlign::Center => codebrix_gameengine::draw::TextAlign::Center,
            CardTextAlign::Right => codebrix_gameengine::draw::TextAlign::Right,
        };
        let box_options = codebrix_gameengine::draw::TextBoxOptions {
            align,
            break_anywhere: options.break_anywhere,
            max_lines: options.max_lines,
            max_height: options.max_height,
            ..Default::default()
        };
        let key = codebrix_gameengine::ids::FontKey::new("double");
        let laid = DoubleLayout(self).layout_box(&key, size, text, options.width, &box_options);
        let mut glyphs = Vec::new();
        for (index, line) in laid.lines.iter().enumerate() {
            for q in laid.line_glyphs(index) {
                let glyph_id = q.source.x as u32;
                glyphs.push(CardGlyph {
                    glyph_id,
                    x: q.destination.x,
                    y: line.baseline,
                    line: index,
                    is_missing: glyph_id == 0,
                });
            }
        }
        let mut missing = Vec::new();
        for c in text[..laid.text_end].chars() {
            if self.missing.contains(&c) && !missing.contains(&c) {
                missing.push(c);
            }
        }
        CardParagraph {
            size: laid.size,
            glyphs,
            lines: laid
                .lines
                .iter()
                .map(|l| CardTextLine {
                    text_start: l.text_start,
                    text_end: l.text_end,
                    x: l.x,
                    baseline: l.baseline,
                    width: l.width,
                    broken_inside_word: l.broken_inside_word,
                })
                .collect(),
            ascent: laid.ascent,
            descent: laid.descent,
            line_height: laid.line_height,
            height: laid.height,
            content_width: laid.content_width,
            truncated: laid.truncated,
            fits: laid.fits,
            text_end: laid.text_end,
            missing,
        }
    }

    fn outline(&self, glyph_id: u32) -> Vec<OutlineCommand> {
        if glyph_id == ' ' as u32 {
            return Vec::new();
        }
        // A box inside the advance; the missing glyph a smaller one.
        let (l, r, t) = if glyph_id == 0 {
            (100.0, 500.0, 600.0)
        } else {
            (50.0, self.advance - 50.0, 700.0)
        };
        vec![
            OutlineCommand::MoveTo(l, 0.0),
            OutlineCommand::LineTo(r, 0.0),
            OutlineCommand::LineTo(r, t),
            OutlineCommand::LineTo(l, t),
            OutlineCommand::Close,
        ]
    }
}
