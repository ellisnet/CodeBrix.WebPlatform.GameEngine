//! THE FORTUNE TABLE: a small game and a gallery on the CardsAndDice crate, after the desktop sample of the same
//! name. Seven tables - traditional playing cards, minimal playing cards, the tarot, the ELEMENTS (two decks of
//! cards COMPOSED by the game with the CardsAndDice crate's `CardComposer`, see `elements`), dice, a gallery of every
//! SVG artwork, and a dealer table with three players and a free board - and the footer's sound, motion and speed
//! settings. Everything on the canvas is drawn by the game itself (the engine ships no widgets): its buttons are
//! hit regions of its draw list, clicked with the mouse or tapped.
//!
//! Deal, click cards to KEEP, then replace the others once or bank the score; roll dice, click to HOLD, reroll once
//! or bank. Drag cards between areas (or anywhere on the dealer's free board), right-click or long-press a card to
//! inspect it at a larger size. Card values are simple demo rules: ranks 1 to 13, the tarot cycling 1 to 13, dice
//! the sum of their faces.
//!
//! THE ARTWORK. A table's cards are fetched (by the page, with the generated client of the backend's file source)
//! when the table is first chosen - the tarot's 82 MB only when the TAROT table is - and then drawn into textures over
//! the next frames; an action asked for before they are ready waits, with a progress bar, and starts by itself.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

use codebrix_gameengine::draw::{DrawImageFit, DrawList, RectangleOptions, TextAlign, TextOptions};
use codebrix_gameengine::engine::StartAction;
use codebrix_gameengine::ids::FontKey;
use codebrix_gameengine::input::mouse::{MouseButton, MouseEventKind};
use codebrix_gameengine::math::{Color, SizeF, Vector2};
use codebrix_gameengine::presentation::RenderResolution;
use codebrix_gameengine::{Engine, EngineConfiguration, FrameTime, Game};
use codebrix_gameengine_cardsanddice::artwork::PreparationId;
use codebrix_gameengine_cardsanddice::browser::{AttachOptions, CardsAndDice, CardsArtwork};
use codebrix_gameengine_cardsanddice::cards::{BuiltInDecks, DeckOptions, PlayingCardTheme, PlayingCardsOptions, TarotOptions};
use codebrix_gameengine_cardsanddice::table::{AreaId, CardSelectionMode, DealAnimation, DealOptions, DealSequenceId, DealStyle, DealToOptions, TableEvent};
use codebrix_gameengine_cardsanddice::{AssetCatalog, CardDefinition, CardId, CardLayout, CardPose, CardsAndDiceTable, DeckId, Die, PileId, RectangleF, SeededRandom};

use crate::elements::{self, ComposedSummary};
use crate::web;

/// The table's size (table units are playfield pixels).
pub const WIDTH: f32 = 1280.0;
/// The table's height.
pub const HEIGHT: f32 = 800.0;
const CX: f32 = WIDTH / 2.0;
/// The id of the opening screen's Continue button (the start action).
pub const CONTINUE: &str = "continue";
/// The font key the game adds (Roboto, compiled into the frontend).
pub const FONT: &str = "ui";
/// The tables, by index.
pub const MODES: [&str; 7] = ["CLASSIC", "MINIMAL", "TAROT", "ELEMENTS", "DICE", "GALLERY", "DEALER"];
/// The CLASSIC table.
pub const CLASSIC: usize = 0;
/// The MINIMAL table.
pub const MINIMAL: usize = 1;
/// The TAROT table.
pub const TAROT: usize = 2;
/// The ELEMENTS table (composed cards: "Flame & tide", with "Stone & sky" as a second deck).
pub const ELEMENTS: usize = 3;
/// The DICE table.
pub const DICE: usize = 4;
/// The GALLERY.
pub const GALLERY: usize = 5;
/// The DEALER table.
pub const DEALER: usize = 6;
/// Artwork per gallery page.
pub const GALLERY_PAGE: usize = 24;
const DICE_SETS: [&str; 4] = ["5 × D6", "POLYHEDRAL", "5 × D7", "PERCENTILE"];

const GOLD: Color = Color::rgb(0xdf, 0xbb, 0x70);
const CREAM: Color = Color::rgb(0xf3, 0xea, 0xd4);
const MUTED: Color = Color::rgb(0x91, 0xaa, 0xa9);
const FELT: Color = Color::rgb(0x10, 0x29, 0x2d);
const BAR: Color = Color::rgb(0x10, 0x25, 0x2c);

/// The engine's configuration: a fixed 1280 x 800 playfield, letterboxed, waiting for the Continue click.
pub fn configuration() -> EngineConfiguration {
    let mut config = EngineConfiguration::default();
    config.render_resolution = RenderResolution::Fixed { width: WIDTH as u32, height: HEIGHT as u32 };
    config.clear_color = Color::rgb(3, 11, 18);
    config.start_gate.hit_region = Some(CONTINUE.to_string());
    config
}

/// Documents the game wants the page to fetch (each request a list of catalog keys).
#[derive(Clone, Default)]
pub struct Loads(Rc<RefCell<VecDeque<Vec<String>>>>);

impl Loads {
    /// Asks for keys.
    pub fn ask(&self, keys: Vec<String>) {
        if !keys.is_empty() {
            self.0.borrow_mut().push_back(keys);
        }
    }

    /// The next request.
    pub fn take(&self) -> Option<Vec<String>> {
        self.0.borrow_mut().pop_front()
    }
}

/// What a deferred action is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum After {
    /// The main button (deal, replace, roll ...).
    Act,
    /// DEAL 3 EACH.
    DealPlayers,
    /// DEAL TO A POINT.
    DealPoint,
}

/// When things happened (performance.now() milliseconds), for the walkthrough's timings.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Timing {
    /// When the table was set up.
    pub setup_at: f64,
    /// When every document of the table's decks was read (fetched and parsed).
    pub documents_at: Option<f64>,
    /// When the first artwork was drawn on the table from its texture.
    pub first_artwork_at: Option<f64>,
    /// When the first card FACE was drawn on the table from its texture.
    pub first_face_at: Option<f64>,
    /// When every texture of the table's decks was drawn (the preparation completed).
    pub textures_at: Option<f64>,
    /// Frames from the setup to the preparation's end.
    pub frames_to_textures: u64,
}

