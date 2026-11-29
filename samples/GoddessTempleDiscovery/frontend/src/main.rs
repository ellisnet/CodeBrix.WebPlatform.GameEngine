//! The GoddessTempleDiscovery application, served at the site root: the game's table on the CodeBrix.WebPlatform game
//! engine with the CardsAndDice crate (`game`), and every pane of the desktop game as Dioxus components over and
//! around the game canvas (`panes`): the title, the setup, the prologue, play, the newspaper inspector (the Warka
//! Herald), the Field Journal with EXPORT PDF, the epilogue, the Final Edition, How to Play, the history, the gallery,
//! the settings and the credits with the Note on Cultural Heritage and History.
//!
//! LOADING (`assets`): the game's art and fonts from the backend's `goddess_temple` file source and the table's art
//! and sounds from its `cards_and_dice` source (the generated client, `files`), then every card face composed as
//! SVG with vector text, a few per frame, while the loading bar fills.
//!
//! THE START ACTION: the title's first click or tap starts the engine, and with it the sound.
//!
//! With `?selftest` in the address the page plays an UNATTENDED WALKTHROUGH (`selftest`): one PASS or FAIL line per
//! check, in the page and the console, and the page's title "DONE n passed, m failed".

mod assets;
mod files;
mod game;
mod generated;
mod journal;
mod panes;
mod selftest;
mod storage;
mod web;

use std::cell::RefCell;
use std::rc::Rc;

use codebrix_gameengine::browser::codebrix_webgpu::RendererHandle;
use codebrix_gameengine::browser::{ConsoleLogSink, GameCanvas, GameHost, GameHostOptions};
use codebrix_gameengine::logging::{LogLevel, LogSink};
use codebrix_gameengine_cardsanddice::browser::CardsArtwork;
use dioxus::prelude::*;
use goddesstemplediscovery_game::driver::{TeamView, UiEvent};
use goddesstemplediscovery_game::settings::Settings;
use goddesstemplediscovery_game::setup::Setup;
use goddesstemplediscovery_game::views::CardView;
use goddesstemplediscovery_rules::journal::JournalEntry;
use goddesstemplediscovery_rules::scoring::FinalScore;

use crate::assets::{Assets, LoadProgress};
use crate::game::TableGame;
use crate::storage::LocalStorage;

/// The stylesheet the platform generates with Tailwind (build output, in assets/generated/).
const TAILWIND_CSS: Asset = asset!("/assets/generated/tailwind.css");
/// The site icon. Served without a hash suffix, at the fixed path `index.html` also links.
const FAVICON: Asset = asset!("/assets/favicon.ico", AssetOptions::builder().with_hash_suffix(false));

/// The panes that cover the whole page (Play shows the table through).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pane {
    /// Loading the files and composing the faces.
    Loading,
    /// The title.
    Title,
    /// THE EXPEDITIONS.
    Setup,
    /// Before the first spade.
    Prologue,
    /// The table.
    Play,
    /// After 1939.
    Epilogue,
    /// The Final Edition.
    Scores,
    /// HOW TO PLAY.
    HowToPlay,
    /// THE HISTORY.
    History,
    /// CREDITS.
    Credits,
}

/// The newspaper page open, and its countdown.
#[derive(Debug, Clone, PartialEq)]
pub struct InspectorState {
    /// The page.
    pub view: CardView,
    /// Which opening this is (a later one replaces it).
    pub token: u64,
    /// The countdown runs.
    pub counting: bool,
    /// Seconds left.
    pub left: f64,
}

/// What the page shares: the game's host, the artwork store and the canvas layer that hands it the GPU.
#[derive(Clone)]
pub struct Page {
    /// The game's host.
    pub host: GameHost,
    /// The artwork store.
    pub artwork: CardsArtwork,
    /// The store's GPU layer (under the engine's).
    pub gpu_layer: RendererHandle,
    /// What the game reports to the panes.
    pub outbox: Rc<RefCell<Vec<UiEvent>>>,
}

impl Page {
    /// Runs `f` on the game (from a handler: never inside a game callback).
    pub fn game<R>(&self, f: impl FnOnce(&mut TableGame, &mut codebrix_gameengine::Engine) -> R) -> Option<R> {
        self.host.with_game::<TableGame, _>(f)
    }
}

