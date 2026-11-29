//! THE TABLE on the game engine: the game crate's driver and session over the CardsAndDice attachment (which owns the
//! table, draws its cards and dice from their textures, feeds it the pointer and plays its sounds), and the HUD
//! painted around it. The panes are the page's (Dioxus, over the canvas); they talk to this game through
//! `GameHost::with_game` from their handlers, and read what it reports from [`TableGame::outbox`] every frame.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use codebrix_gameengine::draw::{DrawImageFit, DrawList};
use codebrix_gameengine::engine::StartAction;
use codebrix_gameengine::input::keyboard::KeyAction;
use codebrix_gameengine::input::mouse::{MouseButton, MouseEventKind};
use codebrix_gameengine::input::touch::TouchPhase;
use codebrix_gameengine::math::Color;
use codebrix_gameengine::presentation::RenderResolution;
use codebrix_gameengine::{Engine, EngineConfiguration, FrameTime, Game};
use codebrix_gameengine_cardsanddice::artwork::{PreparationId, TexturePolicy};
use codebrix_gameengine_cardsanddice::browser::{AttachOptions, CardsAndDice, CardsArtwork};
use codebrix_gameengine_cardsanddice::{CardsAndDiceTable, SizeF, Vector2};
use goddesstemplediscovery_game::driver::{GameDriver, TableKey, UiEvent};
use goddesstemplediscovery_game::hud::{DecoDrawer, HudPainter, TableSnapshot, DECO_PIECES};
use goddesstemplediscovery_game::layout::{self, Rect, TableLayout};
use goddesstemplediscovery_game::settings::Settings;
use goddesstemplediscovery_rules::engine::GameSetup;

use crate::assets::{hud_key, Assets};
use crate::web;

/// The table's width (table units are playfield pixels; the canvas is letterboxed to 1280 x 800).
pub const WIDTH: f32 = layout::BASE_WIDTH;
/// The table's height.
pub const HEIGHT: f32 = layout::HEIGHT;
/// The newspaper's rustle: the CardsAndDice package's own card-slide sound (as the desktop plays it).
pub const RUSTLE: &str = "sounds/card-slide-1.ogg";

/// The engine's configuration: a fixed 1280 x 800 playfield, letterboxed in the Night colour, waiting for the start
/// action (the page starts it at the title's first click).
pub fn configuration() -> EngineConfiguration {
    EngineConfiguration { render_resolution: RenderResolution::Fixed { width: WIDTH as u32, height: HEIGHT as u32 }, clear_color: Color::rgb(0x16, 0x21, 0x3A), ..EngineConfiguration::default() }
}

/// When things happened (performance.now() milliseconds), for the self-test's timings.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Timing {
    /// When the new game was asked for.
    pub game_asked_at: Option<f64>,
    /// When the table's first frame with the dealt game was drawn.
    pub first_table_frame_at: Option<f64>,
    /// When the deal began (the textures were ready).
    pub dealt_at: Option<f64>,
}

/// The game the engine runs.
pub struct TableGame {
    /// The table attached to the engine (its artwork, its texture cache).
    pub cards: CardsAndDice,
    /// The game's host logic.
    pub driver: GameDriver,
    /// What the panes must show (the page drains it every frame).
    pub outbox: Rc<RefCell<Vec<UiEvent>>>,
    hud: DrawList,
    assets: Option<Rc<Assets>>,
    preparation: Option<PreparationId>,
    last_time: Option<f64>,
    /// The engine started (the title's first click).
    pub started: Option<StartAction>,
    /// The timings.
    pub timing: Timing,
    /// Sounds played for the newspaper.
    pub rustles: u64,
    /// Frames run.
    pub frames: u64,
}

/// The HUD's Deco pieces drawn through the attachment's artwork textures.
struct WebDeco<'a> {
    cards: &'a mut CardsAndDice,
    engine: &'a mut Engine,
    sizes: &'a HashMap<String, (f32, f32)>,
}

impl DecoDrawer for WebDeco<'_> {
    fn fill(&mut self, list: &mut DrawList, key: &str, target: Rect, alpha: f32, rotation: f32) {
        if !self.sizes.contains_key(key) {
            return;
        }
        // A quarter turn swaps the box's sides, so the picture is drawn into the turned box.
        let quarter = ((rotation / 90.0).round().abs() as i64) % 2 == 1;
        let (w, h) = if quarter { (target.height(), target.width()) } else { (target.width(), target.height()) };
        self.cards.draw_artwork(self.engine, list, &hud_key(key), Vector2::new(target.mid_x(), target.mid_y()), SizeF::new(w, h), rotation, alpha, DrawImageFit::Stretch);
    }

    fn size_of(&self, key: &str) -> Option<(f32, f32)> {
        self.sizes.get(key).copied()
    }
}

