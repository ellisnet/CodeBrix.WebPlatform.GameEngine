//! The screen flow ([`ScreenStateMachine`]), menu input ([`MenuInput`]), the commands the
//! machine gives the game ([`ScreenCommand`]) and three-letter name entry ([`NameEntry`]).

use std::fmt;

use crate::difficulty::Difficulty;
use crate::sectors::sector_rules;
use crate::settings::SettingsMenu;
use crate::simulation::GameSetup;

/// The game's screens.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum GameScreen {
    /// The start-up splash overlay.
    #[default]
    Splash = 0,
    /// The title screen with its menu.
    Title = 1,
    /// The attract-mode demo (the pilot plays a wave).
    Attract = 2,
    /// Ship shape and colour selection.
    ShipSelect = 3,
    /// Difficulty (and start sector) selection.
    DifficultySelect = 4,
    /// The sector briefing with the Kenney card.
    SectorBriefing = 5,
    /// In play.
    Playing = 6,
    /// The pause overlay over the frozen game.
    Paused = 7,
    /// Sector clear summary.
    SectorClear = 8,
    /// Game over.
    GameOver = 9,
    /// Three-letter high-score name entry.
    HighScoreEntry = 10,
    /// The high-score tables.
    HighScores = 11,
    /// Settings.
    Settings = 12,
    /// Credits.
    Credits = 13,
}

impl GameScreen {
    /// Every screen, in index order.
    pub const ALL: [GameScreen; 14] = [
        GameScreen::Splash,
        GameScreen::Title,
        GameScreen::Attract,
        GameScreen::ShipSelect,
        GameScreen::DifficultySelect,
        GameScreen::SectorBriefing,
        GameScreen::Playing,
        GameScreen::Paused,
        GameScreen::SectorClear,
        GameScreen::GameOver,
        GameScreen::HighScoreEntry,
        GameScreen::HighScores,
        GameScreen::Settings,
        GameScreen::Credits,
    ];

    /// The screen's index (the value of a `ScreenChanged` command).
    pub fn index(self) -> i32 {
        self as i32
    }

    /// The screen with an index, or `None`.
    pub fn from_index(index: i32) -> Option<GameScreen> {
        usize::try_from(index).ok().and_then(|i| Self::ALL.get(i).copied())
    }
}

/// The title menu, top to bottom.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum TitleMenuItem {
    /// Start a game (ship select).
    #[default]
    Play = 0,
    /// High-score tables.
    HighScores = 1,
    /// Settings.
    Settings = 2,
    /// Credits.
    Credits = 3,
    /// Leave the game (the machine gives [`ScreenCommandKind::QuitGame`]; the host decides what
    /// leaving means).
    Quit = 4,
}

impl TitleMenuItem {
    /// Every item, top to bottom.
    pub const ALL: [TitleMenuItem; 5] =
        [TitleMenuItem::Play, TitleMenuItem::HighScores, TitleMenuItem::Settings, TitleMenuItem::Credits, TitleMenuItem::Quit];

    /// Every item but [`TitleMenuItem::Quit`], top to bottom: the menu of a host that cannot close
    /// itself (a browser page); see [`ScreenStateMachine::set_quit_offered`].
    pub const WITHOUT_QUIT: [TitleMenuItem; 4] =
        [TitleMenuItem::Play, TitleMenuItem::HighScores, TitleMenuItem::Settings, TitleMenuItem::Credits];
}

/// The pause overlay menu, top to bottom.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum PauseMenuItem {
    /// Back to the game.
    #[default]
    Resume = 0,
    /// Abandon the game and return to the title.
    QuitToTitle = 1,
}

/// One frame of menu input, edge-detected (true only in the frame the key or button went
/// down). The game maps keyboard, gamepad and touch onto the same actions: arrows / D-pad / stick
/// = up, down, left, right; Enter / A = confirm; Escape / B = back; Escape = pause; gamepad Start
/// = start; K / Y = the Kenney link.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct MenuInput {
    /// Up pressed.
    pub up: bool,
    /// Down pressed.
    pub down: bool,
    /// Left pressed.
    pub left: bool,
    /// Right pressed.
    pub right: bool,
    /// Confirm pressed.
    pub confirm: bool,
    /// Back pressed.
    pub back: bool,
    /// Pause pressed.
    pub pause: bool,
    /// Start pressed.
    pub start: bool,
    /// Kenney link (K / Y) pressed.
    pub kenney_link: bool,
    /// Any other activity (keys and buttons that count as input and do nothing else).
    pub other: bool,
}