/// The panes' state.
#[derive(Clone, Copy)]
pub struct Ui {
    pub pane: Signal<Pane>,
    pub return_pane: Signal<Pane>,
    pub journal_open: Signal<bool>,
    pub settings_open: Signal<bool>,
    pub gallery_open: Signal<bool>,
    pub gallery_category: Signal<String>,
    pub gallery_page: Signal<usize>,
    pub gallery_large: Signal<Option<usize>>,
    pub inspector: Signal<Option<InspectorState>>,
    pub pointer_over_inspector: Signal<bool>,
    pub inspector_token: Signal<u64>,
    pub ticker: Signal<String>,
    pub season_title: Signal<String>,
    pub standings: Signal<Vec<TeamView>>,
    pub journal: Signal<Vec<JournalEntry>>,
    pub journal_filter: Signal<String>,
    pub journal_status: Signal<String>,
    pub exporting: Signal<bool>,
    pub last_ticket: Signal<Option<crate::generated::models::FieldJournalTicket>>,
    pub scores: Signal<Vec<FinalScore>>,
    pub game_in_progress: Signal<bool>,
    pub settings: Signal<Settings>,
    pub setup: Signal<Setup>,
    pub show_timeline: Signal<bool>,
    pub loading: Signal<LoadProgress>,
    pub assets: Signal<Option<Rc<Assets>>>,
    pub started: Signal<bool>,
}

impl Ui {
    /// Shows a pane.
    pub fn show(self, pane: Pane) {
        let mut p = self.pane;
        p.set(pane);
    }

    /// How to Play, History and Credits open from the title or the table and close back to where they came from.
    pub fn show_aside(self, pane: Pane) {
        let now = *self.pane.peek();
        if matches!(now, Pane::Title | Pane::Play | Pane::Scores) {
            let mut r = self.return_pane;
            r.set(now);
        }
        self.show(pane);
    }

    /// Whether a pane covers the table (the table and the HUD then take no click).
    pub fn panes_open(self) -> bool {
        *self.pane.read() != Pane::Play || *self.journal_open.read() || *self.settings_open.read() || *self.gallery_open.read() || self.inspector.read().is_some()
    }

    /// Closes the newspaper and tells the game.
    pub fn close_inspector(self, page: &Page) {
        let (mut i, mut over) = (self.inspector, self.pointer_over_inspector);
        i.set(None);
        // The page goes, and with it the pointer's place on it (no "leave" comes from an element that is gone).
        over.set(false);
        let mut t = self.inspector_token;
        t += 1;
        page.game(|g, _| g.driver.notify_inspector_closed());
    }

    /// Escape: closes what is on top - the gallery's large view, the gallery, the newspaper, the journal, the
    /// settings. False when nothing was open.
    pub fn close_topmost(self, page: &Page) -> bool {
        let (mut large, mut gallery, mut journal, mut settings) = (self.gallery_large, self.gallery_open, self.journal_open, self.settings_open);
        if self.gallery_large.peek().is_some() {
            large.set(None);
        } else if *self.gallery_open.peek() {
            gallery.set(false);
        } else if self.inspector.peek().is_some() {
            self.close_inspector(page);
        } else if *self.journal_open.peek() {
            journal.set(false);
        } else if *self.settings_open.peek() {
            settings.set(false);
        } else {
            page.game(|g, _| g.driver.notify_inspector_closed());
            return false;
        }
        true
    }

    /// Stores the settings and hands them to the game.
    pub fn store_settings(self, page: &Page, settings: Settings) {
        let mut store = LocalStorage;
        let _ = settings.save(&mut store);
        page.game(|g, _| g.apply_settings(&settings));
        let mut s = self.settings;
        s.set(settings);
    }

    /// Opens the newspaper on a card, with its countdown when the page closes itself.
    pub fn show_card(self, view: CardView) {
        let mut token = self.inspector_token;
        token += 1;
        let t = *token.peek();
        let seconds = view.auto_close_seconds;
        let (mut i, mut over) = (self.inspector, self.pointer_over_inspector);
        if i.peek().is_none() {
            over.set(false);
        }
        i.set(Some(InspectorState { view, token: t, counting: seconds > 0.0, left: seconds }));
    }
}

thread_local! {
    static PAGE: std::cell::OnceCell<Page> = const { std::cell::OnceCell::new() };
}

/// The page's shared parts (set once, when the application is first rendered).
pub fn page() -> Page {
    PAGE.with(|p| p.get().cloned()).expect("the page is made at the first render")
}