impl TableGame {
    /// The game before the start: an empty table on the artwork store.
    pub fn new(artwork: CardsArtwork) -> TableGame {
        let mut table = CardsAndDiceTable::new(Some(1));
        table.label_font = Some(goddesstemplediscovery_game::hud::Face::Bold.key().to_string());
        let options = AttachOptions { policy: TexturePolicy { budget_bytes: 384 * 1024 * 1024, ..TexturePolicy::default() }, placeholder: None, ..AttachOptions::default() };
        TableGame {
            cards: CardsAndDice::attach(table, artwork, options),
            driver: GameDriver::new(),
            outbox: Rc::new(RefCell::new(Vec::new())),
            hud: DrawList::new(),
            assets: None,
            preparation: None,
            last_time: None,
            started: None,
            timing: Timing::default(),
            rustles: 0,
            frames: 0,
        }
    }

    /// The loaded assets (the page hands them over once loading is done); the HUD pieces are prepared at once.
    pub fn set_assets(&mut self, assets: Rc<Assets>) {
        let mut keys: Vec<String> = DECO_PIECES.iter().map(|k| hud_key(k)).collect();
        keys.extend(goddesstemplediscovery_rules::content::teams().iter().map(|t| hud_key(&t.art_key)));
        keys.retain(|k| self.cards.artwork.contains(k));
        self.cards.prepare(keys.iter().map(String::as_str));
        self.assets = Some(assets);
    }

    /// Whether the assets are in.
    pub fn has_assets(&self) -> bool {
        self.assets.is_some()
    }

    /// The published HUD (its hit regions: where the buttons are).
    pub fn hud(&self) -> &DrawList {
        &self.hud
    }

    /// The settings changed.
    pub fn apply_settings(&mut self, settings: &Settings) {
        self.driver.apply_settings(settings, &mut self.cards.table);
        self.cards.table.sound_enabled = settings.sound_enabled;
    }

    /// A new game: the table is set, and the deal waits for the textures of what it shows first.
    pub fn begin(&mut self, setup: GameSetup) -> Result<(), String> {
        self.timing = Timing { game_asked_at: Some(web::now_ms()), ..Timing::default() };
        self.driver.new_game(setup, &mut self.cards.table, WIDTH)?;
        let mut keys = vec![goddesstemplediscovery_game::session::CELESTIAL_BACK.to_string()];
        keys.extend((1..=6).map(|i| format!("dice/pips/{i}.svg")));
        if let Some(session) = self.driver.session() {
            let state = session.engine().state();
            for s in state.expedition_row().iter().flatten() {
                keys.push(goddesstemplediscovery_game::composer::specialist_face_key(s.role));
            }
            for t in state.teams() {
                keys.extend(t.tablets().iter().map(|c| goddesstemplediscovery_game::composer::face_key(&c.id)));
            }
            keys.extend(state.seasons().first().map(goddesstemplediscovery_game::composer::season_face_key));
        }
        keys.retain(|k| self.cards.artwork.contains(k));
        self.preparation = Some(self.cards.prepare(keys.iter().map(String::as_str)));
        Ok(())
    }

    /// The preparation's progress (0 to 1) while a new game waits for its cards.
    pub fn preparing(&self) -> Option<f64> {
        let p = self.cards.preparation(self.preparation?)?;
        (!p.is_complete()).then(|| p.progress())
    }

    fn input(&mut self, engine: &mut Engine) {
        let hud = self.hud.published().clone();
        let hit = |p: Vector2| hud.hit_test(p.x, p.y).map(|h| h.id.clone());
        let mut blocked = self.driver.panes_open;
        let mouse: Vec<_> = engine.input.mouse.events().to_vec();
        for e in mouse {
            match e.kind {
                MouseEventKind::Moved => self.driver.pointer_at(e.position.x, e.position.y),
                MouseEventKind::ButtonPressed(MouseButton::Left) => {
                    if self.driver.hud_press(hit(e.position).as_deref()) {
                        blocked = true;
                    }
                }
                MouseEventKind::ButtonReleased(MouseButton::Left) => {
                    if self.driver.is_button_held() {
                        blocked = true;
                    }
                    let h = hit(e.position);
                    self.driver.hud_release(&mut self.cards.table, h.as_deref());
                }
                // A cancelled button (the browser cancelled the pointer, the focus left, the page was
                // hidden): the HUD press is let go without its action (the table cancels its own drag).
                MouseEventKind::ButtonCancelled(MouseButton::Left) => {
                    if self.driver.is_button_held() {
                        blocked = true;
                    }
                    self.driver.hud_cancel();
                }
                _ => {}
            }
        }
        let began: Vec<_> = engine.input.touch.began_this_frame().to_vec();
        for t in began {
            self.driver.pointer_at(t.position.x, t.position.y);
            if self.driver.hud_press(hit(t.position).as_deref()) {
                blocked = true;
            }
        }
        let ended: Vec<_> = engine.input.touch.ended_this_frame().to_vec();
        for t in ended {
            if self.driver.is_button_held() {
                blocked = true;
            }
            if t.phase == TouchPhase::Cancelled {
                // A finger the browser cancelled presses nothing.
                self.driver.hud_cancel();
                continue;
            }
            let h = hit(t.position);
            self.driver.hud_release(&mut self.cards.table, h.as_deref());
        }
        let keys: Vec<_> = engine.input.keyboard.key_events().to_vec();
        for k in keys {
            if k.action != KeyAction::Pressed {
                continue;
            }
            // Escape and J are the page's (they close or open panes); the table answers its own keys.
            if let Some(key) = TableKey::of_code(k.code.code()).filter(|k| !matches!(k, TableKey::Close | TableKey::Journal)) {
                self.driver.key(&mut self.cards.table, key);
            }
        }
        self.cards.table.set_input_enabled(!blocked);
    }

