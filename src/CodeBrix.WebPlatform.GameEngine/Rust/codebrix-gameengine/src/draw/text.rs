//! The text seam: the engine has no font code of its own. It uses the canvas crate's
//! text facility (fonts from BYTES only - never a system font, no fallback font; shaping; a glyph
//! atlas; measuring) through the [`TextLayout`] trait, which the browser module implements over
//! that facility. Strings are drawn as quads from the glyph atlas.
//!
//! [`place_text`] is the arithmetic every renderer shares (alignment, the middle-of-line y,
//! rotation), tested here; [`FixedAdvanceTextLayout`] is the test double.
//!
//! PARAGRAPHS IN A BOX ([`TextLayout::layout_box`], drawn by [`crate::draw::DrawList::text_box`]):
//! word wrap at a width in the given font, left / right / centre alignment, an optional limit of
//! lines or height, and shrink to fit ([`TextBoxLayout`]). The browser's fonts lay a box out with
//! the canvas crate's paragraph layout (the font's real shaping); the trait's own method
//! ([`layout_box_by_lines`]) follows the same rules over [`TextLayout::measure`] and
//! [`TextLayout::layout`], line by line, for any other implementation (the test double). THE
//! RULES: lines break at `\n` (and `\r\n`) and wrap after a run of spaces (a no-break space
//! never wraps), or between any two characters with `break_anywhere`; spaces at a line's end
//! never count towards its width or alignment; a word wider than the box alone is broken inside
//! itself as a last resort (every line holds at least one character); there is NO hyphenation,
//! and mixed-direction text on one line is not reordered.

use std::collections::{BTreeSet, HashSet};

use super::list::{TextAlign, TextBoxCommand, TextBoxOptions, TextCommand};
use crate::ids::{FontKey, TextureId};
use crate::math::{RectangleF, Transform2D, Vector2};

/// The first texture id of the text facility's glyph atlases: a [`TextLayout`] names its atlas
/// textures with ids from here up, and [`crate::draw::TextureRegistry`] never hands them out, so
/// a renderer can tell the two apart (the renderer contract in [`crate::draw`]).
pub const TEXT_TEXTURE_ID_BASE: u32 = 0x8000_0000;

/// A line's measurements at a size, in pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TextMetrics {
    /// The advance width of the whole line.
    pub width: f32,
    /// How far the font rises above the baseline (positive).
    pub ascent: f32,
    /// How far the font falls below the baseline (positive).
    pub descent: f32,
    /// The distance from one baseline to the next.
    pub line_height: f32,
}

/// One glyph's quad from the glyph atlas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlyphQuad {
    /// The glyph atlas texture.
    pub texture: TextureId,
    /// The glyph's cell in the atlas, in texels.
    pub source: RectangleF,
    /// Where the glyph lands, relative to the line's LEFT end (x) and its BASELINE (y; negative
    /// is above the baseline).
    pub destination: RectangleF,
}

/// The text facility the engine needs (the browser module implements it over the canvas crate's
/// text facility).
pub trait TextLayout {
    /// Whether a font of this key has been given (as bytes) to the facility.
    fn has_font(&self, font: &FontKey) -> bool;

    /// Measures one line.
    fn measure(&mut self, font: &FontKey, size: f32, text: &str) -> TextMetrics;

    /// The glyph quads of one line (missing glyphs show the font's `.notdef`, reported once by the
    /// facility).
    fn layout(&mut self, font: &FontKey, size: f32, text: &str) -> Vec<GlyphQuad>;

    /// Lays a PARAGRAPH out in a box `width` pixels wide (see the module documentation for the
    /// rules): its lines, its glyph quads from the box's top-left corner, its height, and whether
    /// it was cut or shrunk ([`TextBoxLayout`]). `options` gives the alignment, the line or height
    /// limit, `break_anywhere` and shrink to fit (its alpha and rotation are not used here). The
    /// default method is [`layout_box_by_lines`]; the browser's fonts lay the box out with the
    /// canvas crate's paragraph layout.
    fn layout_box(&mut self, font: &FontKey, size: f32, text: &str, width: f32, options: &TextBoxOptions) -> TextBoxLayout {
        layout_box_by_lines(self, font, size, text, width, options)
    }
}

