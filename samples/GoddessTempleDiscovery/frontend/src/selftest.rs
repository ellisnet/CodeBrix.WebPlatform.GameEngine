//! THE UNATTENDED WALKTHROUGH (the sample's self-test, `?selftest`): loading with every face composed, the title,
//! the setup, a FULL seeded game of computer teams played on the animated table to the Final Edition (compared with
//! the rules crate's golden game), the Field Journal and EXPORT PDF from the backend, the credits' heritage note,
//! the gallery's paging, How to Play and the history, a human turn driven by REAL clicks and a tap, the newspaper
//! opening on a card click and closing on its countdown, and the settings saved to local storage and read back after
//! a reload (`?selftest=after-reload`, the second part). One PASS or FAIL line per check, in the page and the
//! console, and the page's title "DONE n passed, m failed" at the end (both parts counted).
//!
//! THE DRIVER. What only a user can do the page asks its driver for with a console line `ACTION <what> ...`
//! (`ACTION click X Y`, `ACTION right-click X Y`, `ACTION tap X Y`, page coordinates in CSS pixels), and the driver
//! (headless Chrome over its debugging protocol) does it as real input; `MARK <what>` lines ask the driver for the
//! checks only it can make (the downloaded PDF file). Nothing here judges how anything LOOKS or SOUNDS.

use codebrix_gameengine::logging::LogLevel;
use codebrix_gameengine::math::Vector2;
use codebrix_gameengine::Engine;
use dioxus::prelude::*;
use goddesstemplediscovery_game::composer::{all_face_jobs, MAX_BYTES};
use goddesstemplediscovery_game::controls::ControlMode;
use goddesstemplediscovery_game::driver::golden;
use goddesstemplediscovery_game::hud::ids;
use goddesstemplediscovery_game::screens;
use goddesstemplediscovery_game::settings::{self as keys, Settings};
use goddesstemplediscovery_rules::content;
use goddesstemplediscovery_rules::engine::{GameAction, GamePhase, SeatKind};
use wasm_bindgen::JsCast;

use crate::game::TableGame;
use crate::storage::LocalStorage;
use crate::{journal, web, Page, Pane, Ui};

/// What a check reports: Ok(details) for PASS, Err(details) for FAIL.
type Outcome = Result<String, String>;

fn verdict(condition: bool, detail: String) -> Outcome {
    if condition {
        Ok(detail)
    } else {
        Err(detail)
    }
}

/// Waits until `condition` holds (checked every 20 ms), at most `seconds`; true when it held.
async fn wait_for(seconds: f64, mut condition: impl FnMut() -> bool) -> bool {
    let until = web::now_ms() + seconds * 1000.0;
    while web::now_ms() < until {
        if condition() {
            return true;
        }
        web::sleep_ms(20.0).await;
    }
    condition()
}

async fn frames(n: u32) {
    for _ in 0..n {
        web::next_frame().await;
    }
}

