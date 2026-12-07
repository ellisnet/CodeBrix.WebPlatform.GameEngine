# CodeBrix.WebPlatform.GameEngine Blueprints: Pages and panes around a game

These recipes treat the game samples as web applications: what the page is,
how the frontend starts, and the Dioxus components that sit around and over a
game canvas. A game page is a dark, full-window, non-scrolling index.html with
one mount point and a title from Dioxus.toml; `main` keeps the start-up query
string before anything can rewrite the address, installs a log sink and
configures the platform; a tour of many small games routes each page inside
one layout. Over the canvas, panes are ordinary components: their state is one
`Copy` struct of signals provided as context, settings are stored and handed
to the game in one call, live read-outs follow the running game, Escape closes
the topmost pane, a timed inspector waits for the pointer to leave, a filtered
list, a paged gallery and a setup form edit through small helpers, and page
buttons act on the engine. The panes share a few Tailwind class constants with
exact colours as arbitrary values. The last section is the thin layer of
browser calls the samples make from Rust: waiting for a frame or a timer,
console lines and the page title, links the browser may refuse, fullscreen,
pointer lock, the cursor and the wake lock.

Reach for this file when you are putting a game inside a real page - with
menus, settings, a journal or a gallery drawn as HTML rather than on the
canvas - or when you need one of the small browser services a game page
relies on.