/// One line of a [`TextBoxLayout`].
#[derive(Clone, Debug, PartialEq)]
pub struct TextBoxLine {
    /// The line's first byte in the text.
    pub text_start: usize,
    /// One past its last laid-out byte (spaces at its end, a `\r` and the `\n` are not part of it).
    pub text_end: usize,
    /// Where alignment put its left end, pixels right of the box's left edge (never negative).
    pub x: f32,
    /// Its baseline, pixels DOWN from the box's TOP (the first line's is the font's ascent).
    pub baseline: f32,
    /// Its advance width, without the spaces at its end.
    pub width: f32,
    /// Its first glyph quad in [`TextBoxLayout::glyphs`].
    pub first_glyph: usize,
    /// How many glyph quads it has (glyphs without ink, such as spaces, have none).
    pub glyph_count: usize,
    /// True when the line was broken INSIDE a word (the word alone is wider than the box).
    pub broken_inside_word: bool,
}

/// A paragraph laid out in a box ([`TextLayout::layout_box`]). Every position is from the box's
/// TOP-LEFT corner: x right, y down.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextBoxLayout {
    /// The size the text was laid out at (smaller than asked for when it was shrunk to fit).
    pub size: f32,
    /// The box's width (0 for a width that was not a positive number).
    pub width: f32,
    /// The alignment.
    pub align: TextAlign,
    /// The glyph quads, line after line; destinations from the box's top-left corner.
    pub glyphs: Vec<GlyphQuad>,
    /// The lines laid out (one empty line for an empty text).
    pub lines: Vec<TextBoxLine>,
    /// The font's ascent above each baseline, at `size`.
    pub ascent: f32,
    /// The font's descent below each baseline (positive), at `size`.
    pub descent: f32,
    /// The distance from one baseline to the next, at `size`.
    pub line_height: f32,
    /// From the box's top to the last line's descent (0 when no line was laid out).
    pub height: f32,
    /// The widest line's width.
    pub content_width: f32,
    /// True when text was CUT by the line or height limit.
    pub truncated: bool,
    /// True when the whole text fits the box: nothing cut, no word broken inside itself, no
    /// line wider than the box.
    pub fits: bool,
    /// One past the last byte laid out (the text's length unless it was cut).
    pub text_end: usize,
    /// The characters the font lacks, in text order (each drawn as the font's `.notdef` glyph).
    pub missing: Vec<char>,
}

impl TextBoxLayout {
    /// The box at its top-left corner `(x, y)`: the box's width and the text's height (for a
    /// hit region: [`crate::draw::DrawList::hit_region_rect`]).
    pub fn bounds(&self, x: f32, y: f32) -> RectangleF {
        RectangleF::new(x, y, self.width, self.height)
    }

    /// One line's box (its left end, width, ascent and descent) with the box's top-left corner at
    /// `(x, y)`; None past the last line.
    pub fn line_bounds(&self, line: usize, x: f32, y: f32) -> Option<RectangleF> {
        let l = self.lines.get(line)?;
        Some(RectangleF::new(x + l.x, y + l.baseline - self.ascent, l.width, self.ascent + self.descent))
    }

    /// The box around every glyph quad (the ink as drawn), with the box's top-left corner at
    /// `(x, y)`; None when nothing has ink.
    pub fn ink_bounds(&self, x: f32, y: f32) -> Option<RectangleF> {
        let offset = Vector2::new(x, y);
        self.glyphs.iter().map(|g| g.destination.offset(offset)).reduce(RectangleF::union)
    }

    /// The glyph quads of one line.
    pub fn line_glyphs(&self, line: usize) -> &[GlyphQuad] {
        self.lines.get(line).map_or(&[], |l| &self.glyphs[l.first_glyph..l.first_glyph + l.glyph_count])
    }

    /// The line count.
    pub fn line_count(&self) -> usize {
        self.lines.len()
    }
}

/// A line may be this much wider than the box (pixels) and still fit: float noise.
const WIDTH_TOLERANCE: f32 = 1.0e-3;

/// A space a line may wrap after: whitespace, but never a no-break space.
fn is_break_space(c: char) -> bool {
    c.is_whitespace() && !matches!(c, '\u{00A0}' | '\u{2007}' | '\u{202F}' | '\u{FEFF}')
}

