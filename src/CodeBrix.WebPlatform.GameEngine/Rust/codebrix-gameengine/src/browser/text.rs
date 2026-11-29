//! [`GameFonts`]: the engine's text seam ([`TextLayout`]) over the canvas crate's text facility
//! (`codebrix_webgpu::text`): fonts from BYTES only (never a system font, no fallback font),
//! shaping and measuring, and ONE glyph atlas the renderer keeps as a texture. A character a font
//! lacks is drawn as that font's `.notdef` glyph and reported once (a warning on the console).
//!
//! A line is rasterised at its size times the presentation's scale, CAPPED (see
//! [`crate::browser_support::text_atlas`]: the quads are scaled up above the cap), and the renderer
//! builds each frame with [`crate::browser_support::text_atlas::build_consistent_render_plan`], so
//! no glyph of a cleared atlas is ever drawn.
//!
//! A TEXT BOX ([`TextLayout::layout_box`]) is the canvas crate's paragraph layout at the box's
//! size in playfield pixels; its quads come from the same paragraph at the raster em.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use codebrix_webgpu::text::{fit_paragraph, layout_paragraph, measure_text, AtlasError, Font, GlyphAtlas, GlyphAtlasOptions, LineEnd, Paragraph, ParagraphOptions, ShapingOptions};

use crate::browser_support::text_atlas::{raster_em, AtlasText};
use crate::draw::text::{GlyphQuad, TextBoxLayout, TextBoxLine, TextLayout, TextMetrics, TEXT_TEXTURE_ID_BASE};
use crate::draw::{TextAlign, TextBoxOptions};
use crate::error::EngineError;
use crate::ids::{FontKey, TextureId};
use crate::logging;
use crate::math::RectangleF;

/// The texture id the glyph atlas is drawn from (the text facility's own range).
pub const GLYPH_ATLAS_TEXTURE: TextureId = TextureId(TEXT_TEXTURE_ID_BASE);

/// The most laid-out lines kept between frames before the cache starts again.
const MAX_CACHED_LINES: usize = 4096;

type LineKey = (String, u32, String);

/// A text box's key: the line's key, the width's bits and the options that change the layout.
type BoxKey = (String, u32, String, u32, u8, bool, Option<usize>, Option<u32>, Option<u32>);

fn box_key(font: &FontKey, size: f32, text: &str, width: f32, options: &TextBoxOptions) -> BoxKey {
    let align = match options.align {
        TextAlign::Left => 0,
        TextAlign::Center => 1,
        TextAlign::Right => 2,
    };
    (font.0.clone(), size.to_bits(), text.to_string(), width.to_bits(), align, options.break_anywhere, options.max_lines, options.max_height.map(f32::to_bits), options.shrink_to_fit.map(f32::to_bits))
}

struct FontsState {
    fonts: HashMap<FontKey, Font>,
    atlas: GlyphAtlas,
    raster_scale: f32,
    raster_factor: f32,
    generation: u64,
    shaping: ShapingOptions,
    cleared: bool,
    measures: HashMap<LineKey, TextMetrics>,
    layouts: HashMap<LineKey, Vec<GlyphQuad>>,
    boxes: HashMap<BoxKey, TextBoxLayout>,
}

/// The game's fonts and the glyph atlas: a SHARED handle (clones are the same fonts), given to
/// the game by [`super::GameHost::fonts`] and used by the renderer as the engine's
/// [`TextLayout`].
#[derive(Clone)]
pub struct GameFonts {
    inner: Rc<RefCell<FontsState>>,
}

impl Default for GameFonts {
    fn default() -> Self {
        GameFonts::new(GlyphAtlasOptions::default())
    }
}

