//! [`WebCardFont`]: the composer's font seam ([`CardFont`]) over the WebGpu package's text facility
//! (`codebrix_webgpu::text`, through the engine's re-export), from the font BYTES the game supplies:
//! the paragraph is `layout_paragraph` (or `fit_paragraph` when shrinking), the glyphs' outlines are
//! `glyph_outline` - so the letters written on the card are exactly the glyphs measured, at their
//! exact (unrounded) pen positions.

use codebrix_gameengine::browser::codebrix_webgpu::text::{
    fit_paragraph, glyph_outline, layout_paragraph, Font, LineEnd, OutlineCommand as GpuCommand,
    Paragraph, ParagraphOptions, ShapingOptions, TextAlign,
};

use crate::compose::{
    CardFont, CardGlyph, CardParagraph, CardTextAlign, CardTextLine, CardTextOptions,
    OutlineCommand,
};
use crate::error::{CardsError, CardsResult};

/// One font the game supplied (its .ttf / .otf bytes), as the composer's font.
#[derive(Clone)]
pub struct WebCardFont {
    font: Font,
    shaping: ShapingOptions,
}

impl WebCardFont {
    /// The font from its bytes (refused when they are not a font the text facility reads).
    pub fn from_bytes(bytes: Vec<u8>) -> CardsResult<WebCardFont> {
        let font = Font::from_bytes(bytes).map_err(|e| CardsError::format("font", e))?;
        Ok(WebCardFont {
            font,
            shaping: ShapingOptions::default(),
        })
    }

    /// The same font with other shaping options (kerning, letter spacing).
    pub fn with_shaping(mut self, shaping: ShapingOptions) -> WebCardFont {
        self.shaping = shaping;
        self
    }

    /// The text facility's font (for the game's own use, such as handing it to the engine too).
    pub fn font(&self) -> &Font {
        &self.font
    }

    fn options(&self, options: &CardTextOptions) -> ParagraphOptions {
        ParagraphOptions {
            width: options.width,
            align: match options.align {
                CardTextAlign::Left => TextAlign::Left,
                CardTextAlign::Center => TextAlign::Center,
                CardTextAlign::Right => TextAlign::Right,
            },
            break_anywhere: options.break_anywhere,
            max_lines: options.max_lines,
            max_height: options.max_height,
            shaping: self.shaping.clone(),
        }
    }
}

/// The text facility's paragraph with positions from the box's TOP-LEFT corner.
fn card_paragraph(p: Paragraph) -> CardParagraph {
    let ascent = p.ascent;
    let fits = p.fits();
    let mut missing: Vec<char> = Vec::new();
    for m in &p.missing {
        if !missing.contains(&m.character) {
            missing.push(m.character);
        }
    }
    CardParagraph {
        size: p.size,
        glyphs: p
            .glyphs
            .iter()
            .map(|g| CardGlyph {
                glyph_id: g.glyph_id,
                x: g.x,
                y: ascent + g.y,
                line: g.line,
                is_missing: g.is_missing,
            })
            .collect(),
        lines: p
            .lines
            .iter()
            .map(|l| CardTextLine {
                text_start: l.text_start,
                text_end: l.text_end,
                x: l.x,
                baseline: ascent + l.baseline,
                width: l.width,
                broken_inside_word: l.end == LineEnd::WordBroken,
            })
            .collect(),
        ascent,
        descent: p.descent,
        line_height: p.line_height,
        height: p.height,
        content_width: p.content_width,
        truncated: p.truncated,
        fits,
        text_end: p.text_end,
        missing,
    }
}

impl CardFont for WebCardFont {
    fn units_per_em(&self) -> f32 {
        self.font.units_per_em()
    }

    fn layout(&self, text: &str, size: f32, options: &CardTextOptions) -> CardParagraph {
        card_paragraph(layout_paragraph(
            &self.font,
            text,
            size,
            &self.options(options),
        ))
    }

    fn fit(
        &self,
        text: &str,
        min_size: f32,
        max_size: f32,
        options: &CardTextOptions,
    ) -> CardParagraph {
        card_paragraph(
            fit_paragraph(&self.font, text, min_size, max_size, &self.options(options)).paragraph,
        )
    }

    fn outline(&self, glyph_id: u32) -> Vec<OutlineCommand> {
        glyph_outline(&self.font, glyph_id)
            .commands
            .into_iter()
            .map(|c| match c {
                GpuCommand::MoveTo { x, y } => OutlineCommand::MoveTo(x, y),
                GpuCommand::LineTo { x, y } => OutlineCommand::LineTo(x, y),
                GpuCommand::QuadTo { cx, cy, x, y } => OutlineCommand::QuadTo(cx, cy, x, y),
                GpuCommand::CurveTo {
                    c0x,
                    c0y,
                    c1x,
                    c1y,
                    x,
                    y,
                } => OutlineCommand::CurveTo(c0x, c0y, c1x, c1y, x, y),
                GpuCommand::Close => OutlineCommand::Close,
            })
            .collect()
    }
}
