//! The screens: one painter per screen of the rules' screen flow, each turning the session into
//! DRAW LISTS, kept by the [`ScreenDirector`] (one screen open at a time, following the screen
//! state machine), plus the start splash shown before the engine's start action.

pub mod kenney_card;
pub mod painters;
pub mod prompts;
pub mod start_splash;
pub mod ui;

use brixinvaders_rules::{GameScreen, GamepadProfile, InputDevice};

use crate::credits::{credits_lines, CreditsLine};
use crate::rendering::frame::FrameLists;
use crate::rendering::playfield_painter::PlayfieldPainter;
use crate::session::GameSession;

/// Everything a screen needs to draw one frame.
pub struct PaintContext<'a> {
    /// The session.
    pub session: &'a GameSession,
    /// The frame being built.
    pub frame: &'a mut FrameLists,
    /// The playfield painter (worlds, flashes, stars).
    pub playfield: &'a mut PlayfieldPainter,
    /// The device the prompts are shown for.
    pub device: InputDevice,
    /// The gamepad profile (which buttons fire and bomb).
    pub profile: GamepadProfile,
    /// The gamepad status line on the settings screen.
    pub gamepad_status: &'a str,
}

impl PaintContext<'_> {
    /// Seconds of session time.
    pub fn time(&self) -> f64 {
        self.session.time()
    }
}

/// Keeps the painter of the screen on show open (see the module documentation).
#[derive(Clone, Debug)]
pub struct ScreenDirector {
    current: GameScreen,
    open: bool,
    open_time: f64,
    credits: Vec<CreditsLine>,
}

impl Default for ScreenDirector {
    fn default() -> Self {
        ScreenDirector { current: GameScreen::Splash, open: false, open_time: 0.0, credits: Vec::new() }
    }
}

impl ScreenDirector {
    /// A director with no screen open yet.
    pub fn new() -> ScreenDirector {
        ScreenDirector::default()
    }

    /// The screen whose painter is open.
    pub fn current(&self) -> GameScreen {
        self.current
    }

    /// Seconds since the open screen opened.
    pub fn open_time(&self) -> f64 {
        self.open_time
    }

    /// Whether every screen has a painter (every screen of the rules' flow is painted).
    pub fn covers_every_screen() -> bool {
        GameScreen::ALL.iter().all(|s| painters::has_painter(*s))
    }

    /// Opens the painter of `screen` when it is not already open.
    pub fn follow(&mut self, screen: GameScreen) {
        if self.open && screen == self.current {
            return;
        }
        self.open = true;
        self.current = screen;
        self.open_time = 0.0;
        if screen == GameScreen::Credits {
            self.credits = credits_lines();
        }
    }

    /// Advances the open painter's clock.
    pub fn update(&mut self, dt: f64) {
        self.open_time += dt;
    }

    /// Draws the open screen.
    pub fn paint(&self, context: &mut PaintContext<'_>) {
        if self.open {
            painters::paint(self.current, self.open_time, &self.credits, context);
        }
    }
}

#[cfg(test)]
mod tests;
