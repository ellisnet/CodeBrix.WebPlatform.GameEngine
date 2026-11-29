//! The game's host logic without the engine (the desktop game's `GoddessTempleGameHost`, the parts that are not the
//! window or the renderer): a new game on the table, the computer teams' pace (they act only when the presentation
//! queue is idle and no newspaper page is open), the human player's clicks, keys and HUD buttons (a button acts on
//! the RELEASE over the button its press held), the ticker and the prompt, and what the panes must show - handed to
//! the page as [`UiEvent`]s.

use codebrix_gameengine_cardsanddice::table::{DieId, TableEvent};
use codebrix_gameengine_cardsanddice::{CardId, CardsAndDiceTable};
use goddesstemplediscovery_rules::brains::ComputerBrain;
use goddesstemplediscovery_rules::engine::{game_rules, GameAction, GameEngine, GameEvent, GamePhase, GameSetup, SeatKind};
use goddesstemplediscovery_rules::journal::JournalEntry;
use goddesstemplediscovery_rules::random::SubtractiveRandom;
use goddesstemplediscovery_rules::scoring::FinalScore;

use crate::cards::banner_line;
use crate::controls::{describe, ControlMode, PlayerControls, DATELINE};
use crate::hud::{ids, HudFrame};
use crate::session::{RulesCard, TableSession};
use crate::settings::Settings;
use crate::views::{self, CardView};

/// The pause between two computer actions, divided by the animation speed (at least 0.25); 0.1 s with reduced motion.
pub const COMPUTER_PAUSE_SECONDS: f64 = 0.8;
/// How long an autoplay (or self-test) run keeps each newspaper page open.
pub const AUTOPLAY_INSPECTOR_HOLD_SECONDS: f64 = 1.5;

/// One team as the standings show it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamView {
    /// The name.
    pub name: String,
    /// The colour.
    pub colour: String,
    /// The points as they stand.
    pub points: i32,
    /// Workers.
    pub workers: i32,
    /// Specialists.
    pub specialists: usize,
    /// Reports.
    pub reports: usize,
    /// A computer team.
    pub is_computer: bool,
    /// The team whose turn it is.
    pub is_current: bool,
}

/// Something the panes must show.
#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::large_enum_variant)] // A few a second at most, each read once: boxing would only add noise.
pub enum UiEvent {
    /// Open the newspaper on a card.
    ShowCard(CardView),
    /// The season line: "1912/13: ...  ·  SEASON 1 OF 12".
    SeasonChanged(String),
    /// The standings.
    TeamsChanged(Vec<TeamView>),
    /// The ticker or prompt line changed.
    Prompt(String),
    /// The Field Journal's entries so far.
    JournalChanged(Vec<JournalEntry>),
    /// The game ended with these scores.
    GameEnded(Vec<FinalScore>),
    /// A pane was asked for by a key or a header button: "journal", "settings", "gallery" or "escape".
    PaneRequested(&'static str),
    /// The paper's rustle (the newspaper opened).
    Rustle,
}

/// A key the table answers (the desktop's action map).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableKey {
    /// Space or Enter: roll; once the dice are rolled, end the turn.
    Roll,
    /// Escape: close what is on top, leave the Survey or Publish mode.
    Close,
    /// J: the Field Journal.
    Journal,
    /// R: re-roll.
    Reroll,
    /// 1 to 5: dig that trench (0-based slot).
    Dig(usize),
}

impl TableKey {
    /// The key of a physical key code ("Space", "Enter", "Escape", "KeyJ", "KeyR", "Digit1" ...).
    pub fn of_code(code: &str) -> Option<TableKey> {
        Some(match code {
            "Space" | "Enter" | "NumpadEnter" => TableKey::Roll,
            "Escape" => TableKey::Close,
            "KeyJ" => TableKey::Journal,
            "KeyR" => TableKey::Reroll,
            "Digit1" | "Numpad1" => TableKey::Dig(0),
            "Digit2" | "Numpad2" => TableKey::Dig(1),
            "Digit3" | "Numpad3" => TableKey::Dig(2),
            "Digit4" | "Numpad4" => TableKey::Dig(3),
            "Digit5" | "Numpad5" => TableKey::Dig(4),
            _ => return None,
        })
    }
}

