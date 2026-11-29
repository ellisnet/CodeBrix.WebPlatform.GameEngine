//! LOADING: everything the game needs before its title shows, with the progress the loading pane draws.
//!
//! 1. The game source's list of files (THE CUNEIFORM SWITCH: the Noto Sans Cuneiform font is used only when the list
//!    holds it), Merriweather's three faces (handed to the engine for the HUD's text, and read as glyph sources for
//!    the card faces' vector text), and every art picture (the faces inline them; the gallery reads their headers).
//! 2. The CardsAndDice catalog, the card back and the dice, and the table's sounds.
//! 3. THE CARD FACES: every face composed as SVG (every letter a vector path) a few at a time within a budget per
//!    animation frame, as the desktop registers them a few per step while its progress bar fills, and handed to the
//!    artwork store, which reads each document once; then the Deco pieces of the HUD, cropped to their drawn part.
//!
//! Nothing here fetches but through the generated file-source client (`files`).

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use codebrix_gameengine::browser::codebrix_webgpu::text::{self as gputext, Font, OutlineCommand as GpuCommand};
use codebrix_gameengine_cardsanddice::browser::{load_table_sounds, CardsArtwork};
use codebrix_gameengine_cardsanddice::AssetCatalog;
use dioxus::prelude::*;
use goddesstemplediscovery_game::composer::{all_face_jobs, CardFaceComposer, MAX_BYTES};
use goddesstemplediscovery_game::hud::{Face, TextMeasure, DECO_PIECES, SLOT_PLATE_WITHOUT_LABEL};
use goddesstemplediscovery_game::svg::{header_lines, Picture};
use goddesstemplediscovery_game::text::{GlyphSource, OutlineCommand, VectorText};

use crate::files;
use crate::web;

/// One font face as a glyph source (the WebGpu package's text facility over the font's bytes).
struct WebFont(Font);

impl GlyphSource for WebFont {
    fn units_per_em(&self) -> f32 {
        self.0.units_per_em()
    }
    fn glyph(&self, c: char) -> Option<u32> {
        self.0.glyph_for_char(c).filter(|g| *g != 0)
    }
    fn advance(&self, glyph: u32) -> f32 {
        let upem = self.0.units_per_em();
        self.0.glyph_advance(glyph, upem)
    }
    fn outline(&self, glyph: u32) -> Vec<OutlineCommand> {
        gputext::glyph_outline(&self.0, glyph)
            .commands
            .into_iter()
            .map(|c| match c {
                GpuCommand::MoveTo { x, y } => OutlineCommand::MoveTo(x, y),
                GpuCommand::LineTo { x, y } => OutlineCommand::LineTo(x, y),
                GpuCommand::QuadTo { cx, cy, x, y } => OutlineCommand::QuadTo(cx, cy, x, y),
                GpuCommand::CurveTo { c0x, c0y, c1x, c1y, x, y } => OutlineCommand::CurveTo(c0x, c0y, c1x, c1y, x, y),
                GpuCommand::Close => OutlineCommand::Close,
            })
            .collect()
    }
}

/// The game's fonts as vector text.
#[derive(Clone)]
pub struct Fonts {
    /// Merriweather Regular.
    pub regular: VectorText,
    /// Merriweather Bold.
    pub bold: VectorText,
    /// Merriweather Italic.
    pub italic: VectorText,
    /// Noto Sans Cuneiform with Regular as its fallback, when the backend has the font.
    pub cuneiform: Option<VectorText>,
}

impl TextMeasure for Fonts {
    fn width(&self, face: Face, text: &str, size: f32) -> f32 {
        match face {
            Face::Regular => self.regular.measure(text, size, 0.0),
            Face::Bold => self.bold.measure(text, size, 0.0),
            Face::Italic => self.italic.measure(text, size, 0.0),
        }
    }
}

/// One art picture.
#[derive(Debug, Clone, PartialEq)]
pub struct ArtFile {
    /// Its key (the file name without the folder and `.svg`).
    pub key: String,
    /// Its file name in the game's source.
    pub file: String,
    /// Its gallery category (the folder, with the `plan-` and `icon-` pictures set apart).
    pub category: String,
    /// The SVG text.
    pub svg: String,
    /// The header's Title (the key when there is none).
    pub title: String,
    /// The header's Subject.
    pub subject: String,
    /// The header's "Sources consulted".
    pub sources: String,
}

