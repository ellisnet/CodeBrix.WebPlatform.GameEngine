================================================================================
MAINTAINER-README: the BrixInvaders sample (CodeBrix.WebPlatform.GameEngine)
For people (and AI coding agents) changing the sample under samples/BrixInvaders
================================================================================

The packages of this repository (src/, libs/, tests/, tools/) have their own
maintainer file, MAINTAINER-README.txt at the repository root. This file is
about this sample only.


PURPOSE AND SCOPE
=================
BrixInvaders is an arcade game in the spirit of the classic invaders games,
adapted from the desktop BrixInvaders sample of the CodeBrix.Platform game
engine. It is the browser engine's early proof: a
complete game, playable with the keyboard and mouse, with a gamepad (two
button profiles) and by touch (on-screen controls).

Where things are:

  frontend/                            the frontend application: ONE page
                                       whose whole purpose is the game
                                       (src/), and its two crates below
  frontend/crates/brixinvaders-rules   the rules: playfield, formations,
                                       enemies, bosses, bolts, power-ups,
                                       scoring, high scores, the screen flow,
                                       the settings rows - pure Rust, no
                                       engine, no browser
  frontend/crates/brixinvaders-game    the game on the engine, browser-free:
                                       the session, the screens as draw
                                       lists, input, sound, music moments,
                                       rumble, persistence as plain text, the
                                       asset manifest, the engine Game
  backend/BrixInvaders.Assets          every file the game loads (Kenney's
                                       pictures, fonts and sounds; the music)
                                       and BrixInvadersFileSource, the file
                                       source that serves them (Core only,
                                       no ASP.NET)
  backend/BrixInvaders.Api             the one backend: the frontend
                                       application and the file source; no
                                       controller, nothing stored
  build/BrixInvaders.BuildFrontend     the build program: registers the
                                       engine's crate bundles
                                       (GameEngineCrates.Register()) and calls
                                       the platform's FrontendBuilder
  tests/BrixInvaders.Assets.Tests      the file source against the game
                                       crate's asset manifest
  tests/BrixInvaders.Api.Tests         the running backend: whole files,
                                       ranges, compression
  BrixInvaders.slnx                    the four .NET projects above (the
                                       repository's root solution does NOT
                                       include it)

Both crates build and test on the host (cargo test) and build for
wasm32-unknown-unknown. The browser parts are the frontend application's
(frontend/src, see THE FRONTEND APPLICATION): the page, fetching the assets,
local storage; the canvas, the renderer, the audio engine and gamepad polling
come from the engine's browser module.

THE ASSET MANIFEST. brixinvaders-game/src/assets/manifest.rs names every file
of backend/BrixInvaders.Assets by key and path; the frontend's loader and the
backend take the names from there. A test fails when a file of the folder is
not in the manifest, or a manifest file is missing from the folder.


HOW THE KENNEY FILES WERE TAKEN
===============================
The desktop sample keeps the five Kenney zips whole. This sample keeps only
the files the game uses, as loose files, one folder per pack, each with the
pack's own licence file beside it:

  Kenney/space-shooter-remastered   Spritesheet/sheet.png + sheet.xml (the
                                    main atlas), Backgrounds/ (black, blue,
                                    darkPurple, purple), Bonus/ (the two
                                    KenVector Future fonts and six sounds),
                                    preview.png (the Kenney card), license.txt
  Kenney/space-shooter-extension    Spritesheet/spaceShooter2_spritesheet.png
                                    + .xml (boss cores, station pieces, ship
                                    parts, smoke and the like), Preview.png,
                                    License.txt
  Kenney/planets                    Planets/ (only the planets the game paints:
                                    00, 01, 02, 03, 04, 05, 07, 09), Preview.png,
                                    License.txt
  Kenney/sci-fi-sounds              Audio/ (twelve sounds), License.txt
  Kenney/digital-audio              Audio/ (eighteen sounds), License.txt