/// The game's host logic.
pub struct GameDriver {
    session: Option<TableSession>,
    /// The human player's choices.
    pub controls: PlayerControls,
    /// What the HUD shows besides the table.
    pub frame: HudFrame,
    brain_random: SubtractiveRandom,
    idle_seconds: f64,
    inspector_open: bool,
    inspector_seconds: f64,
    inspector_limit: f64,
    game_end_handled: bool,
    waiting_to_start: bool,
    settings: Settings,
    /// Every page closes after [`AUTOPLAY_INSPECTOR_HOLD_SECONDS`] (an unattended run).
    pub autoplay: bool,
    /// True while a pane covers the table: neither the table nor the HUD takes a click.
    pub panes_open: bool,
    held_button: Option<String>,
    outbox: Vec<UiEvent>,
    /// Every action applied this game, in order (the self-test replays them).
    pub actions: Vec<GameAction>,
}

impl std::fmt::Debug for GameDriver {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GameDriver").field("has_game", &self.session.is_some()).field("inspector_open", &self.inspector_open).finish_non_exhaustive()
    }
}

impl Default for GameDriver {
    fn default() -> Self {
        GameDriver::new()
    }
}

impl GameDriver {
    /// No game yet.
    pub fn new() -> GameDriver {
        GameDriver {
            session: None,
            controls: PlayerControls::new(),
            frame: HudFrame::default(),
            brain_random: SubtractiveRandom::new(0),
            idle_seconds: 0.0,
            inspector_open: false,
            inspector_seconds: 0.0,
            inspector_limit: 0.0,
            game_end_handled: false,
            waiting_to_start: false,
            settings: Settings::default(),
            autoplay: false,
            panes_open: false,
            held_button: None,
            outbox: Vec::new(),
            actions: Vec::new(),
        }
    }

    /// The session of the game in progress.
    pub fn session(&self) -> Option<&TableSession> {
        self.session.as_ref()
    }

    /// The game's seed (0 before a game).
    pub fn seed(&self) -> i32 {
        self.session.as_ref().map_or(0, |s| s.engine().state().seed())
    }

    /// Whether a game exists.
    pub fn has_game(&self) -> bool {
        self.session.is_some()
    }

    /// Whether the newspaper is open (as far as the driver knows).
    pub fn is_inspector_open(&self) -> bool {
        self.inspector_open
    }

    /// Whether the new game waits for its cards before the deal.
    pub fn is_waiting_to_start(&self) -> bool {
        self.waiting_to_start
    }

    /// What the panes must show since the last call.
    pub fn take_ui_events(&mut self) -> Vec<UiEvent> {
        std::mem::take(&mut self.outbox)
    }

    /// The settings that change the table and the newspaper (sound, motion, speed, the headlines' times).
    pub fn apply_settings(&mut self, settings: &Settings, table: &mut CardsAndDiceTable) {
        self.settings = settings.clone();
        table.sound_enabled = settings.sound_enabled;
        table.reduced_motion = settings.reduced_motion;
        let _ = table.set_animation_speed(settings.animation_speed as f32);
    }

    /// Sets a new game on the table (its areas and dice); the deal waits for [`start_game`](Self::start_game), which
    /// the page calls once the cards' textures are ready (a headless run calls it at once).
    pub fn new_game(&mut self, setup: GameSetup, table: &mut CardsAndDiceTable, width: f32) -> Result<(), String> {
        let engine = GameEngine::new(setup, None).map_err(|e| e.to_string())?;
        self.controls.reset();
        self.inspector_open = false;
        self.game_end_handled = false;
        self.idle_seconds = 0.0;
        self.actions.clear();
        self.brain_random = SubtractiveRandom::new(engine.state().seed());
        self.session = Some(TableSession::new(engine, table, None, width)?);
        self.frame.ticker = format!("{DATELINE}The expeditions arrive at Warka.");
        self.frame.prompt.clear();
        self.waiting_to_start = true;
        Ok(())
    }

    /// Deals the new game's table.
    pub fn start_game(&mut self, table: &mut CardsAndDiceTable) -> Result<(), String> {
        if !self.waiting_to_start {
            return Ok(());
        }
        self.waiting_to_start = false;
        if let Some(s) = self.session.as_mut() {
            s.start(table)?;
        }
        self.push_teams();
        Ok(())
    }

    /// Whether it is a human team's turn and the table takes its clicks.
    pub fn is_human_turn(&self) -> bool {
        self.session.as_ref().is_some_and(|s| !self.waiting_to_start && !s.engine().state().is_game_over() && s.engine().state().current_team().kind() == SeatKind::Human)
    }