/// The gallery's categories, in order.
pub const CATEGORIES: [&str; 10] = ["buildings", "plans", "objects", "symbols", "icons", "deities", "scenes", "plates", "chrome", "deco"];

/// The chrome pictures the panes show, cropped to their drawn part.
pub const CHROME: [&str; 11] = [
    "deco-sunburst-half",
    "deco-corner-bracket",
    "deco-chevron-band",
    "deco-divider-rule",
    "deco-wordmark-goddess-temple-discovery",
    "title-ziggurat-at-dawn",
    "deco-masthead-warka-herald",
    "deco-extra-badge",
    "deco-wordmark-notice",
    "deco-wordmark-learned-society",
    "deco-wordmark-final-edition",
];

/// The artwork-store key of a HUD piece.
pub fn hud_key(key: &str) -> String {
    format!("hud/{key}")
}

/// What was loaded.
pub struct Assets {
    /// Every art picture, by key.
    pub art: BTreeMap<String, ArtFile>,
    /// The gallery's order: by category, then key.
    pub gallery: Vec<String>,
    /// The cropped chrome pictures' blob addresses, by key (and the team emblems').
    pub chrome: HashMap<String, String>,
    /// The fonts.
    pub fonts: Fonts,
    /// Whether the Noto Sans Cuneiform font is among the backend's files.
    pub has_cuneiform: bool,
    /// The composed faces: key and size in bytes.
    pub faces: Vec<(String, usize)>,
    /// Faces over the size limit, and faces the SVG reader reported problems for.
    pub face_problems: Vec<String>,
    /// The drawn size of every HUD piece, by its plain key.
    pub deco_sizes: HashMap<String, (f32, f32)>,
    /// The Merriweather bytes (for the engine's fonts).
    pub catalog: Rc<AssetCatalog>,
    /// When the faces were composed and read (performance.now() milliseconds from the page's start).
    pub faces_ms: f64,
    /// When loading began and ended.
    pub started_ms: f64,
    /// When loading ended.
    pub finished_ms: f64,
}

impl Assets {
    /// The address of an art picture's file.
    pub fn art_url(&self, key: &str) -> Option<String> {
        self.art.get(key).map(|a| files::game_url(&a.file))
    }

    /// The gallery's pictures of a category ("everything" for all).
    pub fn gallery_of(&self, category: &str) -> Vec<&ArtFile> {
        self.gallery.iter().filter_map(|k| self.art.get(k)).filter(|a| category == "everything" || a.category == category).collect()
    }
}

/// How far loading got (the loading pane's bar).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LoadProgress {
    /// 0 to 1.
    pub fraction: f64,
    /// What is happening.
    pub line: String,
    /// The error that stopped it.
    pub error: Option<String>,
}

fn category_of(key: &str, file: &str) -> String {
    if key.starts_with("plan-") {
        return "plans".to_string();
    }
    if key.starts_with("icon-") {
        return "icons".to_string();
    }
    file.split('/').nth(1).unwrap_or("").to_string()
}

async fn font(name: &str) -> Result<(Vec<u8>, Rc<dyn GlyphSource>), String> {
    let bytes = files::game_bytes(name).await?;
    let f = Font::from_bytes(bytes.clone()).map_err(|e| format!("{name}: {e}"))?;
    Ok((bytes, Rc::new(WebFont(f))))
}

/// The slot plate's art without its limestone label plate (the desktop removes `<g id="label-plate">..</g>`).
fn without_label_plate(svg: &str) -> String {
    let start_tag = "<g id=\"label-plate\">";
    match svg.find(start_tag) {
        Some(start) => match svg[start..].find("</g>") {
            Some(end) => format!("{}{}", &svg[..start], &svg[start + end + 4..]),
            None => svg.to_string(),
        },
        None => svg.to_string(),
    }
}