    fn step(&mut self, engine: &mut Engine) {
        self.frames += 1;
        let now = engine.time();
        let dt = self.last_time.map_or(0.0, |t| (now - t).max(0.0)).min(0.25);
        self.last_time = Some(now);
        self.input(engine);
        self.cards.update(engine);
        if !self.driver.panes_open {
            self.cards.table.set_input_enabled(true);
        }
        if self.driver.is_waiting_to_start() && self.preparation.and_then(|p| self.cards.preparation(p)).is_none_or(|p| p.is_complete()) {
            self.preparation = None;
            self.timing.dealt_at = Some(web::now_ms());
            if let Err(e) = self.driver.start_game(&mut self.cards.table) {
                codebrix_gameengine::logging::warn_once("goddess-start", &format!("the game could not start: {e}"));
            }
        }
        self.driver.update(&mut self.cards.table, dt, false);
        for e in self.driver.take_ui_events() {
            if e == UiEvent::Rustle {
                if self.cards.table.sound_enabled && engine.managers.audio.try_play_sfx(RUSTLE, 0.5, 0.0, 0) {
                    self.rustles += 1;
                }
                continue;
            }
            self.outbox.borrow_mut().push(e);
        }
    }

    fn draw(&mut self, engine: &mut Engine) {
        let mut hud = std::mem::take(&mut self.hud);
        hud.clear();
        if let Some(assets) = self.assets.clone() {
            let layout = self.driver.session().map_or(TableLayout::new(WIDTH), |s| s.layout());
            let in_game = self.driver.session().is_some() && !self.driver.is_waiting_to_start();
            let painter = HudPainter::new(&assets.fonts);
            let snapshot = self.driver.session().map(|s| TableSnapshot::of(&self.cards.table, s)).unwrap_or_default();
            if let Some(session) = self.driver.session() {
                HudPainter::sync_selection(&mut self.cards.table, session, &self.driver.controls);
            }
            self.driver.frame.is_human_turn = self.driver.is_human_turn();
            self.driver.frame.is_game_over = self.driver.session().is_some_and(|s| s.engine().state().is_game_over());
            self.driver.frame.preparation = if self.driver.is_waiting_to_start() { self.preparing().unwrap_or(0.99) } else { -1.0 };
            let mut deco = WebDeco { cards: &mut self.cards, engine, sizes: &assets.deco_sizes };
            painter.paint_under(&mut hud, &mut deco, layout, in_game);
            // The table is drawn every frame (as the desktop draws it under the preparation's progress): drawing is
            // also what draws the waiting textures, a few a frame.
            deco.cards.draw(deco.engine, &mut hud);
            let session = if in_game { self.driver.session() } else { None };
            painter.paint_over(&mut hud, &mut deco, &snapshot, session, &self.driver.controls, &self.driver.frame, layout);
            if in_game && self.timing.first_table_frame_at.is_none() && self.cards.stats().artwork_drawn > 0 {
                self.timing.first_table_frame_at = Some(web::now_ms());
            }
        }
        self.hud = hud;
        let snapshot = self.hud.publish();
        engine.submit(10, snapshot);
    }
}

impl Game for TableGame {
    fn on_started(&mut self, engine: &mut Engine, action: StartAction) {
        self.started = Some(action);
        // The five table sounds by their catalog keys; the newspaper's rustle is one of them (card-slide-1).
        self.cards.register_sounds(engine);
    }

    fn on_frame(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        self.step(engine);
    }

    fn on_paused_frame(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        self.cards.update(engine);
    }

    fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        self.draw(engine);
    }
}