impl MenuInput {
    /// No input.
    pub const NONE: MenuInput = MenuInput {
        up: false,
        down: false,
        left: false,
        right: false,
        confirm: false,
        back: false,
        pause: false,
        start: false,
        kenney_link: false,
        other: false,
    };

    /// True when anything at all was pressed.
    pub fn has_any_input(&self) -> bool {
        self.up
            || self.down
            || self.left
            || self.right
            || self.confirm
            || self.back
            || self.pause
            || self.start
            || self.kenney_link
            || self.other
    }
}

/// What the screen state machine asks the game to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ScreenCommandKind {
    /// The screen changed. Value = the new [`GameScreen`]'s index.
    ScreenChanged,
    /// Create a new [`crate::GameSimulation`] (difficulty, ship and start sector from the
    /// machine). Value = start sector.
    StartNewGame,
    /// Start playing a sector (the first one, or [`crate::GameSimulation::begin_next_sector`]).
    /// Value = sector.
    BeginSector,
    /// Stop stepping the simulation (the pause overlay is shown).
    PauseGame,
    /// Resume stepping the simulation.
    ResumeGame,
    /// Throw the running game away (quit to title from the pause overlay).
    AbandonGame,
    /// Store the high score. Text = the three-letter name; the game supplies score, sector and
    /// difficulty.
    SubmitHighScore,
    /// Open the Kenney bundle link in the browser.
    OpenKenneyLink,
    /// Change a setting. Value = settings row, delta = -1 or +1.
    AdjustSetting,
    /// Activate a setting (e.g. "reset high scores"). Value = settings row.
    ActivateSetting,
    /// Start the attract-mode demo simulation.
    StartAttract,
    /// Stop the attract-mode demo simulation.
    StopAttract,
    /// The player chose Quit on the title. The screen does not change; the host decides what
    /// leaving means.
    QuitGame,
}

/// A request from the screen state machine to the game.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ScreenCommand {
    /// The kind.
    pub kind: ScreenCommandKind,
    /// Kind-specific integer.
    pub value: i32,
    /// Kind-specific delta.
    pub delta: i32,
    /// Kind-specific text.
    pub text: String,
}

impl ScreenCommand {
    /// A command with no value, delta or text.
    pub fn new(kind: ScreenCommandKind) -> Self {
        Self { kind, value: 0, delta: 0, text: String::new() }
    }

    /// A command with a value.
    pub fn with_value(kind: ScreenCommandKind, value: i32) -> Self {
        Self { value, ..Self::new(kind) }
    }
}

impl fmt::Display for ScreenCommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}(value={}, delta={}, text='{}')", self.kind, self.value, self.delta, self.text)
    }
}

/// Three-letter name entry for keyboard, gamepad or touch: up / down cycle the letter under the
/// cursor (wrapping through A..Z then 0..9), left / right move the cursor, confirm moves right and
/// on the last letter completes the entry, back moves left.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct NameEntry {
    letters: [usize; 3],
    cursor: usize,
    complete: bool,
}

impl Default for NameEntry {
    fn default() -> Self {
        Self::new("AAA")
    }
}

impl NameEntry {
    /// Letters in a name.
    pub const LENGTH: usize = 3;

    /// The characters a name may contain, in cycling order.
    pub const ALPHABET: &'static str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";

    /// Creates an entry starting from a name (normalised; "AAA" when empty).
    pub fn new(initial_name: &str) -> Self {
        let name = Self::normalize(initial_name);
        let mut letters = [0usize; 3];
        for (slot, c) in letters.iter_mut().zip(name.chars()) {
            *slot = Self::ALPHABET.find(c).unwrap_or(0);
        }
        Self { letters, cursor: 0, complete: false }
    }

    /// Cursor position, 0..2.
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// True once confirmed on the last letter.
    pub fn is_complete(&self) -> bool {
        self.complete
    }

    /// The name as entered so far.
    pub fn name(&self) -> String {
        self.letters.iter().map(|&index| Self::alphabet_char(index)).collect()
    }

