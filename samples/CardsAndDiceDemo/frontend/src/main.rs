//! The CardsAndDiceDemo application, served at the site root: THE FORTUNE TABLE (`game`), a small game and a
//! gallery on the CodeBrix.WebPlatform game engine with the CardsAndDice crate. Its artwork - SVG cards, dice and
//! symbols, five Ogg sounds and the catalog - comes from the backend's one file source, fetched by catalog key with
//! the generated client (`files`); a table's cards are fetched when the table is first chosen.
//!
//! With `?selftest` in the address the page plays an UNATTENDED WALKTHROUGH of every table (`selftest`): one PASS
//! or FAIL line per check, in the page and the console, and the page's title "DONE n passed, m failed".

mod elements;
mod files;
mod game;
mod generated;
mod selftest;
mod web;

use std::cell::RefCell;
use std::rc::Rc;

use codebrix_gameengine::browser::codebrix_webgpu::RendererHandle;
use codebrix_gameengine::browser::{ConsoleLogSink, GameCanvas, GameHost, GameHostOptions};
use codebrix_gameengine::logging::{LogLevel, LogSink};
use codebrix_gameengine_cardsanddice::browser::{load_table_sounds, CardsArtwork, WebCardFont};
use codebrix_gameengine_cardsanddice::AssetCatalog;
use dioxus::prelude::*;

use crate::game::{FortuneTable, Loads};

/// The stylesheet the platform generates with Tailwind (build output, in assets/generated/).
const TAILWIND_CSS: Asset = asset!("/assets/generated/tailwind.css");
/// The site icon. Served without a hash suffix, at the fixed path `index.html` also links.
const FAVICON: Asset = asset!("/assets/favicon.ico", AssetOptions::builder().with_hash_suffix(false));
/// The game's font, compiled into the frontend (Roboto, SIL Open Font License: its licence file is beside it).
const ROBOTO: &[u8] = include_bytes!("../assets/fonts/Roboto/Roboto-Regular.ttf");

/// The id of the element around the game canvas.
pub const BOX_ID: &str = "fortune-table";

/// What the page shares: the game's host, the artwork store and the documents the game asked for.
#[derive(Clone)]
pub struct Page {
    /// The game's host (engine, game, canvas services).
    pub host: GameHost,
    /// The artwork store (the game's table draws from it).
    pub artwork: CardsArtwork,
    /// The documents the game wants fetched.
    pub loads: Loads,
    /// The canvas layer that hands the canvas's GPU to the artwork store.
    pub gpu_layer: RendererHandle,
    /// What the page's loading reported (an error, or how far it got).
    pub status: Signal<String>,
}

fn main() {
    web::keep_start_query();
    install_log();
    dioxus::launch(App);
}

/// Fetches the documents the game asks for, four at a time.
async fn serve_loads(page: Page) {
    loop {
        while let Some(keys) = page.loads.take() {
            let chunk = keys.len().div_ceil(4).max(1);
            for part in keys.chunks(chunk) {
                let (artwork, part, mut status) = (page.artwork.clone(), part.to_vec(), page.status);
                spawn(async move {
                    if let Err(e) = artwork.load(&part, files::bytes).await {
                        status.set(format!("Error: {e}"));
                    }
                });
            }
        }
        web::sleep_ms(16.0).await;
    }
}

