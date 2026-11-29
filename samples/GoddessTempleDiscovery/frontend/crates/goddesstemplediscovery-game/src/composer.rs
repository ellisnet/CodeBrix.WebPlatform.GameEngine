//! The face of every card, composed as SVG text (the desktop game's `CardFaceComposer` and `CardFaceLibrary`): a
//! 250 x 400 card whose frame is the Deco frame piece with the kind's colour band, the title and every line of text
//! set as VECTOR PATHS (Merriweather), a cuneiform line as vector paths (Noto Sans Cuneiform, which the backend
//! serves), the card's art inlined in the window, and the number badges and Her star. Every face is self-contained: no
//! font, no external reference, no `<text>`.
//!
//! THE CUNEIFORM SWITCH: the composer is given the cuneiform face or not. The web sample carries the font, so it is
//! given; without it (a backend whose files lack the Noto Sans Cuneiform font) the cuneiform line is LEFT OUT and the
//! card text starts where it would have started without one; the inspector still prints the reading.

use std::collections::HashMap;

use goddesstemplediscovery_rules::cards::{DiscoveryCard, FavorCard, SeasonCard, SpecialistCard, SpecialistRole, TabletCard, TabletKind};
use goddesstemplediscovery_rules::content;
use goddesstemplediscovery_rules::editions;

use crate::cards::{n, palette, period_name, role_key, tablet_kind_name};
use crate::svg::{escape, Picture, SVG_NAMESPACE};
use crate::text::VectorText;

/// The face width.
pub const WIDTH: u32 = 250;
/// The face height.
pub const HEIGHT: u32 = 400;
/// The largest a face may be, in bytes of SVG text.
pub const MAX_BYTES: usize = 200 * 1024;
/// The art drawn when a card's art key is not in the catalog.
pub const FALLBACK_ART_KEY: &str = "symbol-eight-pointed-star";
/// The Deco frame of every card.
pub const FRAME_KEY: &str = "deco-card-frame";
/// The Deco frame of Her starred cards.
pub const STARRED_FRAME_KEY: &str = "deco-card-frame-starred";

const WINDOW_X: f32 = 18.0;
const WINDOW_Y: f32 = 76.0;
const WINDOW_W: f32 = 214.0;
const WINDOW_H: f32 = 198.0;
const TITLE_TOP: f32 = 24.5;
const TITLE_BOTTOM: f32 = 57.5;
const TEXT_TOP: f32 = 290.5;
const TEXT_BOTTOM: f32 = 375.5;
const PLATE_INNER_WIDTH: f32 = 196.0;
const BAND_Y: f32 = 274.0;
const BAND_H: f32 = 13.0;

/// The table artwork key of a discovery's or tablet's face, "face/&lt;id&gt;".
pub fn face_key(id: &str) -> String {
    format!("face/{id}")
}

/// The face key of a specialist role (the copies share one face).
pub fn specialist_face_key(role: SpecialistRole) -> String {
    format!("face/specialist-{}", role_key(role))
}

/// The face key of a favor.
pub fn favor_face_key(card: &FavorCard) -> String {
    format!("face/favor-{}", card.id)
}

/// The face key of a season.
pub fn season_face_key(card: &SeasonCard) -> String {
    format!("face/season-{}", card.index)
}

/// Where the composer finds the art: the SVG text of an art key, or `None` when the game has no such picture.
pub trait ArtSource {
    /// The SVG text of an art key.
    fn svg(&self, key: &str) -> Option<String>;
}

impl<F: Fn(&str) -> Option<String>> ArtSource for F {
    fn svg(&self, key: &str) -> Option<String> {
        self(key)
    }
}

struct Face {
    body: String,
    pieces: u32,
}

/// Composes card faces. One composer is reused for every face (it keeps the parsed pictures).
pub struct CardFaceComposer {
    bold: VectorText,
    regular: VectorText,
    cuneiform: Option<VectorText>,
    art: Box<dyn ArtSource>,
    pictures: HashMap<String, Picture>,
}

