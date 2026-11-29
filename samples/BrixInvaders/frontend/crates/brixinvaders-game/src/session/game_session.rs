//! The whole game with no engine in it: the screen state machine, the running game and the
//! attract-mode demo, the high-score tables, the settings rows and their storage, driven one
//! fixed step at a time. The engine `Game` feeds it input and draws what it holds; everything
//! that is not drawing happens here, and is unit tested.
//!
//! Per step (design section 12): update the screen machine, act on its commands, step the
//! simulation while the screen is Playing (or the demo while it is Attract), notify the machine
//! of what the simulation reported and act on the commands that produced. What the session wants
//! done OUTSIDE it - sounds, mixer levels, music moments, links, rumble - is queued as
//! [`SessionRequest`]s the game carries out ([`GameSession::take_requests`]); the game events are
//! kept until the game turns them into particles and flashes ([`GameSession::take_events`]).

use brixinvaders_rules::{
    sector_rules, AttractPilot, Difficulty, GameEvent, GameEventKind, GameInput, GameRandom, GameScreen, GameSettings, GameSetup,
    GameSimulation, HighScoreTable, InputDevice, MenuInput, RandomSource, ScreenCommand, ScreenCommandKind, ScreenStateMachine,
    SettingsChange, SettingsMenu, StagePhase,
};

use crate::audio::music_director::MusicCall;
use crate::audio::sound_table::{self, SoundCue};
use crate::credits;
use crate::log::GameLog;
use crate::persistence::{self, GameOptions, GameStorage};
use crate::rumble::{self, RumbleCue};

/// The settings row the browser game adds after the rules crate's seven: rumble on / off.
pub const RUMBLE_ROW: i32 = SettingsMenu::ROW_COUNT;

/// The settings screen's rows: the rules crate's seven and the rumble row.
pub const SETTINGS_ROW_COUNT: i32 = SettingsMenu::ROW_COUNT + 1;

/// How long the "link could not be opened" message stays up.
pub const LINK_MESSAGE_SECONDS: f64 = 4.0;

/// The message shown when a link could not be opened.
pub const LINK_FAILED_MESSAGE: &str = "The link could not be opened.";

/// The most game events kept between two takes (a game that never takes them stays bounded).
pub const MAX_KEPT_EVENTS: usize = 4096;

/// The mixer levels from the settings (each 0..1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VolumeLevels {
    /// The master bus.
    pub master: f64,
    /// The music bus.
    pub music: f64,
    /// The effects bus.
    pub effects: f64,
}

/// Something the session wants done outside it.
#[derive(Clone, Debug, PartialEq)]
pub enum SessionRequest {
    /// Play a sound effect.
    Sound(SoundCue),
    /// Set the three buses.
    Levels(VolumeLevels),
    /// A musical moment.
    Music(MusicCall),
    /// Open a link in a new tab (tell the session with [`GameSession::notify_link_failed`] when
    /// it could not be opened).
    OpenLink(String),
    /// Rumble the gamepads (only queued while the rumble option is on).
    Rumble(RumbleCue),
}

/// The musical moment the session last reported.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MusicMoment {
    /// The title and its menus.
    Title,
    /// A sector's briefing and waves.
    Sector,
    /// A boss fight.
    Boss,
    /// The game is over (until the title comes back).
    GameOver,
}

/// The game session (see the module documentation).
pub struct GameSession {
    storage: Box<dyn GameStorage>,
    settings: GameSettings,
    options: GameOptions,
    high_scores: HighScoreTable,
    settings_menu: SettingsMenu,
    screens: ScreenStateMachine,
    seeds: GameRandom,
    pilot: AttractPilot,
    game: Option<GameSimulation>,
    attract: Option<GameSimulation>,
    music: MusicMoment,
    music_sector: i32,
    time: f64,
    last_high_score_rank: Option<usize>,
    message: Option<String>,
    message_time_left: f64,
    link_failed: bool,
    rebuild_machine: bool,
    processed: usize,
    shown_screen: GameScreen,
    screen_changes: Vec<(GameScreen, GameScreen)>,
    events: Vec<GameEvent>,
    requests: Vec<SessionRequest>,
    storage_failures: u64,
    log: GameLog,
}