impl GameFonts {
    /// No fonts yet, an atlas with these options (its pixel format is always the straight-alpha
    /// RGBA form the sprite batch blends).
    pub fn new(options: GlyphAtlasOptions) -> GameFonts {
        let options = GlyphAtlasOptions { format: codebrix_webgpu::text::AtlasPixelFormat::Rgba8, ..options };
        GameFonts {
            inner: Rc::new(RefCell::new(FontsState {
                fonts: HashMap::new(),
                atlas: GlyphAtlas::new(options),
                raster_scale: 1.0,
                raster_factor: 1.0,
                generation: 0,
                shaping: ShapingOptions::default(),
                cleared: false,
                measures: HashMap::new(),
                layouts: HashMap::new(),
                boxes: HashMap::new(),
            })),
        }
    }

    /// Adds (or replaces) a font under a key, from the bytes of a .ttf / .otf file the game
    /// fetched or packed into the frontend. Text commands name it by that key.
    pub fn add_font(&self, key: &str, bytes: Vec<u8>) -> Result<(), EngineError> {
        let font = Font::from_bytes(bytes).map_err(|e| EngineError::format("font", format!("\"{key}\": {e}")))?;
        let mut s = self.inner.borrow_mut();
        s.fonts.insert(FontKey::new(key), font);
        s.measures.clear();
        s.layouts.clear();
        s.boxes.clear();
        Ok(())
    }

    /// Whether a font of this key was added.
    pub fn contains(&self, key: &str) -> bool {
        self.inner.borrow().fonts.contains_key(&FontKey::new(key))
    }

    /// The shaping options every line is laid out with (kerning on, no letter spacing).
    pub fn set_shaping(&self, options: ShapingOptions) {
        let mut s = self.inner.borrow_mut();
        s.shaping = options;
        s.measures.clear();
        s.layouts.clear();
        s.boxes.clear();
    }

    /// How many device pixels one playfield pixel covers this frame: text is laid out at its
    /// size times this, so it stays crisp when the playfield is scaled up (the renderer sets it).
    pub fn set_raster_scale(&self, scale: f32) {
        let scale = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
        let mut s = self.inner.borrow_mut();
        if (s.raster_scale - scale).abs() > 1e-4 {
            s.raster_scale = scale;
            s.layouts.clear();
            s.boxes.clear();
        }
    }

    /// Whether the atlas filled up and was cleared since the last call (the renderer then lays
    /// the frame out again, so no quad of the old atlas is drawn).
    pub fn take_cleared(&self) -> bool {
        std::mem::take(&mut self.inner.borrow_mut().cleared)
    }

    /// Runs `f` with the glyph atlas (the renderer uploads its pixels).
    pub fn with_atlas<R>(&self, f: impl FnOnce(&mut GlyphAtlas) -> R) -> R {
        f(&mut self.inner.borrow_mut().atlas)
    }
}

impl FontsState {
    fn trim_caches(&mut self) {
        if self.layouts.len() > MAX_CACHED_LINES {
            self.layouts.clear();
        }
        if self.boxes.len() > MAX_CACHED_LINES {
            self.boxes.clear();
        }
        if self.measures.len() > MAX_CACHED_LINES {
            self.measures.clear();
        }
    }
}

impl TextLayout for GameFonts {
    fn has_font(&self, font: &FontKey) -> bool {
        self.inner.borrow().fonts.contains_key(font)
    }

    fn measure(&mut self, font: &FontKey, size: f32, text: &str) -> TextMetrics {
        let mut s = self.inner.borrow_mut();
        let key = (font.0.clone(), size.to_bits(), text.to_string());
        if let Some(m) = s.measures.get(&key) {
            return *m;
        }
        let Some(f) = s.fonts.get(font) else { return TextMetrics::default() };
        let m = measure_text(f, text, size, &s.shaping);
        let metrics = TextMetrics { width: m.width, ascent: m.ascent, descent: m.descent, line_height: m.line_height };
        s.trim_caches();
        s.measures.insert(key, metrics);
        metrics
    }