impl std::fmt::Debug for CardFaceComposer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CardFaceComposer").field("cuneiform", &self.cuneiform.is_some()).field("pictures", &self.pictures.len()).finish()
    }
}

fn f2(value: f32) -> String {
    crate::svg::fixed(value as f64, 2)
}

impl CardFaceComposer {
    /// A composer over the faces: Merriweather Bold and Regular, and the cuneiform face (with Regular as its fallback
    /// for the modifier letters) or `None` to leave the cuneiform line out.
    pub fn new(bold: VectorText, regular: VectorText, cuneiform: Option<VectorText>, art: Box<dyn ArtSource>) -> CardFaceComposer {
        CardFaceComposer { bold, regular, cuneiform, art, pictures: HashMap::new() }
    }

    /// Whether the cuneiform line is set.
    pub fn sets_cuneiform(&self) -> bool {
        self.cuneiform.is_some()
    }

    fn picture(&mut self, key: &str) -> Option<Picture> {
        let mut key = key.to_string();
        let mut svg = self.art.svg(&key);
        if svg.is_none() {
            key = FALLBACK_ART_KEY.to_string();
            svg = self.art.svg(&key);
        }
        if let Some(p) = self.pictures.get(&key) {
            return Some(p.clone());
        }
        let picture = Picture::parse(&svg?).ok()?;
        self.pictures.insert(key, picture.clone());
        Some(picture)
    }

    fn next(face: &mut Face) -> String {
        face.pieces += 1;
        format!("p{}-", face.pieces)
    }

    fn begin(&mut self, art_key: &str, starred_frame: bool) -> Face {
        let mut face = Face { body: String::new(), pieces: 0 };
        face.body.push_str(&rect(WINDOW_X, WINDOW_Y, WINDOW_W, WINDOW_H, palette::SKY));
        if let Some(p) = self.picture(art_key) {
            let prefix = Self::next(&mut face);
            face.body.push_str(&p.fit(&prefix, (WINDOW_X + 4.0) as f64, (WINDOW_Y + 4.0) as f64, (WINDOW_W - 8.0) as f64, (WINDOW_H - 8.0) as f64, false, true));
        } else {
            Self::next(&mut face);
        }
        if let Some(p) = self.picture(if starred_frame { STARRED_FRAME_KEY } else { FRAME_KEY }) {
            let prefix = Self::next(&mut face);
            face.body.push_str(&p.fit(&prefix, 0.0, 0.0, WIDTH as f64, HEIGHT as f64, true, false));
        }
        face
    }

    fn end(face: Face) -> String {
        format!("<svg viewBox=\"0 0 250 400\" width=\"{WIDTH}\" height=\"{HEIGHT}\" xmlns=\"{SVG_NAMESPACE}\">{}</svg>", face.body)
    }

    fn band(&self, face: &mut Face, colour: &str, label: &str) {
        face.body.push_str(&rect(WINDOW_X, BAND_Y, WINDOW_W, BAND_H, colour));
        let text = label.to_uppercase();
        let mut size = 7.2f32;
        while size > 4.5 && self.bold.measure(&text, size, 120.0) > PLATE_INNER_WIDTH {
            size -= 0.3;
        }
        face.body.push_str(&path(&self.bold.centred_path_data(&text, size, WIDTH as f32 / 2.0, BAND_Y + 9.6, 120.0), palette::on_band(colour), "band"));
    }

    fn title(&self, face: &mut Face, title: &str) {
        let mut size = 15f32;
        let mut lines = vec![title.to_string()];
        while size > 8.0 {
            lines = self.bold.wrap(title, size, PLATE_INNER_WIDTH);
            let height = lines.len() as f32 * size * 1.12;
            if lines.len() <= 2 && height <= TITLE_BOTTOM - TITLE_TOP - 2.0 && lines.iter().all(|l| self.bold.measure(l, size, 0.0) <= PLATE_INNER_WIDTH) {
                break;
            }
            size -= 0.5;
        }
        lines.truncate(2);
        let line_height = size * 1.12;
        let top = (TITLE_TOP + TITLE_BOTTOM) / 2.0 - lines.len() as f32 * line_height / 2.0;
        let data: String = lines
            .iter()
            .enumerate()
            .map(|(i, line)| self.bold.centred_path_data(line, size, WIDTH as f32 / 2.0, top + i as f32 * line_height + size * 0.86, 0.0))
            .collect();
        face.body.push_str(&path(&data, palette::INK, "title"));
    }