#[derive(Clone, Copy, Default)]
struct Rules {
    mode: usize,
    stage: u8,
    hand: Option<PileId>,
    draw: Option<PileId>,
}

/// The game.
pub struct FortuneTable {
    /// The attached table, its artwork and its cache.
    pub cards: CardsAndDice,
    loads: Loads,
    catalog: Option<Rc<AssetCatalog>>,
    hud: DrawList,
    /// The table shown (an index of [`MODES`]).
    pub mode: usize,
    /// 0 before the first deal or roll, 1 choosing, 2 finished.
    pub stage: u8,
    /// The round (seeds the decks).
    pub round: u32,
    /// The score shown.
    pub score: i32,
    /// The gallery's page.
    pub gallery_page: usize,
    /// The dice set (an index of the four sets).
    pub dice_set: usize,
    /// The table's deck.
    pub deck: Option<DeckId>,
    /// The hand.
    pub hand: Option<PileId>,
    /// The ELEMENTS table's second deck ("Stone & sky").
    pub bonus_deck: Option<DeckId>,
    /// The ELEMENTS table's bonus row.
    pub bonus: Option<PileId>,
    /// The composed element cards (the page composes them at start-up).
    pub elements: Vec<ComposedSummary>,
    /// The hand's area.
    pub hand_area: Option<AreaId>,
    /// The discard pile's area.
    pub discard_area: Option<AreaId>,
    /// The deck's area.
    pub stock_area: Option<AreaId>,
    /// The dealer table's players.
    pub players: Vec<AreaId>,
    /// The dealer table's free board.
    pub board: Option<AreaId>,
    /// The dealer table's last deal.
    pub dealer_sequence: Option<DealSequenceId>,
    deal_after_shuffle: bool,
    /// The preparation of the table's textures.
    pub preparation: Option<PreparationId>,
    /// The keys the table needs, while their documents are being fetched.
    pub pending_keys: Option<Vec<String>>,
    /// Every artwork key of the table's decks.
    pub deck_keys: Vec<String>,
    after: Option<After>,
    /// The line under the table.
    pub message: String,
    /// The artwork shown in the inspector.
    pub inspect: Option<String>,
    rules: Rc<Cell<Rules>>,
    /// When things happened.
    pub timing: Timing,
    /// The font is in (the page sets it).
    pub font_ready: bool,
    /// The start action, once it happened.
    pub started: Option<StartAction>,
    /// The hit regions clicked, in order (the walkthrough reads them).
    pub clicks: Vec<String>,
    frames: u64,
    setup_frame: u64,
}

impl FortuneTable {
    /// The game before the start: the CLASSIC table is set up when the catalog is in.
    pub fn new(artwork: CardsArtwork, loads: Loads) -> FortuneTable {
        let mut table = CardsAndDiceTable::new(Some(2718));
        table.selection_mode = CardSelectionMode::Multiple;
        table.label_font = Some(FONT.to_string());
        let rules = Rc::new(Cell::new(Rules::default()));
        let r = rules.clone();
        table.set_can_select(Some(Box::new(move |world, card| {
            let r = r.get();
            let pile = world.card(card).and_then(|c| c.pile());
            (r.mode == DEALER && pile != r.draw) || (r.stage == 1 && pile.is_some() && pile == r.hand)
        })));
        let r = rules.clone();
        table.set_can_drag(Some(Box::new(move |world, card| world.card(card).and_then(|c| c.pile()) != r.get().draw)));
        let cards = CardsAndDice::attach(table, artwork, AttachOptions::default());
        FortuneTable {
            cards,
            loads,
            catalog: None,
            hud: DrawList::new(),
            mode: CLASSIC,
            stage: 0,
            round: 1,
            score: 0,
            gallery_page: 0,
            dice_set: 0,
            deck: None,
            hand: None,
            bonus_deck: None,
            bonus: None,
            elements: Vec::new(),
            hand_area: None,
            discard_area: None,
            stock_area: None,
            players: Vec::new(),
            board: None,
            dealer_sequence: None,
            deal_after_shuffle: false,
            preparation: None,
            pending_keys: None,
            deck_keys: Vec::new(),
            after: None,
            message: String::new(),
            inspect: None,
            rules,
            timing: Timing::default(),
            font_ready: false,
            started: None,
            clicks: Vec::new(),
            frames: 0,
            setup_frame: 0,
        }
    }

    /// Gives the game the catalog (the page fetched it); the first table is set up at the start action (so that the
    /// walkthrough's first timings run from the Continue click: fetching, reading and drawing the deck).
    pub fn set_catalog(&mut self, catalog: Rc<AssetCatalog>) {
        self.catalog = Some(catalog);
        if self.started.is_some() {
            self.setup();
        }
    }

    /// Whether the catalog is in.
    pub fn has_catalog(&self) -> bool {
        self.catalog.is_some()
    }

    /// The published HUD (its hit regions: where the buttons are).
    pub fn hud(&self) -> &DrawList {
        &self.hud
    }

    /// Every SVG key of the catalog, in key order (the gallery's list).
    pub fn svg_keys(&self) -> Vec<String> {
        self.catalog.as_ref().map(|c| c.all().iter().filter(|e| e.key.ends_with(".svg")).map(|e| e.key.clone()).collect()).unwrap_or_default()
    }

    /// The keys of the gallery's current page.
    pub fn gallery_keys(&self) -> Vec<String> {
        let all = self.svg_keys();
        let pages = all.len().div_ceil(GALLERY_PAGE).max(1);
        let page = self.gallery_page % pages;
        all.into_iter().skip(page * GALLERY_PAGE).take(GALLERY_PAGE).collect()
    }

    fn sync_rules(&self) {
        let draw = self.deck.and_then(|d| self.cards.table.cards.deck(d)).map(|d| d.draw_pile());
        self.rules.set(Rules { mode: self.mode, stage: self.stage, hand: self.hand, draw });
    }

    /// Chooses a table (as its button does).
    pub fn choose_mode(&mut self, mode: usize) {
        self.mode = mode.min(MODES.len() - 1);
        self.setup();
    }

