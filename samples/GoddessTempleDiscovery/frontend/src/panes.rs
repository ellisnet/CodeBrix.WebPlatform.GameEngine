//! THE PANES of the desktop game (its MainPage.xaml and view models) as Dioxus components over and around the game
//! canvas: every label and line is the desktop's, byte for byte (the long texts come from the game crate's
//! `screens`, generated from the desktop sources), styled in the game's Art Deco palette with the Tailwind
//! stylesheet. The panes never decide a rule: they show what the game reports and hand the player's choices to it.

use dioxus::prelude::*;
use goddesstemplediscovery_game::screens::{self, TextItem};
use goddesstemplediscovery_game::settings::{headline_text, option_of_speed, speed_of_option, Settings, SPEED_OPTIONS, MAX_HEADLINE_SECONDS, MIN_HEADLINE_SECONDS};
use goddesstemplediscovery_game::setup::Seat;
use goddesstemplediscovery_game::views::CardKind;
use goddesstemplediscovery_rules::content;
use goddesstemplediscovery_rules::engine::Difficulty;

use crate::assets::CATEGORIES;
use crate::{journal, web, Page, Pane, Ui};

/// Pictures a gallery page shows.
pub const GALLERY_PAGE_SIZE: usize = 24;

const BUTTON: &str = "border border-[#D9A441] bg-[#16213A] px-4 py-2 text-xs font-bold tracking-[0.14em] text-[#EDE6D6] hover:bg-[#2A4B8D] disabled:cursor-default disabled:opacity-40";
const PRIMARY: &str = "border border-[#D9A441] bg-[#D9A441] px-4 py-2 text-xs font-bold tracking-[0.14em] text-[#16213A] hover:bg-[#EDE6D6] disabled:cursor-default disabled:opacity-40";
const PANEL: &str = "relative mx-auto flex max-h-full w-full flex-col border-2 border-[#D9A441] bg-[#0C1426] p-6 shadow-2xl outline outline-1 outline-offset-4 outline-[#A8761F]";
const HEADING: &str = "text-center text-2xl font-bold tracking-[0.18em] text-[#D9A441]";
const COVER: &str = "absolute inset-0 flex items-center justify-center overflow-hidden bg-[#16213A] p-6";
const SCRIM: &str = "absolute inset-0 flex items-center justify-center bg-[#0C1426]/85 p-6";
const LABEL: &str = "text-[11px] font-bold tracking-[0.16em] text-[#D9A441]";

fn chrome(ui: Ui, key: &str) -> Option<String> {
    ui.assets.read().as_ref().and_then(|a| a.chrome.get(key).cloned())
}

fn art_url(ui: Ui, key: &str) -> Option<String> {
    ui.assets.read().as_ref().and_then(|a| a.art_url(key))
}

/// Starts the engine (and the sound) at the first click: the start action, from a handler of the title.
fn start_once(page: &Page, ui: Ui) {
    if !*ui.started.peek() {
        let mut s = ui.started;
        s.set(true);
        page.host.start_now();
    }
}

#[component]
fn Corners() -> Element {
    let ui = use_context::<Ui>();
    let Some(url) = chrome(ui, "deco-corner-bracket") else { return rsx! {} };
    rsx! {
        img { class: "pointer-events-none absolute left-1 top-1 h-8 w-8", src: "{url}", alt: "" }
        img { class: "pointer-events-none absolute right-1 top-1 h-8 w-8 rotate-90", src: "{url}", alt: "" }
        img { class: "pointer-events-none absolute bottom-1 right-1 h-8 w-8 rotate-180", src: "{url}", alt: "" }
        img { class: "pointer-events-none absolute bottom-1 left-1 h-8 w-8 -rotate-90", src: "{url}", alt: "" }
    }
}

/// One text item: a heading, a line, a text and a small picture.
#[component]
fn TextItemView(item: TextItem, #[props(default)] byline: String, #[props(default = 60)] size: u32) -> Element {
    let ui = use_context::<Ui>();
    let picture = if item.art_key.is_empty() { None } else { art_url(ui, &item.art_key) };
    rsx! {
        div { class: "mb-5 flex gap-4",
            div { class: "shrink-0", width: "{size + 4}px",
                if let Some(url) = picture {
                    div { class: "border border-[#D9A441]/60 bg-[#EDE6D6]/20 p-1", width: "{size}px", height: "{size}px",
                        img { class: "h-full w-full object-contain", src: "{url}", alt: "" }
                    }
                }
            }
            div { class: "flex flex-col gap-1",
                div { class: "text-[15px] font-bold text-[#D9A441]", "{item.heading}" }
                if !item.subheading.is_empty() {
                    div { class: "text-xs italic text-[#A9A089]", "{item.subheading}" }
                }
                if !byline.is_empty() {
                    div { class: "text-xs italic text-[#EDE6D6]/80", "{byline}" }
                }
                div { class: "whitespace-pre-line text-sm leading-6 text-[#EDE6D6]", "{item.text}" }
            }
        }
    }
}

#[component]
pub fn LoadingPane() -> Element {
    let ui = use_context::<Ui>();
    let p = ui.loading.read().clone();
    let width = (p.fraction.clamp(0.0, 1.0) * 100.0).round();
    rsx! {
        div { id: "pane-loading", class: COVER,
            div { class: "{PANEL} max-w-xl items-center gap-4",
                Corners {}
                div { class: "text-3xl font-bold text-[#EDE6D6]", "{screens::WORDMARK}" }
                div { class: "h-3 w-full border border-[#A8761F] bg-[#2A4B8D]/60",
                    div { id: "loading-bar", class: "h-full bg-[#D9A441]", width: "{width}%" }
                }
                div { id: "loading-line", class: "text-sm italic text-[#A9A089]", "{p.line}" }
                if let Some(e) = p.error {
                    div { id: "loading-error", class: "text-sm text-[#B8322A]", "{e}" }
                }
            }
        }
    }
}

