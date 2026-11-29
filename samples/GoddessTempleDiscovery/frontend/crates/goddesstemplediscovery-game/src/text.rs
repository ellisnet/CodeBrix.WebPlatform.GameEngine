//! Text set as vector outlines (the desktop game's `VectorText`): the glyphs of a font turned into SVG path data, so
//! that a card face carries its lettering without a font. On the desktop the glyph outlines come from SkiaSharp; here
//! they come from a [`GlyphSource`] - in the browser the WebGpu package's text facility over the font's bytes
//! (`codebrix_webgpu::text`), in the host tests a stand-in - so the composer is the same code either way.
//!
//! The measuring rule is the desktop's: each character's glyph is looked up in the font's character map and the
//! line's width is the sum of the glyphs' advances (no shaping, no kerning, no hinting), and a character the font
//! lacks is set in the fallback face when there is one.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// One drawing command of a glyph outline, in FONT UNITS with y UP (the font's own coordinates).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OutlineCommand {
    /// Starts a contour.
    MoveTo(f32, f32),
    /// A straight line to the point.
    LineTo(f32, f32),
    /// A quadratic curve: the control point, then the end point.
    QuadTo(f32, f32, f32, f32),
    /// A cubic curve: two control points, then the end point.
    CurveTo(f32, f32, f32, f32, f32, f32),
    /// Closes the contour.
    Close,
}

/// Where glyphs come from: one font face's character map, advances and outlines.
pub trait GlyphSource {
    /// The font's units per em.
    fn units_per_em(&self) -> f32;

    /// The glyph of a character, or `None` when the font has none (glyph 0, `.notdef`, counts as none).
    fn glyph(&self, character: char) -> Option<u32>;

    /// The advance of a glyph, in font units (glyph 0 is the font's `.notdef`).
    fn advance(&self, glyph: u32) -> f32;

    /// The outline of a glyph, in font units with y up.
    fn outline(&self, glyph: u32) -> Vec<OutlineCommand>;
}

/// Lines of text as SVG path data over one face, with an optional fallback face for characters it lacks.
#[derive(Clone)]
pub struct VectorText {
    face: Rc<dyn GlyphSource>,
    fallback: Option<Box<VectorText>>,
    outlines: Rc<RefCell<HashMap<u32, Rc<Vec<OutlineCommand>>>>>,
}

impl std::fmt::Debug for VectorText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VectorText").field("units_per_em", &self.face.units_per_em()).field("fallback", &self.fallback.is_some()).finish()
    }
}

impl VectorText {
    /// Vector text over a face.
    pub fn new(face: Rc<dyn GlyphSource>) -> VectorText {
        VectorText { face, fallback: None, outlines: Rc::new(RefCell::new(HashMap::new())) }
    }

    /// Vector text over a face, with a face for characters it lacks (the modifier letters in "ᵈ𒈹").
    pub fn with_fallback(face: Rc<dyn GlyphSource>, fallback: VectorText) -> VectorText {
        VectorText { face, fallback: Some(Box::new(fallback)), outlines: Rc::new(RefCell::new(HashMap::new())) }
    }

    fn has_glyph(&self, c: char) -> bool {
        self.face.glyph(c).is_some_and(|g| g != 0)
    }

    fn scale(&self, size: f32) -> f32 {
        size / self.face.units_per_em().max(1.0)
    }