    /// Sets the table up again for the current mode and round.
    pub fn setup(&mut self) {
        if let Some(p) = self.preparation.take() {
            self.cards.cancel_preparation(p);
        }
        self.after = None;
        self.pending_keys = None;
        self.deal_after_shuffle = false;
        self.cards.table.clear();
        self.cards.table.set_input_enabled(true);
        // The table's own generator starts again from the round and the table's settings, so that a table set up
        // again plays the same dice as before (the walkthrough's replay check).
        self.cards.table.random = SeededRandom::new(9000 + self.round as u64 * 31 + self.mode as u64 * 7 + self.dice_set as u64);
        self.deck = None;
        self.hand = None;
        self.bonus_deck = None;
        self.bonus = None;
        self.hand_area = None;
        self.discard_area = None;
        self.stock_area = None;
        self.players.clear();
        self.board = None;
        self.dealer_sequence = None;
        self.stage = 0;
        self.score = 0;
        self.inspect = None;
        self.deck_keys.clear();
        self.timing = Timing { setup_at: web::now_ms(), ..Timing::default() };
        self.setup_frame = self.frames;
        self.message = "Deal, choose cards to KEEP, then replace once or bank your score.".to_string();
        if let Err(e) = self.setup_mode() {
            self.message = format!("The table could not be set up: {e}");
        }
        self.sync_rules();
    }

    fn setup_mode(&mut self) -> Result<(), String> {
        let e = |e: codebrix_gameengine_cardsanddice::CardsError| e.to_string();
        let seed = 2718 + self.round as u64;
        match self.mode {
            GALLERY => {
                self.message = "Browse the artwork. Click an image to inspect it.".to_string();
                self.load_gallery_page();
                return Ok(());
            }
            DEALER => return self.setup_dealer(seed),
            DICE => {
                let sets: [&[u32]; 4] = [&[6, 6, 6, 6, 6], &[4, 6, 8, 12, 20], &[7, 7, 7, 7, 7], &[10, 10]];
                let sides = sets[self.dice_set];
                for (i, &n) in sides.iter().enumerate() {
                    let die = if self.dice_set == 3 {
                        if i == 0 {
                            Die::percentile_tens()
                        } else {
                            Die::percentile_units()
                        }
                    } else if self.dice_set == 0 {
                        Die::traditional()
                    } else {
                        Die::new(n).map_err(e)?
                    };
                    self.cards.table.add_die(die, Vector2::new(250.0 + i as f32 * 185.0, 380.0), Some(115.0)).map_err(e)?;
                }
                self.layout_dice();
                self.message = "Roll, click dice to HOLD, then reroll once or bank the total.".to_string();
                let keys = self.dice_keys();
                self.prepare_keys(keys);
                return Ok(());
            }
            _ => {}
        }
        let world = &mut self.cards.table.cards;
        let element_definitions = |names: [&str; 2], back: Option<&str>| -> Result<Vec<CardDefinition>, String> {
            let mut out = Vec::new();
            for name in names {
                for value in 1..=6i64 {
                    let d = CardDefinition::new(format!("{name}{value}"), format!("{name} {value}"), elements::key(name, value)).map_err(e)?.with_value(value as i32);
                    out.push(match back {
                        Some(b) => d.with_back(b),
                        None => d,
                    });
                }
            }
            Ok(out)
        };
        let deck = match self.mode {
            ELEMENTS => {
                if self.elements.is_empty() {
                    return Err("the element cards are not composed yet".to_string());
                }
                world.create_deck(element_definitions(["fire", "water"], None)?, DeckOptions { name: "Flame & tide".to_string(), seed: Some(seed), ..DeckOptions::default() }).map_err(e)?
            }
            TAROT => {
                let catalog = self.catalog.clone().ok_or("the catalog is not in yet")?;
                BuiltInDecks::tarot(world, &catalog, TarotOptions { seed: Some(seed), ..TarotOptions::default() }).map_err(e)?
            }
            _ => BuiltInDecks::playing_cards(world, PlayingCardsOptions { seed: Some(seed), theme: if self.mode == MINIMAL { PlayingCardTheme::Simple } else { PlayingCardTheme::Traditional }, ..PlayingCardsOptions::default() }).map_err(e)?,
        };
        world.shuffle_deck(deck).map_err(e)?;
        let hand = world.create_pile("Hand").map_err(e)?;
        let (draw, discard) = {
            let d = world.deck(deck).ok_or("no deck")?;
            (d.draw_pile(), d.discard_pile())
        };
        let t = &mut self.cards.table;
        let stock = t.add_area(draw, RectangleF::from_ltrb(40.0, 200.0, 220.0, 510.0), CardLayout::Stack).map_err(e)?;
        let hand_area = t.add_area(hand, RectangleF::from_ltrb(260.0, 200.0, 1030.0, 545.0), CardLayout::Fan).map_err(e)?;
        let discard_area = t.add_area(discard, RectangleF::from_ltrb(1060.0, 220.0, 1235.0, 520.0), CardLayout::Stack).map_err(e)?;
        if let Some(a) = t.area_mut(stock) {
            a.accepts_drops = false;
            a.set_card_size(SizeF::new(130.0, 208.0)).map_err(e)?;
        }
        if let Some(a) = t.area_mut(hand_area) {
            a.set_card_size(if self.mode == TAROT { SizeF::new(145.0, 243.0) } else { SizeF::new(130.0, 208.0) }).map_err(e)?;
        }
        self.deck = Some(deck);
        self.hand = Some(hand);
        self.hand_area = Some(hand_area);
        self.discard_area = Some(discard_area);
        self.stock_area = Some(stock);
        if self.mode == ELEMENTS {
            // The second deck, with the crimson back, and the bonus row it deals into.
            let world = &mut self.cards.table.cards;
            let bonus_deck = world.create_deck(element_definitions(["earth", "air"], Some("backs/crimson.svg"))?, DeckOptions { name: "Stone & sky".to_string(), seed: Some(321 + self.round as u64), ..DeckOptions::default() }).map_err(e)?;
            world.shuffle_deck(bonus_deck).map_err(e)?;
            let bonus = world.create_pile("Bonus").map_err(e)?;
            let second_draw = world.deck(bonus_deck).ok_or("no deck")?.draw_pile();
            let t = &mut self.cards.table;
            let second = t.add_area(second_draw, RectangleF::from_ltrb(40.0, 540.0, 220.0, 725.0), CardLayout::Stack).map_err(e)?;
            if let Some(a) = t.area_mut(second) {
                a.accepts_drops = false;
                a.set_card_size(SizeF::new(78.0, 125.0)).map_err(e)?;
            }
            let row = t.add_area(bonus, RectangleF::from_ltrb(1060.0, 550.0, 1235.0, 735.0), CardLayout::Row).map_err(e)?;
            t.area_mut(row).ok_or("no area")?.set_card_size(SizeF::new(78.0, 125.0)).map_err(e)?;
            self.bonus_deck = Some(bonus_deck);
            self.bonus = Some(bonus);
            let mut cards: Vec<CardId> = self.cards.table.cards.deck(deck).map(|d| d.cards().to_vec()).unwrap_or_default();
            cards.extend(self.cards.table.cards.deck(bonus_deck).map(|d| d.cards().to_vec()).unwrap_or_default());
            let keys = self.cards.table.artwork_keys_for_cards(&cards);
            self.prepare_keys(keys);
            return Ok(());
        }
        self.prepare_deck(deck);
        Ok(())
    }

