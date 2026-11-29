//! The page around the game: an external link asked for from a REAL key press opens a tab (the engine's host says
//! so) whose page has NO OPENER (read in that tab by the driver), and one asked for with no user action at all is
//! refused by the browser and reported back to the game (`Game::on_link_refused`); fullscreen asked for with no user
//! activation (a gamepad menu item) is not asked of the browser and the game is told (`Game::on_page_request_refused`)
//! - no console error; fullscreen from a real key press, and back; the screen WAKE LOCK (headless Chrome grants it):
//! two requests before the answer hold ONE lock, and one let go of while its request is pending is released when it
//! is granted; a key held when the keyboard focus leaves the canvas for a button of the page is released, without a
//! pause.

use codebrix_gameengine::browser::GameHost;
use codebrix_gameengine::engine::PageRequest;
use codebrix_gameengine::input::keyboard::KeyCode;
use wasm_bindgen::JsCast;

use super::probe::client_point;
use super::{action, verdict, wait_for, Report, Shown, BOX_ID};
use crate::demo::Demo;
use crate::games::page_services::{self, PageGame, LINK};
use crate::web;

/// The element the driver writes its answers into (`data-opener`).
pub const DRIVER_ID: &str = "selftest-driver";

/// A button of the page outside the canvas (it takes the keyboard focus as a pane's button would).
pub const PANE_ID: &str = "selftest-pane";

fn g<R: Default>(host: &GameHost, f: impl FnOnce(&mut PageGame) -> R) -> R {
    host.with_game(|g: &mut PageGame, _| f(g)).unwrap_or_default()
}