/// The font, the catalog and the sounds; then the documents the game asks for.
async fn start_page(page: Page) {
    let mut status = page.status;
    if let Err(e) = page.host.fonts().add_font(game::FONT, ROBOTO.to_vec()) {
        status.set(format!("Error: the font: {e}"));
        return;
    }
    while page.host.with_game::<FortuneTable, _>(|g, _| g.font_ready = true).is_none() {
        web::next_frame().await;
    }
    let catalog = match files::catalog_text().await.and_then(|t| AssetCatalog::from_json(&t).map_err(|e| e.to_string())) {
        Ok(c) => Rc::new(c),
        Err(e) => {
            status.set(format!("Error: the catalog: {e}"));
            return;
        }
    };
    page.artwork.set_catalog(catalog.clone());
    // The ELEMENTS table's 24 cards, composed in the game's font with the four bundled symbols (fetched by catalog
    // key), before the game sees the catalog: a table is set up only after that.
    let mut symbols = Vec::new();
    for (element, _, _, _) in elements::ELEMENTS {
        match files::bytes(elements::symbol_key(element)).await.and_then(|b| String::from_utf8(b).map_err(|_| "not UTF-8".to_string())) {
            Ok(text) => symbols.push((element.to_string(), text)),
            Err(e) => {
                status.set(format!("Error: the {element} symbol: {e}"));
                return;
            }
        }
    }
    let composed = WebCardFont::from_bytes(ROBOTO.to_vec()).map_err(|e| e.to_string()).and_then(|font| elements::compose_all(&font, &symbols, &page.artwork));
    let composed = match composed {
        Ok(c) => c,
        Err(e) => {
            status.set(format!("Error: the element cards: {e}"));
            return;
        }
    };
    loop {
        if page.host.with_game::<FortuneTable, _>(|g, _| g.elements = composed.clone()).is_some() {
            break;
        }
        web::next_frame().await;
    }
    loop {
        let given = page.host.with_game::<FortuneTable, _>(|g, _| g.set_catalog(catalog.clone()));
        if given.is_some() {
            break;
        }
        web::next_frame().await;
    }
    if let Some(bridge) = page.host.audio() {
        if let Err(e) = load_table_sounds(&bridge.engine(), files::bytes).await {
            status.set(format!("Error: the sounds: {e}"));
        }
    }
    status.set("ready".to_string());
    serve_loads(page).await;
}

#[component]
fn App() -> Element {
    // The platform's REST client, set up for this backend, on the first render.
    use_hook(generated::configure_platform);
    let status = use_signal(|| "loading...".to_string());
    let page = use_hook(|| {
        let artwork = CardsArtwork::new(None);
        let loads = Loads::default();
        // The engine's log goes to the console through the application's own sink (`install_log`), which also keeps
        // the lines for the walkthrough: the host must not replace it with its plain console sink.
        let options = GameHostOptions { console_log: false, ..GameHostOptions::default() };
        let host = GameHost::with_options(game::configuration(), FortuneTable::new(artwork.clone(), loads.clone()), options);
        let gpu_layer = artwork.gpu_layer();
        Page { host, artwork, loads, gpu_layer, status }
    });
    use_context_provider(|| page.clone());
    {
        let page = page.clone();
        use_future(move || start_page(page.clone()));
    }
    let selftest = web::query_flag("selftest");
    rsx! {
        document::Stylesheet { href: TAILWIND_CSS }
        document::Link { rel: "icon", r#type: "image/x-icon", href: FAVICON }
        main { class: "mx-auto max-w-[1600px] px-4 py-4",
            h1 { class: "text-xl font-semibold", "The Fortune Table" }
            p { class: "text-sm text-slate-600", "Cards, dice and a little chance, on the CodeBrix.WebPlatform game engine. Click Continue to begin; click cards to keep, drag them between areas, right-click (or long-press) to inspect." }
            div { id: BOX_ID, class: "mt-3",
                GameCanvas {
                    host: page.host.clone(),
                    under: vec![page.gpu_layer.clone()],
                    class: "w-full",
                    canvas_class: "block aspect-[16/10] w-full rounded bg-black outline-none",
                    label: "The Fortune Table",
                    unavailable_class: "mt-4 rounded border border-amber-300 bg-amber-50 p-4 text-amber-900",
                }
            }
            p { class: "mt-2 font-mono text-xs text-slate-600", "{status}" }
            if selftest {
                selftest::Walkthrough {}
            }
        }
    }
}

thread_local! {
    static LOG: RefCell<Vec<(LogLevel, String)>> = const { RefCell::new(Vec::new()) };
}

/// The engine's log: written to the browser's console (as the engine's own console sink does) AND kept, so that the
/// walkthrough can check that nothing was warned about.
struct TeeSink;

impl LogSink for TeeSink {
    fn write(&mut self, level: LogLevel, message: &str) {
        ConsoleLogSink.write(level, message);
        LOG.with(|l| {
            let mut l = l.borrow_mut();
            if l.len() < 4096 {
                l.push((level, message.to_string()));
            }
        });
    }
}

/// Installs the application's log sink (once, at start-up).
fn install_log() {
    codebrix_gameengine::logging::with_logger(|l| l.set_sink(Box::new(TeeSink)));
}

/// The engine's log lines so far (level, message).
pub fn log_lines() -> Vec<(LogLevel, String)> {
    LOG.with(|l| l.borrow().clone())
}
