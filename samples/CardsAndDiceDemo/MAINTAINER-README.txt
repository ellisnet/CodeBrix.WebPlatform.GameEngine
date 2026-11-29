================================================================================
MAINTAINER-README: the CardsAndDiceDemo sample (CodeBrix.WebPlatform.GameEngine)
For people (and AI coding agents) changing the sample under samples/CardsAndDiceDemo
================================================================================

The packages of this repository (src/, libs/, tests/, tools/) have their own
maintainer file, MAINTAINER-README.txt at the repository root. This file is
about this sample only.


PURPOSE AND SCOPE
=================
The Fortune Table: the CardsAndDice package shown whole, after the desktop
CardsAndDiceDemo sample of the CodeBrix.Platform game engine. It proves the
package's two halves together: the BACKEND half (the artwork served by one
assembly-level line) and the FRONTEND half (the crate's table attached to the
engine, its artwork drawn once into textures through the Animation package's
SVG reader), and it is the package's unattended walkthrough.

Where things are:

  backend/CardsAndDiceDemo.Api         the one backend: the frontend
                                       application and the CardsAndDice file
                                       source (WireDeclarations.cs: the ONE
                                       line); no controller, nothing stored;
                                       response compression on for file
                                       answers (the SVG artwork compresses to
                                       about a third)
  build/CardsAndDiceDemo.BuildFrontend the build program: CardsAndDiceCrates.
                                       Register() (the GameEngine, WebGpu,
                                       Graphics, Audio and Animation bundles
                                       come with it) and the platform's
                                       FrontendBuilder
  frontend/src/main.rs                 the page: the game host, the canvas
                                       (with the artwork store's GPU layer
                                       under the engine's), the loading of the
                                       font, the catalog, the sounds and the
                                       documents the game asks for
  frontend/src/files.rs                the generated client of the file
                                       source, by catalog key
  frontend/src/game.rs                 THE GAME: the seven tables, the HUD as a
                                       draw list with hit regions, the
                                       attached table (CardsAndDice::update /
                                       draw), lazy decks, the preparation bar
  frontend/src/elements.rs             the ELEMENTS table's 24 cards, composed
                                       at start-up with CardComposer in the
                                       game's font (WebCardFont) and added to
                                       the artwork store (add_svg)
  frontend/src/selftest/               the walkthrough (THE WALKTHROUGH)
  frontend/assets/fonts/Roboto/        the font, compiled into the frontend
                                       (include_bytes!), with its OFL text
  CardsAndDiceDemo.slnx                the two .NET projects above (the
                                       repository's root solution does NOT
                                       include it)

DIFFERENCES FROM THE DESKTOP SAMPLE
  - The ELEMENTS table's cards are composed with the web crate's
    CardComposer in the game's own font (Roboto, compiled into the frontend),
    every letter an outline; the desktop add-on writes SVG text in the
    rendering host's sans-serif font. Each element's description is longer
    than the desktop's one line ("Gather the four elements"), so that it
    wraps, and is set with its own alignment (fire left, water and air
    centred, earth right), so that every alignment is on the table.
  - The table is a fixed 1280 x 800 playfield, letterboxed; the desktop
    sample widens its table with the window.
  - Setting a table up again (RESET TABLE, a new table) seeds the table's own
    generator again from the round and the table, so that a table set up
    twice rolls the same dice (the walkthrough's replay check). The desktop
    sample keeps one generator for the whole session.
  - The first table is set up at the start action (the Continue click), so the
    first deck's fetching, reading and drawing are timed from that click.
  - Long press (touch) inspects, as a right click does.
  - The game drains the table's events every frame (on_frame and
    on_paused_frame): the crate's queue of steps holds after each dealt card
    until they are taken (its event hold), which keeps a reacting game
    deterministic. The desktop add-on raises events as callbacks instead.


HOW THE ARTWORK REACHES THE TABLE
=================================
1. The backend's one line serves the package's files at
   /api/file-sources/cards-and-dice/<catalog key>; the build program's
   generate step writes the client (src/generated/file_sources.rs,
   module cards_and_dice).
2. The page fetches catalog.json, reads it (AssetCatalog::from_json) and hands
   it to the artwork store and the game; it loads the five sounds into the
   audio engine (load_table_sounds) - the game registers them with the
   engine's sound facade at the start action.
3. A table, when set up, works out its artwork keys (the deck's faces and
   back: table.artwork_keys_for_cards; for dice the face and shape keys) and
   asks the page (game::Loads) for the documents the store lacks; the page
   fetches them four requests at a time (CardsArtwork::load with the generated
   client) and the store reads each with DrawingSvg once. Nothing is fetched
   for a table that is never chosen: the tarot's 78 documents (about 82 MB as
   stored) only when TAROT is.
4. When every document is in, the game starts a preparation
   (CardsAndDice::prepare); the attached table draws it a few textures a frame
   (AttachOptions::draws_per_frame, 2) and the deferred action (SHUFFLE &
   DEAL, DEAL 3 EACH, ...) runs when it completes.
5. Each texture is handed to the engine as a render target
   (codebrix_gameengine::browser::adopt_render_target) and drawn by the
   game's draw list as a sprite. The cache keeps them within its budget
   (256 MiB by default), least recently used first out; an inspected card is
   drawn again larger when its box needs more pixels than its texture has.


THE WALKTHROUGH
===============
With ?selftest in the address the page plays every table through its own
buttons, by REAL input, and checks what happened: one PASS or FAIL line per
check in the page and the console, timings in the lines, and the page's
title "DONE n passed, m failed" at the end. What only a user can do it asks
its driver for with console lines (page coordinates, CSS pixels):

    ACTION click X Y          ACTION right-click X Y
    ACTION drag X0 Y0 X1 Y1 STEPS
    ACTION touch-down ID X Y  ACTION touch-move ID X Y  ACTION touch-up ID
    ACTION tap X Y