/// `end` moved back over the break spaces before it (not before `start`).
fn trim_end_spaces(text: &str, start: usize, end: usize) -> usize {
    let mut content_end = end;
    for (offset, c) in text[start..end].char_indices().rev() {
        if is_break_space(c) {
            content_end = start + offset;
        } else {
            break;
        }
    }
    content_end
}

/// One wrapped line of a hard line (byte offsets in the whole text).
struct Piece {
    start: usize,
    content_end: usize,
    width: f32,
    broken_inside_word: bool,
}

/// THE TRAIT'S OWN PARAGRAPH LAYOUT ([`TextLayout::layout_box`]'s default): the module's rules
/// carried out over [`TextLayout::measure`] (each candidate line measured whole) and
/// [`TextLayout::layout`] (each line laid out on its own). Characters stand for clusters (a
/// facility with ligatures or marks lays boxes out with its own method).
pub fn layout_box_by_lines<L: TextLayout + ?Sized>(text_layout: &mut L, font: &FontKey, size: f32, text: &str, width: f32, options: &TextBoxOptions) -> TextBoxLayout {
    let Some(min) = options.shrink_to_fit else {
        return lay_out_lines(text_layout, font, size, text, width, options);
    };
    // Shrink to fit: the largest size, by 1/64 pixel, at which the whole text fits.
    let at = |l: &mut L, s: f32| lay_out_lines(l, font, s, text, width, options);
    let (low_key, high_key) = ((min.min(size) * 64.0).ceil(), (size * 64.0).floor());
    if !low_key.is_finite() || !high_key.is_finite() || low_key <= 0.0 || high_key < low_key {
        return at(text_layout, size);
    }
    let (mut low, mut high) = (low_key as u32, high_key as u32);
    let top = at(text_layout, high as f32 / 64.0);
    if top.fits {
        return top;
    }
    let bottom = at(text_layout, low as f32 / 64.0);
    if !bottom.fits {
        return bottom;
    }
    let mut best = bottom;
    while high - low > 1 {
        let middle = low + (high - low) / 2;
        let laid = at(text_layout, middle as f32 / 64.0);
        if laid.fits {
            low = middle;
            best = laid;
        } else {
            high = middle;
        }
    }
    best
}

fn lay_out_lines<L: TextLayout + ?Sized>(l: &mut L, font: &FontKey, size: f32, text: &str, width: f32, options: &TextBoxOptions) -> TextBoxLayout {
    if !size.is_finite() || size <= 0.0 {
        return TextBoxLayout::default();
    }
    let metrics = l.measure(font, size, "");
    let box_width = if width.is_nan() || width <= 0.0 { 0.0 } else { width };
    let mut limit = options.max_lines.unwrap_or(usize::MAX);
    if let Some(h) = options.max_height {
        let h = if h.is_nan() || h < 0.0 { 0.0 } else { h };
        let first = metrics.ascent + metrics.descent;
        let by_height = if h + WIDTH_TOLERANCE < first {
            0
        } else if metrics.line_height > 0.0 && h.is_finite() {
            1 + ((h - first + WIDTH_TOLERANCE) / metrics.line_height).floor().max(0.0) as usize
        } else {
            usize::MAX
        };
        limit = limit.min(by_height);
    }
    let mut measure = |s: &str| l.measure(font, size, s).width;
    let mut pieces: Vec<Piece> = Vec::new();
    let mut truncated = false;
    let mut hard_start = 0usize;
    'hard: loop {
        let rest = &text[hard_start..];
        let (hard_len, after) = match rest.find('\n') {
            Some(i) => (i, hard_start + i + 1),
            None => (rest.len(), text.len() + 1),
        };
        let mut hard_end = hard_start + hard_len;
        if text[hard_start..hard_end].ends_with('\r') {
            hard_end -= 1;
        }
        for piece in wrap_hard_line(&mut measure, text, hard_start, hard_end, box_width, options.break_anywhere) {
            if pieces.len() >= limit {
                truncated = true;
                break 'hard;
            }
            pieces.push(piece);
        }
        if after > text.len() {
            break;
        }
        hard_start = after;
    }
    if truncated && pieces.is_empty() && text.is_empty() {
        truncated = false;
    }
    let content_width = pieces.iter().map(|p| p.width).fold(0.0, f32::max);
    let room = if box_width.is_finite() { box_width } else { content_width };
    let mut out = TextBoxLayout {
        size,
        width: box_width,
        align: options.align,
        ascent: metrics.ascent,
        descent: metrics.descent,
        line_height: metrics.line_height,
        content_width,
        truncated,
        ..TextBoxLayout::default()
    };
    for (i, p) in pieces.iter().enumerate() {
        let spare = (room - p.width).max(0.0);
        let x = match options.align {
            TextAlign::Left => 0.0,
            TextAlign::Right => spare,
            TextAlign::Center => spare / 2.0,
        };
        let baseline = metrics.ascent + i as f32 * metrics.line_height;
        let first_glyph = out.glyphs.len();
        let line_text = &text[p.start..p.content_end];
        let offset = Vector2::new(x, baseline);
        out.glyphs.extend(l.layout(font, size, line_text).into_iter().map(|g| GlyphQuad { destination: g.destination.offset(offset), ..g }));
        out.lines.push(TextBoxLine { text_start: p.start, text_end: p.content_end, x, baseline, width: p.width, first_glyph, glyph_count: out.glyphs.len() - first_glyph, broken_inside_word: p.broken_inside_word });
    }
    let n = out.lines.len();
    out.height = if n == 0 { 0.0 } else { metrics.ascent + metrics.descent + (n - 1) as f32 * metrics.line_height };
    out.text_end = if truncated { out.lines.last().map_or(0, |l| l.text_end) } else { text.len() };
    let limit_width = box_width + WIDTH_TOLERANCE;
    out.fits = !truncated && out.lines.iter().all(|l| !l.broken_inside_word && l.width <= limit_width);
    out
}