They were extracted unchanged from Kenney's published zips (the ones the
desktop sample bundles): every file, the atlas XML documents and the licence
files among them, is byte for byte Kenney's, so every frame name the game
draws is Kenney's own (for example gun01 on a boss turret, gun08 for the nose
cannon of rapid fire, turretBase_big under a boss turret). The repository's
.gitattributes keeps the whole Kenney folder out of line-ending normalisation
(-text): some of Kenney's licence files have CRLF line endings, and they stay
as Kenney published them. To take newer files from Kenney, copy them over
unchanged.

Beside the pack folders: Kenney/Kenney_asset_bundle.png, Kenney's own
promotional picture of the Kenney game assets bundle, copied byte for byte
from the desktop sample (assets/kenney/ there). It belongs to no pack and has
no licence file of its own; the game shows it unmodified, with credit, on the
Kenney card (sector briefing and sector clear), exactly where and as large as
the desktop game does, as the link to the bundle (THIRD-PARTY-NOTICES.txt).


HOW THE MUSIC WAS MADE
======================
The ten music tracks in backend/BrixInvaders.Assets/Music were rendered once
from original MIDI pieces, offline, and are kept as finished Ogg/Vorbis files;
the game does no synthesis. A small .NET 10 console program, using the
CodeBrix packages CodeBrix.Audio.Core, CodeBrix.Audio.Samples.FluidR3Gm and
CodeBrix.Audio.Vorbis, read each MIDI file into a MidiSequence, rendered it
through the FluidR3Gm General MIDI SoundFont with FluidR3GmInstrumentLibrary's
multi-timbral synthesizer and SoundFontRenderer.Render (48000 Hz stereo, 12 s
rendered past the end so nothing is cut), applied one common gain to all ten
(+21.63 dB, putting the loudest peak of the set at -1 dBFS while keeping every
piece's dynamics and their relative levels), and encoded each with
OggVorbisEncoder at quality 0.5 with a TITLE comment. Each file was then
decoded back and checked for length, level and clipping. Each track is the
piece's full written length, its closing fade sounding to the written end;
its end joins its start after about a quarter of a second of silence, so the
loop has no step.

The CodeBrix.Audio.Core build used carries the synthesizer's mix-gate fix (a
voice's mix gain is skipped only below -120 dB, so very soft notes, the
written closing fades and the reverb of soft voices are all heard); the
FluidR3Gm and Vorbis packages are the published ones. A render with a Core
package that carries the same code gives the same audio.

To change a track, re-render it the same way rather than editing the .ogg.

Which track plays when (the title, the five sector designs, the boss) is ONE
table: brixinvaders-game/src/audio/music_table.rs. Every track loops whole.


THE BACKEND
===========
backend/BrixInvaders.Api is a plain platform backend: the platform's two
calls (AddPlatformBackend, UsePlatformBackend) in Program.cs, and two lines in
WireDeclarations.cs:

    [assembly: WireRequestMarker("BrixInvaders")]
    [assembly: WireFileSource(typeof(BrixInvadersFileSource), FileSourceAccess.AllowAnonymous)]