    fn layout(&mut self, font: &FontKey, size: f32, text: &str) -> Vec<GlyphQuad> {
        let mut s = self.inner.borrow_mut();
        let key = (font.0.clone(), size.to_bits(), text.to_string());
        if let Some(q) = s.layouts.get(&key) {
            return q.clone();
        }
        let Some(f) = s.fonts.get(font).cloned() else { return Vec::new() };
        // Rasterised at its size on the device, capped; the quads are scaled back to playfield
        // pixels (up, above the cap).
        let em = raster_em(size, s.raster_scale, s.raster_factor);
        let scale = em / size;
        let shaping = s.shaping.clone();
        let laid = match s.atlas.layout_text(&f, text, em, &shaping) {
            Err(AtlasError::Full { .. }) => {
                // Full: start the atlas again (every cached line names old places) and retry once;
                // the renderer sees the new generation and lays the frame out again.
                s.atlas.clear();
                s.layouts.clear();
                s.boxes.clear();
                s.cleared = true;
                s.generation += 1;
                s.atlas.layout_text(&f, text, em, &shaping)
            }
            other => other,
        };
        let quads = match laid {
            Ok(q) => q,
            Err(e) => {
                logging::warn_once(&format!("text-layout-{}", font.0), &format!("text in \"{}\" at size {size} could not be laid out: {e}", font.0));
                return Vec::new();
            }
        };
        for m in &quads.missing {
            logging::warn_once(&format!("glyph-missing-{}-{}", font.0, m.character as u32), &format!("the font \"{}\" has no glyph for U+{:04X} ('{}'): its .notdef glyph is drawn", font.0, m.character as u32, m.character));
        }
        let out: Vec<GlyphQuad> = quads
            .quads
            .iter()
            .map(|q| GlyphQuad {
                texture: GLYPH_ATLAS_TEXTURE,
                source: RectangleF::new(q.source.x as f32, q.source.y as f32, q.source.width as f32, q.source.height as f32),
                destination: RectangleF::new(q.x / scale, q.y / scale, q.width / scale, q.height / scale),
            })
            .collect();
        s.trim_caches();
        s.layouts.insert(key, out.clone());
        out
    }