    fn setup_dealer(&mut self, seed: u64) -> Result<(), String> {
        let e = |e: codebrix_gameengine_cardsanddice::CardsError| e.to_string();
        let world = &mut self.cards.table.cards;
        let deck = BuiltInDecks::playing_cards(world, PlayingCardsOptions { seed: Some(seed), ..PlayingCardsOptions::default() }).map_err(e)?;
        world.shuffle_deck(deck).map_err(e)?;
        let board_pile = world.create_pile("Free board").map_err(e)?;
        let draw = world.deck(deck).ok_or("no deck")?.draw_pile();
        let mut player_piles = Vec::new();
        for i in 0..3 {
            player_piles.push(world.create_pile(format!("Player {}", i + 1)).map_err(e)?);
        }
        let t = &mut self.cards.table;
        let card = SizeF::new(88.0, 140.0);
        let board = t.add_area(board_pile, RectangleF::from_ltrb(20.0, 170.0, WIDTH - 20.0, 650.0), CardLayout::Manual).map_err(e)?;
        t.area_mut(board).ok_or("no board")?.set_card_size(card).map_err(e)?;
        let stock = t.add_area(draw, RectangleF::from_ltrb(CX - 70.0, 240.0, CX + 70.0, 440.0), CardLayout::Stack).map_err(e)?;
        {
            let a = t.area_mut(stock).ok_or("no stock")?;
            a.set_card_size(card).map_err(e)?;
            a.accepts_drops = false;
        }
        let bounds = [RectangleF::from_ltrb(40.0, 250.0, 390.0, 450.0), RectangleF::from_ltrb(WIDTH - 390.0, 250.0, WIDTH - 40.0, 450.0), RectangleF::from_ltrb(CX - 260.0, 485.0, CX + 260.0, 650.0)];
        for (pile, b) in player_piles.into_iter().zip(bounds) {
            let a = t.add_area(pile, b, CardLayout::Fan).map_err(e)?;
            t.area_mut(a).ok_or("no area")?.set_card_size(card).map_err(e)?;
            self.players.push(a);
        }
        self.deck = Some(deck);
        self.board = Some(board);
        self.stock_area = Some(stock);
        self.message = "Click a hidden card to flip it. Select or drag revealed cards around the table.".to_string();
        self.prepare_deck(deck);
        Ok(())
    }

    fn layout_dice(&mut self) {
        let n = self.cards.table.dice().len();
        let step = 220f32.min((WIDTH - 400.0) / n.max(1) as f32);
        let ids: Vec<_> = self.cards.table.dice().iter().map(|d| d.id()).collect();
        for (i, id) in ids.into_iter().enumerate() {
            if let Some(d) = self.cards.table.die_mut(id) {
                d.center = Vector2::new(CX + (i as f32 - (n as f32 - 1.0) / 2.0) * step, 380.0);
            }
        }
    }

    fn dice_keys(&self) -> Vec<String> {
        let mut keys: Vec<String> = Vec::new();
        for d in self.cards.table.dice() {
            for f in d.die.faces() {
                if let Some(a) = &f.artwork {
                    if !keys.contains(a) {
                        keys.push(a.clone());
                    }
                }
            }
            let shape = codebrix_gameengine_cardsanddice::catalog::die_shape_key(d.die.face_count());
            if !keys.contains(&shape) {
                keys.push(shape);
            }
        }
        keys
    }

    fn prepare_deck(&mut self, deck: DeckId) {
        let cards: Vec<CardId> = self.cards.table.cards.deck(deck).map(|d| d.cards().to_vec()).unwrap_or_default();
        let keys = self.cards.table.artwork_keys_for_cards(&cards);
        self.prepare_keys(keys);
    }

    /// Fetches what is missing of `keys` (through the page), then draws their textures over the next frames.
    fn prepare_keys(&mut self, keys: Vec<String>) {
        self.deck_keys = keys.clone();
        let missing = self.cards.artwork.missing(keys.iter().map(String::as_str));
        if missing.is_empty() {
            self.timing.documents_at = Some(web::now_ms());
            self.preparation = Some(self.cards.prepare(keys.iter().map(String::as_str)));
        } else {
            self.loads.ask(missing);
            self.pending_keys = Some(keys);
        }
    }

    fn load_gallery_page(&mut self) {
        let keys = self.gallery_keys();
        let missing = self.cards.artwork.missing(keys.iter().map(String::as_str));
        self.loads.ask(missing);
    }

    /// The preparation's progress (0 to 1), or None when there is nothing to wait for.
    pub fn preparing(&self) -> Option<f64> {
        if let Some(keys) = &self.pending_keys {
            let loaded = keys.iter().filter(|k| self.cards.artwork.contains(k)).count();
            return Some(0.5 * loaded as f64 / keys.len().max(1) as f64);
        }
        let p = self.cards.preparation(self.preparation?)?;
        (!p.is_complete()).then(|| 0.5 + 0.5 * p.progress())
    }

    /// Whether every texture of the table's decks is drawn.
    pub fn textures_ready(&self) -> bool {
        self.pending_keys.is_none() && self.preparation.and_then(|p| self.cards.preparation(p)).is_some_and(|p| p.is_complete() && p.error.is_none())
    }

