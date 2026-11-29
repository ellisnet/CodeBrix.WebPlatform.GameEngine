//! The table's chrome drawn into the engine's draw lists (the desktop game's `HudPainter`): the Night board with its
//! Deco tiles and plates, the header strip (wordmark, ticker, GALLERY / JOURNAL / SETTINGS), the season banner, the
//! team ribbons (the standings), the slot labels with the legal-dice hint, the Expedition Row's costs, the dice
//! labels, the dig preview and the Worker stepper, the action buttons (every one enabled from the engine's legal
//! actions: the HUD never works a rule out itself), the bottom band and the preparation progress.
//!
//! The table's own cards and dice are drawn by the CardsAndDice attachment between [`HudPainter::paint_under`] and
//! [`HudPainter::paint_over`]. The Deco pieces are drawn through [`DecoDrawer`] (in the browser: the CardsAndDice
//! artwork store's textures of the cropped pieces) and text is measured through [`TextMeasure`] (the same fonts the
//! engine draws with), so the painter is host-tested with stand-ins.

use codebrix_gameengine::draw::{CircleOptions, DrawList, RectangleOptions, TextAlign, TextOptions};
use codebrix_gameengine::ids::FontKey;
use codebrix_gameengine::math::Color;
use codebrix_gameengine_cardsanddice::CardsAndDiceTable;
use goddesstemplediscovery_rules::engine::{game_rules, DiceChoice, GameAction, GamePhase, SeatKind, TeamState, Temperament};

use crate::cards::{n, palette, role_name};
use crate::controls::{ControlMode, PlayerControls};
use crate::layout::{self, Rect, TableLayout};
use crate::session::{RulesCard, TableSession};

/// The Night ground.
pub const NIGHT: Color = Color::rgb(0x16, 0x21, 0x3A);
/// The deep night of the header.
pub const DEEP_NIGHT: Color = Color::rgb(0x0C, 0x14, 0x26);
/// Gold.
pub const GOLD: Color = Color::rgb(0xD9, 0xA4, 0x41);
/// Gold deep.
pub const GOLD_DEEP: Color = Color::rgb(0xA8, 0x76, 0x1F);
/// Limestone.
pub const LIMESTONE: Color = Color::rgb(0xED, 0xE6, 0xD6);
/// Lapis.
pub const LAPIS: Color = Color::rgb(0x2A, 0x4B, 0x8D);
/// Mosaic red.
pub const MOSAIC_RED: Color = Color::rgb(0xB8, 0x32, 0x2A);
/// The muted text colour.
pub const MUTED: Color = Color::rgb(0xA9, 0xA0, 0x89);
/// Ink.
pub const INK: Color = Color::rgb(0x1E, 0x1A, 0x17);

/// The ids of the HUD's hit regions.
pub mod ids {
    /// ROLL.
    pub const ROLL: &str = "roll";
    /// END TURN.
    pub const END_TURN: &str = "end";
    /// STUDY.
    pub const STUDY: &str = "study";
    /// SURVEY.
    pub const SURVEY: &str = "survey";
    /// PUBLISH.
    pub const PUBLISH: &str = "publish";
    /// RE-ROLL.
    pub const REROLL: &str = "reroll";
    /// The publish confirm.
    pub const CONFIRM: &str = "confirm";
    /// CANCEL.
    pub const CANCEL: &str = "cancel";
    /// The Worker stepper's minus.
    pub const WORKERS_DOWN: &str = "workers-";
    /// The Worker stepper's plus.
    pub const WORKERS_UP: &str = "workers+";
    /// JOURNAL.
    pub const JOURNAL: &str = "journal";
    /// SETTINGS.
    pub const SETTINGS: &str = "settings";
    /// GALLERY.
    pub const GALLERY: &str = "gallery";
}

/// The three faces of Merriweather the HUD draws with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Face {
    /// Merriweather Regular.
    Regular,
    /// Merriweather Bold.
    Bold,
    /// Merriweather Italic.
    Italic,
}

impl Face {
    /// The engine's font key the frontend adds the face under.
    pub fn key(self) -> &'static str {
        match self {
            Face::Regular => "merriweather-regular",
            Face::Bold => "merriweather-bold",
            Face::Italic => "merriweather-italic",
        }
    }
}

/// How wide text is (the fonts the engine draws with).
pub trait TextMeasure {
    /// The advance width of a line at a size.
    fn width(&self, face: Face, text: &str, size: f32) -> f32;
}

/// Draws the Deco pieces, cropped to their drawn part.
pub trait DecoDrawer {
    /// Draws a piece so that its drawn part fills `target` exactly (`rotation` clockwise degrees about its centre).
    fn fill(&mut self, list: &mut DrawList, key: &str, target: Rect, alpha: f32, rotation: f32);
    /// The size of a piece's drawn part, when the piece is known.
    fn size_of(&self, key: &str) -> Option<(f32, f32)>;
}

/// The slot plate without its limestone label plate.
pub const SLOT_PLATE_WITHOUT_LABEL: &str = "deco-slot-plate~no-label";

/// Every Deco piece the HUD draws (the team emblems come on top: their art keys).
pub const DECO_PIECES: [&str; 10] = [
    "deco-board-tile",
    SLOT_PLATE_WITHOUT_LABEL,
    "deco-dice-tray",
    "deco-chevron-band",
    "deco-corner-bracket",
    "deco-season-banner",
    "deco-star-medallion",
    "deco-button-plate-active",
    "deco-button-plate",
    "deco-slot-plate",
];