    /// Normalises any text to a valid three-character name: upper case, characters outside
    /// [`Self::ALPHABET`] become 'A', padded with 'A' or cut to three.
    pub fn normalize(name: &str) -> String {
        let mut chars = name.chars().map(|c| c.to_ascii_uppercase());
        (0..Self::LENGTH)
            .map(|_| match chars.next() {
                Some(c) if Self::ALPHABET.contains(c) => c,
                _ => 'A',
            })
            .collect()
    }

    /// The letter at a position (clamped to 0..2).
    pub fn letter_at(&self, position: usize) -> char {
        Self::alphabet_char(self.letters[position.min(Self::LENGTH - 1)])
    }

    /// Cycles the letter under the cursor forward (Z -> 0, 9 -> A).
    pub fn up(&mut self) {
        self.cycle(1);
    }

    /// Cycles the letter under the cursor backward (A -> 9).
    pub fn down(&mut self) {
        self.cycle(-1);
    }

    /// Moves the cursor left (stops at 0).
    pub fn left(&mut self) {
        if !self.complete && self.cursor > 0 {
            self.cursor -= 1;
        }
    }

    /// Moves the cursor right (stops at 2).
    pub fn right(&mut self) {
        if !self.complete && self.cursor < Self::LENGTH - 1 {
            self.cursor += 1;
        }
    }

    /// Moves right, or completes the entry on the last letter.
    pub fn confirm(&mut self) {
        if self.complete {
            return;
        }
        if self.cursor < Self::LENGTH - 1 {
            self.cursor += 1;
        } else {
            self.complete = true;
        }
    }

    /// Applies one frame of menu input. Returns true when this input completed the entry.
    pub fn handle(&mut self, input: MenuInput) -> bool {
        if self.complete {
            return false;
        }
        if input.up {
            self.up();
        }
        if input.down {
            self.down();
        }
        if input.left || input.back {
            self.left();
        }
        if input.right {
            self.right();
        }
        if input.confirm || input.start {
            self.confirm();
        }
        self.complete
    }

    fn cycle(&mut self, delta: i32) {
        if self.complete {
            return;
        }
        let count = Self::ALPHABET.len() as i32;
        self.letters[self.cursor] = (self.letters[self.cursor] as i32 + delta).rem_euclid(count) as usize;
    }

    fn alphabet_char(index: usize) -> char {
        char::from(Self::ALPHABET.as_bytes()[index])
    }
}

/// The screen flow: Splash -> Title (attract mode after 15 s idle) -> ShipSelect ->
/// DifficultySelect -> SectorBriefing -> Playing (Paused overlay) -> SectorClear ->
/// SectorBriefing ... -> GameOver -> HighScoreEntry -> HighScores -> Title; Settings, HighScores
/// and Credits are reachable from the title menu.
///
/// Per frame the game calls [`Self::update`] first, then any `notify_*` method the simulation's
/// events call for, then acts on [`Self::commands`] (cleared at the start of the next update).
#[derive(Clone, Debug, PartialEq)]
pub struct ScreenStateMachine {
    commands: Vec<ScreenCommand>,
    unlocked_sector: [i32; 4],
    current_screen: GameScreen,
    previous_screen: GameScreen,
    screen_time: f64,
    idle_time: f64,
    title_cursor: TitleMenuItem,
    pause_cursor: PauseMenuItem,
    settings_cursor: i32,
    settings_item_count: i32,
    ship_shape: i32,
    ship_colour: i32,
    difficulty: Difficulty,
    start_sector: i32,
    current_sector: i32,
    final_score: i64,
    pending_high_score: bool,
    name_entry: NameEntry,
    last_name: String,
    high_score_view_difficulty: Difficulty,
    quit_offered: bool,
}

impl Default for ScreenStateMachine {
    fn default() -> Self {
        Self::new(Self::DEFAULT_SETTINGS_ITEM_COUNT, Difficulty::Pilot, 0, 0)
    }
}

impl ScreenStateMachine {
    /// Idle seconds on the title before attract mode starts.
    pub const ATTRACT_IDLE_SECONDS: f64 = 15.0;

    /// Longest attract-mode run before returning to the title.
    pub const ATTRACT_MAX_SECONDS: f64 = 45.0;

    /// The splash gives way to the title after this long even if the overlay never reports
    /// completion.
    pub const SPLASH_MAX_SECONDS: f64 = 8.0;

