================================================================================
AGENT-README: CodeBrix.WebPlatform.GameEngine
A Guide for AI Coding Agents - CONSUMING the
CodeBrix.WebPlatform.GameEngine.ApacheLicenseForever NuGet package
================================================================================

The cards-and-dice package built on this one has its own guide:
src/CodeBrix.WebPlatform.GameEngine.CardsAndDice/AGENT-README.txt (packed into
the CodeBrix.WebPlatform.GameEngine.CardsAndDice.ApacheLicenseForever package).


OVERVIEW
========
CodeBrix.WebPlatform.GameEngine is a 2D and 2.5D game engine, with built-in
game controller support, for the Rust-to-WebAssembly frontend of a
CodeBrix.WebPlatform application, for .NET 10 or later. It brings the Rust
crate codebrix-gameengine to the frontend as a CRATE BUNDLE that the
application's build program registers, so that the frontend still builds
offline, with nothing to download.

What the package carries:
  - codebrix-gameengine, the first-party crate of the repository, in vendored
    form;
  - the third-party crates of its crate set: the XML reader roxmltree (with
    memchr) and the browser binding crates wasm-bindgen, js-sys, web-sys and
    wasm-bindgen-futures (with what they bring). Every one is the PLATFORM'S
    OWN COPY, at its version and with its content - web-sys is the platform's
    patched copy, with its additive declarations released (the platform's
    AGENT-README, WEB-SYS: THE RELEASED DECLARATIONS) - so that a frontend
    keeps one copy of each;
  - all of that as ONE archive, gameengine-crates.zip, with the generated
    third-party notices of those crates,
    THIRD-PARTY-NOTICES-GameEngineCrates.txt;
  - a .NET assembly with one public class, GameEngineCrates: the one call a
    build program makes to register the crates (after the bundles the engine
    builds on), the paths of the archive and the notices, and the package's
    identity.