fn main() {
    web::keep_start_query();
    install_log();
    dioxus::launch(App);
}

/// The page's loop: what the game reports, every animation frame, into the panes' state.
async fn pump(page: Page, ui: Ui) {
    let mut last = web::now_ms();
    loop {
        // The newspaper's countdown: the bar empties as the time runs out; at the end of the time a page under the
        // pointer waits until the pointer leaves.
        let now = web::now_ms();
        let dt = ((now - last) / 1000.0).max(0.0);
        last = now;
        let mut inspector = ui.inspector;
        let mut close = false;
        if ui.inspector.peek().as_ref().is_some_and(|s| s.counting) {
            if let Some(state) = inspector.write().as_mut() {
                state.left = (state.left - dt).max(0.0);
                close = state.left <= 0.0 && !*ui.pointer_over_inspector.peek();
            }
        }
        if close {
            ui.close_inspector(&page);
        }
        let events: Vec<UiEvent> = std::mem::take(&mut *page.outbox.borrow_mut());
        for e in events {
            match e {
                UiEvent::ShowCard(view) => ui.show_card(view),
                UiEvent::SeasonChanged(line) => {
                    let mut s = ui.season_title;
                    s.set(line);
                }
                UiEvent::TeamsChanged(teams) => {
                    let mut s = ui.standings;
                    s.set(teams);
                }
                UiEvent::Prompt(text) => {
                    let mut s = ui.ticker;
                    s.set(text);
                }
                UiEvent::JournalChanged(entries) => {
                    let mut s = ui.journal;
                    s.set(entries);
                }
                UiEvent::GameEnded(scores) => {
                    let (mut s, mut g) = (ui.scores, ui.game_in_progress);
                    s.set(scores);
                    g.set(false);
                    ui.close_inspector(&page);
                    ui.show(Pane::Epilogue);
                }
                UiEvent::PaneRequested(which) => match which {
                    "journal" => {
                        let mut j = ui.journal_open;
                        j.toggle();
                    }
                    "settings" => {
                        let mut s = ui.settings_open;
                        s.toggle();
                    }
                    "gallery" => {
                        let (mut g, mut l) = (ui.gallery_open, ui.gallery_large);
                        let open = !*g.peek();
                        g.set(open);
                        l.set(None);
                    }
                    _ => {
                        ui.close_topmost(&page);
                    }
                },
                UiEvent::Rustle => {}
            }
        }
        let open = ui.panes_open();
        page.game(|g, _| g.driver.panes_open = open);
        web::next_frame().await;
    }
}

/// Loads everything, then shows the title.
async fn start_page(page: Page, ui: Ui) {
    let mut progress = ui.loading;
    match assets::load(page.host.clone(), page.artwork.clone(), progress).await {
        Ok(assets) => {
            loop {
                let given = page.game(|g, _| g.set_assets(assets.clone()));
                if given.is_some() {
                    break;
                }
                web::next_frame().await;
            }
            let settings = ui.settings.peek().clone();
            page.game(|g, _| g.apply_settings(&settings));
            let mut a = ui.assets;
            a.set(Some(assets));
            ui.show(Pane::Title);
        }
        Err(e) => {
            let mut p = progress.peek().clone();
            p.error = Some(e);
            progress.set(p);
        }
    }
}