/// What the game hands the painter for one frame besides the table and the session.
#[derive(Debug, Clone, PartialEq)]
pub struct HudFrame {
    /// The wire-service ticker line.
    pub ticker: String,
    /// The prompt for the human player (or why a click did nothing).
    pub prompt: String,
    /// The card preparation's progress, 0 to 1, or a negative number when nothing is being prepared.
    pub preparation: f64,
    /// True while it is a human team's turn and the table takes its clicks.
    pub is_human_turn: bool,
    /// The pointer's table x.
    pub pointer_x: f32,
    /// The pointer's table y.
    pub pointer_y: f32,
    /// True when the game is over.
    pub is_game_over: bool,
}

impl Default for HudFrame {
    fn default() -> HudFrame {
        HudFrame { ticker: String::new(), prompt: String::new(), preparation: -1.0, is_human_turn: false, pointer_x: -1.0, pointer_y: -1.0, is_game_over: false }
    }
}

/// A colour of a "#RRGGBB" string (GOLD_DEEP for one that is not).
pub fn colour(text: &str) -> Color {
    match palette::rgb(text) {
        Some((r, g, b)) => Color::rgb(r, g, b),
        None => GOLD_DEEP,
    }
}

/// What the painter reads of the table (taken before the Deco drawer borrows the table's attachment): whether the
/// session is busy and where the dice are.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TableSnapshot {
    /// The presentation queue waits or the table animates.
    pub busy: bool,
    /// The centre of each of the session's dice.
    pub die_centres: Vec<codebrix_gameengine_cardsanddice::Vector2>,
}

impl TableSnapshot {
    /// The snapshot of a session's table.
    pub fn of(table: &CardsAndDiceTable, session: &TableSession) -> TableSnapshot {
        TableSnapshot {
            busy: session.is_busy(table),
            die_centres: session.dice().iter().map(|d| table.die(*d).map_or(layout::DIE_PARKED, |d| d.center)).collect(),
        }
    }
}

/// The painter.
pub struct HudPainter<'a> {
    measure: &'a dyn TextMeasure,
}

fn left() -> TextOptions {
    TextOptions { align: TextAlign::Left, ..TextOptions::default() }
}

fn centred() -> TextOptions {
    TextOptions::default()
}

fn rect_fill(list: &mut DrawList, r: Rect, fill: Color, stroke: Color, stroke_width: f32, radius: f32, alpha: f32) {
    list.rectangle(r.mid_x(), r.mid_y(), r.width(), r.height(), fill, RectangleOptions { stroke, stroke_width, corner_radius: radius, alpha, rotation: 0.0 });
}