/// Wraps `text[start..end]` (no `\n` in it) into pieces no wider than `width`.
fn wrap_hard_line(measure: &mut dyn FnMut(&str) -> f32, text: &str, start: usize, end: usize, width: f32, break_anywhere: bool) -> Vec<Piece> {
    let line = &text[start..end];
    if line.is_empty() || !width.is_finite() {
        let content_end = trim_end_spaces(text, start, end);
        return vec![Piece { start, content_end, width: measure(&text[start..content_end]), broken_inside_word: false }];
    }
    let boundaries: Vec<usize> = line.char_indices().map(|(i, _)| start + i).skip(1).chain(std::iter::once(end)).collect();
    let ends_space_run = |at: usize| {
        let before = text[..at].chars().next_back();
        let after = text[at..end].chars().next();
        before.is_some_and(is_break_space) && !after.is_some_and(is_break_space)
    };
    let mut pieces = Vec::new();
    let mut from = start;
    while from < end {
        let mut chosen: Option<(usize, usize, f32)> = None;
        for &b in boundaries.iter().filter(|&&b| b > from) {
            if !(b == end || break_anywhere || ends_space_run(b)) {
                continue;
            }
            let content_end = trim_end_spaces(text, from, b);
            let w = measure(&text[from..content_end]);
            if w <= width + WIDTH_TOLERANCE {
                chosen = Some((b, content_end, w));
            } else {
                break;
            }
        }
        let (stop, content_end, w, inside) = match chosen {
            Some((b, content_end, w)) => (b, content_end, w, false),
            None => {
                // The last resort: inside the word, as many characters as fit (at least one).
                let first = boundaries.iter().copied().find(|&b| b > from).unwrap_or(end);
                let mut stop = first;
                let mut best = measure(&text[from..first]);
                for &b in boundaries.iter().filter(|&&b| b > first) {
                    let w = measure(&text[from..b]);
                    if w > width + WIDTH_TOLERANCE {
                        break;
                    }
                    stop = b;
                    best = w;
                }
                (stop, stop, best, stop != end && !break_anywhere)
            }
        };
        let mut next = stop;
        for (offset, c) in text[stop..end].char_indices() {
            if is_break_space(c) {
                next = stop + offset + c.len_utf8();
            } else {
                break;
            }
        }
        pieces.push(Piece { start: from, content_end, width: w, broken_inside_word: inside });
        from = next;
    }
    pieces
}

