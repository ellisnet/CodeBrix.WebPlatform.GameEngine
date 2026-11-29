//! An unattended player for self-tests: it walks the menus and plays real games with the
//! attract-mode pilot, so a run with no hands on the controls still reaches play, sector clears,
//! bosses, a game over and the high-score entry. Real input still works beside it (the game uses
//! the pilot's input only when the player gave none).

use brixinvaders_rules::{AttractPilot, GameInput, GameScreen, MenuInput, ScreenStateMachine, TitleMenuItem};

use super::game_session::GameSession;

/// How long the pilot waits on a menu screen before confirming.
pub const MENU_DELAY_SECONDS: f64 = 1.2;

/// The autopilot (see the module documentation).
#[derive(Clone, Copy, Debug, Default)]
pub struct AutoPilot {
    pilot: AttractPilot,
}

impl AutoPilot {
    /// An autopilot.
    pub fn new() -> AutoPilot {
        AutoPilot::default()
    }

    /// The menu press the autopilot makes this step (none while playing or before the delay).
    pub fn menu(&self, session: &GameSession) -> MenuInput {
        let screens = session.screens();
        let waited = screens.screen_time() >= MENU_DELAY_SECONDS;
        let confirm = MenuInput { confirm: true, ..MenuInput::NONE };
        match screens.current_screen() {
            GameScreen::Title if waited && screens.title_cursor() == TitleMenuItem::Play => confirm,
            GameScreen::Title if waited => MenuInput { up: true, ..MenuInput::NONE },
            GameScreen::ShipSelect
            | GameScreen::DifficultySelect
            | GameScreen::SectorBriefing
            | GameScreen::SectorClear
            | GameScreen::HighScoreEntry
            | GameScreen::HighScores
                if waited =>
            {
                confirm
            }
            GameScreen::GameOver if screens.screen_time() >= ScreenStateMachine::GAME_OVER_MIN_SECONDS + 1.0 => confirm,
            _ => MenuInput::NONE,
        }
    }

    /// The play input the autopilot uses this step (none when no game is being played).
    pub fn play(&self, session: &GameSession) -> GameInput {
        match session.game() {
            Some(game) if session.current_screen() == GameScreen::Playing => self.pilot.decide(game),
            _ => GameInput::NONE,
        }
    }
}