The second line is the whole of the serving: the platform's Backend package
makes ONE BrixInvadersFileSource at start-up and serves it below
/api/file-sources/brix-invaders (the name the platform makes of the type's
name), to anyone - the game loads its files before anyone could sign in, and
nothing in them is private. BackendMapper reads the same line when the
frontend is built and generates the Rust module brix_invaders in
frontend/src/generated/file_sources.rs (NAME, PATH, url, list, bytes, stream,
range, stream_from, each by the file's name, which is its manifest path):

    brix_invaders::bytes("Kenney/space-shooter-remastered/Spritesheet/sheet.png")
    brix_invaders::range("Music/out-of-the-flood.ogg", range)        // a stream's
    brix_invaders::stream_from("Music/out-of-the-flood.ogg", offset) //   requests

Program.cs sets three options:
  - ContentSecurityPolicy: the platform samples' strict policy. WebGPU, Web
    Audio and gamepads need nothing more; the Kenney link opens a new tab,
    which the policy does not govern.
  - BackendAssembly = typeof(Program).Assembly: the two lines are read from
    the backend's own assembly also when the host is started from another
    program (the Api tests start it in their own process).
  - CompressResponses = ResponseCompression.FileAnswers: a whole-file answer
    of a compressible type (the two atlas XML documents, the two TTF fonts,
    the licence texts) is compressed as it is sent (the XML of the main atlas
    goes as about a fifth of its size with Brotli). PNG and Ogg are compressed
    already and go as they are; a range answer is never compressed. The files
    are public and hold no user's data, so THE RISK the platform's
    AGENT-README names does not arise.

There is no controller, and NOTHING IS STORED ON THE BACKEND: the settings and
the high scores are kept in the browser's local storage by the frontend (the
game crate's GameStorage seam). Program.CreateApplication makes the backend
without starting it; Main runs it.


THE ASSETS: FILES ON DISK, NOT EMBEDDED
=======================================
BrixInvaders.Assets is a plain library (Core only). Its Kenney/ and Music/
folders are NOT embedded in the assembly: the project copies them as they are
into the output folder of every project that references it (the backend, the
tests) and into a published backend, below BrixInvaders.Assets/, and
BrixInvadersFileSource reads them from there (or from a folder handed to its
second constructor). The reasons, measured on the development laptop with the
files in the page cache:
  - The files are about 103 MiB, 98.5 of them the music. Embedded, the
    assembly would be a 103 MiB file rewritten on every compile of the
    project and copied whole into every referencing output; as files, a
    changed file is copied alone. (The CardsAndDice package embeds its art
    because a NuGet package is best as one assembly; a sample backend is not
    packed, and the family's AudioDemo serves its sounds from disk too.)
  - Opening a track, seeking and reading 64 KiB - what one range request
    costs - takes about 10 microseconds from a FileStream (about 1.3 from an
    embedded resource stream): both nothing beside the network, both
    seekable, as the file-source contract demands.
  - Memory: after every file has been read once, a process holding the
    embedded assembly had a working set of about 139 MiB (the mapped
    assembly's pages); the file source, about 50 MiB (the files stay in the
    operating system's page cache, not in the process). The source keeps no
    file's bytes: 0.3 MiB of managed heap after start-up.
  - Start-up: the source reads every file through once for its ETag
    (FileSourceFile.ETagFromContent's form: the first 128 bits of the
    SHA-256), several files at a time: 40 to 70 ms for all of them. The
    embedded form costs the same (about 60 ms).

WHAT IS SERVED is fixed when the assembly is built: the project embeds a
list of its files (the resource brixinvaders-files.txt, one name per line;
BrixInvadersFileSource.FileNames), and the source serves exactly those names
- a file left behind in an output folder by an earlier build is not served.
Making the source checks that every listed file is in the folder and refuses
to start (InvalidOperationException, at the backend's start-up) when one is
missing. Names are exact (ordinal): "kenney/..." is not "Kenney/...".

Content types, by extension: .png image/png, .xml application/xml, .ttf
font/ttf, .ogg audio/ogg, .txt text/plain; charset=utf-8. Each file has a
strong ETag (its bytes' hash) and a Last-Modified (its copy's last change);
the files must not change while the backend runs.

ADDING A FILE: put it below Kenney/ or Music/ AND add it to the game crate's
manifest (brixinvaders-game/src/assets/manifest.rs). Both the crate's tests
and tests/BrixInvaders.Assets.Tests fail until the two agree.


THE TESTS
=========
tests/BrixInvaders.Assets.Tests holds the file source to the game crate's
asset manifest. The manifest is the one list both sides take their names
from, so the test READS manifest.rs from the source tree (every string
literal of its code that ends in .png, .xml, .ttf, .ogg or .txt, its test
module left out) and checks:
  - the source serves exactly that set of names, and the number found equals
    the number the manifest's arrays declare (two per atlas, one per other
    entry), so a change in the manifest's layout that the reading missed
    fails too;
  - the source's list is exactly the files below Kenney/ and Music/ of the
    project's folder;
  - every file opens as a readable, seekable stream at its start with the
    listed length, content type and ETag, a track seeks to any part, many
    files can be opened at once, unknown names (other casing, a file outside
    the manifest, the assembly itself) give null, and a missing folder or file
    stops the source.
tests/BrixInvaders.Api.Tests starts the real backend (Program.CreateApplication,
Kestrel on a free loopback port, an empty content root) and checks the
answers as sent: a PNG whole with its type, length and strong ETag (and not
compressed, even when the client accepts it); an Ogg track by range (206,
Content-Range bytes 1000000-1065535/<size>, the file's own bytes); a range
past the end (416); the main atlas XML compressed with Brotli, with a weak
ETag and Vary, decoding to the file; a 304 for a held file; 404 with the
standard body for a file the source does not serve; the list.

    dotnet build BrixInvaders.slnx
    dotnet test --solution BrixInvaders.slnx

(both with the restore switch of THE PACKAGES while the versions are
unpublished).

The game crate's own test the_asset_folder_holds_nothing_the_manifest_does_not_name
(manifest.rs) walks backend/BrixInvaders.Assets; it must look only below
Kenney/ and Music/ there, because that folder is also the .NET project's (its
.csproj, its .cs files, bin/ and obj/).


THE FRONTEND APPLICATION
========================
frontend/ is a Dioxus application in Rust, compiled to WebAssembly by the
build program. It names the engine BY VERSION (codebrix-gameengine at the
version the GameEngine package's crate bundle carries; the WebGpu, Graphics and Audio
crates are reached through the engine's re-exports) and the two sample
crates by path. Its files:

  src/main.rs       the application: the platform's REST set-up, the
                    stylesheet, the one page
  src/game_page.rs  THE PAGE. A WebGPU boundary around everything (where the
                    browser has no WebGPU - Firefox on the development
                    laptop - the WebGPU library's own "WebGPU is not
                    available in this browser" message shows, and nothing is
                    downloaded or set up). Inside it: the page's game host
                    (GameHost::with_game_factory with
                    BrixInvadersGame::engine_configuration(): the host makes
                    the engine - the page's ONE audio engine, ONE shared sound
                    output for the sound facade and the music director,
                    gamepads read through the browser - and the game is made
                    OVER it, as BrixInvadersGame::new needs: it registers its
                    sounds, makes its particle surface and lays out the touch
                    controls), the loading screen with the progress, then the
                    GameCanvas filling the window (the engine letterboxes the
                    1280 x 720 playfield into it) and a small "F11: full
                    screen" line (the game crate offers no full-screen action
                    of its own, so the page adds no button: the browser's F11
                    does it).
  src/storage.rs    LocalStorage: the game crate's GameStorage over the
                    browser's local storage (see LOCAL STORAGE).
  src/loading.rs    loading BY THE ASSET MANIFEST (see HOW THE ASSETS LOAD).
  src/files.rs      the generated file-source client (brix_invaders::*) as
                    the loader's bytes and the music streams' two closures.
  src/selftest/     the self-test (see THE SELF-TEST).
  src/web.rs        small browser helpers (timers, the address, the title).

THE START ACTION is the engine's, on the game's own splash: the game draws
"Game loaded... click Continue to begin" with a hit region "continue"
(BrixInvadersGame::engine_configuration() sets the start gate on it; a key
press counts too). The click, tap or key reaches the engine inside the
canvas's DOM handler, and the engine's host starts the audio engine IN THAT
HANDLER and begins reading gamepads; the game's on_started starts the title
music. Before that click no sound plays and no pad is read (a browser shows a
pad only after a button on it is pressed, and only after the page had a user
action). Nothing of this is in the frontend's code: it is the engine's.

EXTERNAL LINKS (the Kenney card, the credits): the game asks the engine to
open them (engine.open_link) and the engine's host opens a new tab. A link
the browser REFUSES (its popup blocker: a link asked for from a gamepad
press, which gives the page no user activation) comes back to the game as
Game::on_link_refused, and the game shows "The link could not be opened."
(the self-test checks both a refused and an opened link).

PAGE VISIBILITY AND FOCUS are the engine's (the host's page listeners): a
hidden page pauses the engine; the game's own pause menu is up when the page
is shown again.


HOW THE ASSETS LOAD
===================
src/loading.rs, from brixinvaders_game::assets::manifest (the one list the
backend serves exactly):
  1. the file source's list (brix_invaders::list) gives every file's size;
  2. the ENGINE'S asset loader (AssetLoader + browser::load_assets) downloads
     the two atlases (PNG + XML), the fifteen loose pictures, the two fonts
     and the sound effects, a few at a time, each with brix_invaders::bytes;
     the loading screen shows files and megabytes as they arrive;
  3. then: each font to the text facility under its manifest key
     (host.fonts().add_font - the keys are the FontKeys the painters write
     with); each atlas's PNG decoded (codebrix_webgpu::decode_png, straight
     alpha) and its XML read with TextureAtlas::from_bytes into
     BrixInvadersGame::add_atlas; each picture into add_picture; each sound
     into the audio engine under its manifest key (the names the game's sound
     table plays; the game registers the same keys with the sound facade);
  4. the ten music tracks are NOT downloaded: each is registered with the
     host's audio bridge as a STREAM under its manifest key
     (bridge.register_stream(key, files::music_source(path, size))), answered
     by brix_invaders::range and brix_invaders::stream_from when the audio
     engine asks (the engine's stream helper runs the request loop). The
     audio engine reads a seekable track in BOUNDED RANGES as it plays, so a
     track is fetched by parts, never whole ahead of time (the self-test's
     driver checks that the title track streams by parts and that no music
     is fetched before the start).
A file that cannot be loaded stops the loading and the page says which.


LOCAL STORAGE
=============
The settings and the per-difficulty high-score tables are kept in the
browser's local storage by THIS SAMPLE (the engine keeps nothing), through
the game crate's GameStorage seam (src/storage.rs, LocalStorage). EVERY
ACCESS IS GUARDED: when the browser refuses local storage (a private window,
blocked site data, a full quota - reaching it then throws), a read is
"nothing stored" and a write fails quietly; the game then starts from its
defaults, keeps nothing between visits and says so once in its log. The
keys (the values are plain text, written by the rules crate and the game
crate):

  BrixInvaders.ShipShape, BrixInvaders.ShipColour   the ship chosen last
  BrixInvaders.Difficulty                           the difficulty chosen last
  BrixInvaders.MasterVolume, .MusicVolume, .EffectsVolume   0..1
  BrixInvaders.GamepadProfile                       Classic or Shoulder
  BrixInvaders.LastInputDevice                      Keyboard, Gamepad, Touch
  BrixInvaders.LastName                             the last high-score name
  BrixInvaders.HighestSectorCleared.<Difficulty>    per difficulty
  BrixInvaders.HighScores.<Difficulty>              the table, as JSON
                                                    ([{"Name":..,"Score":..,
                                                    "Sector":..}, ..])
  BrixInvaders.Rumble                               On or Off (the browser
                                                    game's own settings row)

(<Difficulty>: Cadet, Pilot, Ace, Legend.) To start afresh, clear the site's
data in the browser. The SELF-TEST EMPTIES THESE KEYS when it starts: run it
in a browser profile of its own, not in the one you play in.


THE SELF-TEST
=============
With ?selftest in the address the page runs its self-test: the real game,
with the real engine, renderer, audio engine and local storage, driven by
REAL INPUT. What only a user can do (a click, a key, a tap, hiding the page,
the reload) the page asks for with a console line "ACTION <what> ..." (page
coordinates in CSS pixels), and a driver over Chrome's debugging protocol
does it as real input (Input.dispatchMouseEvent / dispatchKeyEvent /
dispatchTouchEvent), so the browser treats it as the user's. A line "MARK
<name> ..." asks the driver for a check only it can make (what the network
carried, which tabs opened). The GAMEPAD is the exception: a headless browser
has no pad, so the self-test puts the engine's SimulatedGamepadSource in
place of the browser's at the engine's state-reading seam
(engine.set_gamepad_source) and presses its buttons itself, in both profiles.
Every check writes one "PASS name: details" or "FAIL name: details" line to
the console; the page's title ends as "DONE n passed, m failed".

It runs in two parts around a reload: ?selftest (assets, the splash, the
Continue click, the audio context, the title music streaming, the menus by
real keys, play, the pause menu with the music ducked, the page hidden and
shown, the frame rate and draw calls, an autopilot game on Legend to its end,
a high score entered by real keys and found in local storage, the gamepad in
both profiles, a refused and an opened link, touch taps on the on-screen
controls, the settings in local storage), then ?selftest&phase=2&... (the
high score and the settings read back by the reloaded game, the splash
waiting again). The driver adds its own checks (no music fetched before the
start; the title track streamed by parts; the Kenney tab opened; no console
error or warning, exception or failed request) and prints the overall line
"DONE n passed, m failed".

The driver is not part of the repository (the family has no scripts in its
repositories). Any CDP driver that answers the ACTION and MARK lines will do;
the one used on the development laptop is a small Python program outside the
repository. Headless Chrome on the laptop needs real WebGPU over Vulkan and a
window tall enough for the canvas, and the self-test's Kenney tab must not
reach the internet:

    google-chrome --headless=new --use-angle=vulkan --enable-features=Vulkan \
        --enable-gpu --window-size=1280,1000 --remote-debugging-port=<port> \
        --user-data-dir=<an empty folder> \
        --host-resolver-rules="MAP * ~NOTFOUND , EXCLUDE localhost" about:blank

and the page is http://localhost:5250/?selftest (the backend running on the
last build). The first part runs about one to two minutes on the laptop (the
autopilot's game on Legend is most of it).


BUILDING AND RUNNING THE SAMPLE
===============================
What must be installed (the build program checks and tells you; it installs
nothing): the .NET 10 SDK; Rust with the WebAssembly target
(`rustup target add wasm32-unknown-unknown`).

From samples/BrixInvaders:

    dotnet run --project build/BrixInvaders.BuildFrontend -- check
    dotnet run --project build/BrixInvaders.BuildFrontend -- generate
    dotnet run --project build/BrixInvaders.BuildFrontend -- build
    dotnet run --project build/BrixInvaders.BuildFrontend -- run
        (build and run also with --debug)
    dotnet run --project build/BrixInvaders.BuildFrontend -- serve

`run` starts the backend at http://localhost:5250/ (Ctrl+C stops it). The
backend alone, on the last build, from backend/BrixInvaders.Api (its folder
is the content root, where frontend-built/ is):

    dotnet run -c Release --no-launch-profile --urls http://localhost:5250

Restart the backend after a new build of the frontend: it reads the
frontend manifest once, when it starts.

The build writes the site's THIRD-PARTY-NOTICES.txt into frontend-built/
(with its compressed copies): the notices of the platform's crates, of the
WebGpu, Graphics, Audio and GameEngine bundles' crates, and this sample's own
THIRD-PARTY-NOTICES.txt (the Kenney packs whose files the site serves).

A FRESH CLONE: the frontend does not compile until `generate` has written
src/generated, platform/, .cargo/ and assets/generated/.


THE PACKAGES
============
The build program references CodeBrix.WebPlatform.FrontendBuilder (and the
host-tools package of the machine) at one platform version, and
CodeBrix.WebPlatform.GameEngine at a version that pins that platform version
(it brings CodeBrix.WebPlatform.WebGpu, .WebGpu.Graphics and .Audio with it,
at the versions it pins). The backend references CodeBrix.WebPlatform.Backend,
and the assets library CodeBrix.WebPlatform.Core, at the same platform
version. The sample takes this repository's GameEngine package as a PACKAGE,
never as a project reference into src/: it uses it exactly as any
application does. The versions are in BrixInvaders.BuildFrontend.csproj
(WebPlatformPackageVersion, GameEnginePackageVersion), BrixInvaders.Api.csproj
and BrixInvaders.Assets.csproj (WebPlatformPackageVersion). FOR NOW they are
UNPUBLISHED versions from a local folder of packages: restore with
RestoreAdditionalProjectSources naming that folder, for example

    dotnet build BrixInvaders.slnx -p:RestoreAdditionalProjectSources=<folder>

(there is no nuget.config and no package folder in the repository). They move
to the published versions before the sample is released.


GIT
===
Everything the build writes ignores itself (frontend-built/ and the
frontend's build-output folders each hold their own .gitignore); the root
.gitignore covers bin/ and obj/.
