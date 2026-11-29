================================================================================
MAINTAINER-README: the GameEngineDemo sample (CodeBrix.WebPlatform.GameEngine)
For people (and AI coding agents) changing the sample under samples/GameEngineDemo
================================================================================

The libraries of this repository (src/, libs/, tests/, tools/ and the NuGet
packages) have their own maintainer file, MAINTAINER-README.txt at the
repository root. This file is about this sample only. How the engine is used is
in AGENT-README.txt at the repository root; how a CodeBrix.WebPlatform
application works (the frontend build, crate bundles, file sources, the
generated client) is in the AGENT-README.txt of the CodeBrix.WebPlatform
packages.


PURPOSE AND SCOPE
=================
GameEngineDemo proves the engine (the Rust crate codebrix-gameengine, which the
CodeBrix.WebPlatform.GameEngine package brings as a CRATE BUNDLE, with the
WebGpu, Graphics and Audio bundles it builds on) in a real browser:

  - that a build program which calls GameEngineCrates.Register() before
    materializing gets the engine and every crate under it into the
    frontend's vendor folder, and that the frontend builds offline;
  - that a backend which knows nothing about games serves everything a game
    needs as ONE FILE SOURCE ([assembly: WireFileSource(..)] in
    WireDeclarations.cs): pictures and documents whole, music by range;
  - every feature group of the engine, one page and one small game each,
    usable by a person, plus the sample games (a platformer level on a Tiled
    map, a slider puzzle, a coordinate-system test, a particle test) - and a
    SELF-TEST page that runs every check without a person, with REAL input
    through a driver (see THE SELF-TEST).

The pages (frontend/src/pages/, their games in frontend/src/games/):
  Start         the first run: the "Continue" splash (the start action), a ship
                from Kenney's atlas, text, a sound on Space, streamed music
  Loop          the fixed step, time, pause, stop, the start gate, the hidden
                page
  Drawing       every draw-list command, a render target, text sizes and a
                missing glyph, Linear / NearestNeighbor, letterboxing, hit
                regions, text boxes (a paragraph wrapped left, centred and
                right; a label shrunk to fit)
  Input         keyboard by physical key, modifiers, repeat, claimed keys,
                mouse, wheel, touch with gestures, on-screen controls,
                gamepads, the action map
  Gamepad       a REAL controller's live state and rumble (for a person)
  Sound         effects, the voice pool, buses, the music director over two
                streamed tracks
  Scenes        layers, parallax, wrapping, sprite, animation, movement,
                collisions, collision boxes, camera, zoom, split views
  Effects       particles, light and darkness, display effects, splash,
                health bar, timers
  Maps          the asset loader behind a loading screen, the Tiled import,
                the platformer level
  Mode B        the pixel-frame presenter
  Page          fullscreen, pointer lock, cursor, wake lock, links
  Save          save and restore with the public API only
  Game: slider, coordinates, particles   the sample games
  Self-test     see THE SELF-TEST


THE RULES
=========
The rules of the repository root's maintainer file hold here too (no Node.js,
no JavaScript of ours, no shell scripts, stable releases only, 0 warnings). For
this sample:

  - PACKAGES ONLY. The build program takes this repository's engine package as
    a PACKAGE (see THE PACKAGES), never as a project reference into src/: the
    sample uses it exactly as any application does.
  - THE BACKEND KNOWS NOTHING ABOUT GAMES: it declares the one file source and
    serves the frontend; GameEngineDemo.Assets references Core only.
  - ONE AUDIO ENGINE FOR THE WHOLE PAGE (frontend/src/demo.rs: Demo), made at
    start-up without starting; every page's game host uses it
    (HostAudio::Use). The first page's start action starts it. Each page makes
    its own game host; when the page is left the host is dropped and stops what
    it started.
  - EVERY FILE THE FRONTEND NAMES IS SERVED (the assets tests check it), and
    each copied pack keeps its licence file beside it.
  - THE CONTENT-SECURITY-POLICY is the platform samples' strict one
    (Program.ContentSecurityPolicy). WebGPU, Web Audio and the Gamepad API need
    nothing more.
  - STYLING IS TAILWIND utility classes in the frontend's Rust; no inline style
    attributes (the policy forbids them).
  - TEXT ONLY ONCE ITS FONT IS IN: a page shows its canvas after the font is
    added (demo.rs: use_font), or the engine warns that the font is missing.
  - 0 warnings, from the .NET build, `cargo check` and the dx build.