#[component]
fn App() -> Element {
    use_hook(generated::configure_platform);
    let selftest = web::query_flag("selftest");
    let (settings, first_setup) = use_hook(move || {
        if selftest && web::query_value("selftest").as_deref() != Some("after-reload") {
            // The walkthrough starts from an empty store (it checks what it writes, and what a reload reads back).
            LocalStorage::clear_game_keys();
        }
        let settings = Settings::load(&LocalStorage);
        let setup = Setup::open(&settings.last_seats(), settings.difficulty);
        (settings, setup)
    });
    let ui = Ui {
        pane: use_signal(|| Pane::Loading),
        return_pane: use_signal(|| Pane::Title),
        journal_open: use_signal(|| false),
        settings_open: use_signal(|| false),
        gallery_open: use_signal(|| false),
        gallery_category: use_signal(|| "everything".to_string()),
        gallery_page: use_signal(|| 0),
        gallery_large: use_signal(|| None),
        inspector: use_signal(|| None),
        pointer_over_inspector: use_signal(|| false),
        inspector_token: use_signal(|| 0),
        ticker: use_signal(String::new),
        season_title: use_signal(String::new),
        standings: use_signal(Vec::new),
        journal: use_signal(Vec::new),
        journal_filter: use_signal(|| "Everything".to_string()),
        journal_status: use_signal(String::new),
        exporting: use_signal(|| false),
        last_ticket: use_signal(|| None),
        scores: use_signal(Vec::new),
        game_in_progress: use_signal(|| false),
        settings: use_signal(|| settings.clone()),
        setup: use_signal(|| first_setup.clone()),
        show_timeline: use_signal(|| false),
        loading: use_signal(LoadProgress::default),
        assets: use_signal(|| None),
        started: use_signal(|| false),
    };
    let page = use_hook(|| {
        let artwork = CardsArtwork::new(None);
        let game = TableGame::new(artwork.clone());
        let outbox = game.outbox.clone();
        // The engine's log goes to the console through the application's own sink (`install_log`), which also keeps
        // the lines for the walkthrough: the host must not replace it with its plain console sink.
        let options = GameHostOptions { console_log: false, ..GameHostOptions::default() };
        let host = GameHost::with_options(game::configuration(), game, options);
        let gpu_layer = artwork.gpu_layer();
        let page = Page { host, artwork, gpu_layer, outbox };
        PAGE.with(|p| {
            let _ = p.set(page.clone());
        });
        page
    });
    use_context_provider(|| page.clone());
    use_context_provider(|| ui);
    {
        let page = page.clone();
        use_future(move || start_page(page.clone(), ui));
    }
    {
        let page = page.clone();
        use_future(move || pump(page.clone(), ui));
    }
    let key_page = page.clone();
    let onkeydown = move |e: KeyboardEvent| {
        let code = e.code().to_string();
        let gallery = *ui.gallery_open.peek();
        let large = ui.gallery_large.peek().is_some();
        match code.as_str() {
            "Escape" => {
                ui.close_topmost(&key_page);
            }
            "KeyJ" if *ui.pane.peek() == Pane::Play && !gallery && !*ui.settings_open.peek() => {
                let mut j = ui.journal_open;
                j.toggle();
            }
            "ArrowLeft" | "PageUp" | "ArrowRight" | "PageDown" if gallery => {
                let delta: i64 = if code == "ArrowLeft" || code == "PageUp" { -1 } else { 1 };
                if large {
                    panes::step_large(ui, delta);
                } else {
                    panes::page_gallery(ui, delta);
                }
            }
            _ => {}
        }
    };
    let pane = *ui.pane.read();
    rsx! {
        document::Stylesheet { href: TAILWIND_CSS }
        document::Link { rel: "icon", r#type: "image/x-icon", href: FAVICON }
        div { id: "goddess-root", class: "fixed inset-0 overflow-hidden bg-[#16213A] text-[#EDE6D6] font-serif", onkeydown,
            div { id: "goddess-table", class: "absolute inset-0",
                GameCanvas {
                    host: page.host.clone(),
                    under: vec![page.gpu_layer.clone()],
                    class: "h-full w-full",
                    canvas_class: "block h-full w-full outline-none",
                    label: "The table of Goddess Temple Discovery",
                    unavailable_class: "m-8 rounded border border-amber-300 bg-amber-50 p-4 text-amber-900",
                }
            }
            match pane {
                Pane::Loading => rsx! { panes::LoadingPane {} },
                Pane::Title => rsx! { panes::TitlePane {} },
                Pane::Setup => rsx! { panes::SetupPane {} },
                Pane::Prologue => rsx! { panes::ProloguePane {} },
                Pane::Play => rsx! { panes::PlayPane {} },
                Pane::Epilogue => rsx! { panes::EpiloguePane {} },
                Pane::Scores => rsx! { panes::ScoresPane {} },
                Pane::HowToPlay => rsx! { panes::HowToPlayPane {} },
                Pane::History => rsx! { panes::HistoryPane {} },
                Pane::Credits => rsx! { panes::CreditsPane {} },
            }
            if *ui.journal_open.read() { panes::JournalPane {} }
            if *ui.settings_open.read() { panes::SettingsPane {} }
            if *ui.gallery_open.read() { panes::GalleryPane {} }
            if ui.inspector.read().is_some() { panes::InspectorPane {} }
            if selftest { selftest::Walkthrough {} }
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