and a driver over Chrome's debugging protocol does each as real input
(Input.dispatchMouseEvent / dispatchTouchEvent). It checks, among other
things: the start action starts the sound inside the click; every deck's
cards become textures (counted, for CLASSIC, MINIMAL, TAROT, ELEMENTS, DICE
and DEALER); the 24 composed element cards are in the artwork store, the SVG
reader reports nothing for them, they hold no <text element, and each
description wraps to more than one line, inside its box, with its lines'
edges where their alignment puts them (read from the composer's layout); a
composed card's texture is its opaque background where nothing else is
drawn, as is a plain opaque square drawn by the artwork store (pixels read
back from the GPU); the ELEMENTS deal (three cards and a bonus card, the
score counting both); the tarot is fetched only when its table is chosen;
selection,
flips, drags to an area and free placement on the board, inspection by right
click (and the larger redraw) and by long press, REPLACE (the kept card
stays, as many new cards as were discarded, the score is the hand's sum), the
deal queue of the dealer table (round robin, the middle round face down; a
deal to a point lands at its pose), dice holds; the same table set up twice
deals the same cards (from a really shuffled deck) and rolls the same dice;
the speed setting (the deal at 2x takes about half as long; the shuffle keeps
its 3.06 s, with its sound) and reduced motion; an engine pause cancels a
drag, and a finger lifted during a pause does not stop the next touch from
dragging; the texture budget can be lowered while the game runs (the cache
evicts down to it at once); a size-less symbol (symbols/info/ages.svg) drawn
through its natural source matches, pixel for pixel, a drawing of the same
document given that box as its viewBox, and differs from the cut-off quarter
its own document box shows; the cache stays within its budget; the engine's
log holds no warning. Nothing judges how the table looks or sounds.

The driver is not part of the repository (the family has no scripts in its
repositories). Any CDP driver that answers the ACTION lines will do; the one
used on the development laptop is a small Python program outside the
repository. Headless Chrome on the laptop needs real WebGPU over Vulkan and a
window wide enough that the inspector's box needs a larger texture (the
inspection check requires the larger redraw):

    google-chrome --headless=new --use-angle=vulkan --enable-features=Vulkan \
        --enable-gpu --window-size=1280,1000 --remote-debugging-port=<port> \
        --user-data-dir=<an empty folder> about:blank

and the page is http://localhost:5280/?selftest (the backend running on the
last build). It takes about a minute on the laptop; the tarot (fetching,
reading and drawing 78 large documents) is most of it.


BUILDING AND RUNNING THE SAMPLE
===============================
What must be installed (the build program checks and tells you; it installs
nothing): the .NET 10 SDK; Rust with the WebAssembly target
(`rustup target add wasm32-unknown-unknown`).

From samples/CardsAndDiceDemo:

    dotnet run --project build/CardsAndDiceDemo.BuildFrontend -- check
    dotnet run --project build/CardsAndDiceDemo.BuildFrontend -- generate
    dotnet run --project build/CardsAndDiceDemo.BuildFrontend -- build
    dotnet run --project build/CardsAndDiceDemo.BuildFrontend -- run
        (build and run also with --debug)
    dotnet run --project build/CardsAndDiceDemo.BuildFrontend -- serve

`run` starts the backend at http://localhost:5280/ (Ctrl+C stops it). The
backend alone, on the last build, from backend/CardsAndDiceDemo.Api (its
folder is the content root, where frontend-built/ is):

    dotnet run -c Release --no-launch-profile --urls http://localhost:5280

Restart the backend after a new build of the frontend: it reads the
frontend manifest once, when it starts.

The build writes the site's THIRD-PARTY-NOTICES.txt into frontend-built/
(with its compressed copies): the notices of the platform's crates and of the
WebGpu, Graphics, Audio, GameEngine, Animation and CardsAndDice bundles'
crates.

A FRESH CLONE: the frontend does not compile until `generate` has written
src/generated, platform/, .cargo/ and assets/generated/.


THE PACKAGES
============
The build program references CodeBrix.WebPlatform.FrontendBuilder (and the
host-tools package of the machine) at one platform version, and
CodeBrix.WebPlatform.GameEngine.CardsAndDice at a version that pins that
platform version (it brings CodeBrix.WebPlatform.GameEngine of the same build
and CodeBrix.WebPlatform.WebGpu.Animation with it, and the engine brings
.WebGpu, .WebGpu.Graphics and .Audio, all at the versions they pin). The
backend references CodeBrix.WebPlatform.Backend at the same platform version
and the CardsAndDice package for its assets assembly (its build files left
out: they copy crate archives beside a build program). The sample takes this
repository's packages as PACKAGES, never as project references into src/:
it uses them exactly as any application does. The versions are in
CardsAndDiceDemo.BuildFrontend.csproj and CardsAndDiceDemo.Api.csproj
(WebPlatformPackageVersion, CardsAndDicePackageVersion). FOR NOW they are
UNPUBLISHED versions from a local folder of packages: restore with
RestoreAdditionalProjectSources naming that folder, for example

    dotnet build CardsAndDiceDemo.slnx -p:RestoreAdditionalProjectSources=<folder>

(there is no nuget.config and no package folder in the repository). They move
to the published versions before the sample is released. The frontend's
Cargo.toml names codebrix-gameengine and codebrix-gameengine-cardsanddice at
the versions those packages carry.


GIT
===
Everything the build writes ignores itself (frontend-built/ and the
frontend's build-output folders each hold their own .gitignore); the root
.gitignore covers bin/ and obj/.