This file is one of the CodeBrix.WebPlatform.GameEngine blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Give a full-window game page a dark, non-scrolling index.html](#give-a-full-window-game-page-a-dark-non-scrolling-indexhtml)
- [Give the page one mount point and let Dioxus.toml fill its title](#give-the-page-one-mount-point-and-let-dioxustoml-fill-its-title)
- [Start a game frontend with one stylesheet, one icon and one page](#start-a-game-frontend-with-one-stylesheet-one-icon-and-one-page)
- [Start a game application: keep the query string, install the log sink, provide shared state](#start-a-game-application-keep-the-query-string-install-the-log-sink-provide-shared-state)
- [Keep the start-up query string and read switches from it](#keep-the-start-up-query-string-and-read-switches-from-it)
- [Route each feature group to a page inside one layout](#route-each-feature-group-to-a-page-inside-one-layout)
- [Keep the panes' state in one Copy struct of signals](#keep-the-panes-state-in-one-copy-struct-of-signals)
- [Store settings from a pane and hand them to the game in one call](#store-settings-from-a-pane-and-hand-them-to-the-game-in-one-call)
- [Show live read-outs of a running game on the page](#show-live-read-outs-of-a-running-game-on-the-page)
- [Act on the engine from page buttons](#act-on-the-engine-from-page-buttons)
- [Close the topmost pane with Escape](#close-the-topmost-pane-with-escape)
- [Open a timed inspector over the game that waits for the pointer to leave](#open-a-timed-inspector-over-the-game-that-waits-for-the-pointer-to-leave)
- [Show a filtered list in a pane over the game](#show-a-filtered-list-in-a-pane-over-the-game)
- [Page a grid with wrap-around and a large view, from buttons and keys](#page-a-grid-with-wrap-around-and-a-large-view-from-buttons-and-keys)
- [Edit a cloned form model through one helper](#edit-a-cloned-form-model-through-one-helper)
- [Crop an SVG picture to its drawn part and show it in a pane as a blob address](#crop-an-svg-picture-to-its-drawn-part-and-show-it-in-a-pane-as-a-blob-address)
- [Style every pane from a few Tailwind class constants](#style-every-pane-from-a-few-tailwind-class-constants)
- [Use exact brand colours with arbitrary values](#use-exact-brand-colours-with-arbitrary-values)
- [Wait for the next animation frame or a timer from async Rust](#wait-for-the-next-animation-frame-or-a-timer-from-async-rust)
- [Set the page title and write console lines from Rust](#set-the-page-title-and-write-console-lines-from-rust)
- [Open links from overlay hit regions and show a message when the browser refuses](#open-links-from-overlay-hit-regions-and-show-a-message-when-the-browser-refuses)
- [Open an external link and hear when the browser refuses it](#open-an-external-link-and-hear-when-the-browser-refuses-it)
- [Go fullscreen, lock the pointer, hide the cursor and keep the screen awake from a key](#go-fullscreen-lock-the-pointer-hide-the-cursor-and-keep-the-screen-awake-from-a-key)

## Related blueprints

- [BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md) - the backend, the build program and the files these pages load
- [BLUEPRINTS-GameHostingAndLoop.md](BLUEPRINTS-GameHostingAndLoop.md) - the game host behind the canvas, and calling into the running game from a pane
- [BLUEPRINTS-InputAndControls.md](BLUEPRINTS-InputAndControls.md) - the input the canvas takes while the panes take theirs
- [BLUEPRINTS-SavesSettingsAndAssets.md](BLUEPRINTS-SavesSettingsAndAssets.md) - the settings and local storage the settings pane writes through
- [BLUEPRINTS-BackendGeneratedDocuments.md](BLUEPRINTS-BackendGeneratedDocuments.md) - the PDF the journal pane exports
- [BLUEPRINTS-TestingGames-InPageSelfTests.md](BLUEPRINTS-TestingGames-InPageSelfTests.md) - the self-tests the start-up query string switches on
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - what the game samples do not show of pages around a game

---

## The page and the frontend's start

### Give a full-window game page a dark, non-scrolling index.html

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/index.html (the same page in the game's own ground colour, `bg-[#16213A]`, with `font-serif`)

**When you want this.** A game canvas fills the window. The page must never
scroll, must already be the game's ground colour (black here) behind the
letterbox bars before the WebAssembly has loaded, and must use the dark colour
scheme for any browser-drawn controls.

**The shape.** `index.html` is the `dx` template: `{app_title}` is filled from
`Dioxus.toml`, the `html` and `body` elements carry Tailwind classes, and
`#main` is where Dioxus mounts. The icon link uses the fixed, unhashed path the
application also declares as an asset.

**Code.**

```html
<!-- From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/index.html -->
<!DOCTYPE html>
<html lang="en" class="scheme-dark bg-black">
    <head>
        <title>{app_title}</title>
        <meta content="text/html;charset=utf-8" http-equiv="Content-Type">
        <meta name="viewport" content="width=device-width, initial-scale=1">
        <meta charset="UTF-8">
        <link rel="icon" type="image/x-icon" href="/assets/favicon.ico">
    </head>
    <body class="m-0 h-dvh overflow-hidden bg-black font-sans text-slate-200 antialiased">
        <div id="main"></div>
    </body>
</html>
```

```toml
# From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/Dioxus.toml
# Settings for `dx` (the Dioxus build tool). Only the page title is set here (it fills `{app_title}` in index.html).
[application]
name = "brixinvaders"

[web.app]
title = "BrixInvaders"
```

```css
/* From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/tailwind.css */
@import "tailwindcss";
@source "./src/**/*.rs";
```

**Watch for.**
- `h-dvh overflow-hidden` on the body, and `h-dvh w-screen overflow-hidden` on
  the page's outer `div`, keep the canvas at the window's size with no scroll
  bars; the engine does the letterboxing inside the canvas. GoddessTempleDiscovery,
  whose panes cover the canvas, puts `fixed inset-0 overflow-hidden` on its
  root element instead, which also keeps the page still on mobile browsers
  whose toolbars change the viewport height.
- `scheme-dark` asks the browser to draw its own controls (selects, range
  inputs, scrollbars in panes) in the dark scheme.
- Only the frontend's own `src` is sourced: the game crate draws with the
  engine, not with markup, so it holds no Tailwind classes.

**See also.** "Give the page one mount point and let Dioxus.toml fill its
title" for a light page that scrolls, and the root component's asset links.

### Give the page one mount point and let Dioxus.toml fill its title

**Also seen in.** every CodeBrix.WebPlatform sample's frontend

**When you want this.** The frontend's `index.html` stays a shell: a title placeholder, the
viewport, the icon at a fixed path and the element Dioxus mounts into. Styling comes from
the platform's Tailwind build.

**Code.**

```toml
# From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/Dioxus.toml
# Settings for `dx` (the Dioxus build tool). Only the page title is set here (it fills `{app_title}` in index.html).
[application]
name = "cardsanddicedemo"

[web.app]
title = "CardsAndDiceDemo"
```

```html
<!-- From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/index.html -->
<!DOCTYPE html>
<html lang="en" class="scheme-light bg-white">
    <head>
        <title>{app_title}</title>
        <meta content="text/html;charset=utf-8" http-equiv="Content-Type">
        <meta name="viewport" content="width=device-width, initial-scale=1">
        <meta charset="UTF-8">
        <link rel="icon" type="image/x-icon" href="/assets/favicon.ico">
    </head>
    <body class="min-h-dvh bg-white font-sans text-slate-900 antialiased">
        <div id="main"></div>
    </body>
</html>
```

```css
/* From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/tailwind.css */
@import "tailwindcss";
@source "./src/**/*.rs";
```

The root component then links the generated stylesheet and the icon as Dioxus assets; the
icon is served without a hash suffix so the fixed path in `index.html` matches:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/main.rs
/// The stylesheet the platform generates with Tailwind (build output, in assets/generated/).
const TAILWIND_CSS: Asset = asset!("/assets/generated/tailwind.css");
/// The site icon. Served without a hash suffix, at the fixed path `index.html` also links.
const FAVICON: Asset = asset!("/assets/favicon.ico", AssetOptions::builder().with_hash_suffix(false));
```

**Watch for.** `assets/generated/tailwind.css` is build output (its folder's `.gitignore`
ignores everything); never edit or commit it.

### Start a game frontend with one stylesheet, one icon and one page

**Also seen in.** `CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/main.rs` and `CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/main.rs` (the same stylesheet, icon and set-up call, with a log sink installed in `main`)

**When you want this.** The whole frontend is a game: no routes, no menus in
markup, one page whose purpose is the canvas. You still want the platform's
REST client configured (the game's files come through the generated client),
the generated Tailwind stylesheet and a site icon.

**The shape.** `main` keeps the start-up query string (the self-test reads it
later) and launches one root component. The root component makes the
platform's one set-up call on its first render with `use_hook`, adds the
stylesheet and the icon through Dioxus's `document` components, and renders the
single game page. There is no router.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/main.rs
/// The stylesheet the platform generates with Tailwind (build output, in assets/generated/).
const TAILWIND_CSS: Asset = asset!("/assets/generated/tailwind.css");
/// The site icon (the CodeBrix icon as an .ico file). Served without a hash suffix, at the fixed path `index.html`
/// also links, so the browser finds it before the application has started.
const FAVICON: Asset = asset!("/assets/favicon.ico", AssetOptions::builder().with_hash_suffix(false));

fn main() {
    web::keep_start_query();
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    // The platform's REST client, set up for this backend, on the first render.
    use_hook(generated::configure_platform);
    rsx! {
        document::Stylesheet { href: TAILWIND_CSS }
        document::Link { rel: "icon", r#type: "image/x-icon", href: FAVICON }
        game_page::GamePage {}
    }
}
```

`generated::configure_platform` lives in `src/generated/mod.rs`, which the
BackendMapper writes; the sample never edits it.

**Watch for.**
- The icon asset is declared without a hash suffix so that the fixed path in
  `index.html` (`/assets/favicon.ico`) finds it before the WebAssembly has
  started.
- `src/generated/`, `assets/generated/`, `.cargo/` and `platform/` are build
  output; on a fresh clone the frontend does not compile until the build
  program's `generate` command has written them (MAINTAINER-README, BUILDING
  AND RUNNING THE SAMPLE).

**See also.** "Start a game application: keep the query string, install the
log sink, provide shared state" (the same start with a router);
"Keep the start-up query string and read switches from it"; "Host a game in a
page with GameHost and GameCanvas inside a WebGPU boundary" in
BLUEPRINTS-GameHostingAndLoop.md.

### Start a game application: keep the query string, install the log sink, provide shared state

**Also seen in.** `CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/main.rs` and `CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/main.rs` (the same `main`: keep the query, install the log sink, launch)

**When you want this.** A Dioxus frontend that hosts several games: the generated REST client set
up once, one piece of shared application state in context, the stylesheet and favicon, the
router - and two things that must happen before the router starts: remembering the address's
query string, and routing the engine's log through the application's own sink.

**The shape.** `main` calls `web::keep_start_query()` (the router rewrites the address to its
route and drops the query), installs the log sink, and launches `App`. `App` runs the
generated `configure_platform` on its first render, makes the shared `Demo` once with
`use_hook`, provides it with `use_context_provider`, and renders the router.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/main.rs
/// The stylesheet the platform generates with Tailwind (build output, in assets/generated/).
const TAILWIND_CSS: Asset = asset!("/assets/generated/tailwind.css");
/// The site icon (the CodeBrix icon as an .ico file). Served without a hash suffix, at the fixed path `index.html`
/// also links, so the browser finds it before the application has started.
const FAVICON: Asset = asset!("/assets/favicon.ico", AssetOptions::builder().with_hash_suffix(false));

fn main() {
    web::keep_start_query();
    demo::install_log();
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    // The platform's REST client, set up for this backend, on the first render.
    use_hook(generated::configure_platform);
    let demo = use_hook(Demo::new);
    use_context_provider(|| demo.clone());
    rsx! {
        document::Stylesheet { href: TAILWIND_CSS }
        document::Link { rel: "icon", r#type: "image/x-icon", href: FAVICON }
        Router::<Route> {}
    }
}
```

**Watch for.**
- `with_hash_suffix(false)` keeps the favicon at the fixed path `index.html` links, so the
  browser finds it before the application has started.
- `web::keep_start_query` must run before the router: it keeps `location.search` in a
  `thread_local` `OnceCell` that the self-test switches are read from later.
- The platform's browser module offers the same service (`capture_opened_query`,
  `opened_query_value`, and `set_title` for the page title); the game samples keep their own
  small equivalents in `web.rs`.
- `generated/` and `assets/generated/` are build output; a fresh clone does not compile until
  the build program's `generate` command has written them.

**See also.** "Keep the start-up query string and read switches from it"; "Route
each feature group to a page inside one layout"; "Tee the engine's log to the
console and a buffer the walkthrough checks" in
BLUEPRINTS-TestingGames-InPageSelfTests.md; "Keep one audio engine for the whole
application and hand it to every game host" in BLUEPRINTS-GameSoundAndMusic.md.

## Routes and the address

### Keep the start-up query string and read switches from it

**Also seen in.** the same three functions in
`samples/GameEngineDemo/frontend/src/web.rs`,
`samples/GoddessTempleDiscovery/frontend/src/web.rs` and
`samples/CardsAndDiceDemo/frontend/src/web.rs`

**When you want this.** A page needs a switch or two from its address (here
`?selftest` and the self-test's second-phase numbers), and you want the values
as they were when the application started, whatever happens to the address
later. In a frontend with a router this is a must: the router rewrites the
address to its route, which drops the query string, so the query has to be
kept before the router starts.

**The shape.** A thread-local `OnceCell` holds `location.search` from the
first call; `main` calls `keep_start_query()` first thing, before launching.
`query_value` splits the kept string by `&` and `=`; `query_flag` is "present
at all".

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/web.rs
thread_local! {
    static START_QUERY: std::cell::OnceCell<String> = const { std::cell::OnceCell::new() };
}

/// Keeps the page's query string as it was when the application started (call it first thing in main).
pub fn keep_start_query() {
    START_QUERY.with(|q| {
        q.get_or_init(|| window().location().search().unwrap_or_default());
    });
}

/// The value of `name` in the page's query string at start-up ("" for a name given without a value); None when it
/// is absent.
pub fn query_value(name: &str) -> Option<String> {
    keep_start_query();
    let search = START_QUERY.with(|q| q.get().cloned().unwrap_or_default());
    search.trim_start_matches('?').split('&').find_map(|pair| {
        let mut parts = pair.splitn(2, '=');
        (parts.next() == Some(name)).then(|| parts.next().unwrap_or("").to_string())
    })
}

/// True when the query string names `name`.
pub fn query_flag(name: &str) -> bool {
    query_value(name).is_some()
}
```

The self-test turns those into a typed mode, read once with `use_hook`:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/selftest/mod.rs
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
```

In CardsAndDiceDemo, which has a router, the root component shows the
walkthrough only when the switch is there:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/main.rs
            if selftest {
                selftest::Walkthrough {}
            }
```

**Watch for.**
- The values are not percent-decoded; this is enough for flags and numbers,
  not for free text.
- `web-sys`'s `Location` feature is needed for `location().search()`.
- The platform's browser module offers the same, decoded:
  `capture_opened_query()` (call it first in `main`, before
  `dioxus::launch`), then `opened_query()` and `opened_query_value(name)`.

### Route each feature group to a page inside one layout

**Also seen in.** CodeBrix.WebPlatform/samples/WorkSite/frontend/src/routes.rs

**When you want this.** A tour or an application with many flat pages under one navigation bar.

**The shape.** One `Routable` enum with a `#[layout(SiteLayout)]` over every route; the layout
builds its navigation from a `(Route, label)` list and marks the current entry with
`active_class`; the page appears in `Outlet::<Route>`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/routes.rs
/// The pages.
#[derive(Clone, Debug, PartialEq, Routable)]
#[rustfmt::skip]
pub enum Route {
    #[layout(SiteLayout)]
        #[route("/")]
        Start {},
        #[route("/loop")]
        LoopTime {},
        #[route("/drawing")]
        DrawingPage {},
        #[route("/input")]
        InputPage {},
        #[route("/gamepad")]
        GamepadPage {},
        #[route("/sound")]
        AudioPage {},
        #[route("/scenes")]
        ScenesPage {},
        #[route("/effects")]
        EffectsPage {},
        #[route("/particles")]
        ParticlePage {},
        #[route("/pixels")]
        PixelFramesPage {},
        #[route("/save")]
        SaveRestorePage {},
        #[route("/page")]
        PageServicesPage {},
        #[route("/platformer")]
        PlatformerPage {},
        #[route("/slider")]
        SliderPage {},
        #[route("/coordinates")]
        CoordinatesPage {},
        #[route("/self-test")]
        SelfTest {},
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/layout.rs
/// The navigation entries: route and label.
fn entries() -> Vec<(Route, &'static str)> {
    vec![(Route::Start {}, "Start"), (Route::LoopTime {}, "Loop"), (Route::DrawingPage {}, "Drawing"), (Route::InputPage {}, "Input"), (Route::GamepadPage {}, "Gamepad"), (Route::AudioPage {}, "Sound"), (Route::ScenesPage {}, "Scenes"), (Route::EffectsPage {}, "Effects"), (Route::PlatformerPage {}, "Maps (game: platformer)"), (Route::PixelFramesPage {}, "Mode B"), (Route::PageServicesPage {}, "Page"), (Route::SaveRestorePage {}, "Save"), (Route::SliderPage {}, "Game: slider"), (Route::CoordinatesPage {}, "Game: coordinates"), (Route::ParticlePage {}, "Game: particles"), (Route::SelfTest {}, "Self-test")]
}

/// The layout around every page.
#[component]
pub fn SiteLayout() -> Element {
    rsx! {
        div { class: "min-h-dvh",
            header { class: "border-b border-slate-200 bg-slate-50",
                nav { class: "mx-auto flex max-w-6xl flex-wrap gap-x-4 gap-y-1 px-4 py-3 text-sm",
                    span { class: "font-semibold text-indigo-700", "GameEngineDemo" }
                    for (route, label) in entries() {
                        Link { to: route, class: "text-slate-700 hover:text-indigo-700", active_class: "font-semibold text-indigo-700", "{label}" }
                    }
                }
            }
            main { class: "mx-auto max-w-6xl px-4 py-6", Outlet::<Route> {} }
        }
    }
}
```

**Watch for.** Each page makes its own game host; leaving the route drops the page and with it the
host.

**See also.** "Give each page its own game host and stop its sound when the
page is left" in BLUEPRINTS-GameHostingAndLoop.md.

## Page state and signals

### Keep the panes' state in one Copy struct of signals

**When you want this.** Many panes read and write shared UI state (which
pane shows, which overlays are open, the inspector, the journal entries, the
settings, the loading progress) and you want to pass it around without
cloning or prop drilling.

**The shape.** `Ui` is a `#[derive(Clone, Copy)]` struct whose fields are all
`Signal`s; signals are `Copy`, so the struct is too. The root makes each signal
with `use_signal` and provides the struct as context; panes take it with
`use_context::<Ui>()` and move it into any number of handlers. Small methods on
`Ui` hold the navigation rules: `show_aside` remembers where How to Play,
History and Credits were opened from, and `panes_open` says whether anything
covers the table.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/main.rs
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
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/main.rs
    let ui = Ui {
        pane: use_signal(|| Pane::Loading),
        return_pane: use_signal(|| Pane::Title),
        journal_open: use_signal(|| false),
```

**Watch for.**
- Inside methods, read with `peek()` when the value only decides what to do
  (no subscription), and with `read()` in a component body where a change must
  re-render.
- A `Signal` field of a `Copy` struct must be rebound `let mut s = ui.x;`
  before `set`, as every method here does.

### Store settings from a pane and hand them to the game in one call

**When you want this.** A settings pane changes one value at a time; each
change must be saved, applied to the running game and shown, without three
copies of the same code in every control.

**The shape.** `Ui::store_settings` saves to local storage, applies to the
game through `Page::game` (a thin wrapper over the host's `with_game`), and
writes the signal. The pane makes one `set`
closure that clones the current settings, applies a boxed edit, and calls it;
each control passes a small closure. A reusable `OnOff` component takes an
`EventHandler<bool>`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/main.rs
    /// Stores the settings and hands them to the game.
    pub fn store_settings(self, page: &Page, settings: Settings) {
        let mut store = LocalStorage;
        let _ = settings.save(&mut store);
        page.game(|g, _| g.apply_settings(&settings));
        let mut s = self.settings;
        s.set(settings);
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/panes.rs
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
```

**Watch for.** `crate::page()` (the thread-local) is used here because the
`set` closure is built in a component that did not take the `Page` from
context; either works.

**See also.** "Keep the panes' state in one Copy struct of signals";
"Keep settings and high scores in local storage behind the game crate's
storage seam" in BLUEPRINTS-SavesSettingsAndAssets.md.

### Show live read-outs of a running game on the page

**When you want this.** Numbers under the canvas (state, counters, positions, render statistics)
that follow the game while it runs, without the game knowing about the page.

**The shape.** `use_ticker(ms)` re-renders the component every so often (a signal bumped by a
loop over `sleep_ms`). Each render reads through `host.with_game(|g: &mut G, e| ..)`,
`host.with_engine(..)` or `host.stats()` and formats a line. The read-outs carry ids (for the
self-test and for tests in general).

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/demo.rs
/// Re-renders the calling component about every `ms` milliseconds (for read-outs of a running game).
pub fn use_ticker(ms: f64) -> u64 {
    let mut tick = use_signal(|| 0u64);
    use_future(move || async move {
        loop {
            crate::web::sleep_ms(ms).await;
            tick += 1;
        }
    });
    tick()
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/pages/start.rs
    let _ = use_ticker(250.0);
    let stats = host.stats();
    let game = host.with_game(|g: &mut FirstRun, e| (g.ship_x, g.sounds_played, e.managers.music.is_playing(), e.time())).unwrap_or_default();
    rsx! {
        PageHead { title: "Start: the first run",
            p { "The smallest whole game on the engine. It opens on its own \"Continue\" splash: the click (or tap) on the button is the START ACTION, which starts the sound and the gamepads in the same moment. Then a ship from Kenney's texture atlas flies over the playfield (arrows, A / D or a pad's left stick steer it), Space (or a pad's A) plays a sound, and music streams from the backend." }
        }
        GameCanvas { host: host.clone(), class: GAME_BOX, canvas_class: GAME_CANVAS, label: "The first-run game: click Continue to begin", unavailable_class: UNAVAILABLE }
        p { id: "start-loaded", class: "mt-3 {READOUT}", "{loaded}" }
        p { id: "start-stats", class: READOUT,
            "frames {stats.frames}, started by {stats.started_by:?}, audio started in the event: {stats.audio_started_in_event}, input events {stats.input_events}, last frame: {stats.last_render.passes} passes, {stats.last_render.batches} batches, {stats.last_render.items} items"
        }
        p { id: "start-game", class: READOUT, "ship x {game.0:.1}, sounds played {game.1}, music playing {game.2}, engine time {game.3:.2} s" }
    }
```

**Watch for.** `host.stats()` never waits and may be called from anywhere; `with_game` /
`with_engine` answer `None` while the host is busy, so every read-out ends in
`.unwrap_or_default()` or a fallback tuple. Never call them from inside a
`Game` callback: the game has `&mut Engine` there (AGENT-README).

**See also.** "Act on the engine from page buttons" for the other direction,
from the page into the running game.

### Act on the engine from page buttons

**When you want this.** Dioxus buttons beside the canvas that pause the game, change a setting,
play music or run an effect.

**The shape.** Each button's `onclick` clones the host and calls `with_engine` or `with_game`.
The Sound page makes a small `Callback` factory from a plain `fn(&mut Engine)`, and an `Act`
component that takes the label, a quiet flag and the callback; the actions themselves live
in the game module (`act::play_a`, `act::duck`, ..) so the self-test calls the same code.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/pages/audio_mix.rs
/// A button that acts on the engine.
#[component]
fn Act(label: String, quiet: bool, act: Callback<(), ()>) -> Element {
    rsx! { button { class: if quiet { BUTTON_QUIET } else { BUTTON }, onclick: move |_| act.call(()), "{label}" } }
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/pages/audio_mix.rs
    let on = |f: fn(&mut Engine)| {
        let host = host.clone();
        Callback::new(move |_| {
            host.with_engine(f);
        })
    };
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/pages/audio_mix.rs
        Row {
            Act { label: "Play A", quiet: false, act: on(|e| { act::play_a(e); }) }
            Act { label: "Cross-fade to B", quiet: false, act: on(|e| { act::crossfade_b(e, 2.0, MusicTransitionQuantize::Immediate); }) }
            Act { label: "... on the next bar", quiet: true, act: on(|e| { act::crossfade_b(e, 1.0, MusicTransitionQuantize::Bar); }) }
            Act { label: "Duck", quiet: true, act: on(act::duck) }
            Act { label: "Stinger", quiet: true, act: on(|e| { act::stinger(e); }) }
            Act { label: "Stems", quiet: false, act: on(|e| { act::stems_play(e); }) }
            Act { label: "Second stem in", quiet: true, act: on(|e| { act::stem_fade(e, 1.0); }) }
            Act { label: "Second stem out", quiet: true, act: on(|e| { act::stem_fade(e, 0.0); }) }
            Act { label: "Playlist", quiet: false, act: on(|e| { act::playlist_play(e); }) }
            Act { label: "Next", quiet: true, act: on(|e| { e.managers.music.next(0.5); }) }
            Act { label: "Stop music", quiet: true, act: on(|e| { act::stop(e); }) }
        }
```

A button that edits the engine's configuration in place:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/pages/drawing.rs
        Row {
            button { class: BUTTON_QUIET, onclick: move |_| { f.with_engine(|e| { let mut c = e.config().clone(); c.scaling_filter = if c.scaling_filter == RenderScalingFilter::Linear { RenderScalingFilter::NearestNeighbor } else { RenderScalingFilter::Linear }; e.set_config(c); }); }, "Presentation: {filter:?}" }
            button { class: BUTTON_QUIET, onclick: move |_| { r.with_engine(|e| { let next = if e.config().render_resolution == (RenderResolution::Fixed { width: 240, height: 180 }) { RenderResolution::Fixed { width: drawing::WIDTH, height: drawing::HEIGHT } } else { RenderResolution::Fixed { width: 240, height: 180 } }; e.set_render_resolution(next); let mut c = e.config().clone(); c.render_resolution = next; e.set_config(c); }); }, "Playfield: {resolution:?}" }
        }
```

**Watch for.** The buttons act on a game that is already running, or still
waiting for its start action (AGENT-README, THE START ACTION); they do not
take its place. A page button that takes the keyboard focus away from the
canvas releases every held key, button and touch, without pausing the game.

**See also.** "Show live read-outs of a running game on the page" for the
other direction, from the game to the page.

## Panes over the canvas

### Close the topmost pane with Escape

**When you want this.** Several overlays can be open at once (gallery and its
large view, inspector, journal, settings); Escape should close exactly the top
one, and tell the game when nothing was open.

**The shape.** `Ui::close_topmost` checks the overlays in stacking order and
closes the first that is open; closing the inspector also tells the game. It
answers false when nothing was open. The root's Escape key handler calls it,
and so does the pump loop when the game asks for a pane other than the
journal, the settings or the gallery (its own Escape).

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/main.rs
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
```

### Open a timed inspector over the game that waits for the pointer to leave

**When you want this.** A game event opens a page of text over the table that
closes by itself after a time the settings give - but not while the player is
reading it with the pointer on it - with a countdown bar, a KEEP READING
button, and a later opening replacing an earlier one.

**The shape.** `InspectorState` holds the view, a token, whether it counts and
the seconds left. `Ui::show_card` bumps the token and opens it. The root's
pump loop counts the seconds down each frame and closes it at zero unless
`pointer_over_inspector` is set; the pane sets that flag on mouse enter and
leave. KEEP READING stops the count and tells the game. Closing resets the
pointer flag, because an element that is gone sends no "leave".

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/main.rs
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
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/main.rs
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
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/main.rs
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
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/panes.rs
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
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/panes.rs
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
```

**Watch for.** The game also tracks whether the inspector is open (its driver
takes no turn step while it is), so every close path calls
`driver.notify_inspector_closed()` through `Ui::close_inspector`.

**See also.** "Close the topmost pane with Escape", which closes the inspector
through the same method.

### Show a filtered list in a pane over the game

**When you want this.** A long list (every journal entry of the game) over the
table, with a kind filter, a count, an action button and CLOSE.

**The shape.** The pane reads the entries and the filter from signals, maps
entries to display items with the game crate's text helpers, filters by kind,
and renders them in a scrolling column inside a `SCRIM` overlay (the table
stays visible behind it). The select writes the filter signal.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/panes.rs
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
```

### Page a grid with wrap-around and a large view, from buttons and keys

**When you want this.** A gallery of many pictures shown a page at a
time, with PREVIOUS / NEXT that wrap, a large view that steps through the
category, and the arrow and Page keys doing the same.

**The shape.** Two free functions take the `Ui` and change the page or large
index modulo the count (written to stay positive for negative steps). The
buttons call them, and so does the root's key handler. The grid shows
thumbnails straight from the backend's file source.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/panes.rs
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
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/panes.rs
                div { id: "gallery-grid", class: "grid flex-1 grid-cols-8 content-start gap-2 overflow-y-auto",
                    for (i, art) in shown {
                        button { id: "gallery-item-{i}", class: "flex flex-col items-center gap-1 border border-[#A8761F]/50 bg-[#EDE6D6]/10 p-1 hover:border-[#D9A441]",
                            onclick: move |_| { let mut l = ui.gallery_large; l.set(Some(i)); },
                            img { class: "h-[110px] w-[110px] object-contain", src: "{crate::files::game_url(&art.file)}", alt: "{art.title}" }
                            div { class: "line-clamp-2 text-center text-[11px] leading-4", "{art.title}" }
                        }
                    }
                }
```

### Edit a cloned form model through one helper

**When you want this.** A setup form edits a struct with nested rows (seats);
each input changes one field and some changes must re-run a rule (sharing team
cards between seats).

**The shape.** `update_setup` clones the struct out of its signal, lets a
closure edit it, and sets it back - one write per change. Each row is its own
component keyed by index and seat number; each input's handler calls the
helper. START checks the model's `problem()`, stores the seats as the last
setup, and moves on.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/panes.rs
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
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/panes.rs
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
```

### Crop an SVG picture to its drawn part and show it in a pane as a blob address

**When you want this.** Decorative pictures have generous view boxes; the
panes and the HUD want only the drawn part, and the panes want them as `<img>`
sources without another round trip to the backend.

**The shape.** The loader adds the picture to the CardsAndDice store under a
temporary key and asks the read document for `drawn_bounds()`; the game crate's
`Picture` writes a cropped copy (falling back to the view box). The crop goes
to the store under `hud/<key>` for the HUD, and through `web::svg_blob_url` to
a same-origin `blob:` address for the panes. The backend's Content Security
Policy allows `blob:` images.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/assets.rs
/// Reads a document into the store under a scratch key and gives its drawn bounds; then the cropped document.
fn cropped(artwork: &CardsArtwork, key: &str, svg: &str) -> Result<(String, f32, f32), String> {
    let scratch = format!("crop-scratch/{key}");
    artwork.add_svg(&scratch, svg.as_bytes()).map_err(|e| format!("{key}: {e}"))?;
    let document = artwork.document(&scratch).ok_or_else(|| format!("{key}: not read"))?;
    let picture = Picture::parse(svg)?;
    let (x, y, w, h) = match document.drawn_bounds() {
        Some(b) if b.width > 0.0 && b.height > 0.0 => (b.x as f64, b.y as f64, b.width as f64, b.height as f64),
        _ => (picture.min_x, picture.min_y, picture.width, picture.height),
    };
    Ok((picture.cropped(x, y, w, h), w as f32, h as f32))
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/assets.rs
    // The HUD's Deco pieces and the team emblems, cropped to their drawn part; the panes' chrome pictures as blobs.
    set(0.92, "Preparing the table's chrome…");
    let mut deco_sizes = HashMap::new();
    let mut chrome = HashMap::new();
    let mut pieces: Vec<String> = DECO_PIECES.iter().map(|s| s.to_string()).collect();
    pieces.extend(goddesstemplediscovery_rules::content::teams().iter().map(|t| t.art_key.clone()));
    for key in pieces {
        let base = if key == SLOT_PLATE_WITHOUT_LABEL { "deco-slot-plate" } else { key.as_str() };
        let Some(file) = art.get(base) else { continue };
        let svg = if key == SLOT_PLATE_WITHOUT_LABEL { without_label_plate(&file.svg) } else { file.svg.clone() };
        let (crop, w, h) = cropped(&artwork, &key, &svg)?;
        artwork.add_svg(&hud_key(&key), crop.as_bytes()).map_err(|e| format!("{key}: {e}"))?;
        deco_sizes.insert(key.clone(), (w, h));
        if let Some(url) = web::svg_blob_url(&crop) {
            chrome.insert(key, url);
        }
        web::next_frame().await;
    }
    for key in CHROME {
        let Some(file) = art.get(key) else { continue };
        let (crop, _, _) = cropped(&artwork, key, &file.svg)?;
        if let Some(url) = web::svg_blob_url(&crop) {
            chrome.insert(key.to_string(), url);
        }
    }
    set(1.0, "Ready.");
    Ok(Rc::new(Assets { art, gallery, chrome, fonts, has_cuneiform, faces, face_problems, deco_sizes, catalog, faces_ms, started_ms, finished_ms: web::now_ms() }))
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/web.rs
/// A same-origin `blob:` address of SVG text (the cropped chrome pictures; the backend's CSP allows `blob:` images).
pub fn svg_blob_url(svg: &str) -> Option<String> {
    let parts = js_sys::Array::new();
    parts.push(&JsValue::from_str(svg));
    let options = web_sys::BlobPropertyBag::new();
    options.set_type("image/svg+xml");
    let blob = web_sys::Blob::new_with_str_sequence_and_options(&parts, &options).ok()?;
    web_sys::Url::create_object_url_with_blob(&blob).ok()
}
```

The backend's half is one word in its Content-Security-Policy, `blob:` in
`img-src`:

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Api/Program.cs
    /// <summary>
    /// The Content-Security-Policy every answer carries: the platform samples' strict one. Scripts, styles and
    /// connections come from this site only; <c>'wasm-unsafe-eval'</c> is what lets a browser compile WebAssembly.
    /// </summary>
    public const string ContentSecurityPolicy =
        "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self' data: blob:; "
        + "connect-src 'self'; base-uri 'self'; form-action 'self'; frame-ancestors 'none'";
```

**Watch for.** The blob addresses live as long as the page; this sample makes a
fixed set once and never revokes them.

**See also.** "Crop a picture to the part that is drawn, worked out from its
shapes" in BLUEPRINTS-BackendGeneratedDocuments.md (a crop to the drawn part
worked out on the backend, for the PDF); "Start a backend that adds controllers
and an application singleton after the two platform calls" in
BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md.

## Styling the panes

### Style every pane from a few Tailwind class constants

**When you want this.** A game's panes share one look (buttons, primary
buttons, framed panels, headings, full covers, scrims, labels) and you want to
change it in one place.

**The shape.** `panes.rs` keeps the class strings as `const`s with arbitrary
colour values, and the components use them as `class: PRIMARY` or inside a
format string (`"{PANEL} max-w-xl ..."`). Decorative corners are a small
component that draws four rotated copies of one picture.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/panes.rs
const BUTTON: &str = "border border-[#D9A441] bg-[#16213A] px-4 py-2 text-xs font-bold tracking-[0.14em] text-[#EDE6D6] hover:bg-[#2A4B8D] disabled:cursor-default disabled:opacity-40";
const PRIMARY: &str = "border border-[#D9A441] bg-[#D9A441] px-4 py-2 text-xs font-bold tracking-[0.14em] text-[#16213A] hover:bg-[#EDE6D6] disabled:cursor-default disabled:opacity-40";
const PANEL: &str = "relative mx-auto flex max-h-full w-full flex-col border-2 border-[#D9A441] bg-[#0C1426] p-6 shadow-2xl outline outline-1 outline-offset-4 outline-[#A8761F]";
const HEADING: &str = "text-center text-2xl font-bold tracking-[0.18em] text-[#D9A441]";
const COVER: &str = "absolute inset-0 flex items-center justify-center overflow-hidden bg-[#16213A] p-6";
const SCRIM: &str = "absolute inset-0 flex items-center justify-center bg-[#0C1426]/85 p-6";
const LABEL: &str = "text-[11px] font-bold tracking-[0.16em] text-[#D9A441]";
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/panes.rs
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
```

**Watch for.** The classes are found because `tailwind.css` sources
`./src/**/*.rs`: keep each class written out whole in the Rust source.

**See also.** "Use exact brand colours with arbitrary values" for the same
colours on the page itself.

### Use exact brand colours with arbitrary values

**Also seen in.** arbitrary sizes rather than colours in
`CodeBrix.WebPlatform.Plotter/samples/PlotterDemo/frontend/src/pages/text_rendering/mod.rs`
(`text-[11.6667px]`), `CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation`
(`h-[720px] w-[1280px]`, `max-w-[1320px]`) and `CodeBrix.WebPlatform/samples/ApplicationSplitter`
(`w-[5%]` steps)

**When you want this.** A game or a branded site whose palette is a set of exact colours, not
Tailwind's named shades, without defining theme tokens.

**The shape.** Tailwind's arbitrary-value syntax puts the value in square brackets in the
class name itself (`bg-[#16213A]`, `text-[#EDE6D6]`); each such class is generated like any
other when it appears whole in a scanned file. GoddessTempleDiscovery uses the same two
colours on `<html>`, `<body>` and its root element, with the browser's serif stack.

**Code.**

```html
<!-- From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/index.html -->
<html lang="en" class="scheme-dark bg-[#16213A]">
    <head>
        <title>{app_title}</title>
        <meta content="text/html;charset=utf-8" http-equiv="Content-Type">
        <meta name="viewport" content="width=device-width, initial-scale=1">
        <meta charset="UTF-8">
        <link rel="icon" type="image/x-icon" href="/assets/favicon.ico">
    </head>
    <body class="m-0 h-dvh overflow-hidden bg-[#16213A] font-serif text-[#EDE6D6] antialiased">
```

**Watch for.**
- The hex value is repeated in every class list that uses it; keeping the
  class lists in a few constants (see "Style every pane from a few Tailwind
  class constants") keeps the repetition in one file.
- Arbitrary values follow the same scanner rule: `bg-[#16213A]` written whole, never built
  with `format!`.

## Browser calls from Rust

### Wait for the next animation frame or a timer from async Rust

**Also seen in.** the same helpers in `samples/GameEngineDemo/frontend/src/web.rs`,
`samples/GoddessTempleDiscovery/frontend/src/web.rs` and
`samples/CardsAndDiceDemo/frontend/src/web.rs`

**When you want this.** Async frontend code (a loader, a self-test) needs to
yield so the page can paint, wait a given time, or wait for the next frame -
with no JavaScript and no timer crate.

**The shape.** Each helper wraps a browser callback API in a `js_sys::Promise`
whose `resolve` function is the callback, and awaits it with
`wasm_bindgen_futures::JsFuture`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/web.rs
/// The page's window.
pub fn window() -> web_sys::Window {
    web_sys::window().expect("the frontend runs in a page")
}

/// performance.now(), in milliseconds.
pub fn now_ms() -> f64 {
    window().performance().map_or(0.0, |p| p.now())
}

/// Waits for the next animation frame. While the page is hidden the browser draws no frames, so this waits until it
/// is visible again.
pub async fn next_frame() {
    let promise = js_sys::Promise::new(&mut |resolve, _reject| {
        let _ = window().request_animation_frame(&resolve);
    });
    let _ = JsFuture::from(promise).await;
}

/// Waits `milliseconds` (a timer; it runs while the page is hidden, at the browser's slower pace).
pub async fn sleep_ms(milliseconds: f64) {
    let promise = js_sys::Promise::new(&mut |resolve, _reject| {
        let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, milliseconds.max(0.0) as i32);
    });
    let _ = JsFuture::from(promise).await;
}
```

The loader's "let the loading screen draw" step is a zero-length sleep:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/loading.rs
/// Lets the page draw (the loading screen) between two pieces of work.
async fn breathe() {
    crate::web::sleep_ms(0.0).await;
}
```

**Watch for.**
- `next_frame` does not resolve while the page is hidden; a timer does (at the
  browser's slower background pace). Pick the one whose behaviour you want.
- These are for the page's own async work - loaders, the pump loop, the
  self-test. The game itself runs on the engine's loop, never on these.

### Set the page title and write console lines from Rust

**When you want this.** A headless run (a self-test, a smoke run) has to report
something a tool outside the browser can read: the console and the page's
title are both visible over the browser's debugging protocol.

**The shape.** Two thin `web-sys` calls.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/web.rs
/// Writes a line to the browser's console.
pub fn console_log(text: &str) {
    web_sys::console::log_1(&JsValue::from_str(text));
}

/// Sets the page's title (the browser's debugging endpoint reports it).
pub fn set_title(text: &str) {
    if let Some(document) = window().document() {
        document.set_title(text);
    }
}

/// The page's address without its query string (for the self-test's reload).
pub fn page_address() -> String {
    let location = window().location();
    format!("{}{}", location.origin().unwrap_or_default(), location.pathname().unwrap_or_default())
}

/// A seed for the games: the time in milliseconds, folded into a positive 32-bit number.
pub fn time_seed() -> i32 {
    (js_sys::Date::now() as i64).rem_euclid(i32::MAX as i64) as i32
}
```

**Watch for.** The `console` and `Document` features of `web-sys` must be on in
the frontend's Cargo.toml.

### Open links from overlay hit regions and show a message when the browser refuses

**When you want this.** The game shows credits or a card that links to a web
site. Clicks and taps on it should open a new tab; a press on a gamepad
button gives the page no user activation, so the browser's popup blocker
refuses the tab, and the player should be told.

**The shape.** The overlay draw list publishes hit regions whose ids are the
URLs. Each step the game reads new left-button presses and tap gestures,
hit-tests the published overlay, and passes any id starting with `http` to
`session.open_link`. The session queues a confirm sound and an `OpenLink`
request; the game calls `engine.open_link`. A refused tab arrives as
`Game::on_link_refused`, and the session shows its message for a few seconds.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/game.rs
    /// Clicks and taps of this step on the overlay's links; returns whether there was one.
    fn read_clicks(&mut self, engine: &Engine) -> bool {
        let mut points = Vec::new();
        let presses = engine.input.mouse.press_count(MouseButton::Left);
        if presses > self.mouse_presses {
            points.push((engine.input.mouse.position(), InputDeviceKind::KeyboardMouse));
        }
        self.mouse_presses = presses;
        for gesture in engine.input.gestures() {
            if let GestureEvent::Tap(tap) = gesture {
                points.push((tap.position, InputDeviceKind::Touch));
            }
        }
        let clicked = !points.is_empty();
        for (at, kind) in points {
            self.map.note_device_used(kind);
            let link = self.frame.overlay.published().hit_test(at.x, at.y).map(|r| r.id.clone());
            if let Some(url) = link.filter(|id| id.starts_with("http")) {
                self.session.open_link(&url);
            }
        }
        clicked
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/game.rs
    fn on_link_refused(&mut self, _engine: &mut Engine, url: &str) {
        // The browser did not open the tab (asked from a gamepad press, say): the session says so on screen.
        self.session.write_log(format!("link refused: {url}"));
        self.session.notify_link_failed();
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/session/game_session.rs
    /// Asks for a link to be opened (a click on a card or a credits line, or the Kenney key).
    pub fn open_link(&mut self, url: &str) {
        let url = url.trim();
        if url.is_empty() {
            return;
        }
        self.log.write(format!("link: opening {url}"));
        self.requests.push(SessionRequest::Sound(sound_table::MENU_CONFIRM));
        self.requests.push(SessionRequest::OpenLink(url.to_string()));
    }

    /// A link could not be opened: the message shows from the next step.
    pub fn notify_link_failed(&mut self) {
        self.link_failed = true;
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/session/game_session.rs
    fn update_message(&mut self, dt: f64) {
        if std::mem::take(&mut self.link_failed) {
            self.message = Some(LINK_FAILED_MESSAGE.to_string());
            self.message_time_left = LINK_MESSAGE_SECONDS;
            self.log.write(format!("link: {LINK_FAILED_MESSAGE}"));
        }
        if self.message_time_left > 0.0 {
            self.message_time_left = (self.message_time_left - dt).max(0.0);
            if self.message_time_left <= 0.0 {
                self.message = None;
            }
        }
    }
```

**Watch for.**
- Compare the mouse's press count with the last one seen, rather than reading
  "is down", so one click is one press even across several fixed steps.
- Hit-test the overlay's PUBLISHED list (`published()`): it is the list the
  player saw last frame, with its hit regions, not the one being built.
- The page's Content Security Policy does not govern a new tab
  (`samples/BrixInvaders/MAINTAINER-README.txt`, on the options Program.cs
  sets).

**See also.** "Open an external link and hear when the browser refuses it",
which shows the engine call on its own; the AGENT-README's LINKS paragraph
for what `engine.open_link` accepts.

### Open an external link and hear when the browser refuses it

**When you want this.** A "visit our site" or credits link from inside the game.

**The shape.** `engine.open_link(url)` refuses anything but an absolute http,
https or mailto address; the browser module opens http and https in a new tab
whose page has no opener. A link the browser does not open (asked for outside
a click, tap or key) comes back as `Game::on_link_refused(engine, url)`; the
host counts `links_opened` and `links_refused`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/page_services.rs
/// The address the L key opens (the demo's own site: no network needed).
pub const LINK: &str = "http://localhost:5270/";
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/page_services.rs
impl PageGame {
    /// Asks for the link (from a key press, or - the self-test's refusal - from no user action at all).
    pub fn open_link(&mut self, engine: &mut Engine) {
        self.links_asked += 1;
        let _ = engine.open_link(LINK);
    }
}
```

**Watch for.**
- The engine lets a mailto address through, but the browser module refuses it,
  as it refuses an address with a user name or password.
- The browser allows opening a tab for a few seconds after a user action; the self-test waits
  six and a half seconds to provoke a refusal.

**See also.** "Open links from overlay hit regions and show a message when the
browser refuses" for a game that turns the refusal into a message on screen.

### Go fullscreen, lock the pointer, hide the cursor and keep the screen awake from a key

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders (fullscreen setting)

**When you want this.** A game that takes the whole screen, a mouse-look game that captures the
pointer, a cursor hidden over the canvas, a screen that must not dim during play.

**The shape.** Engine requests, carried out by the host: `request_fullscreen(on)` (the element
around the canvas), `request_pointer_lock(on)` (the canvas; read
`input.mouse.relative_delta()`), `set_cursor_hidden(on)`, `set_wake_lock(on)`. Ask in the
fixed step of the key press. When there was no user activation, the request is not made and
the game hears `on_page_request_refused(engine, PageRequest::..)` at the next frame.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/page_services.rs
impl Game for PageGame {
    fn on_fixed_update(&mut self, engine: &mut Engine, step: FixedUpdateStep) {
        self.map.update(&mut engine.input, step.delta_seconds);
        if self.map.was_pressed("Link") {
            self.open_link(engine);
        }
        if self.map.was_pressed("Fullscreen") {
            self.fullscreen = !self.fullscreen;
            engine.request_fullscreen(self.fullscreen);
        }
        if self.map.was_pressed("Lock") {
            self.pointer_lock = !self.pointer_lock;
            engine.request_pointer_lock(self.pointer_lock);
        }
        if self.map.was_pressed("Cursor") {
            self.cursor_hidden = !self.cursor_hidden;
            engine.set_cursor_hidden(self.cursor_hidden);
        }
        if self.map.was_pressed("Wake") {
            self.wake_lock = !self.wake_lock;
            engine.set_wake_lock(self.wake_lock);
        }
        self.relative += engine.input.mouse.relative_delta();
    }

    fn on_link_refused(&mut self, _engine: &mut Engine, url: &str) {
        self.refused.push(url.to_string());
    }

    fn on_page_request_refused(&mut self, _engine: &mut Engine, request: PageRequest) {
        // Not granted: what the game asked for did not happen (a menu would say "press a key or click").
        match request {
            PageRequest::Fullscreen => self.fullscreen = false,
            PageRequest::PointerLock => self.pointer_lock = false,
            _ => {}
        }
        self.refused_requests.push(request);
    }
```

The page reads the result from the host:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/pages/page_services.rs
        p { id: "page-state", class: "mt-2 {READOUT}", "fullscreen {host.is_fullscreen()}, pointer locked {host.is_pointer_locked()}, links opened {stats.links_opened}, refused {stats.links_refused} {refused:?}" }
```

**Watch for.**
- Fullscreen and pointer lock need a click, tap or key; a gamepad press is NOT a user
  activation. Show "press a key or click" and ask again from that key.
- Leaving fullscreen, releasing the pointer, the cursor and the wake lock need no activation.
- Exactly one wake lock is held while one is wanted, and it is taken again when the page is
  shown (`host.wake_lock_status()`).
- The self-test does not check pointer lock: headless Chrome never locks
  (AGENT-README, BROWSERS).

**See also.** "Open an external link and hear when the browser refuses it" for
the link request on the same page.