thread_local! {
    static ACTIONS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// The actions the driver has carried out (it writes the count on the page's body after each one).
fn actions_done() -> u32 {
    web::window().document().and_then(|d| d.body()).and_then(|b| b.get_attribute("data-actions")).and_then(|v| v.parse().ok()).unwrap_or(0)
}

/// Asks the driver for a real input action and waits until it was carried out (and two frames more).
async fn action(what: &str) {
    let n = ACTIONS.with(|a| {
        a.set(a.get() + 1);
        a.get()
    });
    web::console_log(&format!("ACTION {what}"));
    wait_for(10.0, || actions_done() >= n).await;
    frames(3).await;
}

fn session_storage() -> Option<web_sys::Storage> {
    web::window().session_storage().ok().flatten()
}

/// The running report.
struct Report {
    lines: Signal<Vec<String>>,
    passed: usize,
    failed: usize,
}

impl Report {
    fn line(&mut self, text: String) {
        web::console_log(&text);
        self.lines.write().push(text);
    }

    fn record(&mut self, name: &str, outcome: Outcome) {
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
}

/// The walkthrough's handle on the page.
#[derive(Clone)]
struct Drive {
    page: Page,
    ui: Ui,
}

impl Drive {
    fn game<R>(&self, f: impl FnOnce(&mut TableGame, &mut Engine) -> R) -> Option<R> {
        self.page.game(f)
    }

    /// Waits for the host to be free and runs `f` (the host is busy only inside a frame).
    async fn with<R>(&self, f: impl FnOnce(&mut TableGame, &mut Engine) -> R) -> R {
        let mut f = Some(f);
        loop {
            if let Some(r) = self.page.game(|g, e| (f.take().expect("once"))(g, e)) {
                return r;
            }
            web::next_frame().await;
        }
    }

    /// The centre of a page element.
    fn centre_of(&self, id: &str) -> Result<(f64, f64), String> {
        let e = web::element(id).ok_or_else(|| format!("no element #{id}"))?;
        let r = e.get_bounding_client_rect();
        if r.width() <= 0.0 || r.height() <= 0.0 {
            return Err(format!("#{id} is not shown"));
        }
        Ok((r.left() + r.width() / 2.0, r.top() + r.height() / 2.0))
    }

    /// A real click on a page element.
    async fn click(&self, id: &str) -> Result<(), String> {
        let (x, y) = self.centre_of(id)?;
        action(&format!("click {x:.1} {y:.1}")).await;
        Ok(())
    }

    /// A real tap on a page element.
    async fn tap(&self, id: &str) -> Result<(), String> {
        let (x, y) = self.centre_of(id)?;
        action(&format!("tap {x:.1} {y:.1}")).await;
        Ok(())
    }

    /// Where a table point is on the page.
    fn client(&self, x: f32, y: f32) -> Result<(f64, f64), String> {
        let canvas = web::element("goddess-table").and_then(|e| e.query_selector("canvas").ok().flatten()).ok_or("no canvas")?;
        let rect = canvas.get_bounding_client_rect();
        let p = self.page.host.with_engine(|e| e.presentation().css_transform().buffer_to_surface(Vector2::new(x, y))).ok_or("the host is busy")?;
        Ok((rect.left() + p.x as f64, rect.top() + p.y as f64))
    }

    /// A real click (or tap, or right click) at a table point.
    async fn at(&self, kind: &str, x: f32, y: f32) -> Result<(), String> {
        let mut tries = 0;
        let (px, py) = loop {
            match self.client(x, y) {
                Ok(p) => break p,
                Err(e) if tries > 20 => return Err(e),
                Err(_) => {
                    tries += 1;
                    web::next_frame().await;
                }
            }
        };
        action(&format!("{kind} {px:.1} {py:.1}")).await;
        Ok(())
    }

    /// A real click (or tap) on one of the HUD's buttons, by its hit region.
    async fn press(&self, kind: &str, id: &str) -> Result<(), String> {
        let centre = self.with(|g, _| g.hud().published().hit_region(id).map(|h| h.bounds.center())).await.ok_or_else(|| format!("no HUD button \"{id}\" is shown"))?;
        self.at(kind, centre.x, centre.y).await
    }

    fn pane(&self) -> Pane {
        *self.ui.pane.peek()
    }

    fn text_of(&self, id: &str) -> String {
        web::element(id).and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()).map(|e| e.inner_text()).unwrap_or_default()
    }

    async fn idle_table(&self, seconds: f64) -> bool {
        let until = web::now_ms() + seconds * 1000.0;
        while web::now_ms() < until {
            if self.game(|g, _| g.driver.session().is_some_and(|s| !s.is_busy(&g.cards.table))).unwrap_or(false) {
                return true;
            }
            web::sleep_ms(20.0).await;
        }
        false
    }
}

/// A few pixels of the game canvas (drawn into a 2D canvas of the page's own), to see that the table changes.
fn canvas_sample() -> Option<Vec<u8>> {
    let source = web::element("goddess-table")?.query_selector("canvas").ok()??.dyn_into::<web_sys::HtmlCanvasElement>().ok()?;
    let document = web::window().document()?;
    let scratch = document.create_element("canvas").ok()?.dyn_into::<web_sys::HtmlCanvasElement>().ok()?;
    scratch.set_width(160);
    scratch.set_height(100);
    let ctx = scratch.get_context("2d").ok()??.dyn_into::<web_sys::CanvasRenderingContext2d>().ok()?;
    ctx.draw_image_with_html_canvas_element_and_dw_and_dh(&source, 0.0, 0.0, 160.0, 100.0).ok()?;
    Some(ctx.get_image_data(0.0, 0.0, 160.0, 100.0).ok()?.data().0)
}

fn warnings() -> Vec<String> {
    crate::log_lines().into_iter().filter(|(l, _)| matches!(l, LogLevel::Warning | LogLevel::Error)).map(|(_, m)| m).collect()
}

#[component]
pub fn Walkthrough() -> Element {
    let ui = use_context::<Ui>();
    let page = use_context::<Page>();
    let lines = use_signal(Vec::<String>::new);
    let after_reload = web::query_value("selftest").as_deref() == Some("after-reload");
    use_future(move || {
        let page = page.clone();
        async move {
            let drive = Drive { page, ui };
            let mut report = Report { lines, passed: 0, failed: 0 };
            if after_reload {
                second_part(&drive, &mut report).await;
                let carried = session_storage().and_then(|s| s.get_item("goddess-selftest").ok().flatten()).unwrap_or_default();
                let (p, f) = carried.split_once(',').map(|(a, b)| (a.parse().unwrap_or(0), b.parse().unwrap_or(0))).unwrap_or((0, 0));
                let (passed, failed) = (report.passed + p, report.failed + f);
                report.line(format!("DONE {passed} passed, {failed} failed"));
                web::set_title(&format!("DONE {passed} passed, {failed} failed"));
            } else {
                first_part(&drive, &mut report).await;
                if let Some(s) = session_storage() {
                    let _ = s.set_item("goddess-selftest", &format!("{},{}", report.passed, report.failed));
                }
                report.line("RUNNING reload: the page is opened again to read the settings back".to_string());
                frames(10).await;
                web::reload_with_query("?selftest=after-reload");
            }
        }
    });
    rsx! {
        div { id: "selftest", class: "pointer-events-none absolute bottom-0 right-0 max-h-[40vh] w-[520px] overflow-y-auto bg-black/70 p-2 font-mono text-[10px] text-white",
            for l in lines.read().iter() { div { "{l}" } }
        }
    }
}

async fn first_part(d: &Drive, r: &mut Report) {
    let t0 = web::now_ms();
    // 1. Loading: every face composed (with its cuneiform line: the sample carries the font), none over the size
    //    limit, none the SVG reader reports problems for.
    let loaded = wait_for(120.0, || d.pane() == Pane::Title).await;
    let assets = d.ui.assets.peek().clone();
    match (loaded, assets) {
        (true, Some(a)) => {
            let expected = all_face_jobs().len();
            let largest = a.faces.iter().map(|f| f.1).max().unwrap_or(0);
            r.record(
                "loading: every card face composed and read, the cuneiform lines set",
                verdict(
                    a.faces.len() == expected && a.face_problems.is_empty() && largest < MAX_BYTES && a.has_cuneiform,
                    format!(
                        "{} faces composed (expected {expected}), the largest {largest} bytes (limit {MAX_BYTES}), {} problems {:?}; cuneiform font {}; faces done {:.0} ms, loading {:.0} ms",
                        a.faces.len(),
                        a.face_problems.len(),
                        a.face_problems.iter().take(3).collect::<Vec<_>>(),
                        if a.has_cuneiform { "present: the cuneiform line is set" } else { "ABSENT: the cuneiform line is left out" },
                        a.faces_ms - a.started_ms,
                        a.finished_ms - a.started_ms
                    ),
                ),
            );
            r.record("loading: every art picture fetched", verdict(a.art.len() == 263 && a.gallery.len() == 263, format!("{} pictures", a.art.len())));
        }
        _ => {
            r.record("loading", Err(format!("the title did not show: {:?}", d.ui.loading.peek())));
            return;
        }
    }
    // 2. The title.
    let (epigraph, attribution) = screens::epigraph();
    r.record(
        "title: the dateline and Julius Jordan's descent passage",
        verdict(
            d.text_of("title-dateline") == screens::TITLE_DATELINE && d.text_of("title-epigraph") == epigraph && d.text_of("title-epigraph-attribution") == attribution && d.text_of("title-wordmark") == screens::WORDMARK,
            format!("dateline \"{}\", epigraph {} characters, by \"{}\"", d.text_of("title-dateline"), epigraph.chars().count(), attribution),
        ),
    );

    // 3. The start action: the title's first click starts the engine and the sound.
    let _ = d.click("btn-new-game").await;
    let started = wait_for(5.0, || d.game(|g, e| g.started.is_some() && e.is_running()).unwrap_or(false)).await;
    let audio = wait_for(3.0, || d.page.host.audio().is_some_and(|b| b.engine().audio_context().state() == web_sys::AudioContextState::Running)).await;
    let audio = if audio { "Running".to_string() } else { format!("{:?}", d.page.host.audio().map(|b| b.engine().audio_context().state())) };
    r.record("start: the title's first click starts the engine and the sound", verdict(started && audio.contains("Running"), format!("started {started}, audio context {audio}")));
    r.record("setup: NEW GAME opens THE EXPEDITIONS", verdict(wait_for(3.0, || d.pane() == Pane::Setup).await, format!("pane {:?}", d.pane())));

    // 4. Setup: 2 to 4 seats by real clicks; HUMAN / COMPUTER.
    let _ = d.click("btn-add-seat").await;
    let _ = d.click("btn-add-seat").await;
    let four = d.ui.setup.peek().seats.len();
    let _ = d.click("btn-add-seat").await;
    let still = d.ui.setup.peek().seats.len();
    let _ = d.click("seat-0-kind").await;
    let all_computers = d.ui.setup.peek().seats.iter().all(|s| s.is_computer);
    let teams: Vec<String> = d.ui.setup.peek().seats.iter().filter_map(|s| s.claimed_profile_id()).collect();
    let distinct = {
        let mut t = teams.clone();
        t.sort();
        t.dedup();
        t.len()
    };
    r.record(
        "setup: seats added up to four by clicks, every seat made a computer, each with its own team card",
        verdict(four == 4 && still == 4 && all_computers && distinct == 4 && d.ui.setup.peek().selected_turns == "2", format!("{four} seats (a fifth refused: {still}), computers {all_computers}, {distinct} team cards, turns preselected {}", d.ui.setup.peek().selected_turns)),
    );
    // The walkthrough's own choices of the season length and the seed are set directly (its driver types no text).
    {
        let mut s = d.ui.setup;
        let mut v = s.peek().clone();
        v.selected_turns = "1".into();
        v.seed_text = "2718".into();
        s.set(v);
    }
    frames(3).await;
    // The settings for an unattended game, by real clicks: no computer pages; sound kept.
    let _ = d.click("btn-setup-back").await;
    let _ = d.click("btn-title-settings").await;
    let _ = d.click("set-reveal-off").await;
    let _ = d.click("set-sound-off").await;
    let _ = d.click("set-sound-on").await;
    {
        let mut s = d.ui.settings.peek().clone();
        s.animation_speed = 3.0;
        d.ui.store_settings(&d.page, s);
    }
    let _ = d.click("btn-settings-close").await;
    let stored = LocalStorage::raw(keys::REVEAL_COMPUTER_DISCOVERIES_KEY);
    r.record("settings: a click writes the setting to local storage", verdict(LocalStorage::is_available() && stored.as_deref() == Some("false"), format!("{} = {:?}", keys::REVEAL_COMPUTER_DISCOVERIES_KEY, stored)));
    // NEW GAME again restores the last setup? The last setup is written at START; set the seats again by clicks.
    let _ = d.click("btn-new-game").await;
    let _ = d.click("btn-add-seat").await;
    let _ = d.click("btn-add-seat").await;
    let _ = d.click("seat-0-kind").await;
    {
        let mut s = d.ui.setup;
        let mut v = s.peek().clone();
        v.selected_turns = "1".into();
        v.seed_text = "2718".into();
        s.set(v);
    }
    frames(3).await;
    let setup_ok = d.ui.setup.peek().seats.len() == 4 && d.ui.setup.peek().seats.iter().all(|s| s.is_computer);
    let _ = d.click("btn-start").await;
    let prologue = wait_for(3.0, || d.pane() == Pane::Prologue).await;
    let last = LocalStorage::raw(keys::LAST_SEATS_KEY).unwrap_or_default();
    r.record("setup: START writes the last setup and opens the prologue", verdict(setup_ok && prologue && last.matches("\"IsComputer\":true").count() == 4, format!("last seats stored: {} characters", last.len())));

    // 5. A full seeded game of computer teams on the animated table.
    d.with(|g, _| g.driver.autoplay = true).await;
    let begin_at = web::now_ms();
    let _ = d.click("btn-begin").await;
    let playing = wait_for(3.0, || d.pane() == Pane::Play).await;
    let first_frame = wait_for(30.0, || d.game(|g, _| g.timing.first_table_frame_at.is_some()).unwrap_or(false)).await;
    let first_ms = d.game(|g, _| g.timing.first_table_frame_at).flatten().map_or(0.0, |t| t - begin_at);
    r.record("play: BEGIN THE FIRST SEASON deals the table", verdict(playing && first_frame, format!("first table frame {first_ms:.0} ms after the click")));
    let before = canvas_sample();
    frames(30).await;
    let after = canvas_sample();
    let changing = matches!((&before, &after), (Some(a), Some(b)) if a != b);
    let lit = after.as_ref().is_some_and(|p| p.chunks(4).any(|c| c[0] > 40 || c[1] > 40 || c[2] > 40));
    r.record("play: the table animates (the canvas is drawn and changes)", verdict(changing && lit, format!("changing {changing}, drawn {lit}")));
    let mut seasons_seen = 0;
    let mut pages_seen = 0;
    let mut last_token = 0;
    let game_start = web::now_ms();
    let ended = loop {
        if d.pane() == Pane::Epilogue {
            break true;
        }
        if web::now_ms() - game_start > 900_000.0 {
            break false;
        }
        if let Some(i) = d.ui.inspector.peek().as_ref() {
            if i.token != last_token {
                last_token = i.token;
                pages_seen += 1;
                if i.view.kind == goddesstemplediscovery_game::views::CardKind::Season {
                    seasons_seen += 1;
                }
            }
        }
        web::sleep_ms(50.0).await;
    };
    let game_ms = web::now_ms() - game_start;
    let (outcome, actions) = d.with(|g, _| g.driver.session().map(|s| (golden::outcome(s.engine(), g.driver.actions.len()), g.driver.actions.clone()))).await.unwrap_or_default();
    let (alone, alone_actions) = golden::play_alone(golden::autoplay_setup(2718));
    let alone_outcome = golden::outcome(&alone, alone_actions.len());
    r.record(
        "play: a full seeded game of four computer teams reaches the Final Edition, as the rules crate's golden game",
        verdict(ended && outcome == golden::GOLDEN_2718 && alone_outcome == golden::GOLDEN_2718 && actions == alone_actions, format!("{:.1} s, {seasons_seen} season front pages, {pages_seen} pages; table: {outcome}; golden: {}", game_ms / 1000.0, golden::GOLDEN_2718)),
    );
    d.with(|g, _| g.driver.autoplay = false).await;
    let _ = d.click("btn-final-edition").await;
    let scores_shown = wait_for(3.0, || d.pane() == Pane::Scores).await;
    let winner = d.text_of("scores-winner");
    let rows = web::element("scores-table").and_then(|t| t.query_selector_all("tbody tr").ok()).map_or(0, |l| l.length());
    r.record("final edition: the results table and the winner", verdict(scores_shown && rows == 4 && winner == "The Reed Marsh Expedition has made the greatest discoveries." && d.text_of("scores-headline") == screens::SCORES_HEADLINE, format!("{rows} rows; \"{winner}\"")));

    // 6. The Field Journal and EXPORT PDF.
    let _ = d.click("btn-scores-journal").await;
    let entries = d.ui.journal.peek().len();
    let count_text = d.text_of("journal-count");
    let items = web::element("journal-items").map_or(0, |e| e.child_element_count());
    r.record("journal: the list of entries read this game", verdict(entries > 50 && count_text == screens::journal_count_text(entries) && items as usize == entries, format!("\"{count_text}\", {items} items shown")));
    {
        let mut f = d.ui.journal_filter;
        f.set("Season".into());
    }
    frames(4).await;
    let seasons = web::element("journal-items").map_or(0, |e| e.child_element_count());
    {
        let mut f = d.ui.journal_filter;
        f.set("Everything".into());
    }
    r.record("journal: the filter shows one kind", verdict(seasons == 12, format!("{seasons} Season entries")));
    web::console_log("MARK download-start");
    let _ = d.click("btn-export-pdf").await;
    let ticket_in = wait_for(60.0, || d.ui.last_ticket.peek().is_some()).await;
    let ticket = d.ui.last_ticket.peek().clone();
    match ticket {
        Some(t) if ticket_in => {
            let bytes = journal::bytes(&t).await.unwrap_or_default();
            let is_pdf = bytes.starts_with(b"%PDF");
            let pages = bytes.windows(10).filter(|w| w == b"/Type /Pag" || w == b"/Type/Page").count();
            r.record(
                "journal: EXPORT PDF returns a real PDF from the backend",
                verdict(is_pdf && bytes.len() as i64 == t.length && t.page_count > 12 && t.file_name.starts_with("Goddess Temple Discovery - Field Journal "), format!("\"{}\", {} pages (ticket), {} bytes, starts %PDF {is_pdf}, {pages} page markers seen", t.file_name, t.page_count, bytes.len())),
            );
            web::console_log(&format!("MARK download-expect {} {}", t.length, t.file_name));
        }
        _ => r.record("journal: EXPORT PDF returns a real PDF from the backend", Err(format!("no ticket: {}", d.ui.journal_status.peek()))),
    }
    let _ = d.click("btn-journal-close").await;

    // 7. Credits: the heritage note byte for byte.
    let _ = d.click("btn-scores-title").await;
    let _ = d.click("btn-credits").await;
    let title = d.text_of("heritage-title");
    let first = d.text_of("heritage-first");
    let second = d.text_of("heritage-second");
    r.record(
        "credits: the Note on Cultural Heritage and History, verbatim",
        verdict(
            title == screens::HERITAGE_TITLE && first == screens::HERITAGE_FIRST_PARAGRAPH && second == screens::HERITAGE_SECOND_PARAGRAPH && d.text_of("pane-credits").contains(screens::ART_LICENSE_TEXT),
            format!("title {} / first {} / second {} characters equal; the art licence line shown", title.chars().count(), first.chars().count(), second.chars().count()),
        ),
    );
    let _ = d.click("btn-back").await;

    // 8. How to Play and the history.
    let _ = d.click("btn-how-to-play").await;
    let how = d.text_of("pane-how-to-play");
    let _ = d.click("btn-back").await;
    let _ = d.click("btn-history").await;
    let people = d.text_of("pane-history").contains(&content::people()[0].name);
    let _ = d.click("btn-timeline").await;
    let timeline = d.text_of("pane-history").contains(&content::periods()[0].name);
    let _ = d.click("btn-back").await;
    r.record("how to play, history: the desktop's items, the people and the timeline", verdict(how.contains("The premise") && how.contains("Controls") && people && timeline && d.pane() == Pane::Title, format!("people {people}, timeline {timeline}")));

    // 9. The gallery: 24 a page, paging both ways (wrapping), a picture large.
    let _ = d.click("btn-gallery").await;
    let shown = web::element("gallery-grid").map_or(0, |e| e.child_element_count());
    let first_page = d.text_of("gallery-page-text");
    let _ = d.click("btn-gallery-next").await;
    let second_page = d.text_of("gallery-page-text");
    let _ = d.click("btn-gallery-previous").await;
    let _ = d.click("btn-gallery-previous").await;
    let wrapped = d.text_of("gallery-page-text");
    let first_id = web::element("gallery-grid").and_then(|g| g.first_element_child()).map(|e| e.id()).unwrap_or_default();
    let _ = d.click(&first_id).await;
    frames(4).await;
    let large_title = d.text_of("gallery-large-title");
    let license = d.text_of("gallery-license");
    let position = d.text_of("gallery-large-position");
    let _ = d.click("btn-large-next").await;
    let position2 = d.text_of("gallery-large-position");
    let _ = d.click("btn-large-back").await;
    let _ = d.click("btn-gallery-close").await;
    r.record(
        "gallery: 24 thumbnails a page, paging both ways with wrapping, a picture large with its title, sources and licence",
        verdict(
            shown == 24 && first_page == "Page 1 of 11 · 263 pictures" && second_page == "Page 2 of 11 · 263 pictures" && wrapped == "Page 11 of 11 · 263 pictures" && !large_title.is_empty() && license == screens::ART_LICENSE_TEXT && position2 != position,
            format!("{shown} shown; \"{first_page}\" -> \"{second_page}\" -> \"{wrapped}\"; large \"{large_title}\", \"{position}\" -> \"{position2}\""),
        ),
    );

    // 10. A human turn by real clicks; the newspaper on a card click and on its countdown; a tap.
    {
        let mut s = d.ui.settings.peek().clone();
        s.human_headlines_seconds = 3;
        s.human_headlines_auto_dismiss = true;
        d.ui.store_settings(&d.page, s);
    }
    let _ = d.click("btn-new-game").await;
    {
        // Two seats: a human and a computer.
        let mut s = d.ui.setup;
        let mut v = goddesstemplediscovery_game::setup::Setup::open(&[], goddesstemplediscovery_rules::engine::Difficulty::Standard);
        v.seed_text = "31".into();
        s.set(v);
    }
    frames(3).await;
    let _ = d.click("btn-start").await;
    let _ = d.click("btn-begin").await;
    // The season's front page is a human team's page: it closes by itself on its 3 s countdown (once the pointer
    // is off the page: a page under the pointer waits until it leaves, as on the desktop).
    action("move 4 4").await;
    let opened = wait_for(30.0, || d.ui.inspector.peek().as_ref().is_some_and(|i| i.view.kind == goddesstemplediscovery_game::views::CardKind::Season)).await;
    let bar = wait_for(2.0, || web::element("inspector-countdown-bar").is_some()).await;
    let closed = wait_for(8.0, || d.ui.inspector.peek().is_none()).await;
    r.record("newspaper: the season's front page opens and closes on its countdown", verdict(opened && bar && closed, format!("opened {opened}, countdown bar {bar}, closed by itself {closed}")));
    // Wait for the human's turn (the computer may play first).
    let human = wait_for(60.0, || d.game(|g, _| g.driver.is_human_turn() && g.driver.session().is_some_and(|s| !s.is_busy(&g.cards.table) && matches!(s.engine().state().phase(), GamePhase::SeasonStart | GamePhase::AwaitRoll))).unwrap_or(false) && d.ui.inspector.peek().is_none()).await;
    let _ = d.press("click", ids::ROLL).await;
    let rolled = wait_for(10.0, || d.game(|g, _| g.driver.session().is_some_and(|s| s.engine().state().phase() == GamePhase::Spend)).unwrap_or(false)).await;
    r.record("human turn: a real click on ROLL rolls the dice", verdict(human && rolled, format!("human's turn {human}, rolled {rolled}")));
    d.idle_table(10.0).await;
    // A recruit, when the dice allow one: a real click on the Expedition Row.
    let recruit = d.with(|g, _| g.driver.session().and_then(|s| s.engine().legal_actions().into_iter().find_map(|a| if let GameAction::Recruit { slot, .. } = a { Some((slot, s.layout().expedition_centre(slot))) } else { None }))).await;
    match recruit {
        Some((slot, c)) => {
            let before = d.with(|g, _| g.driver.session().map_or(0, |s| s.engine().state().current_team().specialists().len())).await;
            let _ = d.at("click", c.x, c.y).await;
            let ok = wait_for(5.0, || d.game(|g, _| g.driver.session().map_or(0, |s| s.engine().state().current_team().specialists().len())).unwrap_or(0) > before).await;
            r.record("human turn: a real click on a specialist recruits it", verdict(ok, format!("slot {}", slot + 1)));
        }
        None => r.record("human turn: a real click on a specialist recruits it", Ok("not legal with these dice (no die reaches a cost): not tried".into())),
    }
    d.idle_table(10.0).await;
    // A dig: a real click on a trench a die reaches.
    let dig = d.with(|g, _| g.driver.session().and_then(|s| s.engine().legal_actions().into_iter().find_map(|a| if let GameAction::Dig { slot, .. } = a { Some((slot, s.layout().site_slot_centre(slot))) } else { None }))).await;
    match dig {
        Some((slot, c)) => {
            let before = d.with(|g, _| g.driver.session().map_or(0, |s| s.engine().state().current_team().hand().len())).await;
            let _ = d.at("click", c.x, c.y).await;
            let ok = wait_for(5.0, || d.game(|g, _| g.driver.session().map_or(0, |s| s.engine().state().current_team().hand().len())).unwrap_or(0) > before).await;
            // The page opens where the pointer is; it waits for the pointer to leave before it closes itself.
            action("move 4 4").await;
            let page = wait_for(5.0, || d.ui.inspector.peek().as_ref().is_some_and(|i| i.view.kind == goddesstemplediscovery_game::views::CardKind::Discovery)).await;
            let closed = wait_for(8.0, || d.ui.inspector.peek().is_none()).await;
            r.record("human turn: a real click on a trench digs it; the EXTRA! edition opens and closes on its countdown", verdict(ok && page && closed, format!("trench {}, found {ok}, page {page}, closed {closed}", slot + 1)));
        }
        None => r.record("human turn: a real click on a trench digs it; the EXTRA! edition opens and closes on its countdown", Ok("no die reaches a trench with these dice: not tried".into())),
    }
    d.idle_table(10.0).await;
    // PUBLISH (enabled only when the hand holds a publishable report): a click enters the publish mode, CANCEL
    // leaves it.
    let legal_publish = d.with(|g, _| g.driver.session().is_some_and(|s| s.engine().legal_actions().iter().any(|a| matches!(a, GameAction::Publish { .. })))).await;
    if legal_publish {
        let _ = d.press("click", ids::PUBLISH).await;
        let publish_mode = wait_for(3.0, || d.game(|g, _| g.driver.controls.mode == ControlMode::Publish).unwrap_or(false)).await;
        let _ = d.press("click", ids::CANCEL).await;
        let normal = wait_for(3.0, || d.game(|g, _| g.driver.controls.mode == ControlMode::Normal).unwrap_or(false)).await;
        r.record("human turn: a click on PUBLISH enters the publish mode; CANCEL leaves it", verdict(publish_mode && normal, format!("publish mode {publish_mode}, back {normal}")));
    } else {
        let shown = d.with(|g, _| g.hud().published().hit_region(ids::PUBLISH).is_some()).await;
        r.record("human turn: PUBLISH is offered only when a report is legal", verdict(!shown, "no report is legal with this hand: the button takes no click (publishing itself not tried)".to_string()));
    }
    // The newspaper on a card click: a right click on a face-up card of the Expedition Row.
    let c = d.with(|g, _| g.driver.session().map(|s| s.layout().expedition_centre(0))).await;
    if let Some(c) = c {
        let _ = d.at("right-click", c.x, c.y).await;
        let opened = wait_for(5.0, || d.ui.inspector.peek().as_ref().is_some_and(|i| i.view.kind == goddesstemplediscovery_game::views::CardKind::Specialist)).await;
        let headline = d.text_of("inspector-headline");
        let _ = d.click("btn-inspector-close").await;
        let closed = wait_for(3.0, || d.ui.inspector.peek().is_none()).await;
        r.record("newspaper: a right click on a card opens its page; CLOSE closes it", verdict(opened && closed && headline.ends_with("JOINS THE DIG"), format!("\"{headline}\"")));
    }
    // END TURN by a real click: the computer team plays.
    d.idle_table(10.0).await;
    let _ = d.press("tap", ids::END_TURN).await;
    let computer = wait_for(10.0, || d.game(|g, _| g.driver.session().is_some_and(|s| s.engine().state().current_team().kind() == SeatKind::Computer || s.engine().state().phase() == GamePhase::TurnEnd)).unwrap_or(false)).await;
    r.record("touch: a real TAP on END TURN hands the table on", verdict(computer, String::new()));
    // The journal by its HUD button (a real click on the canvas), then closed.
    let _ = d.press("click", ids::JOURNAL).await;
    let journal = wait_for(3.0, || *d.ui.journal_open.peek()).await;
    let _ = d.tap("btn-journal-close").await;
    let tapped_closed = wait_for(3.0, || !*d.ui.journal_open.peek()).await;
    r.record("play: the header's JOURNAL button opens the Field Journal over the table; a tap on CLOSE closes it", verdict(journal && tapped_closed, format!("opened {journal}, closed by a tap {tapped_closed}")));

    // 11. Settings for the reload check, by clicks.
    let _ = d.press("click", ids::SETTINGS).await;
    let _ = d.click("set-sound-off").await;
    let _ = d.click("set-motion-on").await;
    let _ = d.click("btn-settings-close").await;
    let stored: Vec<(String, Option<String>)> = [keys::SOUND_ENABLED_KEY, keys::REDUCED_MOTION_KEY, keys::ANIMATION_SPEED_KEY, keys::HUMAN_HEADLINES_SECONDS_KEY].iter().map(|k| (k.to_string(), LocalStorage::raw(k))).collect();
    r.record(
        "settings: written to local storage under the DESIGN.md keys",
        verdict(stored[0].1.as_deref() == Some("false") && stored[1].1.as_deref() == Some("true") && stored[2].1.as_deref() == Some("3") && stored[3].1.as_deref() == Some("3"), format!("{stored:?}")),
    );
    let w = warnings();
    r.record("console: the engine logged no warning or error", verdict(w.is_empty(), format!("{} lines {:?}; {:.0} s so far", w.len(), w.iter().take(3).collect::<Vec<_>>(), (web::now_ms() - t0) / 1000.0)));
}

async fn second_part(d: &Drive, r: &mut Report) {
    let loaded = wait_for(120.0, || d.pane() == Pane::Title).await;
    let s = Settings::load(&LocalStorage);
    r.record(
        "after a reload: the settings are read back from local storage",
        verdict(loaded && !s.sound_enabled && s.reduced_motion && s.animation_speed == 3.0 && s.human_headlines_seconds == 3 && !s.reveal_computer_discoveries && *d.ui.settings.peek() == s, format!("sound {}, reduced motion {}, speed {}, your headlines {} s, reveal {}", s.sound_enabled, s.reduced_motion, s.animation_speed, s.human_headlines_seconds, s.reveal_computer_discoveries)),
    );
    let table_sound = d.with(|g, _| (g.cards.table.sound_enabled, g.cards.table.reduced_motion)).await;
    r.record("after a reload: the table takes the stored settings", verdict(table_sound == (false, true), format!("{table_sound:?}")));
    let _ = d.click("btn-new-game").await;
    let seats = d.ui.setup.peek().seats.clone();
    r.record("after a reload: NEW GAME restores the last setup", verdict(seats.len() == 2 && !seats[0].is_computer && seats[1].is_computer, format!("{} seats", seats.len())));
    let w = warnings();
    r.record("after a reload: the engine logged no warning or error", verdict(w.is_empty(), format!("{} lines", w.len())));
}