    /// The inspector was closed by the page.
    pub fn notify_inspector_closed(&mut self) {
        self.inspector_open = false;
    }

    /// KEEP READING: the page stays until closed.
    pub fn notify_inspector_kept(&mut self) {
        self.inspector_limit = 0.0;
    }

    /// The seconds a page stays: one setting for the human teams' pages (and the season front pages), one for the
    /// computer teams'; 0 keeps it open. An unattended run always closes them, quickly.
    pub fn auto_close_for(&self, human: bool) -> f64 {
        if self.autoplay {
            AUTOPLAY_INSPECTOR_HOLD_SECONDS
        } else if human {
            self.settings.human_auto_close()
        } else {
            self.settings.computer_auto_close()
        }
    }

    /// One update: the presentation queue (and the table itself when `drive_table`: a headless run), the events
    /// presented, the table's clicks, and the computer teams' pace.
    pub fn update(&mut self, table: &mut CardsAndDiceTable, seconds: f64, drive_table: bool) {
        let Some(session) = self.session.as_mut() else { return };
        if drive_table {
            session.update(table, seconds);
        } else {
            session.update_queue(table, seconds);
        }
        let presented = session.take_presented();
        let clicks = session.take_table_events();
        for e in presented {
            self.on_event_presented(&e);
        }
        for e in clicks {
            match e {
                TableEvent::CardClicked(card) => self.card_clicked(table, card),
                TableEvent::DieClicked(die) => self.die_clicked(table, die),
                TableEvent::InspectRequested(card) => self.inspect(table, card),
                _ => {}
            }
        }
        self.pace(table, seconds);
    }

    fn pace(&mut self, table: &mut CardsAndDiceTable, dt: f64) {
        if self.inspector_open {
            self.inspector_seconds += dt;
            if self.inspector_limit > 0.0 && self.inspector_seconds > self.inspector_limit + 1.0 {
                // The page did not report the inspector closed (no page, or it stayed open under the pointer long).
                self.inspector_open = false;
            }
        }
        let Some(session) = self.session.as_ref() else { return };
        if self.waiting_to_start || session.engine().state().is_game_over() || session.is_busy(table) || self.inspector_open {
            self.idle_seconds = 0.0;
            return;
        }
        let team = session.engine().state().current_team();
        if team.kind() != SeatKind::Computer {
            return;
        }
        self.idle_seconds += dt;
        let pause = if table.reduced_motion { 0.1 } else { COMPUTER_PAUSE_SECONDS / (table.animation_speed() as f64).max(0.25) };
        if self.idle_seconds < pause {
            return;
        }
        self.idle_seconds = 0.0;
        let temperament = team.temperament();
        if let Some(action) = ComputerBrain::choose(session.engine(), temperament, &mut self.brain_random) {
            self.act(table, action);
        }
    }

    /// Applies an action for the current team (refused with the engine's reason in the prompt).
    pub fn act(&mut self, table: &mut CardsAndDiceTable, action: GameAction) {
        let Some(session) = self.session.as_mut() else { return };
        if let Some(reason) = session.engine().why_illegal(&action) {
            self.prompt(reason.to_string());
            return;
        }
        let team = session.engine().state().current_team().name().to_string();
        let modal = matches!(action, GameAction::Dig { .. } | GameAction::Publish { .. } | GameAction::Study { .. } | GameAction::Survey { .. } | GameAction::Recruit { .. });
        let Ok(result) = session.apply(table, action.clone()) else { return };
        self.actions.push(action);
        let line = describe(session.engine(), Some(&team), &result);
        self.frame.ticker = format!("{DATELINE}{line}");
        self.controls.prune(session.engine());
        if modal {
            self.controls.mode = ControlMode::Normal;
        }
        self.outbox.push(UiEvent::Prompt(self.frame.ticker.clone()));
        self.human_prompt();
    }

    fn prompt(&mut self, text: String) {
        self.frame.prompt = text.clone();
        self.outbox.push(UiEvent::Prompt(text));
    }