    /// The runs of text set in one face (the fallback takes characters this face lacks); one character per run when
    /// the text is tracked, so the extra space falls between every pair.
    fn runs<'a>(&'a self, text: &str, per_char: bool) -> Vec<(String, &'a VectorText)> {
        let mut runs: Vec<(String, &VectorText)> = Vec::new();
        let mut run = String::new();
        let mut run_face: Option<&VectorText> = None;
        for c in text.chars() {
            let face: &VectorText = if c.is_whitespace() || self.has_glyph(c) || self.fallback.is_none() {
                self
            } else {
                self.fallback.as_deref().unwrap_or(self)
            };
            if !run.is_empty() && (per_char || !run_face.is_some_and(|f| std::ptr::eq(f, face))) {
                runs.push((std::mem::take(&mut run), run_face.unwrap_or(self)));
            }
            run_face = Some(face);
            run.push(c);
        }
        if !run.is_empty() {
            runs.push((run, run_face.unwrap_or(self)));
        }
        runs
    }

    /// The width of a run set in THIS face (no fallback): the sum of its glyphs' advances.
    fn run_width(&self, run: &str, size: f32) -> f32 {
        let k = self.scale(size);
        run.chars().map(|c| self.face.advance(self.face.glyph(c).unwrap_or(0)) * k).sum()
    }

    /// The advance width of a line of text; `tracking` is extra space after every character, in 1/1000 em.
    pub fn measure(&self, text: &str, size: f32, tracking: f32) -> f32 {
        self.runs(text, tracking != 0.0)
            .iter()
            .map(|(run, face)| face.run_width(run, size) + if tracking == 0.0 { 0.0 } else { tracking * size / 1000.0 })
            .sum()
    }

    fn glyph_outline(&self, glyph: u32) -> Rc<Vec<OutlineCommand>> {
        if let Some(o) = self.outlines.borrow().get(&glyph) {
            return o.clone();
        }
        let o = Rc::new(self.face.outline(glyph));
        self.outlines.borrow_mut().insert(glyph, o.clone());
        o
    }

    /// The SVG path data of one line of text whose left edge is `x` and whose baseline is `baseline` (empty for empty
    /// text). Numbers keep one decimal (the desktop trims Skia's output the same way).
    pub fn path_data(&self, text: &str, size: f32, x: f32, baseline: f32, tracking: f32) -> String {
        if text.is_empty() {
            return String::new();
        }
        let mut data = String::new();
        let mut pen = x;
        for (run, face) in self.runs(text, tracking != 0.0) {
            let k = face.scale(size);
            for c in run.chars() {
                let glyph = face.face.glyph(c).unwrap_or(0);
                let outline = face.glyph_outline(glyph);
                let px = |gx: f32| pen + gx * k;
                let py = |gy: f32| baseline - gy * k;
                for command in outline.iter() {
                    match *command {
                        OutlineCommand::MoveTo(a, b) => push_command(&mut data, 'M', &[px(a), py(b)]),
                        OutlineCommand::LineTo(a, b) => push_command(&mut data, 'L', &[px(a), py(b)]),
                        OutlineCommand::QuadTo(a, b, c2, d) => push_command(&mut data, 'Q', &[px(a), py(b), px(c2), py(d)]),
                        OutlineCommand::CurveTo(a, b, c2, d, e, f) => push_command(&mut data, 'C', &[px(a), py(b), px(c2), py(d), px(e), py(f)]),
                        OutlineCommand::Close => data.push('Z'),
                    }
                }
                pen += face.face.advance(glyph) * k;
            }
            if tracking != 0.0 {
                pen += tracking * size / 1000.0;
            }
        }
        data
    }

    /// The path data of a line centred on `centre_x`.
    pub fn centred_path_data(&self, text: &str, size: f32, centre_x: f32, baseline: f32, tracking: f32) -> String {
        self.path_data(text, size, centre_x - self.measure(text, size, tracking) / 2.0, baseline, tracking)
    }

    /// Breaks text into lines no wider than `width`, word by word (a word wider than the line stands alone).
    pub fn wrap(&self, text: &str, size: f32, width: f32) -> Vec<String> {
        let mut lines = Vec::new();
        let mut line = String::new();
        for word in text.split_whitespace() {
            let candidate = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if !line.is_empty() && self.measure(&candidate, size, 0.0) > width {
                lines.push(std::mem::replace(&mut line, word.to_string()));
            } else {
                line = candidate;
            }
        }
        if !line.is_empty() {
            lines.push(line);
        }
        lines
    }

    /// Whether this face (not counting the fallback) has a glyph for every character of the text but spaces.
    pub fn covers(&self, text: &str) -> bool {
        text.chars().all(|c| c.is_whitespace() || self.has_glyph(c))
    }
}

/// Writes one path command with its numbers (one decimal kept, a trailing ".0" dropped; Skia's own form,
/// "M10 20L30 40", with no space after the letter).
fn push_command(data: &mut String, letter: char, numbers: &[f32]) {
    data.push(letter);
    for (i, n) in numbers.iter().enumerate() {
        if i > 0 {
            data.push(' ');
        }
        data.push_str(&number(*n));
    }
}

