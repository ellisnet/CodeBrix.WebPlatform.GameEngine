//! THE SELF-TEST: the real game in a real browser, without a person, one PASS or FAIL line per check in the console
//! and a summary in the page's title ("DONE n passed, m failed"), so that a browser without a screen can run it and
//! its result be read back. It starts by itself when the address carries `?selftest`.
//!
//! It runs in two parts around a RELOAD of the page:
//!
//! 1. `?selftest` - empties the game's keys in local storage (before the game reads them), loads every file, shows
//!    the start splash, clicks Continue (the start action), walks the menus with real keys, plays, pauses (the music
//!    ducked), hides and shows the page, lets the autopilot play a game to its end, enters a high score with real
//!    keys, drives the menus with a simulated gamepad in both profiles (changing the profile in the settings), and
//!    taps the on-screen touch controls. Then it asks the driver to reload the page.
//! 2. `?selftest&phase=2&...` - after the reload, the high score and the settings must be read back from local
//!    storage; the counts of part 1 come along in the address, and the title gets the summary of both.
//!
//! THE DRIVER. What only a user can do - a click, a key, a tap, hiding the page, a reload - the page asks its driver
//! for with a console line `ACTION <what> ...` (`ACTION click X Y`, `ACTION key CODE HOLD_MS`, `ACTION tap X Y`,
//! `ACTION hide`, `ACTION show`, `ACTION navigate URL`; page coordinates in CSS pixels), and the driver (a headless
//! Chrome over its debugging protocol) does it as real input, so the browser treats it as the user's. A line
//! `MARK <name> ...` asks the driver for a check only it can make (what the network carried). Then the page reads
//! what the game and the engine did. The GAMEPAD is the one exception: a headless browser has no pad, so the
//! self-test puts the engine's simulated gamepad source in place of the browser's at the engine's state-reading seam,
//! and changes the simulated pad's buttons itself.

mod after_reload;
mod checks;
pub mod probe;

use brixinvaders_game::BrixInvadersGame;
use brixinvaders_rules::GameScreen;
use codebrix_gameengine::browser::codebrix_audio::browser::AudioEngine;
use codebrix_gameengine::browser::GameHost;
use codebrix_gameengine::Engine;

use crate::loading::LoadSummary;
use crate::web;

/// Which part of the self-test this page load runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// The first part (`?selftest`).
    First,
    /// After the reload (`?selftest&phase=2`), with the first part's counts and the score it entered.
    AfterReload {
        /// Checks passed in the first part.
        passed: usize,
        /// Checks failed in the first part.
        failed: usize,
        /// The high score the first part entered (0: none).
        score: i64,
    },
}

/// The self-test's part, from the address (None: no self-test).
pub fn mode() -> Option<Phase> {
    if !web::query_flag("selftest") {
        return None;
    }
    let number = |name: &str| web::query_value(name).and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);
    Some(match web::query_value("phase").as_deref() {
        Some("2") => Phase::AfterReload { passed: number("passed") as usize, failed: number("failed") as usize, score: number("score") },
        _ => Phase::First,
    })
}

/// What a check reports: Ok(details) for PASS, Err(details) for FAIL.
pub type Outcome = Result<String, String>;

/// Ok when `condition`, with `detail`; else Err with it.
pub fn verdict(condition: bool, detail: String) -> Outcome {
    if condition {
        Ok(detail)
    } else {
        Err(detail)
    }
}

/// Waits until `condition` holds (checked every 20 ms), at most `seconds`; true when it held.
pub async fn wait_for(seconds: f64, mut condition: impl FnMut() -> bool) -> bool {
    let until = web::now_ms() + seconds * 1000.0;
    while web::now_ms() < until {
        if condition() {
            return true;
        }
        web::sleep_ms(20.0).await;
    }
    condition()
}

/// Asks the driver for a user action (see THE DRIVER).
pub fn action(what: &str) {
    web::console_log(&format!("ACTION {what}"));
}

/// Asks the driver for one of its own checks (see THE DRIVER).
pub fn mark(what: &str) {
    web::console_log(&format!("MARK {what}"));
}

/// The running report.
#[derive(Debug, Default)]
pub struct Report {
    /// Checks passed.
    pub passed: usize,
    /// Checks failed.
    pub failed: usize,
}

impl Report {
    /// A line in the console.
    pub fn line(&mut self, text: String) {
        web::console_log(&text);
    }

    /// One check's outcome.
    pub fn check(&mut self, name: &str, outcome: Outcome) {
        match outcome {
            Ok(detail) => {
                self.passed += 1;
                self.line(format!("PASS {name}: {detail}"));
            }
            Err(detail) => {
                self.failed += 1;
                self.line(format!("FAIL {name}: {detail}"));
            }
        }
    }

    /// The summary in the title and the console.
    pub fn finish(&mut self) {
        let summary = format!("DONE {} passed, {} failed", self.passed, self.failed);
        web::set_title(&summary);
        self.line(summary);
    }
}

/// Runs `f` with the game and the engine (None while the host is busy).
pub fn game<R>(host: &GameHost, f: impl FnOnce(&mut BrixInvadersGame, &mut Engine) -> R) -> Option<R> {
    host.with_game(|g: &mut BrixInvadersGame, engine| f(g, engine))
}

/// The game's current screen.
pub fn screen(host: &GameHost) -> Option<GameScreen> {
    game(host, |g, _| g.session().current_screen())
}

/// The page's audio engine.
pub fn audio(host: &GameHost) -> Option<AudioEngine> {
    host.audio().map(|b| b.engine())
}

/// Presses a key for real (the driver) and waits until it is up again and a little after.
pub async fn key(code: &str, hold_ms: f64) {
    action(&format!("key {code} {hold_ms:.0}"));
    web::sleep_ms(hold_ms + 150.0).await;
}

/// Runs the self-test part `phase` once the game's files are in.
pub async fn run(phase: Phase, host: GameHost, summary: LoadSummary) {
    let mut report = Report::default();
    report.line("START self-test".to_string());
    match phase {
        Phase::First => checks::run(&mut report, host, summary).await,
        Phase::AfterReload { passed, failed, score } => {
            report.passed = passed;
            report.failed = failed;
            report.line(format!("(the first part: {passed} passed, {failed} failed; the page was reloaded)"));
            after_reload::run(&mut report, host, score).await;
            report.finish();
        }
    }
}

/// The self-test when the files could not be loaded: one failing check, and the summary.
pub async fn run_after_failed_load(phase: Phase, message: String) {
    let mut report = Report::default();
    if let Phase::AfterReload { passed, failed, .. } = phase {
        report.passed = passed;
        report.failed = failed;
    }
    report.check("assets: every file of the manifest loads", Err(message));
    report.finish();
}