#[component]
pub fn TitlePane() -> Element {
    let ui = use_context::<Ui>();
    let page = use_context::<Page>();
    let (epigraph, attribution) = screens::epigraph();
    let in_progress = *ui.game_in_progress.read();
    let p0 = page.clone();
    let open_setup = move |_| {
        let s = ui.settings.peek().clone();
        let mut setup = ui.setup;
        setup.set(goddesstemplediscovery_game::setup::Setup::open(&s.last_seats(), s.difficulty));
        ui.show(Pane::Setup);
    };
    rsx! {
        div { id: "pane-title", class: COVER, onclick: move |_| start_once(&p0, ui),
            div { class: "{PANEL} max-w-[1100px] flex-row gap-9",
                Corners {}
                div { class: "flex flex-1 flex-col justify-center gap-3",
                    div { class: "relative flex h-[150px] flex-col justify-end",
                        if let Some(url) = chrome(ui, "deco-sunburst-half") {
                            img { class: "absolute inset-x-0 bottom-0 mx-auto max-h-full opacity-55", src: "{url}", alt: "" }
                        }
                        div { class: "relative flex flex-col gap-1.5",
                            div { class: "h-[1.5px] bg-[#D9A441]" }
                            div { id: "title-wordmark", class: "text-center text-5xl font-bold tracking-[-0.03em] text-[#EDE6D6]", "{screens::WORDMARK}" }
                            div { class: "h-[1.5px] bg-[#D9A441]" }
                        }
                    }
                    div { id: "title-dateline", class: "text-center text-[10.5px] font-bold tracking-[0.16em] text-[#D9A441]", "{screens::TITLE_DATELINE}" }
                    if let Some(url) = chrome(ui, "deco-chevron-band") {
                        img { class: "mx-16 my-2 h-4", src: "{url}", alt: "" }
                    }
                    div { id: "title-epigraph", class: "text-center text-[14.5px] italic leading-6 text-[#EDE6D6]", "{epigraph}" }
                    div { id: "title-epigraph-attribution", class: "text-center text-xs text-[#A9A089]", "{attribution}" }
                    div { class: "mt-4 flex justify-center gap-3",
                        button { id: "btn-new-game", class: PRIMARY, onclick: open_setup, "NEW GAME" }
                        button { id: "btn-continue", class: BUTTON, disabled: !in_progress, onclick: move |_| ui.show(Pane::Play), "CONTINUE" }
                        button { id: "btn-title-settings", class: BUTTON, onclick: move |_| { let mut s = ui.settings_open; s.toggle(); }, "SETTINGS" }
                    }
                    div { class: "flex justify-center gap-3",
                        button { id: "btn-how-to-play", class: BUTTON, onclick: move |_| ui.show_aside(Pane::HowToPlay), "HOW TO PLAY" }
                        button { id: "btn-history", class: BUTTON, onclick: move |_| ui.show_aside(Pane::History), "HISTORY" }
                        button { id: "btn-credits", class: BUTTON, onclick: move |_| ui.show_aside(Pane::Credits), "CREDITS" }
                        button { id: "btn-gallery", class: BUTTON, onclick: move |_| { let (mut g, mut l) = (ui.gallery_open, ui.gallery_large); g.set(true); l.set(None); }, "GALLERY" }
                    }
                }
                div { class: "flex w-[300px] flex-col justify-center gap-3.5",
                    if let Some(url) = chrome(ui, "deco-wordmark-goddess-temple-discovery") {
                        img { class: "max-h-[200px] object-contain", src: "{url}", alt: "" }
                    }
                    if let Some(url) = chrome(ui, "title-ziggurat-at-dawn") {
                        div { class: "border-[1.5px] border-[#D9A441] p-1.5",
                            img { class: "w-full object-contain", src: "{url}", alt: "" }
                        }
                    }
                }
            }
        }
    }
}

fn update_setup(ui: Ui, f: impl FnOnce(&mut goddesstemplediscovery_game::setup::Setup)) {
    let mut s = ui.setup;
    let mut setup = s.peek().clone();
    f(&mut setup);
    s.set(setup);
}

