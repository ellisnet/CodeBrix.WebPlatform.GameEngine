# CodeBrix.WebPlatform.GameEngine Blueprints: Hosting a game and running its loop

These recipes cover how a game built on CodeBrix.WebPlatform.GameEngine gets
into a page and how its loop runs once it is there. A page makes one
`GameHost` - the engine, the game and the page services of one canvas - and
shows it in a `GameCanvas` inside a WebGPU boundary that says so plainly where
the browser has no WebGPU. The recipes show a host per page that stops its
sound when the page is left, a host shown again in a new canvas by keying the
component, and one host shared by every Dioxus pane laid over the canvas, with
the panes calling into the game from their handlers and the game's reports
carried back into them once per animation frame.

The engine is described by one `EngineConfiguration` the game owns: a fixed
playfield the engine letterboxes into any canvas, a fixed step rate, the
start gate and whether a hidden page pauses. A browser lets a page start sound
only inside a user action, so the engine waits for one click, tap or key - the
start action - and the recipes show a Continue button the game draws as a hit
region, a table game whose own opening screen asks for the click, and a page
that needs no sound skipping the gate altogether. Then come the `Game`
callbacks themselves: simulation in fixed steps, drawing once a frame, timers,
contacts and collected items handled inside the step, the lifecycle callbacks
that report pauses and a hidden page, the controls that pause, stop and change
the step rate from the page, a bounded game log the console and the tests both
read, and an autopilot that plays through the player's own input path.

Reach for this file when you are putting a game on a page, deciding what the
engine configuration should say, wiring the start action, or working out what
belongs in `on_fixed_update` and what in `on_render`. How the game's own code
is divided into crates, and what the rules inside it look like, is in the next
file.

