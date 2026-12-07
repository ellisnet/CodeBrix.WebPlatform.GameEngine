# CodeBrix.WebPlatform.GameEngine Blueprints: Testing games in the page

These recipes test a game where it really runs: in the page, on the real
engine, with the real canvas and the real sound. Each sample has a self-test
switched on from the address - a walkthrough of the whole game, or a page of
grouped checks - that reports PASS and FAIL lines on the console and in the
page's title, carries its counts across a reload, lets an autopilot or a
pinned golden game play to the end, and checks an exported file. Input that a
page cannot fake for itself comes from an outside driver: the self-test writes
ACTION lines asking for real clicks, keys, taps, drags and right clicks, and
waits for the driver to perform them, so the start action, user activation
and the browser's refusals are tested as a player meets them. Other checks
read the result back: pixels copied off the WebGPU canvas and compared with the
blending arithmetic, a texture read back from the GPU, the layout a card
composer reports, a simulated gamepad put at the engine's seam, the music and
the pause duck read from engine and audio state, a stream's requests counted,
and the engine's log kept so a check can assert on its warnings.

Reach for this file when a host test is not enough - when what you need to
prove depends on the browser: the GPU, the audio context, user activation, the
page being hidden or shown, or the files the backend really serves. The
native and .NET tests that run without a browser are in the companion file.