/// Reads a document into the store under a scratch key and gives its drawn bounds; then the cropped document.
fn cropped(artwork: &CardsArtwork, key: &str, svg: &str) -> Result<(String, f32, f32), String> {
    let scratch = format!("crop-scratch/{key}");
    artwork.add_svg(&scratch, svg.as_bytes()).map_err(|e| format!("{key}: {e}"))?;
    let document = artwork.document(&scratch).ok_or_else(|| format!("{key}: not read"))?;
    let picture = Picture::parse(svg)?;
    let (x, y, w, h) = match document.drawn_bounds() {
        Some(b) if b.width > 0.0 && b.height > 0.0 => (b.x as f64, b.y as f64, b.width as f64, b.height as f64),
        _ => (picture.min_x, picture.min_y, picture.width, picture.height),
    };
    Ok((picture.cropped(x, y, w, h), w as f32, h as f32))
}

/// Loads everything, reporting progress; the page's engine gets the fonts, the artwork store the documents.
pub async fn load(host: codebrix_gameengine::browser::GameHost, artwork: CardsArtwork, mut progress: Signal<LoadProgress>) -> Result<Rc<Assets>, String> {
    let started_ms = web::now_ms();
    let mut set = move |fraction: f64, line: &str| progress.set(LoadProgress { fraction, line: line.to_string(), error: None });
    set(0.01, "Reading the list of the game's files…");
    let list = files::game_list().await?;
    let has_cuneiform = list.iter().any(|f| f.name == files::CUNEIFORM_FONT);

    set(0.03, "Reading the fonts…");
    let (regular_bytes, regular) = font(files::MERRIWEATHER_REGULAR).await?;
    let (bold_bytes, bold) = font(files::MERRIWEATHER_BOLD).await?;
    let (italic_bytes, italic) = font(files::MERRIWEATHER_ITALIC).await?;
    let fonts_api = host.fonts();
    for (face, bytes) in [(Face::Regular, regular_bytes), (Face::Bold, bold_bytes), (Face::Italic, italic_bytes)] {
        fonts_api.add_font(face.key(), bytes).map_err(|e| e.to_string())?;
    }
    let cuneiform = if has_cuneiform {
        let (_, c) = font(files::CUNEIFORM_FONT).await?;
        Some(VectorText::with_fallback(c, VectorText::new(regular.clone())))
    } else {
        None
    };
    let fonts = Fonts { regular: VectorText::new(regular), bold: VectorText::new(bold), italic: VectorText::new(italic), cuneiform };

    // Every art picture, a few fetches at a time.
    let art_files: Vec<String> = list.iter().map(|f| f.name.clone()).filter(|n| n.starts_with("art/") && n.ends_with(".svg")).collect();
    let fetched: Rc<RefCell<BTreeMap<String, String>>> = Rc::new(RefCell::new(BTreeMap::new()));
    let failed: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let lanes = 6usize;
    let total = art_files.len();
    for lane in 0..lanes {
        let mine: Vec<String> = art_files.iter().skip(lane).step_by(lanes).cloned().collect();
        let (fetched, failed) = (fetched.clone(), failed.clone());
        spawn(async move {
            for name in mine {
                match files::game_text(&name).await {
                    Ok(t) => {
                        fetched.borrow_mut().insert(name, t);
                    }
                    Err(e) => failed.borrow_mut().push(e),
                }
            }
        });
    }
    loop {
        let done = fetched.borrow().len() + failed.borrow().len();
        set(0.05 + 0.25 * done as f64 / total.max(1) as f64, &format!("Fetching the art… {done} of {total}"));
        if done >= total {
            break;
        }
        web::next_frame().await;
    }
    if let Some(e) = failed.borrow().first() {
        return Err(format!("the art: {e}"));
    }
    let mut art = BTreeMap::new();
    for (file, svg) in fetched.borrow().iter() {
        let key = file.rsplit('/').next().unwrap_or(file).trim_end_matches(".svg").to_string();
        let (title, subject, sources) = header_lines(svg);
        art.insert(
            key.clone(),
            ArtFile { key: key.clone(), file: file.clone(), category: category_of(&key, file), svg: svg.clone(), title: title.unwrap_or_else(|| key.clone()), subject: subject.unwrap_or_default(), sources: sources.unwrap_or_default() },
        );
    }
    let mut gallery: Vec<String> = art.keys().cloned().collect();
    gallery.sort_by_key(|k| (CATEGORIES.iter().position(|c| *c == art[k].category).unwrap_or(usize::MAX), k.clone()));

    set(0.31, "Reading the table's catalog, card back and dice…");
    let catalog = Rc::new(AssetCatalog::from_json(&files::catalog_text().await?).map_err(|e| e.to_string())?);
    artwork.set_catalog(catalog.clone());
    let mut keys = vec![goddesstemplediscovery_game::session::CELESTIAL_BACK.to_string()];
    keys.extend((1..=6).map(|i| format!("dice/pips/{i}.svg")));
    keys.push(codebrix_gameengine_cardsanddice::catalog::die_shape_key(6));
    artwork.load(&keys, files::cards_bytes).await?;
    if let Some(bridge) = host.audio() {
        set(0.33, "Reading the table's sounds…");
        load_table_sounds(&bridge.engine(), files::cards_bytes).await?;
    }

    // THE CARD FACES, composed and read a few at a time within a budget per frame.
    let svg_of: Rc<BTreeMap<String, String>> = Rc::new(art.iter().map(|(k, a)| (k.clone(), a.svg.clone())).collect());
    let source = {
        let svg_of = svg_of.clone();
        move |key: &str| svg_of.get(key).cloned()
    };
    let mut composer = CardFaceComposer::new(fonts.bold.clone(), fonts.regular.clone(), fonts.cuneiform.clone(), Box::new(source));
    let jobs = all_face_jobs();
    let mut faces = Vec::new();
    let mut face_problems = Vec::new();
    let mut next = 0;
    while next < jobs.len() {
        let frame_start = web::now_ms();
        while next < jobs.len() && web::now_ms() - frame_start < 12.0 {
            let job = jobs[next];
            next += 1;
            let key = job.key();
            let svg = composer.compose(&job);
            if svg.len() >= MAX_BYTES {
                face_problems.push(format!("{key}: {} bytes, over the limit", svg.len()));
            }
            artwork.add_svg(&key, svg.as_bytes()).map_err(|e| format!("{key}: {e}"))?;
            if let Some(report) = artwork.document(&key).map(|d| d.report()) {
                for line in report {
                    face_problems.push(format!("{key}: {line}"));
                }
            }
            faces.push((key, svg.len()));
        }
        set(0.35 + 0.55 * next as f64 / jobs.len() as f64, &format!("Composing the card faces… {next} of {}", jobs.len()));
        web::next_frame().await;
    }
    let faces_ms = web::now_ms();

    // The HUD's Deco pieces and the team emblems, cropped to their drawn part; the panes' chrome pictures as blobs.
    set(0.92, "Preparing the table's chrome…");
    let mut deco_sizes = HashMap::new();
    let mut chrome = HashMap::new();
    let mut pieces: Vec<String> = DECO_PIECES.iter().map(|s| s.to_string()).collect();
    pieces.extend(goddesstemplediscovery_rules::content::teams().iter().map(|t| t.art_key.clone()));
    for key in pieces {
        let base = if key == SLOT_PLATE_WITHOUT_LABEL { "deco-slot-plate" } else { key.as_str() };
        let Some(file) = art.get(base) else { continue };
        let svg = if key == SLOT_PLATE_WITHOUT_LABEL { without_label_plate(&file.svg) } else { file.svg.clone() };
        let (crop, w, h) = cropped(&artwork, &key, &svg)?;
        artwork.add_svg(&hud_key(&key), crop.as_bytes()).map_err(|e| format!("{key}: {e}"))?;
        deco_sizes.insert(key.clone(), (w, h));
        if let Some(url) = web::svg_blob_url(&crop) {
            chrome.insert(key, url);
        }
        web::next_frame().await;
    }
    for key in CHROME {
        let Some(file) = art.get(key) else { continue };
        let (crop, _, _) = cropped(&artwork, key, &file.svg)?;
        if let Some(url) = web::svg_blob_url(&crop) {
            chrome.insert(key.to_string(), url);
        }
    }
    set(1.0, "Ready.");
    Ok(Rc::new(Assets { art, gallery, chrome, fonts, has_cuneiform, faces, face_problems, deco_sizes, catalog, faces_ms, started_ms, finished_ms: web::now_ms() }))
}