    fn human_prompt(&mut self) {
        if !self.is_human_turn() {
            self.frame.prompt.clear();
            return;
        }
        let Some(session) = self.session.as_ref() else { return };
        self.frame.prompt = match session.engine().state().phase() {
            GamePhase::SeasonStart | GamePhase::AwaitRoll => "Your turn: roll the dice (Space).",
            GamePhase::TurnEnd => "Over the hand limit of seven: click a card in your hand to set it aside.",
            _ if self.controls.mode == ControlMode::Publish => "Click three or more finds in your hand, then Publish.",
            _ if self.controls.mode == ControlMode::Survey => "Click a trench of the Site Row to survey it.",
            _ => "Click a die (or both), then a trench to dig or a specialist to recruit. Keys 1-5 dig; Space ends the turn.",
        }
        .to_string();
    }

    fn on_event_presented(&mut self, event: &GameEvent) {
        let Some(session) = self.session.as_ref() else { return };
        let state = session.engine().state();
        let seed = state.seed();
        match event {
            GameEvent::SeasonStarted { season } => {
                let index = state.seasons().iter().position(|s| s == season).unwrap_or(0);
                self.outbox.push(UiEvent::SeasonChanged(format!("{}  ·  SEASON {} OF {}", banner_line(season, seed), index + 1, state.season_count())));
                let close = self.auto_close_for(true);
                self.show_card(views::season(season, close, seed), close);
            }
            GameEvent::TurnStarted { .. } => {
                self.controls.reset();
                self.human_prompt();
                self.push_teams();
            }
            GameEvent::SiteExcavated { team_name, card, .. } => {
                let human = state.teams().iter().find(|t| t.name() == team_name).is_some_and(|t| t.kind() == SeatKind::Human);
                if human || self.settings.reveal_computer_discoveries {
                    let year = state.season().map(|s| s.year.clone()).unwrap_or_default();
                    let close = self.auto_close_for(human);
                    let view = views::discovery(card, &year, Some(team_name), Some(&format!("In the hand of {team_name}")), close, seed);
                    self.show_card(view, close);
                }
                self.push_teams();
            }
            GameEvent::FavorDrawn { team_name, card } => {
                let human = state.teams().iter().find(|t| t.name() == team_name).is_some_and(|t| t.kind() == SeatKind::Human);
                if human || self.settings.reveal_computer_discoveries {
                    let year = state.season().map(|s| s.year.clone()).unwrap_or_default();
                    let close = self.auto_close_for(human);
                    self.show_card(views::favor(card, &year, Some(team_name), close), close);
                }
            }
            GameEvent::JournalEntryAdded { .. } => self.outbox.push(UiEvent::JournalChanged(state.journal().to_vec())),
            GameEvent::GameEnded { scores } => {
                if !self.game_end_handled {
                    self.game_end_handled = true;
                    self.frame.ticker = format!("{DATELINE}FINAL EDITION: the war closes the dig, and the reports are tallied.");
                    self.push_teams();
                    self.outbox.push(UiEvent::GameEnded(scores.clone()));
                }
            }
            _ => self.push_teams(),
        }
    }

    fn show_card(&mut self, view: CardView, auto_close: f64) {
        self.inspector_open = true;
        self.inspector_seconds = 0.0;
        self.inspector_limit = if auto_close <= 0.0 { 0.0 } else { auto_close + 30.0 };
        self.outbox.push(UiEvent::Rustle);
        self.outbox.push(UiEvent::ShowCard(view));
    }

    fn push_teams(&mut self) {
        let Some(session) = self.session.as_ref() else { return };
        let state = session.engine().state();
        let scores = session.engine().final_scores();
        let teams = state
            .teams()
            .iter()
            .enumerate()
            .map(|(i, t)| TeamView {
                name: t.name().to_string(),
                colour: t.profile().colour.clone(),
                points: scores.iter().find(|s| s.team_name == t.name()).map_or(0, |s| s.total),
                workers: t.workers(),
                specialists: t.specialists().len(),
                reports: t.reports().len(),
                is_computer: t.kind() == SeatKind::Computer,
                is_current: !state.is_game_over() && state.current_team_index() == i,
            })
            .collect();
        self.outbox.push(UiEvent::TeamsChanged(teams));
    }

    /// A press on the table at a HUD hit region (or none): it holds the button under it.
    pub fn hud_press(&mut self, hit: Option<&str>) -> bool {
        if self.panes_open {
            return false;
        }
        self.held_button = hit.map(str::to_string);
        self.held_button.is_some()
    }