    fn body(&self, face: &mut Face, cuneiform: &str, text: &str) {
        let mut y = TEXT_TOP + 3.0;
        if let Some(cuneiform_face) = self.cuneiform.as_ref().filter(|_| !cuneiform.trim().is_empty()) {
            let mut size = 12f32;
            while size > 6.0 && cuneiform_face.measure(cuneiform, size, 0.0) > PLATE_INNER_WIDTH {
                size -= 0.5;
            }
            y += size;
            face.body.push_str(&path(&cuneiform_face.centred_path_data(cuneiform.trim(), size, WIDTH as f32 / 2.0, y, 0.0), palette::GOLD_DEEP, "cuneiform"));
            y += 3.0;
        }
        const TEXT_SIZE: f32 = 8.2;
        const LINE_HEIGHT: f32 = 11.6;
        const MAX_LINES: i32 = 3;
        let mut lines = self.regular.wrap(text, TEXT_SIZE, PLATE_INNER_WIDTH - 4.0);
        let room = MAX_LINES.min(((TEXT_BOTTOM - 2.0 - y) / LINE_HEIGHT).floor() as i32);
        if lines.len() as i32 > room && room > 0 {
            lines.truncate(room as usize);
            let mut last = lines[room as usize - 1].clone();
            while !last.is_empty() && self.regular.measure(&format!("{last}…"), TEXT_SIZE, 0.0) > PLATE_INNER_WIDTH - 4.0 {
                last.pop();
            }
            lines[room as usize - 1] = format!("{}…", last.trim_end());
        }
        let data: String = lines
            .iter()
            .take(room.max(0) as usize)
            .enumerate()
            .map(|(i, line)| self.regular.centred_path_data(line, TEXT_SIZE, WIDTH as f32 / 2.0, y + (i + 1) as f32 * LINE_HEIGHT - 1.0, 0.0))
            .collect();
        face.body.push_str(&path(&data, palette::INK, "text"));
    }

    #[allow(clippy::too_many_arguments)]
    fn badge(&self, face: &mut Face, cx: f32, cy: f32, value: &str, caption: &str, fill: &str, stroke: &str, ink: &str) {
        face.body.push_str(&format!("<circle cx=\"{}\" cy=\"{}\" r=\"15\" fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"2\"/>", f2(cx), f2(cy)));
        face.body.push_str(&format!("<circle cx=\"{}\" cy=\"{}\" r=\"12\" fill=\"none\" stroke=\"{stroke}\" stroke-width=\"0.8\"/>", f2(cx), f2(cy)));
        face.body.push_str(&path(&self.bold.centred_path_data(value, 11.5, cx, cy + 3.2, 0.0), ink, "badge-value"));
        face.body.push_str(&path(&self.bold.centred_path_data(caption, 4.6, cx, cy + 9.6, 100.0), ink, "badge-caption"));
    }

    fn star(&mut self, face: &mut Face, cx: f32, cy: f32, radius: f32) {
        face.body.push_str(&format!(
            "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1.5\"/>",
            f2(cx),
            f2(cy),
            f2(radius + 3.0),
            palette::LAPIS,
            palette::GOLD
        ));
        if let Some(p) = self.picture("symbol-eight-pointed-star") {
            let prefix = Self::next(face);
            face.body.push_str(&p.fit(&prefix, (cx - radius) as f64, (cy - radius) as f64, (radius * 2.0) as f64, (radius * 2.0) as f64, false, false));
        }
    }

