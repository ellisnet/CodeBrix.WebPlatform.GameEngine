//! The self-test: every check of the engine in a real browser, without a person, one PASS or FAIL line per check in
//! the page and the console, and a summary in the page's title ("DONE n passed, m failed"), so that a browser
//! without a screen can run it and its result be read back.
//!
//! Address switches (with `?selftest`, read at start-up):
//!   &only=a,b         only the groups whose names start with one of these
//!
//! THE DRIVER. What only a user can do - a click, a key, a tap - the page asks its driver for with a console line
//! `ACTION <what> ...` (`ACTION click X Y`, `ACTION key CODE HOLD_MS`, ... in page coordinates, CSS pixels), and the
//! driver (a headless Chrome over its debugging protocol: `Input.dispatchMouseEvent`, `Input.dispatchKeyEvent`,
//! `Input.dispatchTouchEvent`) does it as real input, so the browser treats it as the user's. Then the check reads
//! what the engine did. Without a driver (a person at the page) the page waits a while at each ACTION line and the
//! person can do it by hand.

mod checks_audio;
mod checks_drawing;
mod checks_effects;
mod checks_first;
mod checks_input;
mod checks_loop;
mod checks_maps;
mod checks_page;
mod checks_pixels;
mod checks_save;
mod checks_scenes;
pub mod probe;

use std::future::Future;

use dioxus::prelude::*;

use crate::demo::use_demo;
use codebrix_gameengine::browser::{GameCanvas, GameHost};

use crate::ui::{PageHead, BUTTON, GAME_BOX, GAME_CANVAS, READOUT, UNAVAILABLE};
use crate::web;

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

/// The running report.
pub struct Report {
    lines: Signal<Vec<String>>,
    /// Checks passed.
    pub passed: usize,
    /// Checks failed.
    pub failed: usize,
    only: Vec<String>,
}

impl Report {
    /// A line in the page and the console.
    pub fn line(&mut self, text: String) {
        web::console_log(&text);
        self.lines.write().push(text);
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

    /// Whether a group runs (`&only=`).
    pub fn wants(&self, group: &str) -> bool {
        self.only.is_empty() || self.only.iter().any(|o| group.starts_with(o.as_str()))
    }

    /// Runs one check.
    pub async fn run<F: Future<Output = Outcome>>(&mut self, name: &str, check: F) {
        web::console_log(&format!("RUNNING {name}"));
        let outcome = check.await;
        self.check(name, outcome);
    }
}

/// The element around the game canvas the self-test shows (one at a time).
pub const BOX_ID: &str = "selftest-canvas";

thread_local! {
    static CURRENT: std::cell::RefCell<Option<GameHost>> = const { std::cell::RefCell::new(None) };
}

/// Which game the page shows: a counter, raised whenever another host is shown (the canvas is made anew).
#[derive(Clone, Copy)]
pub struct Shown(pub Signal<u64>);

impl Shown {
    /// Shows a game host's canvas on the self-test page (in place of the one before) and waits until its frames run.
    pub async fn show(&mut self, host: &GameHost) -> bool {
        CURRENT.with(|c| *c.borrow_mut() = Some(host.clone()));
        let mut s = self.0;
        s += 1;
        wait_for(8.0, || host.stats().frames > 3).await
    }

    /// Takes the canvas away (its host is dropped by its group).
    pub fn hide(&mut self) {
        CURRENT.with(|c| *c.borrow_mut() = None);
        let mut s = self.0;
        s += 1;
    }
}

/// The canvas of the game the self-test is checking.
#[component]
fn CurrentCanvas(shown: u64) -> Element {
    let Some(host) = CURRENT.with(|c| c.borrow().clone()) else { return rsx! {} };
    rsx! {
        div { id: BOX_ID,
            GameCanvas { host, class: GAME_BOX, canvas_class: GAME_CANVAS, label: "The game the self-test is checking", unavailable_class: UNAVAILABLE }
        }
    }
}

/// The self-test page.
#[component]
pub fn SelfTest() -> Element {
    let demo = use_demo();
    let lines = use_signal(Vec::<String>::new);
    let mut running = use_signal(|| false);
    let shown = Shown(use_signal(|| 0u64));
    let start = {
        let demo = demo.clone();
        move || {
            if running() {
                return;
            }
            running.set(true);
            let demo = demo.clone();
            spawn(async move {
                let only = web::query_value("only").map(|v| v.split(',').filter(|s| !s.is_empty()).map(str::to_string).collect()).unwrap_or_default();
                let mut report = Report { lines, passed: 0, failed: 0, only };
                report.line("START self-test".to_string());
                if report.wants("first-run") {
                    checks_first::run(&mut report, demo.clone(), shown).await;
                }
                if report.wants("loop") {
                    checks_loop::run(&mut report, demo.clone(), shown).await;
                }
                if report.wants("drawing") {
                    checks_drawing::run(&mut report, demo.clone(), shown).await;
                }
                if report.wants("pixels") {
                    checks_pixels::run(&mut report, demo.clone(), shown).await;
                }
                if report.wants("input") {
                    checks_input::run(&mut report, demo.clone(), shown).await;
                }
                if report.wants("audio") {
                    checks_audio::run(&mut report, demo.clone(), shown).await;
                }
                if report.wants("scenes") || report.wants("coordinates") {
                    checks_scenes::run(&mut report, demo.clone(), shown).await;
                }
                if report.wants("effects") || report.wants("particle") {
                    checks_effects::run(&mut report, demo.clone(), shown).await;
                }
                if report.wants("maps") || report.wants("mode") {
                    checks_maps::run(&mut report, demo.clone(), shown).await;
                }
                if report.wants("save") || report.wants("slider") {
                    checks_save::run(&mut report, demo.clone(), shown).await;
                }
                if report.wants("page") {
                    checks_page::run(&mut report, demo.clone(), shown).await;
                }
                let summary = format!("DONE {} passed, {} failed", report.passed, report.failed);
                web::set_title(&summary);
                report.line(summary);
            });
        }
    };
    {
        let mut start = start.clone();
        use_hook(move || {
            if web::query_flag("selftest") {
                start();
            }
        });
    }
    let mut start_button = start.clone();
    rsx! {
        PageHead { title: "Self-test",
            p { "Runs every check of the engine in this browser, one PASS or FAIL line each, and ends with the page's title \"DONE n passed, m failed\". What only a user can do (a click, a key, a tap) the page asks for with an ACTION line in the console: a driver over Chrome's debugging protocol does it as real input (see the sample's MAINTAINER-README.txt). It starts by itself when the address carries ?selftest." }
        }
        // Where the driver writes what only it can read (another tab's `window.opener`).
        div { id: checks_page::DRIVER_ID, hidden: true }
        // A button outside the canvas that takes the keyboard focus in the page group (as a pane's button would).
        button { id: checks_page::PANE_ID, class: "mt-3 ml-2 {BUTTON}", "A pane's button" }
        button { id: "selftest-run", class: "mt-3 {BUTTON}", disabled: running(), onclick: move |_| start_button(), "Run the self-test" }
        // A new key for every host shown: the canvas (and its layers, taken when it is first rendered) is made anew.
        for n in [(shown.0)()] {
            CurrentCanvas { key: "{n}", shown: n }
        }
        div { id: "selftest-lines", class: "mt-4 space-y-0.5 {READOUT}",
            for line in lines() {
                p { class: if line.starts_with("FAIL") { "text-red-700" } else { "" }, "{line}" }
            }
        }
    }
}