    fn wait_for_artwork(&mut self, action: After) -> bool {
        if let Some(err) = self.preparation.and_then(|p| self.cards.preparation(p)).and_then(|p| p.error.clone()) {
            self.message = format!("Card artwork could not be drawn ({err}). Choose another table or reset it.");
            return true;
        }
        if self.pending_keys.is_some() || self.preparation.and_then(|p| self.cards.preparation(p)).is_some_and(|p| !p.is_complete()) {
            self.after.get_or_insert(action);
            return true;
        }
        false
    }

    fn shuffle_deck_pile(&mut self) {
        let Some(deck) = self.deck else { return };
        let Some(d) = self.cards.table.cards.deck(deck) else { return };
        let (pile, mut random) = (d.draw_pile(), d.random.clone());
        let _ = self.cards.table.shuffle_with(pile, &mut random);
        if let Some(d) = self.cards.table.cards.deck_mut(deck) {
            d.random = random;
        }
    }

    /// The main button: shuffle and deal, replace, roll, reroll, a new round, the gallery's next page.
    pub fn act(&mut self) {
        if self.mode != GALLERY && self.mode != DEALER && self.stage == 0 && self.wait_for_artwork(After::Act) {
            return;
        }
        if self.mode == GALLERY {
            self.gallery_page += 1;
            self.load_gallery_page();
            return;
        }
        if self.cards.table.is_animating() {
            return;
        }
        if self.stage == 2 {
            self.round += 1;
            self.setup();
            return;
        }
        if self.mode == DICE {
            self.cards.table.roll();
            if self.stage == 1 {
                self.stage = 2;
                self.message = "Dice settling…".to_string();
            } else {
                self.stage = 1;
                self.message = "Click dice to HOLD. Reroll once, or bank this roll.".to_string();
            }
            self.sync_rules();
            return;
        }
        let (Some(deck), Some(hand)) = (self.deck, self.hand) else { return };
        if self.stage == 0 {
            self.shuffle_deck_pile();
            if let Some(d) = self.bonus_deck.and_then(|d| self.cards.table.cards.deck(d)) {
                let (pile, mut random) = (d.draw_pile(), d.random.clone());
                let _ = self.cards.table.shuffle_with(pile, &mut random);
                if let Some(d) = self.bonus_deck.and_then(|d| self.cards.table.cards.deck_mut(d)) {
                    d.random = random;
                }
            }
            self.deal_after_shuffle = true;
            self.message = "Shuffling the deck...".to_string();
            return;
        }
        let world = &self.cards.table.cards;
        let unselected: Vec<CardId> = world.pile(hand).map(|p| p.cards().iter().copied().filter(|c| !world.card(*c).is_some_and(|c| c.selected)).collect()).unwrap_or_default();
        for c in &unselected {
            let _ = self.cards.table.cards.discard(deck, *c);
        }
        let _ = self.cards.table.deal(deck, hand, unselected.len(), true);
        self.stage = 2;
        self.sync_rules();
    }

    fn bank(&mut self) {
        if self.stage == 1 && !self.cards.table.is_animating() {
            self.stage = 2;
            self.sync_rules();
        }
    }

    fn deal_players(&mut self) {
        if self.wait_for_artwork(After::DealPlayers) || self.cards.table.is_animating() {
            return;
        }
        let Some(deck) = self.deck else { return };
        self.shuffle_deck_pile();
        let players = self.players.clone();
        let t = &mut self.cards.table;
        let _ = t.deal_round_robin(deck, &players, 1, DealOptions { face_up: true, ..DealOptions::default() });
        let _ = t.deal_round_robin(deck, &players, 1, DealOptions { face_up: false, ..DealOptions::default() });
        self.dealer_sequence = t.deal_round_robin(deck, &players, 1, DealOptions { face_up: true, ..DealOptions::default() }).ok();
    }

    fn deal_point(&mut self) {
        if self.wait_for_artwork(After::DealPoint) || self.cards.table.is_animating() {
            return;
        }
        let (Some(deck), Some(board)) = (self.deck, self.board) else { return };
        let options = DealToOptions { pose: Some(CardPose::new(Vector2::new(CX + 180.0, 270.0), 18.0)), animation: DealAnimation { style: DealStyle::Toss, duration_seconds: 0.65, ..DealAnimation::default() }, ..DealToOptions::default() };
        self.dealer_sequence = self.cards.table.deal_to(deck, board, options).ok();
    }

    /// Carries out a click on a hit region (as a click or a tap there does).
    pub fn press(&mut self, id: &str) {
        self.clicks.push(id.to_string());
        if let Some(m) = id.strip_prefix("mode:") {
            if let Ok(m) = m.parse::<usize>() {
                self.choose_mode(m);
            }
            return;
        }
        if let Some(key) = id.strip_prefix("asset:") {
            self.inspect = Some(key.to_string());
            self.cards.table.set_input_enabled(false);
            return;
        }
        match id {
            "deal-players" => self.deal_players(),
            "deal-point" => self.deal_point(),
            "act" => self.act(),
            "bank" => self.bank(),
            "prev" => {
                self.gallery_page = self.gallery_page.saturating_sub(1);
                self.load_gallery_page();
            }
            "sound" => self.cards.table.sound_enabled = !self.cards.table.sound_enabled,
            "motion" => self.cards.table.reduced_motion = !self.cards.table.reduced_motion,
            "speed" => {
                let s = self.cards.table.animation_speed();
                let next = if s == 1.0 { 2.0 } else if s == 2.0 { 0.5 } else { 1.0 };
                let _ = self.cards.table.set_animation_speed(next);
            }
            "reset" => self.setup(),
            "dice" => {
                self.dice_set = (self.dice_set + 1) % DICE_SETS.len();
                self.setup();
            }
            "flip" => {
                if let Some(hand) = self.hand {
                    let world = &self.cards.table.cards;
                    let chosen: Vec<CardId> = world.pile(hand).map(|p| p.cards().iter().copied().filter(|c| world.card(*c).is_some_and(|c| c.selected)).collect()).unwrap_or_default();
                    for c in chosen {
                        let _ = self.cards.table.flip(c, None);
                    }
                }
            }
            _ => {}
        }
    }