    /// The face of a discovery: CLAY band (GOLD for Her stars), Dig Number and points badges, Her star.
    pub fn compose_discovery(&mut self, card: &DiscoveryCard) -> String {
        let band = palette::band_of_discovery(card);
        let mut face = self.begin(&card.art_key, card.is_starred);
        self.band(&mut face, band, &period_name(card.period));
        self.title(&mut face, &card.title);
        self.body(&mut face, &card.cuneiform, &card.card_text);
        self.badge(&mut face, 38.0, 96.0, &n(card.dig_number()), "DIG", palette::NIGHT, palette::GOLD, palette::LIMESTONE);
        self.badge(&mut face, 212.0, 96.0, &n(card.points()), "PTS", palette::GOLD, palette::INK, palette::INK);
        if card.is_starred {
            self.star(&mut face, 125.0, 256.0, 12.0);
        }
        Self::end(face)
    }

    /// The face of a tablet: its band coloured by kind.
    pub fn compose_tablet(&mut self, card: &TabletCard) -> String {
        let mut face = self.begin(&card.art_key, card.kind == TabletKind::Goddess);
        self.band(&mut face, palette::band_of_tablet(card.kind), &format!("TABLET · {}", tablet_kind_name(card.kind)));
        self.title(&mut face, &card.title);
        self.body(&mut face, &card.cuneiform, &card.card_text);
        self.badge(&mut face, 38.0, 96.0, &format!("+{}", n(TabletCard::DIG_BONUS)), "DIG", palette::NIGHT, palette::GOLD, palette::LIMESTONE);
        self.badge(&mut face, 212.0, 96.0, &n(TabletCard::POINT_VALUE), "PTS", palette::GOLD, palette::INK, palette::INK);
        Self::end(face)
    }

    /// The face of a specialist: LAPIS band and the recruit cost.
    pub fn compose_specialist(&mut self, card: &SpecialistCard) -> String {
        let mut face = self.begin(&card.art_key, false);
        self.band(&mut face, palette::LAPIS, "SPECIALIST");
        self.title(&mut face, &card.title);
        self.body(&mut face, "", &card.card_text);
        self.badge(&mut face, 38.0, 96.0, &n(card.cost), "COST", palette::NIGHT, palette::GOLD, palette::LIMESTONE);
        Self::end(face)
    }

    /// The face of a favor: GOLD band and Her star.
    pub fn compose_favor(&mut self, card: &FavorCard) -> String {
        let mut face = self.begin(&card.art_key, true);
        self.band(&mut face, palette::GOLD, "FAVOR OF THE GODDESS");
        self.title(&mut face, &card.title);
        self.body(&mut face, "", &format!("{} {}", card.effect_text, card.fact));
        self.star(&mut face, 125.0, 256.0, 12.0);
        Self::end(face)
    }

    /// The face of a season: MOSAIC_RED band and the year.
    pub fn compose_season(&mut self, card: &SeasonCard) -> String {
        let mut face = self.begin(&card.art_key, false);
        self.band(&mut face, palette::MOSAIC_RED, &format!("SEASON {}", card.year));
        self.title(&mut face, &card.title);
        self.body(&mut face, "", &format!("{} {}", editions::effect_line(card), card.story));
        Self::end(face)
    }

    /// Composes one face of the game's content by its job.
    pub fn compose(&mut self, job: &FaceJob) -> String {
        match job {
            FaceJob::Discovery(i) => self.compose_discovery(&content::discoveries()[*i]),
            FaceJob::Tablet(i) => self.compose_tablet(&content::tablets()[*i]),
            FaceJob::Specialist(i) => self.compose_specialist(&content::specialists()[*i]),
            FaceJob::Favor(i) => self.compose_favor(&content::favors()[*i]),
            FaceJob::Season(i) => self.compose_season(&content::seasons()[*i]),
        }
    }
}

/// One face to compose: a card of the game's content by its index in its list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaceJob {
    /// A discovery.
    Discovery(usize),
    /// A tablet.
    Tablet(usize),
    /// The first specialist of a role (the copies share one face).
    Specialist(usize),
    /// A favor.
    Favor(usize),
    /// A season.
    Season(usize),
}