impl<'a> HudPainter<'a> {
    /// A painter that measures with `measure`.
    pub fn new(measure: &'a dyn TextMeasure) -> HudPainter<'a> {
        HudPainter { measure }
    }

    fn measure(&self, text: &str, face: Face, size: f32, tracking_em: f32) -> f32 {
        if text.is_empty() {
            return 0.0;
        }
        let w = self.measure.width(face, text, size);
        if tracking_em == 0.0 {
            w
        } else {
            w + tracking_em * size * (text.chars().count().saturating_sub(1)) as f32
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn text(&self, list: &mut DrawList, text: &str, x: f32, y: f32, face: Face, size: f32, color: Color, options: TextOptions) {
        if !text.is_empty() {
            list.text(text, x, y, &FontKey::new(face.key()), size, color, options);
        }
    }

    /// Text with extra space after every character (`tracking_em` of an em), drawn one character at a time.
    #[allow(clippy::too_many_arguments)]
    pub fn tracked(&self, list: &mut DrawList, text: &str, x: f32, y: f32, face: Face, size: f32, color: Color, tracking_em: f32, align: TextAlign, alpha: f32) {
        if text.is_empty() {
            return;
        }
        let total = self.measure(text, face, size, tracking_em);
        let mut pen = match align {
            TextAlign::Center => x - total / 2.0,
            TextAlign::Right => x - total,
            TextAlign::Left => x,
        };
        let font = FontKey::new(face.key());
        for c in text.chars() {
            let glyph = c.to_string();
            if !c.is_whitespace() {
                list.text(&glyph, pen, y, &font, size, color, TextOptions { align: TextAlign::Left, alpha, rotation: 0.0 });
            }
            pen += self.measure.width(face, &glyph, size) + tracking_em * size;
        }
    }

    fn shrink(&self, text: &str, face: Face, size: f32, floor: f32, width: f32, tracking: f32) -> f32 {
        let mut size = size;
        while size > floor && self.measure(text, face, size, tracking) > width {
            size -= 0.25;
        }
        size.max(floor)
    }

    fn fit(&self, text: &str, face: Face, size: f32, width: f32) -> String {
        if text.is_empty() || self.measure(text, face, size, 0.0) <= width {
            return text.to_string();
        }
        let mut cut: String = text.to_string();
        while cut.chars().count() > 1 && self.measure(&format!("{cut}…"), face, size, 0.0) > width {
            cut.pop();
        }
        format!("{}…", cut.trim_end())
    }

    fn fit_deco(deco: &mut dyn DecoDrawer, list: &mut DrawList, key: &str, cx: f32, cy: f32, w: f32, h: f32) {
        let Some((iw, ih)) = deco.size_of(key) else { return };
        if iw <= 0.0 || ih <= 0.0 {
            return;
        }
        let scale = (w / iw).min(h / ih);
        deco.fill(list, key, Rect::create(cx - iw * scale / 2.0, cy - ih * scale / 2.0, iw * scale, ih * scale), 1.0, 0.0);
    }

    fn corners(deco: &mut dyn DecoDrawer, list: &mut DrawList, panel: Rect, size: f32) {
        deco.fill(list, "deco-corner-bracket", Rect::create(panel.left, panel.top, size, size), 1.0, 0.0);
        deco.fill(list, "deco-corner-bracket", Rect::create(panel.right - size, panel.top, size, size), 1.0, 90.0);
        deco.fill(list, "deco-corner-bracket", Rect::create(panel.right - size, panel.bottom - size, size, size), 1.0, 180.0);
        deco.fill(list, "deco-corner-bracket", Rect::create(panel.left, panel.bottom - size, size, size), 1.0, 270.0);
    }

    fn plate(deco: &mut dyn DecoDrawer, list: &mut DrawList, r: Rect) {
        rect_fill(list, r, Color::from_rgba(8, 13, 26, 215), GOLD, 1.2, 0.0, 1.0);
        rect_fill(list, Rect::new(r.left + 4.0, r.top + 4.0, r.right - 4.0, r.bottom - 4.0), Color::TRANSPARENT, GOLD_DEEP, 0.8, 0.0, 1.0);
        Self::corners(deco, list, r, 30f32.min(r.width().min(r.height()) / 3.0));
    }

    /// The board under the table: the Night ground, its Deco tiles, and (in a game) the plates and slot pieces.
    pub fn paint_under(&self, list: &mut DrawList, deco: &mut dyn DecoDrawer, layout: TableLayout, in_game: bool) {
        list.rectangle(layout.centre_x(), layout::HEIGHT / 2.0, layout.width, layout::HEIGHT, NIGHT, RectangleOptions::default());
        const TILE: f32 = 200.0;
        let mut y = 0.0;
        while y < layout::HEIGHT {
            let mut x = 0.0;
            while x < layout.width {
                deco.fill(list, "deco-board-tile", Rect::create(x, y, TILE, TILE), 0.55, 0.0);
                x += TILE;
            }
            y += TILE;
        }
        if !in_game {
            return;
        }
        Self::plate(deco, list, layout.site_plate());
        Self::plate(deco, list, layout.expedition_plate());
        Self::plate(deco, list, layout.hand_plate());
        Self::plate(deco, list, layout.bottom_band());
        for slot in 0..game_rules::SITE_ROW_SIZE {
            let c = layout.site_slot_centre(slot);
            deco.fill(list, SLOT_PLATE_WITHOUT_LABEL, Rect::create(c.x - 63.0, c.y - 92.0, 127.0, 203.0), 1.0, 0.0);
        }
        let tray = layout.dice_tray();
        Self::fit_deco(deco, list, "deco-dice-tray", tray.mid_x(), tray.top + 66.0, tray.width(), 150.0);
        let plate = layout.site_plate();
        deco.fill(list, "deco-chevron-band", Rect::new(plate.left + 40.0, 150.0, plate.right - 40.0, 158.0), 0.9, 0.0);
    }

    /// Everything over the table: the header, and in a game the banner, ribbons, labels, dice labels, preview,
    /// buttons, bottom band and prompt; the preparation progress last.
    #[allow(clippy::too_many_arguments)]
    pub fn paint_over(&self, list: &mut DrawList, deco: &mut dyn DecoDrawer, table: &TableSnapshot, session: Option<&TableSession>, controls: &PlayerControls, frame: &HudFrame, layout: TableLayout) {
        self.header(list, deco, layout, frame);
        if let Some(session) = session {
            self.banner(list, deco, layout, session);
            self.ribbons(list, deco, layout, session);
            self.slot_labels(list, deco, layout, session, controls, frame);
            self.expedition(list, layout, session);
            self.dice(list, table, session, controls);
            self.preview(list, layout, session, controls, frame);
            self.buttons(list, deco, layout, session, table, controls, frame);
            self.bottom(list, layout, session);
            self.prompt(list, layout, frame);
        }
        if frame.preparation >= 0.0 {
            self.preparation(list, deco, layout, frame.preparation);
        }
    }

    /// Marks the hand's selection as the controls have it (a Tablet chosen, the finds of a report being picked).
    pub fn sync_selection(table: &mut CardsAndDiceTable, session: &TableSession, controls: &PlayerControls) {
        let Some(pile) = table.area(session.hand_area()).map(|a| a.pile()) else { return };
        for c in table.cards.pile(pile).map(|p| p.cards().to_vec()).unwrap_or_default() {
            let selected = match TableSession::rules_card(table, c) {
                Some(RulesCard::Tablet(t)) => controls.tablet_id.as_deref() == Some(t.id.as_str()),
                Some(RulesCard::Discovery(d)) => controls.mode == ControlMode::Publish && controls.publish_selection().contains(&d.id),
                _ => false,
            };
            if let Some(card) = table.cards.card_mut(c) {
                card.selected = selected;
            }
        }
    }

    fn header(&self, list: &mut DrawList, deco: &mut dyn DecoDrawer, layout: TableLayout, frame: &HudFrame) {
        let header = layout.header();
        rect_fill(list, header, DEEP_NIGHT, Color::TRANSPARENT, 0.0, 0.0, 1.0);
        list.rectangle(header.mid_x(), header.bottom - 1.0, header.width(), 1.2, GOLD, RectangleOptions::default());
        self.tracked(list, "GODDESS TEMPLE DISCOVERY!", 84.0, header.mid_y(), Face::Bold, 13.5, GOLD, 0.14, TextAlign::Left, 1.0);
        let (ticker_left, ticker_right) = (360.0, layout.width - 404.0);
        let ticker = self.fit(&frame.ticker, Face::Italic, 12.5, ticker_right - ticker_left);
        self.text(list, &ticker, (ticker_left + ticker_right) / 2.0, header.mid_y(), Face::Italic, 12.5, LIMESTONE, centred());
        self.button(list, deco, layout.header_button(2), "GALLERY", ids::GALLERY, true, false);
        self.button(list, deco, layout.header_button(1), "JOURNAL", ids::JOURNAL, true, false);
        self.button(list, deco, layout.header_button(0), "SETTINGS", ids::SETTINGS, true, false);
    }

    fn banner(&self, list: &mut DrawList, deco: &mut dyn DecoDrawer, layout: TableLayout, session: &TableSession) {
        let Some(season) = session.banner_season() else { return };
        let r = layout.season_banner();
        deco.fill(list, "deco-season-banner", r, 1.0, 0.0);
        list.rectangle(r.mid_x(), r.mid_y(), r.width() * 0.72, r.height() - 14.0, Color::from_rgba(12, 20, 38, 225), RectangleOptions::default());
        let state = session.engine().state();
        let line = self.fit(&crate::cards::banner_line(season, state.seed()), Face::Bold, 15.0, r.width() * 0.7);
        self.tracked(list, &line, r.mid_x(), r.top + 20.0, Face::Bold, 15.0, LIMESTONE, 0.05, TextAlign::Center, 1.0);
        let sub = format!(
            "SEASON {} OF {} · {} · {}",
            state.season_index() + 1,
            state.season_count(),
            season.director,
            goddesstemplediscovery_rules::editions::effect_line(season)
        );
        let sub = self.fit(&sub, Face::Italic, 11.0, r.width() * 0.7);
        self.text(list, &sub, r.mid_x(), r.top + 42.0, Face::Italic, 11.0, GOLD, centred());
    }

    fn ribbons(&self, list: &mut DrawList, deco: &mut dyn DecoDrawer, layout: TableLayout, session: &TableSession) {
        let state = session.engine().state();
        let scores = session.engine().final_scores();
        let count = state.teams().len();
        for (i, team) in state.teams().iter().enumerate() {
            let r = layout.ribbon(i, count);
            let current = !state.is_game_over() && state.current_team_index() == i;
            let score = scores.iter().find(|s| s.team_name == team.name()).map_or(0, |s| s.total);
            self.ribbon(list, deco, r, team, score, current);
        }
    }

    fn temperament(t: Temperament) -> &'static str {
        match t {
            Temperament::DeepDigger => "DEEP DIGGER",
            Temperament::Scholar => "SCHOLAR",
            Temperament::Surveyor => "SURVEYOR",
        }
    }

    fn ribbon(&self, list: &mut DrawList, deco: &mut dyn DecoDrawer, r: Rect, team: &TeamState, score: i32, current: bool) {
        const STEP: f32 = 7.0;
        let radius = r.height() / 2.0 + 1.0;
        let socket_x = r.left + radius + 1.0;
        let band_left = socket_x;
        let band_right = r.right - 2.0 * STEP;
        if current {
            list.rectangle(r.mid_x(), r.mid_y(), r.width() + 8.0, r.height() + 6.0, Color::from_rgba(217, 164, 65, 60), RectangleOptions { stroke: GOLD, stroke_width: 2.0, corner_radius: 4.0, ..RectangleOptions::default() });
        }
        rect_fill(list, Rect::new(band_left, r.top + 2.0, band_right, r.bottom - 2.0), NIGHT, INK, 1.5, 0.0, 1.0);
        rect_fill(list, Rect::new(band_right - 1.0, r.top + 7.0, band_right + STEP, r.bottom - 7.0), NIGHT, Color::TRANSPARENT, 0.0, 0.0, 1.0);
        rect_fill(list, Rect::new(band_right + STEP - 1.0, r.top + 12.0, r.right, r.bottom - 12.0), NIGHT, Color::TRANSPARENT, 0.0, 0.0, 1.0);
        rect_fill(list, Rect::new(band_left, r.top + 5.0, band_right - 3.0, r.top + 6.2), GOLD, Color::TRANSPARENT, 0.0, 0.0, 1.0);
        rect_fill(list, Rect::new(band_left, r.bottom - 6.2, band_right - 3.0, r.bottom - 5.0), GOLD, Color::TRANSPARENT, 0.0, 0.0, 1.0);
        rect_fill(list, Rect::new(band_right + STEP - 4.0, r.top + 14.0, band_right + STEP - 2.8, r.bottom - 14.0), GOLD, Color::TRANSPARENT, 0.0, 0.0, 1.0);
        list.circle(socket_x, r.mid_y(), radius, GOLD, CircleOptions { stroke: INK, stroke_width: 1.5, alpha: 1.0 });
        list.circle(socket_x, r.mid_y(), radius - 4.0, colour(&team.profile().colour), CircleOptions { stroke: GOLD_DEEP, stroke_width: 1.0, alpha: 1.0 });
        if !team.profile().art_key.is_empty() {
            let emblem = (radius - 6.0) * 2.0;
            Self::fit_deco(deco, list, &team.profile().art_key, socket_x, r.mid_y(), emblem, emblem);
        }
        let text_left = socket_x + radius + 10.0;
        let room = band_right - 10.0 - text_left;
        let team_name = team.name().to_uppercase();
        let temperament = (team.kind() == SeatKind::Computer).then(|| Self::temperament(team.temperament()));
        let mut name_line = match temperament {
            None => team_name.clone(),
            Some(t) => format!("{team_name}  ·  {t}"),
        };
        let mut tag = None;
        if temperament.is_some() && self.measure(&name_line, Face::Bold, 10.5, 0.0) > room {
            name_line = team_name;
            tag = temperament;
        }
        let name_size = self.shrink(&name_line, Face::Bold, 10.5, 7.5, room, 0.0);
        self.text(list, &name_line, text_left, r.top + 14.0, Face::Bold, name_size, if current { GOLD } else { LIMESTONE }, left());
        let stars = (team.star_count() > 0).then(|| team.star_count().to_string());
        let full = format!(
            "{score} PTS · {} WORKERS · {} SPEC · {} REPORTS{}",
            team.workers(),
            team.specialists().len(),
            team.reports().len(),
            stars.as_ref().map(|s| format!(" · STARS {s}")).unwrap_or_default()
        );
        let brief = format!(
            "{score} PTS · {} WRK · {} SPEC · {} RPT{}",
            team.workers(),
            team.specialists().len(),
            team.reports().len(),
            stars.as_ref().map(|s| format!(" · STAR {s}")).unwrap_or_default()
        );
        let stats = if self.measure(&full, Face::Regular, 10.0, 0.0) <= room { full } else { brief };
        let stats_size = self.shrink(&stats, Face::Regular, 10.0, 8.0, room, 0.0);
        self.text(list, &stats, text_left, r.top + 29.0, Face::Regular, stats_size, MUTED, left());
        if let Some(tag) = tag {
            let tag_left = text_left + self.measure(&stats, Face::Regular, stats_size, 0.0) + 8.0;
            if tag_left + self.measure(tag, Face::Bold, 7.5, 0.08) <= text_left + room {
                self.tracked(list, tag, tag_left, r.top + 29.0, Face::Bold, 7.5, GOLD_DEEP, 0.08, TextAlign::Left, 1.0);
            }
        }
        let used = self
            .measure(&name_line, Face::Bold, name_size, 0.0)
            .max(self.measure(&stats, Face::Regular, stats_size, 0.0) + tag.map_or(0.0, |t| self.measure(t, Face::Bold, 7.5, 0.08) + 8.0));
        let free = band_right - 10.0 - (text_left + used);
        if free >= 42.0 {
            for k in 0..3 {
                let x = band_right - 14.0 - k as f32 * 9.0;
                list.rectangle(x, r.mid_y() - 3.5, 9.0, 2.2, GOLD, RectangleOptions { rotation: 45.0, ..RectangleOptions::default() });
                list.rectangle(x, r.mid_y() + 3.5, 9.0, 2.2, GOLD, RectangleOptions { rotation: -45.0, ..RectangleOptions::default() });
            }
        }
    }

    fn slot_labels(&self, list: &mut DrawList, deco: &mut dyn DecoDrawer, layout: TableLayout, session: &TableSession, controls: &PlayerControls, frame: &HudFrame) {
        let engine = session.engine();
        let choice = if frame.is_human_turn { controls.choice(engine) } else { None };
        for (slot, label) in session.slot_labels().iter().enumerate() {
            let r = layout.site_label(slot);
            let Some(label) = label else {
                self.text(list, "THE TELL IS EMPTY", r.mid_x(), r.top + 12.0, Face::Italic, 9.5, MUTED, centred());
                continue;
            };
            let size = self.shrink(&label.short_layer, Face::Bold, 9.0, 7.0, r.width() - 4.0, 0.02);
            self.tracked(list, &label.short_layer, r.mid_x(), r.top + 9.0, Face::Bold, size, GOLD, 0.02, TextAlign::Center, 1.0);
            let period = if label.short_period.is_empty() { &label.period } else { &label.short_period };
            if self.measure(period, Face::Italic, 9.5, 0.0) <= r.width() {
                self.text(list, period, r.mid_x(), r.top + 24.0, Face::Italic, 9.5, LIMESTONE, centred());
            }
            self.tracked(list, &format!("DIG {} · {} PTS", label.dig_number, label.points), r.mid_x(), r.top + 40.0, Face::Bold, 11.0, LIMESTONE, 0.06, TextAlign::Center, 1.0);
            if label.is_starred {
                Self::fit_deco(deco, list, "deco-star-medallion", r.mid_x(), r.top + 56.0, 18.0, 18.0);
            }
            if let Some(choice) = choice {
                let preview = engine.preview_dig(slot, choice, controls.workers, controls.tablet_id.as_deref());
                let c = layout.site_slot_centre(slot);
                let hint = if preview.can_dig { "REACHES".to_string() } else { format!("NEEDS {}", preview.needed - preview.total) };
                list.rectangle(c.x, c.y - 95.0, 84.0, 18.0, if preview.can_dig { GOLD } else { Color::from_rgba(40, 30, 30, 220) }, RectangleOptions { stroke: GOLD, stroke_width: 1.0, corner_radius: 3.0, ..RectangleOptions::default() });
                self.tracked(list, &hint, c.x, c.y - 95.0, Face::Bold, 9.5, if preview.can_dig { INK } else { LIMESTONE }, 0.08, TextAlign::Center, 1.0);
                if preview.can_dig {
                    list.rectangle(c.x, c.y, layout::SITE_CARD.width + 10.0, layout::SITE_CARD.height + 10.0, Color::TRANSPARENT, RectangleOptions { stroke: GOLD, stroke_width: 2.5, corner_radius: 6.0, ..RectangleOptions::default() });
                }
            }
        }
        let tell = layout.tell_centre();
        self.tracked(list, &format!("THE TELL · {}", engine.state().site_deck_count()), tell.x, tell.y + 100.0, Face::Bold, 9.5, GOLD, 0.08, TextAlign::Center, 1.0);
    }

    fn expedition(&self, list: &mut DrawList, layout: TableLayout, session: &TableSession) {
        let engine = session.engine();
        for slot in 0..game_rules::EXPEDITION_ROW_SIZE {
            let Some(card) = &engine.state().expedition_row()[slot] else { continue };
            let c = layout.expedition_centre(slot);
            self.tracked(list, &role_name(card.role).to_uppercase(), c.x, c.y + 96.0, Face::Bold, 8.4, GOLD, 0.05, TextAlign::Center, 1.0);
            self.tracked(list, &format!("COST {}", n(engine.recruit_cost(slot))), c.x, c.y + 114.0, Face::Bold, 10.5, LIMESTONE, 0.08, TextAlign::Center, 1.0);
        }
        let plate = layout.expedition_plate();
        self.tracked(list, "THE EXPEDITION ROW", plate.mid_x(), plate.bottom - 16.0, Face::Bold, 10.0, GOLD_DEEP, 0.18, TextAlign::Center, 1.0);
        let t = layout.tablet_deck_centre();
        self.tracked(list, &format!("TABLETS · {}", engine.state().tablet_deck_count()), t.x, t.y + 88.0, Face::Bold, 9.5, GOLD, 0.08, TextAlign::Center, 1.0);
    }

    fn dice(&self, list: &mut DrawList, table: &TableSnapshot, session: &TableSession, controls: &PlayerControls) {
        let state = session.engine().state();
        if state.dice().is_empty() || session.dice_in_play() != state.dice().len() {
            return;
        }
        for i in 0..session.dice_in_play() {
            let Some(c) = table.die_centres.get(i).copied() else { continue };
            let choice = PlayerControls::choice_of(session.engine(), i);
            let kept = state.chosen_dice().contains(&i);
            let mut label = if !kept { "ASIDE".to_string() } else if state.chosen_dice()[0] == i { "A".to_string() } else { "B".to_string() };
            if kept && choice.is_none() && state.phase() == GamePhase::Spend {
                list.circle(c.x, c.y, layout::DIE_SIZE * 0.52, Color::from_rgba(8, 12, 24, 170), CircleOptions::default());
                label += " SPENT";
            } else if !kept {
                list.circle(c.x, c.y, layout::DIE_SIZE * 0.52, Color::from_rgba(8, 12, 24, 130), CircleOptions::default());
            }
            if controls.selected_dice().contains(&i) {
                list.circle(c.x, c.y, layout::DIE_SIZE * 0.62, Color::TRANSPARENT, CircleOptions { stroke: GOLD, stroke_width: 3.0, alpha: 1.0 });
            }
            self.tracked(list, &label, c.x, c.y + 46.0, Face::Bold, 8.0, if choice.is_some() { GOLD } else { MUTED }, 0.06, TextAlign::Center, 1.0);
        }
    }

    fn preview(&self, list: &mut DrawList, layout: TableLayout, session: &TableSession, controls: &PlayerControls, frame: &HudFrame) {
        let b = layout.preview_box();
        let engine = session.engine();
        let state = engine.state();
        if !frame.is_human_turn || state.phase() != GamePhase::Spend {
            return;
        }
        let line = match controls.choice(engine) {
            None => "CLICK A DIE, OR BOTH FOR THEIR SUM".to_string(),
            Some(choice) => match controls.hover_slot.filter(|s| state.site_row()[*s].is_some()) {
                Some(slot) => {
                    let p = engine.preview_dig(slot, choice, controls.workers, controls.tablet_id.as_deref());
                    format!("TOTAL {} OF {}{}", p.total, p.needed, if p.modifiers.is_empty() { String::new() } else { format!(" · {}", p.modifiers.join(", ")) })
                }
                None => format!(
                    "{} SELECTED: {}",
                    match choice {
                        DiceChoice::Both => "BOTH DICE",
                        DiceChoice::DieA => "DIE A",
                        DiceChoice::DieB => "DIE B",
                    },
                    controls.choice_value(engine)
                ),
            },
        };
        let line = self.fit(&line, Face::Bold, 9.5, b.width());
        self.text(list, &line, b.mid_x(), b.top + 8.0, Face::Bold, 9.5, LIMESTONE, centred());
        let team = state.current_team();
        let y = b.top + 30.0;
        self.small_button(list, Rect::create(b.left + 4.0, y - 11.0, 30.0, 22.0), "−", ids::WORKERS_DOWN, controls.workers > 0);
        self.text(list, &format!("{} OF {} WORKERS", controls.workers, team.workers()), b.left + 92.0, y, Face::Bold, 9.5, GOLD, centred());
        self.small_button(list, Rect::create(b.left + 150.0, y - 11.0, 30.0, 22.0), "+", ids::WORKERS_UP, controls.workers < team.workers());
        let tablet = controls.tablet_id.as_ref().and_then(|id| team.tablets().iter().find(|t| &t.id == id));
        self.text(list, if tablet.is_none() { "NO TABLET" } else { "TABLET +2" }, b.right - 30.0, y, Face::Bold, 9.0, if tablet.is_none() { MUTED } else { GOLD }, centred());
    }

    #[allow(clippy::too_many_arguments)]
    fn buttons(&self, list: &mut DrawList, deco: &mut dyn DecoDrawer, layout: TableLayout, session: &TableSession, table: &TableSnapshot, controls: &PlayerControls, frame: &HudFrame) {
        let engine = session.engine();
        let human = frame.is_human_turn && !table.busy;
        let legal = if human { engine.legal_actions() } else { Vec::new() };
        if controls.mode == ControlMode::Publish {
            let preview = engine.preview_report(controls.publish_selection());
            let label = if controls.publish_selection().is_empty() { "PICK FINDS".to_string() } else { format!("PUBLISH {} · {} PTS", controls.publish_selection().len(), preview.points) };
            self.button(list, deco, layout.button(0), &label, ids::CONFIRM, human && preview.can_publish, true);
            self.button(list, deco, layout.button(1), "CANCEL", ids::CANCEL, true, false);
            return;
        }
        if controls.mode == ControlMode::Survey {
            self.button(list, deco, layout.button(0), "PICK A TRENCH", ids::SURVEY, false, true);
            self.button(list, deco, layout.button(1), "CANCEL", ids::CANCEL, true, false);
            return;
        }
        let state = engine.state();
        let rolling = matches!(state.phase(), GamePhase::AwaitRoll | GamePhase::SeasonStart);
        let any = |f: fn(&GameAction) -> bool| legal.iter().any(f);
        self.button(list, deco, layout.button(0), "ROLL", ids::ROLL, any(|a| matches!(a, GameAction::Roll)), rolling && human);
        self.button(list, deco, layout.button(1), "END TURN", ids::END_TURN, any(|a| matches!(a, GameAction::EndTurn)), !rolling && human);
        self.button(list, deco, layout.button(2), "STUDY", ids::STUDY, any(|a| matches!(a, GameAction::Study { .. })), false);
        self.button(list, deco, layout.button(3), if engine.free_survey_available() { "SURVEY · FREE" } else { "SURVEY" }, ids::SURVEY, any(|a| matches!(a, GameAction::Survey { .. })), false);
        self.button(list, deco, layout.button(4), "PUBLISH", ids::PUBLISH, any(|a| matches!(a, GameAction::Publish { .. })), false);
        self.button(list, deco, layout.button(5), "RE-ROLL", ids::REROLL, any(|a| matches!(a, GameAction::Reroll { .. })), false);
        if !state.is_game_over() {
            let team = state.current_team();
            let who = if team.kind() == SeatKind::Computer { "THE COMPUTER PLAYS" } else { "YOUR TURN" };
            let column = layout.button_column();
            self.tracked(list, who, column.mid_x(), layout.button(6).mid_y() - 6.0, Face::Bold, 10.0, GOLD, 0.12, TextAlign::Center, 1.0);
            let name = self.fit(team.name(), Face::Italic, 11.0, column.width());
            self.text(list, &name, column.mid_x(), layout.button(6).mid_y() + 12.0, Face::Italic, 11.0, LIMESTONE, centred());
        }
    }

    fn bottom(&self, list: &mut DrawList, layout: TableLayout, session: &TableSession) {
        let state = session.engine().state();
        let shelf = layout.shelf_bounds();
        let band = layout.bottom_band();
        self.tracked(list, "SPECIALISTS", shelf.mid_x(), band.top + 14.0, Face::Bold, 8.5, GOLD_DEEP, 0.16, TextAlign::Center, 1.0);
        let count = state.teams().len();
        let text_offset = layout::SMALL_CARD.width + 14.0;
        let room = layout.report_cell(0, count).width() - text_offset - 6.0;
        let longest = state.teams().iter().map(|t| t.name()).max_by(|a, b| self.measure(a, Face::Bold, 10.0, 0.0).total_cmp(&self.measure(b, Face::Bold, 10.0, 0.0))).unwrap_or("");
        let name_size = self.shrink(longest, Face::Bold, 10.0, 6.5, room, 0.0);
        for (i, team) in state.teams().iter().enumerate() {
            let cell = layout.report_cell(i, count);
            let x = cell.left + text_offset;
            let y = layout.report_centre(i, count).y;
            self.text(list, team.name(), x, y - 14.0, Face::Bold, name_size, LIMESTONE, left());
            list.rectangle(x + 4.0, y - 2.0, 8.0, 8.0, colour(&team.profile().colour), RectangleOptions::default());
            let reports = team.reports().len();
            let points: i32 = team.reports().iter().map(|r| r.points).sum();
            let line = format!("{reports} {} · {points} PTS", if reports == 1 { "REPORT" } else { "REPORTS" });
            let size = self.shrink(&line, Face::Regular, 9.0, 7.0, room - 14.0, 0.0);
            self.text(list, &line, x + 14.0, y - 1.0, Face::Regular, size, MUTED, left());
        }
        self.tracked(list, "FAVORS", layout.favor_deck_centre().x - 50.0, band.top + 14.0, Face::Bold, 8.5, GOLD_DEEP, 0.16, TextAlign::Center, 1.0);
    }

    fn prompt(&self, list: &mut DrawList, layout: TableLayout, frame: &HudFrame) {
        if frame.prompt.trim().is_empty() {
            return;
        }
        let plate = layout.hand_plate();
        let line = self.fit(&frame.prompt, Face::Italic, 11.5, plate.width() - 40.0);
        self.text(list, &line, plate.mid_x(), plate.bottom - 12.0, Face::Italic, 11.5, GOLD, centred());
    }

    fn preparation(&self, list: &mut DrawList, deco: &mut dyn DecoDrawer, layout: TableLayout, progress: f64) {
        let cx = layout.centre_x();
        let r = Rect::create(cx - 300.0, 330.0, 600.0, 120.0);
        rect_fill(list, r, Color::from_rgba(8, 13, 26, 240), GOLD, 1.5, 0.0, 1.0);
        Self::corners(deco, list, r, 26.0);
        let percent = (progress.clamp(0.0, 1.0) * 100.0).round() as i64;
        self.tracked(list, &format!("PREPARING THE CARDS · {percent}%"), cx, 365.0, Face::Bold, 15.0, LIMESTONE, 0.1, TextAlign::Center, 1.0);
        list.rectangle(cx, 405.0, 520.0, 12.0, Color::from_rgba(42, 75, 141, 160), RectangleOptions { stroke: GOLD_DEEP, stroke_width: 1.0, ..RectangleOptions::default() });
        let filled = progress.clamp(0.0, 1.0) as f32 * 520.0;
        if filled > 0.0 {
            list.rectangle(cx - 260.0 + filled / 2.0, 405.0, filled, 12.0, GOLD, RectangleOptions::default());
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn button(&self, list: &mut DrawList, deco: &mut dyn DecoDrawer, r: Rect, label: &str, id: &str, enabled: bool, primary: bool) {
        deco.fill(list, if primary && enabled { "deco-button-plate-active" } else { "deco-button-plate" }, r, if enabled { 1.0 } else { 0.45 }, 0.0);
        let mut size = 11.5;
        while size > 8.0 && self.measure(label, Face::Bold, size, 0.1) > r.width() - 34.0 {
            size -= 0.5;
        }
        self.tracked(list, label, r.mid_x(), r.mid_y(), Face::Bold, size, if primary && enabled { NIGHT } else { LIMESTONE }, 0.1, TextAlign::Center, if enabled { 1.0 } else { 0.5 });
        if enabled {
            list.hit_region(r.mid_x(), r.mid_y(), r.width(), r.height(), id);
        }
    }

    fn small_button(&self, list: &mut DrawList, r: Rect, label: &str, id: &str, enabled: bool) {
        rect_fill(list, r, Color::from_rgba(22, 33, 58, 240), GOLD, 1.2, 2.0, if enabled { 1.0 } else { 0.45 });
        self.tracked(list, label, r.mid_x(), r.mid_y(), Face::Bold, if label.chars().count() <= 2 { 13.0 } else { 10.0 }, GOLD, 0.1, TextAlign::Center, if enabled { 1.0 } else { 0.5 });
        if enabled {
            list.hit_region(r.mid_x(), r.mid_y(), r.width(), r.height(), id);
        }
    }
}

#[cfg(test)]
pub(crate) mod testing {
    //! Stand-ins: text 0.6 em a character; a Deco drawer that records what it was asked to draw.
    use super::*;

    pub(crate) struct Even;
    impl TextMeasure for Even {
        fn width(&self, _: Face, text: &str, size: f32) -> f32 {
            text.chars().count() as f32 * size * 0.6
        }
    }

    #[derive(Default)]
    pub(crate) struct Recording {
        pub(crate) drawn: Vec<String>,
    }
    impl DecoDrawer for Recording {
        fn fill(&mut self, _: &mut DrawList, key: &str, _: Rect, _: f32, _: f32) {
            self.drawn.push(key.to_string());
        }
        fn size_of(&self, _: &str) -> Option<(f32, f32)> {
            Some((100.0, 100.0))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testing::{Even, Recording};
    use super::*;
    use crate::session::tests_support::started_human;

    #[test]
    fn the_buttons_follow_the_legal_actions_of_a_human_turn() {
        let (session, table) = started_human(2718);
        let mut list = DrawList::new();
        let mut deco = Recording::default();
        let frame = HudFrame { is_human_turn: true, ..HudFrame::default() };

        HudPainter::new(&Even).paint_over(&mut list, &mut deco, &TableSnapshot::of(&table, &session), Some(&session), &PlayerControls::new(), &frame, session.layout());
        let snap = list.publish();

        assert!(snap.hit_region(ids::ROLL).is_some(), "a human turn starts by rolling");
        assert!(snap.hit_region(ids::END_TURN).is_none());
        assert!(snap.hit_region(ids::JOURNAL).is_some() && snap.hit_region(ids::SETTINGS).is_some() && snap.hit_region(ids::GALLERY).is_some());
        assert!(deco.drawn.iter().any(|k| k == "deco-button-plate-active"));
    }

    #[test]
    fn a_computer_turn_offers_no_action_button() {
        let (session, table) = started_human(2718);
        let mut list = DrawList::new();
        let frame = HudFrame { is_human_turn: false, ..HudFrame::default() };

        HudPainter::new(&Even).paint_over(&mut list, &mut Recording::default(), &TableSnapshot::of(&table, &session), Some(&session), &PlayerControls::new(), &frame, session.layout());
        let snap = list.publish();

        assert!(snap.hit_region(ids::ROLL).is_none());
        assert!(snap.hit_region(ids::SETTINGS).is_some());
    }

    #[test]
    fn the_board_tiles_the_table_and_draws_the_plates_in_a_game() {
        let mut list = DrawList::new();
        let mut deco = Recording::default();

        HudPainter::new(&Even).paint_under(&mut list, &mut deco, TableLayout::new(1280.0), true);

        assert_eq!(deco.drawn.iter().filter(|k| *k == "deco-board-tile").count(), 7 * 4);
        assert_eq!(deco.drawn.iter().filter(|k| *k == SLOT_PLATE_WITHOUT_LABEL).count(), 5);
    }

    #[test]
    fn tracked_text_is_drawn_a_character_at_a_time() {
        let mut list = DrawList::new();
        HudPainter::new(&Even).tracked(&mut list, "AB C", 0.0, 0.0, Face::Bold, 10.0, GOLD, 0.1, TextAlign::Left, 1.0);
        assert_eq!(list.count(), 3);
    }
}