    fn click(&mut self, at: Vector2) {
        if self.inspect.is_some() {
            self.inspect = None;
            self.cards.table.set_input_enabled(true);
            return;
        }
        let hit = self.hud.published().hit_test(at.x, at.y).map(|h| h.id.clone());
        if let Some(id) = hit {
            if id != CONTINUE {
                self.press(&id);
            }
        }
    }

    /// The hand's score.
    fn update_score(&mut self) {
        if self.mode == GALLERY || self.mode == DEALER {
            return;
        }
        let t = &self.cards.table;
        self.score = if self.mode == DICE {
            let dice = t.dice();
            if self.dice_set == 3 && dice.len() == 2 && dice.iter().all(|d| d.die.result().is_some()) {
                Die::percentile_result(&dice[0].die, &dice[1].die).unwrap_or(0)
            } else {
                dice.iter().map(|d| d.die.result().map_or(0, |f| f.value)).sum()
            }
        } else {
            let sum = |pile: Option<PileId>| pile.and_then(|h| t.cards.pile(h)).map(|p| p.cards().iter().filter_map(|c| t.cards.card(*c)).map(|c| c.definition().value).sum()).unwrap_or(0);
            sum(self.hand) + sum(self.bonus)
        };
        if self.stage == 2 && !t.is_animating() {
            let target = self.target();
            self.message = format!("{}  ·  {} points against a target of {}. Start a new round.", if self.score >= target { "YOU WIN" } else { "TRY AGAIN" }, self.score, target);
        }
    }

    /// The round's target.
    pub fn target(&self) -> i32 {
        match self.mode {
            TAROT => 22,
            ELEMENTS => 16,
            DICE => [20, 32, 24, 65][self.dice_set],
            _ => 36,
        }
    }

    fn step(&mut self, engine: &mut Engine) {
        self.frames += 1;
        self.cards.update(engine);
        // EVERY frame: the table's queue of steps holds after a dealt card until the events are taken.
        for event in self.cards.table.take_events() {
            match event {
                TableEvent::CardClicked(card) if self.mode == DEALER => {
                    let draw = self.rules.get().draw;
                    let t = &mut self.cards.table;
                    if let Some(c) = t.cards.card_mut(card) {
                        if !c.face_up && c.pile() != draw {
                            c.selected = false;
                            let _ = t.flip(card, None);
                        }
                    }
                }
                TableEvent::InspectRequested(card) => {
                    if let Some(c) = self.cards.table.cards.card(card) {
                        self.inspect = Some(c.definition().face.clone());
                        self.cards.table.set_input_enabled(false);
                    }
                }
                _ => {}
            }
        }
        // The game's own clicks and taps on its buttons.
        let mut presses: Vec<Vector2> = engine.input.mouse.events().iter().filter(|e| e.kind == MouseEventKind::ButtonPressed(MouseButton::Left)).map(|e| e.position).collect();
        presses.extend(engine.input.touch.began_this_frame().iter().map(|t| t.position));
        for p in presses {
            self.click(p);
        }
        // The documents the table waits for, then its textures, then the action asked for meanwhile.
        if let Some(keys) = &self.pending_keys {
            if keys.iter().all(|k| self.cards.artwork.contains(k)) {
                let keys = self.pending_keys.take().unwrap_or_default();
                self.timing.documents_at = Some(web::now_ms());
                self.preparation = Some(self.cards.prepare(keys.iter().map(String::as_str)));
            } else if let Some(k) = keys.iter().find(|k| self.cards.artwork.failure(k).is_some()) {
                self.message = format!("Card artwork could not be loaded ({}). Choose another table or reset it.", self.cards.artwork.failure(k).unwrap_or_default());
            }
        }
        if self.timing.textures_at.is_none() && self.textures_ready() {
            self.timing.textures_at = Some(web::now_ms());
            self.timing.frames_to_textures = self.frames - self.setup_frame;
            if let Some(action) = self.after.take() {
                match action {
                    After::Act => self.act(),
                    After::DealPlayers => self.deal_players(),
                    After::DealPoint => self.deal_point(),
                }
            }
        }
        if self.deal_after_shuffle && !self.cards.table.is_animating() {
            self.deal_after_shuffle = false;
            if let (Some(deck), Some(hand)) = (self.deck, self.hand) {
                let _ = self.cards.table.deal(deck, hand, if self.mode == TAROT || self.mode == ELEMENTS { 3 } else { 5 }, true);
            }
            if let (Some(bonus_deck), Some(bonus)) = (self.bonus_deck, self.bonus) {
                let _ = self.cards.table.deal(bonus_deck, bonus, 1, true);
            }
            self.stage = 1;
            self.sync_rules();
            self.message = "Choose cards to KEEP, then replace once or bank your score.".to_string();
        }
        self.update_score();
    }

    fn button(hud: &mut DrawList, id: &str, label: &str, x: f32, y: f32, w: f32, active: bool) {
        let font = FontKey::new(FONT);
        hud.rectangle(x + w / 2.0, y + 21.0, w, 42.0, if active { Color::rgb(0xb6, 0x97, 0x57) } else { Color::rgb(0x18, 0x3a, 0x40) }, RectangleOptions { stroke: GOLD, stroke_width: 1.0, corner_radius: 8.0, ..RectangleOptions::default() });
        hud.text(label, x + w / 2.0, y + 21.0, &font, 15.0, if active { BAR } else { CREAM }, TextOptions::default());
        hud.hit_region(x + w / 2.0, y + 21.0, w, 42.0, id);
    }