impl FaceJob {
    /// The table artwork key of the face.
    pub fn key(&self) -> String {
        match self {
            FaceJob::Discovery(i) => face_key(&content::discoveries()[*i].id),
            FaceJob::Tablet(i) => face_key(&content::tablets()[*i].id),
            FaceJob::Specialist(i) => specialist_face_key(content::specialists()[*i].role),
            FaceJob::Favor(i) => favor_face_key(&content::favors()[*i]),
            FaceJob::Season(i) => season_face_key(&content::seasons()[*i]),
        }
    }

    /// Whether the card has a cuneiform line.
    pub fn has_cuneiform(&self) -> bool {
        match self {
            FaceJob::Discovery(i) => !content::discoveries()[*i].cuneiform.trim().is_empty(),
            FaceJob::Tablet(i) => !content::tablets()[*i].cuneiform.trim().is_empty(),
            _ => false,
        }
    }
}

/// Every face a game can deal, in the desktop's order: the discoveries, the tablets, one face per specialist role, the
/// favors, the seasons.
pub fn all_face_jobs() -> Vec<FaceJob> {
    let mut jobs: Vec<FaceJob> = (0..content::discoveries().len()).map(FaceJob::Discovery).collect();
    jobs.extend((0..content::tablets().len()).map(FaceJob::Tablet));
    let mut roles = Vec::new();
    for (i, s) in content::specialists().iter().enumerate() {
        if !roles.contains(&s.role) {
            roles.push(s.role);
            jobs.push(FaceJob::Specialist(i));
        }
    }
    jobs.extend((0..content::favors().len()).map(FaceJob::Favor));
    jobs.extend((0..content::seasons().len()).map(FaceJob::Season));
    jobs
}

/// Every art key the faces draw from (the cards' art, the two frames and Her star, the fallback).
pub fn art_keys_for_faces() -> Vec<String> {
    let mut keys: Vec<String> = vec![FRAME_KEY.into(), STARRED_FRAME_KEY.into(), FALLBACK_ART_KEY.into()];
    let mut add = |k: &str| {
        if !k.is_empty() && !keys.iter().any(|x| x == k) {
            keys.push(k.to_string());
        }
    };
    content::discoveries().iter().for_each(|c| add(&c.art_key));
    content::tablets().iter().for_each(|c| add(&c.art_key));
    content::specialists().iter().for_each(|c| add(&c.art_key));
    content::favors().iter().for_each(|c| add(&c.art_key));
    content::seasons().iter().for_each(|c| add(&c.art_key));
    keys
}

fn rect(x: f32, y: f32, w: f32, h: f32, fill: &str) -> String {
    format!("<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{fill}\"/>", f2(x), f2(y), f2(w), f2(h))
}