    /// A release at a HUD hit region (or none): it presses the held button when it is the same one.
    pub fn hud_release(&mut self, table: &mut CardsAndDiceTable, hit: Option<&str>) {
        let Some(held) = self.held_button.take() else { return };
        if !self.panes_open && hit == Some(held.as_str()) {
            self.button(table, &held);
        }
    }

    /// The held press was CANCELLED (the browser cancelled the pointer, the focus left the canvas, the
    /// page was hidden): the button is let go WITHOUT its action, wherever the pointer is.
    pub fn hud_cancel(&mut self) {
        self.held_button = None;
    }

    /// Whether a button is held (a press is waiting for its release).
    pub fn is_button_held(&self) -> bool {
        self.held_button.is_some()
    }

    /// A HUD button's action.
    pub fn button(&mut self, table: &mut CardsAndDiceTable, id: &str) {
        match id {
            ids::JOURNAL => return self.outbox.push(UiEvent::PaneRequested("journal")),
            ids::SETTINGS => return self.outbox.push(UiEvent::PaneRequested("settings")),
            ids::GALLERY => return self.outbox.push(UiEvent::PaneRequested("gallery")),
            _ => {}
        }
        let Some(session) = self.session.as_ref() else { return };
        if !self.is_human_turn() || session.is_busy(table) {
            return;
        }
        let engine = session.engine();
        match id {
            ids::ROLL => self.act(table, GameAction::Roll),
            ids::END_TURN => self.act(table, GameAction::EndTurn),
            ids::STUDY => {
                if let Some(a) = self.controls.best_study(engine) {
                    self.act(table, a);
                }
            }
            ids::REROLL => {
                if let Some(a) = self.controls.best_reroll(engine) {
                    self.act(table, a);
                }
            }
            ids::SURVEY => {
                self.controls.mode = ControlMode::Survey;
                self.human_prompt();
            }
            ids::PUBLISH => {
                self.controls.mode = ControlMode::Publish;
                self.human_prompt();
            }
            ids::CONFIRM => {
                let ids: Vec<String> = self.controls.publish_selection().to_vec();
                self.act(table, GameAction::publish(&ids));
            }
            ids::CANCEL => {
                self.controls.mode = ControlMode::Normal;
                self.human_prompt();
            }
            ids::WORKERS_DOWN => self.controls.workers = (self.controls.workers - 1).max(0),
            ids::WORKERS_UP => self.controls.workers = (self.controls.workers + 1).min(engine.state().current_team().workers()),
            _ => {}
        }
    }

    /// A key on the table.
    pub fn key(&mut self, table: &mut CardsAndDiceTable, key: TableKey) {
        match key {
            TableKey::Close => {
                self.controls.mode = ControlMode::Normal;
                self.outbox.push(UiEvent::PaneRequested("escape"));
                return;
            }
            TableKey::Journal => return self.outbox.push(UiEvent::PaneRequested("journal")),
            _ => {}
        }
        let Some(session) = self.session.as_ref() else { return };
        if !self.is_human_turn() || session.is_busy(table) || self.panes_open {
            return;
        }
        let engine = session.engine();
        match key {
            TableKey::Roll => {
                let action = if matches!(engine.state().phase(), GamePhase::AwaitRoll | GamePhase::SeasonStart) { GameAction::Roll } else { GameAction::EndTurn };
                self.act(table, action);
            }
            TableKey::Reroll => {
                if let Some(a) = self.controls.best_reroll(engine) {
                    self.act(table, a);
                }
            }
            TableKey::Dig(slot) => self.dig(table, slot),
            _ => {}
        }
    }

    fn dig(&mut self, table: &mut CardsAndDiceTable, slot: usize) {
        let Some(session) = self.session.as_ref() else { return };
        let engine = session.engine();
        if let Some(dig) = self.controls.best_dig(engine, slot) {
            self.act(table, dig);
            return;
        }
        let reason = match self.controls.choice(engine) {
            None => "No die reaches that trench yet: add Workers or a Tablet, or try another.".to_string(),
            Some(c) => engine.why_illegal(&GameAction::dig(slot, c, self.controls.workers, self.controls.tablet_id.as_deref())).unwrap_or("").to_string(),
        };
        self.prompt(reason);
    }