#[component]
fn SeatRow(index: usize, seat: Seat) -> Element {
    let ui = use_context::<Ui>();
    let teams = seat.team_options();
    let own = seat.has_own_name();
    rsx! {
        div { id: "seat-{index}", class: "flex flex-wrap items-center gap-3 border border-[#A8761F]/60 p-3",
            div { class: "w-16 {LABEL}", "{seat.seat_label()}" }
            select {
                id: "seat-{index}-team",
                class: "min-w-[220px] border border-[#D9A441] bg-[#16213A] px-2 py-1 text-sm",
                onchange: move |e| { let v = e.value(); update_setup(ui, |s| { s.seats[index].choose_team(&v); s.share_team_cards(); }); },
                for t in teams {
                    option { value: "{t}", selected: t == seat.selected_team, "{t}" }
                }
            }
            if own {
                input {
                    id: "seat-{index}-name",
                    class: "w-48 border border-[#D9A441] bg-[#16213A] px-2 py-1 text-sm",
                    placeholder: "Team name",
                    value: "{seat.team_name}",
                    oninput: move |e| { let v = e.value(); update_setup(ui, |s| s.seats[index].team_name = v); },
                }
                div { class: LABEL, "EMBLEM" }
                div { class: "flex gap-1",
                    for team in content::teams() {
                        {
                            let taken = seat.taken_by_others.contains(&team.id);
                            let chosen = seat.emblem_profile_id == team.id;
                            let id = team.id.clone();
                            let url = chrome(ui, &team.art_key);
                            rsx! {
                                button {
                                    class: if chosen { "h-9 w-9 border-2 border-[#D9A441] p-0.5" } else if taken { "h-9 w-9 border border-transparent p-0.5 opacity-25" } else { "h-9 w-9 border border-[#A8761F]/50 p-0.5" },
                                    disabled: taken,
                                    title: "{team.name}",
                                    onclick: move |_| { let id = id.clone(); update_setup(ui, |s| { s.seats[index].choose_emblem(&id); s.share_team_cards(); }); },
                                    if let Some(url) = url { img { class: "h-full w-full object-contain", src: "{url}", alt: "" } }
                                }
                            }
                        }
                    }
                }
            }
            button {
                id: "seat-{index}-kind",
                class: BUTTON,
                onclick: move |_| update_setup(ui, |s| s.seats[index].is_computer = !s.seats[index].is_computer),
                "{seat.kind_label()}"
            }
            if seat.is_computer {
                select {
                    id: "seat-{index}-temperament",
                    class: "border border-[#D9A441] bg-[#16213A] px-2 py-1 text-sm",
                    onchange: move |e| { let v = e.value(); update_setup(ui, |s| s.seats[index].temperament = v); },
                    for t in seat.temperament_options() {
                        option { value: "{t}", selected: t == seat.temperament, "{t}" }
                    }
                }
            }
            button { id: "seat-{index}-remove", class: BUTTON, onclick: move |_| update_setup(ui, |s| s.remove_seat(index)), "REMOVE" }
        }
    }
}

#[component]
pub fn SetupPane() -> Element {
    let ui = use_context::<Ui>();
    let setup = ui.setup.read().clone();
    let problem = setup.problem();
    let hint = screens::turns_hint(setup.seats.len());
    let start = move |_| {
        let setup = ui.setup.peek().clone();
        if !setup.problem().is_empty() {
            return;
        }
        let mut settings = ui.settings.peek().clone();
        settings.set_last_seats(&setup.records());
        settings.turns_per_season = setup.turns();
        settings.difficulty = setup.difficulty();
        ui.store_settings(&crate::page(), settings);
        ui.show(Pane::Prologue);
    };
    rsx! {
        div { id: "pane-setup", class: COVER,
            div { class: "{PANEL} max-w-[1100px] gap-4 overflow-y-auto",
                Corners {}
                div { class: HEADING, "THE EXPEDITIONS" }
                div { class: "text-center text-sm italic text-[#A9A089]", "Two to four seats. Each is a person or a computer; take a team card or type a name of your own." }
                div { class: "flex flex-col gap-2",
                    for (i, seat) in setup.seats.iter().cloned().enumerate() {
                        SeatRow { key: "{i}-{seat.number}", index: i, seat }
                    }
                }
                div {
                    button { id: "btn-add-seat", class: BUTTON, disabled: setup.seats.len() >= 4, onclick: move |_| update_setup(ui, |s| s.add_seat_pressed()), "ADD A SEAT" }
                }
                div { class: "flex flex-wrap items-end gap-6",
                    div { class: "flex flex-col gap-1",
                        div { class: LABEL, "TURNS A SEASON" }
                        select { id: "setup-turns", class: "border border-[#D9A441] bg-[#16213A] px-2 py-1 text-sm",
                            onchange: move |e| { let v = e.value(); update_setup(ui, |s| s.selected_turns = v); },
                            for t in ["1", "2", "3"] { option { value: t, selected: setup.selected_turns == t, "{t}" } }
                        }
                    }
                    div { class: "flex flex-col gap-1",
                        div { class: LABEL, "DIFFICULTY" }
                        select { id: "setup-difficulty", class: "border border-[#D9A441] bg-[#16213A] px-2 py-1 text-sm",
                            onchange: move |e| { let v = e.value(); update_setup(ui, |s| s.selected_difficulty = v); },
                            for d in Difficulty::ALL { option { value: d.name(), selected: setup.selected_difficulty == d.name(), "{d.name()}" } }
                        }
                    }
                    div { class: "flex flex-col gap-1",
                        div { class: LABEL, "SEED" }
                        input { id: "setup-seed", class: "w-40 border border-[#D9A441] bg-[#16213A] px-2 py-1 text-sm", placeholder: "fresh game", value: "{setup.seed_text}",
                            oninput: move |e| { let v = e.value(); update_setup(ui, |s| s.seed_text = v); } }
                    }
                }
                div { id: "setup-hint", class: "text-xs italic text-[#A9A089]", "{hint}" }
                if !problem.is_empty() {
                    div { id: "setup-problem", class: "text-sm text-[#B8322A]", "{problem}" }
                }
                div { class: "flex justify-end gap-3",
                    button { id: "btn-setup-back", class: BUTTON, onclick: move |_| { let (mut j, mut s) = (ui.journal_open, ui.settings_open); j.set(false); s.set(false); ui.show(Pane::Title); }, "BACK" }
                    button { id: "btn-start", class: PRIMARY, disabled: !problem.is_empty(), onclick: start, "START" }
                }
            }
        }
    }
}

/// BEGIN THE FIRST SEASON: the journal and the scores cleared, the table shown, and the game asked for.
fn begin_game(page: &Page, ui: Ui) {
    let (mut journal, mut scores, mut in_progress, mut ticker, mut status) = (ui.journal, ui.scores, ui.game_in_progress, ui.ticker, ui.journal_status);
    journal.set(Vec::new());
    scores.set(Vec::new());
    in_progress.set(true);
    ticker.set(screens::NEW_GAME_TICKER.to_string());
    status.set(String::new());
    ui.show(Pane::Play);
    let fresh = (js_sys::Date::now() as i64 % i32::MAX as i64) as i32;
    let setup = ui.setup.peek().build(fresh);
    page.game(|g, _| {
        if let Err(e) = g.begin(setup) {
            web::console_log(&format!("[GoddessTemple] the game could not be set: {e}"));
        }
    });
}