fn path(data: &str, fill: &str, role: &str) -> String {
    format!("<path class=\"{role}\" d=\"{}\" fill=\"{fill}\"/>", escape(if data.is_empty() { "M0,0" } else { data }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::testing::BoxFont;

    const FRAME: &str = "<!-- frame --><svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 250 400\"><rect id=\"ground\" x=\"0\" y=\"0\" width=\"250\" height=\"400\" fill=\"#16213A\"/></svg>";
    const STAR: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 400 400\"><polygon id=\"s\" points=\"200,0 250,150 400,200 250,250 200,400 150,250 0,200 150,150\" fill=\"#D9A441\"/></svg>";

    fn composer(cuneiform: bool) -> CardFaceComposer {
        let art = |key: &str| -> Option<String> {
            match key {
                FRAME_KEY | STARRED_FRAME_KEY => Some(FRAME.to_string()),
                k if k.starts_with("no-such") => None,
                _ => Some(STAR.to_string()),
            }
        };
        let regular = VectorText::new(BoxFont::latin());
        let cune = cuneiform.then(|| VectorText::with_fallback(BoxFont::cuneiform(), VectorText::new(BoxFont::latin())));
        CardFaceComposer::new(VectorText::new(BoxFont::latin()), regular, cune, Box::new(art))
    }

    fn compose_all(c: &mut CardFaceComposer) -> Vec<(FaceJob, String)> {
        all_face_jobs().into_iter().map(|j| (j, c.compose(&j))).collect()
    }

    #[test]
    fn every_catalog_card_composes_a_face() {
        let mut c = composer(true);
        let faces = compose_all(&mut c);
        let roles = {
            let mut r: Vec<_> = content::specialists().iter().map(|s| s.role).collect();
            r.dedup();
            r.sort();
            r.dedup();
            r.len()
        };

        assert_eq!(faces.len(), content::discoveries().len() + content::tablets().len() + roles + content::favors().len() + content::seasons().len());
        assert!(faces.iter().all(|(_, svg)| !svg.is_empty()));
    }

    #[test]
    fn every_face_is_well_formed_self_contained_svg_under_the_size_limit() {
        let mut c = composer(true);
        for (job, svg) in compose_all(&mut c) {
            let doc = roxmltree::Document::parse(&svg).unwrap_or_else(|e| panic!("{}: {e}", job.key()));
            let root = doc.root_element();
            assert_eq!(root.tag_name().name(), "svg", "{}", job.key());
            assert_eq!(root.attribute("viewBox"), Some("0 0 250 400"), "{}", job.key());
            assert!(svg.len() < MAX_BYTES, "{}", job.key());
            assert!(!svg.contains("<text"), "{}", job.key());
            assert!(!svg.contains("<image"), "{}", job.key());
            assert!(!svg.contains("<!--"), "{}", job.key());
            assert!(!svg.replace("xmlns=\"http://www.w3.org/2000/svg\"", "").contains("http"), "{}", job.key());
        }
    }

    #[test]
    fn every_face_carries_its_title_as_vector_paths() {
        let mut c = composer(true);
        for (job, svg) in compose_all(&mut c) {
            let doc = roxmltree::Document::parse(&svg).unwrap();
            let title = doc.descendants().find(|e| e.attribute("class") == Some("title")).unwrap_or_else(|| panic!("{}", job.key()));
            assert!(title.attribute("d").unwrap().len() > 100, "{}", job.key());
        }
    }

    #[test]
    fn cuneiform_paths_are_present_exactly_when_the_card_has_a_cuneiform_line() {
        let mut c = composer(true);
        for (job, svg) in compose_all(&mut c) {
            let doc = roxmltree::Document::parse(&svg).unwrap();
            let cuneiform = doc.descendants().find(|e| e.attribute("class") == Some("cuneiform"));
            if job.has_cuneiform() {
                assert!(cuneiform.unwrap_or_else(|| panic!("{}", job.key())).attribute("d").unwrap().len() > 20, "{}", job.key());
            } else {
                assert!(cuneiform.is_none(), "{}", job.key());
            }
        }
    }

    #[test]
    fn without_the_cuneiform_face_the_line_is_left_out() {
        let mut c = composer(false);
        assert!(!c.sets_cuneiform());
        for (job, svg) in compose_all(&mut c) {
            assert!(!svg.contains("class=\"cuneiform\""), "{}", job.key());
        }
    }

    #[test]
    fn the_face_keys_follow_the_brief() {
        assert_eq!(face_key("limestone-temple"), "face/limestone-temple");
        assert_eq!(specialist_face_key(SpecialistRole::SmallFindsKeeper), "face/specialist-small-finds-keeper");
        assert_eq!(season_face_key(&content::seasons()[0]), "face/season-0");
    }

    #[test]
    fn a_missing_art_key_falls_back_to_her_star() {
        let mut c = composer(true);
        let mut card = content::discoveries()[0].clone();
        card.art_key = "no-such-art".into();

        let svg = c.compose_discovery(&card);

        assert!(roxmltree::Document::parse(&svg).is_ok());
        assert!(svg.contains("p1-s"), "the fallback star is inlined in the window");
    }

    #[test]
    fn inlined_ids_never_collide_within_a_face() {
        let mut c = composer(true);
        let card = content::discoveries().iter().find(|d| d.is_starred).unwrap().clone();

        let svg = c.compose_discovery(&card);
        let doc = roxmltree::Document::parse(&svg).unwrap();
        let mut ids: Vec<&str> = doc.descendants().filter_map(|e| e.attribute("id")).collect();
        let count = ids.len();
        ids.sort();
        ids.dedup();

        assert_eq!(ids.len(), count);
        assert!(count >= 3);
    }
}