/// Places a text box's glyphs for drawing: the quads moved to the box's top-left corner (the
/// command's position), and the rotation about that corner. `bounds` is the box (its width, the
/// text's height).
pub fn place_text_box(command: &TextBoxCommand, layout: &TextBoxLayout) -> PlacedText {
    let offset = command.position;
    let glyphs = layout.glyphs.iter().map(|g| GlyphQuad { destination: g.destination.offset(offset), ..*g }).collect();
    let transform = if command.options.rotation != 0.0 {
        Transform2D::rotation_degrees_about(command.options.rotation, command.position)
    } else {
        Transform2D::IDENTITY
    };
    PlacedText { glyphs, transform, bounds: layout.bounds(offset.x, offset.y) }
}

/// A text command's glyphs placed in playfield pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct PlacedText {
    /// The glyphs, their destinations in playfield pixels BEFORE `transform`.
    pub glyphs: Vec<GlyphQuad>,
    /// The rotation about the command's point (identity when it has none).
    pub transform: Transform2D,
    /// The line's bounds in playfield pixels before `transform` (for hit regions and debugging).
    pub bounds: RectangleF,
}

/// Places a text command's glyphs: the alignment moves the line's left end (Left: at x; Center:
/// half the width left of x; Right: the width left of x), and the baseline is put so that the
/// middle of the line (between the ascent and descent) is at the command's y.
pub fn place_text(command: &TextCommand, metrics: &TextMetrics, glyphs: &[GlyphQuad]) -> PlacedText {
    let left = match command.align {
        TextAlign::Left => command.position.x,
        TextAlign::Center => command.position.x - metrics.width / 2.0,
        TextAlign::Right => command.position.x - metrics.width,
    };
    let baseline = command.position.y + (metrics.ascent - metrics.descent) / 2.0;
    let offset = Vector2::new(left, baseline);
    let glyphs = glyphs.iter().map(|g| GlyphQuad { destination: g.destination.offset(offset), ..*g }).collect();
    let transform = if command.rotation != 0.0 {
        Transform2D::rotation_degrees_about(command.rotation, command.position)
    } else {
        Transform2D::IDENTITY
    };
    PlacedText {
        glyphs,
        transform,
        bounds: RectangleF::new(left, baseline - metrics.ascent, metrics.width, metrics.ascent + metrics.descent),
    }
}

/// The test double of [`TextLayout`]: every character advances `advance * size`, the ascent is
/// `0.8 * size` and the descent `0.2 * size`; glyph cells are laid out in a grid of a pretend atlas
/// texture. Characters outside `known_chars` (when given) draw the `.notdef` cell and are reported
/// once each in [`missing_chars`](Self::missing_chars).
#[derive(Clone, Debug)]
pub struct FixedAdvanceTextLayout {
    /// The atlas texture its quads name.
    pub texture: TextureId,
    /// The advance of one character as a share of the size.
    pub advance: f32,
    /// The fonts it pretends to have.
    pub fonts: HashSet<FontKey>,
    /// When `Some`, the only characters with glyphs.
    pub known_chars: Option<HashSet<char>>,
    missing: BTreeSet<char>,
}

impl FixedAdvanceTextLayout {
    /// A double with the given fonts and an advance of 0.6.
    pub fn new<'a>(fonts: impl IntoIterator<Item = &'a str>) -> FixedAdvanceTextLayout {
        FixedAdvanceTextLayout {
            texture: TextureId(u32::MAX),
            advance: 0.6,
            fonts: fonts.into_iter().map(FontKey::new).collect(),
            known_chars: None,
            missing: BTreeSet::new(),
        }
    }

    /// The characters asked for that have no glyph (each listed once).
    pub fn missing_chars(&self) -> Vec<char> {
        self.missing.iter().copied().collect()
    }
}

impl TextLayout for FixedAdvanceTextLayout {
    fn has_font(&self, font: &FontKey) -> bool {
        self.fonts.contains(font)
    }

    fn measure(&mut self, _font: &FontKey, size: f32, text: &str) -> TextMetrics {
        let size = size.max(0.0);
        TextMetrics {
            width: text.chars().count() as f32 * self.advance * size,
            ascent: 0.8 * size,
            descent: 0.2 * size,
            line_height: 1.2 * size,
        }
    }