#[component]
pub fn ProloguePane() -> Element {
    let ui = use_context::<Ui>();
    let page = use_context::<Page>();
    let (title, paragraphs) = screens::prologue();
    rsx! {
        div { id: "pane-prologue", class: COVER,
            div { class: "{PANEL} max-w-[900px] gap-4",
                Corners {}
                div { class: HEADING, "{title}" }
                div { class: "flex flex-col gap-3 overflow-y-auto pr-2",
                    for p in paragraphs { p { class: "text-[15px] leading-7", "{p}" } }
                }
                div { class: "flex justify-center",
                    button { id: "btn-begin", class: PRIMARY, onclick: move |_| begin_game(&page, ui), "BEGIN THE FIRST SEASON" }
                }
            }
        }
    }
}

#[component]
pub fn PlayPane() -> Element {
    let ui = use_context::<Ui>();
    rsx! {
        div { id: "pane-play", class: "pointer-events-none absolute left-0 top-0",
            button { id: "btn-menu", class: "pointer-events-auto m-1 {BUTTON} px-3 py-1 text-[10px]",
                onclick: move |_| { let (mut j, mut s) = (ui.journal_open, ui.settings_open); j.set(false); s.set(false); ui.show(Pane::Title); },
                "MENU"
            }
        }
    }
}

#[component]
pub fn EpiloguePane() -> Element {
    let ui = use_context::<Ui>();
    let (title, paragraphs) = screens::epilogue();
    rsx! {
        div { id: "pane-epilogue", class: COVER,
            div { class: "{PANEL} max-w-[900px] gap-4",
                Corners {}
                div { class: HEADING, "{title}" }
                div { class: "flex flex-col gap-3 overflow-y-auto pr-2",
                    for p in paragraphs { p { class: "text-[15px] leading-7", "{p}" } }
                }
                div { class: "flex justify-center",
                    button { id: "btn-final-edition", class: PRIMARY, onclick: move |_| ui.show(Pane::Scores), "THE FINAL EDITION" }
                }
            }
        }
    }
}

/// EXPORT PDF: the record to the backend, the PDF it made downloaded.
pub fn export_journal(page: Page, ui: Ui) {
    if *ui.exporting.peek() || ui.journal.peek().is_empty() {
        return;
    }
    let Some(record) = page.game(|g, _| g.driver.session().map(|s| journal::record_of(s.engine()))).flatten() else { return };
    let (mut exporting, mut status, mut ticket_signal) = (ui.exporting, ui.journal_status, ui.last_ticket);
    exporting.set(true);
    spawn(async move {
        match journal::build(record).await {
            Ok(ticket) => {
                status.set(format!("Downloading {} ({} pages).", ticket.file_name, ticket.page_count));
                journal::download(&ticket);
                ticket_signal.set(Some(ticket));
            }
            Err(e) => status.set(format!("The journal could not be made: {e}")),
        }
        exporting.set(false);
    });
}

#[component]
pub fn ScoresPane() -> Element {
    let ui = use_context::<Ui>();
    let page = use_context::<Page>();
    let scores = ui.scores.read().clone();
    let rows = screens::score_rows(&scores);
    let winner = screens::winner_text(&scores);
    let export_page = page.clone();
    let can_export = !ui.journal.read().is_empty() && !*ui.exporting.read();
    let cell = "px-2 py-1 text-right";
    rsx! {
        div { id: "pane-scores", class: COVER,
            div { class: "{PANEL} max-w-[1000px] gap-4",
                Corners {}
                if let Some(url) = chrome(ui, "deco-wordmark-final-edition") {
                    img { class: "mx-auto max-h-16", src: "{url}", alt: "" }
                }
                div { id: "scores-headline", class: HEADING, "{screens::SCORES_HEADLINE}" }
                div { id: "scores-winner", class: "text-center text-lg italic", "{winner}" }
                table { id: "scores-table", class: "w-full text-sm",
                    thead { tr { class: "{LABEL}",
                        th { class: cell, "RANK" } th { class: "px-2 py-1 text-left", "EXPEDITION" } th { class: cell, "PUBLISHED" } th { class: cell, "IN CRATES" }
                        th { class: cell, "TABLETS" } th { class: cell, "SETS" } th { class: cell, "STAR" } th { class: cell, "TOTAL" }
                    } }
                    tbody {
                        for r in rows {
                            tr { class: "border-t border-[#A8761F]/40",
                                td { class: cell, "{r.rank}" } td { class: "px-2 py-1 text-left", "{r.team}" } td { class: cell, "{r.published}" } td { class: cell, "{r.unpublished}" }
                                td { class: cell, "{r.tablets}" } td { class: cell, "{r.sets}" } td { class: cell, "{r.star}" } td { class: "{cell} font-bold text-[#D9A441]", "{r.total}" }
                            }
                        }
                    }
                }
                div { class: "flex justify-center gap-3",
                    button { id: "btn-play-again", class: PRIMARY, onclick: move |_| {
                        let s = ui.settings.peek().clone();
                        let mut setup = ui.setup;
                        setup.set(goddesstemplediscovery_game::setup::Setup::open(&s.last_seats(), s.difficulty));
                        ui.show(Pane::Setup);
                    }, "PLAY AGAIN" }
                    button { id: "btn-scores-journal", class: BUTTON, onclick: move |_| { let mut j = ui.journal_open; j.toggle(); }, "FIELD JOURNAL" }
                    button { id: "btn-scores-export", class: BUTTON, disabled: !can_export, onclick: move |_| export_journal(export_page.clone(), ui), "EXPORT PDF" }
                    button { id: "btn-scores-title", class: BUTTON, onclick: move |_| { let (mut j, mut s) = (ui.journal_open, ui.settings_open); j.set(false); s.set(false); ui.show(Pane::Title); }, "TITLE" }
                }
                div { id: "scores-status", class: "text-center text-xs italic text-[#A9A089]", "{ui.journal_status}" }
            }
        }
    }
}