    /// A click on a table card (the table reports it).
    pub fn card_clicked(&mut self, table: &mut CardsAndDiceTable, card: CardId) {
        let Some(session) = self.session.as_ref() else { return };
        if !self.is_human_turn() || session.is_busy(table) || self.panes_open {
            return;
        }
        let data = TableSession::rules_card(table, card);
        if session.engine().state().phase() == GamePhase::TurnEnd {
            if session.is_in_hand(table, card) {
                let id = match data {
                    Some(RulesCard::Discovery(d)) => d.id,
                    Some(RulesCard::Tablet(t)) => t.id,
                    _ => return,
                };
                self.act(table, GameAction::discard(&id));
            }
            return;
        }
        if let Some(slot) = session.site_slot_of(table, card) {
            if self.controls.mode == ControlMode::Survey {
                match self.controls.best_survey(session.engine(), slot) {
                    None => self.prompt("No survey is open: spend a die, or wait for a free survey.".to_string()),
                    Some(a) => self.act(table, a),
                }
            } else {
                self.dig(table, slot);
            }
            return;
        }
        if let Some(slot) = session.expedition_slot_of(table, card) {
            match self.controls.best_recruit(session.engine(), slot) {
                None => {
                    let cost = session.engine().recruit_cost(slot);
                    self.prompt(format!("Recruiting needs a die of {cost} or more (and room for a fourth Specialist at most)."));
                }
                Some(a) => self.act(table, a),
            }
            return;
        }
        if session.is_in_hand(table, card) {
            match data {
                Some(RulesCard::Discovery(d)) if self.controls.mode == ControlMode::Publish => self.controls.toggle_publish(&d.id),
                Some(RulesCard::Tablet(t)) => {
                    self.controls.tablet_id = if self.controls.tablet_id.as_deref() == Some(t.id.as_str()) { None } else { Some(t.id) };
                }
                _ => {}
            }
        }
    }

    /// A click on a die (the table reports it): it chooses the die, never holds it.
    pub fn die_clicked(&mut self, table: &mut CardsAndDiceTable, die: DieId) {
        if let Some(d) = table.die_mut(die) {
            d.die.held = false;
        }
        let Some(session) = self.session.as_ref() else { return };
        if !self.is_human_turn() || session.is_busy(table) || self.panes_open {
            return;
        }
        if let Some(index) = session.die_index_of(die) {
            if !self.controls.toggle_die(session.engine(), index) {
                self.prompt("That die is spent or set aside.".to_string());
            }
        }
    }

    /// A right click (or long press) on a face-up card: its page in the newspaper.
    pub fn inspect(&mut self, table: &CardsAndDiceTable, card: CardId) {
        let Some(session) = self.session.as_ref() else { return };
        if !table.cards.card(card).is_some_and(|c| c.face_up) {
            return;
        }
        let year = session.engine().state().season().map(|s| s.year.clone()).unwrap_or_default();
        let seed = session.engine().state().seed();
        let view = match TableSession::rules_card(table, card) {
            Some(RulesCard::Discovery(d)) => views::discovery(&d, &year, None, None, 0.0, seed),
            Some(RulesCard::Tablet(t)) => views::tablet(&t, &year, 0.0),
            Some(RulesCard::Specialist(s)) => views::specialist(&s),
            Some(RulesCard::Favor(f)) => views::favor(&f, &year, None, 0.0),
            None => return,
        };
        self.outbox.push(UiEvent::Rustle);
        self.outbox.push(UiEvent::ShowCard(view));
    }

    /// The pointer moved on the table (table units): the slot under it, for the dig preview.
    pub fn pointer_at(&mut self, x: f32, y: f32) {
        self.frame.pointer_x = x;
        self.frame.pointer_y = y;
        self.controls.hover_slot = None;
        let Some(session) = self.session.as_ref() else { return };
        for slot in 0..game_rules::SITE_ROW_SIZE {
            let c = session.layout().site_slot_centre(slot);
            if (x - c.x).abs() <= crate::layout::SITE_CARD.width / 2.0 && (y - c.y).abs() <= crate::layout::SITE_CARD.height / 2.0 {
                self.controls.hover_slot = Some(slot);
            }
        }
    }