    fn layout(&mut self, _font: &FontKey, size: f32, text: &str) -> Vec<GlyphQuad> {
        let size = size.max(0.0);
        let advance = self.advance * size;
        let mut quads = Vec::new();
        for (i, c) in text.chars().enumerate() {
            if c == ' ' {
                continue;
            }
            let known = self.known_chars.as_ref().map(|k| k.contains(&c)).unwrap_or(true);
            let cell = if known {
                c as u32 % 256
            } else {
                self.missing.insert(c);
                0
            };
            quads.push(GlyphQuad {
                texture: self.texture,
                source: RectangleF::new((cell % 16) as f32 * 16.0, (cell / 16) as f32 * 16.0, 16.0, 16.0),
                destination: RectangleF::new(i as f32 * advance, -0.8 * size, advance, size),
            });
        }
        quads
    }

    fn layout_box(&mut self, font: &FontKey, size: f32, text: &str, width: f32, options: &TextBoxOptions) -> TextBoxLayout {
        let mut laid = layout_box_by_lines(self, font, size, text, width, options);
        if let Some(known) = &self.known_chars {
            let mut seen = HashSet::new();
            laid.missing = text[..laid.text_end].chars().filter(|c| !c.is_whitespace() && !known.contains(c) && seen.insert(*c)).collect();
        }
        laid
    }
}

#[cfg(test)]
mod tests_box;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::Color;

    fn command(align: TextAlign, rotation: f32) -> TextCommand {
        TextCommand {
            text: "ab c".into(),
            position: Vector2::new(100.0, 50.0),
            font: FontKey::new("ui"),
            size: 10.0,
            color: Color::WHITE,
            align,
            alpha: 1.0,
            rotation,
        }
    }

    #[test]
    fn the_double_measures_and_lays_out() {
        let mut layout = FixedAdvanceTextLayout::new(["ui"]);
        assert!(layout.has_font(&FontKey::new("ui")));
        assert!(!layout.has_font(&FontKey::new("other")));
        let m = layout.measure(&FontKey::new("ui"), 10.0, "ab c");
        assert_eq!(m.width, 24.0);
        assert_eq!(m.line_height, 12.0);
        let quads = layout.layout(&FontKey::new("ui"), 10.0, "ab c");
        assert_eq!(quads.len(), 3, "the space has no quad");
        assert_eq!(quads[2].destination.x, 18.0);
    }

    #[test]
    fn missing_characters_draw_notdef_and_are_listed_once() {
        let mut layout = FixedAdvanceTextLayout::new(["ui"]);
        layout.known_chars = Some(['a'].into_iter().collect());
        let quads = layout.layout(&FontKey::new("ui"), 10.0, "abb");
        assert_eq!(quads[1].source.x, 0.0);
        assert_eq!(quads[1].source.y, 0.0);
        assert_eq!(layout.missing_chars(), vec!['b']);
    }

    #[test]
    fn alignment_and_middle_of_line() {
        let mut layout = FixedAdvanceTextLayout::new(["ui"]);
        let font = FontKey::new("ui");
        let m = layout.measure(&font, 10.0, "ab c");
        let quads = layout.layout(&font, 10.0, "ab c");
        let centred = place_text(&command(TextAlign::Center, 0.0), &m, &quads);
        assert_eq!(centred.bounds, RectangleF::new(88.0, 45.0, 24.0, 10.0));
        assert_eq!(centred.bounds.center(), Vector2::new(100.0, 50.0));
        assert!(centred.transform.is_identity());
        assert_eq!(centred.glyphs[0].destination.x, 88.0);
        assert_eq!(centred.glyphs[0].destination.y, 45.0);
        let left = place_text(&command(TextAlign::Left, 0.0), &m, &quads);
        assert_eq!(left.bounds.x, 100.0);
        let right = place_text(&command(TextAlign::Right, 0.0), &m, &quads);
        assert_eq!(right.bounds.right(), 100.0);
        let rotated = place_text(&command(TextAlign::Center, 90.0), &m, &quads);
        let p = rotated.transform.transform_point(Vector2::new(110.0, 50.0));
        assert!((p.x - 100.0).abs() < 1e-4 && (p.y - 60.0).abs() < 1e-4);
    }
}