impl GameSession {
    /// A session at the splash screen, with what the storage holds (defaults where it holds
    /// nothing readable) and a seed the game seeds are drawn from.
    pub fn new(storage: Box<dyn GameStorage>, seed: i32) -> GameSession {
        let stored = persistence::load(storage.as_ref());
        let mut session = GameSession {
            storage,
            screens: ScreenStateMachine::default(),
            settings: stored.settings,
            options: stored.options,
            high_scores: stored.high_scores,
            settings_menu: SettingsMenu::new(),
            seeds: GameRandom::new(seed),
            pilot: AttractPilot::new(),
            game: None,
            attract: None,
            music: MusicMoment::Title,
            music_sector: 0,
            time: 0.0,
            last_high_score_rank: None,
            message: None,
            message_time_left: 0.0,
            link_failed: false,
            rebuild_machine: false,
            processed: 0,
            shown_screen: GameScreen::Splash,
            screen_changes: Vec::new(),
            events: Vec::new(),
            requests: Vec::new(),
            storage_failures: 0,
            log: GameLog::new(),
        };
        session.screens = session.create_machine();
        session
    }

    // ---- what the painters and the game read -----------------------------------------------

    /// The screen state machine.
    pub fn screens(&self) -> &ScreenStateMachine {
        &self.screens
    }

    /// The screen on show.
    pub fn current_screen(&self) -> GameScreen {
        self.screens.current_screen()
    }

    /// The running game (none started, or quit / finished and back on the title).
    pub fn game(&self) -> Option<&GameSimulation> {
        self.game.as_ref()
    }

    /// The attract-mode demo, while attract mode is on.
    pub fn attract(&self) -> Option<&GameSimulation> {
        self.attract.as_ref()
    }

    /// The high-score tables.
    pub fn high_scores(&self) -> &HighScoreTable {
        &self.high_scores
    }

    /// The high-score tables, to change (tests, a developer's tools).
    pub fn high_scores_mut(&mut self) -> &mut HighScoreTable {
        &mut self.high_scores
    }

    /// The settings.
    pub fn settings(&self) -> &GameSettings {
        &self.settings
    }

    /// The game's own options (rumble).
    pub fn options(&self) -> &GameOptions {
        &self.options
    }

    /// The settings rows' state.
    pub fn settings_menu(&self) -> &SettingsMenu {
        &self.settings_menu
    }

    /// The text of a settings row's value (the rules crate's rows, then the rumble row).
    pub fn settings_value(&self, row: i32) -> String {
        if row == RUMBLE_ROW {
            if self.options.rumble { "On" } else { "Off" }.to_string()
        } else {
            self.settings_menu.value_of(row, &self.settings)
        }
    }