    /// The canvas crate's paragraph layout ([`layout_paragraph`], or [`fit_paragraph`] when
    /// shrinking to fit) at the box's size in playfield pixels - the lines, the places and the
    /// height the game measures are those - and its glyph quads from the same paragraph through
    /// the atlas ([`GlyphAtlas::paragraph_quads`]), rasterised at the capped device size and
    /// scaled back, as a line's are.
    fn layout_box(&mut self, font: &FontKey, size: f32, text: &str, width: f32, options: &TextBoxOptions) -> TextBoxLayout {
        let key = box_key(font, size, text, width, options);
        if let Some(b) = self.inner.borrow().boxes.get(&key) {
            return b.clone();
        }
        let mut s = self.inner.borrow_mut();
        let Some(f) = s.fonts.get(font).cloned() else { return TextBoxLayout::default() };
        if !size.is_finite() || size <= 0.0 {
            return TextBoxLayout::default();
        }
        let paragraph_options = ParagraphOptions {
            width: if width.is_finite() { width } else { f32::INFINITY },
            align: match options.align {
                TextAlign::Left => codebrix_webgpu::text::TextAlign::Left,
                TextAlign::Center => codebrix_webgpu::text::TextAlign::Center,
                TextAlign::Right => codebrix_webgpu::text::TextAlign::Right,
            },
            break_anywhere: options.break_anywhere,
            max_lines: options.max_lines,
            max_height: options.max_height,
            shaping: s.shaping.clone(),
        };
        let paragraph = match options.shrink_to_fit {
            Some(min) => fit_paragraph(&f, text, min.min(size), size, &paragraph_options).paragraph,
            None => layout_paragraph(&f, text, size, &paragraph_options),
        };
        if paragraph.size <= 0.0 {
            return TextBoxLayout::default();
        }
        // The same paragraph at the raster em: every place times em / size (exact), so the quads
        // describe the lines measured.
        let em = raster_em(paragraph.size, s.raster_scale, s.raster_factor);
        let k = em / paragraph.size;
        let raster = scaled_paragraph(&paragraph, k);
        let quads = match s.atlas.paragraph_quads(&f, &raster) {
            Err(AtlasError::Full { .. }) => {
                s.atlas.clear();
                s.layouts.clear();
                s.boxes.clear();
                s.cleared = true;
                s.generation += 1;
                s.atlas.paragraph_quads(&f, &raster)
            }
            other => other,
        };
        let quads = match quads {
            Ok(q) => q,
            Err(e) => {
                logging::warn_once(&format!("text-layout-{}", font.0), &format!("text in \"{}\" at size {size} could not be laid out: {e}", font.0));
                return TextBoxLayout::default();
            }
        };
        for m in &paragraph.missing {
            logging::warn_once(&format!("glyph-missing-{}-{}", font.0, m.character as u32), &format!("the font \"{}\" has no glyph for U+{:04X} ('{}'): its .notdef glyph is drawn", font.0, m.character as u32, m.character));
        }
        let ascent = paragraph.ascent;
        let glyphs: Vec<GlyphQuad> = quads
            .quads
            .iter()
            .map(|q| GlyphQuad {
                texture: GLYPH_ATLAS_TEXTURE,
                source: RectangleF::new(q.source.x as f32, q.source.y as f32, q.source.width as f32, q.source.height as f32),
                destination: RectangleF::new(q.x / k, q.y / k + ascent, q.width / k, q.height / k),
            })
            .collect();
        let lines = paragraph
            .lines
            .iter()
            .zip(quads.lines.iter())
            .map(|(l, q)| TextBoxLine {
                text_start: l.text_start,
                text_end: l.text_end,
                x: l.x,
                baseline: ascent + l.baseline,
                width: l.width,
                first_glyph: q.first_quad,
                glyph_count: q.quad_count,
                broken_inside_word: l.end == LineEnd::WordBroken,
            })
            .collect();
        let mut seen = std::collections::HashSet::new();
        let laid = TextBoxLayout {
            size: paragraph.size,
            width: paragraph.box_width,
            align: options.align,
            glyphs,
            lines,
            ascent,
            descent: paragraph.descent,
            line_height: paragraph.line_height,
            height: paragraph.height,
            content_width: paragraph.content_width,
            truncated: paragraph.truncated,
            fits: paragraph.fits(),
            text_end: paragraph.text_end,
            missing: paragraph.missing.iter().map(|m| m.character).filter(|c| seen.insert(*c)).collect(),
        };
        s.trim_caches();
        s.boxes.insert(key, laid.clone());
        laid
    }
}

/// A paragraph with every size and place multiplied by `k` (the raster em over the layout size).
fn scaled_paragraph(p: &Paragraph, k: f32) -> Paragraph {
    let mut r = p.clone();
    r.size *= k;
    r.box_width *= k;
    r.content_width *= k;
    r.height *= k;
    r.ascent *= k;
    r.descent *= k;
    r.line_height *= k;
    for g in &mut r.glyphs {
        g.x *= k;
        g.y *= k;
        g.advance *= k;
    }
    for l in &mut r.lines {
        l.width *= k;
        l.x *= k;
        l.baseline *= k;
    }
    r
}

impl AtlasText for GameFonts {
    fn atlas_generation(&self) -> u64 {
        self.inner.borrow().generation
    }

    fn raster_factor(&self) -> f32 {
        self.inner.borrow().raster_factor
    }

    fn set_raster_factor(&mut self, factor: f32) {
        let mut s = self.inner.borrow_mut();
        if (s.raster_factor - factor).abs() > 1e-6 {
            s.raster_factor = factor;
            s.layouts.clear();
            s.boxes.clear();
        }
    }
}