    /// Relays the session to a new table width.
    pub fn relayout(&mut self, table: &mut CardsAndDiceTable, width: f32) {
        if let Some(s) = self.session.as_mut() {
            s.relayout(table, width);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use goddesstemplediscovery_rules::engine::{GameSetup, SeatSetup, Temperament};
    use goddesstemplediscovery_rules::random::SubtractiveRandom;

    fn computer_setup(seed: i32) -> GameSetup {
        let seats = [Temperament::Surveyor, Temperament::DeepDigger, Temperament::Scholar, Temperament::Surveyor]
            .iter()
            .enumerate()
            .map(|(i, t)| SeatSetup::new("", Some(goddesstemplediscovery_rules::content::teams()[i].id.clone()), SeatKind::Computer, *t))
            .collect();
        GameSetup { seats, turns_per_season: 1, difficulty: Default::default(), seed: Some(seed) }
    }

    /// Plays a game of computer teams through the driver as the page does (frames of 1/60 s, every page closed by
    /// the page as soon as it opens), and returns the driver and the frames it took.
    fn play_through(seed: i32) -> (GameDriver, CardsAndDiceTable, u64, Vec<UiEvent>) {
        let mut table = CardsAndDiceTable::new(Some(7));
        table.reduced_motion = true;
        let mut driver = GameDriver::new();
        driver.autoplay = true;
        driver.new_game(computer_setup(seed), &mut table, 1280.0).unwrap();
        driver.start_game(&mut table).unwrap();
        let mut frames = 0;
        let mut seen = Vec::new();
        while !driver.session().unwrap().engine().state().is_game_over() && frames < 400_000 {
            driver.update(&mut table, 1.0 / 60.0, true);
            for e in driver.take_ui_events() {
                if matches!(e, UiEvent::ShowCard(_)) {
                    driver.notify_inspector_closed();
                }
                seen.push(e);
            }
            frames += 1;
        }
        for _ in 0..600 {
            driver.update(&mut table, 1.0 / 60.0, true);
            seen.extend(driver.take_ui_events());
        }
        (driver, table, frames, seen)
    }

    #[test]
    fn a_game_of_computer_teams_plays_to_the_final_edition_through_the_table() {
        let (driver, table, _frames, seen) = play_through(2718);
        let session = driver.session().unwrap();

        assert!(session.engine().state().is_game_over());
        assert!(!session.is_busy(&table));
        assert!(seen.iter().any(|e| matches!(e, UiEvent::GameEnded(_))));
        assert!(seen.iter().any(|e| matches!(e, UiEvent::ShowCard(v) if v.kind == crate::views::CardKind::Season)));
        assert!(seen.iter().any(|e| matches!(e, UiEvent::JournalChanged(j) if !j.is_empty())));
    }

    #[test]
    fn the_table_game_ends_exactly_as_the_rules_alone_play_it() {
        let (driver, _table, _frames, _) = play_through(1913);
        let animated = driver.session().unwrap().engine();

        // The same game played by the rules crate alone, with the same computer random source.
        let mut alone = GameEngine::new(computer_setup(1913), None).unwrap();
        let mut random = SubtractiveRandom::new(1913);
        let mut actions = Vec::new();
        while let Some(a) = ComputerBrain::choose_for_current_team(&alone, &mut random) {
            alone.apply(a.clone()).unwrap();
            actions.push(a);
        }

        assert_eq!(driver.actions, actions);
        assert_eq!(animated.state_hash(), alone.state_hash());
        assert_eq!(animated.final_scores(), alone.final_scores());
    }

    #[test]
    fn a_hud_button_fires_on_the_release_over_the_button_it_armed() {
        let mut table = CardsAndDiceTable::new(Some(7));
        let mut driver = GameDriver::new();
        let seats = vec![SeatSetup::new("Ishtar's Own", None, SeatKind::Human, Temperament::Surveyor), SeatSetup::new("Ishtar's Own", None, SeatKind::Human, Temperament::Surveyor)];
        driver.new_game(GameSetup { seed: Some(3), ..GameSetup::new(seats) }, &mut table, 1280.0).unwrap();
        driver.start_game(&mut table).unwrap();
        driver.session.as_mut().unwrap().settle(&mut table, 600.0);
        driver.update(&mut table, 0.016, true);

        assert!(driver.hud_press(Some(ids::ROLL)));
        driver.hud_release(&mut table, Some(ids::END_TURN));
        assert!(driver.actions.is_empty(), "a release elsewhere lets the button go");
        driver.hud_press(Some(ids::ROLL));
        driver.hud_release(&mut table, Some(ids::ROLL));
        assert_eq!(driver.actions, vec![GameAction::Roll]);
    }

    #[test]
    fn a_cancelled_hud_press_fires_nothing_even_over_its_button() {
        let mut table = CardsAndDiceTable::new(Some(7));
        let mut driver = GameDriver::new();
        let seats = vec![SeatSetup::new("Ishtar's Own", None, SeatKind::Human, Temperament::Surveyor), SeatSetup::new("Ishtar's Own", None, SeatKind::Human, Temperament::Surveyor)];
        driver.new_game(GameSetup { seed: Some(3), ..GameSetup::new(seats) }, &mut table, 1280.0).unwrap();
        driver.start_game(&mut table).unwrap();
        driver.session.as_mut().unwrap().settle(&mut table, 600.0);
        driver.update(&mut table, 0.016, true);

        assert!(driver.hud_press(Some(ids::ROLL)));
        driver.hud_cancel();
        assert!(!driver.is_button_held(), "the cancel lets the button go");
        driver.hud_release(&mut table, Some(ids::ROLL));
        assert!(driver.actions.is_empty(), "a release after the cancel arms nothing");
    }

    #[test]
    fn keys_map_to_the_table_actions() {
        assert_eq!(TableKey::of_code("Space"), Some(TableKey::Roll));
        assert_eq!(TableKey::of_code("Digit3"), Some(TableKey::Dig(2)));
        assert_eq!(TableKey::of_code("KeyQ"), None);
    }
}

/// The golden games of the web sample: the desktop autoplay's seats on the game's own content, played by the rules
/// crate alone with the computer teams' seeded random source. The browser self-test plays the same setup on the
/// animated table and compares; the host test below pins the values.
pub mod golden {
    use super::*;
    use goddesstemplediscovery_rules::engine::{SeatSetup, Temperament};

    /// The pinned outcome of seed 2718: action count | scores (team=total#rank, seat order) | state hash.
    pub const GOLDEN_2718: &str = "273|The Date Palm Trust=47#3;The Lapis Road Society=54#2;The Reed Marsh Expedition=58#1;The Morning Star Mission=27#4|2cfe02935b36936e";
    /// The pinned outcome of seed 1913.
    pub const GOLDEN_1913: &str = "285|The Date Palm Trust=36#3;The Morning Star Mission=34#4;The Lapis Road Society=44#1;The Reed Marsh Expedition=42#2|4b37c0c2d44716fd";

    /// The desktop autoplay's seats (four computer teams: Surveyor, Deep Digger, Scholar, Surveyor, on the first
    /// four team cards) at one turn a season.
    pub fn autoplay_setup(seed: i32) -> GameSetup {
        let seats = [Temperament::Surveyor, Temperament::DeepDigger, Temperament::Scholar, Temperament::Surveyor]
            .iter()
            .enumerate()
            .map(|(i, t)| SeatSetup::new("", Some(goddesstemplediscovery_rules::content::teams()[i].id.clone()), SeatKind::Computer, *t))
            .collect();
        GameSetup { seats, turns_per_season: 1, difficulty: Default::default(), seed: Some(seed) }
    }

    /// The outcome line of a finished game: action count | scores | state hash.
    pub fn outcome(engine: &GameEngine, actions: usize) -> String {
        let scores: Vec<String> = engine.final_scores().iter().map(|s| format!("{}={}#{}", s.team_name, s.total, s.rank)).collect();
        format!("{actions}|{}|{}", scores.join(";"), engine.state_hash())
    }

    /// Plays a setup to the end with the rules crate alone (the computer teams' random source seeded with the seed).
    pub fn play_alone(setup: GameSetup) -> (GameEngine, Vec<GameAction>) {
        let seed = setup.seed.unwrap_or(0);
        let mut engine = GameEngine::new(setup, None).expect("a valid setup");
        let mut random = SubtractiveRandom::new(seed);
        let mut actions = Vec::new();
        while let Some(a) = ComputerBrain::choose_for_current_team(&engine, &mut random) {
            if engine.apply(a.clone()).is_err() {
                break;
            }
            actions.push(a);
        }
        (engine, actions)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn the_golden_games_are_pinned() {
            for (seed, pinned) in [(2718, GOLDEN_2718), (1913, GOLDEN_1913)] {
                let (engine, actions) = play_alone(autoplay_setup(seed));
                assert_eq!(outcome(&engine, actions.len()), pinned);
            }
        }
    }
}