/// Runs the group.
pub async fn run(report: &mut Report, demo: Demo, mut shown: Shown) {
    let host = GameHost::with_options(page_services::configuration(), PageGame::default(), demo.host_options());
    let _ = demo.add_font(&host).await;
    shown.show(&host).await;
    if let Some((x, y)) = client_point(&host, BOX_ID, 160.0, 120.0) {
        action(&format!("click {x:.1} {y:.1}"));
    }
    wait_for(5.0, || host.with_engine(|e| e.is_running()).unwrap_or(false)).await;

    report
        .run("page: a link from a real key press opens a tab", async {
            let before = host.stats().links_opened;
            action("key KeyL 60");
            let opened = wait_for(4.0, || host.stats().links_opened > before).await;
            let stats = host.stats();
            // The driver reads `window.opener` IN the new tab and writes what it found into this page.
            let answer = || web::element(DRIVER_ID).and_then(|e| e.get_attribute("data-opener"));
            if let Some(e) = web::element(DRIVER_ID) {
                let _ = e.remove_attribute("data-opener");
            }
            action("check-opener");
            wait_for(8.0, || answer().is_some()).await;
            let opener = answer().unwrap_or_else(|| "no answer from the driver".to_string());
            action("close-other-tabs");
            verdict(opened && stats.links_refused == 0 && g(&host, |g| g.refused.is_empty()) && opener == "null", format!("asked {}, opened {} (refused {}); window.opener in the opened page: {opener}", g(&host, |g| g.links_asked), stats.links_opened, stats.links_refused))
        })
        .await;

    report
        .run("page: a link with no user action is refused and reported to the game", async {
            // The browser lets a page open a tab for a few seconds after a user action: wait them out, touch nothing.
            web::sleep_ms(6500.0).await;
            let before = host.stats().links_refused;
            host.with_game(|g: &mut PageGame, e| g.open_link(e));
            let refused = wait_for(3.0, || host.stats().links_refused > before).await;
            let told = wait_for(2.0, || g(&host, |g| g.refused.last().map(String::as_str) == Some(LINK))).await;
            action("close-other-tabs");
            verdict(refused && told, format!("links refused {before} -> {}; the game's on_link_refused got {:?}", host.stats().links_refused, g(&host, |g| g.refused.clone())))
        })
        .await;

    report
        .run("page: fullscreen with no user activation (a gamepad menu item) is not asked, and the game is told", async {
            // Still no user action since the link check's wait: what a gamepad-driven menu item does.
            let before = host.stats().page_requests_refused;
            host.with_game(|g: &mut PageGame, e| {
                g.fullscreen = true;
                e.request_fullscreen(true);
            });
            let refused = wait_for(2.0, || host.stats().page_requests_refused > before).await;
            let told = wait_for(2.0, || g(&host, |g| g.refused_requests.last() == Some(&PageRequest::Fullscreen))).await;
            web::sleep_ms(300.0).await;
            let shown = host.is_fullscreen();
            let errors: Vec<String> = crate::demo::log_lines().into_iter().filter(|(l, m)| *l == codebrix_gameengine::logging::LogLevel::Warning && m.contains("fullscreen")).map(|(_, m)| m).collect();
            verdict(refused && told && !shown && errors.is_empty() && !g(&host, |g| g.fullscreen), format!("refused {before} -> {} (not asked of the browser), the game's on_page_request_refused got {:?}, fullscreen {shown}, the game's own flag back to false; engine warnings about fullscreen: {errors:?} (the driver also counts console errors: an unhandled promise rejection would be one)", host.stats().page_requests_refused, g(&host, |g| g.refused_requests.clone())))
        })
        .await;

    report
        .run("page: the wake lock - two requests hold one lock, a release while pending lets go of it", async {
            // Two requests before the browser answers the first.
            host.with_engine(|e| {
                e.set_wake_lock(true);
                e.set_wake_lock(true);
            });
            let held = wait_for(4.0, || host.wake_lock_status().held).await;
            web::sleep_ms(300.0).await;
            let one = host.wake_lock_status();
            host.with_engine(|e| e.set_wake_lock(false));
            let off = wait_for(2.0, || !host.wake_lock_status().held).await;
            // Wanted and let go of before the answer: granted, then released at once.
            let granted_before = host.wake_lock_status().granted;
            host.with_engine(|e| {
                e.set_wake_lock(true);
                e.set_wake_lock(false);
            });
            let answered = wait_for(4.0, || host.wake_lock_status().granted > granted_before).await;
            web::sleep_ms(200.0).await;
            let last = host.wake_lock_status();
            verdict(held && one.granted == 1 && off && answered && !last.held && !last.pending && last.released == last.granted, format!("after two requests: {one:?}; after the release: held {}; asked and let go of at once: {last:?}", !off))
        })
        .await;

    report
        .run("page: a key held when the focus leaves the canvas is released, without a pause", async {
            if let Some((x, y)) = client_point(&host, BOX_ID, 160.0, 120.0) {
                action(&format!("click {x:.1} {y:.1}"));
            }
            web::sleep_ms(200.0).await;
            let right = KeyCode::from_code("ArrowRight").expect("a key");
            action("key-down ArrowRight");
            let down = wait_for(3.0, || host.with_engine(|e| e.input.keyboard.is_down(right)).unwrap_or(false)).await;
            // A pane's button takes the focus (the key's release will go to it).
            if let Some(b) = web::element(PANE_ID).and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()) {
                let _ = b.focus();
            }
            let released = wait_for(2.0, || !host.with_engine(|e| e.input.keyboard.is_down(right)).unwrap_or(true)).await;
            let running = host.with_engine(|e| e.is_running() && !e.is_paused()).unwrap_or(false);
            action("key-up ArrowRight");
            web::sleep_ms(200.0).await;
            if let Some((x, y)) = client_point(&host, BOX_ID, 160.0, 120.0) {
                action(&format!("click {x:.1} {y:.1}"));
            }
            web::sleep_ms(200.0).await;
            verdict(down && released && running, format!("held on the canvas {down}; released when a button took the focus {released}; the game still running, not paused {running}"))
        })
        .await;

    report
        .run("page: fullscreen from a real key press, and back", async {
            action("key KeyF 60");
            let on = wait_for(3.0, || host.is_fullscreen()).await;
            action("key KeyF 60");
            let off = wait_for(3.0, || !host.is_fullscreen()).await;
            verdict(on && off, format!("fullscreen entered {on}, left {off}"))
        })
        .await;

    shown.hide();
}