#[component]
fn AsidePane(id: String, heading: String, children: Element) -> Element {
    let ui = use_context::<Ui>();
    rsx! {
        div { id: "{id}", class: COVER,
            div { class: "{PANEL} max-w-[1000px] gap-4",
                Corners {}
                div { class: HEADING, "{heading}" }
                div { class: "flex-1 overflow-y-auto pr-3", {children} }
                div { class: "flex justify-center",
                    button { id: "btn-back", class: BUTTON, onclick: move |_| { let r = *ui.return_pane.peek(); ui.show(r); }, "BACK" }
                }
            }
        }
    }
}

#[component]
pub fn HowToPlayPane() -> Element {
    rsx! {
        AsidePane { id: "pane-how-to-play", heading: "HOW TO PLAY",
            for item in screens::how_to_play_items() { TextItemView { item } }
        }
    }
}

#[component]
pub fn HistoryPane() -> Element {
    let ui = use_context::<Ui>();
    let timeline = *ui.show_timeline.read();
    rsx! {
        AsidePane { id: "pane-history", heading: "THE HISTORY",
            div { class: "mb-4 flex justify-center gap-3",
                button { id: "btn-people", class: if timeline { BUTTON } else { PRIMARY }, onclick: move |_| { let mut t = ui.show_timeline; t.set(false); }, "THE PEOPLE" }
                button { id: "btn-timeline", class: if timeline { PRIMARY } else { BUTTON }, onclick: move |_| { let mut t = ui.show_timeline; t.set(true); }, "THE TIMELINE" }
            }
            if timeline {
                for item in screens::timeline_items() { TextItemView { item } }
            } else {
                for item in screens::people_items() { TextItemView { item, size: 80 } }
            }
        }
    }
}

#[component]
pub fn CreditsPane() -> Element {
    let ui = use_context::<Ui>();
    let has_cuneiform = ui.assets.read().as_ref().is_some_and(|a| a.has_cuneiform);
    rsx! {
        AsidePane { id: "pane-credits", heading: "CREDITS",
            div { id: "heritage-note", class: "mb-6 border border-[#D9A441] p-4",
                div { id: "heritage-title", class: "mb-2 text-center text-[15px] font-bold text-[#D9A441]", "{screens::HERITAGE_TITLE}" }
                p { id: "heritage-first", class: "mb-3 text-sm leading-6", "{screens::HERITAGE_FIRST_PARAGRAPH}" }
                p { id: "heritage-second", class: "text-sm leading-6", "{screens::HERITAGE_SECOND_PARAGRAPH}" }
            }
            for item in screens::credit_items(has_cuneiform) { TextItemView { item } }
        }
    }
}

#[component]
pub fn JournalPane() -> Element {
    let ui = use_context::<Ui>();
    let page = use_context::<Page>();
    let seed = page.game(|g, _| g.driver.seed()).unwrap_or(0);
    let filter = ui.journal_filter.read().clone();
    let entries = ui.journal.read().clone();
    let items: Vec<_> = entries.iter().map(|e| screens::journal_item(e, seed)).filter(|i| filter == "Everything" || i.kind.name() == filter).collect();
    let can_export = !entries.is_empty() && !*ui.exporting.read();
    let export_page = page.clone();
    rsx! {
        div { id: "pane-journal", class: SCRIM,
            div { class: "{PANEL} h-full max-w-[900px] gap-3",
                Corners {}
                div { class: HEADING, "THE FIELD JOURNAL" }
                div { id: "journal-count", class: "text-center text-xs italic text-[#A9A089]", "{screens::journal_count_text(entries.len())}" }
                select { id: "journal-filter", class: "mx-auto border border-[#D9A441] bg-[#16213A] px-2 py-1 text-sm",
                    onchange: move |e| { let mut f = ui.journal_filter; f.set(e.value()); },
                    for o in screens::journal_filter_options() { option { value: "{o}", selected: o == filter, "{o}" } }
                }
                div { id: "journal-items", class: "flex-1 overflow-y-auto pr-3",
                    for item in items { TextItemView { item: item.item, byline: item.byline, size: 96 } }
                }
                div { id: "journal-status", class: "text-center text-xs italic text-[#A9A089]", "{ui.journal_status}" }
                div { class: "flex justify-center gap-3",
                    button { id: "btn-export-pdf", class: PRIMARY, disabled: !can_export, onclick: move |_| export_journal(export_page.clone(), ui), "EXPORT PDF" }
                    button { id: "btn-journal-close", class: BUTTON, onclick: move |_| { let mut j = ui.journal_open; j.set(false); }, "CLOSE" }
                }
            }
        }
    }
}

#[component]
fn OnOff(id: String, header: String, value: bool, on_change: EventHandler<bool>) -> Element {
    rsx! {
        div { class: "flex items-center justify-between gap-4",
            div { class: "text-sm", "{header}" }
            div { class: "flex",
                button { id: "{id}-on", class: if value { PRIMARY } else { BUTTON }, onclick: move |_| on_change.call(true), "ON" }
                button { id: "{id}-off", class: if value { BUTTON } else { PRIMARY }, onclick: move |_| on_change.call(false), "OFF" }
            }
        }
    }
}