/// A number as path data writes it: at most one decimal, cut (not rounded) as the desktop's trimming does, and no
/// ".0".
pub fn number(value: f32) -> String {
    let value = if value.is_finite() { value } else { 0.0 };
    let text = format!("{value}");
    let cut = match text.find('.') {
        Some(dot) if text.len() > dot + 2 => text[..dot + 2].to_string(),
        _ => text,
    };
    match cut.strip_suffix(".0") {
        Some(whole) => whole.to_string(),
        None => cut,
    }
}

#[cfg(test)]
pub(crate) mod testing {
    //! A stand-in glyph source for the host tests: every letter a box of 600 units on a 1000-unit em, a space 250
    //! units wide with no outline, and only the characters it is told it has.
    use super::*;

    /// A box font.
    pub(crate) struct BoxFont {
        /// The characters it has (None: every character but those in `missing`).
        pub(crate) only: Option<String>,
        /// Characters it lacks.
        pub(crate) missing: String,
        /// The advance of every glyph.
        pub(crate) advance: f32,
    }

    impl BoxFont {
        pub(crate) fn latin() -> Rc<dyn GlyphSource> {
            Rc::new(BoxFont { only: None, missing: "𒀭𒈹𒀀𒁀𒂗𒆠ᵈ".to_string(), advance: 600.0 })
        }
        pub(crate) fn cuneiform() -> Rc<dyn GlyphSource> {
            Rc::new(BoxFont { only: Some("𒀭𒈹𒀀𒁀𒂗𒆠".to_string()), missing: String::new(), advance: 900.0 })
        }
    }

    impl GlyphSource for BoxFont {
        fn units_per_em(&self) -> f32 {
            1000.0
        }
        fn glyph(&self, c: char) -> Option<u32> {
            if self.missing.contains(c) || self.only.as_ref().is_some_and(|o| !o.contains(c)) {
                return None;
            }
            Some(c as u32 + 1)
        }
        fn advance(&self, glyph: u32) -> f32 {
            if glyph == ' ' as u32 + 1 {
                250.0
            } else {
                self.advance
            }
        }
        fn outline(&self, glyph: u32) -> Vec<OutlineCommand> {
            if glyph == ' ' as u32 + 1 {
                return Vec::new();
            }
            vec![
                OutlineCommand::MoveTo(50.0, 0.0),
                OutlineCommand::LineTo(550.0, 0.0),
                OutlineCommand::QuadTo(560.0, 350.0, 550.0, 700.0),
                OutlineCommand::LineTo(50.0, 700.0),
                OutlineCommand::Close,
            ]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testing::BoxFont;
    use super::*;

    #[test]
    fn a_line_is_measured_by_its_glyph_advances() {
        let text = VectorText::new(BoxFont::latin());

        assert_eq!(text.measure("AB C", 10.0, 0.0), 6.0 + 6.0 + 2.5 + 6.0);
        assert_eq!(text.measure("AB", 10.0, 100.0), 6.0 + 1.0 + 6.0 + 1.0);
    }

    #[test]
    fn path_data_is_one_contour_per_letter_with_one_decimal() {
        let text = VectorText::new(BoxFont::latin());

        let data = text.path_data("AB", 10.0, 1.25, 20.0, 0.0);

        assert_eq!(data, "M1.7 20L6.7 20Q6.8 16.5 6.7 13L1.7 13ZM7.7 20L12.7 20Q12.8 16.5 12.7 13L7.7 13Z");
    }

    #[test]
    fn a_character_the_face_lacks_is_set_in_the_fallback() {
        let fallback = VectorText::new(BoxFont::latin());
        let text = VectorText::with_fallback(BoxFont::cuneiform(), fallback);

        assert!(!text.covers("𒀭a"));
        assert_eq!(text.measure("𒀭a", 10.0, 0.0), 9.0 + 6.0);
    }

    #[test]
    fn wrapping_keeps_each_line_within_the_width() {
        let text = VectorText::new(BoxFont::latin());

        let lines = text.wrap("aa bb cc dd", 10.0, 30.0);

        assert_eq!(lines, vec!["aa bb", "cc dd"]);
        assert!(lines.iter().all(|l| text.measure(l, 10.0, 0.0) <= 30.0));
    }

    #[test]
    fn numbers_keep_one_decimal_cut_and_drop_a_trailing_zero() {
        assert_eq!(number(12.0), "12");
        assert_eq!(number(12.06), "12");
        assert_eq!(number(12.36), "12.3");
        assert_eq!(number(-3.99), "-3.9");
    }
}