This file is one of the CodeBrix.WebPlatform.GameEngine blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Run an in-page self-test of the real game from ?selftest](#run-an-in-page-self-test-of-the-real-game-from-selftest)
- [Run a self-test across a reload by carrying its counts in the address](#run-a-self-test-across-a-reload-by-carrying-its-counts-in-the-address)
- [Run an unattended walkthrough that carries its counts across a reload in session storage](#run-an-unattended-walkthrough-that-carries-its-counts-across-a-reload-in-session-storage)
- [Run grouped checks on a self-test page and choose the groups from the address](#run-grouped-checks-on-a-self-test-page-and-choose-the-groups-from-the-address)
- [Show one game host at a time on the self-test page](#show-one-game-host-at-a-time-on-the-self-test-page)
- [Walk a card table through every screen in the page and report PASS or FAIL lines](#walk-a-card-table-through-every-screen-in-the-page-and-report-pass-or-fail-lines)
- [Wait on the game from page code without blocking it](#wait-on-the-game-from-page-code-without-blocking-it)
- [Let an autopilot play a whole game inside the self-test](#let-an-autopilot-play-a-whole-game-inside-the-self-test)
- [Compare a game played on the animated table with a pinned golden game](#compare-a-game-played-on-the-animated-table-with-a-pinned-golden-game)
- [Check the exported PDF end to end from the page](#check-the-exported-pdf-end-to-end-from-the-page)
- [Time the artwork pipeline from set-up to the first face on the table](#time-the-artwork-pipeline-from-set-up-to-the-first-face-on-the-table)
- [Ask an outside driver for real input with ACTION and MARK console lines](#ask-an-outside-driver-for-real-input-with-action-and-mark-console-lines)
- [Ask an outside driver for real clicks, taps and right clicks on page elements](#ask-an-outside-driver-for-real-clicks-taps-and-right-clicks-on-page-elements)
- [Click a button the game drew on the canvas, by its hit region](#click-a-button-the-game-drew-on-the-canvas-by-its-hit-region)
- [Ask a driver for real clicks, keys and touches with ACTION lines](#ask-a-driver-for-real-clicks-keys-and-touches-with-action-lines)
- [Ask a driver for real clicks, drags and touches on a card table](#ask-a-driver-for-real-clicks-drags-and-touches-on-a-card-table)
- [Check that the start click really started the sound](#check-that-the-start-click-really-started-the-sound)
- [Check that page requests without a user activation are refused and reported](#check-that-page-requests-without-a-user-activation-are-refused-and-reported)
- [Find where a playfield point is on the page, and check the canvas is drawing](#find-where-a-playfield-point-is-on-the-page-and-check-the-canvas-is-drawing)
- [Check that the game canvas draws and changes by copying it into a 2D canvas](#check-that-the-game-canvas-draws-and-changes-by-copying-it-into-a-2d-canvas)
- [Read pixels off the WebGPU canvas and compare them with the blending arithmetic](#read-pixels-off-the-webgpu-canvas-and-compare-them-with-the-blending-arithmetic)
- [Check that a host shown again by a new canvas keeps its GPU resources](#check-that-a-host-shown-again-by-a-new-canvas-keeps-its-gpu-resources)
- [Read a texture back from the GPU and compare it with a reference drawing](#read-a-texture-back-from-the-gpu-and-compare-it-with-a-reference-drawing)
- [Check a composed card's text layout from what the composer reports](#check-a-composed-cards-text-layout-from-what-the-composer-reports)
- [Put a simulated gamepad in place of the browser's in a self-test](#put-a-simulated-gamepad-in-place-of-the-browsers-in-a-self-test)
- [Put a simulated gamepad at the engine's seam to test pad input without a pad](#put-a-simulated-gamepad-at-the-engines-seam-to-test-pad-input-without-a-pad)
- [Check the music, the pause duck and page hiding from engine and audio state](#check-the-music-the-pause-duck-and-page-hiding-from-engine-and-audio-state)
- [Count what a stream asks for, to prove it reads in parts](#count-what-a-stream-asks-for-to-prove-it-reads-in-parts)
- [Tee the engine's log to the console and a buffer the walkthrough checks](#tee-the-engines-log-to-the-console-and-a-buffer-the-walkthrough-checks)

## Related blueprints

- [BLUEPRINTS-TestingGames-RulesAndBackendTests.md](BLUEPRINTS-TestingGames-RulesAndBackendTests.md) - the tests that run on the host: rules crates, golden seeds and state hashes, the game crate without a page, and the backend's .NET tests
- [BLUEPRINTS-GameHostingAndLoop.md](BLUEPRINTS-GameHostingAndLoop.md) - the game host and the loop these self-tests drive
- [BLUEPRINTS-InputAndControls.md](BLUEPRINTS-InputAndControls.md) - the input the outside driver feeds and the simulated gamepad stands in for
- [BLUEPRINTS-GameSoundAndMusic.md](BLUEPRINTS-GameSoundAndMusic.md) - the music and ducking the sound checks read back
- [BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md](BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md) - the start-up query string the self-tests are switched on from, and the async helpers they wait with
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - the testing approaches no sample shows yet

---

## Self-test pages and walkthroughs

### Run an in-page self-test of the real game from ?selftest

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo and GoddessTempleDiscovery (in-page self-tests)

**When you want this.** You want to prove the whole game works in a real
browser - real engine, renderer, audio engine and local storage - without a
person, and read the result back from a headless browser.

**The shape.** The page reads `?selftest` once. When it is there, the game
area empties the game's storage keys BEFORE the game is made (so the game
reads a known store), loads as usual, and then spawns the self-test with the
host and the load summary. Each check is a `Result<String, String>`; a
`Report` writes one `PASS name: details` or `FAIL name: details` line to the
console per check and finishes by putting `DONE n passed, m failed` in the
page's title. Checks read the game and the engine through `host.with_game`
and `host.with_engine`, and poll with `wait_for`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/game_page.rs
    // The self-test empties the game's keys BEFORE the game reads them, so that it starts from a known store.
    let mode = use_hook(selftest::mode);
    let host = use_hook(move || {
        if mode == Some(selftest::Phase::First) {
            LocalStorage::clear_game_keys();
        }
        make_host()
    });
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/selftest/mod.rs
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
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/selftest/mod.rs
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
```

A failed load still produces a result, so the driver never waits forever:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/selftest/mod.rs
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
```

A typical check reads the load summary against the manifest:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/selftest/checks.rs
    let canvas_up = wait_for(10.0, || host.stats().frames > 30).await;

    // ---- loading ------------------------------------------------------------------------------
    report.check(
        "assets: every file of the manifest loaded",
        verdict(
            summary.atlases == manifest::ATLASES.len()
                && summary.pictures == manifest::PICTURES.len()
                && summary.fonts == manifest::FONTS.len()
                && summary.sounds == manifest::SOUNDS.len()
                && summary.streams == manifest::MUSIC.len()
                && summary.atlas_pictures > 500,
```

**Watch for.**
- The self-test EMPTIES the game's keys in local storage when it starts: run
  it in a browser profile of its own, never the one you play in
  (MAINTAINER-README, LOCAL STORAGE).
- `host.with_game` / `with_engine` return `None` while the host is inside a
  frame; checks treat `None` as "not yet" or fall back with `unwrap_or`.
- Put the details of every check in its line, pass or fail: the console log is
  the only record a headless run leaves.
- The driver that reads these lines is not in the repository; any driver over
  Chrome's debugging protocol that answers the ACTION and MARK lines will do
  (MAINTAINER-README, THE SELF-TEST, which also gives the headless Chrome
  command line).

**See also.** "Ask an outside driver for real input with ACTION and MARK console
lines"; "Run a self-test across a reload by carrying its counts in the address".
The other samples' versions: "Run an unattended walkthrough that carries its
counts across a reload in session storage" (GoddessTempleDiscovery) and "Run
grouped checks on a self-test page and choose the groups from the address"
(GameEngineDemo).

### Run a self-test across a reload by carrying its counts in the address

**When you want this.** What you want to prove only shows after a reload:
that a high score and the changed settings come back from local storage, and
that the reloaded game waits at its start splash again.

**The shape.** The first part ends by quieting the audio and asking the
driver to navigate to `?selftest&phase=2&passed=..&failed=..&score=..`. The
second part reads those numbers back as `Phase::AfterReload`, starts its
report from them, checks what the reloaded game read from storage, and
finishes with the summary of both parts.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/selftest/checks.rs
    // Quiet, then the reload.
    host.with_engine(|e| {
        e.managers.music.stop(0.2, MusicTransitionQuantize::Immediate);
        e.managers.audio.stop_all_sfx();
    });
    report.line(format!("(the first part: {} passed, {} failed; reloading the page)", report.passed, report.failed));
    web::sleep_ms(400.0).await;
    let address = format!("{}?selftest&phase=2&passed={}&failed={}&score={}", web::page_address(), report.passed, report.failed, final_score);
    action(&format!("navigate {address}"));
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/selftest/mod.rs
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
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/selftest/after_reload.rs
    {
        let waiting = host.with_engine(|e| (e.is_waiting_for_start(), e.gamepads_started())).unwrap_or_default();
        let audio_on = audio(&host).map(|a| a.audio_started()).unwrap_or(true);
        let stats = host.stats();
        report.check(
            "reload: the reloaded game waits at its start splash again",
            verdict(waiting.0 && !waiting.1 && !audio_on && stats.last_render.items > 5, format!("waiting {}, gamepads read {}, audio started {audio_on}, last frame {} items", waiting.0, waiting.1, stats.last_render.items)),
        );
    }
```

**Watch for.**
- Only the first part clears the storage keys; the second part must read what
  the first left.
- The first part does not call `finish()`: the title summary comes once, at
  the end of the second part, with both parts' counts.

### Run an unattended walkthrough that carries its counts across a reload in session storage

**When you want this.** You want one unattended run of the real page - real
loading, real clicks, a whole game, the export, the settings and their reading
back after a reload - with a PASS / FAIL line per check that a driver can read.

**The shape.** With `?selftest` (and not `?selftest=after-reload`) the root
clears the game's storage keys before loading settings; with either, it renders
the `Walkthrough` component over everything. Its
`use_future` runs the first part, keeps its counts in session storage, and
reloads at `?selftest=after-reload`; the second part checks what the reload
read back and writes "DONE n passed, m failed" into the page title (which the
browser's debugging endpoint reports). Each check goes through a small
`Report` that writes to the page and the console.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/selftest.rs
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
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/selftest.rs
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
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/web.rs
/// Reloads the page at an address of the same site (the self-test's second part).
pub fn reload_with_query(query: &str) {
    let location = window().location();
    let path = location.pathname().unwrap_or_else(|_| "/".to_string());
    let _ = location.assign(&format!("{path}{query}"));
}
```

**Watch for.** The walkthrough EMPTIES the game's local storage first: never
open `?selftest` in the browser profile you play in (MAINTAINER-README, THE
SELF-TEST).

**See also.** "Run a self-test across a reload by carrying its counts in the
address" and "Run an in-page self-test of the real game from ?selftest" (the
BrixInvaders versions); "Walk a card table through every screen in the page and
report PASS or FAIL lines" (CardsAndDiceDemo).

### Run grouped checks on a self-test page and choose the groups from the address

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders and samples/CardsAndDiceDemo (self-test pages), CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo

**When you want this.** Proof that the game works in a REAL browser - WebGPU drawing, the start
action, Web Audio, streams, input - that a headless browser can run and a person can watch.
Unit tests cannot reach any of that.

**The shape.** A route `/self-test` whose component starts the run by itself when the address
carries `?selftest` (read from the query kept at start-up) or by a button. A `Report` writes one
`PASS name: detail` or `FAIL name: detail` line per check into the page and the console; a
check is an async block returning `Outcome = Result<String, String>`, usually through
`verdict(condition, detail)` after `wait_for(seconds, condition)`. `&only=a,b` runs only the
groups whose names start so. The page's title ends as "DONE n passed, m failed", which a
browser's debugging endpoint can read back.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/selftest/mod.rs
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
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/selftest/mod.rs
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
```

**Watch for.**
- Every detail line says what was MEASURED, not just pass or fail, so a failure can be read
  from the console alone.
- How anything looks or sounds is not judged: pictures are read as numbers (something drawn,
  it changed, a known colour), sound as the audio engine's own list of what plays
  (MAINTAINER-README, THE SELF-TEST).
- A full run of this sample takes minutes and plays sound; the audio group needs the first-run
  group before it (the click that starts the sound).

**See also.** "Show one game host at a time on the self-test page" and "Ask a
driver for real clicks, keys and touches with ACTION lines" for the rest of this
page; "Run an in-page self-test of the real game from ?selftest", "Run an
unattended walkthrough that carries its counts across a reload in session
storage" and "Walk a card table through every screen in the page and report PASS
or FAIL lines" for the other samples' self-tests.

### Show one game host at a time on the self-test page

**When you want this.** A self-test that checks many games in turn on one page, each in a real
canvas, each made fresh by its check group.

**The shape.** A `thread_local` holds the current host; `Shown::show(&host)` puts it there,
bumps a signal (so the canvas is rendered again under a new key) and waits until the host has
drawn a few frames; `hide()` takes it away. The canvas sits in an element with a known id that
the probes look into.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/selftest/mod.rs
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
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/selftest/mod.rs
        // A new key for every host shown: the canvas (and its layers, taken when it is first rendered) is made anew.
        for n in [(shown.0)()] {
            CurrentCanvas { key: "{n}", shown: n }
        }
```

### Walk a card table through every screen in the page and report PASS or FAIL lines

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/selftest, samples/BrixInvaders/frontend/src/selftest, samples/GoddessTempleDiscovery/frontend/src/selftest

**When you want this.** A self-test that plays every screen through its own buttons, by real
input, and checks state, counts, pixels and times - started by `?selftest` in the address,
readable by a person in the page and by a driver from the console and the page title.

**The shape.** A `Walkthrough` component (rendered only with the switch) spawns one async
`run`. A `Report` runs each named check (an async block answering `Ok(detail)` or
`Err(detail)`), prints `RUNNING`, then `PASS` or `FAIL` lines to the console and a signal the
component shows, and ends by setting the title to `DONE n passed, m failed`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/selftest/mod.rs
/// What a check reports: Ok(details) for PASS, Err(details) for FAIL.
pub type Outcome = Result<String, String>;

fn verdict(condition: bool, detail: String) -> Outcome {
    if condition {
        Ok(detail)
    } else {
        Err(detail)
    }
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/selftest/mod.rs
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

    async fn run<F: Future<Output = Outcome>>(&mut self, name: &str, check: F) {
        web::console_log(&format!("RUNNING {name}"));
        match check.await {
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
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/selftest/mod.rs
    report.line(format!("TIME walkthrough {:.1} s", (web::now_ms() - started_at) / 1000.0));
    let summary = format!("DONE {} passed, {} failed", report.passed, report.failed);
    web::set_title(&summary);
    report.line(summary);
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/selftest/mod.rs
/// The walkthrough's lines (it starts by itself: the page has `?selftest`).
#[component]
pub fn Walkthrough() -> Element {
    let page = use_context::<Page>();
    let lines = use_signal(Vec::<String>::new);
    use_hook(move || {
        let drive = Drive { page: page.clone() };
        spawn(async move {
            run(drive, Report { lines, passed: 0, failed: 0 }).await;
        });
    });
    rsx! {
        div { id: "walkthrough-lines", class: "mt-4 space-y-0.5 font-mono text-xs text-slate-700",
            for line in lines() {
                p { class: if line.starts_with("FAIL") { "text-red-700" } else { "" }, "{line}" }
            }
        }
    }
}
```

**Watch for.**
- Nothing in it judges how the table looks or sounds: checks read state, counts, texture
  pixels against reference drawings, and times.
- Fields the game exposes only for the walkthrough (`clicks`, `timing`, `elements`) are
  plain `pub` fields; the checks read them through the host.

**See also.** "Wait on the game from page code without blocking it" and "Ask a
driver for real clicks, drags and touches on a card table" for the walkthrough's
helpers; "Run grouped checks on a self-test page and choose the groups from the
address" for a self-test split into groups.

### Wait on the game from page code without blocking it

**When you want this.** Page-side code (a self-test, a debug panel) reads or changes the
game, but the host answers `None` while it is inside a frame, and conditions take time to
become true.

**The shape.** `with` retries `host.with_game` on the next animation frame until the host is
free (the closure is taken out of an `Option` so it runs once). `wait_for` polls a condition
every 20 ms up to a time limit and answers whether it held. `frames(n)` waits n animation
frames.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/selftest/mod.rs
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
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/selftest/mod.rs
/// The walkthrough's handle on the page.
#[derive(Clone)]
struct Drive {
    page: Page,
}

impl Drive {
    fn game<R>(&self, f: impl FnOnce(&mut FortuneTable, &mut Engine) -> R) -> Option<R> {
        self.page.host.with_game::<FortuneTable, R>(f)
    }

    /// Waits for the host to be free and runs `f` (the host is busy only inside a frame).
    async fn with<R>(&self, f: impl FnOnce(&mut FortuneTable, &mut Engine) -> R) -> R {
        let mut f = Some(f);
        loop {
            if let Some(r) = self.page.host.with_game::<FortuneTable, R>(|g, e| (f.take().expect("once"))(g, e)) {
                return r;
            }
            web::next_frame().await;
        }
    }
```

The engine itself is reachable the same way - the walkthrough pauses and resumes it with
`drive.with(|_, e| e.pause())`.

### Let an autopilot play a whole game inside the self-test

**When you want this.** A test should reach the end of a game - game over,
the stinger, the high-score entry - in minutes, with every sound and every
picture exercised.

**The shape.** The game crate has an autopilot that plays through the
player's own input path (see "Drive the game with an autopilot through the
player's input path" in BLUEPRINTS-GameHostingAndLoop.md). The self-test
switches it on, collects every sound key it
hears while waiting for "game over:" in the game's log, switches it off, and
checks the pictures the frame asked for that were missing.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/selftest/checks.rs
/// The sounds playing now: the sound facade's voices and the audio engine's loaded sounds, by key.
fn sounds_now(host: &GameHost) -> Vec<String> {
    let mut keys: Vec<String> = host.with_engine(|e| e.managers.audio.active_voices().iter().map(|v| v.key.clone()).collect()).unwrap_or_default();
    if let Some(a) = audio(host) {
        keys.extend(a.playing().into_iter().filter(|p| p.kind == PlayingKind::Sound).map(|p| p.name));
    }
    keys
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/selftest/checks.rs
    let final_score;
    {
        game(&host, |g, _| g.set_autopilot(true));
        let mut keys_heard = BTreeSet::new();
        let until = web::now_ms() + 600_000.0;
        let mut over = false;
        let mut max_items = 0usize;
        while web::now_ms() < until {
            if let Some(found) = game(&host, |g, _| g.session().log().any_containing("game over:")) {
                if found {
                    over = true;
                    break;
                }
            }
            keys_heard.extend(sounds_now(&host));
            max_items = max_items.max(host.stats().last_render.items);
            web::sleep_ms(50.0).await;
        }
        game(&host, |g, _| g.set_autopilot(false));
        final_score = game(&host, |g, _| g.session().screens().final_score()).unwrap_or(0);
        let line = game(&host, |g, _| g.session().log().lines().filter(|l| l.contains("game over:")).last().map(str::to_string)).flatten();
        let stinger = keys_heard.contains(keys::sfx::GAME_OVER) || wait_for(3.0, || sounds_now(&host).iter().any(|k| k == keys::sfx::GAME_OVER)).await;
        let missing = game(&host, |g, _| g.frame().images.missing()).unwrap_or_default();
```

**Watch for.**
- The game's own log (with "game over:", "new game:", "link: opening" lines)
  is what the test reads to know what happened; keep such lines stable.
- `g.frame().images.missing()` lists every picture key a painter asked for
  that was never registered - an empty list proves the manifest and the
  painters agree.

### Compare a game played on the animated table with a pinned golden game

**When you want this.** You want proof that the animated, paced, browser-driven
game reaches exactly the outcome the rules alone reach - same actions, same
scores, same state hash.

**The shape.** The game crate's `golden` module pins outcome lines for two
seeds (action count, scores, state hash), knows the setup that produces them,
and can play a setup with the rules crate alone. A host test pins the
constants. The self-test turns on the driver's `autoplay`, plays the same
seeded game of computer teams on the animated table to the end, and compares
its outcome line and action list with both the constant and a fresh
rules-only run.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/driver.rs
/// The golden games of the web sample: the autoplay seats on the game's own content, played by the rules
/// crate alone with the computer teams' seeded random source. The browser self-test plays the same setup on the
/// animated table and compares; the host test below pins the values.
pub mod golden {
    use super::*;
    use goddesstemplediscovery_rules::engine::{SeatSetup, Temperament};

    /// The pinned outcome of seed 2718: action count | scores (team=total#rank, seat order) | state hash.
    pub const GOLDEN_2718: &str = "273|The Date Palm Trust=47#3;The Lapis Road Society=54#2;The Reed Marsh Expedition=58#1;The Morning Star Mission=27#4|2cfe02935b36936e";
    /// The pinned outcome of seed 1913.
    pub const GOLDEN_1913: &str = "285|The Date Palm Trust=36#3;The Morning Star Mission=34#4;The Lapis Road Society=44#1;The Reed Marsh Expedition=42#2|4b37c0c2d44716fd";

    /// The autoplay seats (four computer teams: Surveyor, Deep Digger, Scholar, Surveyor, on the first
    /// four team cards) at one turn a season.
    pub fn autoplay_setup(seed: i32) -> GameSetup {
        let seats = [Temperament::Surveyor, Temperament::DeepDigger, Temperament::Scholar, Temperament::Surveyor]
            .iter()
            .enumerate()
            .map(|(i, t)| SeatSetup::new("", Some(goddesstemplediscovery_rules::content::teams()[i].id.clone()), SeatKind::Computer, *t))
            .collect();
        GameSetup { seats, turns_per_season: 1, difficulty: Default::default(), seed: Some(seed) }
    }

    /// The outcome line of a finished game: action count | scores | state hash.
    pub fn outcome(engine: &GameEngine, actions: usize) -> String {
        let scores: Vec<String> = engine.final_scores().iter().map(|s| format!("{}={}#{}", s.team_name, s.total, s.rank)).collect();
        format!("{actions}|{}|{}", scores.join(";"), engine.state_hash())
    }

    /// Plays a setup to the end with the rules crate alone (the computer teams' random source seeded with the seed).
    pub fn play_alone(setup: GameSetup) -> (GameEngine, Vec<GameAction>) {
        let seed = setup.seed.unwrap_or(0);
        let mut engine = GameEngine::new(setup, None).expect("a valid setup");
        let mut random = SubtractiveRandom::new(seed);
        let mut actions = Vec::new();
        while let Some(a) = ComputerBrain::choose_for_current_team(&engine, &mut random) {
            if engine.apply(a.clone()).is_err() {
                break;
            }
            actions.push(a);
        }
        (engine, actions)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn the_golden_games_are_pinned() {
            for (seed, pinned) in [(2718, GOLDEN_2718), (1913, GOLDEN_1913)] {
                let (engine, actions) = play_alone(autoplay_setup(seed));
                assert_eq!(outcome(&engine, actions.len()), pinned);
            }
        }
    }
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/selftest.rs
    let (outcome, actions) = d.with(|g, _| g.driver.session().map(|s| (golden::outcome(s.engine(), g.driver.actions.len()), g.driver.actions.clone()))).await.unwrap_or_default();
    let (alone, alone_actions) = golden::play_alone(golden::autoplay_setup(2718));
    let alone_outcome = golden::outcome(&alone, alone_actions.len());
    r.record(
        "play: a full seeded game of four computer teams reaches the Final Edition, as the rules crate's golden game",
        verdict(ended && outcome == golden::GOLDEN_2718 && alone_outcome == golden::GOLDEN_2718 && actions == alone_actions, format!("{:.1} s, {seasons_seen} season front pages, {pages_seen} pages; table: {outcome}; golden: {}", game_ms / 1000.0, golden::GOLDEN_2718)),
    );
```

**Watch for.** The computer teams' random source is seeded from the game's
seed in both runs (`SubtractiveRandom::new(seed)`); a different source would
give a different game.

**See also.** "Pin whole games with golden seeds, a state hash and a replay
test" in BLUEPRINTS-TestingGames-RulesAndBackendTests.md (the rules crate's own
golden games, on made-up cards); "Play a whole game through the game driver and
the card table in a host test" in
BLUEPRINTS-TestingGames-RulesAndBackendTests.md.

### Check the exported PDF end to end from the page

**When you want this.** The PDF export must be proved real: a ticket from the
backend, a body that is a PDF, a length that matches the ticket, and a
download the browser saved.

**The shape.** The walkthrough clicks EXPORT PDF, waits for the ticket signal,
then fetches the same file as bytes through the page's `journal::bytes`, which
calls the generated client's `journal::download_bytes`, and checks the `%PDF`
header, the length and the file name. `MARK` console lines ask the driver for
the one check only it can make: that the browser saved a file of that length
and name.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/selftest.rs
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
```

**See also.** "Generate a PDF on the backend from a record the frontend sends
(the whole path)" in BLUEPRINTS-BackendGeneratedDocuments.md;
"Ask an outside driver for real clicks, taps and right clicks on page
elements" for the `MARK` and `ACTION` lines.

### Time the artwork pipeline from set-up to the first face on the table

**When you want this.** Measuring what a player waits for: fetching and reading a deck's
documents, the first artwork drawn from a texture, every texture drawn, and how many frames
that took.

**The shape.** A `Timing` struct of `performance.now()` stamps set at set-up and at each
milestone (`get_or_insert` so only the first counts); the walkthrough prints them relative to
the set-up.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
/// When things happened (performance.now() milliseconds), for the walkthrough's timings.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Timing {
    /// When the table was set up.
    pub setup_at: f64,
    /// When every document of the table's decks was read (fetched and parsed).
    pub documents_at: Option<f64>,
    /// When the first artwork was drawn on the table from its texture.
    pub first_artwork_at: Option<f64>,
    /// When the first card FACE was drawn on the table from its texture.
    pub first_face_at: Option<f64>,
    /// When every texture of the table's decks was drawn (the preparation completed).
    pub textures_at: Option<f64>,
    /// Frames from the setup to the preparation's end.
    pub frames_to_textures: u64,
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
        if self.cards.stats().artwork_drawn > 0 {
            self.timing.first_artwork_at.get_or_insert(web::now_ms());
            let faces = self.hand.and_then(|h| self.cards.table.cards.pile(h)).is_some_and(|p| p.cards().iter().any(|c| self.cards.table.cards.card(*c).is_some_and(|c| c.face_up)));
            if faces || self.players.iter().any(|a| self.cards.table.area(*a).and_then(|a| self.cards.table.cards.pile(a.pile())).is_some_and(|p| !p.is_empty())) {
                self.timing.first_face_at.get_or_insert(web::now_ms());
            }
        }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/selftest/mod.rs
    /// The timings of the table's preparation, as text.
    async fn timings(&self) -> String {
        self.with(|g, _| {
            let t = g.timing;
            let since = |at: Option<f64>| at.map_or("-".to_string(), |a| format!("{:.0} ms", a - t.setup_at));
            format!("documents fetched and read {}, first artwork on the table {}, every texture drawn {} ({} frames)", since(t.documents_at), since(t.first_artwork_at), since(t.textures_at), t.frames_to_textures)
        })
        .await
    }
```

**Watch for.** The first table is set up at the start click, so these timings run from the
click; the tarot (fetching, reading and drawing its large documents) is most of the
walkthrough's time.

## Real input through an outside driver

### Ask an outside driver for real input with ACTION and MARK console lines

**When you want this.** Some things only a user can do - a click that counts
as a user activation (the start action for sound), a real key, a tap, hiding
the page, a reload. A synthetic DOM event does not count as the user's, so the
browser would not start the audio context or open a tab for it.

**The shape.** The page writes `ACTION <what> ...` to the console (`click X
Y`, `key CODE HOLD_MS`, `tap X Y`, `hide`, `show`, `navigate URL`, page
coordinates in CSS pixels), and a driver over Chrome's debugging protocol
performs it as real input (`Input.dispatchMouseEvent`, `dispatchKeyEvent`,
`dispatchTouchEvent`). A `MARK <name> ...` line asks the driver for a check
only it can make (what the network carried, which tabs opened). The page then
waits and reads what the game did.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/selftest/mod.rs
/// Asks the driver for a user action (see THE DRIVER).
pub fn action(what: &str) {
    web::console_log(&format!("ACTION {what}"));
}

/// Asks the driver for one of its own checks (see THE DRIVER).
pub fn mark(what: &str) {
    web::console_log(&format!("MARK {what}"));
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/selftest/mod.rs
/// Presses a key for real (the driver) and waits until it is up again and a little after.
pub async fn key(code: &str, hold_ms: f64) {
    action(&format!("key {code} {hold_ms:.0}"));
    web::sleep_ms(hold_ms + 150.0).await;
}
```

The start-action check clicks the game's Continue button for real and then
reads the host's statistics: what started the engine, and whether the audio
started inside that very event:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/selftest/checks.rs
    // The driver's check: no byte of any music track was fetched before the start action.
    mark("music-before-start");
    web::sleep_ms(300.0).await;

    // ---- THE START ACTION: a real click on Continue -------------------------------------------
    {
        let outcome = match client_point(&host, bx as f32, by as f32) {
            None => Err("the canvas is not in the page".to_string()),
            Some((x, y)) => {
                action(&format!("click {x:.1} {y:.1}"));
                let started = wait_for(10.0, || host.stats().started_by.is_some()).await;
                web::sleep_ms(100.0).await;
                let stats = host.stats();
                let engine = host.with_engine(|e| (e.is_running(), e.gamepads_started())).unwrap_or_default();
                let game_started = game(&host, |g, _| g.is_started()).unwrap_or(false);
                verdict(
                    started && stats.started_by == Some(StartAction::Click) && stats.audio_started_in_event && engine.0 && engine.1 && game_started,
                    format!(
                        "clicked at ({x:.0}, {y:.0}): started by {:?}, audio started inside the click's handler {}, engine running {}, gamepads read {}, the game started {game_started}",
                        stats.started_by, stats.audio_started_in_event, engine.0, engine.1
                    ),
                )
            }
        };
        report.check("start: a real click on Continue starts the sound and the gamepads in that event", outcome);
    }
```

**Watch for.**
- A key or a click gives the page a user activation that lasts a few seconds
  in Chrome. To prove a refused link, the self-test waits six seconds with no
  real input before asking for a tab from a (simulated) gamepad press.
- The `key` helper waits for the hold plus 150 ms before a check reads the
  game, so the press and the release have both been through the engine.

**See also.** The other samples' driver protocols: "Ask an outside driver for
real clicks, taps and right clicks on page elements" (GoddessTempleDiscovery),
"Ask a driver for real clicks, keys and touches with ACTION lines"
(GameEngineDemo) and "Ask a driver for real clicks, drags and touches on a card
table" (CardsAndDiceDemo).

### Ask an outside driver for real clicks, taps and right clicks on page elements

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/selftest

**When you want this.** Some things only real input proves: the title's click
starting audio, a HUD button taking a click, a tap, a right click opening a
card. Script-made events are not user activations.

**The shape.** The page writes `ACTION click X Y` (or `tap`, `right-click`,
`move`) to the console in CSS page pixels; a driver outside the repository
(headless Chrome over its debugging protocol) performs the input and writes
its running count to the body's `data-actions` attribute. `action` waits for
that count, then three frames. Page elements are clicked at the centre of their
bounding box, by id.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/selftest.rs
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
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/selftest.rs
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
```

**Watch for.** Give every control a stable `id`: the walkthrough finds them by
id (`btn-new-game`, `set-sound-off`, `btn-export-pdf`). The driver is not part
of the repository: the MAINTAINER-README (THE SELF-TEST) describes what it must
do - answer each `ACTION` line with `Input.dispatchMouseEvent` or a touch event.

**See also.** "Click a button the game drew on the canvas, by its hit region";
"Ask an outside driver for real input with ACTION and MARK console lines"
(BrixInvaders), "Ask a driver for real clicks, keys and touches with ACTION
lines" (GameEngineDemo) and "Ask a driver for real clicks, drags and touches on
a card table" (CardsAndDiceDemo).

### Click a button the game drew on the canvas, by its hit region

**When you want this.** A self-test must press a HUD button that exists only as
a hit region in the engine's draw list, at whatever size and letterbox the
canvas has.

**The shape.** The game keeps its last published HUD snapshot;
`hit_region(id).bounds.center()` gives the button's centre in playfield
pixels. `engine.presentation().css_transform().buffer_to_surface(point)` maps
it to CSS pixels inside the canvas, and the canvas's bounding rectangle adds
the page offset. The result goes to the driver as an `ACTION`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/selftest.rs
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
```

**Watch for.** `with_engine` answers `None` while the host is inside a frame;
`at` retries on the next frame, about twenty times, before failing, and
`press` reads the HUD through `with`, which waits for the host to be free.

### Ask a driver for real clicks, keys and touches with ACTION lines

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/selftest

**When you want this.** Checks of what only a user can do: the start action (sound starts only
inside a real user event), keys, the wheel, taps, swipes, pinches, fullscreen, another tab in
front. Synthetic DOM events are not user activations; real input through the browser's
debugging protocol is.

**The shape.** The page writes `ACTION <what> ...` to the console - `click X Y`,
`key CODE HOLD_MS`, `key-repeat CODE N MS`, `key-down` / `key-up`, `move`,
`right-click`, `wheel X Y DY`, `tap`, `swipe X0 Y0 X1 Y1 MS`,
`pinch CX CY D0 D1 MS`, `touch-down` / `touch-move` / `touch-up`,
`hide`, `show`, `close-other-tabs`, `check-opener` - in page (CSS) pixels, then
waits for the effect. A driver outside the repository (headless Chrome over its
debugging protocol: `Input.dispatchMouseEvent`, `Input.dispatchKeyEvent`,
`Input.dispatchTouchEvent`) carries them out. A playfield point becomes a page
point through the engine's presentation transform; the canvas is scrolled into
view first, as a person would.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/selftest/mod.rs
/// Asks the driver for a user action (see THE DRIVER).
pub fn action(what: &str) {
    web::console_log(&format!("ACTION {what}"));
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/selftest/probe.rs
/// The canvas inside the element of an id (the self-test wraps each game canvas in an element of its own).
pub fn canvas_in(box_id: &str) -> Option<HtmlCanvasElement> {
    web::element(box_id)?.query_selector("canvas").ok()??.dyn_into::<HtmlCanvasElement>().ok()
}

/// The page (client) coordinates of a playfield point of the game in the element `box_id`. The canvas is scrolled
/// into view first when the point is outside the window (a person would scroll to it too).
pub fn client_point(host: &GameHost, box_id: &str, x: f32, y: f32) -> Option<(f64, f64)> {
    let canvas = canvas_in(box_id)?;
    let rect = canvas.get_bounding_client_rect();
    let height = web::window().inner_height().ok().and_then(|h| h.as_f64()).unwrap_or(0.0);
    if rect.top() < 0.0 || rect.bottom() > height {
        canvas.scroll_into_view();
    }
    let rect = canvas.get_bounding_client_rect();
    let p = host.with_engine(|e| e.presentation().css_transform().buffer_to_surface(Vector2::new(x, y)))?;
    Some((rect.left() + p.x as f64, rect.top() + p.y as f64))
}
```

A check that clicks the game's own Continue button and requires the audio engine to have
started INSIDE that click's handler:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/selftest/checks_first.rs
    report
        .run("first-run: Continue (a real click) is the start action", async {
            // The splash is drawn and its hit region published once the assets are in.
            wait_for(2.0, || host.with_engine(|e| e.frame_output().hit_test(first_run::CONTINUE_AT.0, first_run::CONTINUE_AT.1).is_some()).unwrap_or(false)).await;
            let Some((x, y)) = client_point(&host, BOX_ID, first_run::CONTINUE_AT.0, first_run::CONTINUE_AT.1) else { return Err("the canvas is not in the page".to_string()) };
            action(&format!("click {x:.1} {y:.1}"));
            let started = wait_for(10.0, || host.stats().started_by.is_some()).await;
            let stats = host.stats();
            let running = host.with_engine(|e| (e.is_running(), e.gamepads_started())).unwrap_or_default();
            let game_started = game(&host, |g, _| g.started).flatten();
            verdict(
                started && stats.started_by == Some(StartAction::Click) && stats.audio_started_in_event && running.0 && running.1 && game_started == Some(StartAction::Click),
                format!("clicked at ({x:.0}, {y:.0}): started by {:?}, audio started inside the click's handler {}, engine running {}, gamepads read {}, the game's on_started {game_started:?}", stats.started_by, stats.audio_started_in_event, running.0, running.1),
            )
        })
        .await;

    report
        .run("first-run: the audio context runs", async {
            let Some(audio) = demo.audio.clone() else { return Err("no audio engine".to_string()) };
            let ok = wait_for(3.0, || audio.audio_context().state() == AudioContextState::Running && audio.status() == AudioStatus::Running).await;
            let t0 = audio.now();
            web::sleep_ms(500.0).await;
            let t1 = audio.now();
            verdict(ok && t1 - t0 > 0.3, format!("context {:?}, engine {:?}, audio time advanced {:.3} s in 0.5 s", audio.audio_context().state(), audio.status(), t1 - t0))
        })
        .await;
```

**Watch for.**
- The browser window must be large enough that the canvas is on screen; the MAINTAINER-README
  gives the headless Chrome command line (`--headless=new`, Vulkan, a 1280 x 1000 window, a
  remote-debugging port, an empty profile folder).
- Without a driver, a person at the page can do each ACTION by hand while the page waits.
- `HostStats::audio_started_in_event` is the OUTCOME (asked inside the event AND the audio
  runs); `audio_start_asked_in_event` is only the asking.
- The driver also collects console warnings, exceptions and failed requests, which the page
  cannot see; the sample expects exactly one warning (the missing snowman glyph).

**See also.** "Ask an outside driver for real input with ACTION and MARK console
lines", "Ask an outside driver for real clicks, taps and right clicks on page elements" and "Ask
a driver for real clicks, drags and touches on a card table" for the other
samples' driver protocols.

### Ask a driver for real clicks, drags and touches on a card table

**Also seen in.** samples/GameEngineDemo, samples/BrixInvaders and samples/GoddessTempleDiscovery self-tests

**When you want this.** A self-test that must use REAL input - a browser-level click, drag,
right click or touch - which page code cannot synthesise. The page asks; an outside driver
over Chrome's debugging protocol does it.

**The shape.** The page writes `ACTION click X Y`,
`ACTION drag X0 Y0 X1 Y1 STEPS`, `ACTION right-click X Y`, `ACTION touch-down ID X Y`,
`ACTION touch-move ID X Y`, `ACTION touch-up ID` and `ACTION tap X Y` to the
console, in page coordinates (CSS pixels). A playfield point becomes a page
point through the engine's presentation transform
(`css_transform().buffer_to_surface`) plus the canvas's client rectangle.
Pressing a button finds its hit region in the published HUD and waits until the
game recorded the click.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/selftest/probe.rs
//! What the walkthrough reads off the page: where a playfield point of the game canvas is on the page (for the
//! driver's real clicks, drags and touches).

use codebrix_gameengine::browser::GameHost;
use codebrix_gameengine::math::Vector2;
use wasm_bindgen::JsCast;
use web_sys::HtmlCanvasElement;

use crate::web;

/// The canvas inside the element of an id (the page wraps the game canvas in an element of its own).
pub fn canvas_in(box_id: &str) -> Option<HtmlCanvasElement> {
    web::element(box_id)?.query_selector("canvas").ok()??.dyn_into::<HtmlCanvasElement>().ok()
}

/// The page (client) coordinates of a playfield point of the game in the element `box_id`. The canvas is scrolled
/// into view first when the point is outside the window (a person would scroll to it too).
pub fn client_point(host: &GameHost, box_id: &str, x: f32, y: f32) -> Option<(f64, f64)> {
    let canvas = canvas_in(box_id)?;
    let rect = canvas.get_bounding_client_rect();
    let height = web::window().inner_height().ok().and_then(|h| h.as_f64()).unwrap_or(0.0);
    if rect.top() < 0.0 || rect.bottom() > height {
        canvas.scroll_into_view();
    }
    let rect = canvas.get_bounding_client_rect();
    let p = host.with_engine(|e| e.presentation().css_transform().buffer_to_surface(Vector2::new(x, y)))?;
    Some((rect.left() + p.x as f64, rect.top() + p.y as f64))
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/selftest/mod.rs
fn action(what: &str) {
    web::console_log(&format!("ACTION {what}"));
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/selftest/mod.rs
    /// Where a playfield point is on the page.
    fn client(&self, p: Vector2) -> Result<(f64, f64), String> {
        probe::client_point(&self.page.host, BOX_ID, p.x, p.y).ok_or_else(|| "the canvas is not in the page".to_string())
    }

    async fn click_at(&self, p: Vector2) -> Result<(), String> {
        let (x, y) = self.client(p)?;
        action(&format!("click {x:.1} {y:.1}"));
        frames(3).await;
        Ok(())
    }

    /// Clicks one of the game's buttons (by its hit region) and waits until the game saw it.
    async fn press(&self, id: &str) -> Result<(), String> {
        let center = self.with(|g, _| g.hud().published().hit_region(id).map(|h| h.bounds.center())).await.ok_or_else(|| format!("no button \"{id}\" is shown"))?;
        let before = self.with(|g, _| g.clicks.len()).await;
        let (x, y) = self.client(center)?;
        action(&format!("click {x:.1} {y:.1}"));
        let seen = wait_for(5.0, || self.game(|g, _| g.clicks.len() > before).unwrap_or(false)).await;
        frames(2).await;
        verdict(seen, String::new()).map(|_| ()).map_err(|_| format!("the click on \"{id}\" did not reach the game"))
    }
```

A drag from the checks:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/selftest/mod.rs
    report
        .run("classic: a real drag puts a hand card on the discards", async {
            let hand = drive.hand().await;
            let card = *hand.get(2).ok_or("no third card")?;
            let from = drive.card_at(card).await.ok_or("no visual")?;
            let to = Vector2::new(1147.0, 370.0);
            let (x0, y0) = drive.client(from)?;
            let (x1, y1) = drive.client(to)?;
            let discards_before = drive.with(|g, _| discards(g)).await;
            action(&format!("drag {x0:.1} {y0:.1} {x1:.1} {y1:.1} 14"));
            let moved = wait_for(4.0, || drive.game(|g, _| discards(g) == discards_before + 1).unwrap_or(false)).await;
            drive.wait_settled(3.0).await;
            let hand_after = drive.hand().await.len();
            verdict(moved && hand_after == hand.len() - 1, format!("discards {discards_before} -> {}, hand {} -> {hand_after}", drive.with(|g, _| discards(g)).await, hand.len()))
        })
        .await;
```

**Watch for.**
- The driver is not part of the repository; any CDP driver that answers the ACTION lines
  will do (`Input.dispatchMouseEvent` / `dispatchTouchEvent`). Without one, a person can do
  each action by hand while the page waits.
- Headless Chrome needs real WebGPU (the MAINTAINER-README gives the flags: `--headless=new
  --use-angle=vulkan --enable-features=Vulkan --enable-gpu`) and a window wide enough that the
  inspector's box needs a larger texture (the inspection check requires the larger redraw).
- The canvas is scrolled into view first when the point is outside the window, as a person
  would scroll to it.

**See also.** "Ask a driver for real clicks, keys and touches with ACTION lines"
for the fullest protocol; "Click a button the game drew on the canvas, by its
hit region" for the same press in another sample.

### Check that the start click really started the sound

**When you want this.** Proving the start gate works in a real browser: the click started the
game, the audio engine was asked to start inside that click, and it is actually running.

**The shape.** Wait until the font, the catalog and the Continue hit region are there; click
its centre; then read `host.stats()`: `started_by`, `audio_start_asked_in_event`, and - waited
for, because the browser resumes the audio a moment later - `audio_started_in_event`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/selftest/mod.rs
    report
        .run("start: the Continue click starts the game, its sound and the first table", async {
            if !wait_for(30.0, || drive.game(|g, _| g.font_ready && g.has_catalog() && g.hud().published().hit_region(game::CONTINUE).is_some()).unwrap_or(false)).await {
                return Err("the opening screen (font, catalog, Continue button) never became ready".to_string());
            }
            let center = drive.with(|g, _| g.hud().published().hit_region(game::CONTINUE).map(|h| h.bounds.center())).await.ok_or("no Continue button")?;
            drive.click_at(center).await?;
            let started = wait_for(5.0, || drive.game(|g, _| g.started.is_some()).unwrap_or(false)).await;
            // The audio engine is ASKED to start inside the click; the browser resumes it a moment later
            // (asynchronously): wait for that outcome rather than read it once.
            let asked = drive.page.host.stats().audio_start_asked_in_event;
            let running = wait_for(3.0, || drive.page.host.stats().audio_started_in_event).await;
            let stats = drive.page.host.stats();
            verdict(started && asked && running, format!("started by {:?}; sound asked to start inside the click: {asked}, running since: {running}", stats.started_by))
        })
        .await;
```

**See also.** "Ask a driver for real clicks, keys and touches with ACTION lines",
whose first check makes the same demand of another sample's Continue button.

### Check that page requests without a user activation are refused and reported

**When you want this.** Proving the paths a gamepad-driven menu takes: fullscreen or a link asked
for with no click, tap or key must not reach the browser (no console error), and the game
must be told.

**The shape.** The check waits out the browser's few seconds of activation after the last real
input, then calls the game's request through `with_game`, and waits for
`stats().page_requests_refused` / `links_refused` to rise and for the game's
`on_page_request_refused` / `on_link_refused` to have run; it also requires that no warning
about fullscreen was logged.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/selftest/checks_page.rs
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
```

**Watch for.** The opened tab's `window.opener` can only be read in that tab: the driver reads it
there and writes `null` or `set` into a hidden element of the page (`#selftest-driver`,
`data-opener`).

**See also.** "Open an external link and hear when the browser refuses it" in
BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md for the game's side of a
refused request.

## Reading the canvas and the GPU

### Find where a playfield point is on the page, and check the canvas is drawing

**When you want this.** A test has to click a button the game draws on its
canvas (the playfield is letterboxed into the window, so its coordinates are
not the page's), or has to prove the canvas shows something and that it moves,
without judging how it looks.

**The shape.** The engine's presentation gives a CSS transform from the
playfield (buffer) to the canvas surface; add the canvas's bounding rectangle
to reach page coordinates. To read pixels, copy the WebGPU canvas into a 2D
canvas after the next animation frame and sum it up: the share of lit pixels,
the number of distinct colours, and a hash that changes when the picture does.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/selftest/probe.rs
/// The game's canvas (the page has one).
pub fn canvas() -> Option<HtmlCanvasElement> {
    web::window().document()?.query_selector("canvas").ok()??.dyn_into::<HtmlCanvasElement>().ok()
}

/// The page (client) coordinates, in CSS pixels, of a playfield point of the game.
pub fn client_point(host: &GameHost, x: f32, y: f32) -> Option<(f64, f64)> {
    let rect = canvas()?.get_bounding_client_rect();
    let p = host.with_engine(|e| e.presentation().css_transform().buffer_to_surface(Vector2::new(x, y)))?;
    Some((rect.left() + p.x as f64, rect.top() + p.y as f64))
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/selftest/probe.rs
/// Copies the canvas's picture into a 2D canvas and sums it up (None when it cannot be read).
pub fn pixels(canvas: &HtmlCanvasElement) -> Option<Pixels> {
    let (w, h) = (canvas.width(), canvas.height());
    if w == 0 || h == 0 {
        return None;
    }
    let document = web::window().document()?;
    let copy = document.create_element("canvas").ok()?.dyn_into::<HtmlCanvasElement>().ok()?;
    copy.set_width(w);
    copy.set_height(h);
    let context = copy.get_context("2d").ok()??.dyn_into::<CanvasRenderingContext2d>().ok()?;
    context.draw_image_with_html_canvas_element(canvas, 0.0, 0.0).ok()?;
    let data = context.get_image_data(0.0, 0.0, w as f64, h as f64).ok()?.data();
    let mut lit = 0usize;
    let mut hash = 0u32;
    let mut seen = std::collections::HashSet::new();
    for px in data.as_chunks::<4>().0 {
        let (r, g, b) = (px[0] as u32, px[1] as u32, px[2] as u32);
        if r + g + b > 120 {
            lit += 1;
        }
        hash = hash.wrapping_mul(31).wrapping_add(r + g * 3 + b * 7);
        seen.insert((r >> 4, g >> 4, b >> 4));
    }
    let count = (data.len() / 4).max(1);
    Some(Pixels { width: w, height: h, lit_share: lit as f64 / count as f64, colours: seen.len(), hash })
}

/// The canvas's pixels right after the next animation frame.
pub async fn pixels_after_frame() -> Option<Pixels> {
    web::next_frame().await;
    pixels(&canvas()?)
}
```

Before clicking, the self-test asks the engine's frame output whether the
point really hits the region the game registered:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/selftest/checks.rs
    let (bx, by, _, _) = brixinvaders_game::screens::start_splash::BUTTON;
    {
        let shown = wait_for(3.0, || host.with_engine(|e| e.frame_output().hit_test(bx as f32, by as f32).map(|r| r.id == "continue").unwrap_or(false)).unwrap_or(false)).await;
```

**Watch for.**
- Read pixels right after `next_frame()`: the copy is taken while the
  canvas's current picture is still there.
- The pixel summary is never judged as a look, only as "something is drawn"
  and "it changed" (the probe's module comment).
- The `CanvasRenderingContext2d`, `HtmlCanvasElement`, `ImageData`, `DomRect`
  and `Element` features of `web-sys` are named for these.

**See also.** "Click a button the game drew on the canvas, by its hit region"
and "Check that the game canvas draws and changes by copying it into a 2D
canvas" (GoddessTempleDiscovery); "Read pixels off the WebGPU canvas and compare
them with the blending arithmetic" (GameEngineDemo).

### Check that the game canvas draws and changes by copying it into a 2D canvas

**When you want this.** A cheap proof that the GPU canvas is drawing and
animating, without judging what it looks like.

**The shape.** Draw the game canvas into a small 2D canvas of the page's own
(`draw_image_with_html_canvas_element_and_dw_and_dh`), read its pixels, wait
30 frames, read again: the two samples must differ and some pixel must be
lit.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/selftest.rs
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
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/selftest.rs
    let before = canvas_sample();
    frames(30).await;
    let after = canvas_sample();
    let changing = matches!((&before, &after), (Some(a), Some(b)) if a != b);
    let lit = after.as_ref().is_some_and(|p| p.chunks(4).any(|c| c[0] > 40 || c[1] > 40 || c[2] > 40));
    r.record("play: the table animates (the canvas is drawn and changes)", verdict(changing && lit, format!("changing {changing}, drawn {lit}")));
```

**Watch for.** The web-sys features `CanvasRenderingContext2d`,
`HtmlCanvasElement` and `ImageData` in the frontend's Cargo.toml are there for
this check.

**See also.** "Find where a playfield point is on the page, and check the
canvas is drawing" (BrixInvaders); "Read pixels off the WebGPU canvas and
compare them with the blending arithmetic" (GameEngineDemo).

### Read pixels off the WebGPU canvas and compare them with the blending arithmetic

**Also seen in.** CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo self-test (pixel reads)

**When you want this.** Proving the renderer's colour arithmetic (tint, alpha, Additive,
Multiply, premultiplied render targets, a clip under a transform) in a real browser, without
judging a look.

**The shape.** A test game draws flat patches whose colour is known in advance on a small
NearestNeighbor playfield with integer scaling, so a patch's centre is many device pixels from
its edges. `expected(name)` computes the colour in LINEAR light and converts it to sRGB. The
probe copies the WebGPU canvas into a 2D canvas after the next animation frame and reads one
pixel; a playfield point becomes a canvas pixel through `presentation().device_transform()`;
a tolerance of 4 per channel absorbs rounding.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/pixels.rs
/// A patch: its name, its centre, and the colour expected there (sRGB, 0..255).
pub type Patch = (&'static str, f32, f32);

/// The patches the self-test reads, by name and centre (row 1: plain drawing; row 2: render targets; row 3: the clip).
pub const PATCHES: [Patch; 11] = [
    ("tint", 15.0, 15.0),
    ("alpha", 35.0, 15.0),
    ("additive", 55.0, 15.0),
    ("multiply", 75.0, 15.0),
    ("target-alpha", 15.0, 40.0),
    ("target-additive", 35.0, 40.0),
    ("target-multiply", 55.0, 40.0),
    ("target-additive-tint", 75.0, 40.0),
    ("target-once", 95.0, 40.0),
    ("clip-inside", 14.0, 64.0),
    ("clip-outside", 27.0, 72.0),
];
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/pixels.rs
/// The colour expected at a patch (sRGB 0..255), from the blending arithmetic in LINEAR light.
pub fn expected(name: &str) -> [u8; 3] {
    let to_srgb = |v: f32| -> u8 {
        let v = v.clamp(0.0, 1.0);
        let s = if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
        (s * 255.0).round() as u8
    };
    let grey = Color::rgb(ADD_BACKGROUND, 0, 0).to_linear_straight()[0];
    let g = |v: f32| [to_srgb(v); 3];
    match name {
        "tint" => [TINT.r, TINT.g, TINT.b],
        // White at alpha 0.5 over black.
        "alpha" => g(0.5),
        // Red at alpha 0.5 added: dst + src * a.
        "additive" => [to_srgb(grey + 0.5), to_srgb(grey), to_srgb(grey)],
        // Linear 0.5 times white, the alpha not fading it.
        "multiply" => g(0.5),
        // The premultiplied half-white target over black: 0.5.
        "target-alpha" => g(0.5),
        // ... added once (a straight Additive would add 0.25).
        "target-additive" => g(grey + 0.5),
        // Half-covered black multiplied over white: half as bright (a plain Multiply of premultiplied texels: black).
        "target-multiply" => g(0.5),
        // The half-white target added with alpha 0.5: 0.25.
        "target-additive-tint" => g(0.25),
        "target-once" => g(1.0),
        "clip-inside" => g(1.0),
        "clip-outside" => g(0.0),
        _ => [0, 0, 0],
    }
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/selftest/probe.rs
/// The colour of one pixel of the canvas in `box_id` (canvas pixels), right after the next animation frame.
pub async fn pixel_at(box_id: &str, x: u32, y: u32) -> Option<[u8; 4]> {
    web::next_frame().await;
    let canvas = canvas_in(box_id)?;
    let document = web::window().document()?;
    let copy = document.create_element("canvas").ok()?.dyn_into::<HtmlCanvasElement>().ok()?;
    copy.set_width(canvas.width());
    copy.set_height(canvas.height());
    let context = copy.get_context("2d").ok()??.dyn_into::<CanvasRenderingContext2d>().ok()?;
    context.draw_image_with_html_canvas_element(&canvas, 0.0, 0.0).ok()?;
    let d = context.get_image_data(x as f64, y as f64, 1.0, 1.0).ok()?.data();
    Some([d[0], d[1], d[2], d[3]])
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/selftest/checks_pixels.rs
/// The canvas pixel (device pixels) of a playfield point.
fn device_point(host: &GameHost, x: f32, y: f32) -> Option<(u32, u32)> {
    let p = host.with_engine(|e| e.presentation().device_transform().buffer_to_surface(Vector2::new(x, y)))?;
    Some((p.x.max(0.0) as u32, p.y.max(0.0) as u32))
}

/// Every patch: (name, read, expected, close enough).
async fn read_patches(host: &GameHost) -> Vec<(&'static str, Option<[u8; 4]>, [u8; 3], bool)> {
    let mut out = Vec::new();
    for (name, x, y) in PATCHES {
        let read = match device_point(host, x, y) {
            Some((px, py)) => pixel_at(BOX_ID, px, py).await,
            None => None,
        };
        let want = expected(name);
        let ok = read.is_some_and(|p| (0..3).all(|i| (p[i] as i32 - want[i] as i32).abs() <= 4));
        out.push((name, read, want, ok));
    }
    out
}
```

**Watch for.**
- A coarser probe (`pixels()`: the lit share, distinct colours, a hash) answers "something is
  drawn" and "it changed" for every other group.
- Blending is done in linear light: sRGB 124 is linear 0.2 and sRGB 188 is linear 0.5, which is
  why the patches use those greys.

**See also.** "Check that a host shown again by a new canvas keeps its GPU
resources", which reads the same patches again; "Read a texture back from the
GPU and compare it with a reference drawing" for reading a texture rather than
the canvas; "Check that the game canvas draws and changes by copying it into a
2D canvas" and "Find where a playfield point is on the page, and check the
canvas is drawing" for the coarse something-is-drawn checks of the other
samples.

### Check that a host shown again by a new canvas keeps its GPU resources

**When you want this.** An application that keeps game hosts at application level and shows them
again after a route away and back: the textures, render targets (even one drawn into only
once) and glyph atlas must survive, no second renderer may be made, and the old canvas must
let go of its layer.

**The shape.** Hide the canvas, wait until `stats().live_layers == 0` and `host.layers()` is
`None`, show the same host again, then compare `mounts`, `renderers_made`, `live_layers` and
read the patches again. The same group checks that host calls made from INSIDE a game
callback answer rather than panic (the game holds a host clone for the check and drops it
after, to avoid a cycle that would keep the host alive for ever).

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/selftest/checks_pixels.rs
    report
        .run("pixels: the same host shown again by a new canvas keeps its textures and targets, the old layer freed", async {
            let before = host.stats();
            let warned_before = log_lines().into_iter().filter(|(l, m)| *l == LogLevel::Warning && m.contains("no pixels on the GPU")).count();
            // A route away: the canvas goes, the host is kept (here: by this check).
            shown.hide();
            let gone = wait_for(3.0, || host.stats().live_layers == 0).await;
            let layers_gone = host.layers().is_none();
            web::sleep_ms(200.0).await;
            // ... and back: a new canvas shows the same host.
            shown.show(&host).await;
            web::sleep_ms(400.0).await;
            let after = host.stats();
            let again = read_patches(&host).await;
            let (ok_pixels, text) = describe(&again, &["tint", "target-alpha", "target-additive", "target-once"]);
            let warned = log_lines().into_iter().filter(|(l, m)| *l == LogLevel::Warning && m.contains("no pixels on the GPU")).count() - warned_before;
            verdict(
                gone && layers_gone && ok_pixels && warned == 0 && after.mounts == before.mounts + 1 && after.renderers_made == 1 && after.live_layers == 1,
                format!("away: layers alive {} (freed {gone}), host layers cleared {layers_gone}; back: mounts {} -> {}, renderers made {}, layers alive {}, \"no pixels\" warnings {warned}; read again: {text}", before.live_layers, before.mounts, after.mounts, after.renderers_made, after.live_layers),
            )
        })
        .await;

    report
        .run("pixels: host calls from inside a game callback answer, never panic", async {
            host.with_game(|g: &mut Pixels, _| g.host = Some(host.clone()));
            let ran = wait_for(2.0, || host.with_game(|g: &mut Pixels, _| g.host_calls.0 > 5).unwrap_or(false)).await;
            let calls = host.with_game(|g: &mut Pixels, _| {
                g.host = None; // the clone would keep the host alive for ever (a cycle)
                g.host_calls
            });
            verdict(ran && calls.is_some_and(|c| c.1 && c.3), format!("from on_fixed_update: (calls, layers seen, audio seen, fonts with \"ui\") = {calls:?}"))
        })
        .await;
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/pixels.rs
impl Game for Pixels {
    fn on_fixed_update(&mut self, engine: &mut Engine, _step: FixedUpdateStep) {
        let t = &mut engine.managers.textures;
        if self.white.is_none() {
            self.white = t.register_rgba("pixels-white", 4, 4, vec![255; 64]).ok();
            self.half_white = t.create_render_target(16, 16).ok();
            self.half_black = t.create_render_target(16, 16).ok();
            self.once = t.create_render_target(16, 16).ok();
        }
        if let Some(host) = self.host.as_ref() {
            // Called while the host runs this very callback (it is busy): they must answer, not panic.
            let layers = host.layers().is_some();
            let audio = host.audio().is_some();
            let fonts = host.fonts().contains("ui");
            let _ = host.stats();
            self.host_calls = (self.host_calls.0 + 1, layers, audio, fonts);
        }
    }
```

**Watch for.** `fonts()`, `audio()`, `layers()` and `stats()` never wait and may be called from
anywhere; `with_engine` / `with_game` are the calls that answer `None` while busy.

### Read a texture back from the GPU and compare it with a reference drawing

**When you want this.** Checking that artwork was drawn correctly without a person looking:
read the texture's pixels and compare them with a drawing of a reference document, or test a
pixel's colour.

**The shape.** `cards.texture_of(key)` gives the texture and its size;
`artwork.read_pixels(texture.gpu_texture()).await` returns RGBA as stored (premultiplied,
sRGB-encoded); `artwork.draw_document(&svg, source, size)` draws any document (read with
`DrawingSvg::from_svg` from the WebGpu Animation crate, which the CardsAndDice crate's
`browser` module re-exports) into a texture of the same size. A mean absolute difference per
channel compares two pictures.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/selftest/mod.rs
/// The mean absolute difference of two RGBA pictures, per channel (0 to 255).
fn difference(a: &[u8], b: &[u8]) -> f64 {
    if a.len() != b.len() || a.is_empty() {
        return 255.0;
    }
    a.iter().zip(b).map(|(x, y)| (*x as i32 - *y as i32).unsigned_abs() as u64).sum::<u64>() as f64 / a.len() as f64
}

/// The share of pixels with any coverage.
fn covered(rgba: &[u8]) -> f64 {
    let n = rgba.len() / 4;
    rgba.chunks_exact(4).filter(|p| p[3] > 0).count() as f64 / n.max(1) as f64
}

/// The document text with a viewBox of the given rectangle on its root element (the reference drawing: what a
/// browser shows of a document that states this box itself).
fn with_view_box(text: &str, x: f32, y: f32, w: f32, h: f32) -> Option<String> {
    let at = text.find("<svg")? + 4;
    Some(format!("{} viewBox=\"{x} {y} {w} {h}\"{}", &text[..at], &text[at..]))
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/selftest/mod.rs
    report
        .run("elements: a composed card's texture is its opaque background where nothing else is drawn", async {
            let found = drive.with(|g, _| g.cards.texture_of("custom/fire-1").map(|t| (t.gpu_texture().clone(), t.size))).await;
            let (texture, size) = found.ok_or("custom/fire-1 is not a texture")?;
            let pixels = drive.page.artwork.read_pixels(&texture).await.map_err(|e| e.to_string())?;
            // Left of the symbol, inside the inner frame: card units (30, 220) of 250 x 400.
            let (x, y) = ((size.width as f32 * 30.0 / 250.0) as usize, (size.height as f32 * 220.0 / 400.0) as usize);
            let at = (y * size.width as usize + x) * 4;
            let p = pixels.get(at..at + 4).ok_or("outside the texture")?.to_vec();
            let near = |a: u8, b: u8| (a as i32 - b as i32).abs() <= 3;
            // And any opaque document: a plain square of the same colour, drawn by the store.
            let artwork = drive.page.artwork.clone();
            let square = Arc::new(DrawingSvg::from_svg(r##"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10" viewBox="0 0 10 10"><rect width="10" height="10" fill="#182638"/></svg>"##, &DrawingSvgOptions::default())?);
            let square_texture = artwork.draw_document(&square, None, PixelSize::new(64, 64)).map_err(|e| e.to_string())?;
            let square_pixels = artwork.read_pixels(&square_texture).await.map_err(|e| e.to_string())?;
            let c = (32 * 64 + 32) * 4;
            let s = square_pixels.get(c..c + 4).ok_or("outside the square")?.to_vec();
            let opaque = |q: &[u8]| near(q[0], 0x18) && near(q[1], 0x26) && near(q[2], 0x38) && q[3] == 255;
            verdict(opaque(&p) && opaque(&s), format!("{}x{} texture; pixel ({x}, {y}) = {p:?}; a plain square of #182638 drawn by the store: {s:?} (want [24, 38, 56, 255], opaque)", size.width, size.height))
        })
        .await;
```

The same tools check that a symbol with no stated size is drawn whole: its texture is
compared with a drawing of the document given its natural source as a `viewBox`, and with a
drawing of the plain document (which shows only a cut-off quarter):

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/selftest/mod.rs
    report
        .run("gallery: a size-less symbol is drawn WHOLE through its natural source (texture pixels against reference drawings)", async {
            let key = "symbols/info/ages.svg";
            drive.press(&format!("mode:{}", game::GALLERY)).await?;
            let index = drive.with(|g, _| g.svg_keys().iter().position(|k| k == key)).await.ok_or("the symbol is not in the catalog")?;
            for _ in 0..index / game::GALLERY_PAGE {
                drive.press("act").await?;
            }
            let shown = wait_for(30.0, || drive.game(|g, _| g.cards.texture_of(key).is_some()).unwrap_or(false)).await;
            if !shown {
                return Err(format!("{key} never became a texture (page {})", drive.with(|g, _| g.gallery_page).await));
            }
            let (found, fit) = drive.with(|g, _| (g.cards.texture_of(key).map(|t| (t.gpu_texture().clone(), t.size)), g.cards.artwork.fit_of(key))).await;
            let (texture, size) = found.ok_or("no texture")?;
            let source = fit.and_then(|f| f.source).ok_or("the symbol has no natural source (it would be drawn by its document box)")?;
            let artwork = drive.page.artwork.clone();
            let table_pixels = artwork.read_pixels(&texture).await.map_err(|e| e.to_string())?;
            let text = String::from_utf8(files::bytes(key.to_string()).await?).map_err(|_| "not text")?;
            let reference_text = with_view_box(&text, source.x, source.y, source.width, source.height).ok_or("no <svg> element")?;
            let reference = Arc::new(DrawingSvg::from_svg(&reference_text, &DrawingSvgOptions::default())?);
            let plain = artwork.document(key).ok_or("not loaded")?;
            let size = PixelSize::new(size.width, size.height);
            let reference_texture = artwork.draw_document(&reference, None, size).map_err(|e| e.to_string())?;
            let plain_texture = artwork.draw_document(&plain, None, size).map_err(|e| e.to_string())?;
            let reference_pixels = artwork.read_pixels(&reference_texture).await.map_err(|e| e.to_string())?;
            let plain_pixels = artwork.read_pixels(&plain_texture).await.map_err(|e| e.to_string())?;
            let whole = difference(&table_pixels, &reference_pixels);
            let quarter = difference(&table_pixels, &plain_pixels);
            let coverage = covered(&table_pixels);
            let draws = artwork.stats().natural_source_draws;
            verdict(whole < 2.0 && quarter > 8.0 && coverage > 0.05, format!("{key} ({}x{} texture, source {:.0},{:.0} {:.0}x{:.0}): mean difference from the drawing with that viewBox {whole:.2}, from the document-box drawing (the cut-off quarter) {quarter:.2}; {:.0} % of its pixels covered; {draws} natural-source textures drawn so far", size.width, size.height, source.x, source.y, source.width, source.height, coverage * 100.0))
        })
        .await;
```

**Watch for.**
- `read_pixels` takes the wgpu texture (`gpu_texture()`), not the engine's render target.
- Do not draw INTO an artwork texture's render target with `begin_target`; it is the
  texture the store drew. Draw it with `image_target` only.

**See also.** "Read pixels off the WebGPU canvas and compare them with the
blending arithmetic" for reading the canvas instead of a texture.

### Check a composed card's text layout from what the composer reports

**When you want this.** Proving composed text did what you asked - it wrapped, stayed in its
box, and each line sits where its alignment puts it - without judging pixels.

**The shape.** The composed card's `description` is a `TextSvg` with `path_data`, the size it
was written at, and its `layout` (lines with `x` and `width`). The sample keeps a small
summary per card and checks: every point of the path data inside `DESCRIPTION_BOX` (half a
unit of slack), each line's `x` where left, centre or right alignment puts it, and no
`<text` in the document.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/elements.rs
/// Every x, y of a path's data.
fn points(data: &str) -> Vec<(f32, f32)> {
    let numbers: Vec<f32> = data.split(|c: char| c.is_ascii_alphabetic() || c == ' ').filter(|s| !s.is_empty()).filter_map(|s| s.parse().ok()).collect();
    numbers.chunks(2).filter(|p| p.len() == 2).map(|p| (p[0], p[1])).collect()
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/elements.rs
            let d = &card.description;
            let inside = points(&d.path_data).iter().all(|(x, y)| *x >= left - 0.5 && *x <= left + width + 0.5 && *y >= top - 0.5 && *y <= top + height + 0.5);
            let aligned = d.layout.lines.iter().all(|l| {
                let expected = match align {
                    CardTextAlign::Left => 0.0,
                    CardTextAlign::Center => (width - l.width) / 2.0,
                    CardTextAlign::Right => width - l.width,
                };
                (l.x - expected).abs() < 0.01
            });
            out.push(ComposedSummary {
                key,
                align,
                description_lines: d.layout.lines.len(),
                description_size: d.size,
                description_cut: card.description_cut(),
                description_inside: inside,
                lines_aligned: aligned,
                has_text_element: card.svg.contains("<text"),
                bytes: card.svg.len(),
                missing: card.missing.clone(),
            });
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/selftest/mod.rs
    report
        .run("elements: a long description wraps to more than one line, inside its box, in each alignment", async {
            let cards = drive.with(|g, _| g.elements.clone()).await;
            let ok = cards.iter().all(|c| c.description_lines > 1 && c.description_inside && c.lines_aligned && !c.description_cut);
            let per_align: Vec<String> = cards.iter().step_by(6).map(|c| format!("{} {:?}: {} lines at {:.2} px", c.key, c.align, c.description_lines, c.description_size)).collect();
            verdict(ok && cards.len() == 24, per_align.join("; "))
        })
        .await;
```

**Watch for.** For host tests (no browser, no font file), `compose::FixedAdvanceCardFont`
implements the same font seam with fixed advances (the CardsAndDice AGENT-README, TEXT ON
CARDS, HOST TESTS).

## Checking sound, pads and logs in the page

### Put a simulated gamepad in place of the browser's in a self-test

**When you want this.** A headless browser has no gamepad, but you want the
self-test to drive the menus and play with one, in both button profiles.

**The shape.** The engine reads pads through a gamepad source it can be handed
(`engine.set_gamepad_source`). The test makes the engine's own
`SimulatedGamepadSource`, pushes one standard-layout pad snapshot, hands a
shared `Rc<RefCell<..>>` of it to the engine, and flips buttons on it itself;
each change bumps the snapshot's timestamp. At the end it puts
`BrowserGamepads::new()` back.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/selftest/checks.rs
/// The standard mapping's button indexes the self-test presses on its simulated pad.
mod pad {
    pub const A: usize = 0;
    pub const B: usize = 1;
    pub const Y: usize = 3;
    pub const RIGHT_SHOULDER: usize = 5;
    pub const START: usize = 9;
    pub const UP: usize = 12;
    pub const DOWN: usize = 13;
    pub const RIGHT: usize = 15;
}

/// The simulated gamepad (the engine's own simulated source, put in place of the browser's).
struct Pad(Rc<RefCell<SimulatedGamepadSource>>);

impl Pad {
    async fn press(&self, button: usize) {
        self.set(button, true);
        web::sleep_ms(120.0).await;
        self.set(button, false);
        web::sleep_ms(180.0).await;
    }

    fn set(&self, button: usize, down: bool) {
        let mut source = self.0.borrow_mut();
        if let Some(p) = source.pads.first_mut() {
            p.buttons[button] = RawButton::digital(down);
            p.timestamp += 1.0;
        }
    }
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/selftest/checks.rs
    // ---- the gamepad (simulated at the engine's state-reading seam) ---------------------------
    let pads = Rc::new(RefCell::new(SimulatedGamepadSource::default()));
    {
        let mut p = pads.borrow_mut();
        p.pads.push(RawGamepadSnapshot::standard(0, "Simulated Xbox Wireless Controller (STANDARD GAMEPAD)"));
        p.rumble_supported = true;
    }
    host.with_engine(|e| e.set_gamepad_source(Box::new(pads.clone())));
    let pad = Pad(pads.clone());
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/selftest/checks.rs
    // The pad goes away again (the browser's source back in place).
    host.with_engine(|e| e.set_gamepad_source(Box::new(codebrix_gameengine::browser::BrowserGamepads::new())));
```

**Watch for.**
- A simulated pad press gives the page no user activation, exactly like a real
  pad: the self-test uses that to prove a link the popup blocker refuses is
  reported to the game.
- Hold a button across at least one fixed step (here 120 ms) or the game may
  never see it down.

**See also.** "Put a simulated gamepad at the engine's seam to test pad input
without a pad" (GameEngineDemo); "Test input bindings with simulated keys and a
simulated pad, on the host" in BLUEPRINTS-TestingGames-RulesAndBackendTests.md;
the AGENT-README's input section, on `SimulatedGamepadSource` at the
`engine.set_gamepad_source` seam.

### Put a simulated gamepad at the engine's seam to test pad input without a pad

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders self-test

**When you want this.** Headless Chrome has no game controller, yet the mapping, the .NET button
names, sticks, triggers, dead zones, the action map, the last device and rumble should all be
checked.

**The shape.** A `SimulatedGamepadSource` shared as `Rc<RefCell<..>>` goes in with
`engine.set_gamepad_source(Box::new(pads.clone()))`; the engine reads it exactly as it reads
`navigator.getGamepads()`. The test pushes a `RawGamepadSnapshot::standard(..)`, sets buttons,
axes and trigger values, and reads `rumble_log`; `rumble_supported = false` makes rumble
answer `NotSupported`. The browser's own conversion is checked separately by feeding
`BrowserGamepads::snapshot_of` an object of the shape the browser hands out.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/selftest/checks_input.rs
    // ---- the gamepad, through the simulated source at the state-reading seam ----
    let pads = Rc::new(RefCell::new(SimulatedGamepadSource { rumble_supported: true, ..SimulatedGamepadSource::default() }));
    host.with_engine(|e| e.set_gamepad_source(Box::new(pads.clone())));
    pads.borrow_mut().pads.push(RawGamepadSnapshot::standard(0, "Xbox Wireless Controller (STANDARD GAMEPAD Vendor: 045e Product: 0b13)"));
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/selftest/checks_input.rs
    report
        .run("input: sticks, dead zone and triggers", async {
            let x0 = g(&host, |g, _| g.dot.x);
            {
                let mut p = pads.borrow_mut();
                p.pads[0].axes[0] = -0.9;
                p.pads[0].axes[3] = 0.05; // inside the dead zone
                p.pads[0].buttons[7].value = 0.75;
                p.pads[0].buttons[7].pressed = true;
            }
            web::sleep_ms(400.0).await;
            let (left, right, trigger) = g(&host, |_, e| e.input.gamepads.pad(0).map(|p| (p.left_stick, p.right_stick, p.right_trigger)).unwrap_or_default());
            let x1 = g(&host, |g, _| g.dot.x);
            {
                let mut p = pads.borrow_mut();
                p.pads[0].axes[0] = 0.0;
                p.pads[0].axes[3] = 0.0;
                p.pads[0].buttons[7].value = 0.0;
                p.pads[0].buttons[7].pressed = false;
            }
            // The pad's state keeps the browser's numbers; the action map applies its dead zone.
            let mapped = g(&host, |g, _| g.map.get_stick(codebrix_gameengine::input::gamepad::GamepadStick::Right));
            verdict(left.x < -0.8 && (right.y + 0.05).abs() < 0.01 && mapped.y == 0.0 && (trigger - 0.75).abs() < 0.01 && x1 < x0 - 10.0, format!("left stick x {:.2} (magnitude {:.2}, {}); right stick y {:.2} as read, {:.2} through the action map's dead zone; right trigger {trigger:.2}; the dot x {x0:.0} -> {x1:.0}", left.x, left.magnitude(), left.direction(0.5).name(), right.y, mapped.y))
        })
        .await;

    report
        .run("input: rumble through the engine's one call", async {
            let outcome = host.with_engine(|e| e.rumble(0, 0.8, 0.4, 0.25));
            let log = pads.borrow().rumble_log.last().copied();
            pads.borrow_mut().rumble_supported = false;
            let refused = host.with_engine(|e| e.rumble(0, 0.8, 0.4, 0.25));
            let missing = host.with_engine(|e| e.rumble(3, 0.8, 0.4, 0.25));
            verdict(outcome == Some(RumbleOutcome::Accepted) && log.is_some() && refused == Some(RumbleOutcome::NotSupported) && missing.is_some_and(|m| m != RumbleOutcome::Accepted), format!("accepted {outcome:?} (the seam got {log:?}); a pad without rumble {refused:?}; no pad in slot 3 {missing:?}"))
        })
        .await;
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/selftest/checks_input.rs
    report
        .run("input: the browser's pad conversion on browser-shaped data", async {
            // An object of the shape navigator.getGamepads() hands out (no real pad in headless Chrome), read by the
            // SAME conversion BrowserGamepads uses for a real pad, then through the engine's standard mapping.
            let json = r#"{"index": 1, "id": " Xbox Wireless Controller (STANDARD GAMEPAD) ", "mapping": "standard", "connected": true, "timestamp": 1234.5,
                "buttons": [{"pressed": true, "value": 1}, {"pressed": false, "value": 0.25}, {"pressed": false, "value": 0}, {"pressed": false, "value": 0},
                            {"pressed": false, "value": 0}, {"pressed": false, "value": 0}, {"pressed": false, "value": 0.6}, {"pressed": true, "value": 0},
                            {"pressed": false, "value": 0}, {"pressed": false, "value": 0}, {"pressed": false, "value": 0}, {"pressed": false, "value": 0},
                            {"pressed": true, "value": 1}, {"pressed": false, "value": 0}, {"pressed": false, "value": 0}, {"pressed": false, "value": 0},
                            {"pressed": false, "value": 0}],
                "axes": [0.5, -1.0, 0.0, 2.0]}"#;
            let Ok(value) = js_sys::JSON::parse(json) else { return Err("JSON.parse failed".to_string()) };
            let pad: web_sys::Gamepad = wasm_bindgen::JsCast::unchecked_into(value);
            let snap = codebrix_gameengine::browser::BrowserGamepads::snapshot_of(&pad);
            let mut source = SimulatedGamepadSource { pads: vec![RawGamepadSnapshot { index: 0, ..snap.clone() }], ..SimulatedGamepadSource::default() };
            let mut pads = codebrix_gameengine::input::gamepad::Gamepads::new();
            pads.update(&mut source);
            let Some(state) = pads.pad(0) else { return Err(format!("no pad from {snap:?}")) };
            let named = state.is_down(GamepadButton::A) && state.is_down(GamepadButton::DPadUp) && !state.is_down(GamepadButton::B);
            let ok = snap.index == 1 && snap.id == "Xbox Wireless Controller (STANDARD GAMEPAD)" && snap.mapping == codebrix_gameengine::input::gamepad_mapping::RawMapping::Standard
                && snap.buttons.len() == 17 && (snap.buttons[1].value - 0.25).abs() < 1e-6 && snap.buttons[7].value == 1.0 && snap.axes == vec![0.5, -1.0, 0.0, 1.0] && !snap.has_rumble && snap.connected
                && named && state.left_stick.y > 0.99;
            verdict(ok, format!("snapshot: index {}, id {:?}, {:?}, {} buttons (B value {:.2}, the pressed RT without a value reads {:.1}), axes {:?}, rumble {}; through the standard mapping: A and D-pad up held {named}, left stick y {:.2} (up is positive)", snap.index, snap.id, snap.mapping, snap.buttons.len(), snap.buttons[1].value, snap.buttons.get(7).map(|b| b.value).unwrap_or(-1.0), snap.axes, snap.has_rumble, state.left_stick.y))
        })
        .await;
```

**Watch for.**
- The pad's state keeps the browser's numbers; the action map applies its own dead zone
  (a right stick at 0.05 reads 0.05 on the pad and 0 through the map).
- The standard mapping's index 16 is the logo button, named `Guide`; a pressed trigger
  reported without a value reads 1.0; axes are clamped to -1..1.
- A real controller and real rumble remain for a person, on the Gamepad page.

**See also.** "Put a simulated gamepad in place of the browser's in a self-test"
for the same seam in another sample.

### Check the music, the pause duck and page hiding from engine and audio state

**When you want this.** You want a test to prove what the player hears - the
title track streaming and advancing, the music ducked under the pause menu,
the music held (not restarted) while the page is hidden - without listening.

**The shape.** The page's `AudioEngine` lists what is playing
(`playing()`: kind, name, id, heard gain, state); the engine's music manager
reports its position, duck multiplier and paused state; the game's music
director names its current track. Checks compare those before and after a
real key or a real hide.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/selftest/checks.rs
/// The gain the current music stream is heard at, with its name and state.
fn music_gain(host: &GameHost) -> Option<(String, f32, String)> {
    let current = game(host, |g, _| g.music().current_track()).flatten()?;
    let audio = audio(host)?;
    audio.playing().into_iter().find(|p| p.kind == PlayingKind::Stream && p.name == current).map(|p| (p.name, p.heard_gain, format!("{:?}", p.state)))
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/selftest/checks.rs
    {
        let outcome = match audio(&host) {
            None => Err("no audio engine".to_string()),
            Some(a) => {
                let ok = wait_for(3.0, || a.audio_context().state() == AudioContextState::Running && a.status() == AudioStatus::Running).await;
                let t0 = a.now();
                web::sleep_ms(500.0).await;
                let t1 = a.now();
                verdict(ok && t1 - t0 > 0.3, format!("context {:?}, engine {:?}, audio time advanced {:.3} s in 0.5 s", a.audio_context().state(), a.status(), t1 - t0))
            }
        };
        report.check("audio: the audio context runs", outcome);
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/selftest/checks.rs
    // ---- pause menu: the music ducked ---------------------------------------------------------
    {
        let before = music_gain(&host);
        key("Escape", 80.0).await;
        let paused = wait_for(1.0, || screen(&host) == Some(GameScreen::Paused)).await;
        web::sleep_ms(900.0).await;
        let during = music_gain(&host);
        let duck = host.with_engine(|e| e.managers.music.duck_multiplier()).unwrap_or(1.0);
        let ducked = game(&host, |g, _| g.music().is_pause_ducked()).unwrap_or(false);
        let still_playing = host.with_engine(|e| e.managers.music.is_playing() && !e.managers.music.is_paused()).unwrap_or(false);
```

While the page is hidden the engine pauses, and the music is held where it is:
the same stream id before, during and after, and its position standing still:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/selftest/checks.rs
        let id_before = stream_id();
        action("hide");
        let hidden = wait_for(4.0, || host.with_engine(|e| e.is_page_hidden() && e.is_paused()).unwrap_or(false)).await;
        let music_paused = host.with_engine(|e| e.managers.music.is_paused()).unwrap_or(false);
        let while_hidden = music_gain(&host).map(|(n, g, st)| format!("{n} {st} heard at {g:.2}")).unwrap_or_else(|| "no music stream".to_string());
        let notified = game(&host, |g, _| g.session().log().any_containing("page hidden")).unwrap_or(false);
        // The music is PAUSED where it is (the stream held, not stopped): its position stands still while the page is
        // hidden, and the same stream goes on afterwards (no new one, no new download).
        let p0 = host.with_engine(|e| e.managers.music.position()).flatten();
        web::sleep_ms(600.0).await;
        let p1 = host.with_engine(|e| e.managers.music.position()).flatten();
        let id_hidden = stream_id();
        action("show");
        let shown = wait_for(4.0, || host.with_engine(|e| !e.is_page_hidden() && !e.is_paused()).unwrap_or(false)).await;
        let pause_menu = wait_for(2.0, || screen(&host) == Some(GameScreen::Paused)).await;
```

The frame-rate check reads the host's own statistics:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/selftest/checks.rs
    {
        let f0 = host.stats().frames;
        let t0 = web::now_ms();
        web::sleep_ms(2000.0).await;
        let stats = host.stats();
        let seconds = (web::now_ms() - t0) / 1000.0;
        let fps = (stats.frames - f0) as f64 / seconds;
        let r = stats.last_render;
        let engine_fps = host.with_engine(|e| e.frames_per_second()).unwrap_or(0.0);
```

**Watch for.**
- The `AudioContext`, `AudioContextState` and `BaseAudioContext` features of
  `web-sys` are named in the frontend's Cargo.toml for `audio_context().state()`.
- Wait out a fade (here 900 ms) before reading a ducked gain.

### Count what a stream asks for, to prove it reads in parts

**When you want this.** A check (in a self-test or by hand) that a long track is fetched in
bounded parts as it plays, and that a paused track asks for nothing.

**The shape.** A `thread_local` map of `Traffic` per file name, bumped inside the two stream
closures (ranges and downloads asked, bytes requested, bytes received). The audio self-test
plays track A for a few seconds and requires that only a bounded part of the file was asked
for; it pauses the music and requires no request at all while paused, and no new download
after resuming.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/files.rs
thread_local! {
    static TRAFFIC: RefCell<std::collections::HashMap<&'static str, Traffic>> = RefCell::new(std::collections::HashMap::new());
}

/// What the stream helper asked of a music file through the two closures, and what arrived.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Traffic {
    /// Ranged reads asked for.
    pub ranges: u64,
    /// Downloads from an offset asked for (each open-ended: to the file's end).
    pub downloads: u64,
    /// The bytes ASKED FOR: each range's length, and for a download the rest of the file from its offset.
    pub requested: u64,
    /// The bytes handed to the audio crate.
    pub received: u64,
}

/// The traffic of a music file so far.
pub fn traffic(name: &str) -> Traffic {
    TRAFFIC.with(|t| t.borrow().get(name).copied().unwrap_or_default())
}

fn note(name: &'static str, f: impl FnOnce(&mut Traffic)) {
    TRAFFIC.with(|t| f(t.borrow_mut().entry(name).or_default()));
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/selftest/checks_audio.rs
    report
        .run("audio: a long track is fetched by parts, as it plays", async {
            // Track A anew from its start, counting only what this play asks for.
            e(&host, |e| e.managers.music.stop(0.0, MusicTransitionQuantize::Immediate));
            wait_for(3.0, || streams(&audio).is_empty()).await;
            let before = crate::files::traffic(crate::files::names::MUSIC_A_OGG);
            e(&host, act::play_a);
            wait_for(10.0, || streams(&audio).iter().any(|s| s.name == audio_mix::STREAM_A)).await;
```

**Watch for.** Count from a moment after the pause: what was already on its way may still land
(the check waits 400 ms before taking its first count).

### Tee the engine's log to the console and a buffer the walkthrough checks

**Also seen in.** the same sink in `CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/main.rs` and `CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/demo.rs`

**When you want this.** You want the engine's warnings on the console while
developing AND kept in memory so an in-page self-test can assert on them: that
nothing was warned about at the end of a walkthrough, that a missing glyph was
reported exactly once, or that no warning came where none is due.

**The shape.** A `LogSink` writes each line to the engine's own
`ConsoleLogSink` and keeps a bounded copy in a thread-local. `main` installs it
with `logging::with_logger(|l| l.set_sink(..))` before launch; the host is made
with `console_log: false` so it does not replace the sink. The self-tests filter
the kept lines by level and by text.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/main.rs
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
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/selftest.rs
fn warnings() -> Vec<String> {
    crate::log_lines().into_iter().filter(|(l, _)| matches!(l, LogLevel::Warning | LogLevel::Error)).map(|(_, m)| m).collect()
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/selftest.rs
    let w = warnings();
    r.record("console: the engine logged no warning or error", verdict(w.is_empty(), format!("{} lines {:?}; {:.0} s so far", w.len(), w.iter().take(3).collect::<Vec<_>>(), (web::now_ms() - t0) / 1000.0)));
```

GameEngineDemo keeps the same sink in `demo.rs` and checks one report by its
text: a character the font lacks is drawn as `.notdef` and warned about once.

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/selftest/checks_drawing.rs
    report
        .run("drawing: a missing glyph is drawn as .notdef and reported once", async {
            web::sleep_ms(500.0).await;
            let reports: Vec<String> = log_lines().into_iter().filter(|(l, m)| *l == LogLevel::Warning && m.contains("U+2603")).map(|(_, m)| m).collect();
            verdict(reports.len() == 1 && reports[0].contains(".notdef"), format!("{} report(s) after {} frames: {reports:?}", reports.len(), host.stats().frames))
        })
        .await;
```

**Watch for.** Missing images, fonts and glyphs are warned once each on the
engine's log (AGENT-README, LOGGING): look at the console while developing,
and a clean log at the end of a walkthrough is a cheap check that every asset
arrived.

**See also.** "Run an unattended walkthrough that carries its counts across a
reload in session storage".