LAYOUT
======
All paths are inside samples/GameEngineDemo.

  GameEngineDemo.slnx           the backend, the assets project, its tests and
                                the build program (the repository's root
                                solution does NOT include it)
  README.md, MAINTAINER-README.txt, THIRD-PARTY-NOTICES.txt
  backend/
    GameEngineDemo.Assets/      Files/ (Kenney/, Fonts/Roboto/, Music/, Maps/),
                                copied into the output folder of every project
                                that references it, below GameEngineDemo.Assets/;
                                GameEngineDemoFileSource serves exactly the
                                files the project listed when it was built
                                (name = path below Files/), each with its
                                content type and a strong ETag
    GameEngineDemo.Api/         Program.cs (the two Backend calls, the policy),
                                WireDeclarations.cs (the request marker and the
                                one file-source line)
      frontend-built/           BUILD OUTPUT (it ignores itself)
  tests/
    GameEngineDemo.Assets.Tests/
  build/
    GameEngineDemo.BuildFrontend/   the build program
  frontend/                     the Dioxus crate: Cargo.toml, its own
                                Cargo.lock (committed), Dioxus.toml,
                                index.html, tailwind.css, assets/favicon.ico,
                                src/
      src/main.rs, routes.rs, layout.rs, ui.rs, web.rs
      src/demo.rs               the shared audio engine, the files fetched
                                once, the hosts of the pages
      src/files.rs              the generated file-source client: bytes, and
                                the STREAM SOURCE of a music file (the engine's
                                inclusive ranges as the client's spans; a
                                ByteStream as the stream helper's download),
                                counting what each music file is asked for
      src/games/<group>.rs      one game per page (art.rs: the tile sheets made
                                in code; hud.rs: read-out text)
      src/pages/<page>.rs       one page per feature group
      src/selftest/             mod.rs (the runner, the canvas it shows, the
                                ACTION lines), probe.rs (page coordinates of a
                                playfield point; pixel read-outs), one
                                checks_<group>.rs per group
      src/generated/, platform/, .cargo/, assets/generated/, target/
                                BUILD OUTPUT (each ignores itself)


BUILDING AND RUNNING THE SAMPLE
===============================
What must be installed (the build program checks and tells you; it installs
nothing): the .NET 10 SDK; Rust with the WebAssembly target.

From samples/GameEngineDemo (FOR NOW add
-p:RestoreAdditionalProjectSources=<the folder of the unpublished packages> to
each dotnet command; see THE PACKAGES):

    dotnet run --project build/GameEngineDemo.BuildFrontend -- check
    dotnet run --project build/GameEngineDemo.BuildFrontend -- generate
    dotnet run --project build/GameEngineDemo.BuildFrontend -- build
    dotnet run --project build/GameEngineDemo.BuildFrontend -- run
        (build and run also with --debug: a debug build compiles much faster)
    dotnet run --project build/GameEngineDemo.BuildFrontend -- serve

`run` starts the backend at http://localhost:5270/ (Ctrl+C stops it). The
backend alone, on the last build, from backend/GameEngineDemo.Api:

    dotnet run -c Release --no-launch-profile --urls http://localhost:5270

Restart the backend after a new build of the frontend: it reads the manifest
once, when it starts. `dotnet build GameEngineDemo.slnx` builds the backend,
the assets and the build program; `dotnet test --solution GameEngineDemo.slnx`
runs the assets tests.

A FRESH CLONE: the frontend does not compile until `generate` has written
src/generated, platform/, .cargo/ and assets/generated/.

A NEW ENGINE PACKAGE AT AN UNCHANGED CRATE VERSION: cargo does not compile a
vendored crate again at a name and version it has built (the repository root's
maintainer file, BUILDING, the crate archives): delete the folders named
codebrix-gameengine below frontend/target/wasm32-unknown-unknown/*/build/
before the next build.


THE SELF-TEST
=============
The page /self-test runs every check when the address carries ?selftest (or by
its button), writes one PASS or FAIL line per check - with what was measured -
into the page and the browser's console, and ends with the page's title
"DONE n passed, m failed". A full run takes about four minutes and plays sound.
Each group shows its game on the page in turn: the first run, the loop, drawing,
PIXELS (colours read off the canvas for a tint, alpha, Additive, Multiply, a
render target's premultiplied picture under each blend and with a tint, a clip
under a transform; the same host shown again by a new canvas; host calls from
inside a game callback; a loading screen's progress callback), input (and the
Gamepad page's game; the browser pad conversion on browser-shaped data), sound
(and the music pause that holds the stream), scenes and the coordinate-system
test, effects and the particle test, maps (the platformer) and Mode B, save and
restore with the slider puzzle, the page around the game (the opener, the
fullscreen refusal with no user activation, the wake lock, focus leaving the
canvas). `&only=a,b` runs only the groups whose names start so (first-run,
loop, drawing, pixels, input, audio, scenes, effects, maps, save, page); the
audio group needs first-run before it (the click that starts the sound).

REAL INPUT. What only a user can do - a click, a key, a tap, a swipe, a pinch,
another tab in front - the page asks for with a console line
"ACTION <what> ..." (page coordinates in CSS pixels: "ACTION click 528.0
553.0", "ACTION key KeyW 300" for a key held 300 ms, "ACTION key-repeat
ArrowDown 8 80", "ACTION key-down / key-up CODE", "ACTION move X Y",
"ACTION right-click X Y", "ACTION wheel X Y DY", "ACTION tap X Y",
"ACTION swipe X0 Y0 X1 Y1 MS", "ACTION pinch CX CY D0 D1 MS",
"ACTION touch-down / touch-move ID X Y", "ACTION touch-up ID",
"ACTION hide", "ACTION show", "ACTION close-other-tabs", "ACTION
check-opener" - read window.opener IN the tab the page opened and write
"null" or "set" into the data-opener attribute of the page's element
#selftest-driver), and waits a few
seconds for its effect. A DRIVER answers them over Chrome's debugging protocol
(Input.dispatchMouseEvent, Input.dispatchKeyEvent with the modifiers held,
Input.dispatchTouchEvent with touch emulation on, Target.createTarget /
activateTarget for another tab), so the browser treats them as the user's: the
start action, the sound and fullscreen depend on that. Such a driver is a
maintainer's tool kept outside the repository; it also collects every console
warning and error, exception and failed request (the page cannot see those):
one warning is expected, the drawing page's missing character (U+2603); the
page group's refused link is logged at Information, not as a warning.

GAMEPADS. Headless Chrome has no game controller: the input group puts the
engine's simulated gamepad source at the state-reading seam (the engine reads
it exactly as it reads navigator.getGamepads()) and checks the rest of the path
- mapping, names, sticks, the analogue levers, the action map, the last
device, rumble.
A real controller and its rumble are for a person, on the Gamepad page.

HEADLESS (how the sample was proven), on a machine with a GPU:

    google-chrome --headless=new --use-angle=vulkan --enable-features=Vulkan \
        --enable-gpu --window-size=1280,1000 --remote-debugging-port=9351 \
        --user-data-dir=<an empty folder> about:blank

then the driver opens http://127.0.0.1:5270/self-test?selftest, answers the
ACTION lines and reads the title. The window size matters: a canvas below the
fold of a small window gets no click (the page scrolls the canvas into view
before asking, as a person would).

What the self-test cannot judge (LOOKING AND LISTENING): how anything looks or
sounds - the pictures, the text, the effects, the music, the fade-ins and
ducks. Those are for a person, on the pages.


THE PACKAGES
============
The build program references CodeBrix.WebPlatform.FrontendBuilder (and the
host-tools package of the machine) at one platform version, and
CodeBrix.WebPlatform.GameEngine at a version that pins that platform version
(it pins the WebGpu, Graphics and Audio packages itself); the backend and the
assets project reference the platform's Backend and Core at the same platform
version. The versions are WebPlatformPackageVersion (in
GameEngineDemo.BuildFrontend.csproj, GameEngineDemo.Api.csproj and
GameEngineDemo.Assets.csproj) and GameEnginePackageVersion (in
GameEngineDemo.BuildFrontend.csproj). FOR NOW they are UNPUBLISHED versions
from a local folder of packages (restore with RestoreAdditionalProjectSources
naming it); they move to the published versions before the sample is released.


GIT
===
Commit the frontend's Cargo.lock. Everything the build writes ignores itself
(each build-output folder holds its own .gitignore); the root .gitignore covers
bin/ and obj/.


CODING CONVENTIONS
==================
C#: as the repository root's maintainer file says (no nullable annotations, no
implicit usings, file-scoped namespaces, XML doc comments on everything
public). Rust: doc comments on every item; Tailwind classes only for styling.


================================================================================
END OF MAINTAINER-README
================================================================================