    fn draw(&mut self, engine: &mut Engine) {
        let font = FontKey::new(FONT);
        let left = TextOptions { align: TextAlign::Left, ..TextOptions::default() };
        let right = TextOptions { align: TextAlign::Right, ..TextOptions::default() };
        let mut hud = std::mem::take(&mut self.hud);
        hud.clear();
        hud.rectangle(CX, HEIGHT / 2.0, WIDTH, HEIGHT, FELT, RectangleOptions::default());
        if !self.font_ready {
            self.hud = hud;
            let snapshot = self.hud.publish();
            engine.submit(10, snapshot);
            return;
        }
        if engine.is_waiting_for_start() {
            hud.text("THE FORTUNE TABLE", CX, 300.0, &font, 40.0, GOLD, TextOptions::default());
            hud.text("Cards and dice are ready... please click Continue to begin...", CX, 360.0, &font, 18.0, CREAM, TextOptions::default());
            hud.rectangle(CX, 430.0, 220.0, 54.0, Color::rgb(0xb6, 0x97, 0x57), RectangleOptions { stroke: GOLD, stroke_width: 1.0, corner_radius: 10.0, ..RectangleOptions::default() });
            hud.text("Continue", CX, 430.0, &font, 20.0, BAR, TextOptions::default());
            hud.hit_region(CX, 430.0, 220.0, 54.0, CONTINUE);
            self.hud = hud;
            let snapshot = self.hud.publish();
            engine.submit(10, snapshot);
            return;
        }
        self.cards.draw(engine, &mut hud);
        if self.mode == GALLERY {
            self.gallery(engine, &mut hud);
        }
        if self.cards.stats().artwork_drawn > 0 {
            self.timing.first_artwork_at.get_or_insert(web::now_ms());
            let faces = self.hand.and_then(|h| self.cards.table.cards.pile(h)).is_some_and(|p| p.cards().iter().any(|c| self.cards.table.cards.card(*c).is_some_and(|c| c.face_up)));
            if faces || self.players.iter().any(|a| self.cards.table.area(*a).and_then(|a| self.cards.table.cards.pile(a.pile())).is_some_and(|p| !p.is_empty())) {
                self.timing.first_face_at.get_or_insert(web::now_ms());
            }
        }
        hud.rectangle(CX, 81.5, WIDTH, 163.0, BAR, RectangleOptions::default());
        hud.text("THE FORTUNE TABLE", 42.0, 48.0, &font, 30.0, GOLD, left);
        hud.text("CARDS • DICE • A LITTLE CHANCE", 44.0, 77.0, &font, 13.0, MUTED, left);
        let bw = (WIDTH - 84.0) / MODES.len() as f32;
        for (i, m) in MODES.iter().enumerate() {
            Self::button(&mut hud, &format!("mode:{i}"), m, 42.0 + i as f32 * bw, 102.0, bw - 15.0, i == self.mode);
        }
        let headline = match self.mode {
            DEALER => "DEALING AROUND THE TABLE".to_string(),
            GALLERY => "THE ARTWORK COLLECTION".to_string(),
            _ => format!("ROUND {:02}     TARGET {}     SCORE {}", self.round, self.target(), self.score),
        };
        hud.text(&headline, 1235.0, 50.0, &font, 19.0, CREAM, right);
        match self.mode {
            GALLERY => {}
            DEALER => self.dealer_hud(&mut hud),
            _ => self.card_hud(&mut hud),
        }
        hud.rectangle(CX, 777.0, WIDTH, 46.0, BAR, RectangleOptions::default());
        let t = &self.cards.table;
        Self::button(&mut hud, "sound", if t.sound_enabled { "SOUND ON" } else { "SOUND OFF" }, 42.0, 758.0 - 4.0, 155.0, false);
        Self::button(&mut hud, "motion", if t.reduced_motion { "MOTION OFF" } else { "MOTION ON" }, 213.0, 758.0 - 4.0, 165.0, false);
        Self::button(&mut hud, "speed", &format!("SPEED {}×", t.animation_speed()), 394.0, 758.0 - 4.0, 155.0, false);
        Self::button(&mut hud, "reset", "RESET TABLE", 1060.0, 758.0 - 4.0, 175.0, false);
        if let Some(key) = self.inspect.clone() {
            hud.rectangle(CX, HEIGHT / 2.0, WIDTH, HEIGHT, Color::from_rgba(3, 11, 18, 235), RectangleOptions::default());
            self.cards.draw_artwork(engine, &mut hud, &key, Vector2::new(CX, 372.5), SizeF::new(520.0, 675.0), 0.0, 1.0, DrawImageFit::Contain);
            hud.text(&key, CX, 736.0, &font, 17.0, GOLD, TextOptions::default());
            hud.text("Click anywhere to return", CX, 772.0, &font, 16.0, CREAM, TextOptions::default());
        }
        if self.after.is_some() {
            if let Some(progress) = self.preparing() {
                hud.rectangle(CX, 590.0, 580.0, 100.0, BAR, RectangleOptions { stroke: GOLD, stroke_width: 1.0, corner_radius: 12.0, ..RectangleOptions::default() });
                hud.text(&format!("Preparing cards - {:.0} %", progress * 100.0), CX, 571.0, &font, 19.0, CREAM, TextOptions::default());
                hud.rectangle(CX, 606.0, 520.0, 14.0, Color::rgb(0x28, 0x45, 0x4b), RectangleOptions { corner_radius: 6.0, ..RectangleOptions::default() });
                let filled = progress as f32 * 520.0;
                if filled > 0.0 {
                    hud.rectangle(CX - 260.0 + filled / 2.0, 606.0, filled, 14.0, GOLD, RectangleOptions { corner_radius: 6.0, ..RectangleOptions::default() });
                }
            }
        }
        self.hud = hud;
        let snapshot = self.hud.publish();
        engine.submit(10, snapshot);
    }