The engine builds on three other members of the family, which the package
depends on and registers first: CodeBrix.WebPlatform.WebGpu (the canvas host,
its frame loop and layers, the text facility, PNG / JPEG decoding),
CodeBrix.WebPlatform.WebGpu.Graphics (the SpriteBatch every picture is drawn
with) and CodeBrix.WebPlatform.Audio (the page's AudioEngine). A game names
only codebrix-gameengine; the engine re-exports those crates.

The engine is a FRESH DESIGN, "similarly capable" to the .NET engine of the
CodeBrix.Platform family and familiar to a developer of it: the same concept
names in Rust casing, the same asset formats where one exists, so that a team
can design for both engines at once and share design, data tables and assets
(not code). It is not a translation of the .NET engine's source.

The crate has two parts. Every module but `browser` is browser-free plain
Rust, built and tested on the host: the loop, pause and the start action,
input (keyboard, mouse, touch and gestures, gamepads, on-screen controls,
actions), draw lists, scenes and tiles in seven coordinate systems, views,
tilesheets, sprites, animation, movement, collisions, particles, lighting,
display effects, components, timers, the sound facade and the music director
as arithmetic over a sound interface, assets, Tiled import, pixel frames. A
game's own rules crate that uses only these modules depends on nothing from
the browser and is tested with `cargo test`. The module `browser`, compiled
for wasm32 only, puts the engine in a page: the GameCanvas component, the
renderer over the SpriteBatch, text over the canvas crate's facility, gamepad
polling and rumble, the bridge to the AudioEngine and the stream helper,
fullscreen, pointer lock, the cursor, the wake lock, page visibility and
links.

THE ENGINE NEVER FETCHES AND STORES NOTHING. Assets are bytes the game hands
over (downloaded with the platform's generated client); settings, scores and
saved games are the game's own - and every piece of engine state is readable
and settable through the public API, so a developer builds a save of their
own (SAVING A GAME).

The browser part has been run in Google Chrome on Linux only (BROWSERS).

The library is new code of the CodeBrix project; it is not derived from any
other project.


THE RULES OF THE PACKAGE
========================
  - EXACT PINS, ONE CORE. The package depends on CodeBrix.WebPlatform.Core,
    CodeBrix.WebPlatform.WebGpu, CodeBrix.WebPlatform.WebGpu.Graphics and
    CodeBrix.WebPlatform.Audio, each at EXACTLY the version it was built
    against; the WebGpu family release and the Audio release it pins were
    built against the same Core. Use it with the platform packages of that
    Core version (the build program's FrontendBuilder in particular); NuGet
    reports a version conflict at restore otherwise.
  - THE PLATFORM'S STRICT RULE IS MET. Every crate the package carries is the
    platform's own copy (or the copy of the family package it comes from), at
    the same version with the same content. Registering the bundle never
    stops a build on its own.
  - NO ASP.NET. Neither the package's assembly nor its dependencies bring
    ASP.NET into the build program, and the engine has nothing for the
    backend.
  - NO JAVASCRIPT. The crate reaches the browser through web-sys only, by its
    cargo features (the rumble, wake-lock and user-activation declarations it
    uses are among the platform's released ones; never
    --cfg=web_sys_unstable_apis).
  - THE ENGINE NEVER FETCHES AND STORES NOTHING (OVERVIEW).


INSTALLATION
============
PackageId:  CodeBrix.WebPlatform.GameEngine.ApacheLicenseForever

    dotnet add package CodeBrix.WebPlatform.GameEngine.ApacheLicenseForever

Add it to the application's BUILD PROGRAM - the program that references
CodeBrix.WebPlatform.FrontendBuilder and materializes the frontend. Its
buildTransitive targets copy the folder gameengine-crates/ (the archive and
the notices) beside the build program; the WebGpu, Graphics and Audio
packages it depends on copy their own folders the same way. The backend and
the frontend do not reference the package.

IMPORTANT: the NuGet package id is
CodeBrix.WebPlatform.GameEngine.ApacheLicenseForever (NOT
"CodeBrix.WebPlatform.GameEngine" - the suffix exists only to make the package
licence obvious forever). The assembly name and primary namespace are
CodeBrix.WebPlatform.GameEngine.

License: Apache License 2.0 (SPDX: Apache-2.0) for the code of the repository,
codebrix-gameengine included (PackageRequireLicenseAcceptance). The
third-party crates keep their own permissive licences (NOTICES FOR A BUILT
SITE).

Requirements: those of a CodeBrix.WebPlatform application (the .NET SDK, Rust
with its WebAssembly target), and a browser with WebGPU to play.


KEY NAMESPACES / USINGS
=======================
    using CodeBrix.WebPlatform.GameEngine;          // GameEngineCrates

There are no sub-namespaces. The build program also uses the platform's
namespaces (CodeBrix.WebPlatform.FrontendBuilder and its sub-namespaces).

In the frontend (Rust):

    use codebrix_gameengine::{Engine, EngineConfiguration, Game, FixedUpdateStep, FrameTime};
    use codebrix_gameengine::browser::{GameCanvas, GameHost, GameHostOptions};  // wasm32 only
    // and by module: codebrix_gameengine::{input, draw, scene, view, tilesheet,
    //   sprite, animation, movement, collision, particles, lighting, effects,
    //   components, audio, music, timers, value_bag, plugins, assets, tiled,
    //   pixel_frame, math, logging, json, xml, ids, presentation, engine}

The engine re-exports the crates it builds on, so a frontend that names only
the engine reaches them: codebrix_gameengine::browser::{codebrix_webgpu,
codebrix_webgpu_graphics, codebrix_audio}.


THE BUILD PROGRAM SIDE
======================
    1. Reference CodeBrix.WebPlatform.GameEngine.ApacheLicenseForever from the
       build program.
    2. Call GameEngineCrates.Register() BEFORE MaterializeAsync (and before
       any build or serve that materializes). It registers the Graphics
       package's bundle (which registers the WebGpu package's first), the
       Audio package's, then the engine's own. Calling it again, or after
       GraphicsCrates.Register() / AudioCrates.Register(), changes nothing.
       Nothing registers itself: a package that is only referenced adds no
       crate.
    3. Materialize as usual. MaterializeResult.CrateBundles has one
       CrateBundleOutcome per bundle; for "gameengine", AddedCrates is
       codebrix-gameengine and SharedCrates the crates the platform already
       carries.

    using CodeBrix.WebPlatform.FrontendBuilder;
    using CodeBrix.WebPlatform.GameEngine;

    GameEngineCrates.Register();
    var frontend = new PlatformFrontend(options);
    var result = await frontend.MaterializeAsync(cancellationToken);

CRATE MODES. In the default mode (CrateMode.PlatformCratesOnly) the crates are
unpacked into the frontend's vendor folder beside the platform's, and the
frontend builds offline. In CrateMode.ApplicationAddsCrates the bundles are
unpacked and used the same way, and the crates the application adds from
crates.io sit beside them; an added crate that asks for another version of a
crate the platform or a registered bundle provides is refused with an
explanation (the platform's AGENT-README, THE PLATFORM'S CRATES, has the
whole account). The repository's own tests materialize in the default mode.


THE BACKEND SIDE
================
The engine has nothing for the backend and never fetches. The backend serves
the game's files; the frontend downloads them with the platform's GENERATED
CLIENT and hands the bytes to the engine. Two usual ways:

  - A FILE SOURCE (the platform's): ONE assembly-level line on the backend
    assembly, beside its [assembly: WireRequestMarker] line, names a type of
    the application's own (or an add-on's) that implements the platform's
    file-source interface over its files:

        [assembly: WireFileSource(typeof(MyGameFileSource), FileSourceAccess.AllowAnonymous)]

    The platform's Backend package serves it below /api/file-sources/<name>
    (whole files, ranges, conditional requests, an ETag per file), and the
    frontend's generated module (src/generated/file_sources.rs) gets, per
    source, url, list, bytes, stream, range and stream_from by file name -
    exactly what the asset loader and the stream helper need. Game art is
    usually public: FileSourceAccess.AllowAnonymous. The platform's
    AGENT-README (FILE SOURCES) has the interface and the options
    (compression of whole-file answers, switching a source off).
  - [WireFile] ACTIONS of a controller of the application's own: <name>_bytes
    and <name>_stream in the generated client; [WireFile(CanSeek = true)] adds
    ranged reads, which a streamed music track needs.

Music is STREAMED (Ogg/Vorbis, read in bounded ranges as it plays); pictures,
fonts, maps and sound effects are fetched whole. The samples GameEngineDemo
and BrixInvaders serve everything through one file source.


THE FRONTEND SIDE
=================
The frontend names the crate in its own Cargo.toml, at the version the
package's archive carries (the codebrix-gameengine folder in
gameengine-crates.zip names it; MaterializeResult.CrateBundles lists it):

    [dependencies]
    codebrix-gameengine = "<the version in the archive>"
    dioxus = { version = "<the platform's>", default-features = false, features = ["minimal", "web", "mounted"] }

(dioxus for the frontend's own components and rsx!, at the version and with
the features the platform's frontend uses). A game crate of the application's
own that the frontend names by path may name codebrix-gameengine too.

  SHOWING A GAME: GameCanvas AND GameHost (module browser, wasm32 only).

    use codebrix_gameengine::browser::{GameCanvas, GameHost};
    use codebrix_gameengine::{EngineConfiguration, Game};
    use dioxus::prelude::*;

    struct MyGame;
    impl Game for MyGame {}

    #[component]
    fn Play() -> Element {
        let host = use_hook(|| GameHost::new(EngineConfiguration::default(), MyGame));
        rsx! { GameCanvas { host, canvas_class: "game-canvas" } }
    }

  - GameHost: the engine, the game and the page services of ONE canvas,
    shared (a cheap clone). GameHost::new(config, game),
    GameHost::with_options(config, game, GameHostOptions { .. }) and
    GameHost::with_game_factory(config, options, |engine: &mut Engine| game)
    - the factory form makes the game OVER the host's engine (gamepad source
    and sound output already in place), for a game that registers its sounds,
    makes particle surfaces or lays out on-screen controls as it is made.
    GameHostOptions (Default): audio: HostAudio::Create(Box<EngineOptions>)
    (the host makes the page's ONE AudioEngine; while the engine waits for
    the start action its own start-at-first-action is off) |
    HostAudio::Use(audio_engine) (the application made it: several pages, one
    AudioEngine) | HostAudio::Off; console_log: true (the engine's log on the
    browser console); glyph_atlas: GlyphAtlasOptions; tick_audio: true (the
    host's canvas layer calls AudioEngine::tick once per animation frame per
    audio engine; set it false only when the application drives that
    AudioEngine itself - a page has ONE loop).
  - GameCanvas { host, class, canvas_class, label, under, over, clock,
    unavailable_class }: the canvas host's WebGpuCanvas with the engine's
    layer, inside a WebGPU boundary that shows the "WebGPU is not available"
    message where there is none, in a div (`class`) that is the element taken
    fullscreen. GIVE THE CANVAS A SIZE with `canvas_class` (CSS): the surface
    follows its displayed size and the engine letterboxes the playfield into
    it. `under` / `over`: Vec<RendererHandle> layers of the game's own (a
    Graphics 3D scene, an Animation session) drawn under or over the engine's.
    The host is taken at the canvas's first render: to show ANOTHER host,
    give the component a new key. The SAME host may be shown again by a new
    GameCanvas (a route away and back with the host kept at application
    level): the GPU side - textures, render targets, the glyph atlas -
    belongs to the host, so it draws on with everything it had; the canvas
    that went away lets go of its layer and page listeners.
  - An application with its OWN WebGpuCanvas puts host.engine_layer() among
    its layers AND calls host.mount(canvas_id, Some(element_around_it)) once
    the canvas is in the page; without mount there are no page services (no
    pause when hidden, no key release when the focus leaves; fullscreen,
    pointer lock and the cursor do nothing; warned once).
  - KEEP THE HOST ALIVE as long as its canvas shows it (use_hook in the page,
    or application state): the engine's layer holds the host weakly, and a
    dropped host stops the sounds and streams it started.
  - Host calls: with_engine(|e| ..) and with_game::<G, _>(|g, e| ..) answer
    None while the host is busy - never call them from inside a Game callback
    (the game has &mut Engine there); fonts(), audio(), layers(), stats()
    never wait and may be called from anywhere. load_image(name, &bytes,
    mask: Option<Color>) -> Result<TextureId, EngineError> decodes a PNG or
    JPEG into the engine's texture registry (a mask colour made transparent).
    start_now() starts without a start action (the page had one already).
    stats() -> HostStats (frames, started_by, audio_started_in_event - the
    OUTCOME: asked inside the event AND the audio runs -,
    audio_start_asked_in_event, input_events, keys_kept_from_page,
    links_opened, links_refused, page_requests_refused, live_layers, mounts,
    renderers_made, device_lost, frames_without_text, last_render: passes,
    batches, items, draw_calls, uploads). is_fullscreen(),
    is_pointer_locked(), wake_lock_status(), keeps_key_from_page(code,
    modifiers).

  THE START ACTION. A browser lets a page start sound only inside the handler
  of a user action, and shows gamepads only after the page had one. So the
  engine starts WAITING (EngineState::WaitingForStart, with
  EngineConfiguration.wait_for_start_action, default true) for ONE click, tap
  or key: that action starts the page's AudioEngine INSIDE the same DOM event
  handler and begins reading gamepads, and the game hears
  Game::on_started(engine, StartAction::Click | Tap | Key | Programmatic).
  What counts (the HTML activation events): a MOUSE button going down, a
  TOUCH or PEN contact LIFTING (a tap counts at its end), a key going down
  other than Escape and the bare modifier keys (Shift, Control, Alt, Meta);
  never a repeat, never a cancelled pointer. StartGateOptions
  (config.start_gate): hit_region: Option<String> - a click or tap counts
  only inside that hit region of the last frame's draw lists (the game's own
  "Continue" button; the engine ships no widgets); keys_start: bool (true);
  allowed_keys: Option<Vec<KeyCode>>. The game draws its opening screen (a
  button, or a "Game loaded... click Continue to begin" splash) while
  engine.is_waiting_for_start(). engine.start_now() starts without an action.
  A GAMEPAD PRESS CANNOT START IT: before the start action gamepads are not
  read and engine.rumble(..) answers RumbleOutcome::NotStarted. Should the
  browser refuse the sound even then, it starts at the next click, tap or
  key. While waiting, with run_world_while_waiting (default true) the WORLD
  runs - its fixed steps and per-frame upkeep (animation, movement, cameras,
  particles, effects, lighting, components, timers, the music director) - so
  an opening screen can animate; the game's on_fixed_update / on_frame wait
  for the start, on_waiting_frame runs instead, and the game's step numbers
  count from 1 after the start. Music asked for before the start WAITS and
  plays at the start (MusicManager::is_waiting_for_audio_start).

  WHAT NEEDS A CLICK OR A KEY (a USER ACTIVATION; a gamepad press is NOT one):
  starting sound (the start action), going fullscreen
  (engine.request_fullscreen(true)), locking the pointer
  (engine.request_pointer_lock(true)) and opening a link in a new tab.
  Leaving fullscreen, releasing the pointer, the cursor
  (engine.set_cursor_hidden) and the wake lock need none. Before fullscreen
  or pointer lock the browser module asks the browser
  (navigator.userActivation.isActive): without an activation it does NOT ask
  and tells the game, Game::on_page_request_refused(engine,
  PageRequest::Fullscreen | PointerLock), at the next frame - show "press a
  key or click" and ask again from that key or click. Ask in the step of the
  press (on_fixed_update after the key, as the example does); a request made
  long after the action is refused. Pointer lock locks the CANVAS; leaving
  fullscreen leaves only this game's element.

  LINKS: engine.open_link(url) -> Result<(), EngineError> refuses anything but
  an absolute http, https or mailto address; the browser module opens http and
  https in a new tab whose page has no opener (the referrer is sent) and
  refuses mailto and addresses with a user name or password. A link the
  browser does not open (asked outside a click, tap or key - from a gamepad
  button, say) reaches the game at the next frame as
  Game::on_link_refused(engine, url).

  THE WAKE LOCK: engine.set_wake_lock(on) - exactly one screen wake lock is
  held while one is wanted, and it is taken again when the page is shown.

  THE GAME TRAIT AND ONE FRAME (module engine). Every method has an empty
  default:
      on_started(engine, StartAction)     on_fixed_update(engine, FixedUpdateStep)
      on_after_fixed_updates(engine, u32) on_frame(engine, &FrameTime)
      on_paused_frame(engine, &FrameTime) on_waiting_frame(engine, &FrameTime)
      on_render(engine, &FrameTime)       on_render_resized(engine, Size)
      on_paused(engine, PauseReasons)     on_resumed(engine)
      on_stopped(engine)                  on_page_hidden(engine) / on_page_shown
      on_focus_lost(engine) / on_focus_gained
      on_link_refused(engine, &str)       on_page_request_refused(engine, PageRequest)
  ONE MAIN THREAD, no engine thread: the host drives the engine from the
  canvas host's animation frames (FrameTime { number, time, delta }; time is
  the canvas clock, which follows the audio timeline once sound runs). One
  frame, in order:
    1. waiting notices reach the game (on_started, on_paused, on_page_hidden,
       ...); after the start action the gamepads are polled;
    2. running and not paused: each FIXED STEP runs the world's step (plugins'
       pre-cycle hook, PreCycle timers, animators, movement, collisions,
       cameras) and then on_fixed_update(engine, step); after the steps
       on_after_fixed_updates(engine, n); then the per-frame upkeep
       (particles, display effects, lighting, components, the music
       director, the sound facade, PostCycle timers, plugins' post-cycle
       hook) and on_frame. PAUSED (or stopped): only the music director and
       the sound facade go on (a pause-menu duck is heard), then
       on_paused_frame. WAITING: see THE START ACTION;
    3. EVERY frame (also paused and waiting): the world is drawn and submitted
       at z 0, then on_render (the game submits its own draw lists), then the
       on-screen controls when visible (at engine::VIRTUAL_CONTROLS_Z_ORDER).
  A hidden page draws no frames; the host delivers its notices at once
  (on_page_hidden runs while the page is hidden).
  THE FIXED STEP IS ON BY DEFAULT: EngineConfiguration { fixed_update_rate:
  60.0 (steps per second; 0 = off: no fixed steps, on_frame gets the frame's
  delta, capped at max_frame_delta_seconds 0.25), max_fixed_update_steps: 5
  (the rest of a stall is DISCARDED, never replayed) }. After a pause or a
  hidden tab the accumulator starts again (nothing is replayed).
  FixedUpdateStep { step_number (from 1), delta_seconds, tick (the frame
  number), index_in_cycle, steps_in_cycle } with is_last_in_cycle().
  engine.time() is simulated seconds (pauses excluded); engine.input.now() is
  the input clock (real frame time); engine.frames_per_second().
  set_fixed_update_rate(rate), set_max_fixed_update_steps(n), step_clock() /
  step_clock_mut() (FixedStepClock: interpolation_alpha() for smooth drawing
  between steps).

  LIFECYCLE AND PAUSE. EngineState: WaitingForStart, Running, Stopped
  (engine.stop() / start(): frames are still drawn). Pause is separate (a
  paused engine is still Running): PauseReasons is a set of GAME
  (engine.pause() / resume()), PAGE_HIDDEN (with pause_when_hidden, default
  true) and FOCUS_LOST (with pause_when_focus_lost, default false). resume()
  lifts only the GAME reason: a hidden page's pause lasts until the page is
  shown. While paused nothing simulates (no steps, timers, movement,
  animation, particles, effects); the music director and the sound facade
  keep updating; INPUT KEEPS FLOWING (so a pause menu runs on engine input in
  on_paused_frame); the frame is still drawn. engine.is_paused(),
  pause_reasons(), state(), is_running(), is_page_hidden(), has_focus().
  Engine events are also a queue: engine.take_events() -> Vec<EngineEvent>
  (Started, Stopped, Paused, Resumed, PageHidden, PageShown, FocusLost,
  FocusGained, RenderResized). When the canvas loses the keyboard focus to
  another element of the page (a pane's button, Tab), the window loses the
  focus or the page is hidden, every held key, button and touch is released
  (engine.release_held_input(); leaving the canvas for a pane does NOT
  pause).

  CONFIGURATION: EngineConfiguration, a plain struct with Default (no file):
  fixed_update_rate 60, max_fixed_update_steps 5, max_frame_delta_seconds
  0.25, render_resolution, scaling_filter (RenderScalingFilter::Linear |
  NearestNeighbor), integer_scaling (false; whole-number scales for pixel
  art), clear_color (Color::BLACK: the letterbox bars; TRANSPARENT when the
  game has layers UNDER the engine's), wait_for_start_action (true),
  start_gate, run_world_while_waiting (true), pause_when_hidden (true),
  pause_when_focus_lost (false), emulate_mouse_as_touch (false), log_level
  (LogLevel::Warning). Build it with `..EngineConfiguration::default()` (new
  fields are added in time). engine.set_config(config) applies at once.
  RenderResolution: FromFirstSize { scale } (the default, scale 1: fixed from
  the first canvas size), Fixed { width, height }, TrackCanvas { scale }.
  The playfield is aspect-fitted (letterboxed) into the canvas, its corner on
  a whole device pixel, and nothing is drawn into a pixel a letterbox bar
  shares; engine.render_size(), engine.presentation(). A canvas whose surface
  the canvas host made smaller to fit the device's largest texture (a 5K
  fullscreen) keeps its aspect and its pointer mapping.

  INPUT (module input). engine.input holds every device; positions reach the
  game in PLAYFIELD pixels (the canvas's CSS pixels mapped through the
  letterbox; a pointer over the bars keeps outside coordinates). STATE AND
  COUNTS (held keys and buttons, positions, monotonic press counts) are
  always current. THE PER-FRAME LISTS (key events, mouse events, the wheel,
  touches begun and ended, gestures, gamepad connections) follow THE INPUT
  LATCH: inside a fixed step they hold what arrived since the PREVIOUS STEP
  (each event is seen by exactly one step, at any display rate), outside a
  step what arrived since the previous frame; events that arrive while the
  game does not step (paused, waiting) are seen by that frame's callbacks
  only.
  - KEYBOARD (input.keyboard: KeyboardState) by PHYSICAL key position:
    KeyCode is the W3C `code` (KeyCode::KeyW is W on QWERTY and Z on AZERTY;
    ArrowLeft, Space, Enter, Escape, ShiftLeft, Digit1, Numpad0, F1..F12,
    ...); KeyCode::from_code("KeyW"), code(), from_virtual_key_name("W") /
    virtual_key_name() (the .NET VirtualKey names), default_name().
    is_down(code), held_keys(), press_count / release_count / repeat_count
    (monotonic: an edge between two frames is never lost),
    was_pressed_this_frame(code), key_events() (KeyEvent { code, key, action:
    KeyAction::Pressed | Released | Repeated, modifiers }), modifiers(),
    display_name(code) (the browser's own label for that position on the
    player's layout). KEY CLAIMS: claim_key / unclaim_key / is_key_claimed /
    claimed_keys - a claimed key's browser default (scrolling, Space paging)
    is prevented, unless Ctrl, Meta or Alt is held or it is F5, F11 or F12;
    the canvas host keeps nothing from the page while Alt, Ctrl or Meta is
    held either, so Alt+Left on the focused canvas is the browser's Back. The
    action map claims its profile's keys itself.
  - MOUSE (input.mouse: MouseState): position(), position_css(),
    is_inside(), is_down(MouseButton::Left | Right | Middle | Back | Forward
    | Other), press_count / release_count, events() (MouseEvent { kind:
    MouseEventKind::ButtonPressed | ButtonReleased | ButtonCancelled | Moved
    | Wheel(Vector2), position }), wheel_this_frame(), take_wheel(),
    relative_delta() (the browser's own movement under pointer lock).
    ButtonCancelled: the button was let go WITHOUT a release (the browser
    cancelled the pointer, the focus left) - cancel a drag, do not drop it.
    MouseEventKind is non_exhaustive: match it with a `_` arm.
  - TOUCH (input.touch: TouchState): active_touches() (TouchPoint { id,
    position, phase: TouchPhase::Began | Moved | Stationary | Ended |
    Cancelled, start_position, start_time }), touch(id), began_this_frame(),
    ended_this_frame(). A pen counts as touch; with emulate_mouse_as_touch the
    mouse does too (for testing touch on a desktop).
  - GESTURES (input.gestures: GestureRecognizers; this frame's
    engine.input.gestures()): GestureEvent::Tap(TappedEvent { position,
    touch_id }), Swipe(SwipedEvent { direction: SwipeDirection::Right |
    Left | Up | Down, start_position, end_position,
    speed_pixels_per_second }), Pinch(PinchedEvent { phase, touch_ids,
    center, starting_distance, previous_distance, current_distance,
    scale_delta, total_scale }). Options with the .NET defaults:
    TapOptions { max_tap_duration_seconds: 0.3, max_tap_movement_pixels: 20 },
    SwipeOptions { minimum_swipe_speed_pixels_per_second: 200,
    minimum_swipe_distance_pixels: 30 }, PinchOptions {
    minimum_start_distance_pixels: 1 } (not in .NET). A second contact
    cancels a tap or a swipe; touches captured by on-screen controls are not
    gestures. counts() -> GestureCounts (monotonic).
  - ON-SCREEN CONTROLS (input.virtual_controls: VirtualControls): add_stick(
    VirtualStick::new(GamepadStick::Left, center, radius)) (dead_zone 0.15,
    `floating` re-centres where touched), add_button(VirtualButton::new(id,
    center, radius, VirtualOutput::Button(GamepadButton::A) |
    VirtualOutput::Action)) - Button acts as that pad button for every binding
    of it; Action is read by InputBinding::virtual_button(id). visibility:
    VirtualControlsVisibility::Auto (the default: shown while the last device
    used was touch) | AlwaysShown | AlwaysHidden; `style`
    (VirtualControlsStyle; a `font` key for button labels). The engine draws
    them (circles) over everything and feeds them into the action map as a
    virtual pad (device Touch).
  - GAMEPADS (input.gamepads: Gamepads), built into the engine: polled once
    per animation frame (navigator.getGamepads()) AFTER the start action, up
    to MAX_GAMEPADS (4), slots in connection order (a fifth is ignored and
    logged once). The W3C "standard" mapping is mapped to the .NET button
    NAMES: GamepadButton::{A, B, X, Y, Back, Guide, Start, LeftStick,
    RightStick, LeftShoulder, RightShoulder, DPadUp, DPadDown, DPadLeft,
    DPadRight} (name() gives exactly those strings; from_name; ALL). The two
    analogue levers are the fields left_trigger / right_trigger (0..1), not
    buttons. pad(slot) -> GamepadState { slot, index, id, name, connected,
    mapped, buttons, left_stick, right_stick, left_trigger, right_trigger,
    has_rumble, raw } with is_down(button), pressed_buttons(),
    press_count / release_count, stick(GamepadStick::Left | Right);
    connected(), count(), any_down(button), total_press_count(button),
    furthest_stick(stick), events() (GamepadEvent::Connected { slot, name,
    mapped } | Disconnected { slot }). GamepadStickState { x, y (+1 = UP),
    raw_x, raw_y }: magnitude(), angle() (radians from (1, 0)),
    is_engaged(threshold), direction(threshold) -> StickDirection (bit flags
    UP, DOWN, LEFT, RIGHT), with_deadzone(threshold) (unchanged when engaged,
    zeroed otherwise); DEFAULT_DEAD_ZONE 0.15. A pad without the standard
    mapping is exposed RAW and flagged (mapped == false, no named buttons)
    unless Gamepads::set_remap_hook(Box<dyn FnMut(&RawGamepadInfo) ->
    Option<GamepadLayout>>) or set_layout_for(id, layout) gives it a
    GamepadLayout; there is no database of pads. A browser shows a pad only
    in a secure context (HTTPS or localhost) and only after a button on it
    was pressed. State is read at frame rate: a press shorter than one frame
    can be missed.
    RUMBLE, best effort: engine.rumble(slot, low, high, seconds) ->
    RumbleOutcome::Accepted | NotSupported | NoSuchPad | NotStarted - low is
    the strong motor, high the weak one, 0..1, at most MAX_RUMBLE_SECONDS (5).
    It goes to the pad's vibration actuator ("dual-rumble") where the browser
    offers one to an ordinary user, and answers NotSupported where it does
    not. Accepted means ASKED (a later refusal is written to the console
    once). Tests and demos use SimulatedGamepadSource at the same seam
    (engine.set_gamepad_source).
  - ACTIONS (input::actions), the .NET InputActionMap layer most games read
    through:
        let profile = InputBindingProfile::new("Classic")
            .bind("Jump", [InputBinding::key(KeyCode::Space), InputBinding::gamepad_button(GamepadButton::A)])
            .bind("Left", [InputBinding::key(KeyCode::ArrowLeft), InputBinding::dpad(StickDirection::LEFT),
                           InputBinding::stick_push(GamepadStick::Left, StickDirection::LEFT)]);
        let mut map = InputActionMap::new(profile);
        map.set_repeat("MenuDown", InputRepeat::new(0.35, 0.1));   // delay, interval
        // FIRST in every fixed step:
        map.update(&mut engine.input, step.delta_seconds);
        map.was_pressed("Jump"); map.is_held("Left"); map.was_released("Jump");
        map.is_triggered("MenuDown");        // pressed, or repeated while held
        map.get_axis("Left", "Right", Some(GamepadStick::Left), false);  // -1..1
    Bindings: InputBinding::key(code), key_named(code, display),
    gamepad_button(b), dpad(direction), stick_push(stick, direction) (a
    diagonal UP | LEFT is on while both axes are pushed), mouse_button(b),
    virtual_button(id), tap(), swipe(direction). The profile: bind / rebind /
    unbind (builders), add_bindings, set_bindings, remove_action,
    get_bindings, contains_action, copy(name), actions(), key_codes(). The
    map: any_pressed(), pressed_bindings() ("key Enter", "button A"),
    get_stick(stick), set_profile(profile), repeat(action), clear_repeat,
    suppress_held() (what is held when a screen opens does not count until
    released), clear_latched(), simulate_press(action), last_device() /
    set_last_device / note_device_used (InputDeviceKind::KeyboardMouse |
    Gamepad | Touch - for "press A" versus "press Space" prompts), and the pub
    fields stick_press_threshold 0.5, stick_release_threshold 0.3,
    stick_settle_seconds 0.08, stick_dead_zone 0.15, claim_keys true.
    Guarantees: edges are latched until the next update (a tap shorter than a
    step is never lost; a quick release and press between two updates
    reports was_released AND was_pressed); one press per action whatever the
    bindings; held-at-start does not count until released; hold-to-repeat at
    a constant rate (a stall gives one repeat, never a burst); stick pushes
    with hysteresis and settle; buttons on ANY pad, each stick from the pad
    pushed furthest; an unplugged pad releases what it held.
    get_axis(.., vertical: true) reads the stick's y with DOWN positive (the
    screen's direction).
  - THE PROFILE FORMAT (input::profile_format), JSON:
        { "format": "codebrix-input-profile", "version": 1, "name": "Classic",
          "actions": {
            "MoveLeft": [ { "key": "Left" }, { "key": "A" }, { "dpad": "Left" } ],
            "Fire":     [ { "key": "Space", "display": "Space" }, { "button": "A" } ],
            "MenuUp":   [ { "key": "Up" }, { "stick": "Left", "direction": "Up" } ],
            "Click":    [ { "mouse": "Left" } ],
            "Bomb":     [ { "touch": "bomb" } ],
            "Dash":     [ { "stick": "Left", "direction": "Up|Right" }, { "gesture": "Swipe", "direction": "Right" } ],
            "Jump":     [ { "gesture": "Tap" } ] } }
    Keys are the .NET VirtualKey names where one exists (Left, A, Space,
    LeftShift, Number1, NumberPad0), else the W3C code name (Minus,
    BracketLeft); reading accepts either, and Shift / Control / Menu read as
    the left and right key. Buttons are the .NET names. A file holds one
    profile or { "format": .., "version": 1, "profiles": [ .. ] }.
    profile_to_json(&profile), profiles_to_json(&[..]),
    profile_from_json(text), profiles_from_json(text). The .NET engine has no
    file form of a profile today: this is a new shared shape (a C# reader is a
    few lines of System.Text.Json).

  DRAWING (module draw). Drawing is PLAIN DATA: build a DrawList every frame
  from game state, publish() it and submit the snapshot; the renderer paints
  it. Painters are tested by reading draw lists - no GPU needed.
  COORDINATES are playfield pixels, y down. x, y is the CENTRE of an image, a
  rectangle and a hit region, the centre of a circle, and the alignment point
  of a text line whose y is the MIDDLE of the line. Rotation in degrees
  clockwise; alpha 0..1; drawn back to front in the order added.
      let mut list = DrawList::new();
      list.clear();
      list.image(&engine.managers.images, "ui", Some("buttonBlue"), x, y, w, h, ImageOptions::default());
      list.image_region(region, x, y, w, h, ImageOptions::default());
      list.image_frame(frame_ref, x, y, w, h, ImageOptions::default());
      list.image_target(render_target, x, y, w, h, ImageOptions::default());
      list.rectangle(x, y, w, h, fill, RectangleOptions { stroke, stroke_width, corner_radius, alpha, rotation });
      list.rectangle_rect(rect, fill, RectangleOptions::default());
      list.circle(x, y, radius, fill, CircleOptions::default());
      list.line(from, to, color, thickness, alpha);
      list.polygon(&points, fill, PolygonOptions::default());     // simple, convex or concave
      list.text("SCORE 10", x, y, &FontKey::new("ui"), size, color, TextOptions { align, alpha, rotation });
      list.text_box(paragraph, left, top, width, &ui, size, color, TextBoxOptions { align: TextAlign::Right, ..TextBoxOptions::default() });
      list.hit_region(x, y, w, h, "continue");                    // never drawn
      list.hit_region_rect(rect, "story");                        // by its top-left corner
      list.push_transform(t); list.pop_transform(); list.push_clip(r); list.pop_clip();
      list.set_blend(BlendMode::Alpha | Additive | Multiply);
      list.begin_target(target, Some(Color::TRANSPARENT)); ... list.end_target();
      let snapshot = list.publish();
      engine.submit(10, snapshot);                                // z order; the world is at 0
  ImageOptions { rotation, alpha, fit: DrawImageFit::Contain | Stretch, tint
  }; TextOptions { align: TextAlign::Center (default) | Left | Right, alpha,
  rotation }. image(..) answers false for a key or frame it does not know
  (drawn as nothing, listed in images.missing(), warned once). Hit testing:
  snapshot.hit_test(x, y) -> Option<&DrawHitRegion> (the last region added
  that holds the point wins), snapshot.hit_region(id); the frame's
  engine.frame_output().hit_test(x, y) over every list. A region is cut to
  the clips pushed at the time; regions inside a render target are left out.
  PICTURES: engine.managers.textures (TextureRegistry): register_rgba(name,
  width, height, rgba) -> Result<TextureId> (straight-alpha sRGB RGBA8; the
  same name replaces), get(name), size(id), remove(id),
  create_render_target(w, h) -> RenderTargetId, resize_render_target,
  remove_render_target; MAX_TEXTURE_DIMENSION 8192. host.load_image(..)
  registers a decoded PNG / JPEG. engine.managers.images (DrawImageLibrary)
  names pictures by asset key and frame name: add_image(key, frame,
  ImageRegion::new(texture, source_rect)), add_atlas(key, frames), get,
  contains, preload(key, frames) -> missing, remove_key. XML TEXTURE
  ATLASES (the Kenney form, <TextureAtlas><SubTexture name x y width height/>):
  tilesheet::atlas::TextureAtlas::from_bytes(&xml)?, then
  atlas.add_to_library(&mut engine.managers.images, "ui", texture, size)
  (frames by their names) or atlas.add_to_registry(&mut
  engine.managers.tilesheets, "ui", texture, size) (one region per
  sub-texture), or atlas.image_regions(texture).
  TEXT, from font BYTES only: host.fonts().add_font("ui", ttf_bytes)? - no
  system font, no fallback font. Text commands name the key
  (FontKey::new("ui")). A missing glyph draws the font's .notdef and is
  warned once per (font, character); text drawn before its font is added
  draws nothing and is warned once - ADD FONTS BEFORE DRAWING TEXT. Glyphs
  are rasterised at their size on the device (capped; larger sizes are scaled
  up) into one glyph atlas; a frame whose text overflows the atlas is laid
  out again smaller (at worst a frame without its text, warned once). The
  engine has no font code of its own: the text facility is the WebGpu
  package's (shaping included).
  WRAPPED, ALIGNED TEXT: list.text_box(text, left, top, width, &font, size,
  color, TextBoxOptions { align, alpha, rotation, break_anywhere, max_lines,
  max_height, shrink_to_fit }) draws a PARAGRAPH whose box has its TOP-LEFT
  corner at (left, top) (not the middle-of-line point of text()) and is
  `width` wide: lines break at \n and wrap after spaces, measured in the
  real font; each line is set TextAlign::Left (the default for a box) |
  Center | Right in the box; max_lines / max_height cut the rest;
  shrink_to_fit: Some(min_size) makes the text as large as it can be (up to
  `size`, by 1/64 px, never below min_size) so that ALL of it fits. text()
  is unchanged: one line, no width. To know the result before drawing (lines,
  height, bounds for a hit region), lay the same box out yourself - it is the
  same function the renderer calls, cached:
      use codebrix_gameengine::draw::text::TextLayout;
      let laid = host.fonts().layout_box(&ui, size, text, width, &options);
      laid.lines (text_start, text_end, x, baseline from the box's top, width,
      broken_inside_word), laid.size (after shrinking), laid.height,
      laid.content_width, laid.fits, laid.truncated, laid.text_end (where the
      cut is), laid.missing (characters the font lacks);
      laid.bounds(left, top) / line_bounds(i, left, top) / ink_bounds(left, top)
      -> RectangleF; list.hit_region_rect(laid.bounds(left, top), "story").
  In the browser the box is the WebGpu package's paragraph layout
  (codebrix_webgpu::text::layout_paragraph / fit_paragraph, drawn through
  GlyphAtlas::paragraph_quads); a TextLayout of your own gets the trait's
  default (draw::text::layout_box_by_lines: the same rules over measure and
  layout, a character standing for a cluster). LIMITS: breaks at spaces only
  (break_anywhere: true for Chinese, Japanese, Thai and other scripts
  written without spaces), no hyphenation, no full justification, mixed-
  direction text on one line is not reordered, a word wider than the box is
  broken inside itself (then fits is false), no fallback font.
  THE RENDERER CONTRACT, in brief (in full in the draw module's documentation,
  "THE RENDERER CONTRACT"; the browser module implements it over the
  SpriteBatch): per frame the texture uploads and removals are taken, the
  canvas is cleared to clear_color, the submitted lists are drawn in z order
  (equal z in submission order); EVERY LIST STARTS FRESH (identity, no clip,
  Alpha blend); colours are sRGB with straight alpha; Additive is dst +
  src*a; Multiply is dst * src and its alpha does not fade it; between
  begin_target and end_target coordinates are the TARGET's pixels with empty
  transform and clip stacks; a target holds premultiplied colour, persists
  across frames, and is drawn with the premultiplied form of the list's
  blend; rectangle outlines lie inside the edge, circle outlines centred on
  the radius. A game draws nothing on the GPU itself unless it adds a layer
  of its own (under / over) or adopts a texture it drew
  (browser::adopt_render_target(engine, gpu_texture) -> RenderTargetId:
  Rgba8UnormSrgb with texture binding use; never begin_target into it).

  SCENES, LAYERS, TILES (module scene), as the .NET scene graph Scene ->
  SceneLayer (a tile grid) -> SceneLayerTile. engine.managers.scenes
  (SceneManager): create_scene() -> SceneId (the first becomes ACTIVE - the
  one drawn through the views), set_active_scene(Some(id)), scene(id) /
  scene_mut, remove_scene, insert_scene_at; layer(id) / layer_mut(id) find a
  layer in ANY scene (layer ids are unique in the program).
  Scene::add_layer(columns, rows, tile_width, tile_height, z_order, parallax,
  coordinate_system) -> LayerId (the .NET AddLayer); try_add_layer(columns,
  rows, LayerOptions) refuses more than MAX_LAYER_CELLS (2048 x 2048);
  add_pixel_layer(w, h, z_order, parallax); layers_by_z(), layer_named,
  move_layer, remove_layer, insert_layer, value_bag_mut().
  SceneLayer: tile(c, r) / tile_mut(c, r) (bounds-checked, never wraps),
  tile_at(Point), set_tile, tiles() / tiles_mut(), fill, clear_tiles,
  resize, set_tile_size, set_z_order, set_parallax, set_visible,
  set_coordinate_system, set_wrap_horizontally / set_wrap_vertically,
  set_origin_px, set_show_grid_lines, set_show_collision_boxes (debug
  drawing), set_default_tile_collision_profile ("World"), set_fog_color,
  grid_to_world_px / world_px_to_grid / world_px_to_cell /
  cell_at_world_px / cell_bounds_world_px / cell_center_world_px /
  cell_footprint_world_px / layer_bounds_world_px, adjacent_tile(cell,
  CardinalDirection), visible_cells, resolve_wrapped_tile.
  SceneLayerTile { frame: Option<FrameRef>, visible, collisions_enabled
  (true), collision_type (TileCollisionType::None), collision_type_by_frame,
  collision_adjust, collision_adjust_by_frame, collision_profile_name,
  animator, rotation, tint, alpha, fog }.
  THE SEVEN COORDINATE SYSTEMS (scene::CoordinateSystemType, the .NET numbers):
  Orthogonal 0, IsometricRhombic 1 (diamond map), IsometricAxial 2 (columns
  right, rows down-right by half a tile), HexAxialFlatTop 3 (odd columns half
  a tile lower), HexAxialPointedTop 4 (odd rows half a tile right),
  ObliqueRight 5, ObliqueLeft 6 (sheared lattices). Every conversion is exact
  and grid_to_world_px / world_px_to_grid are exact inverses; the free
  functions are in scene::coordinates. Wrapping and parallax are per layer;
  every frame is drawn whole (no dirty regions).

  VIEWS AND CAMERAS (module view). engine.managers.views (ViewManager) starts
  with ONE FULL VIEW laid out on the render size (first_view()). A View pairs
  a Viewport (a screen rectangle in playfield pixels and a zoom, more than 1
  magnifies; limits 0.1 .. 8) with a Camera (the world point at the view's
  top-left). configure_single_full_view(zoom, z_order),
  configure_vertical_split(left_zoom, right_zoom) -> (ViewId, ViewId),
  add_view(target_rect_px, zoom, z_order, world_bounds_px) (a minimap; kept
  as placed), remove_view, clear_views, views_by_z, view_at_screen_px,
  limit_cameras_to_world_bounds, take_events(). View: camera() /
  camera_mut(), viewport_mut(), screen_px_to_world_px(layer, p) /
  world_px_to_screen_px / screen_px_to_grid / screen_px_to_tile_cell /
  world_rect_to_screen_rect / screen_rect_to_world_rect,
  zoom_around_screen_point(layer, p, zoom, seconds), set_zoom_limits.
  Viewport: zoom(), snap_zoom, zoom_to(zoom, lerp_per_second),
  zoom_to_over_duration(zoom, seconds). Camera: center_on(world),
  center_on_grid(layer, grid), snap_to, pan_by, pan_to(position, speed),
  pan_to_over_duration, follow_centered(FollowTarget::Sprite(id) |
  Point(world), lerp_per_second, hard) (and _x / _y), set_follow_point,
  clear_follow, set_dead_zone_px, set_world_bounds_px. Picking ignores display
  effects. The engine lays the full and split views out again when the
  render size changes.

  TILESHEETS AND .gts (module tilesheet). engine.managers.tilesheets
  (TilesheetRegistry; it resolves every FrameRef): add(name, texture,
  image_size) -> TilesheetId; get / get_mut / try_get(name) / get_by_name;
  Tilesheet::default_region_mut() (tile_size, ..), add_region(name, area,
  tile_size, RegionOptions { tile_padding, region_margin, collision_adjust,
  collision_type, .. }), region(name), frame(x, y) -> FrameRef (default
  region), frame_in(region, x, y), per-frame collision overrides on the
  region (set_frame_collision_adjust / set_frame_collision_type, ..).
  THE .gts TILESHEET DEFINITION, the .NET JSON shape, read AND written:
  tilesheet::gts::TilesheetDefinitionSerializer::from_bytes(bytes) /
  from_json(text) / to_json(&def), TilesheetDefinitionValidator::validate(
  &def, Some(w), Some(h)) -> problems, then
  tilesheets.load_from_definition(&def, texture, image_size) and
  to_definition(id). A mask colour is applied when the texture is made
  (load_image's mask). Textures stay straight alpha whatever the
  definition's PremultiplyAlpha says.

  SPRITES, ANIMATION, MOVEMENT (modules sprite, animation, movement).
  engine.managers.sprites (SpriteManager): create_sprite(layer, frame,
  Some("name"), collision_profile: Option<&str>) -> Result<SpriteId> (the
  "Actor" profile by default; sized to the layer's tile size),
  clone_sprite, sprite_by_name, get / get_mut, remove (immediate),
  move_to_layer, sprites_on_layer, sprites_at_world_point,
  sprites_in_world_rect, sprites_at_screen_px, visual_bounds_world,
  take_events() (SpriteEventKind::ResizeComplete, Movement(..),
  Animator(..)). A sprite's POSITION is in GRID CELLS of its layer
  (set_position(grid)), standing on the bottom-centre of its cell by default
  (horiz_align, vert_align, nudge_x / nudge_y); render size, nudges and
  collision boxes are pixels. Sprite pub fields: visible, z_order, alpha,
  tint, movement, animator, value_bag, ..; set_frame, set_render_size,
  set_rotation (degrees, drawing only), set_collision_type,
  set_collision_profile, set_collision_adjust, resize_to(size, seconds),
  scale_by, pulse_to / pulse_by / stop_pulse, start_jiggle(JiggleOptions) /
  jiggle_once / stop_jiggle. A SPRITE COLLIDES ONLY ONCE IT HAS A COLLISION
  TYPE (the default is TileCollisionType::None).
  Animation: FrameSequence::from_frames([..], CycleType::Simple | Repeating |
  PingPong) (add_frame_with_duration for per-frame times),
  Cycle::new(sequence, throttle_seconds, key), Animator::with_cycle(cycle)
  then start_animation(); stop_animation, set_frame_index, ...; a shared
  CycleLibrary and the tile animators in engine.managers.animations
  (create_animator(animator, Some(tile_ref))).
  Movement: sprite.movement (MovementController; units are the mover's GRID
  cells; seconds): move_to(target, seconds, EasingKind::..) / move_by /
  move_by_speed / move_toward -> Result<MoveId>, set_velocity,
  set_acceleration, set_max_speed, set_linear_damping, follow_point_soft /
  _hard, follow_sprite_soft / _hard, unfollow, cancel_script,
  stop_all_movement; completion as events (MovementEvent::ScriptStarted |
  ScriptCompleted | ScriptCancelled, in the sprite's events). Each step one
  kind wins: follow, else the scripted move, else velocity and
  acceleration. EasingKind (movement::easing): Linear, the Quad / Cubic /
  Quart / Quint in, out and in-out forms, SmoothStep, SmootherStep.

  COLLISIONS (module collision), automatic once per fixed step, per layer,
  after movement. engine.managers.collisions (CollisionManager): one group and
  profile registry for the engine (profiles World, Actor, Projectile,
  Sensor; groups WorldStatic, Actors, Projectiles, Triggers - the .NET
  names), one ColliderRegistry per layer (layer(id), layer_mut(id)), the
  active scene's tiles synced as static colliders, sprites as dynamic ones,
  colliders of the game's own (ColliderOwner::Custom(u64)). A movable SOLID
  collider overlapping another solid one is pushed back out of the side it
  came in by and its velocity on that axis is cancelled (it slides); a mover
  faster than half its size per step is swept in sub-steps; a non-solid
  overlap (TileCollisionType::Trigger: a sensor) is reported and nothing
  moves. THE CONTACTS ARE A QUEUE: take_contacts() -> Vec<CollisionContact {
  layer, first, second (ColliderOwner::Sprite | Tile(TileRef { layer,
  column, row }) | Custom), first_collider, second_collider, kind:
  ContactKind::Solid | Trigger, push }>; drain it every step (bounded:
  set_max_pending_contacts). Queries: query_aabb(layer, &aabb, layer_mask,
  collides_with_mask, ignore). A move longer than teleport_distance_px (512)
  is a TELEPORT (resolved where it lands); a sprite placed somewhere new ON
  PURPOSE closer than that (a respawn, a door, a restored save) needs
  collisions.forget_motion(ColliderOwner::Sprite(id)) after placing it, or it
  is stopped at the first wall on the way.

  PARTICLES (module particles), CPU particles drawn through draw lists (the
  Graphics package's GPU ParticleSystem stays available to a game directly).
  engine.managers.particles.create_surface(ParticleSurfaceMode::Layer(layer)
  | View(view) | Free, bounds, name, max_particles) -> ParticleSurfaceId;
  surface_mut(id).add_emitter(ParticleEmitter { position, emit_rate,
  life_range, velocity_range_x / _y, speed_range + angle_range_degrees,
  size_range, gravity_x / _y, color, end_color, alpha_start / alpha_end,
  blend_mode, particle_sprite, .. ParticleEmitter::default() });
  burst(surface, &mut emitter, count) for a one-off burst; draw_surface(id,
  transform, list) for a Free surface. A particle's size is its DIAMETER. Each
  surface has its own SeededRandom (particles::SeededRandom, settable state):
  a seeded surface replays exactly. Particles freeze with a pause.

  LIGHTING (module lighting): lights ADD glow, darkness overlays take light
  away and are punched through by reveal sources. lighting.add_radial_light(
  color, layer, center_world_px, radius_world_px, name) -> LightId
  (light_mut(id): intensity, falloff ratios, flicker_enabled, ..);
  add_light_layer(layer, name) + add_torch_light(..);
  add_view_darkness(view, projection_layer, name) (fog of war, player
  vision) or add_layer_darkness(layer, world_bounds, name) (a dark room) ->
  DarknessOverlayId; add_reveal_source(overlay, center, radius, name), or
  track_light(overlay, light, TrackOptions) / track_light_layer (the hole
  moves with the glow). Overlays are composited through render
  targets with the Multiply blend.

  DISPLAY EFFECTS (module effects): engine.managers.effects.run(
  EffectTarget::View(view) | Layer(layer), DisplayEffect::fade_in(seconds))
  -> Result<EffectId>; fade_out, slide_in / slide_out(EffectDirection::..,
  seconds), fill / erase(direction, seconds), zoom_in / zoom_out(zoom,
  seconds) and earthquake(seconds) / earthquake_with(..) (VIEWS only), most
  with a `_with` easing form; cancel(id) and cancel_all() restore,
  reset_target(target); take_events() for completion. One effect per target
  per channel (a second replaces the first, carrying on from its value);
  what a finished effect leaves stays (a faded-out view stays transparent).
  Effects change presentation only, never the world, and freeze with a
  pause.

  COMPONENTS (module components): SplashOverlay::new(view,
  SplashImage::Region | Frame | Target, SplashOptions { fade_in_seconds 0.45,
  hold_seconds 3, fade_out_seconds 0.45, wait_for_hold_work, background, name
  }) and components.add_splash / try_create_splash; HealthBar::new(layer,
  HealthBarAnchor::Sprite(id) | Point(world) | Provider(..), max_value, size,
  offset) and add_health_bar, health_bar_mut(id).set_value(v). Events:
  ComponentEvent::SplashHolding (load content behind it), SplashCompleted,
  HealthBarRemoved.

  TIMERS (module timers): engine.managers.timers.add(Some("tick"),
  TimerType::PreCycle | PostCycle, TimerCycles::Once | Repeating,
  length_seconds) -> Result<TimerId>; take_ticks() -> Vec<TimerTick { id,
  name, timer_type, missed }> (drain it); set_paused(id, bool), remove,
  remove_named, find, timer_mut. Repeats keep their schedule; after a stall
  a timer ticks once and counts the missed ones. Engine timers stop with a
  pause.

  AUDIO (modules audio and music, over the browser's AudioBridge). The host
  makes (or takes) the page's ONE AudioEngine and hands ONE sound output to
  both the sound facade and the music director. The engine never loads or
  fetches a sound: the page does.
  - SOUND EFFECTS: load the bytes into the audio engine under a name
    (host.audio()?.engine().load_sound("coin", &bytes,
    Default::default()).await), then engine.managers.audio.register_sound(key,
    name) (or register_sound_with(key, SoundEffect::new(name).on_bus(..)
    .with_volume(..).with_max_copies(..))), and play:
    audio.try_play_sfx(key, volume, pan, priority) -> bool, or
    play_sfx(key, &SfxPlayOptions { .. }) -> Option<SoundInstanceId>;
    stop_sfx(id, fade), stop_all_sfx(). THE VOICE POOL: at most max_voices
    (32) effects at once and max_copies of one key; when full, cull_policy
    decides (CullPolicy::CullOldest, the default as .NET; CullLowestPriority
    - priority is the engine's own: the audio engine has none; RejectNew
    drops the new play).
  - BUSES: Bus::Master | Music | Effects | Custom(name) as the audio
    engine's groups: set_bus_volume(&Bus::Music, v) (the player's sliders),
    fade_bus, set_bus_muted, mixer() / set_mixer(AudioMixer).
  - THE MUSIC DIRECTOR: engine.managers.music (MusicManager), everything in
    the music group:
        music.play(MusicTrack::stream("title", "title-stream").with_looping(true), 1.0, MusicTransitionQuantize::Immediate)?;
        music.crossfade_to(track, 2.0, MusicTransitionQuantize::Bar)?;   // on the track's timeline
        music.stop(1.0, MusicTransitionQuantize::Immediate);
        let duck = music.push_duck(0.3, 0.2, 0.5);   // depth, attack, release: YOU release it
        music.release_duck(duck);
        music.duck(0.5, 0.1, 1.0, 0.4);              // timed: attack, hold, release
        music.play_stinger("fanfare", 1.0, true);     // a LOADED sound's name, ducking the music
        music.pause(); music.resume(); music.seek(70.0); music.position();
    MusicTrack::stream(key, stream_name) / sound(key, sound_name),
    with_timeline(MusicTimeline::new(bpm, beats_per_bar)?.with_marker(..)),
    with_volume, with_duration; quantised transitions (Immediate, Beat, Bar)
    land on the boundary at its exact output time; jump_to_marker(name);
    stems (MusicStemSet::new(key, &[(stem, stream), ..]) started on one
    timeline time; fade_stem_to(stem, volume, seconds)); playlists
    (play_playlist(MusicPlaylist::with_tracks([..]).with_repeat(..),
    crossfade), next, previous); take_events(). A music pause HOLDS the
    stream where it is (nothing fetched) and resume() goes on from the same
    sample. Ducks are counted and the deepest wins; clear_ducks() releases
    every one.
  - STREAMS AND THE STREAM HELPER. A streamed track is registered with the
    host's bridge under the name the music director plays, with the game's
    two GENERATED-CLIENT closures (the engine never fetches):
        audio.register_stream("title-stream", StreamSource::new(
            StreamFile::Seekable { size },                 // the file source's list gives the size
            move |range| async move { /* generated `range`: an INCLUSIVE range -> RangeReply */ },
            move |offset| async move { /* generated `stream` / `stream_from` -> StreamDownload { etag, next_chunk } */ }));
    The engine's StreamByteRange is INCLUSIVE (FromTo { start, end }); a file
    source's client range is Span { start, length: end - start + 1 } (the
    sample GameEngineDemo's frontend/src/files.rs is a complete one). The
    helper (browser::run_stream_requests) answers exactly what the audio
    engine asks: a seekable file is read in bounded parts as it plays. A
    stream whose server keeps failing is not opened again at once (1 s, 2 s,
    4 s ... at most 30 s). A ranged answer without the size takes the
    registered size; a whole-file answer to a range is cut to the range.
  - The bridge honours volume, pan, group, loop, offset, fade-in (a stream's
    from its first HEARD sound), scheduled starts, stops with fades, volume
    ramps, groups, master, positions and pause / resume of one stream or one
    copy. An engine pause does not silence sound: duck or pause the music
    (as the example does), or pause the audio engine.

  ASSETS AND THE LOADER (module assets). AssetLoader: enqueue(key,
  AssetKind::Image | Font | Audio | TiledMap | ..) (enqueue_sized with an
  expected size), then in the page:
      let loader = Rc::new(RefCell::new(loader));
      let fetch = asset_fetch(|request| async move { generated_bytes(&request.key).await });
      let done = load_assets(loader.clone(), fetch, |p: LoadProgress| { /* loading screen */ }).await;
      let png = loader.borrow_mut().take_bytes("tiles.png");
  LoadProgress { done, failed, total, fraction, bytes_received,
  bytes_expected }; at most max_in_flight (6) at once; retry(key),
  has_failures(), take_events(). engine.managers.assets (AssetManager) is the
  seam for an AssetProvider of the game's own (or a later add-on;
  MemoryAssetProvider is the simple one); BrowserImageDecoder decodes PNG /
  JPEG.

  TILED MAPS (module tiled). TiledMap::from_bytes(&tmx, &mut |source: &str|
  Ok(tsx_bytes))? (external tile sets asked for through the closure), then
  map.import_into_managers("map", &mut engine.managers, scene, &mut |tileset|
  Ok((texture, texture_size)), &TiledMapImportOptions::default())? ->
  TiledMapImport { layers, layer_names, tilesheets, object_groups (DATA:
  nothing is spawned - the game reads its spawn points), image_layers,
  map_size_px, tile_size, coordinate_system, animated_tiles (shown on their
  first frame; the game attaches animators), mirrored_cells, warnings }.
  Read: every orientation with its stagger, finite and infinite maps,
  embedded and external tile sets, CSV / base64 / XML data with flips - base64
  uncompressed or COMPRESSED with zlib, gzip or zstd (every Tiled "Tile Layer
  Format"; pure Rust, the same on the host and in the browser) - object
  layers, image layers, groups (flattened), properties; the `collision`
  property gives the cells' collision types. COMPRESSED DATA IS BOUNDED BY
  THE LAYER: a layer of n cells must decompress to exactly 4 * n bytes; the
  output is streamed with a hard cap at that size (a small stream that would
  expand to more is refused as soon as it passes it), a zstd frame whose
  declared size differs, or whose window is larger than both the layer and
  tiled::MAX_ZSTD_WINDOW_ALLOWANCE, is refused from its header, and a corrupt
  or cut-short stream, a failed checksum (zlib Adler-32, gzip CRC-32, the
  zstd frame checksum when present) or bytes after the stream are
  EngineError::Format. tiled::decompress_layer_data(LayerCompression::Zlib,
  &bytes, expected_len) is the same reader on its own. REFUSED, with
  EngineError::Unsupported naming the feature: a compression other than
  zlib, gzip or zstd, staggered maps staggered along x, infinite maps other
  than orthogonal ones, hexagonal maps whose hexagon side is not half the
  tile, a tile layer using an image-collection tile set. Sizes beyond
  tiled::MAX_MAP_CELLS are refused.

  PIXEL FRAMES (module pixel_frame; the .NET "mode B"): the game renders
  whole frames itself at a fixed tic rate. PixelFramePresenter::configure(..)
  then present_frame(&bytes) per tic (RGBA8888, BGRA8888 or Indexed8 with a
  palette; top-down or bottom-up; latest frame wins); FixedRateGameLoop::new(
  tics_per_second)?.advance(frame.delta) gives the tics to run this frame; in
  the page, browser_support::pixel_frames::PixelFrameHost::update(&mut
  presenter, &mut engine.managers.textures) once per frame and draw(
  engine.render_size()) -> a snapshot to submit in on_render. Set the render
  resolution to the frame size.

  PAGE SERVICES, LOGGING, VALUE BAGS, PLUGINS.
  - Page services are engine requests (fullscreen, pointer lock, cursor,
    wake lock, links: above), carried out by the host.
  - LOGGING (module logging): LogLevel (Trace, Debug, Information, Warning,
    Error, None); logging::log(level, msg), warn(msg), warn_once(key, msg);
    with_logger(|l| l.set_level(..)); the host sends it to the console. Look
    at the console while developing: missing images, fonts and glyphs are
    warned there once.
  - VALUE BAGS (module value_bag): TypedValueBag with typed keys,
    ValueKey::<T>::new("best"): set(&key, v), get(&key, default),
    try_get, remove, contains, keys(), clone_bag(), merge_from. The engine's
    own is engine.managers.values; every sprite, scene and layer has one.
  - PLUGINS (module plugins): impl EnginePlugin { fn name(&self) -> &str; and
    any of on_initialize, on_pre_cycle, on_pre_frame_render,
    on_post_frame_render, on_post_cycle, on_shutdown - each with &mut
    Managers }; engine.managers.plugins.register(Box::new(plugin))?;
    get_as::<T>(name).

  SAVING A GAME. THE ENGINE STORES NOTHING AND HAS NO SAVE OR LOAD - no
  settings, no scores, no saved games, no serialise-engine-state helper. That
  is the game's own, and nothing stands in its way: EVERY piece of engine
  state is readable AND settable through the public API (pub fields, or a
  getter with a set_* / insert_*_at / restore_* beside it). A game saves the
  state IT needs into plain data of its own, and restores it into a world
  built again the same way (assets are never part of a save: load them as at
  first). The pattern:
    1. build the world with the same calls in the same order (so the ids come
       out the same), or put saved ids back (Scene::insert_layer with
       SceneLayer::set_id, sprites.insert_at, views.insert_view_at,
       timers.insert_at, lighting.insert_light_at,
       particles.insert_surface_at, components.insert_at,
       animations.insert_at - and Handle::from_parts);
    2. read: sprite.position(), movement.velocity() / acceleration() /
       script() / follow(), animator frame_index() / elapsed_in_frame(),
       layer tiles(), camera position_px(), viewport zoom(), timers, value
       bags, the music's now_playing() / position() / ducks() / playlist();
    3. restore through the setters, call collisions.forget_motion(..) for
       every sprite you placed, and for music play(..) then seek(..) (and
       set_clock, restore_duck for a running duck).
  A worked example is in COMPLETE EXAMPLES (CoinRun::save / restore: JSON
  made with the engine's own json module). Where it usually lives: SETTINGS
  AND HIGH SCORES in the browser's local storage (web-sys's Storage, feature
  "Storage": window.local_storage(); EVERY ACCESS GUARDED - a private window
  or blocked site data refuses it and the game must run without it), a SAVED
  GAME there too or through a backend API of the application's own (a
  generated client call that posts the text). The sample BrixInvaders keeps
  its settings and high scores in local storage; GameEngineDemo's Save page
  saves a running world and restores it into a fresh engine with the public
  API only.

  COMING FROM THE .NET ENGINE. What a developer of the CodeBrix.Platform game
  engine must know:
  - NAMES ARE KEPT, in Rust casing: types as .NET (InputActionMap,
    SceneLayer, MusicManager, CoordinateSystemType for .NET's
    CoordinateSystemTypes), members as snake_case of the .NET names in the
    same argument order (WasPressed -> was_pressed, ScreenPxToWorldPx ->
    screen_px_to_world_px, AddLayer -> add_layer). Several defaulted
    arguments become one options struct with Default holding the .NET
    defaults (TapOptions, RectangleOptions, TextOptions, ..); an overload gets
    a second name (image / image_region / image_frame / image_target). Things
    the .NET engine does not have say "Not in .NET" in their doc comments.
  - EVENTS ARE QUEUES, NOT CALLBACKS: take_events(), take_contacts(),
    take_ticks(), per-frame lists - drained by the game, every step or frame
    (a queue is bounded at engine::MAX_PENDING_EVENTS, the oldest dropped).
    IDisposable is Drop; objects are named by typed handles (SpriteId,
    LayerId, ..), not references. A DuckHandle is released by hand.
  - THE FIXED STEP IS ON BY DEFAULT (60 per second; the .NET engine's default
    is off). One main thread, no dispatcher, no locks.
  - INPUT FLOWS WHILE PAUSED (the .NET input pollers stop): a pause menu runs
    on engine input in on_paused_frame. The music director and the sound
    facade keep updating while paused.
  - THE START ACTION is new: sound and gamepads begin at the first click, tap
    or key (a browser rule).
  - THE WHEEL'S SIGN: MouseEventKind::Wheel carries the BROWSER's sign
    (positive y = scrolled towards the player); a game ported from the .NET
    samples, which zoom in on a positive ScrollDelta, negates y.
  - OWN SEEDED GENERATORS: particle surfaces (SeededRandom), playlists'
    shuffle and the CardsAndDice package have their own generators; the same
    seed does NOT give the .NET sequence. Share decided outcomes as data, not
    seeds.
  - KEYS ARE PHYSICAL POSITIONS (W3C codes); the profile format reads and
    writes the .NET VirtualKey names.
  - Collision state is one per engine (.NET keeps one per scene); contacts are
    public; sprite removal is immediate; a cloned sprite gets no name.
  - NOT CONFIRMED AGAINST THE .NET ENGINE (written from its documents and its
    samples' use, never from its source): the default values of particle
    emitters and surfaces, lights, darkness and health bars (set the fields
    you need); the shear of the two oblique coordinate systems (check before
    sharing oblique maps); the .gts JSON against real files (none ships with
    the .NET samples); that the .NET gamepad button constants' string values
    equal their names (the profile format relies on it); the .NET defaults of
    the stick thresholds (the web engine's equal the numbers the BrixInvaders
    sample hands its map).

  BROWSERS. What has been RUN: Google Chrome on Linux (a laptop), headless
  with real WebGPU over Vulkan, driven with real input by the samples'
  self-tests (GameEngineDemo, BrixInvaders, CardsAndDiceDemo): the start
  action inside the click, keys, mouse, wheel, touch and gestures, on-screen
  controls, pixels read off the canvas for every blend and render target,
  text, the audio bridge, streams, the music director and its pause, page
  visibility, fullscreen from a key and its refusal without an activation,
  links, the wake lock, Tiled import, pixel frames. NOT run: any other
  browser or system; a real game controller and real rumble (gamepads are
  checked through a simulated source at the engine's seam; rumble in Chrome
  and Edge with default settings is believed, not proven); pointer lock
  (headless Chrome never locks); a lost GPU device on real hardware. A
  browser without WebGPU gets the WebGpu package's "WebGPU is not available"
  message instead of the game. How anything looks or sounds is for a person
  to judge.


NOTICES FOR A BUILT SITE
========================
The crates this package brings are compiled into the application's
WebAssembly file, so their notices belong with the site, beside the
platform's and those of the packages the engine builds on (their own notices
cover their own crates). The package hands them to the build program:

    string notices = GameEngineCrates.ReadNotices();

Serve them with the site, typically in the one THIRD-PARTY-NOTICES.txt beside
the built site (see NOTICES FOR A BUILT SITE in the platform's AGENT-README):

    frontend.WriteBuiltFile("backend/MyGame.Api", "THIRD-PARTY-NOTICES.txt",
        string.Join("\n\n\n",
            File.ReadAllText("THIRD-PARTY-NOTICES.txt"),   // the application's own
            PlatformCrates.ReadNotices(),
            WebGpuCrates.ReadNotices(),
            GraphicsCrates.ReadNotices(),
            AudioCrates.ReadNotices(),
            GameEngineCrates.ReadNotices()),
        FrontendConfiguration.Release);

Fonts and art a game ships are the game's to credit. The engine ships no
font: the fonts are the game's own choice (any font whose licence lets the
game ship it), and the game carries each font file with its licence file
beside it and names it in its own notices.


CORE API REFERENCE
==================
public static class GameEngineCrates      (namespace CodeBrix.WebPlatform.GameEngine)
------------------------------------------------------------------------------
    public static void Register()
        Registers the Graphics bundle (and through it the WebGpu bundle), the
        Audio bundle, then this package's (CrateBundles.Register) as the
        bundle named BundleName. Call it in the build program before the
        frontend is materialized; calling it again changes nothing. The
        archive is opened from GetArchivePath() when the build needs it; a
        missing archive then gives a FileNotFoundException that says what to
        do. Throws InvalidOperationException when another package, or another
        version of this package, has already registered a bundle of the same
        name.
    public static string ReadNotices(string applicationBaseDirectory = null)
        The generated third-party notices of the crates (UTF-8, line feeds).
        Throws FileNotFoundException, with what to do, when they are not
        beside the build program.
    public static string GetDirectory(string applicationBaseDirectory = null)
    public static string GetArchivePath(string applicationBaseDirectory = null)
    public static string GetNoticesPath(string applicationBaseDirectory = null)
        <base folder>/gameengine-crates, .../gameengine-crates.zip and
        .../THIRD-PARTY-NOTICES-GameEngineCrates.txt; a null base folder means
        AppContext.BaseDirectory (the build program's folder).
    public const string BundleName       "gameengine"
    public const string PackageId        "CodeBrix.WebPlatform.GameEngine.ApacheLicenseForever"
    public const string AssemblyName     "CodeBrix.WebPlatform.GameEngine" (also the root namespace)
    public const string CrateName        "codebrix-gameengine"
    public const string FolderName       "gameengine-crates"
    public const string ArchiveFileName  "gameengine-crates.zip"
    public const string NoticesFileName  "THIRD-PARTY-NOTICES-GameEngineCrates.txt"
    public static string PackageVersion { get; }
        The package version, read from the assembly: the date-stamp version
        1.<years>.<day of year>.<minute of day> in NuGet's form. The
        registered bundle names this version.

THE RUST CRATE codebrix_gameengine (the crate's doc comments are the full
reference: `cargo doc` in a materialized frontend, with --target
wasm32-unknown-unknown to include the browser module). The main items:
  (root)       Engine, EngineConfiguration, Game, EngineError, FixedUpdateStep,
               FrameTime, Color, Point, Rectangle, RectangleF, Size, SizeF,
               Transform2D, Vector2
  engine       Engine (new, managers, input, config / set_config, run_frame,
               handle_input -> InputOutcome, take_platform_requests,
               frame_output, submit, set_canvas_size, render_size,
               presentation, state, is_waiting_for_start, start_now, stop,
               start, pause, resume, is_paused, pause_reasons, take_events,
               time, set_time, frame, frames_per_second, rumble,
               request_fullscreen, request_pointer_lock, set_cursor_hidden,
               set_wake_lock, open_link, release_held_input,
               deliver_notices_now, set_gamepad_source), Game, NoGame,
               EngineState, StartAction, StartGateOptions, PauseReasons,
               EngineEvent, PlatformRequest, PageRequest, Managers (scenes,
               views, tilesheets, sprites, animations, collisions, particles,
               lighting, effects, components, audio, music, timers, values,
               plugins, assets, images, textures), CycleContext,
               MAX_PENDING_EVENTS, VIRTUAL_CONTROLS_Z_ORDER
  config       EngineConfiguration
  time         FrameTime, FixedUpdateStep, FixedStepClock, StepPlan
  presentation RenderResolution, RenderScalingFilter, Presentation,
               PresentationTransform
  input        Input (keyboard, mouse, touch, gestures, gamepads,
               virtual_controls; now, last_device_used, release_all),
               InputEvent, Modifiers, PointerKind, InputDeviceKind; keyboard
               (KeyCode, KeyboardState, KeyEvent, KeyAction), mouse
               (MouseButton, MouseState, MouseEvent, MouseEventKind), touch
               (TouchState, TouchPoint, TouchPhase), gestures, gamepad
               (GamepadButton, GamepadButtons, GamepadStick,
               GamepadStickState, StickDirection, GamepadState, Gamepads,
               GamepadEvent, GamepadSource, SimulatedGamepadSource,
               RumbleEffect, RumbleOutcome, MAX_GAMEPADS),
               gamepad_mapping (GamepadLayout, RawGamepadSnapshot,
               RawGamepadInfo), virtual_controls, actions (InputBinding,
               InputBindingProfile, InputRepeat, InputActionMap),
               profile_format, latch
  draw         DrawList, DrawListSnapshot, DrawCommand, DrawHitRegion,
               ImageOptions, RectangleOptions, CircleOptions, PolygonOptions,
               TextOptions, TextAlign, TextBoxOptions, TextBoxCommand,
               BlendMode, DrawImageFit,
               DrawImageLibrary, ImageRegion, TextureRegistry, FrameOutput,
               FrameResolver, LayerDrawContributor, MAX_TEXTURE_DIMENSION;
               draw::text (TextLayout incl. layout_box, TextMetrics,
               GlyphQuad, place_text, TextBoxLayout, TextBoxLine,
               place_text_box, layout_box_by_lines)
  scene        SceneManager, Scene, SceneLayer, SceneLayerTile, LayerOptions,
               CoordinateSystemType, CardinalDirection, WrapPeriods,
               coordinates, render, MAX_LAYER_CELLS
  view         ViewManager, View, Viewport, Camera, FollowTarget
  tilesheet    TilesheetRegistry, Tilesheet, TilesheetRegion, RegionOptions,
               Spacing, gts (TilesheetDefinition, TilesheetDefinitionSerializer,
               TilesheetDefinitionValidator), atlas (TextureAtlas)
  sprite       SpriteManager, Sprite, JiggleOptions, LayerGrid
  animation    FrameSequence, CycleType, Cycle, CycleLibrary, Animator,
               AnimationManager
  movement     MovementController, MovementSpace, MovementEvent, easing
               (EasingKind, ease)
  collision    CollisionManager, ColliderRegistry, Collider, ColliderOwner,
               CollisionContact, ContactKind, Aabb, CollisionAdjust,
               TileCollisionType, CollisionProfileRegistry,
               CollisionGroupRegistry, CollisionProfileNames
  particles    ParticleManager, ParticleSurface, ParticleSurfaceMode,
               ParticleEmitter, Particle, SeededRandom
  lighting     LightingManager, RadialLight, LightLayer, DarknessOverlay,
               DarknessMode, RevealSource
  effects      EffectsManager, DisplayEffect, EffectTarget, EffectDirection
  components   ComponentManager, SplashOverlay, SplashOptions, SplashImage,
               HealthBar, HealthBarAnchor, ComponentEvent
  audio        AudioManager, SoundEffect, SfxPlayOptions, CullPolicy, Bus,
               AudioMixer, SharedSoundOutput, RecordingSoundOutput (a test
               double), output (SoundOutput), stream (StreamFile,
               StreamByteRange, RangeReply)
  music        MusicManager, MusicTrack, MusicStemSet, MusicTimeline,
               MusicTransitionQuantize, MusicPlaylist, MusicRepeatMode,
               DuckHandle
  timers       TimerManager, Timer, TimerType, TimerCycles, TimerTick
  value_bag    TypedValueBag, ValueKey
  plugins      EnginePlugin, EnginePluginRegistry
  assets       AssetManager, AssetLoader, LoadProgress, AssetKind,
               AssetProvider, MemoryAssetProvider, ImageDecoder, DecodedPixels
  tiled        TiledMap, TiledMapImport, TiledMapImportOptions, MAX_MAP_CELLS
  pixel_frame  PixelFramePresenter, FixedRateGameLoop, PixelFrameLayout
  logging      LogLevel, EngineLogger, LogSink, log, warn, warn_once,
               with_logger
  json, xml    the engine's small JSON reader / writer (JsonValue, parse) and
               XML tree (XmlElement, parse_xml: reads, never writes)
  ids, handle  every typed id (SpriteId, LayerId, FrameRef, TextureId,
               FontKey, ..), Handle
  browser_support  the browser module's decisions, browser-free (render plan,
               key claiming, link rules, pixel_frames::PixelFrameHost, ..)
  browser      (wasm32) GameCanvas, GameHost, GameHostOptions, HostAudio,
               HostStats, EngineLayer, GameRenderer, GameFonts, AudioBridge,
               StreamSource, StreamDownload, run_stream_requests, load_assets,
               asset_fetch, BrowserImageDecoder, BrowserGamepads,
               PageServices, adopt_render_target, re-exports codebrix_webgpu,
               codebrix_webgpu_graphics, codebrix_audio


COMPLETE EXAMPLES
=================
A BUILD PROGRAM that registers the crates, materializes and builds the
frontend:

    using System;
    using System.Threading.Tasks;
    using CodeBrix.WebPlatform.FrontendBuilder;
    using CodeBrix.WebPlatform.GameEngine;

    public static class Program
    {
        public static async Task<int> Main()
        {
            GameEngineCrates.Register();   // before anything is materialized
            var frontend = new PlatformFrontend(new PlatformFrontendOptions
            {
                FrontendDirectory = "frontend",
                BackendAssemblyPath = "backend/MyGame.Api/bin/Release/net10.0/MyGame.Api.dll",
                Output = Console.Out,
            });
            await frontend.MaterializeAsync();
            await frontend.BuildAsync(FrontendConfiguration.Release, "backend/MyGame.Api");
            // ... and the notices, as NOTICES FOR A BUILT SITE shows
            return 0;
        }
    }

A COMPLETE SMALL GAME ("Coin Run": run and jump along a floor, collect coins,
pause with Escape or Start, music and a sound, a save of its own). The game
is browser-free and is tested on the host; the page is wasm32. This code was
compiled (host and wasm32) and its host test run, as written, against the
crate.

    use codebrix_gameengine::collision::{ColliderOwner, ContactKind, TileCollisionType};
    use codebrix_gameengine::draw::{DrawList, RectangleOptions, TextOptions};
    use codebrix_gameengine::engine::{PageRequest, StartAction};
    use codebrix_gameengine::ids::{FontKey, LayerId, SpriteId, TextureId};
    use codebrix_gameengine::input::actions::{InputActionMap, InputBinding, InputBindingProfile};
    use codebrix_gameengine::input::gamepad::{GamepadButton, GamepadStick, StickDirection};
    use codebrix_gameengine::input::keyboard::KeyCode;
    use codebrix_gameengine::json::{self, JsonValue};
    use codebrix_gameengine::math::{Color, Size, Vector2};
    use codebrix_gameengine::music::{DuckHandle, MusicTrack, MusicTransitionQuantize};
    use codebrix_gameengine::presentation::{RenderResolution, RenderScalingFilter};
    use codebrix_gameengine::scene::CoordinateSystemType;
    use codebrix_gameengine::view::FollowTarget;
    use codebrix_gameengine::{Engine, EngineConfiguration, EngineError, FixedUpdateStep, FrameTime, Game};

    pub fn configuration() -> EngineConfiguration {
        let mut config = EngineConfiguration::default();     // 60 Hz fixed step, waits for the start action
        config.render_resolution = RenderResolution::Fixed { width: 320, height: 180 };
        config.scaling_filter = RenderScalingFilter::NearestNeighbor;
        config.start_gate.hit_region = Some("continue".to_string());   // our button (keys count too)
        config
    }

    fn controls() -> InputBindingProfile {
        InputBindingProfile::new("Classic")
            .bind("Left", [InputBinding::key(KeyCode::ArrowLeft), InputBinding::key(KeyCode::KeyA), InputBinding::dpad(StickDirection::LEFT)])
            .bind("Right", [InputBinding::key(KeyCode::ArrowRight), InputBinding::key(KeyCode::KeyD), InputBinding::dpad(StickDirection::RIGHT)])
            .bind("Jump", [InputBinding::key(KeyCode::Space), InputBinding::gamepad_button(GamepadButton::A), InputBinding::tap()])
            .bind("Pause", [InputBinding::key(KeyCode::Escape), InputBinding::gamepad_button(GamepadButton::Start)])
            .bind("Fullscreen", [InputBinding::key(KeyCode::KeyF)])
    }

    pub struct CoinRun {
        map: InputActionMap,
        hud: DrawList,
        font: FontKey,
        layer: Option<LayerId>,
        player: Option<SpriteId>,
        score: u32,
        message: Option<String>,
        pause_duck: Option<DuckHandle>,
    }

    impl CoinRun {
        pub fn new() -> CoinRun {
            CoinRun { map: InputActionMap::new(controls()), hud: DrawList::new(), font: FontKey::new("ui"),
                      layer: None, player: None, score: 0, message: None, pause_duck: None }
        }

        /// The world, over a sheet of 16 px tiles: (0, 0) ground, (1, 0) coin, (2, 0) hero.
        pub fn build(&mut self, engine: &mut Engine, texture: TextureId) -> Result<(), EngineError> {
            let m = &mut engine.managers;
            let size = m.textures.size(texture).ok_or_else(|| EngineError::not_found("the tile texture"))?;
            let sheet = m.tilesheets.add("tiles", texture, size);
            let s = m.tilesheets.get_mut(sheet).ok_or_else(|| EngineError::not_found("the sheet"))?;
            s.default_region_mut().tile_size = Size::new(16, 16);
            let (ground, coin, hero) = (s.frame(0, 0), s.frame(1, 0), s.frame(2, 0));

            let scene = m.scenes.create_scene();           // the first scene is the active one
            let layer = m.scenes.scene_mut(scene).ok_or_else(|| EngineError::not_found("the scene"))?
                .add_layer(60, 12, 16.0, 16.0, 0, 1.0, CoordinateSystemType::Orthogonal);
            let l = m.scenes.layer_mut(layer).ok_or_else(|| EngineError::not_found("the layer"))?;
            for c in 0..60 {
                let t = l.tile_mut(c, 11).ok_or_else(|| EngineError::not_found("a tile"))?;
                t.frame = Some(ground);
                t.collision_type = TileCollisionType::Blocking;   // solid
            }
            for c in (8..60).step_by(6) {
                let t = l.tile_mut(c, 10).ok_or_else(|| EngineError::not_found("a tile"))?;
                t.frame = Some(coin);
                t.collision_type = TileCollisionType::Trigger;    // reported, never pushes
            }

            let player = m.sprites.create_sprite(layer, hero, Some("player"), None)?;   // "Actor" profile
            let p = m.sprites.get_mut(player).ok_or_else(|| EngineError::not_found("the player"))?;
            p.set_position(Vector2::new(2.0, 8.0))?;                 // grid cells
            p.set_collision_type(TileCollisionType::Blocking);       // a sprite collides once it has a type
            p.movement.set_acceleration(Vector2::new(0.0, 40.0));    // gravity, cells per second squared

            let view = m.views.first_view().ok_or_else(|| EngineError::not_found("the view"))?;
            m.views.view_mut(view).ok_or_else(|| EngineError::not_found("the view"))?
                .camera_mut().follow_centered(FollowTarget::Sprite(player), None, false);
            m.audio.register_sound("coin", "coin");                  // the name the page loaded
            self.layer = Some(layer);
            self.player = Some(player);
            Ok(())
        }

        /// The game's OWN save: plain data read through the public API.
        pub fn save(&self, engine: &Engine) -> Option<String> {
            let p = engine.managers.sprites.get(self.player?)?;
            let layer = engine.managers.scenes.layer(self.layer?)?;
            let coins: Vec<JsonValue> = layer.tiles()
                .filter(|(_, t)| t.collision_type == TileCollisionType::Trigger)
                .map(|(cell, _)| JsonValue::Array(vec![(cell.x as f64).into(), (cell.y as f64).into()]))
                .collect();
            Some(JsonValue::Object(vec![
                ("score".to_string(), (self.score as f64).into()),
                ("x".to_string(), (p.position().x as f64).into()),
                ("y".to_string(), (p.position().y as f64).into()),
                ("coins".to_string(), JsonValue::Array(coins)),
                ("music".to_string(), engine.managers.music.position().unwrap_or(0.0).into()),
            ]).to_json_string())
        }

        /// Puts a save back into a world made by `build`, through the setters.
        pub fn restore(&mut self, engine: &mut Engine, text: &str) -> Result<(), EngineError> {
            let save = json::parse(text)?;
            let number = |k: &str| save.get(k).and_then(JsonValue::as_f64).unwrap_or(0.0);
            self.score = number("score") as u32;
            let player = self.player.ok_or_else(|| EngineError::not_found("the player"))?;
            let p = engine.managers.sprites.get_mut(player).ok_or_else(|| EngineError::not_found("the player"))?;
            p.set_position(Vector2::new(number("x") as f32, number("y") as f32))?;
            engine.managers.collisions.forget_motion(ColliderOwner::Sprite(player));   // placed, not moved
            let keep: Vec<(i32, i32)> = save.get("coins").and_then(JsonValue::as_array).unwrap_or(&[]).iter()
                .filter_map(|c| Some((c.as_array()?.first()?.as_i64()? as i32, c.as_array()?.get(1)?.as_i64()? as i32)))
                .collect();
            let layer = engine.managers.scenes.layer_mut(self.layer.ok_or_else(|| EngineError::not_found("the layer"))?)
                .ok_or_else(|| EngineError::not_found("the layer"))?;
            for (cell, tile) in layer.tiles_mut() {
                if tile.collision_type == TileCollisionType::Trigger && !keep.contains(&(cell.x, cell.y)) {
                    tile.frame = None;
                    tile.collision_type = TileCollisionType::None;
                }
            }
            engine.managers.music.seek(number("music"));
            Ok(())
        }
    }

    impl Game for CoinRun {
        fn on_started(&mut self, engine: &mut Engine, _action: StartAction) {
            // The sound engine was started by this very click, tap or key.
            let _ = engine.managers.music.play(MusicTrack::stream("theme", "theme").with_looping(true), 1.0,
                                               MusicTransitionQuantize::Immediate);
        }

        fn on_fixed_update(&mut self, engine: &mut Engine, step: FixedUpdateStep) {
            self.map.update(&mut engine.input, step.delta_seconds);   // FIRST in every step
            if self.map.was_pressed("Pause") {
                engine.pause();
                self.pause_duck = Some(engine.managers.music.push_duck(0.3, 0.2, 0.3));
                return;
            }
            if self.map.was_pressed("Fullscreen") {
                engine.request_fullscreen(true);                     // in the step of the key press
            }
            let Some(player) = self.player else { return };
            let run = self.map.get_axis("Left", "Right", Some(GamepadStick::Left), false);
            let jump = self.map.was_pressed("Jump");
            if let Some(p) = engine.managers.sprites.get_mut(player) {
                let v = p.movement.velocity();
                p.movement.set_velocity(Vector2::new(run * 6.0, if jump { -12.0 } else { v.y }));
            }
            // What this step's collisions found: a queue, drained every step.
            for contact in engine.managers.collisions.take_contacts() {
                if let (ContactKind::Trigger, ColliderOwner::Tile(tile)) = (contact.kind, contact.second) {
                    if let Some(t) = engine.managers.scenes.layer_mut(tile.layer).and_then(|l| l.tile_mut(tile.column, tile.row)) {
                        t.frame = None;
                        t.collision_type = TileCollisionType::None;
                        self.score += 1;
                        engine.managers.audio.try_play_sfx("coin", 0.8, 0.0, 0);
                        let _ = engine.rumble(0, 0.3, 0.6, 0.15);   // best effort
                    }
                }
            }
        }

        fn on_paused_frame(&mut self, engine: &mut Engine, frame: &FrameTime) {
            // The pause menu runs on engine input; the music director keeps running (the duck is heard).
            self.map.update(&mut engine.input, frame.delta);
            if self.map.was_pressed("Pause") {
                if let Some(duck) = self.pause_duck.take() {
                    engine.managers.music.release_duck(duck);
                }
                engine.resume();
            }
        }

        fn on_page_request_refused(&mut self, _engine: &mut Engine, request: PageRequest) {
            if request == PageRequest::Fullscreen {
                self.message = Some("Press F or click for full screen".to_string());
            }
        }

        fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
            let hud = &mut self.hud;
            hud.clear();
            if engine.is_waiting_for_start() {
                hud.text("Coin Run", 160.0, 60.0, &self.font, 20.0, Color::WHITE, TextOptions::default());
                hud.rectangle(160.0, 110.0, 100.0, 28.0, Color::rgb(40, 80, 200),
                              RectangleOptions { corner_radius: 6.0, ..RectangleOptions::default() });
                hud.text("Continue", 160.0, 110.0, &self.font, 12.0, Color::WHITE, TextOptions::default());
                hud.hit_region(160.0, 110.0, 100.0, 28.0, "continue");   // the start gate's button
            } else {
                hud.text(&format!("COINS {}", self.score), 40.0, 10.0, &self.font, 10.0, Color::WHITE, TextOptions::default());
                if engine.is_paused() {
                    hud.text("PAUSED", 160.0, 90.0, &self.font, 16.0, Color::YELLOW, TextOptions::default());
                }
                if let Some(m) = &self.message {
                    hud.text(m, 160.0, 170.0, &self.font, 8.0, Color::WHITE, TextOptions::default());
                }
            }
            let snapshot = hud.publish();
            engine.submit(10, snapshot);                              // the world is drawn at z 0
        }
    }

The page (wasm32). `files` stands for the GENERATED client of the backend's
file source (crate::generated::file_sources::<source>; its range function
takes the client's ByteRange - see the stream helper above):

    use codebrix_gameengine::audio::stream::{StreamByteRange, StreamFile};
    use codebrix_gameengine::browser::{GameCanvas, GameHost, GameHostOptions, StreamSource};
    use dioxus::prelude::*;

    async fn load(host: &GameHost) -> Result<(), String> {
        host.fonts().add_font("ui", files::bytes("ui.ttf").await?).map_err(|e| e.to_string())?;   // fonts FIRST
        let texture = host.load_image("tiles", &files::bytes("tiles.png").await?, None).map_err(|e| e.to_string())?;
        let audio = host.audio().ok_or("no sound")?;
        audio.engine().load_sound("coin", &files::bytes("coin.ogg").await?, Default::default()).await
            .map_err(|e| e.to_string())?;
        let size = theme_size;   // the music file's size, from the file source's list
        audio.register_stream("theme", StreamSource::new(
            StreamFile::Seekable { size },
            move |range| async move { /* files::range("theme.ogg", ..) -> RangeReply; FromTo is inclusive */ },
            |offset| async move { /* files::stream_from("theme.ogg", offset) -> StreamDownload */ }));
        host.with_game(|g: &mut CoinRun, e| g.build(e, texture)).ok_or("the host is busy")?.map_err(|e| e.to_string())
    }

    #[component]
    pub fn Play() -> Element {
        let host = use_hook(|| GameHost::with_game_factory(configuration(), GameHostOptions::default(), |_engine| CoinRun::new()));
        let loading = host.clone();
        let state = use_resource(move || { let host = loading.clone(); async move { load(&host).await } });
        let ready = matches!(*state.read(), Some(Ok(())));
        rsx! {
            if ready {
                GameCanvas { host: host.clone(), class: "game-box", canvas_class: "game-canvas", label: "Coin Run" }
            } else {
                p { "Loading..." }
            }
        }
    }

A host test of the game (no browser): drive the engine as the browser does.

    let mut engine = Engine::new(configuration());
    engine.set_canvas_size(640.0, 360.0, 1.0);                     // the browser, on every resize
    let texture = engine.managers.textures.register_rgba("tiles", 48, 16, vec![255; 48 * 16 * 4]).unwrap();
    let mut game = CoinRun::new();
    game.build(&mut engine, texture).unwrap();
    engine.run_frame(&mut game, FrameTime::new(1, 0.0, 0.0));      // waiting for the start action
    let outcome = engine.handle_input(InputEvent::pointer_down(1, PointerKind::Mouse, 320.0, 220.0));
    assert!(outcome.started.is_some());                            // the click on "continue"
    let _ = engine.take_platform_requests();                       // StartAudio, StartGamepads
    for n in 2..400 {
        if n == 10 {
            engine.handle_input(InputEvent::key_down(KeyCode::ArrowRight));   // held from here on
        }
        engine.run_frame(&mut game, FrameTime::new(n, n as f64 / 60.0, 1.0 / 60.0));
    }
    // then read engine.frame_output() (the draw lists), the game's score, its save ...

The repository's samples are complete applications: GameEngineDemo (one page
per feature group, small sample games, a self-test), BrixInvaders (an arcade
game with keyboard, gamepad and touch, streamed music, settings and scores in
local storage), CardsAndDiceDemo (the CardsAndDice package),
GoddessTempleDiscovery (a cards-and-dice board game on the engine and the
CardsAndDice package).


MINIMUM VIABLE PROJECT TEMPLATE
===============================
The build program's project file (the application's other projects do not
reference the package):

    <Project Sdk="Microsoft.NET.Sdk">

      <PropertyGroup>
        <OutputType>Exe</OutputType>
        <TargetFramework>net10.0</TargetFramework>
      </PropertyGroup>

      <ItemGroup>
        <PackageReference Include="CodeBrix.WebPlatform.FrontendBuilder.ApacheLicenseForever" Version="<the platform version>" />
        <PackageReference Include="CodeBrix.WebPlatform.GameEngine.ApacheLicenseForever" Version="<a version that pins that platform version>" />
      </ItemGroup>

    </Project>

(plus the platform's host-tools package for the machine, as the platform's
AGENT-README says), and in the frontend's Cargo.toml:

    [dependencies]
    codebrix-webplatform = { path = "platform/codebrix-webplatform" }
    dioxus = { version = "<the platform's>", default-features = false, features = ["minimal", "web", "mounted"] }
    codebrix-gameengine = "<the version in the package's archive>"

samples/GameEngineDemo in the repository is a full template (backend with a
file source, build program, frontend).


PERFORMANCE TIPS
================
  - Register() only records the bundles; a frontend compiles in only what it
    uses, and the archive's size never reaches the WebAssembly file.
  - Reuse DrawLists: clear() and rebuild each frame; publish() hands out a
    cheap snapshot.
  - Plain drawing is ONE render pass and one sprite batch; a new batch starts
    only when the blend or the clip changes, and every render target is a
    pass of its own. Group drawing by blend; use render targets (lighting,
    pre-drawn panels) where they pay.
  - Use atlases (one texture, many frames) rather than one texture per
    picture.
  - Tiles and sprites are culled to each view; the collision sync is
    incremental (only changed tiles are examined again). Keep layers within
    MAX_LAYER_CELLS and split large maps.
  - Text is cached per (font, size, text); many different strings each frame
    (a running timer with decimals) fill the glyph atlas faster than a few
    fixed labels.
  - Do the game's rules in the fixed step and drawing in on_render; keep
    on_fixed_update cheap - up to max_fixed_update_steps run in one frame.
  - Stream music (bounded ranged reads as it plays); fetch effects whole.
    Load a level's assets with the loader behind a loading screen.
  - CPU particles cost per particle: set max_particles; the Graphics
    package's GPU ParticleSystem (a layer of the game's own) is there for
    very many.
  - Release builds for play (the build program's `build` without --debug); a
    debug build is far slower in the browser.


COMMON PITFALLS TO AVOID
========================
  - Referencing the package from a project other than the build program: the
    gameengine-crates/ folder is copied beside the program that references
    it. Fix: reference it from the build program.
  - Calling Register() after MaterializeAsync (or not at all): the frontend's
    `codebrix-gameengine = ...` is then "no matching package". Fix: register
    first.
  - Mixing family versions: the pins are exact, so NuGet refuses a WebGpu,
    Graphics, Audio or Core version other than the pinned one. Fix: use the
    versions the package pins.
  - A NEW PACKAGE AT AN UNCHANGED CRATE VERSION: cargo by itself never
    rebuilds a vendored crate at a name and version it has compiled. The
    platform's FrontendBuilder sees to it: when it materializes a crate whose
    content changed under the same version, the crate is compiled again on the
    next build, and MaterializeResult.RecompiledCrates names it. Build through
    the build program and nothing has to be deleted by hand.
  - Not calling map.update(&mut engine.input, step.delta_seconds) FIRST in
    every fixed step (or calling it twice): the actions read stale or lose
    edges.
  - Reading the per-frame input lists in BOTH on_fixed_update and on_frame
    and counting an event twice: each event is seen once inside the steps
    and once in the frame's view. Read input where the rule runs (the fixed
    step), or use the action map.
  - Not draining the queues: collisions.take_contacts(), timers.take_ticks(),
    sprites.take_events(), effects.take_events(), music.take_events(),
    engine.take_events(). They are bounded (the oldest go), so an undrained
    queue loses events silently. Drain them every step or frame.
  - Placing a sprite somewhere new on purpose (respawn, door, restore)
    without collisions.forget_motion(ColliderOwner::Sprite(id)): the sweep
    treats it as a fast move and stops it at the first wall on the way.
  - Expecting a sprite to collide while its collision type is None (the
    default): set_collision_type(TileCollisionType::Blocking) (or give it a
    frame whose region carries one).
  - Calling music.update yourself in on_paused_frame: the engine already
    keeps the music director running while paused, so it would advance
    twice. Duck or pause the music if the game wants it quieter.
  - Expecting the world to stand still on the opening screen: with
    run_world_while_waiting (default true) timers, effects and animations run
    while waiting. Start time-limited things in on_started, or set the flag
    false.
  - Expecting sound or a gamepad before the start action: neither starts
    before the first click, tap or key, and a gamepad press cannot start it.
  - Asking for fullscreen, pointer lock or a link from a gamepad press: the
    browser needs a click, tap or key (on_page_request_refused /
    on_link_refused tell the game).
  - Drawing text before its font is added: nothing is drawn and one warning
    is logged. Add fonts first (show the canvas after the font is in).
  - Placing a text_box by the middle of its first line, as text() is placed:
    a box's point is its TOP-LEFT corner. And expecting text() to wrap: only
    text_box wraps.
  - A text_box in a language written without spaces with break_anywhere
    off: each line becomes one word broken inside itself (fits is false).
  - Dropping the GameHost while its canvas shows it: the layer holds the host
    weakly, so nothing is drawn and the host's sounds stop. Fix: use_hook, or
    keep it in application state.
  - Calling host.with_engine / with_game from inside a Game callback: they
    answer None while the host is busy. Use the &mut Engine the callback has.
  - A canvas with no size: the surface follows the canvas's displayed size.
    Give canvas_class a CSS size.
  - Layers of the game's own UNDER the engine's while clear_color is opaque:
    the engine's clear covers them. Fix: clear_color = Color::TRANSPARENT.
  - Matching MouseEventKind, DrawCommand, PageRequest or the engine's other
    non_exhaustive enums without a `_` arm: variants are added in time. Treat
    ButtonCancelled as a cancel, not a release.
  - Expecting the wheel's sign of the .NET samples: the browser's sign is
    the opposite (COMING FROM THE .NET ENGINE).
  - Forgetting to release a push_duck handle: the music stays down until
    clear_ducks().
  - Handing the stream helper's FromTo range to a client that takes a length
    without the +1: FromTo's end is INCLUSIVE.
  - A start gate whose hit region the opening screen never draws: then only a
    key starts the game. Draw the region (with that id) every waiting frame.
  - A compressed Tiled layer whose data does not come to exactly its cells
    (4 bytes a cell; a width or height changed by hand in the file, a
    truncated paste): it is refused as a format error, never padded. Re-save
    the map in Tiled. A zstd stream made with a window above 8 MiB (zstd
    --ultra / --long) is refused for a layer smaller than that window.
  - Using an unseeded random number generator for gameplay that must replay:
    use a seeded generator of the game's own and keep its state in the save.
  - Treating PackageVersion as SemVer: it is a date stamp.


WHAT THIS PACKAGE DOES NOT DO
=============================
What the web engine does NOT have:
  - No MIDI tracks, no synthesis and no generated music; music is recorded
    files (Ogg/Vorbis streamed; FLAC, WAV, MP3 or Ogg/Vorbis loaded). No
    streaming-music providers.
  - No storage of any kind: no settings, scores or saved games, no save /
    load and no serialisation of engine state (SAVING A GAME: the game's
    own; browser local storage and a backend API are the usual homes).
  - No fetching: assets are bytes the game hands over. No packed assets file
    (the .NET AssetsFile) and no configuration file (EngineConfiguration is a
    plain struct).
  - No separate gamepad add-on (gamepads are built in), no database of pads,
    and rumble only where the browser offers it to an ordinary user.
  - No Kenney add-on (copy the CC0 files a game needs).
  - No software (CPU) render tier and no WebGL fallback: WebGPU only (a
    browser without it gets the "WebGPU is not available" message).
  - No multi-threading: one main thread, no engine thread.
  - No user-interface widgets: the engine draws only its on-screen touch
    controls, the splash overlay and health bar components, and debug
    drawing (grid lines, collision boxes); buttons, menus and panes are the
    game's own (draw lists with hit regions, or Dioxus components over the
    canvas).
  - No 3D rendering of its own (a game adds a Graphics layer under or over
    the engine's).
  - No font code of its own and no system or fallback font: fonts come as
    bytes, through the WebGpu package's text facility.
  - Tiled maps: the refusals of TILED MAPS (compressed layer data IS read:
    zlib, gzip and zstd).
  - No ASP.NET, and nothing for the backend.
  - No JavaScript.


WORKING EXAMPLES ON GITHUB
==========================
The registration, the paths and the identity:
    https://github.com/ellisnet/CodeBrix.WebPlatform.GameEngine/blob/main/tests/CodeBrix.WebPlatform.GameEngine.Tests/GameEngineCratesTests.cs

A real materialized frontend that names the crate - a small game on the
public API with the game host, the canvas, fonts, images, loading, the sound
bridge and a streamed track - compiled for wasm32 offline:
    https://github.com/ellisnet/CodeBrix.WebPlatform.GameEngine/tree/main/tests/CodeBrix.WebPlatform.GameEngine.Tests/Materialize

What the package carries (the archive, the notices, the copy targets, the
exact pins, no framework reference):
    https://github.com/ellisnet/CodeBrix.WebPlatform.GameEngine/blob/main/tests/CodeBrix.WebPlatform.GameEngine.Tests/PackageContentsChecks.cs

A game driven end to end through the public API (keys, pointer, a simulated
pad, tiles, animation, movement, collisions, a following camera, particles,
light and darkness, effects, timers, music, the start gate, pause, a hidden
page, split views, the seven coordinate systems, and a save restored into a
fresh engine):
    https://github.com/ellisnet/CodeBrix.WebPlatform.GameEngine/blob/main/src/CodeBrix.WebPlatform.GameEngine/Rust/codebrix-gameengine/src/end_to_end_tests.rs

The samples: GameEngineDemo (a page and a small game per feature group, the
sample games, a self-test in the browser; its frontend/src/files.rs holds the
stream helper's two closures over the generated client) and BrixInvaders (a
whole arcade game: gamepad profiles, touch controls, streamed music, local
storage):
    https://github.com/ellisnet/CodeBrix.WebPlatform.GameEngine/tree/main/samples/GameEngineDemo
    https://github.com/ellisnet/CodeBrix.WebPlatform.GameEngine/blob/main/samples/GameEngineDemo/frontend/src/files.rs
    https://github.com/ellisnet/CodeBrix.WebPlatform.GameEngine/tree/main/samples/BrixInvaders


QUICK REFERENCE CARD
====================
    // Build program (references the package):
    GameEngineCrates.Register();                  // before MaterializeAsync
    string notices = GameEngineCrates.ReadNotices();

    # Frontend Cargo.toml:
    codebrix-gameengine = "<version in the archive>"

    // Backend: the files, e.g. one file source
    [assembly: WireFileSource(typeof(MyGameFileSource), FileSourceAccess.AllowAnonymous)]

    // Frontend (Rust):
    let host = use_hook(|| GameHost::new(config, MyGame::new()));   // keep it
    rsx! { GameCanvas { host, canvas_class: "game-canvas" } }
    host.fonts().add_font("ui", bytes)?;           // before any text
    list.text_box(t, left, top, width, &ui, size, color, TextBoxOptions::default());   // wrapped, top-left corner
    host.load_image("tiles", &png, None)?;         // -> TextureId
    host.audio()?.engine().load_sound("coin", &ogg, Default::default()).await?;
    host.audio()?.register_stream("theme", StreamSource::new(file, range, download));

    // The game (browser-free):
    impl Game for MyGame {
        fn on_started(..)       // the click / tap / key: sound and pads now run
        fn on_fixed_update(..)  // map.update(&mut engine.input, step.delta_seconds) FIRST; rules
        fn on_paused_frame(..)  // the pause menu (input flows)
        fn on_render(..)        // list.clear(); ...; engine.submit(z, list.publish())
    }
    config.start_gate.hit_region = Some("continue".into());   // + list.hit_region(.., "continue")
    engine.managers.{scenes, views, tilesheets, sprites, animations, collisions,
        particles, lighting, effects, components, audio, music, timers, values,
        plugins, assets, images, textures}
    engine.managers.collisions.take_contacts();    // drain every step
    engine.managers.collisions.forget_motion(ColliderOwner::Sprite(id));   // after placing
    engine.managers.audio.try_play_sfx("coin", 0.8, 0.0, 0);
    engine.managers.music.play(MusicTrack::stream("t", "theme"), 1.0, MusicTransitionQuantize::Immediate)?;
    engine.rumble(0, 0.5, 0.5, 0.2);               // best effort
    engine.pause(); engine.resume(); engine.request_fullscreen(true);   // from a key or click
    // saving: read state through getters into your own data; restore with setters

Target: .NET 10 or later
License: Apache-2.0 (third-party crates under their own licences)


================================================================================
END OF AGENT-README
================================================================================