    /// The briefing ignores confirm for this long (so a held button does not skip it).
    pub const BRIEFING_MIN_SECONDS: f64 = 1.0;

    /// The sector-clear screen ignores confirm for this long.
    pub const SECTOR_CLEAR_MIN_SECONDS: f64 = 1.0;

    /// The game-over screen ignores confirm for this long.
    pub const GAME_OVER_MIN_SECONDS: f64 = 2.0;

    /// The game-over screen moves on by itself after this long.
    pub const GAME_OVER_AUTO_SECONDS: f64 = 8.0;

    /// Highest start sector that can be unlocked (the first loop's last sector).
    pub const MAX_UNLOCKABLE_SECTOR: i32 = sector_rules::SECTORS_PER_LOOP;

    /// Default number of settings rows: the rows of [`crate::SettingsMenu`].
    pub const DEFAULT_SETTINGS_ITEM_COUNT: i32 = SettingsMenu::ROW_COUNT;

    /// Creates the machine on the splash screen with a number of settings rows, the default
    /// difficulty and the default ship (shape and colour wrap into range).
    ///
    /// # Panics
    ///
    /// When `settings_item_count` is not positive.
    pub fn new(settings_item_count: i32, difficulty: Difficulty, ship_shape: i32, ship_colour: i32) -> Self {
        assert!(settings_item_count > 0, "ScreenStateMachine: the settings item count must be positive");
        Self {
            commands: Vec::new(),
            unlocked_sector: [1; 4],
            current_screen: GameScreen::Splash,
            previous_screen: GameScreen::Splash,
            screen_time: 0.0,
            idle_time: 0.0,
            title_cursor: TitleMenuItem::Play,
            pause_cursor: PauseMenuItem::Resume,
            settings_cursor: 0,
            settings_item_count,
            ship_shape: wrap(ship_shape, GameSetup::SHIP_SHAPE_COUNT),
            ship_colour: wrap(ship_colour, GameSetup::SHIP_COLOUR_COUNT),
            difficulty,
            start_sector: 1,
            current_sector: 1,
            final_score: 0,
            pending_high_score: false,
            name_entry: NameEntry::default(),
            last_name: "AAA".to_string(),
            high_score_view_difficulty: Difficulty::Cadet,
            quit_offered: true,
        }
    }

    /// Whether the title menu offers [`TitleMenuItem::Quit`] (true unless
    /// [`set_quit_offered`](Self::set_quit_offered) left it out).
    pub fn quit_offered(&self) -> bool {
        self.quit_offered
    }

    /// Offers [`TitleMenuItem::Quit`] on the title menu (true, the default) or leaves it out
    /// (false: a browser page cannot close itself). Leaving it out with the cursor on Quit moves
    /// the cursor to the first item.
    pub fn set_quit_offered(&mut self, offered: bool) {
        self.quit_offered = offered;
        if !offered && self.title_cursor == TitleMenuItem::Quit {
            self.title_cursor = TitleMenuItem::Play;
        }
    }