#[component]
pub fn SettingsPane() -> Element {
    let ui = use_context::<Ui>();
    let s = ui.settings.read().clone();
    let set = move |f: Box<dyn FnOnce(&mut Settings)>| {
        let mut next = ui.settings.peek().clone();
        f(&mut next);
        ui.store_settings(&crate::page(), next);
    };
    let speed = option_of_speed(s.animation_speed);
    rsx! {
        div { id: "pane-settings", class: SCRIM,
            div { class: "{PANEL} max-w-[560px] gap-4",
                Corners {}
                div { class: HEADING, "SETTINGS" }
                OnOff { id: "set-sound", header: "Card and dice sounds", value: s.sound_enabled, on_change: move |v| set(Box::new(move |s: &mut Settings| s.sound_enabled = v)) }
                OnOff { id: "set-motion", header: "Reduced motion", value: s.reduced_motion, on_change: move |v| set(Box::new(move |s: &mut Settings| s.reduced_motion = v)) }
                OnOff { id: "set-reveal", header: "Show the computer teams' discoveries", value: s.reveal_computer_discoveries, on_change: move |v| set(Box::new(move |s: &mut Settings| s.reveal_computer_discoveries = v)) }
                div { class: "flex items-center justify-between gap-4",
                    div { class: LABEL, "ANIMATION SPEED" }
                    select { id: "set-speed", class: "border border-[#D9A441] bg-[#16213A] px-2 py-1 text-sm",
                        onchange: move |e| { let v = speed_of_option(&e.value()); set(Box::new(move |s: &mut Settings| s.animation_speed = v)); },
                        for o in SPEED_OPTIONS { option { value: o, selected: o == speed, "{o}" } }
                    }
                }
                div { class: "flex flex-col gap-2 border-t border-[#A8761F]/50 pt-3",
                    div { class: LABEL, "YOUR HEADLINES" }
                    OnOff { id: "set-human-close", header: "Close by themselves", value: s.human_headlines_auto_dismiss, on_change: move |v| set(Box::new(move |s: &mut Settings| s.human_headlines_auto_dismiss = v)) }
                    input { id: "set-human-seconds", r#type: "range", min: "{MIN_HEADLINE_SECONDS}", max: "{MAX_HEADLINE_SECONDS}", value: "{s.human_headlines_seconds}", disabled: !s.human_headlines_auto_dismiss,
                        oninput: move |e| { let v = e.value().parse().unwrap_or(30); set(Box::new(move |s: &mut Settings| s.human_headlines_seconds = v)); } }
                    div { id: "set-human-text", class: "text-xs italic text-[#A9A089]", "{headline_text(s.human_headlines_auto_dismiss, s.human_headlines_seconds)}" }
                }
                div { class: "flex flex-col gap-2 border-t border-[#A8761F]/50 pt-3",
                    div { class: LABEL, "COMPUTER TEAMS' HEADLINES" }
                    OnOff { id: "set-computer-close", header: "Close by themselves", value: s.computer_headlines_auto_dismiss, on_change: move |v| set(Box::new(move |s: &mut Settings| s.computer_headlines_auto_dismiss = v)) }
                    input { id: "set-computer-seconds", r#type: "range", min: "{MIN_HEADLINE_SECONDS}", max: "{MAX_HEADLINE_SECONDS}", value: "{s.computer_headlines_seconds}", disabled: !s.computer_headlines_auto_dismiss,
                        oninput: move |e| { let v = e.value().parse().unwrap_or(10); set(Box::new(move |s: &mut Settings| s.computer_headlines_seconds = v)); } }
                    div { id: "set-computer-text", class: "text-xs italic text-[#A9A089]", "{headline_text(s.computer_headlines_auto_dismiss, s.computer_headlines_seconds)}" }
                }
                div { class: "flex justify-center",
                    button { id: "btn-settings-close", class: BUTTON, onclick: move |_| { let mut o = ui.settings_open; o.set(false); }, "CLOSE" }
                }
            }
        }
    }
}

fn gallery_count(ui: Ui) -> usize {
    let category = ui.gallery_category.peek().clone();
    ui.assets.peek().as_ref().map_or(0, |a| a.gallery_of(&category).len())
}

/// The gallery's previous or next page (the pages wrap round).
pub fn page_gallery(ui: Ui, delta: i64) {
    let pages = gallery_count(ui).div_ceil(GALLERY_PAGE_SIZE).max(1) as i64;
    let mut p = ui.gallery_page;
    let now = *p.peek() as i64;
    p.set((((now + delta) % pages + pages) % pages) as usize);
}

/// The large view's previous or next picture of the category, wrapping; the grid's page follows.
pub fn step_large(ui: Ui, delta: i64) {
    let count = gallery_count(ui) as i64;
    let Some(now) = *ui.gallery_large.peek() else { return };
    if count == 0 {
        return;
    }
    let index = ((now as i64 + delta) % count + count) % count;
    let (mut large, mut page) = (ui.gallery_large, ui.gallery_page);
    large.set(Some(index as usize));
    page.set(index as usize / GALLERY_PAGE_SIZE);
}