This file is one of the CodeBrix.WebPlatform.GameEngine blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Host a game in a page with GameHost and GameCanvas inside a WebGPU boundary](#host-a-game-in-a-page-with-gamehost-and-gamecanvas-inside-a-webgpu-boundary)
- [Size the game canvas with Tailwind classes and show a message where WebGPU is missing](#size-the-game-canvas-with-tailwind-classes-and-show-a-message-where-webgpu-is-missing)
- [Give each page its own game host and stop its sound when the page is left](#give-each-page-its-own-game-host-and-stop-its-sound-when-the-page-is-left)
- [Show a different game host in the same place by keying the canvas](#show-a-different-game-host-in-the-same-place-by-keying-the-canvas)
- [Host a game canvas under ordinary Dioxus panes in one page](#host-a-game-canvas-under-ordinary-dioxus-panes-in-one-page)
- [Make the game's host once and share it with every pane](#make-the-games-host-once-and-share-it-with-every-pane)
- [Call into the running game from a pane's handler](#call-into-the-running-game-from-a-panes-handler)
- [Carry what the game reports into the panes every animation frame](#carry-what-the-game-reports-into-the-panes-every-animation-frame)
- [Describe the game to the engine in one configuration function](#describe-the-game-to-the-engine-in-one-configuration-function)
- [Configure a fixed, letterboxed playfield that waits for the start action](#configure-a-fixed-letterboxed-playfield-that-waits-for-the-start-action)
- [Make the game over the host's engine and register what it needs](#make-the-game-over-the-hosts-engine-and-register-what-it-needs)
- [Make the game over the host's engine when it needs the engine to be built](#make-the-game-over-the-hosts-engine-when-it-needs-the-engine-to-be-built)
- [Draw a start splash whose Continue button is the engine's start gate](#draw-a-start-splash-whose-continue-button-is-the-engines-start-gate)
- [Start a game behind a Continue button the game draws itself](#start-a-game-behind-a-continue-button-the-game-draws-itself)
- [Open on a Continue button the engine waits for, on a fixed letterboxed playfield](#open-on-a-continue-button-the-engine-waits-for-on-a-fixed-letterboxed-playfield)
- [Skip the start gate on a page that needs no sound](#skip-the-start-gate-on-a-page-that-needs-no-sound)
- [Implement the engine's Game callbacks: start, fixed step, render](#implement-the-engines-game-callbacks-start-fixed-step-render)
- [Run the rules in fixed steps and see how many ran in a frame](#run-the-rules-in-fixed-steps-and-see-how-many-ran-in-a-frame)
- [Implement the Game callbacks for a table game on the CardsAndDice attachment](#implement-the-game-callbacks-for-a-table-game-on-the-cardsanddice-attachment)
- [Drive a platformer runner from the action map and count trigger contacts](#drive-a-platformer-runner-from-the-action-map-and-count-trigger-contacts)
- [Tick timers and drain their ticks](#tick-timers-and-drain-their-ticks)
- [Take a collected item off the map when the player touches it](#take-a-collected-item-off-the-map-when-the-player-touches-it)
- [Hear the start, pauses and the page being hidden](#hear-the-start-pauses-and-the-page-being-hidden)
- [Pause the game's own way when the page is hidden](#pause-the-games-own-way-when-the-page-is-hidden)
- [Pause, stop and change the step rate from the page](#pause-stop-and-change-the-step-rate-from-the-page)
- [Keep a bounded, prefixed game log that tests and the console both read](#keep-a-bounded-prefixed-game-log-that-tests-and-the-console-both-read)
- [Drive the game with an autopilot through the player's input path](#drive-the-game-with-an-autopilot-through-the-players-input-path)

## Related blueprints

- [BLUEPRINTS-GameRulesCratesAndState.md](BLUEPRINTS-GameRulesCratesAndState.md) - the rules crate, the session and the state machines the loop steps
- [BLUEPRINTS-InputAndControls.md](BLUEPRINTS-InputAndControls.md) - the input each fixed step reads, from keys and pointers to gamepads and on-screen controls
- [BLUEPRINTS-GameGraphicsAndText.md](BLUEPRINTS-GameGraphicsAndText.md) - what `on_render` puts in its draw lists
- [BLUEPRINTS-GameSoundAndMusic.md](BLUEPRINTS-GameSoundAndMusic.md) - the audio engine the start action starts, and the music the game plays from it
- [BLUEPRINTS-SavesSettingsAndAssets.md](BLUEPRINTS-SavesSettingsAndAssets.md) - loading the game's files before the canvas shows, and saving a running game
- [BLUEPRINTS-CardsAndDice.md](BLUEPRINTS-CardsAndDice.md) - the CardsAndDice table a turn-based game attaches to its engine
- [BLUEPRINTS-TestingGames-InPageSelfTests.md](BLUEPRINTS-TestingGames-InPageSelfTests.md) - in-page checks that the start action, pauses and the log behave
- [BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md](BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md) - the Dioxus pages and panes around a game canvas, links and browser interop
- [BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md) - the backend, its file sources and the build program around the game
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - the engine's hosting and loop features no sample uses yet

---

## Showing a game in a page

### Host a game in a page with GameHost and GameCanvas inside a WebGPU boundary

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/game.rs (its game host)

**When you want this.** One page shows one game. Where the browser has no
WebGPU the page should say so and do nothing else - no downloads, no sound set
up - and where it has WebGPU the canvas should fill the window.

**The shape.** `WebGpuBoundary` (re-exported from the WebGpu crate through the
engine) wraps the game area; its `fallback` renders the library's own
`WebGpuUnavailable` message with the page's classes. Inside, the game area
makes the page's `GameHost` once with `use_hook`. The host is built with
`GameHost::with_game_factory`: the host makes the engine (with the page's one
audio engine, one shared sound output and the browser's gamepads), and the
factory closure then makes the game OVER that engine, because the game
registers sounds, makes a particle surface and lays out touch controls as it
is made. When the files have loaded, a `GameCanvas` shows the host.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/game_page.rs
/// The class of the element around the canvas (the element taken full screen).
const GAME_BOX: &str = "h-full w-full";

/// The class of the canvas: the whole window (the engine letterboxes the playfield into it).
const GAME_CANVAS: &str = "block h-full w-full bg-black outline-none";

/// Makes the page's game host with the game in it, over the browser's local storage: the game is made OVER the
/// host's own engine (it registers its sounds with the engine's sound facade, makes its particle surface and lays out
/// the on-screen touch controls as it is made).
fn make_host() -> GameHost {
    let seed = crate::web::time_seed();
    GameHost::with_game_factory(BrixInvadersGame::engine_configuration(), GameHostOptions::default(), move |engine| BrixInvadersGame::new(engine, Box::new(LocalStorage), seed))
}

/// The page.
#[component]
pub fn GamePage() -> Element {
    let fallback = move |reason| {
        rsx! {
            WebGpuUnavailable {
                reason,
                class: "mx-auto mt-24 max-w-xl rounded-lg border border-amber-400/60 bg-slate-900 p-6 text-amber-100",
                heading_class: "text-xl font-semibold",
                text_class: "mt-2 text-sm leading-relaxed",
            }
        }
    };
    rsx! {
        div { class: "relative h-dvh w-screen overflow-hidden bg-black",
            WebGpuBoundary { fallback, GameArea {} }
        }
    }
}
```

When loading is done the area shows the canvas, with a label for assistive
technology, and a small hint line laid over it:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/game_page.rs
    let current = stage();
    match current {
        LoadStage::Ready => rsx! {
            GameCanvas { host, class: GAME_BOX, canvas_class: GAME_CANVAS, label: "BrixInvaders: click Continue to begin" }
            p { class: "pointer-events-none absolute bottom-1 right-2 select-none text-xs text-slate-500", "F11: full screen" }
        },
```

The imports show where each piece comes from:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/game_page.rs
use brixinvaders_game::BrixInvadersGame;
use codebrix_gameengine::browser::codebrix_webgpu::{WebGpuBoundary, WebGpuUnavailable};
use codebrix_gameengine::browser::{GameCanvas, GameHost, GameHostOptions};
use dioxus::prelude::*;
```

**Watch for.**
- `GameHostOptions::default()` makes the page's ONE audio engine
  (`HostAudio::Create`), logs the engine to the console and ticks the audio
  engine once per animation frame (AGENT-README, SHOWING A GAME). Use
  `GameHost::new(config, game)` for a game that needs nothing from the engine
  while it is made; use the factory form when it does.
- The engine configuration comes from the game crate
  (`BrixInvadersGame::engine_configuration()`), not the page: the playfield
  size, the letterbox and the start gate belong to the game.
- `GAME_BOX` is the element taken full screen; the canvas fills it, and the
  engine letterboxes the 1280 x 720 playfield into whatever size it has.
- The game offers no full-screen action, so the page adds no button: the hint
  line points at the browser's F11. `pointer-events-none` keeps the hint from
  eating clicks meant for the canvas.
- The seed comes from the clock (`web::time_seed`), so every visit plays a
  different game; the game crate itself takes the seed as a number and stays
  deterministic in tests.

**See also.** "Describe the game to the engine in one configuration
function"; "Make the game over the host's engine and register what it needs";
"Size the game canvas with Tailwind classes and show a message where WebGPU is
missing"; "Show a loading screen with file and byte progress before the
canvas" and "Load every game file by the asset manifest through the engine's
asset loader" in BLUEPRINTS-SavesSettingsAndAssets.md. The AGENT-README
section "SHOWING A GAME: GameCanvas AND GameHost".

### Size the game canvas with Tailwind classes and show a message where WebGPU is missing

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/game_page.rs

**When you want this.** Every page with a game. The canvas's surface follows its displayed size,
so the canvas needs a CSS size; the element around it is the one taken fullscreen; and a
browser without WebGPU should see a styled message, not a blank box.

**The shape.** `GameCanvas { host, class, canvas_class, label, unavailable_class }`: `class` is the
wrapper (fullscreen element), `canvas_class` sizes the canvas (here a 16:9 box as wide as the
page allows, `outline-none` so the focused canvas shows no ring), `label` is its accessible
name, `unavailable_class` styles the WebGPU boundary's message. The engine letterboxes its
playfield into whatever size the canvas has.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/ui.rs
/// The class of the element around a game canvas (the element taken fullscreen).
pub const GAME_BOX: &str = "mt-4 w-full max-w-4xl";

/// The class of a game canvas: a 16:9 box as wide as the page allows (the engine letterboxes its playfield into it).
pub const GAME_CANVAS: &str = "block aspect-video w-full rounded bg-black outline-none";

/// The class of the "WebGPU is not available" message.
pub const UNAVAILABLE: &str = "mt-4 rounded border border-amber-300 bg-amber-50 p-4 text-amber-900";
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/pages/start.rs
        GameCanvas { host: host.clone(), class: GAME_BOX, canvas_class: GAME_CANVAS, label: "The first-run game: click Continue to begin", unavailable_class: UNAVAILABLE }
```

**Watch for.**
- A canvas with no size shows nothing useful: give `canvas_class` a CSS size (AGENT-README,
  COMMON PITFALLS).
- The host is taken at the canvas's first render; to show another host, give the component a
  new key (see "Show a different game host in the same place by keying the canvas").

**See also.** "Host a game in a page with GameHost and GameCanvas inside a WebGPU boundary"
(a canvas that fills the window); "Host a game canvas under ordinary Dioxus panes in one page".

### Give each page its own game host and stop its sound when the page is left

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src (pages with hosts)

**When you want this.** A page that shows a game: the host (engine, game and page services of one
canvas) must live exactly as long as the page, and music or looping effects the page's game
started must not keep playing on the next page through the shared audio engine.

**The shape.** A hook takes two closures (the engine configuration and the game) and makes the
host once with `use_hook(GameHost::with_options(..))` over the shared options. `use_drop`
stops the music (a short fade, at once) and every sound effect when the component goes away.
Pages then read `let host = use_page_host(loop_time::configuration, LoopGame::default);`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/demo.rs
/// A page's game host, made once, over the shared audio engine; when the page is left its music and sounds stop.
pub fn use_page_host<G: Game + 'static>(config: impl FnOnce() -> EngineConfiguration, game: impl FnOnce() -> G) -> GameHost {
    let demo = use_demo();
    let host = use_hook(|| GameHost::with_options(config(), game(), demo.host_options()));
    let leaving = host.clone();
    use_drop(move || {
        leaving.with_engine(|e| {
            e.managers.music.stop(0.2, MusicTransitionQuantize::Immediate);
            e.managers.audio.stop_all_sfx();
        });
    });
    host
}
```

A page then starts with the host, the font and a ticker for its read-outs (the rest of this
page is in "Pause, stop and change the step rate from the page"):

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/pages/loop_time.rs
/// The page.
#[component]
pub fn LoopTime() -> Element {
    let host = use_page_host(loop_time::configuration, LoopGame::default);
    let font = use_font(&host);
    let _ = use_ticker(250.0);
```

**Watch for.**
- Keep the host alive as long as its canvas shows it: the engine's layer holds the host
  weakly, so a dropped host draws nothing and its sounds stop (AGENT-README, COMMON
  PITFALLS). `use_hook` is what keeps it.
- `with_engine` and `with_game` answer `None` while the host is busy; never call them from
  inside a `Game` callback (the callback has `&mut Engine`).

**See also.** "Make the game's host once and share it with every pane" (one host for a whole
application); "Keep one audio engine for the whole application and hand it to every game
host" in BLUEPRINTS-GameSoundAndMusic.md.

### Show a different game host in the same place by keying the canvas

**Also seen in.** selftest/mod.rs (one canvas per host shown, keyed by a counter)

**When you want this.** Replacing the game on a page (a restored save, a new level in a new
engine, the self-test showing one game after another). `GameCanvas` takes its host at its
first render, so a new host needs a new component.

**The shape.** The host lives in a `Signal<GameHost>`; a `generation` counter goes up whenever it
is replaced; the canvas is rendered inside `for n in [generation()] { div { key: "{n}", .. } }`
so Dioxus makes it anew. The font is added to each new host with `use_effect` over the
signal.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/pages/save_restore.rs
/// The page.
#[component]
pub fn SaveRestorePage() -> Element {
    let demo = use_demo();
    let mut host = use_signal({
        let demo = demo.clone();
        move || new_world_host(&demo)
    });
    let mut generation = use_signal(|| 0u32);
    let mut saved = use_signal(|| None::<SavedWorld>);
    let mut note = use_signal(|| "-".to_string());
    let font = use_signal(|| None::<Result<(), String>>);
    {
        let demo = demo.clone();
        use_effect(move || {
            let h = host();
            let demo = demo.clone();
            let mut font = font;
            spawn(async move {
                font.set(Some(demo.add_font(&h).await));
            });
        });
    }
    let _ = use_ticker(250.0);
    let current = host();
    let line = current.with_game(|g: &mut ScenesGame, e| format!("runner {:?}, jumps {}, best distance {:.1}", g.world.and_then(|w| e.managers.sprites.get(w.runner)).map(|s| s.position()), g.jumps, e.managers.values.get(&save_restore::best_key(), 0.0))).unwrap_or_default();
    let demo2 = demo.clone();
    rsx! {
        PageHead { title: "Save and restore - with the public API only",
            p { "The engine has no save or load of its own: where a game keeps its saves (the browser's local storage, a backend) is the developer's. What the engine owes is that nothing stands in the way: every piece of state is readable and settable through its public API. This page proves it on the Scenes world: SAVE reads the tiles, the runner (position, velocity, gravity, frame, animation), the camera and zoom, a timer, a value in the engine's value bag and the game's counters into a plain struct of the page's own; RESTORE makes a FRESH engine and game and puts it all back through public setters - then reads the restored game back and compares." }
            p { "Click the canvas, run and jump about (arrows, Space; B the collision boxes), Save, keep playing, then Restore." }
        }
        for n in [generation()] {
            div { key: "{n}",
                PageCanvas { host: current.clone(), font, label: "The save and restore demo" }
            }
        }
        Row {
            button { class: BUTTON, onclick: move |_| { let s = save_host(&host()); note.set(match &s { Some(w) => format!("saved: {} tiles, runner at {:?}, time {:.2} s", w.ground.len(), w.position, w.time), None => "nothing to save".to_string() }); saved.set(s); }, "Save" }
            button {
                class: BUTTON,
                disabled: saved().is_none(),
                onclick: move |_| {
                    if let Some(s) = saved() {
                        let (h, diff) = restore_host(&demo2, &s);
                        note.set(if diff.is_empty() { "restored into a fresh engine: it reads back exactly as saved".to_string() } else { format!("restored, but differs: {diff:?}") });
                        host.set(h);
                        generation += 1;
                    }
                },
                "Restore"
            }
        }
        p { id: "save-note", class: "mt-2 {READOUT}", "{note}" }
        p { id: "save-state", class: READOUT, "{line}" }
    }
}
```

**Watch for.** The SAME host may be shown again by a new canvas (a route away and back with the
host kept at application level): its textures, render targets and glyph atlas belong to the
host and survive; the self-test checks that no second renderer is made and the old layer is
freed.

## A game canvas among ordinary panes

### Host a game canvas under ordinary Dioxus panes in one page

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/game_page.rs (canvas only, no panes)

**When you want this.** The game is drawn by the engine, but its menus,
setup screen, journal, settings, gallery and inspector are better written as
ordinary HTML components with Tailwind - forms, selects, scrolling text - over
and around the canvas.

**The shape.** One root `div` fills the window. Its first child is the
`GameCanvas`, absolutely positioned to fill the root; every pane after it is
also absolutely positioned, so later panes sit over the canvas. One `match`
picks the full-page pane (the `Play` pane is a small button bar that lets the
table show through); the journal, settings, gallery and inspector are drawn
on top when their signals say so; the self-test panel is last. The CardsAndDice
artwork store's GPU layer is given to the canvas in `under`, so it shares the
canvas's GPU without drawing anything itself.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/main.rs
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
```

The pane enum is plain data the root matches on:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/main.rs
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
```

The play pane lets every click through to the canvas except its own button:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/panes.rs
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
```

**Watch for.**
- Give the canvas its size with `canvas_class`; the surface follows its
  displayed size and the engine letterboxes the fixed playfield into it.
- `unavailable_class` styles the message the WebGPU boundary shows where the
  browser has no WebGPU.
- The sample tells the game every frame whether a pane covers the table, and
  the game then takes no click on the table or the HUD (see "Carry what the
  game reports into the panes every animation frame").

**See also.** "Make the game's host once and share it with every pane"; "Feed
mouse, touch and keys to the HUD and the table, and block both while a pane is
open" in BLUEPRINTS-InputAndControls.md. The AGENT-README sections THE
FRONTEND SIDE and "SHOWING A GAME: GameCanvas AND GameHost".

### Make the game's host once and share it with every pane

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/main.rs

**When you want this.** Many components (panes, the self-test, async loading)
need the same game host, the same artwork store and the same queue of what the
game reports - and the host must live as long as the page.

**The shape.** A `Page` struct holds the cheap-to-clone handles: the
`GameHost`, the CardsAndDice `CardsArtwork` store, the store's GPU layer and
the game's outbox (an `Rc<RefCell<Vec<UiEvent>>>` shared with the game). The
root component makes it once in `use_hook`: the game first (it owns the
outbox), then the host over it with `GameHost::with_options`. The `Page` is
provided as Dioxus context for components, and also kept in a thread-local
`OnceCell` so plain functions (a pane helper that is not a component) can reach
it with `page()`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/main.rs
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
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/main.rs
thread_local! {
    static PAGE: std::cell::OnceCell<Page> = const { std::cell::OnceCell::new() };
}

/// The page's shared parts (set once, when the application is first rendered).
pub fn page() -> Page {
    PAGE.with(|p| p.get().cloned()).expect("the page is made at the first render")
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/main.rs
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
```

**Watch for.**
- Keep the host alive as long as the canvas shows it (a `use_hook` in the
  root, as here): the engine's layer holds the host weakly, and a dropped host
  stops the sounds it started (AGENT-README, "KEEP THE HOST ALIVE").
- `console_log: false` is set because the application installs its own log
  sink; with the default `true` the host would replace it with its plain
  console sink (see "Tee the engine's log to the console and a buffer the
  walkthrough checks" in BLUEPRINTS-TestingGames-InPageSelfTests.md).

### Call into the running game from a pane's handler

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/main.rs (with_game in retry loops)

**When you want this.** A button in a Dioxus pane must change the game: begin
a new game, apply settings, tell it the inspector closed.

**The shape.** `GameHost::with_game::<G, _>(|game, engine| ..)` lends the game
and the engine to a closure and answers `None` while the host is busy (inside
a frame). The sample wraps it in `Page::game`, and calls it only from handlers
and async tasks, never from inside a `Game` callback. Where the call must not
be lost, it retries on the next animation frame.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/panes.rs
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
```

Loading hands the assets over in a loop, because the host may be inside a
frame when loading finishes:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/main.rs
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
```

The self-test's form of the same loop:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/selftest.rs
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
```

**Watch for.**
- `with_game` and `with_engine` answer `None` while the host is busy; a
  handler that ignores the `None` silently does nothing. Retry on the next
  frame where it matters.
- Never call them from inside `on_frame` / `on_render`: the game already has
  `&mut Engine` there (AGENT-README, "Host calls").

### Carry what the game reports into the panes every animation frame

**When you want this.** The game decides when a newspaper page opens, when the
season changes, when the game ends - but the panes are Dioxus components that
must not be written from inside the engine's frame.

**The shape.** The game pushes `UiEvent`s into its outbox during its frame. A
`use_future` at the root runs `pump`: once per animation frame it drains the
outbox and writes the matching signals, runs the inspector's countdown, and
tells the game whether panes cover the table (through `with_game`, outside the
engine's frame).

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/main.rs
    {
        let page = page.clone();
        use_future(move || start_page(page.clone(), ui));
    }
    {
        let page = page.clone();
        use_future(move || pump(page.clone(), ui));
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/main.rs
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
```

**Watch for.**
- `std::mem::take` on the borrowed outbox keeps the `RefCell` borrow short:
  handling an event may call back into the game.
- The loop waits on `requestAnimationFrame`, which a hidden page does not
  fire: the countdown does not run while the tab is hidden.

**See also.** "Report game moments to the page as one enum the game crate
owns" in BLUEPRINTS-GameRulesCratesAndState.md; "Open a timed inspector over the game that waits for the pointer to
leave" in BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md.

## Configuring the engine and making the game

### Describe the game to the engine in one configuration function

**Also seen in.** AGENT-README "CONFIGURATION: EngineConfiguration"

**When you want this.** The game has a fixed playfield, a fixed simulation
rate, a start screen the player must click, and should pause when the page is
hidden. Those are facts about the game, so the game crate should own them and
both the page and the tests should build the same engine.

**The shape.** An associated function on the game returns an
`EngineConfiguration` with the fields the game cares about and
`..EngineConfiguration::default()` for the rest. The page passes it to
`GameHost::with_game_factory`; a host test passes it to `Engine::new`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/game.rs
/// The render width (the playfield).
pub const RENDER_WIDTH: u32 = 1280;

/// The render height (the playfield).
pub const RENDER_HEIGHT: u32 = 720;
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/game.rs
    /// The engine configuration the game is made for: the 1280 x 720 playfield letterboxed, 60
    /// fixed steps a second (at most 5 a frame), the space clear colour, the start gate on the
    /// start splash's Continue button, the engine paused while the page is hidden.
    pub fn engine_configuration() -> EngineConfiguration {
        EngineConfiguration {
            render_resolution: RenderResolution::Fixed { width: RENDER_WIDTH, height: RENDER_HEIGHT },
            fixed_update_rate: (1.0 / brixinvaders_rules::playfield::FIXED_STEP).round(),
            max_fixed_update_steps: 5,
            clear_color: palette::color(palette::SPACE),
            wait_for_start_action: true,
            start_gate: StartGateOptions { hit_region: Some(start_splash::CONTINUE_ID.to_string()), ..StartGateOptions::default() },
            pause_when_hidden: true,
            ..EngineConfiguration::default()
        }
    }
```

**Watch for.**
- The fixed-step rate comes from the rules crate's own step
  (`FIXED_STEP`), so the simulation and the engine cannot disagree.
- `max_fixed_update_steps` caps catch-up after a stall; the rest of the stall
  is discarded, never replayed (AGENT-README).
- `start_gate.hit_region` names the id of a hit region the game draws (the
  Continue button); a click or tap on it, or a key, is the start action
  (AGENT-README, THE START ACTION). Without a hit region, any click starts.
- `RenderResolution::Fixed` is what makes the engine letterbox the playfield
  into the canvas; the painters then draw in 1280 x 720 coordinates whatever
  the window's size.

### Configure a fixed, letterboxed playfield that waits for the start action

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/game.rs, CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs

**When you want this.** The table is laid out in fixed coordinates; whatever
the window's shape, the engine should scale it to fit, with bars in the game's
own ground colour.

**The shape.** One function returns the `EngineConfiguration`: a
`RenderResolution::Fixed` playfield and the clear colour of the letterbox
bars. Everything else is left at its default, including
`wait_for_start_action` (true): the engine waits for the start action.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/game.rs
/// The table's width (table units are playfield pixels; the canvas is letterboxed to 1280 x 800).
pub const WIDTH: f32 = layout::BASE_WIDTH;
/// The table's height.
pub const HEIGHT: f32 = layout::HEIGHT;
/// The newspaper's rustle: the CardsAndDice package's own card-slide sound.
pub const RUSTLE: &str = "sounds/card-slide-1.ogg";

/// The engine's configuration: a fixed 1280 x 800 playfield, letterboxed in the Night colour, waiting for the start
/// action (the page starts it at the title's first click).
pub fn configuration() -> EngineConfiguration {
    EngineConfiguration { render_resolution: RenderResolution::Fixed { width: WIDTH as u32, height: HEIGHT as u32 }, clear_color: Color::rgb(0x16, 0x21, 0x3A), ..EngineConfiguration::default() }
}
```

**Watch for.**
- Build the configuration with `..EngineConfiguration::default()`, so every
  field you do not name keeps the engine's default.
- With layers UNDER the engine's that draw something, the clear colour would
  have to be transparent (AGENT-README, CONFIGURATION); the artwork store's
  layer here draws nothing, so an opaque colour is fine.
- The table keeps its fixed width whatever the window's shape;
  `TableLayout::new(width)` and `GameDriver::relayout` exist for a table laid
  out at another width.

**See also.** "Describe the game to the engine in one configuration function";
"Open on a Continue button the engine waits for, on a fixed letterboxed
playfield"; "Start the engine and the sound from the title's first click" in
BLUEPRINTS-GameSoundAndMusic.md (how this game's start action arrives).

### Make the game over the host's engine and register what it needs

**When you want this.** The game has to touch the engine as it is made: give
the sound facade its sounds, make a particle surface, lay out the on-screen
controls, set the last input device so the first prompts are right, and set
the mixer levels from stored settings.

**The shape.** The game's constructor takes `&mut Engine`, a boxed storage and
a seed. It builds the session (which loads storage), builds the input action
map for the stored gamepad profile, and makes every engine registration. The
page's `GameHost::with_game_factory` closure calls it over the host's engine;
a test calls it over `Engine::new(..)`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/game.rs
    /// The game over an engine (made with [`Self::engine_configuration`]) and a store (the
    /// browser's local storage, or one that always fails); `seed` seeds the games' seeds (the
    /// frontend passes the time, a test a constant). Registers the sounds with the engine's
    /// sound facade and makes the particle surface.
    pub fn new(engine: &mut Engine, storage: Box<dyn GameStorage>, seed: i32) -> BrixInvadersGame {
        let session = GameSession::new(storage, seed);
        let profile = session.settings().gamepad_profile();
        let device = session.settings().last_input_device();
        let mut map = controls::new_map(profile);
        map.set_last_device(kind_of(device));
        engine.input.set_last_device_used(kind_of(device));
        loading::register_sounds(&mut engine.managers.audio);
        engine.managers.audio.cull_policy = CullPolicy::CullLowestPriority;
        let particles = ParticleEffects::new(&mut engine.managers.particles);
        touch::apply_layout(&mut engine.input.virtual_controls, touch::layout_for(GameScreen::Splash));
        let mut game = BrixInvadersGame {
            session,
            director: ScreenDirector::new(),
            playfield: PlayfieldPainter::new(),
            frame: FrameLists::default(),
            map,
            profile,
            music: MusicDirector::new(),
            particles,
            autopilot: None,
            started: false,
            waiting_time: 0.0,
            splash_time: 0.0,
            mouse_presses: 0,
            device,
            gamepad_status: String::new(),
            rumble_requests: 0,
        };
        game.director.follow(game.session.current_screen());
        game.apply_levels(engine);
        game
    }
```

The module comment gives the order a frontend follows:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/game.rs
//! HOW THE FRONTEND USES IT (the browser module and the frontend application do the rest):
//!
//! 1. `let mut engine = Engine::new(BrixInvadersGame::engine_configuration());`
//! 2. `let mut game = BrixInvadersGame::new(&mut engine, Box::new(local_storage), seed);`
//! 3. For every manifest entry ([`crate::assets::manifest`]): decode and call
//!    [`BrixInvadersGame::add_atlas`] / [`BrixInvadersGame::add_picture`]; give the fonts to the
//!    text facility under their keys; load the sounds into the audio engine under their keys;
//!    make the music streams openable under their keys.
//! 4. Drive the engine as the engine's documentation says (`handle_input`, `run_frame`, the
//!    platform requests, the renderer over `frame_output`). The game first shows the start
//!    splash; the Continue click or tap is the engine's start action.
```

**Watch for.**
- `CullPolicy::CullLowestPriority` makes the sound facade drop the
  lowest-priority voice when it runs out, so every cue carries a priority.
- The mixer levels are applied here and again in `on_started`, so the first
  sound after the start action is at the stored level.

**See also.** "Make the game over the host's engine when it needs the engine
to be built" (the page-side forms of the same factory); "Keep every sound cue
in one table from game events to effects" in BLUEPRINTS-GameSoundAndMusic.md.

### Make the game over the host's engine when it needs the engine to be built

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo (with_game_factory)

**When you want this.** A game that registers textures, builds a scene, makes particle surfaces,
lights, timers or on-screen controls as it is made - all of which need `&mut Engine`.

**The shape.** `GameHost::with_game_factory(config, options, |engine| game)`: the factory runs over
the host's engine (gamepad source and sound output already in place) and returns the game.
The Effects page builds the whole Scenes world plus its effects that way; the Save page
builds the world and the demo's timer and value.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/pages/effects.rs
/// The page.
#[component]
pub fn EffectsPage() -> Element {
    let demo = use_demo();
    let host = {
        let demo = demo.clone();
        use_hook(move || codebrix_gameengine::browser::GameHost::with_game_factory(scenes::configuration(), demo.host_options(), EffectsGame::build))
    };
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/pages/save_restore.rs
/// A host of the Scenes world with the save demo's timer and value.
pub fn new_world_host(demo: &Demo) -> GameHost {
    GameHost::with_game_factory(scenes::configuration(), demo.host_options(), |e| {
        let mut g = ScenesGame::default();
        if let Some(frames) = scenes::load_sheet(e) {
            g.world = scenes::build_world(e, frames);
        }
        save_restore::add_extras(e);
        g
    })
}
```

**Watch for.** The Scenes page shows the other way - `GameHost::with_options` with an empty game,
then a one-time `use_hook` that calls `host.with_game(|g, e| ..)` to build the world:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/pages/scenes.rs
pub fn ScenesPage() -> Element {
    let host = use_page_host(scenes::configuration, ScenesGame::default);
    let font = use_font(&host);
    {
        let host = host.clone();
        use_hook(move || {
            host.with_game(|g: &mut ScenesGame, e| {
                if let Some(frames) = scenes::load_sheet(e) {
                    g.world = scenes::build_world(e, frames);
                }
            });
        });
    }
```

**See also.** "Make the game over the host's engine and register what it needs" (a game whose
constructor takes the engine); "Restore a save into a fresh engine with public setters" in
BLUEPRINTS-SavesSettingsAndAssets.md.

## The start action

### Draw a start splash whose Continue button is the engine's start gate

**Also seen in.** AGENT-README "THE START ACTION"; CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/pages/start.rs

**When you want this.** A browser lets a page start sound only inside the
handler of a click, a tap or a key, and shows gamepads only after the page
was used. The game should say so plainly and make one Continue press start
both, so the title that follows already has music and a controller.

**The shape.** While the engine waits for its start action, `on_render` draws
the start splash. The splash adds a hit region with the id the engine
configuration's start gate names; a click or tap on it (or any key) is the
start action, which the engine handles inside the DOM event and then calls
`Game::on_started`. On frames before that the engine calls
`on_waiting_frame`, which the game uses for the button's pulse.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/screens/start_splash.rs
/// The Continue button's hit-region id.
pub const CONTINUE_ID: &str = "continue";

/// The first line.
pub const LOADED_LINE: &str = "Game loaded...";

/// The second line.
pub const CLICK_LINE: &str = "click Continue to begin";

/// The button's label.
pub const BUTTON_TEXT: &str = "CONTINUE";

/// The button's centre and size.
pub const BUTTON: (f64, f64, f64, f64) = (CENTER_X, 470.0, 360.0, 84.0);

/// Draws the start splash; `time` is seconds since the page began showing it.
pub fn paint(frame: &mut FrameLists, playfield: &mut PlayfieldPainter, time: f64) {
    playfield.star_speed = 0.35;
    playfield.paint_backdrop(frame, SpaceBackground::DarkPurple, Some(sprite_catalog::planet(7)), CENTER_X, 900.0, 1000.0, 0.95);
    frame.text(GAME_TITLE, CENTER_X + 4.0, 164.0, Face::Future, 84.0, 0xB000_0000, TextAlign::Center, 1.0);
    frame.text(GAME_TITLE, CENTER_X, 160.0, Face::Future, 84.0, palette::ACCENT, TextAlign::Center, 1.0);
    ui::panel(frame, CENTER_X, 400.0, 620.0, 300.0, 0.9);
    frame.centred(LOADED_LINE, CENTER_X, 300.0, Face::Future, 28.0, palette::TEXT);
    frame.centred(CLICK_LINE, CENTER_X, 345.0, Face::Thin, 22.0, palette::TEXT);
    let (x, y, w, h) = BUTTON;
    let pulse = 0.8 + (0.2 * (time * 3.0).sin());
    frame.rectangle(Layer::Overlay, x, y, w, h, palette::HIGHLIGHT, palette::ACCENT, 3.0, 14.0, 1.0);
    frame.text(BUTTON_TEXT, x, y, Face::Future, 34.0, palette::TEXT, TextAlign::Center, pulse);
    frame.hit_region(x, y, w, h, CONTINUE_ID);
    frame.centred("(or press any key)", CENTER_X, 535.0, Face::Thin, 15.0, palette::DIM);
    ui::footer(frame, "Sound and gamepads start with this click or tap");
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/screens/start_splash.rs
    #[test]
    fn the_start_splash_has_its_lines_and_a_continue_hit_region() {
        let mut frame = FrameLists::default();
        let mut playfield = PlayfieldPainter::new();
        paint(&mut frame, &mut playfield, 0.5);
        assert!(has_text(&frame.overlay, LOADED_LINE));
        assert!(has_text(&frame.overlay, CLICK_LINE));
        assert!(has_text(&frame.overlay, GAME_TITLE));
        let snapshot = frame.overlay.publish();
        assert_eq!(snapshot.hit_test(BUTTON.0 as f32, BUTTON.1 as f32).map(|r| r.id.as_str()), Some(CONTINUE_ID));
        assert!(snapshot.hit_test(100.0, 100.0).is_none());
    }
```

**Watch for.**
- A gamepad press cannot be the start action: before it, gamepads are not
  read (AGENT-README, THE START ACTION). The splash's wording says "click or
  tap".
- The frontend has no code for any of this; it is the engine's and the
  game's (MAINTAINER-README, THE FRONTEND APPLICATION).
- After the start action the game shows its own animated splash, then the
  title; the start splash is not one of the rules crate's screens.

**See also.** "Start a game behind a Continue button the game draws itself";
"Open on a Continue button the engine waits for, on a fixed letterboxed
playfield"; "Start the engine and the sound from the title's first click" in
BLUEPRINTS-GameSoundAndMusic.md.

### Start a game behind a Continue button the game draws itself

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders (its title screen), the Gamepad page's game (`games/pads.rs`)

**When you want this.** Every game with sound or gamepads. A browser starts sound only inside a
user action and shows gamepads only after one, so the engine waits for ONE click, tap or key:
the START ACTION. A "Game loaded... please click Continue" splash with a real button makes that
action obvious, and limiting the start to the button keeps a stray click elsewhere from
starting the game.

**The shape.** The configuration names a hit region: `config.start_gate.hit_region =
Some("continue")`. While `engine.is_waiting_for_start()`, `on_render` draws the button and
publishes a hit region with that id every frame. The click inside it starts the shared audio
engine inside the DOM event's handler, starts reading gamepads, and the game hears
`on_started(engine, StartAction::Click)`. The page loads assets meanwhile and sets a `ready`
flag on the game when they are in.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/first_run.rs
/// The playfield's size.
pub const WIDTH: f32 = 320.0;
/// The playfield's height.
pub const HEIGHT: f32 = 180.0;
/// The id of the Continue button's hit region.
pub const CONTINUE: &str = "continue";
/// Where the Continue button is (its centre, playfield pixels).
pub const CONTINUE_AT: (f32, f32) = (160.0, 110.0);
/// The Continue button's size.
pub const CONTINUE_SIZE: (f32, f32) = (110.0, 30.0);
/// The image library's key of Kenney's sheet.
pub const SHEET: &str = "space";
/// The ship's frame in the sheet.
pub const SHIP: &str = "playerShip1_blue.png";
/// The sound's key (the audio engine loads it under this name too).
pub const ZAP: &str = "zap";
/// The registered stream of the music.
pub const MUSIC_STREAM: &str = "music-a";

/// The engine's configuration for the first run.
pub fn configuration() -> EngineConfiguration {
    let mut config = EngineConfiguration { render_resolution: RenderResolution::Fixed { width: WIDTH as u32, height: HEIGHT as u32 }, clear_color: Color::rgb(8, 10, 30), ..EngineConfiguration::default() };
    config.start_gate.hit_region = Some(CONTINUE.to_string());
    config
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/first_run.rs
    fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        let ui = FontKey::new("ui");
        let hud = &mut self.hud;
        hud.clear();
        // A field of stars that does not need any picture.
        for i in 0..40 {
            let x = (i as f32 * 73.0) % WIDTH;
            let y = (i as f32 * 37.0 + engine.time() as f32 * (8.0 + (i % 5) as f32 * 6.0)) % HEIGHT;
            hud.rectangle(x, y, 1.5, 1.5, Color::rgb(200, 210, 255), RectangleOptions::default());
        }
        if engine.is_waiting_for_start() {
            // No text before the font is in (the engine would warn that the font is missing).
            if self.ready {
                hud.text("Game loaded... please click Continue to begin...", WIDTH / 2.0, 60.0, &ui, 12.0, Color::WHITE, TextOptions::default());
                let (x, y) = CONTINUE_AT;
                let (w, h) = CONTINUE_SIZE;
                hud.rectangle(x, y, w, h, Color::rgb(60, 90, 200), RectangleOptions { stroke: Color::WHITE, stroke_width: 1.0, corner_radius: 6.0, ..RectangleOptions::default() });
                hud.text("Continue", x, y, &ui, 14.0, Color::WHITE, TextOptions::default());
                hud.hit_region(x, y, w, h, CONTINUE);
            }
```

The page loads the font, the atlas, a sound and the music stream, then lets the splash show:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/pages/start.rs
/// Loads what the first run needs into its host, then lets it show its Continue button.
pub async fn load_first_run(demo: Demo, host: GameHost) -> Result<String, String> {
    demo.add_font(&host).await?;
    let frames = demo.add_sheet(&host, first_run::SHEET).await?;
    demo.add_sound(&host, first_run::ZAP, names::ZAP_OGG).await?;
    demo.add_music(&host, first_run::MUSIC_STREAM, names::MUSIC_A_OGG).await?;
    host.with_game(|g: &mut FirstRun, _| g.ready = true).ok_or("the game host is busy")?;
    Ok(format!("loaded: the font, the sheet ({frames} frames), the sound, the music stream"))
}
```

**Watch for.**
- Draw the region every waiting frame, with exactly the configured id; a start gate whose
  region is never drawn can then only be started by a key (AGENT-README, COMMON PITFALLS).
- `keys_start` stays true by default, so a key also starts the game; `allowed_keys` can
  narrow it. Escape and the bare modifier keys never count, nor does a gamepad press.
- With `run_world_while_waiting` (default true) the world runs while waiting - here the star
  field moves on `engine.time()` - but `on_fixed_update` and `on_frame` wait for the start.
- Without a hit region (the Loop, Input, Sound, Scenes pages) any click on the canvas or key
  starts the game.

**See also.** "Draw a start splash whose Continue button is the engine's start gate";
"Skip the start gate on a page that needs no sound"; "Start music from the start action" in
BLUEPRINTS-GameSoundAndMusic.md.

### Open on a Continue button the engine waits for, on a fixed letterboxed playfield

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo, .../BrixInvaders, .../GoddessTempleDiscovery (each game's own start screen)

**When you want this.** A browser lets a page start sound only inside a user action, so a
game with sound opens on a screen that asks for one. With a card table you also want a
fixed table size, so positions in table units never change with the window.

**The shape.** `EngineConfiguration` with `RenderResolution::Fixed` (the engine letterboxes
the playfield into the canvas) and `start_gate.hit_region` naming the game's own button.
While `engine.is_waiting_for_start()` the game draws its opening screen with a hit region of
that id; the engine counts a click or tap only inside it, starts the audio in that event,
and calls `Game::on_started`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
/// The table's size (table units are playfield pixels).
pub const WIDTH: f32 = 1280.0;
/// The table's height.
pub const HEIGHT: f32 = 800.0;
const CX: f32 = WIDTH / 2.0;
/// The id of the opening screen's Continue button (the start action).
pub const CONTINUE: &str = "continue";
/// The font key the game adds (Roboto, compiled into the frontend).
pub const FONT: &str = "ui";
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
/// The engine's configuration: a fixed 1280 x 800 playfield, letterboxed, waiting for the Continue click.
pub fn configuration() -> EngineConfiguration {
    let mut config = EngineConfiguration::default();
    config.render_resolution = RenderResolution::Fixed { width: WIDTH as u32, height: HEIGHT as u32 };
    config.clear_color = Color::rgb(3, 11, 18);
    config.start_gate.hit_region = Some(CONTINUE.to_string());
    config
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
        if engine.is_waiting_for_start() {
            hud.text("THE FORTUNE TABLE", CX, 300.0, &font, 40.0, GOLD, TextOptions::default());
            hud.text("Cards and dice are ready... please click Continue to begin...", CX, 360.0, &font, 18.0, CREAM, TextOptions::default());
            hud.rectangle(CX, 430.0, 220.0, 54.0, Color::rgb(0xb6, 0x97, 0x57), RectangleOptions { stroke: GOLD, stroke_width: 1.0, corner_radius: 10.0, ..RectangleOptions::default() });
            hud.text("Continue", CX, 430.0, &font, 20.0, BAR, TextOptions::default());
            hud.hit_region(CX, 430.0, 220.0, 54.0, CONTINUE);
            self.hud = hud;
            let snapshot = self.hud.publish();
            engine.submit(10, snapshot);
            return;
        }
```

The game's own click handling ignores the Continue region, which belongs to the engine:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
    fn click(&mut self, at: Vector2) {
        if self.inspect.is_some() {
            self.inspect = None;
            self.cards.table.set_input_enabled(true);
            return;
        }
        let hit = self.hud.published().hit_test(at.x, at.y).map(|h| h.id.clone());
        if let Some(id) = hit {
            if id != CONTINUE {
                self.press(&id);
            }
        }
    }
```

**Watch for.**
- The engine ships no widgets: the button is a rectangle, a text and a hit region the game
  draws itself.
- The sample sets the first table up at the start action, not before, so the first deck's
  fetching and drawing are timed from that click (MAINTAINER-README).
- The walkthrough checks the OUTCOME, not just the request: `host.stats()` has
  `audio_start_asked_in_event` and `audio_started_in_event`, and the second is waited for
  because the browser resumes the audio a moment later (see "Check that the start click
  really started the sound" in BLUEPRINTS-TestingGames-InPageSelfTests.md).

**See also.** "Start a game behind a Continue button the game draws itself"; "Make the game's
buttons from hit regions and route them by id" in BLUEPRINTS-InputAndControls.md. The
AGENT-README section THE START ACTION.

### Skip the start gate on a page that needs no sound

**Also seen in.** games/coordinates.rs, games/particle_test.rs, games/slider.rs, games/pixel_frames.rs, games/pixels.rs

**When you want this.** A game or demo with no sound and no gamepads: it should run as soon as it
is shown.

**The shape.** `wait_for_start_action: false` in the configuration. For a host made after the
page already had its start action (a restored save), `host.start_now()` starts it without
another one.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/drawing.rs
/// The engine's configuration: 320 x 256 letterboxed into the canvas; starts at once (no sound on this page).
pub fn configuration(filter: RenderScalingFilter) -> EngineConfiguration {
    EngineConfiguration { render_resolution: RenderResolution::Fixed { width: WIDTH, height: HEIGHT }, scaling_filter: filter, wait_for_start_action: false, clear_color: Color::rgb(40, 20, 50), ..EngineConfiguration::default() }
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/pages/save_restore.rs
    // The player had started the game before: the restored one runs at once.
    host.start_now();
    (host, differences)
```

**Watch for.** A game that starts without a start action has no gamepads and, if the audio engine
was never started on the page, no sound (`engine.rumble` answers `NotStarted`).

## The loop: callbacks and fixed steps

### Implement the engine's Game callbacks: start, fixed step, render

**Also seen in.** AGENT-README "A COMPLETE SMALL GAME"

**When you want this.** The heart of every game on the engine: what happens at
the start action, on every fixed simulation step, and on every rendered frame.

**The shape.** `on_started` runs once, at the start of the first frame after
the start action (the action itself started the sound inside its DOM event):
the game marks itself started, applies the mixer levels and starts the music.
`on_waiting_frame` runs on frames before the start (the splash animates with
it). `on_fixed_update` runs the simulation at the configured rate and returns
early while the engine waits for the start. `on_render` clears the game's draw
lists, paints the splash or the current screen into them, and submits each
list to the engine at its z-order.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/game.rs
impl Game for BrixInvadersGame {
    fn on_started(&mut self, engine: &mut Engine, action: StartAction) {
        self.started = true;
        self.session.write_log(format!("started by {action:?}: sound and gamepads on"));
        self.apply_levels(engine);
        self.music.start(&mut engine.managers.music);
        self.carry_out(engine);
    }

    fn on_waiting_frame(&mut self, _engine: &mut Engine, frame: &FrameTime) {
        self.waiting_time += frame.delta;
    }

    fn on_fixed_update(&mut self, engine: &mut Engine, step: FixedUpdateStep) {
        if engine.is_waiting_for_start() {
            return;
        }
        self.step(engine, step.delta_seconds);
    }

    fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        self.frame.clear();
        if !self.started && engine.is_waiting_for_start() {
            start_splash::paint(&mut self.frame, &mut self.playfield, self.waiting_time);
        } else {
            let mut context = PaintContext {
                session: &self.session,
                frame: &mut self.frame,
                playfield: &mut self.playfield,
                device: self.device,
                profile: self.profile,
                gamepad_status: &self.gamepad_status,
            };
            self.director.paint(&mut context);
            if self.session.current_screen() == GameScreen::Splash {
                splash::paint(&mut self.frame, splash::alpha_at(self.splash_time));
            }
            self.particles.draw(&engine.managers.particles, &mut self.frame.particles);
        }
        let (world, particles, overlay) = self.frame.publish();
        engine.submit(WORLD_Z, world);
        engine.submit(PARTICLES_Z, particles);
        engine.submit(OVERLAY_Z, overlay);
    }
```

The fixed step reads input through the action map, lets the autopilot fill in
when the player gave none, advances the session, follows its screen changes
(switching the touch layout), turns game events into particles and flashes,
and carries out what the session asked for:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/game.rs
    fn step(&mut self, engine: &mut Engine, dt: f64) {
        let screen = self.session.current_screen();
        let wanted = self.session.settings().gamepad_profile();
        if wanted != self.profile {
            self.profile = wanted;
            self.map.set_profile(controls::profile_for(wanted));
        }
        let interval = if screen == GameScreen::HighScoreEntry { controls::NAME_ENTRY_REPEAT_INTERVAL } else { controls::REPEAT_INTERVAL };
        controls::set_menu_repeat(&mut self.map, interval);
        self.map.update(&mut engine.input, dt);
        let clicked = self.read_clicks(engine);
        let mut menu = controls::read_menu(&self.map, clicked);
        let mut play = controls::read_play(&self.map);
        if let Some(pilot) = &self.autopilot {
            if !menu.has_any_input() {
                menu = pilot.menu(&self.session);
            }
            if !play.has_any_input() {
                play = pilot.play(&self.session);
            }
        }
        self.session.update(dt, menu, play);
        if self.session.current_screen() == GameScreen::Splash {
            self.splash_time += dt;
            if splash::is_complete(self.splash_time) {
                self.session.notify_splash_complete();
            }
        }
        for (from, to) in self.session.take_screen_changes() {
            self.director.follow(to);
            if from == GameScreen::SectorBriefing && to == GameScreen::Playing {
                self.playfield.clear_flashes();
            }
            let layout = touch::layout_for(to);
            if touch::current_layout(&engine.input.virtual_controls) != Some(layout) {
                touch::apply_layout(&mut engine.input.virtual_controls, layout);
            }
        }
        self.director.update(dt);
        self.playfield.update(dt);
        let events = self.session.take_events();
        if !events.is_empty() {
            self.particles.emit(&mut engine.managers.particles, &events);
            self.playfield.add_flashes(&events);
        }
        let device = device_of(self.map.last_device());
        if device != self.device {
            self.device = device;
            self.session.note_device(device);
        }
        self.gamepad_status = self.describe_gamepads(engine);
        self.carry_out(engine);
    }
```

**Watch for.**
- All simulation runs in `on_fixed_update`; `on_render` only draws. That keeps
  the game deterministic at any frame rate.
- The game's own `started` flag and `engine.is_waiting_for_start()` together
  decide whether the pre-start splash is drawn.
- Inside a fixed step the engine's per-frame input lists hold what arrived
  since the previous step, each event seen by exactly one step (AGENT-README,
  THE INPUT LATCH); the action map is updated once per step.
- A stall's extra steps beyond `max_fixed_update_steps` are discarded, never
  replayed; after a pause or a hidden tab nothing is replayed either
  (AGENT-README, THE FIXED STEP IS ON BY DEFAULT).

**See also.** "Carry out the session's requests: sounds, levels, music, links,
rumble" in BLUEPRINTS-GameRulesCratesAndState.md; "Draw each frame into three
z-ordered draw lists and submit them to the engine" in
BLUEPRINTS-GameGraphicsAndText.md.

### Run the rules in fixed steps and see how many ran in a frame

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/game.rs

**When you want this.** Rules that must not depend on the display's frame rate. The engine runs
`on_fixed_update` in fixed steps (60 a second by default) from the browser's animation frames,
with a cap on catch-up steps, and draws once a frame.

**The shape.** `FixedUpdateStep` carries `delta_seconds`, the step's `index_in_cycle` and the
`steps_in_cycle` of this frame. Summing `delta_seconds` gives the simulation's own time (it
stops in a pause); `FrameTime::time` is the frame clock (it never stops). The engine reports
the step clock's rate and cap.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/loop_time.rs
impl Game for LoopGame {
    fn on_started(&mut self, _engine: &mut Engine, action: StartAction) {
        self.started = Some(action);
        self.events.push(EngineEvent::Started(action));
    }

    fn on_fixed_update(&mut self, _engine: &mut Engine, step: FixedUpdateStep) {
        self.steps += 1;
        self.sim_time += step.delta_seconds;
        if step.index_in_cycle == 0 {
            self.last_frame_steps = step.steps_in_cycle;
            self.most_steps_in_a_frame = self.most_steps_in_a_frame.max(step.steps_in_cycle);
        }
    }
```

A paused game is still drawn: one hand turns with the simulation's time, one with the frame
clock:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/loop_time.rs
    fn on_render(&mut self, engine: &mut Engine, frame: &FrameTime) {
        let list = &mut self.hud;
        list.clear();
        let centre = Vector2::new(230.0, 100.0);
        list.circle(centre.x, centre.y, 52.0, Color::rgb(30, 40, 80), Default::default());
        // The simulation's hand (stops while paused) and the frame clock's hand (never stops).
        for (angle, length, colour) in [((self.sim_time * 90.0) as f32, 48.0, Color::YELLOW), ((frame.time * 30.0) as f32, 36.0, Color::rgb(120, 200, 255))] {
            list.push_transform(Transform2D::rotation_degrees_about(angle, centre));
            list.rectangle(centre.x, centre.y - length / 2.0, 4.0, length, colour, RectangleOptions::default());
            list.pop_transform();
        }
        let state = if engine.is_waiting_for_start() { "WAITING for the start action (click or press a key)".to_string() } else if engine.is_paused() { format!("PAUSED ({})", engine.pause_reasons().names().join(", ")) } else { "RUNNING".to_string() };
        hud::lines(list, &[
            state,
            format!("rate {:.0} steps/s, cap {} a frame", engine.step_clock().rate(), engine.step_clock().max_steps()),
            format!("steps {}   last frame {}   most {}", self.steps, self.last_frame_steps, self.most_steps_in_a_frame),
            format!("engine time {:.2} s   sim {:.2} s", engine.time(), self.sim_time),
            format!("frames: running {} paused {} waiting {}", self.running_frames, self.paused_frames, self.waiting_frames),
            format!("fps {:.0}   page hidden {}   focus {}", engine.frames_per_second(), engine.is_page_hidden(), engine.has_focus()),
            format!("events {}", self.events.len()),
        ]);
        let snapshot = list.publish();
        engine.submit(10, snapshot);
    }
```

**Watch for.**
- `max_fixed_update_steps` (default 5) caps catch-up; the rest of a stall is discarded, never
  replayed, and after a pause or a hidden tab nothing is replayed (AGENT-README).
- Keep `on_fixed_update` cheap: up to the cap run in one frame (PERFORMANCE TIPS).
- `fixed_update_rate: 0.0` turns fixed steps off; `on_frame` then gets the frame's delta.

### Implement the Game callbacks for a table game on the CardsAndDice attachment

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs

**When you want this.** A turn-based table: the CardsAndDice attachment owns
the table (it draws the cards and dice, feeds it the pointer, plays its sounds),
your game adds the rules, the HUD and the pacing.

**The shape.** `on_started` registers the table's sounds; `on_frame` runs the
game's step (input, `cards.update`, the driver); `on_paused_frame` keeps the
table updating while paused; `on_render` paints the HUD, the table between
its layers, and submits the list. The step measures its own frame delta from
`engine.time()`, capped at a quarter second.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/game.rs
impl Game for TableGame {
    fn on_started(&mut self, engine: &mut Engine, action: StartAction) {
        self.started = Some(action);
        // The five table sounds by their catalog keys; the newspaper's rustle is one of them (card-slide-1).
        self.cards.register_sounds(engine);
    }

    fn on_frame(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        self.step(engine);
    }

    fn on_paused_frame(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        self.cards.update(engine);
    }

    fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        self.draw(engine);
    }
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/game.rs
    fn step(&mut self, engine: &mut Engine) {
        self.frames += 1;
        let now = engine.time();
        let dt = self.last_time.map_or(0.0, |t| (now - t).max(0.0)).min(0.25);
        self.last_time = Some(now);
        self.input(engine);
        self.cards.update(engine);
        if !self.driver.panes_open {
            self.cards.table.set_input_enabled(true);
        }
        if self.driver.is_waiting_to_start() && self.preparation.and_then(|p| self.cards.preparation(p)).is_none_or(|p| p.is_complete()) {
            self.preparation = None;
            self.timing.dealt_at = Some(web::now_ms());
            if let Err(e) = self.driver.start_game(&mut self.cards.table) {
                codebrix_gameengine::logging::warn_once("goddess-start", &format!("the game could not start: {e}"));
            }
        }
```

**Watch for.**
- `cards.update(engine)` advances the table by the engine's simulated time,
  so a pause stops the table's animations too.
- Drain the table's events every update (the session does it in
  `update_queue`): with the CardsAndDice event hold on, a table nobody drains
  stalls after its first dealt card (CardsAndDice AGENT-README, THE EVENT
  HOLD).

**See also.** CardsAndDice AGENT-README, "4. ATTACHING THE TABLE".

### Drive a platformer runner from the action map and count trigger contacts

**Also seen in.** games/platformer.rs

**When you want this.** Run and jump on a tile world: horizontal speed from the input axis, a jump
only when standing, and the coins the runner touches.

**The shape.** In each fixed step, after `map.update`, read the axis and the jump, read the
sprite's velocity and set a new one (jump only when the vertical speed is about zero), then
drain `collisions.take_contacts()` and count `ContactKind::Trigger`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/scenes.rs
    fn on_fixed_update(&mut self, engine: &mut Engine, step: FixedUpdateStep) {
        self.map.update(&mut engine.input, step.delta_seconds);
        let Some(world) = self.world else { return };
        let run = self.map.get_axis("Left", "Right", Some(GamepadStick::Left), false);
        let jump = self.map.was_pressed("Jump");
        if let Some(s) = engine.managers.sprites.get_mut(world.runner) {
            let v = s.movement.velocity();
            // A jump only from the ground (standing: no vertical speed).
            let vy = if jump && v.y.abs() < 0.01 { -11.0 } else { v.y };
            s.movement.set_velocity(Vector2::new(run * 6.0, vy));
        }
        if jump {
            self.jumps += 1;
        }
        let dt = step.delta_seconds as f32;
        if let Some(v) = engine.managers.views.view_mut(world.view) {
            let zoom = v.viewport().zoom();
            if self.map.is_held("ZoomIn") {
                v.viewport_mut().snap_zoom((zoom * (1.0 + dt)).min(4.0));
            }
            if self.map.is_held("ZoomOut") {
                v.viewport_mut().snap_zoom((zoom / (1.0 + dt)).max(0.5));
            }
        }
        if self.map.was_pressed("Boxes") {
            self.toggle_boxes(engine);
        }
        if self.map.was_pressed("Split") {
            self.toggle_split(engine);
        }
        for contact in engine.managers.collisions.take_contacts() {
            if contact.kind == ContactKind::Trigger {
                self.coins += 1;
            }
        }
    }
```

**Watch for.** The contacts are a bounded queue: drain them every step or lose them silently.

### Tick timers and drain their ticks

**Also seen in.** games/save_restore.rs (a timer saved and restored)

**When you want this.** "Every quarter second", "once, after a second" - in simulated time, so they
stop with a pause.

**The shape.** `timers.add(Some(name), TimerType::PreCycle | PostCycle, TimerCycles::Repeating |
Once, seconds)`; each fixed step, `take_ticks()` drains the ticks and the game matches on
`tick.name`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/effects.rs
        g.repeating = m.timers.add(Some("drain"), TimerType::PreCycle, TimerCycles::Repeating, 0.25).ok();
        let _ = m.timers.add(Some("once"), TimerType::PostCycle, TimerCycles::Once, 1.0);
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/effects.rs
        for tick in engine.managers.timers.take_ticks() {
            match tick.name.as_deref() {
                Some("drain") => {
                    self.ticks += 1;
                    if let Some(bar) = self.bar.and_then(|b| engine.managers.components.health_bar_mut(b)) {
                        let v = bar.value();
                        bar.set_value(if v <= 5.0 { 100.0 } else { v - 5.0 });
                    }
                }
                Some("once") => self.once_ticks += 1,
                _ => {}
            }
        }
        self.component_events.extend(engine.managers.components.take_events());
    }
```

**Watch for.**
- Repeats keep their schedule; after a stall a timer ticks once and counts the missed ones
  (`tick.missed`).
- With `run_world_while_waiting` the timers already run on the opening screen: start
  time-limited things in `on_started`.

### Take a collected item off the map when the player touches it

**Also seen in.** games/scenes.rs (counting trigger contacts only)

**When you want this.** Coins, keys, power-ups placed as tiles.

**The shape.** Drain the contacts; for a `Trigger` contact whose second party is
`ColliderOwner::Tile(tile)`, look the tile up, and if it is a coin clear its frame and its
collision type.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/platformer.rs
        // Coins: a trigger contact with a coin tile takes it off the map (water is a trigger too: it does nothing).
        for contact in engine.managers.collisions.take_contacts() {
            if contact.kind != ContactKind::Trigger {
                continue;
            }
            if let ColliderOwner::Tile(tile) = contact.second {
                let coin = engine.managers.scenes.layer(tile.layer).and_then(|l| l.tile(tile.column, tile.row)).is_some_and(|t| t.frame.is_some_and(|f| (f.x, f.y) == (2, 1)));
                if !coin {
                    continue;
                }
                if let Some(t) = engine.managers.scenes.layer_mut(tile.layer).and_then(|l| l.tile_mut(tile.column, tile.row)) {
                    if t.frame.is_some() {
                        t.frame = None;
                        t.collision_type = TileCollisionType::None;
                        self.coins += 1;
                    }
                }
            }
        }
```

**Watch for.** Clearing `collision_type` matters: a tile without a frame but still a trigger keeps
reporting. The collision sync is incremental, so changed tiles are picked up next step.

## Pausing and the page's lifecycle

### Hear the start, pauses and the page being hidden

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders (pause on hidden)

**When you want this.** A game that reacts to its lifecycle: count frames while running, paused or
waiting; show a pause screen; know the tab went to the background.

**The shape.** The `Game` trait's callbacks (all with empty defaults): `on_frame`,
`on_paused_frame`, `on_waiting_frame`, `on_paused(reasons)`, `on_resumed`, `on_page_hidden`,
`on_page_shown`. The same events are also a queue (`engine.take_events()`); here the game
records them as `EngineEvent` values for its read-out.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/loop_time.rs
    fn on_frame(&mut self, _engine: &mut Engine, _frame: &FrameTime) {
        self.running_frames += 1;
    }

    fn on_paused_frame(&mut self, _engine: &mut Engine, _frame: &FrameTime) {
        self.paused_frames += 1;
    }

    fn on_waiting_frame(&mut self, _engine: &mut Engine, _frame: &FrameTime) {
        self.waiting_frames += 1;
    }

    fn on_paused(&mut self, _engine: &mut Engine, reasons: PauseReasons) {
        self.events.push(EngineEvent::Paused(reasons));
    }

    fn on_resumed(&mut self, _engine: &mut Engine) {
        self.events.push(EngineEvent::Resumed);
    }

    fn on_page_hidden(&mut self, _engine: &mut Engine) {
        self.events.push(EngineEvent::PageHidden);
    }

    fn on_page_shown(&mut self, _engine: &mut Engine) {
        self.events.push(EngineEvent::PageShown);
    }
```

**Watch for.**
- `pause_when_hidden` is on by default: a hidden page pauses with `PauseReasons::PAGE_HIDDEN`
  and comes back without a burst of catch-up steps. `on_page_hidden` runs while the page is
  hidden (the browser draws no frames then; the host delivers it at once).
- While paused nothing simulates, but input keeps flowing and the frame is drawn, so a pause
  menu runs in `on_paused_frame`.

### Pause the game's own way when the page is hidden

**Also seen in.** AGENT-README "LIFECYCLE AND PAUSE"

**When you want this.** The player switches tabs mid-game. The engine pauses
itself (`pause_when_hidden: true`), but when the player comes back the game
should be on its own pause menu, not mid-action, and the music should be held
where it was, not restarted.

**The shape.** The engine calls `Game::on_page_hidden` and `on_page_shown`.
On hide, the game simulates a press of its pause action when it is playing (so
the next step opens the pause menu through the same path as a key), tells its
music director the page is hidden, and carries out any requests. On show, it
tells the director the page is shown.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/game.rs
    fn on_paused(&mut self, _engine: &mut Engine, reasons: PauseReasons) {
        self.session.write_log(format!("engine paused ({reasons:?})"));
    }

    fn on_page_hidden(&mut self, engine: &mut Engine) {
        // The game's own pause menu is up when the player comes back (the engine pauses itself
        // meanwhile); the music pauses where it is.
        if self.session.current_screen() == GameScreen::Playing {
            self.map.simulate_press(controls::PAUSE);
        }
        self.music.page_hidden(&mut engine.managers.music);
        self.session.write_log("page hidden - engine paused");
        self.carry_out(engine);
    }

    fn on_page_shown(&mut self, engine: &mut Engine) {
        self.music.page_shown(&mut engine.managers.music);
        self.session.write_log("page shown");
        self.carry_out(engine);
    }
```

**Watch for.**
- `simulate_press` on the action map means the pause goes through the same
  route as a real Escape or Start press: one code path for the pause menu.
- The self-test proves the music stream is held (same stream id, position
  standing still) rather than stopped and restarted (see "Check the music,
  the pause duck and page hiding from engine and audio state" in
  BLUEPRINTS-TestingGames-InPageSelfTests.md).

**See also.** "Hear the start, pauses and the page being hidden"; "Turn musical
moments into cross-fades, stingers and ducks over the engine's music director"
in BLUEPRINTS-GameSoundAndMusic.md.

### Pause, stop and change the step rate from the page

**When you want this.** Page controls (or a game's own menu) that pause and resume, stop and start
again, or change how many fixed steps run per second.

**The shape.** `engine.pause()` / `resume()` (the GAME reason only), `stop()` / `start()` (frames
are still drawn while stopped), `set_fixed_update_rate(rate)`; read back with `is_paused()`,
`state()` and `step_clock().rate()`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/pages/loop_time.rs
    let h = host.clone();
    let (state, paused, rate) = h.with_engine(|e| (e.state(), e.is_paused(), e.step_clock().rate())).unwrap_or((EngineState::WaitingForStart, false, 60.0));
    let (pause, stop, r30, r60, r120) = (host.clone(), host.clone(), host.clone(), host.clone(), host.clone());
    let events = host.with_game(|g: &mut LoopGame, _| format!("{:?}", g.events)).unwrap_or_default();
    rsx! {
        PageHead { title: "Loop, time and pause",
            p { "The engine runs its game in FIXED STEPS (60 a second by default) from the browser's animation frames, with a cap on catch-up steps, then draws once a frame. The yellow hand turns with the simulation's time and stops when the engine is paused; the blue hand turns with the frame clock and never stops: a paused game is still drawn." }
            p { "It waits for the START ACTION first (any click on the canvas or key, here: this game has no button). It pauses itself while the page is hidden (another tab in front) and comes back without a burst of catch-up steps." }
        }
        PageCanvas { host: host.clone(), font, label: "The loop and pause demo: click to start" }
        Row {
            button { class: BUTTON, onclick: move |_| { pause.with_engine(|e| if e.is_paused() { e.resume() } else { e.pause() }); }, if paused { "Resume" } else { "Pause" } }
            button { class: BUTTON_QUIET, onclick: move |_| { stop.with_engine(|e| if e.state() == EngineState::Stopped { e.start() } else { e.stop() }); }, if state == EngineState::Stopped { "Start again" } else { "Stop" } }
            span { class: READOUT, "steps per second:" }
            button { class: BUTTON_QUIET, onclick: move |_| { r30.with_engine(|e| e.set_fixed_update_rate(30.0)); }, "30" }
            button { class: BUTTON_QUIET, onclick: move |_| { r60.with_engine(|e| e.set_fixed_update_rate(60.0)); }, "60" }
            button { class: BUTTON_QUIET, onclick: move |_| { r120.with_engine(|e| e.set_fixed_update_rate(120.0)); }, "120" }
        }
        p { id: "loop-state", class: "mt-2 {READOUT}", "state {state:?}, paused {paused}, rate {rate:.0}" }
        p { id: "loop-events", class: READOUT, "events: {events}" }
    }
```

**Watch for.** `resume()` lifts only the game's own pause: a hidden page's pause lasts until the
page is shown again (AGENT-README, LIFECYCLE AND PAUSE).

## Logs and unattended play

### Keep a bounded, prefixed game log that tests and the console both read

**When you want this.** You want one line per meaningful event ("screen: Title
-> ShipSelect", "game over: ...") in the browser console during play, and the
same lines readable from a unit test or the in-page self-test, without
unbounded memory growth.

**The shape.** `GameLog` prefixes each line, sends it to the engine's logger
(which the host routes to the browser console when `console_log` is on), and
keeps the most recent `CAPACITY` lines in a `VecDeque` with a running total.
Tests and the self-test search it with `contains` / `any_containing`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/log.rs
/// The prefix of every line.
pub const PREFIX: &str = "[BrixInvaders] ";

/// The game's log (see the module documentation).
#[derive(Clone, Debug, Default)]
pub struct GameLog {
    lines: VecDeque<String>,
    total: u64,
}

impl GameLog {
    /// How many lines are kept.
    pub const CAPACITY: usize = 512;

    /// An empty log.
    pub fn new() -> GameLog {
        GameLog::default()
    }

    /// Writes a line (the prefix is added).
    pub fn write(&mut self, text: impl AsRef<str>) {
        let line = format!("{PREFIX}{}", text.as_ref());
        logging::log(LogLevel::Information, &line);
        if self.lines.len() >= Self::CAPACITY {
            self.lines.pop_front();
        }
        self.lines.push_back(line);
        self.total += 1;
    }

    /// The kept lines, oldest first.
    pub fn lines(&self) -> impl Iterator<Item = &str> {
        self.lines.iter().map(String::as_str)
    }

    /// Whether a kept line equals `line` (prefix included).
    pub fn contains(&self, line: &str) -> bool {
        self.lines.iter().any(|l| l == line)
    }

    /// Whether a kept line contains `text`.
    pub fn any_containing(&self, text: &str) -> bool {
        self.lines.iter().any(|l| l.contains(text))
    }

    /// How many lines were ever written.
    pub fn total(&self) -> u64 {
        self.total
    }
}
```

**Watch for.**
- Helpers that are not the session (the playfield painter, the music
  director) keep their own lines and hand them over with `take_log()`; the
  game folds them into the session's log in `carry_out`, so there is one log.
- The self-test reads lines by their stable text ("game over:", "new game:",
  "link: opening"), so treat those words as an interface.

**See also.** "Tee the engine's log to the console and a buffer the
walkthrough checks" in BLUEPRINTS-TestingGames-InPageSelfTests.md (the
engine's own log lines, kept by the page).

### Drive the game with an autopilot through the player's input path

**When you want this.** A self-test or a long host test should play real
games unattended - walk the menus, play, lose, enter a score - while real
input still works beside it.

**The shape.** `AutoPilot` wraps the rules crate's attract-mode pilot. On
menu screens it waits a short delay and confirms (on the title it moves to
Play first); while playing it asks the pilot for play input. The game's fixed
step uses the pilot's input only when the player gave none; the self-test and
host tests switch it on with `set_autopilot(true)`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/session/auto_pilot.rs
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
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/game.rs
    /// Turns the unattended autopilot on (a self-test): it walks the menus and plays when the
    /// player gives no input.
    pub fn set_autopilot(&mut self, on: bool) {
        self.autopilot = on.then(AutoPilot::new);
    }
```

**Watch for.** Because the autopilot's input goes through the same session
update as the player's, everything the self-test sees (sounds, music, scores,
storage) is what a player would cause.

**See also.** "Play an attract-mode demo through the same input value" in
BLUEPRINTS-GameRulesCratesAndState.md (the rules crate's pilot the autopilot
wraps).