    /// The title menu's items, top to bottom ([`TitleMenuItem::ALL`], or
    /// [`TitleMenuItem::WITHOUT_QUIT`] when Quit is not offered).
    pub fn title_items(&self) -> &'static [TitleMenuItem] {
        if self.quit_offered {
            &TitleMenuItem::ALL
        } else {
            &TitleMenuItem::WITHOUT_QUIT
        }
    }

    /// The current screen.
    pub fn current_screen(&self) -> GameScreen {
        self.current_screen
    }

    /// The screen before the current one.
    pub fn previous_screen(&self) -> GameScreen {
        self.previous_screen
    }

    /// Seconds on the current screen.
    pub fn screen_time(&self) -> f64 {
        self.screen_time
    }

    /// Seconds since the last input.
    pub fn idle_time(&self) -> f64 {
        self.idle_time
    }

    /// Commands produced since the start of the last [`Self::update`].
    pub fn commands(&self) -> &[ScreenCommand] {
        &self.commands
    }

    /// Title menu cursor.
    pub fn title_cursor(&self) -> TitleMenuItem {
        self.title_cursor
    }

    /// Pause menu cursor.
    pub fn pause_cursor(&self) -> PauseMenuItem {
        self.pause_cursor
    }

    /// Settings cursor, 0..[`Self::settings_item_count`]-1.
    pub fn settings_cursor(&self) -> i32 {
        self.settings_cursor
    }

    /// Rows on the settings screen.
    pub fn settings_item_count(&self) -> i32 {
        self.settings_item_count
    }

    /// Selected ship shape, 0..2.
    pub fn ship_shape(&self) -> i32 {
        self.ship_shape
    }

    /// Selected ship colour, 0..3.
    pub fn ship_colour(&self) -> i32 {
        self.ship_colour
    }

    /// Selected difficulty.
    pub fn difficulty(&self) -> Difficulty {
        self.difficulty
    }

    /// Selected start sector (1..the unlocked sector of the difficulty).
    pub fn start_sector(&self) -> i32 {
        self.start_sector
    }

    /// The sector being briefed, played or cleared.
    pub fn current_sector(&self) -> i32 {
        self.current_sector
    }

    /// The final score reported by [`Self::notify_game_over`].
    pub fn final_score(&self) -> i64 {
        self.final_score
    }

    /// True when the last game's score qualifies for the high-score table.
    pub fn pending_high_score(&self) -> bool {
        self.pending_high_score
    }

    /// The name entry state (meaningful on [`GameScreen::HighScoreEntry`]).
    pub fn name_entry(&self) -> &NameEntry {
        &self.name_entry
    }

    /// The last name entered (it pre-fills the next entry).
    pub fn last_name(&self) -> &str {
        &self.last_name
    }

    /// The difficulty whose table the high-scores screen shows.
    pub fn high_score_view_difficulty(&self) -> Difficulty {
        self.high_score_view_difficulty
    }

    /// The highest start sector unlocked for a difficulty (1..5).
    pub fn unlocked_sector(&self, difficulty: Difficulty) -> i32 {
        self.unlocked_sector[difficulty.index()]
    }

    /// Restores a stored unlock (clamped to 1..5).
    pub fn set_unlocked_sector(&mut self, difficulty: Difficulty, sector: i32) {
        self.unlocked_sector[difficulty.index()] = sector.clamp(1, Self::MAX_UNLOCKABLE_SECTOR);
    }

    /// Restores the stored last name (normalised).
    pub fn set_last_name(&mut self, name: &str) {
        self.last_name = NameEntry::normalize(name);
    }

    /// Advances the timers and applies one frame of menu input.
    pub fn update(&mut self, dt: f64, input: MenuInput) {
        self.commands.clear();
        self.screen_time += dt.max(0.0);
        self.idle_time = if input.has_any_input() { 0.0 } else { self.idle_time + dt.max(0.0) };
        let confirm = input.confirm || input.start;
        match self.current_screen {
            GameScreen::Splash => {
                if confirm || input.back || self.screen_time >= Self::SPLASH_MAX_SECONDS {
                    self.go(GameScreen::Title);
                }
            }
            GameScreen::Title => self.update_title(input, confirm),
            GameScreen::Attract => {
                if input.has_any_input() || self.screen_time >= Self::ATTRACT_MAX_SECONDS {
                    self.commands.push(ScreenCommand::new(ScreenCommandKind::StopAttract));
                    self.go(GameScreen::Title);
                }
            }
            GameScreen::ShipSelect => self.update_ship_select(input, confirm),
            GameScreen::DifficultySelect => self.update_difficulty_select(input, confirm),
            GameScreen::SectorBriefing => {
                self.open_link_if_asked(input);
                if confirm && self.screen_time >= Self::BRIEFING_MIN_SECONDS {
                    self.commands.push(ScreenCommand::with_value(ScreenCommandKind::BeginSector, self.current_sector));
                    self.go(GameScreen::Playing);
                }
            }
            GameScreen::Playing => {
                if input.pause || input.start {
                    self.pause_cursor = PauseMenuItem::Resume;
                    self.commands.push(ScreenCommand::new(ScreenCommandKind::PauseGame));
                    self.go(GameScreen::Paused);
                }
            }
            GameScreen::Paused => self.update_paused(input),
            GameScreen::SectorClear => {
                self.open_link_if_asked(input);
                if confirm && self.screen_time >= Self::SECTOR_CLEAR_MIN_SECONDS {
                    self.current_sector += 1;
                    self.go(GameScreen::SectorBriefing);
                }
            }
            GameScreen::GameOver => {
                if (confirm && self.screen_time >= Self::GAME_OVER_MIN_SECONDS)
                    || self.screen_time >= Self::GAME_OVER_AUTO_SECONDS
                {
                    if self.pending_high_score {
                        self.name_entry = NameEntry::new(&self.last_name);
                        self.go(GameScreen::HighScoreEntry);
                    } else {
                        self.high_score_view_difficulty = self.difficulty;
                        self.go(GameScreen::Title);
                    }
                }
            }
            GameScreen::HighScoreEntry => {
                if self.name_entry.handle(input) {
                    self.last_name = self.name_entry.name();
                    self.pending_high_score = false;
                    self.high_score_view_difficulty = self.difficulty;
                    let mut command = ScreenCommand::new(ScreenCommandKind::SubmitHighScore);
                    command.text = self.name_entry.name();
                    self.commands.push(command);
                    self.go(GameScreen::HighScores);
                }
            }
            GameScreen::HighScores => {
                if input.left {
                    self.high_score_view_difficulty = self.high_score_view_difficulty.wrapped(-1);
                }
                if input.right {
                    self.high_score_view_difficulty = self.high_score_view_difficulty.wrapped(1);
                }
                if confirm || input.back {
                    self.go(GameScreen::Title);
                }
            }
            GameScreen::Settings => self.update_settings(input),
            GameScreen::Credits => {
                self.open_link_if_asked(input);
                if confirm || input.back {
                    self.go(GameScreen::Title);
                }
            }
        }
    }

    /// The splash overlay finished: go to the title.
    pub fn notify_splash_complete(&mut self) {
        if self.current_screen == GameScreen::Splash {
            self.go(GameScreen::Title);
        }
    }

    /// The simulation reported `SectorCleared`: show the sector-clear screen and unlock the next
    /// start sector (up to 5) on the current difficulty.
    pub fn notify_sector_cleared(&mut self, sector: i32) {
        if self.current_screen != GameScreen::Playing && self.current_screen != GameScreen::Paused {
            return;
        }
        self.current_sector = sector;
        let index = self.difficulty.index();
        self.unlocked_sector[index] = self.unlocked_sector[index].max((sector + 1).min(Self::MAX_UNLOCKABLE_SECTOR));
        self.go(GameScreen::SectorClear);
    }

    /// The simulation reported `GameOver`.
    pub fn notify_game_over(&mut self, final_score: i64, qualifies_for_high_score: bool) {
        if self.current_screen != GameScreen::Playing && self.current_screen != GameScreen::Paused {
            return;
        }
        self.final_score = final_score;
        self.pending_high_score = qualifies_for_high_score;
        self.go(GameScreen::GameOver);
    }

    /// The attract-mode simulation ended (its player ran out of lives): back to the title.
    pub fn notify_attract_ended(&mut self) {
        if self.current_screen == GameScreen::Attract {
            self.commands.push(ScreenCommand::new(ScreenCommandKind::StopAttract));
            self.go(GameScreen::Title);
        }
    }

    fn go(&mut self, screen: GameScreen) {
        self.previous_screen = self.current_screen;
        self.current_screen = screen;
        self.screen_time = 0.0;
        self.idle_time = 0.0;
        self.commands.push(ScreenCommand::with_value(ScreenCommandKind::ScreenChanged, screen.index()));
    }

    fn open_link_if_asked(&mut self, input: MenuInput) {
        if input.kenney_link {
            self.commands.push(ScreenCommand::new(ScreenCommandKind::OpenKenneyLink));
        }
    }

    fn update_title(&mut self, input: MenuInput, confirm: bool) {
        let items = self.title_items();
        let count = items.len() as i32;
        // The item's discriminant is its position in `items`: true for both lists, because
        // WITHOUT_QUIT leaves out only the LAST item of ALL. A list that leaves out an item in the
        // middle needs a position lookup here.
        if input.up {
            self.title_cursor = items[wrap(self.title_cursor as i32 - 1, count) as usize];
        }
        if input.down {
            self.title_cursor = items[wrap(self.title_cursor as i32 + 1, count) as usize];
        }
        if confirm {
            match self.title_cursor {
                TitleMenuItem::Play => self.go(GameScreen::ShipSelect),
                TitleMenuItem::HighScores => {
                    self.high_score_view_difficulty = self.difficulty;
                    self.go(GameScreen::HighScores);
                }
                TitleMenuItem::Settings => {
                    self.settings_cursor = 0;
                    self.go(GameScreen::Settings);
                }
                TitleMenuItem::Credits => self.go(GameScreen::Credits),
                TitleMenuItem::Quit => self.commands.push(ScreenCommand::new(ScreenCommandKind::QuitGame)),
            }
            return;
        }
        if self.idle_time >= Self::ATTRACT_IDLE_SECONDS {
            self.commands.push(ScreenCommand::new(ScreenCommandKind::StartAttract));
            self.go(GameScreen::Attract);
        }
    }

    fn update_ship_select(&mut self, input: MenuInput, confirm: bool) {
        if input.left {
            self.ship_shape = wrap(self.ship_shape - 1, GameSetup::SHIP_SHAPE_COUNT);
        }
        if input.right {
            self.ship_shape = wrap(self.ship_shape + 1, GameSetup::SHIP_SHAPE_COUNT);
        }
        if input.up {
            self.ship_colour = wrap(self.ship_colour - 1, GameSetup::SHIP_COLOUR_COUNT);
        }
        if input.down {
            self.ship_colour = wrap(self.ship_colour + 1, GameSetup::SHIP_COLOUR_COUNT);
        }
        if confirm {
            self.start_sector = self.start_sector.clamp(1, self.unlocked_sector(self.difficulty));
            self.go(GameScreen::DifficultySelect);
        } else if input.back {
            self.go(GameScreen::Title);
        }
    }

    fn update_difficulty_select(&mut self, input: MenuInput, confirm: bool) {
        if input.up {
            self.difficulty = self.difficulty.wrapped(-1);
        }
        if input.down {
            self.difficulty = self.difficulty.wrapped(1);
        }
        let unlocked = self.unlocked_sector(self.difficulty);
        if input.left {
            self.start_sector -= 1;
        }
        if input.right {
            self.start_sector += 1;
        }
        self.start_sector = self.start_sector.clamp(1, unlocked);
        if confirm {
            self.current_sector = self.start_sector;
            self.commands.push(ScreenCommand::with_value(ScreenCommandKind::StartNewGame, self.start_sector));
            self.go(GameScreen::SectorBriefing);
        } else if input.back {
            self.go(GameScreen::ShipSelect);
        }
    }

    fn update_paused(&mut self, input: MenuInput) {
        if input.pause || input.start || input.back {
            self.commands.push(ScreenCommand::new(ScreenCommandKind::ResumeGame));
            self.go(GameScreen::Playing);
            return;
        }
        if input.up || input.down {
            self.pause_cursor = if self.pause_cursor == PauseMenuItem::Resume {
                PauseMenuItem::QuitToTitle
            } else {
                PauseMenuItem::Resume
            };
        }
        if input.confirm {
            if self.pause_cursor == PauseMenuItem::Resume {
                self.commands.push(ScreenCommand::new(ScreenCommandKind::ResumeGame));
                self.go(GameScreen::Playing);
            } else {
                self.commands.push(ScreenCommand::new(ScreenCommandKind::AbandonGame));
                self.go(GameScreen::Title);
            }
        }
    }

    fn update_settings(&mut self, input: MenuInput) {
        if input.up {
            self.settings_cursor = wrap(self.settings_cursor - 1, self.settings_item_count);
        }
        if input.down {
            self.settings_cursor = wrap(self.settings_cursor + 1, self.settings_item_count);
        }
        if input.left {
            self.commands.push(ScreenCommand {
                delta: -1,
                ..ScreenCommand::with_value(ScreenCommandKind::AdjustSetting, self.settings_cursor)
            });
        }
        if input.right {
            self.commands.push(ScreenCommand {
                delta: 1,
                ..ScreenCommand::with_value(ScreenCommandKind::AdjustSetting, self.settings_cursor)
            });
        }
        if input.confirm || input.start {
            self.commands.push(ScreenCommand::with_value(ScreenCommandKind::ActivateSetting, self.settings_cursor));
        } else if input.back {
            self.go(GameScreen::Title);
        }
    }
}

fn wrap(value: i32, count: i32) -> i32 {
    value.rem_euclid(count)
}