    /// The label of a settings row.
    pub fn settings_label(row: i32) -> &'static str {
        if row == RUMBLE_ROW {
            "Rumble"
        } else {
            SettingsMenu::label_of(row)
        }
    }

    /// The musical moment the session last reported.
    pub fn music_moment(&self) -> MusicMoment {
        self.music
    }

    /// The sector the music was last told about (0 on the title).
    pub fn music_sector(&self) -> i32 {
        self.music_sector
    }

    /// Seconds of session time.
    pub fn time(&self) -> f64 {
        self.time
    }

    /// The rank (0-based) of the high score entered last.
    pub fn last_high_score_rank(&self) -> Option<usize> {
        self.last_high_score_rank
    }

    /// The transient message on screen (a link that could not be opened).
    pub fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }

    /// Seconds the message has left.
    pub fn message_time_left(&self) -> f64 {
        self.message_time_left
    }

    /// How many storage writes failed so far (the game carries on regardless).
    pub fn storage_failures(&self) -> u64 {
        self.storage_failures
    }

    /// The session's log.
    pub fn log(&self) -> &GameLog {
        &self.log
    }

    /// Writes a line to the session's log (the game's own lines go here too).
    pub fn write_log(&mut self, line: impl AsRef<str>) {
        self.log.write(line);
    }

    /// The game events of the steps since the last take.
    pub fn events(&self) -> &[GameEvent] {
        &self.events
    }

    /// Takes the game events (the game turns them into particles and flashes).
    pub fn take_events(&mut self) -> Vec<GameEvent> {
        std::mem::take(&mut self.events)
    }

    /// Takes the requests for the world outside.
    pub fn take_requests(&mut self) -> Vec<SessionRequest> {
        std::mem::take(&mut self.requests)
    }

    /// The requests waiting (not taken).
    pub fn requests(&self) -> &[SessionRequest] {
        &self.requests
    }

    /// Takes the screen changes (from, to) since the last take.
    pub fn take_screen_changes(&mut self) -> Vec<(GameScreen, GameScreen)> {
        std::mem::take(&mut self.screen_changes)
    }

    /// The mixer levels the settings ask for.
    pub fn volume_levels(&self) -> VolumeLevels {
        VolumeLevels { master: self.settings.master_volume(), music: self.settings.music_volume(), effects: self.settings.effects_volume() }
    }

    // ---- what the game tells the session ---------------------------------------------------

    /// Advances everything by one fixed step: `dt` seconds, the menu presses since the last
    /// step and the held play input.
    pub fn update(&mut self, dt: f64, menu: MenuInput, play: GameInput) {
        self.time += dt;
        self.update_message(dt);
        let before = self.screens.current_screen();
        self.processed = 0;
        self.screens.update(dt, menu);
        self.play_menu_sounds(before, menu);
        self.process_commands();
        let screen = self.screens.current_screen();
        if screen == GameScreen::Playing && self.game.is_some() {
            let game = self.game.as_mut().expect("checked");
            game.step(dt, play);
            let events: Vec<GameEvent> = game.events().items().to_vec();
            self.handle_game_events(&events);
            self.process_commands();
        } else if screen == GameScreen::Attract && self.attract.is_some() {
            let attract = self.attract.as_mut().expect("checked");
            let input = self.pilot.decide(attract);
            attract.step(dt, input);
            let events: Vec<GameEvent> = attract.events().items().to_vec();
            let ended = attract.is_game_over() || attract.phase() == StagePhase::SectorComplete;
            self.keep_events(&events);
            if ended {
                self.screens.notify_attract_ended();
                self.process_commands();
            }
        }
    }

    /// The splash has finished: go to the title (does nothing once past the splash).
    pub fn notify_splash_complete(&mut self) {
        self.processed = self.screens.commands().len();
        self.screens.notify_splash_complete();
        self.process_commands();
    }

    /// Asks for a link to be opened (a click on a card or a credits line, or the Kenney key).
    pub fn open_link(&mut self, url: &str) {
        let url = url.trim();
        if url.is_empty() {
            return;
        }
        self.log.write(format!("link: opening {url}"));
        self.requests.push(SessionRequest::Sound(sound_table::MENU_CONFIRM));
        self.requests.push(SessionRequest::OpenLink(url.to_string()));
    }

    /// A link could not be opened: the message shows from the next step.
    pub fn notify_link_failed(&mut self) {
        self.link_failed = true;
    }

    /// The device of the latest input changed (the prompts follow it; it is stored).
    pub fn note_device(&mut self, device: InputDevice) {
        if self.settings.last_input_device() != device {
            self.settings.set_last_input_device(device);
            self.save_settings();
        }
    }

    // ---- internals -------------------------------------------------------------------------

    fn create_machine(&self) -> ScreenStateMachine {
        let mut machine =
            ScreenStateMachine::new(SETTINGS_ROW_COUNT, self.settings.difficulty(), self.settings.ship_shape(), self.settings.ship_colour());
        machine.set_quit_offered(false);
        for level in Difficulty::ALL {
            machine.set_unlocked_sector(level, self.settings.unlocked_start_sector(level));
        }
        machine.set_last_name(self.settings.last_name());
        machine
    }

    fn save_settings(&mut self) {
        let failures = persistence::save_settings(self.storage.as_mut(), &self.settings, &self.options);
        self.note_storage(failures);
    }

    fn save_table(&mut self, difficulty: Difficulty) {
        let ok = persistence::save_high_scores(self.storage.as_mut(), &self.high_scores, difficulty);
        self.note_storage(usize::from(!ok));
    }

    fn note_storage(&mut self, failures: usize) {
        if failures > 0 {
            if self.storage_failures == 0 {
                self.log.write("storage: the browser's storage refused a write - nothing will be kept after this visit");
            }
            self.storage_failures += failures as u64;
        }
    }

    fn update_message(&mut self, dt: f64) {
        if std::mem::take(&mut self.link_failed) {
            self.message = Some(LINK_FAILED_MESSAGE.to_string());
            self.message_time_left = LINK_MESSAGE_SECONDS;
            self.log.write(format!("link: {LINK_FAILED_MESSAGE}"));
        }
        if self.message_time_left > 0.0 {
            self.message_time_left = (self.message_time_left - dt).max(0.0);
            if self.message_time_left <= 0.0 {
                self.message = None;
            }
        }
    }

    fn play_menu_sounds(&mut self, screen: GameScreen, menu: MenuInput) {
        if matches!(screen, GameScreen::Playing | GameScreen::Attract | GameScreen::Splash) {
            return;
        }
        let cue = if menu.confirm || menu.start {
            sound_table::MENU_CONFIRM
        } else if menu.back {
            sound_table::MENU_BACK
        } else if menu.up || menu.down || menu.left || menu.right {
            sound_table::MENU_MOVE
        } else {
            return;
        };
        self.requests.push(SessionRequest::Sound(cue));
    }

    fn process_commands(&mut self) {
        while self.processed < self.screens.commands().len() {
            let command = self.screens.commands()[self.processed].clone();
            self.processed += 1;
            self.handle(command);
        }
        if self.rebuild_machine && self.screens.current_screen() == GameScreen::Title {
            // The machine holds the ship and difficulty it offers first; a changed default takes
            // effect through a fresh machine, fast-forwarded to the title already on show.
            self.rebuild_machine = false;
            self.screens = self.create_machine();
            self.screens.notify_splash_complete();
            self.processed = self.screens.commands().len();
        }
    }

    fn handle(&mut self, command: ScreenCommand) {
        match command.kind {
            ScreenCommandKind::ScreenChanged => {
                if let Some(screen) = GameScreen::from_index(command.value) {
                    self.on_screen_changed(screen);
                }
            }
            ScreenCommandKind::StartNewGame => self.start_new_game(command.value),
            ScreenCommandKind::BeginSector => {
                if let Some(game) = self.game.as_mut() {
                    if game.phase() == StagePhase::SectorComplete && game.begin_next_sector().is_err() {
                        self.log.write("sector: the next sector could not begin");
                    }
                }
                let sector = self.game.as_ref().map(|g| g.sector()).unwrap_or(command.value);
                self.log.write(format!("sector {sector} begins: {}", sector_rules::name_of(sector)));
            }
            ScreenCommandKind::PauseGame => self.requests.push(SessionRequest::Music(MusicCall::Pause)),
            ScreenCommandKind::ResumeGame => self.requests.push(SessionRequest::Music(MusicCall::Resume)),
            ScreenCommandKind::AbandonGame => {
                if let Some(game) = &self.game {
                    let line = format!("game abandoned at sector {} with {} points", game.sector(), game.score());
                    self.log.write(line);
                }
                self.game = None;
            }
            ScreenCommandKind::SubmitHighScore => self.submit_high_score(&command.text),
            ScreenCommandKind::OpenKenneyLink => self.open_link(credits::BUNDLE_URL),
            ScreenCommandKind::AdjustSetting => self.adjust_setting(command.value, command.delta),
            ScreenCommandKind::ActivateSetting => self.activate_setting(command.value),
            ScreenCommandKind::StartAttract => {
                let setup = GameSetup::new(
                    Difficulty::Cadet,
                    1,
                    self.seeds.next_int(i32::MAX),
                    self.seeds.next_int(GameSetup::SHIP_SHAPE_COUNT),
                    self.seeds.next_int(GameSetup::SHIP_COLOUR_COUNT),
                );
                self.attract = Some(GameSimulation::new(setup));
                self.log.write("attract: the demo pilot takes over");
            }
            ScreenCommandKind::StopAttract => {
                if let Some(demo) = &self.attract {
                    let line = format!("attract: demo ended - {} points, wave {}, {} steps", demo.score(), demo.wave(), demo.step_count());
                    self.log.write(line);
                }
                self.attract = None;
            }
            // Not offered on the browser's title menu (a page cannot close itself).
            ScreenCommandKind::QuitGame => self.log.write("quit asked for - a browser page stays open"),
        }
    }

    fn on_screen_changed(&mut self, screen: GameScreen) {
        let from = self.shown_screen;
        self.shown_screen = screen;
        self.log.write(format!("screen: {from:?} -> {screen:?}"));
        match screen {
            GameScreen::Title => {
                self.game = None;
                self.last_high_score_rank = None;
                self.set_music(MusicMoment::Title, 0);
            }
            GameScreen::SectorBriefing => {
                let sector = self.screens.current_sector();
                self.set_music(MusicMoment::Sector, sector);
            }
            GameScreen::GameOver => {
                let sector = self.music_sector;
                self.set_music(MusicMoment::GameOver, sector);
            }
            GameScreen::Settings => self.settings_menu.open(),
            _ => {}
        }
        self.screen_changes.push((from, screen));
    }

    fn set_music(&mut self, moment: MusicMoment, sector: i32) {
        if moment == self.music && sector == self.music_sector {
            return;
        }
        self.music = moment;
        self.music_sector = sector;
        let call = match moment {
            MusicMoment::Title => MusicCall::Title,
            MusicMoment::Sector => MusicCall::Sector(sector),
            MusicMoment::Boss => MusicCall::Boss(sector),
            MusicMoment::GameOver => MusicCall::GameOver,
        };
        self.requests.push(SessionRequest::Music(call));
    }

    fn start_new_game(&mut self, start_sector: i32) {
        let setup = GameSetup::new(
            self.screens.difficulty(),
            start_sector.max(1),
            self.seeds.next_int(i32::MAX),
            self.screens.ship_shape(),
            self.screens.ship_colour(),
        );
        self.settings.set_ship_shape(setup.ship_shape());
        self.settings.set_ship_colour(setup.ship_colour());
        self.settings.set_difficulty(setup.difficulty());
        self.save_settings();
        self.log.write(format!(
            "new game: {}, sector {}, {}, seed {}",
            setup.difficulty().name(),
            setup.start_sector(),
            SettingsMenu::ship_name(setup.ship_shape(), setup.ship_colour()),
            setup.seed()
        ));
        self.game = Some(GameSimulation::new(setup));
    }

    fn keep_events(&mut self, events: &[GameEvent]) {
        let room = MAX_KEPT_EVENTS.saturating_sub(self.events.len());
        self.events.extend(events.iter().take(room).copied());
    }

    fn handle_game_events(&mut self, events: &[GameEvent]) {
        self.keep_events(events);
        for event in events {
            if let Some(cue) = sound_table::cue_for(event) {
                self.requests.push(SessionRequest::Sound(cue));
            }
            if self.options.rumble {
                if let Some(cue) = rumble::rumble_for(event) {
                    self.requests.push(SessionRequest::Rumble(cue));
                }
            }
            let Some(game) = self.game.as_ref() else { continue };
            let (sector, score, difficulty, phase, wave, lives) =
                (game.sector(), game.score(), game.setup().difficulty(), game.phase(), game.wave(), game.player().lives());
            match event.kind {
                GameEventKind::WaveStarted => self.log.write(format!("sector {sector} wave {} - score {score}, lives {lives}", event.value)),
                GameEventKind::PlayerDestroyed => {
                    let place = if matches!(phase, StagePhase::BossWarning | StagePhase::BossFight) {
                        "the boss fight".to_string()
                    } else {
                        format!("wave {wave}")
                    };
                    self.log.write(format!("ship lost in sector {sector} {place} - lives left {}", event.value));
                }
                GameEventKind::BossDefeated => self.log.write(format!("boss of sector {sector} defeated - score {score}")),
                GameEventKind::BossIncoming => {
                    self.log.write(format!("boss incoming in sector {sector}"));
                    self.set_music(MusicMoment::Boss, sector);
                }
                GameEventKind::SectorCleared => {
                    self.settings.record_sector_cleared(difficulty, event.value);
                    self.save_settings();
                    self.log.write(format!("sector {} cleared on {} - score {score}", event.value, difficulty.name()));
                    self.screens.notify_sector_cleared(event.value);
                }
                GameEventKind::GameOver => {
                    let qualifies = self.high_scores.qualifies(difficulty, score);
                    self.log.write(format!(
                        "game over: {score} points in sector {sector} on {}{}",
                        difficulty.name(),
                        if qualifies { " - a new high score" } else { " - no high score" }
                    ));
                    self.screens.notify_game_over(score, qualifies);
                }
                _ => {}
            }
        }
    }

    fn submit_high_score(&mut self, name: &str) {
        let difficulty = self.screens.difficulty();
        let sector = self.game.as_ref().map(|g| g.sector()).unwrap_or_else(|| self.screens.current_sector());
        let score = self.screens.final_score();
        self.last_high_score_rank = self.high_scores.insert(difficulty, name, score, sector);
        self.save_table(difficulty);
        self.settings.set_last_name(name);
        self.save_settings();
        self.requests.push(SessionRequest::Sound(sound_table::HIGH_SCORE));
        let rank = self.last_high_score_rank.map(|r| (r + 1).to_string()).unwrap_or_else(|| "-".to_string());
        self.log.write(format!("high scores: saved {name} {score} (sector {sector}) on {} at rank {rank}", difficulty.name()));
    }

    fn adjust_setting(&mut self, row: i32, delta: i32) {
        if row == RUMBLE_ROW {
            if delta != 0 {
                self.toggle_rumble();
            }
            return;
        }
        let change = self.settings_menu.adjust(row, delta, &mut self.settings);
        self.apply(change);
    }

    fn activate_setting(&mut self, row: i32) {
        if row == RUMBLE_ROW {
            self.toggle_rumble();
            return;
        }
        let change = self.settings_menu.activate(row, &mut self.high_scores);
        self.apply(change);
    }

    fn toggle_rumble(&mut self) {
        self.options.rumble = !self.options.rumble;
        self.save_settings();
        self.log.write(format!("settings: rumble {}", if self.options.rumble { "on" } else { "off" }));
    }

    fn apply(&mut self, change: SettingsChange) {
        match change {
            SettingsChange::None | SettingsChange::ResetArmed => return,
            SettingsChange::Volumes => {
                let levels = self.volume_levels();
                self.requests.push(SessionRequest::Levels(levels));
            }
            SettingsChange::GamepadProfile => self.log.write(format!("settings: gamepad profile {}", self.settings.gamepad_profile().name())),
            SettingsChange::Defaults => self.rebuild_machine = true,
            SettingsChange::HighScoresReset => {
                for level in Difficulty::ALL {
                    self.save_table(level);
                }
                self.log.write("settings: every high-score table cleared");
            }
        }
        self.save_settings();
    }
}

impl std::fmt::Debug for GameSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GameSession")
            .field("screen", &self.current_screen())
            .field("time", &self.time)
            .field("game", &self.game.as_ref().map(|g| (g.sector(), g.score())))
            .finish_non_exhaustive()
    }
}