#[component]
pub fn GalleryPane() -> Element {
    let ui = use_context::<Ui>();
    let assets = ui.assets.read().clone();
    let Some(assets) = assets else { return rsx! {} };
    let category = ui.gallery_category.read().clone();
    let all = assets.gallery_of(&category);
    let pages = all.len().div_ceil(GALLERY_PAGE_SIZE).max(1);
    let page_index = (*ui.gallery_page.read()).min(pages - 1);
    let shown: Vec<(usize, crate::assets::ArtFile)> = all.iter().enumerate().skip(page_index * GALLERY_PAGE_SIZE).take(GALLERY_PAGE_SIZE).map(|(i, a)| (i, (*a).clone())).collect();
    let page_text = format!("Page {} of {} · {} pictures", page_index + 1, pages, all.len());
    let large = (*ui.gallery_large.read()).and_then(|i| all.get(i).map(|a| (i, (*a).clone())));
    let count = all.len();
    rsx! {
        div { id: "pane-gallery", class: SCRIM,
            div { class: "{PANEL} h-full max-w-[1200px] gap-3",
                Corners {}
                div { class: HEADING, "THE GALLERY" }
                div { class: "flex items-center justify-center gap-3",
                    div { class: LABEL, "CATEGORY" }
                    select { id: "gallery-category", class: "border border-[#D9A441] bg-[#16213A] px-2 py-1 text-sm",
                        onchange: move |e| { let (mut c, mut p) = (ui.gallery_category, ui.gallery_page); c.set(e.value()); p.set(0); },
                        for c in std::iter::once("everything").chain(CATEGORIES) { option { value: c, selected: c == category, "{c}" } }
                    }
                    div { id: "gallery-page-text", class: "text-xs italic text-[#A9A089]", "{page_text}" }
                }
                div { id: "gallery-grid", class: "grid flex-1 grid-cols-8 content-start gap-2 overflow-y-auto",
                    for (i, art) in shown {
                        button { id: "gallery-item-{i}", class: "flex flex-col items-center gap-1 border border-[#A8761F]/50 bg-[#EDE6D6]/10 p-1 hover:border-[#D9A441]",
                            onclick: move |_| { let mut l = ui.gallery_large; l.set(Some(i)); },
                            img { class: "h-[110px] w-[110px] object-contain", src: "{crate::files::game_url(&art.file)}", alt: "{art.title}" }
                            div { class: "line-clamp-2 text-center text-[11px] leading-4", "{art.title}" }
                        }
                    }
                }
                div { class: "flex justify-center gap-3",
                    button { id: "btn-gallery-previous", class: BUTTON, onclick: move |_| page_gallery(ui, -1), "PREVIOUS" }
                    button { id: "btn-gallery-next", class: BUTTON, onclick: move |_| page_gallery(ui, 1), "NEXT" }
                    button { id: "btn-gallery-close", class: BUTTON, onclick: move |_| { let (mut g, mut l) = (ui.gallery_open, ui.gallery_large); l.set(None); g.set(false); }, "CLOSE" }
                }
                if let Some((index, art)) = large {
                    div { id: "gallery-large", class: "absolute inset-0 flex gap-6 bg-[#0C1426] p-6",
                        div { class: "flex flex-1 items-center justify-center border border-[#D9A441] bg-[#EDE6D6]/10 p-2",
                            img { id: "gallery-large-image", class: "max-h-full max-w-full object-contain", src: "{crate::files::game_url(&art.file)}", alt: "{art.title}" }
                        }
                        div { class: "flex w-[340px] flex-col gap-2 overflow-y-auto",
                            div { id: "gallery-large-title", class: "text-lg font-bold text-[#D9A441]", "{art.title}" }
                            div { id: "gallery-large-key", class: "text-xs text-[#A9A089]", "{art.key} · {art.category}" }
                            div { id: "gallery-large-subject", class: "text-sm leading-6", "{art.subject}" }
                            div { class: LABEL, "SOURCES" }
                            div { id: "gallery-large-sources", class: "text-xs leading-5", "{art.sources}" }
                            div { class: LABEL, "LICENSE" }
                            div { id: "gallery-license", class: "text-xs leading-5", "{screens::ART_LICENSE_TEXT}" }
                            div { id: "gallery-large-position", class: "mt-auto text-xs italic text-[#A9A089]", "Picture {index + 1} of {count}" }
                            div { class: "flex gap-2",
                                button { id: "btn-large-previous", class: BUTTON, onclick: move |_| step_large(ui, -1), "PREVIOUS" }
                                button { id: "btn-large-next", class: BUTTON, onclick: move |_| step_large(ui, 1), "NEXT" }
                            }
                            button { id: "btn-large-back", class: BUTTON, onclick: move |_| { let mut l = ui.gallery_large; l.set(None); }, "BACK TO THE GALLERY" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn InspectorPane() -> Element {
    let ui = use_context::<Ui>();
    let page = use_context::<Page>();
    let Some(state) = ui.inspector.read().clone() else { return rsx! {} };
    let v = state.view.clone();
    let photo = art_url(ui, &v.art_key);
    let close_page = page.clone();
    let keep_page = page.clone();
    let show_bar = state.counting && v.auto_close_seconds >= 3.0;
    let percent = if v.auto_close_seconds > 0.0 { 100.0 * state.left / v.auto_close_seconds } else { 0.0 };
    let countdown = screens::countdown_text(state.left);
    let facts: Vec<(String, String)> = v.shown_facts().iter().map(|f| (f.label.clone(), f.value.clone())).collect();
    let cuneiform = v.cuneiform_line();
    let quote = v.quote_line();
    let news_box = "border-[1.4px] border-[#1E1A17]";
    let box_heading = "bg-[#16213A] px-1 py-0.5 text-[10px] font-bold tracking-[0.16em] text-[#EDE6D6]";
    rsx! {
        div { id: "pane-inspector", class: SCRIM,
            div { id: "newspaper", "data-kind": "{kind_name(v.kind)}", class: "flex max-h-[760px] w-full max-w-[1080px] flex-col gap-1.5 border-[2.5px] border-[#1E1A17] bg-[#EDE6D6] px-6 pb-3.5 pt-4 font-serif text-[#1E1A17]",
                onmouseenter: move |_| { let mut p = ui.pointer_over_inspector; p.set(true); },
                onmouseleave: move |_| { let mut p = ui.pointer_over_inspector; p.set(false); },
                div { class: "relative flex flex-col gap-1",
                    if v.shows_masthead() {
                        if let Some(url) = chrome(ui, "deco-masthead-warka-herald") { img { id: "masthead", class: "mx-auto h-[54px]", src: "{url}", alt: "The Warka Herald" } }
                    } else if let Some(url) = chrome(ui, "deco-wordmark-learned-society") {
                        img { id: "learned-society", class: "mx-auto h-[54px]", src: "{url}", alt: "The Learned Society" }
                    }
                    div { class: "h-0.5 bg-[#1E1A17]" }
                    div { class: "flex justify-between text-[10px] font-bold tracking-[0.14em]",
                        span { id: "inspector-edition", class: "text-[#B8322A]", "{v.edition_line()}" }
                        span { id: "inspector-dateline", "{v.dateline}" }
                    }
                    div { class: "h-[0.8px] bg-[#1E1A17]" }
                    div { id: "inspector-headline", class: "mx-20 mt-1 text-center text-3xl font-bold leading-tight", "{v.headline}" }
                    div { id: "inspector-subhead", class: "text-center text-sm italic", "{v.sub_head}" }
                    if v.shows_extra() {
                        if let Some(url) = chrome(ui, "deco-extra-badge") { img { id: "extra-badge", class: "absolute right-0 top-0 h-[92px] w-[92px]", src: "{url}", alt: "EXTRA!" } }
                    }
                }
                div { class: "flex justify-between text-xs italic",
                    span { id: "inspector-byline", "{v.byline}" }
                    span { id: "inspector-kind", "{v.kind_label}" }
                }
                div { class: "flex min-h-0 flex-1 gap-4.5",
                    div { class: "flex w-[290px] shrink-0 flex-col gap-1.5",
                        div { class: "h-[300px] border-[3px] border-[#1E1A17] bg-[#E2D8C1] p-1.5",
                            div { class: "h-full border-[0.6px] border-[#1E1A17] p-1",
                                if let Some(url) = photo { img { id: "inspector-photo", class: "h-full w-full object-contain", src: "{url}", alt: "{v.caption}" } }
                            }
                        }
                        div { id: "inspector-caption", class: "text-center text-xs italic", "{v.caption}" }
                        div { id: "inspector-title", class: "text-center text-sm font-bold", "{v.title}" }
                        div { class: "text-center text-xs italic", "{v.period}" }
                        if !cuneiform.is_empty() { div { id: "inspector-cuneiform", class: "text-center text-xs text-[#A8761F]", "{cuneiform}" } }
                    }
                    div { class: "grid min-h-0 flex-1 grid-cols-2 gap-4 overflow-y-auto pr-2.5",
                        div { id: "inspector-column-one", class: "whitespace-pre-line text-[13px] leading-5", "{v.card_text}" }
                        div { class: "flex flex-col gap-2.5",
                            div { id: "inspector-column-two", class: "whitespace-pre-line text-[13px] leading-5", "{v.long_text}" }
                            if !quote.is_empty() { div { id: "inspector-quote", class: "text-xs italic", "{quote}" } }
                        }
                    }
                    div { class: "flex w-[250px] shrink-0 flex-col gap-2.5 overflow-y-auto pr-2",
                        if v.shows_notice() {
                            if let Some(url) = chrome(ui, "deco-wordmark-notice") { img { class: "mx-auto h-[46px]", src: "{url}", alt: "" } }
                        }
                        if v.shows_record() {
                            div { id: "where-now", class: news_box,
                                div { class: box_heading, "WHERE IT IS NOW" }
                                div { class: "mx-2 my-1.5 text-[11.5px] leading-4", "{v.where_now}" }
                            }
                        }
                        div { id: "the-record", class: news_box,
                            div { class: box_heading, "THE RECORD" }
                            div { class: "mx-2 my-1.5 flex flex-col gap-1",
                                for (label, value) in facts {
                                    div { class: "text-[11px] leading-4", span { class: "font-bold", "{label}: " } "{value}" }
                                }
                            }
                            div { class: "mx-2 text-[9.5px] font-bold tracking-[0.12em]", "SOURCES" }
                            div { id: "inspector-sources", class: "mx-2 mb-2 mt-0.5 text-[9.5px] italic leading-4", "{v.sources}" }
                        }
                    }
                }
                div { class: "flex items-center gap-4",
                    div { class: "flex-1",
                        if show_bar {
                            div { id: "inspector-countdown", class: "flex w-[240px] flex-col gap-0.5",
                                div { class: "h-1.5 bg-black/20", div { id: "inspector-countdown-bar", class: "h-full bg-[#1E1A17]", width: "{percent}%" } }
                                div { id: "inspector-countdown-text", class: "text-[10px] italic", "{countdown}" }
                            }
                        }
                    }
                    if state.counting {
                        button { id: "btn-keep-reading", class: "border border-[#1E1A17] px-3 py-1 text-[11px] font-bold tracking-[0.12em]",
                            onclick: move |_| {
                                let mut i = ui.inspector;
                                if let Some(s) = i.write().as_mut() { s.counting = false; }
                                keep_page.game(|g, _| g.driver.notify_inspector_kept());
                            }, "KEEP READING" }
                    }
                    div { class: "flex flex-1 justify-end",
                        button { id: "btn-inspector-close", class: "border border-[#1E1A17] px-3 py-1 text-[11px] font-bold tracking-[0.12em]", onclick: move |_| ui.close_inspector(&close_page), "CLOSE" }
                    }
                }
            }
        }
    }
}

/// The kind's name (for the self-test's reading of the page).
pub fn kind_name(kind: CardKind) -> &'static str {
    match kind {
        CardKind::Discovery => "Discovery",
        CardKind::Season => "Season",
        CardKind::Tablet => "Tablet",
        CardKind::Favor => "Favor",
        CardKind::Specialist => "Specialist",
        CardKind::Person => "Person",
    }
}