    fn card_hud(&self, hud: &mut DrawList) {
        let font = FontKey::new(FONT);
        let t = &self.cards.table;
        if self.mode != DICE {
            if let Some(deck) = self.deck.and_then(|d| t.cards.deck(d)) {
                let count = t.cards.pile(deck.draw_pile()).map_or(0, |p| p.count());
                hud.text(&format!("{} · {}", deck.name().to_uppercase(), count), 130.0, 186.0, &font, 13.0, MUTED, TextOptions::default());
            }
            hud.text("DISCARDS", 1148.0, 200.0, &font, 13.0, MUTED, TextOptions::default());
            if let Some(hand) = self.hand {
                for c in t.cards.pile(hand).map(|p| p.cards().to_vec()).unwrap_or_default() {
                    if let (Some(pose), Some(card)) = (t.card_target_pose(c), t.cards.card(c)) {
                        hud.text(&format!("+{}", card.definition().value), pose.center.x, 560.0, &font, 18.0, GOLD, TextOptions::default());
                    }
                }
            }
        } else {
            let dice = t.dice();
            for (i, d) in dice.iter().enumerate() {
                let label = if self.dice_set == 3 { if i == 0 { "TENS".to_string() } else { "UNITS".to_string() } } else { format!("D{}", d.die.face_count()) };
                hud.text(&label, d.center.x, 505.0, &font, 15.0, MUTED, TextOptions::default());
            }
        }
        hud.text(&self.message, CX, 590.0, &font, 17.0, CREAM, TextOptions::default());
        if self.mode == TAROT {
            hud.text("Historical art · points are sample-game values", CX, 622.0, &font, 13.0, MUTED, TextOptions::default());
        }
        if self.mode == ELEMENTS {
            hud.text("SECOND DECK", 130.0, 554.0, &font, 12.0, MUTED, TextOptions::default());
            let bonus: i32 = self.bonus.and_then(|b| t.cards.pile(b)).map(|p| p.cards().iter().filter_map(|c| t.cards.card(*c)).map(|c| c.definition().value).sum()).unwrap_or(0);
            hud.text(&format!("BONUS +{bonus}"), 1148.0, 565.0, &font, 12.0, GOLD, TextOptions::default());
            hud.text("Composed cards: every letter an outline of the game's font · descriptions set left, centred and right", CX, 622.0, &font, 13.0, MUTED, TextOptions::default());
        }
        hud.text("Click to keep / hold · Drag cards between areas · Right-click or long-press to inspect", CX, 655.0, &font, 14.0, MUTED, TextOptions::default());
        let act = match (self.stage, self.mode == DICE) {
            (2, _) => "NEW ROUND",
            (0, true) => "ROLL DICE",
            (0, false) => "SHUFFLE & DEAL",
            (_, true) => "REROLL",
            _ => "REPLACE",
        };
        Self::button(hud, "act", act, 380.0, 690.0, 210.0, true);
        Self::button(hud, "bank", "BANK SCORE", 610.0, 690.0, 165.0, false);
        if self.mode == DICE {
            Self::button(hud, "dice", DICE_SETS[self.dice_set], 800.0, 690.0, 185.0, false);
        } else {
            Self::button(hud, "flip", "FLIP SELECTED", 800.0, 690.0, 185.0, false);
        }
    }

    fn dealer_hud(&self, hud: &mut DrawList) {
        let font = FontKey::new(FONT);
        let t = &self.cards.table;
        if let Some(deck) = self.deck.and_then(|d| t.cards.deck(d)) {
            hud.text(&format!("DECK - {} cards", t.cards.pile(deck.draw_pile()).map_or(0, |p| p.count())), CX, 220.0, &font, 15.0, MUTED, TextOptions::default());
        }
        for a in &self.players {
            let Some(area) = t.area(*a) else { continue };
            let Some(pile) = t.cards.pile(area.pile()) else { continue };
            let points: i32 = pile.cards().iter().filter_map(|c| t.cards.card(*c)).filter(|c| c.face_up).map(|c| c.definition().value).sum();
            let b = area.bounds();
            hud.text(&format!("{} - {} points", pile.name().to_uppercase(), points), b.center().x, b.top() - 15.0, &font, 15.0, GOLD, TextOptions::default());
        }
        let line = if t.is_dealing() { "Dealing one card at a time: player 1, player 2, player 3..." } else { "Click a hidden card to flip it. Select or drag revealed cards around the table." };
        hud.text(line, CX, 665.0, &font, 15.0, CREAM, TextOptions::default());
        Self::button(hud, "deal-players", "DEAL 3 EACH", CX - 330.0, 700.0, 200.0, true);
        Self::button(hud, "deal-point", "DEAL TO A POINT", CX - 110.0, 700.0, 220.0, false);
        Self::button(hud, "reset", "CLEAR TABLE", CX + 130.0, 700.0, 200.0, false);
    }

    fn gallery(&mut self, engine: &mut Engine, hud: &mut DrawList) {
        let font = FontKey::new(FONT);
        let all = self.svg_keys();
        let pages = all.len().div_ceil(GALLERY_PAGE).max(1);
        let page = self.gallery_page % pages;
        let names: Vec<(String, String)> = all
            .iter()
            .skip(page * GALLERY_PAGE)
            .take(GALLERY_PAGE)
            .map(|k| (k.clone(), self.catalog.as_ref().and_then(|c| c.get(k)).map(|e| e.name.clone()).unwrap_or_default()))
            .collect();
        for (i, (key, name)) in names.iter().enumerate() {
            let x = 45.0 + (i % 8) as f32 * 150.0;
            let y = 175.0 + (i / 8) as f32 * 166.0;
            hud.rectangle(x + 70.0, y + 78.0, 140.0, 156.0, Color::rgb(232, 220, 193), RectangleOptions { corner_radius: 9.0, ..RectangleOptions::default() });
            self.cards.draw_artwork(engine, hud, key, Vector2::new(x + 70.0, y + 63.0), SizeF::new(110.0, 112.0), 0.0, 1.0, DrawImageFit::Contain);
            let short: String = if name.chars().count() > 18 { name.chars().take(17).collect::<String>() + "…" } else { name.clone() };
            hud.text(&short, x + 70.0, y + 142.0, &font, 12.0, Color::rgb(0x19, 0x31, 0x39), TextOptions::default());
            hud.hit_region(x + 70.0, y + 78.0, 140.0, 156.0, &format!("asset:{key}"));
        }
        Self::button(hud, "prev", "PREVIOUS", 390.0, 690.0, 160.0, false);
        Self::button(hud, "act", "NEXT PAGE", 735.0, 690.0, 160.0, false);
        hud.text(&format!("{} / {} · {} SVGs", page + 1, pages, all.len()), CX + 5.0, 718.0, &font, 16.0, CREAM, TextOptions::default());
    }
}

impl Game for FortuneTable {
    fn on_started(&mut self, engine: &mut Engine, action: StartAction) {
        self.started = Some(action);
        self.cards.register_sounds(engine);
        if self.catalog.is_some() {
            self.setup();
        }
    }

    fn on_frame(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        self.step(engine);
    }

    fn on_paused_frame(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        self.cards.update(engine);
        // Drained every frame, paused or not (the table holds its queue of steps until they are taken).
        for event in self.cards.table.take_events() {
            if let TableEvent::InspectRequested(card) = event {
                if let Some(c) = self.cards.table.cards.card(card) {
                    self.inspect = Some(c.definition().face.clone());
                    self.cards.table.set_input_enabled(false);
                }
            }
        }
    }

    fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        self.draw(engine);
    }
}
