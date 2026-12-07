================================================================================
MAINTAINER-README: the GoddessTempleDiscovery sample (CodeBrix.WebPlatform.GameEngine)
For people (and AI coding agents) changing the sample under samples/GoddessTempleDiscovery
================================================================================

The libraries of this repository (src/, libs/, tests/, tools/ and the NuGet
packages) have their own maintainer file, MAINTAINER-README.txt at the
repository root. This file is about this sample only. How a
CodeBrix.WebPlatform application works (the frontend build, crate bundles, the
generated client, file sources) is in the AGENT-README.txt of the
CodeBrix.WebPlatform packages.

THE CULTURAL HERITAGE NOTE. README.md opens with Jeremy's Note on Cultural
Heritage and History, copied exactly from the desktop game's README, and every
Field Journal prints it (backend/GoddessTempleDiscovery.Journal/HeritageNote.cs,
copied exactly from the desktop game's Credits/HeritageNote.cs). Never
paraphrase it, never shorten it, never "fix" its spelling; a revision replaces
the text whole, in both places, from the desktop game.


PURPOSE AND SCOPE
=================
GoddessTempleDiscovery is the browser version of the desktop game of the same
name. The desktop game is publicly available in the CodeBrix.Samples
repository, https://github.com/ellisnet/CodeBrix.Samples (its
GoddessTempleDiscovery folder); it is the source the web version mirrors, and
it is never changed from here. The web version is a CodeBrix.WebPlatform
application:

  - the FRONTEND (frontend/) runs the game in WebAssembly on the game engine and
    the CardsAndDice add-on of this repository; its rules are the crate
    frontend/crates/goddesstemplediscovery-rules, which mirrors the desktop
    game's Rules library module by module;
  - the BACKEND (backend/) serves the frontend application, the game's art and
    fonts and the CardsAndDice artwork as FILE SOURCES (no controller of its
    own for them), and builds the Field Journal PDF from the record of a game
    the frontend sends.


THE RULES
=========
The rules of the repository root's maintainer file hold here too (no Node.js,
no JavaScript of ours, no shell scripts, stable releases only, 0 warnings).
For this sample:

  - THE DESKTOP GAME IS THE SOURCE. Rules, numbers, texts, art and the Field
    Journal's layout follow it; a change there is mirrored here, and the other
    way round. Preserve every diacritic; "Goddess", Her / She and "Holy Inanna"
    are capitalised as the desktop game has them.
  - THE ART IS COPIED BYTE FOR BYTE from the desktop game's Assets Art/ folder
    (with its ART-LICENSE.md, which here names this repository as the one
    whose license applies). Never edit a picture here alone.
  - THE FONTS ARE THE APPLICATION'S OWN. This sample is an application, and
    an application built on CodeBrix.WebPlatform may supply and use fonts of
    its own; the libraries and packages of this repository use and reference
    only fonts that ship in a CodeBrix.* NuGet package. The sample carries
    its fonts each with its licence file beside it: Merriweather, the
    font of the CodeBrix.Platform.Fonts.Merriweather package, taken byte for
    byte from that font repository, and Noto Sans Cuneiform, the
    application's own font, which no CodeBrix package carries (THE
    CUNEIFORM FONT, below). Every font file and licence file is kept byte
    for byte and never corrected against an upstream copy; the sample's
    .gitattributes keeps them out of the line-ending normalisation, because
    the Merriweather font repository commits its licence file with CRLF line
    endings. These fonts live in this sample only, never in a package.
  - NO ASP.NET outside backend/GoddessTempleDiscovery.Api: the assets and the
    journal projects are plain libraries.
  - THE RECORD COMES FROM A BROWSER: nothing in it is trusted. Every record is
    checked (FieldJournalValidator, against FieldJournalLimits) before a PDF is
    built from it.


LAYOUT
======
All paths are inside samples/GoddessTempleDiscovery.

  GoddessTempleDiscovery.slnx   the backend, its two libraries, their tests and
                                the build program (the repository's root
                                solution does NOT include it)
  README.md                     opens with the heritage note
  MAINTAINER-README.txt         this file
  THIRD-PARTY-NOTICES.txt       the fonts, the traced plates' sources, the
                                quotations in the card texts
  .gitattributes                keeps the font files exactly as copied
  backend/
    GoddessTempleDiscovery.Assets/
                                Art/<category>/<key>.svg and Art/ART-LICENSE.md;
                                Fonts/merriweather/ (Regular, Bold, Italic and
                                OFL.txt), Fonts/noto-sans-cuneiform/
                                (NotoSansCuneiform-Regular.ttf and
                                OFL-NotoSansCuneiform.txt). Everything below
                                Art/ and Fonts/ is
                                embedded, under its FILE NAME (below).
                                AssetFiles (every file by name), ArtCatalog (the
                                art by key), FontAssets (the fonts, and THE
                                CUNEIFORM SWITCH, HasCuneiformFont),
                                GoddessTempleFileSource (the file source).
                                References the platform's Core only.
    GoddessTempleDiscovery.Journal/
                                Contracts/ (THE WIRE CONTRACT of the record),
                                FieldJournalValidator and FieldJournalLimits,
                                JournalPdfBuilder (the PDF, made from the
                                record), CardText, HeritageNote,
                                Pdf/ (SvgToPdf, SvgPathToPdf, SvgPicture,
                                JournalFonts). References CodeBrix.PdfDocuments
                                and the assets project.
    GoddessTempleDiscovery.Api/ the one backend: Program.cs (the two Backend
                                calls, the policy, compressed file answers),
                                WireDeclarations.cs (the request marker and the
                                two file-source lines), Controllers/
                                JournalController.cs (api/journal),
                                Journal/JournalShelf.cs (the built journals,
                                kept for their downloads), Contracts/
                                FieldJournalTicket.cs
      frontend-built/           BUILD OUTPUT (it ignores itself): the built
                                frontend and the site's THIRD-PARTY-NOTICES.txt
  build/
    GoddessTempleDiscovery.BuildFrontend/
                                the build program: CardsAndDiceCrates.Register()
                                (which registers every bundle the game builds
                                on), the one frontend at the site root, the
                                platform's FrontendBuilder; the site's notices
                                from every bundle
  frontend/                     the frontend application (THE FRONTEND, below):
                                src/ (the Dioxus application: main, panes,
                                game, assets, files, journal, storage, web,
                                selftest), crates/goddesstemplediscovery-rules
                                (the rules, no dependency at all) and
                                crates/goddesstemplediscovery-game (the game on
                                the table, browser-free), Cargo.toml and its
                                Cargo.lock, Dioxus.toml, index.html,
                                tailwind.css, assets/favicon.ico. The build
                                program writes platform/, .cargo/, target/,
                                src/generated/ and assets/generated/ (build
                                output: each ignores itself)
  tests/
    GoddessTempleDiscovery.Assets.Tests/
                                the file source, the art and the fonts
    GoddessTempleDiscovery.Journal.Tests/
                                the PDF, the SVG drawing, the checks of the
                                record (real records pass, hostile ones do not);
                                Fixtures/ holds two real records written by the
                                rules crate for seeded games of computer teams
    GoddessTempleDiscovery.Api.Tests/
                                the journal shelf


THE FILE SOURCES
================
WireDeclarations.cs declares two, both open to everyone:

  goddess-temple   GoddessTempleFileSource (GoddessTempleDiscovery.Assets),
                   /api/file-sources/goddess-temple, generated Rust module
                   crate::generated::file_sources::goddess_temple
                     art/<category>/<key>.svg   image/svg+xml (the key is the
                                                art key of the rules crate's
                                                cards; the category is the
                                                gallery's: buildings, chrome,
                                                deco, deities, objects, plates,
                                                scenes, symbols)
                     art/ART-LICENSE.md         text/markdown
                     fonts/merriweather/Merriweather-Regular.ttf, -Bold.ttf,
                       -Italic.ttf              font/ttf
                     fonts/merriweather/OFL.txt text/plain
                   The frontend reads the list once (goddess_temple::list()) to
                   map an art key to its file name and category.
  cards-and-dice   CardsAndDiceFileSource (this repository's CardsAndDice
                   assets assembly), /api/file-sources/cards-and-dice, module
                   crate::generated::file_sources::cards_and_dice

Whole-file answers of a compressible type (the SVG art, the fonts, the lists)
are compressed as they are sent (Program.cs: CompressResponses =
FileAnswers).


THE FIELD JOURNAL
=================
A [WireFile] action answers GET and reads no body, so the record travels in
two steps:

  1. POST /api/journal with the record (Contracts/FieldJournalRecord, JSON,
     camelCase, the two enums by name; the generated journal::build(&record),
     which sends the request marker). The backend checks it - 400
     validation_failed with one message per field, the field named by its
     camelCase path (pages[3].entry.title) - builds the PDF and answers a
     FieldJournalTicket (id, file name, pages, length, how long it is kept).
     A body over FieldJournalLimits.MaximumRequestBytes is refused before it
     is read: 413 validation_failed ("The request is too large."), the
     standard problem body UsePlatformBackend writes for a request the server
     refuses while it is read below /api, noted at debug level only.
  2. GET /api/journal/{id}/pdf ([WireFile]; journal::download_url(&id), handed
     to the browser) answers the PDF as an attachment named
     "Goddess Temple Discovery - Field Journal yyyy-MM-dd.pdf", with
     Cache-Control: no-store; 404 not_found once it is no longer kept.

JournalShelf builds one journal at a time and keeps at most MaximumKept, each
for KeptFor; it lives in memory only.

THE RECORD is the rules crate's JournalRecord (GameEngine::journal_record(date)),
field for field where the journal prints the field: pages (entry, headline,
discovery card, season card), team names, scores, date (yyyy-MM-dd) and seed.
The discovery card's digNumber and points are the card's dig_number() and
points(). Send a discovery's byline WITHOUT " · with <team>": the PDF adds it,
as the desktop game does.

THE PDF follows the desktop game's JournalPdfBuilder: the same pages, texts,
art and fonts. Two differences, both because the backend has no raster
graphics library: the part of a picture that is drawn (the crop of the Deco
pieces) is worked out from its shapes (SvgToPdf.ContentBounds) instead of from
a raster; and a cuneiform line the PDF font system refuses is left out
instead of being drawn as outlines.


THE CUNEIFORM FONT
==================
The game sets its cuneiform lines in Noto Sans Cuneiform, as the desktop game
does. It is the application's own font: no CodeBrix font package carries it,
so the sample supplies it itself, as any CodeBrix.WebPlatform application may,
with its licence file beside it in backend/GoddessTempleDiscovery.Assets/:

    Fonts/noto-sans-cuneiform/NotoSansCuneiform-Regular.ttf
    Fonts/noto-sans-cuneiform/OFL-NotoSansCuneiform.txt   the font's licence

Both files are kept byte for byte, never corrected against an upstream copy
(this sample's .gitattributes keeps Fonts/ out of line-ending
normalisation). The font is part of this sample only, never of a package,
and no library of this repository uses or names it; THIRD-PARTY-NOTICES.txt
has its entry. The project embeds everything below Fonts/, the file source
serves it as fonts/noto-sans-cuneiform/..., and FontAssets.HasCuneiformFont
(the one switch) is true: the Field Journal registers the face, prints the
signs and names both fonts in its sources (a subset of it is embedded in the
PDF), and
the frontend - which finds the file in the goddess-temple list - composes the
cuneiform line on every card face, each sign a vector path from the font's
glyph outlines. Should the file be missing, the switch turns false by itself:
the signs are left out and their readings are still printed.


BUILDING AND RUNNING THE SAMPLE
===============================
What must be installed (the build program checks and tells you; it installs
nothing): the .NET 10 SDK; Rust with the WebAssembly target.

From samples/GoddessTempleDiscovery:

    dotnet run --project build/GoddessTempleDiscovery.BuildFrontend -- check
    dotnet run --project build/GoddessTempleDiscovery.BuildFrontend -- generate
    dotnet run --project build/GoddessTempleDiscovery.BuildFrontend -- build
    dotnet run --project build/GoddessTempleDiscovery.BuildFrontend -- run
        (build and run also with --debug)
    dotnet run --project build/GoddessTempleDiscovery.BuildFrontend -- serve

`run` starts the backend at http://localhost:5260/ (Ctrl+C stops it). The
backend alone, on the last build, from backend/GoddessTempleDiscovery.Api (its
folder is the content root, where frontend-built/ is):

    dotnet run -c Release --no-launch-profile --urls http://localhost:5260

Without a built frontend the backend still serves the API and the file
sources (it says so in its log). The backend and the libraries build with
plain dotnet (`dotnet build GoddessTempleDiscovery.slnx`; `dotnet test
--solution GoddessTempleDiscovery.slnx` runs the tests).

To look at a Field Journal by eye: GODDESSTEMPLE_DUMP_JOURNAL=<file.pdf> on
the journal tests writes the whole-game fixture's journal there.


THE PACKAGES
============
The backend references CodeBrix.WebPlatform.Backend, the assets project
CodeBrix.WebPlatform.Core and the build program
CodeBrix.WebPlatform.FrontendBuilder (and the host-tools package of the
machine), all at one platform version (WebPlatformPackageVersion, in the
three project files). The journal library references CodeBrix.PdfDocuments
(published).

THIS REPOSITORY'S CardsAndDice PACKAGE IS TAKEN AS A PACKAGE, never as a
project reference into src/, exactly as any application takes it (as
samples/CardsAndDiceDemo does): CodeBrix.WebPlatform.GameEngine.CardsAndDice.
ApacheLicenseForever at CardsAndDicePackageVersion, in the build program (for
CardsAndDiceCrates and, through its exact pins, the engine's, WebGpu,
Graphics, Animation and Audio bundles) and in the backend (for
CardsAndDiceFileSource, with ExcludeAssets="build;buildTransitive"). The
frontend's Cargo.toml names the crates those packages carry
(codebrix-gameengine, codebrix-gameengine-cardsanddice, dioxus, web-sys,
js-sys, wasm-bindgen, wasm-bindgen-futures) at the versions in their archives.

The platform and the CardsAndDice versions are published versions, from
nuget.org only: there is no local package feed (no nuget.config, no folder of
local .nupkg files and no RestoreAdditionalProjectSources). Set a version only
once nuget.org serves it.


THE FRONTEND
============
A Dioxus application in Rust compiled to WebAssembly; the panes are Dioxus
components over the game canvas, the table is drawn by the game engine.

  src/main.rs    the application: the panes' state (Ui, signals), the page's
                 parts (the GameHost, the CardsAndDice artwork store and its GPU
                 layer under the engine's), the loop that carries what the game
                 reports into the panes every animation frame, the keys of the
                 panes (Escape closes what is on top; J the Field Journal;
                 Left/Right/PageUp/PageDown page the gallery), the log sink
  src/panes.rs   EVERY PANE of the desktop game (MainPage.xaml): title, setup,
                 prologue, play (MENU over the table), epilogue, the Final
                 Edition, How to Play, the history, credits (the heritage note
                 verbatim), the Field Journal, the settings, the gallery (24 a
                 page, a picture large) and the newspaper inspector (four
                 layouts by the card's kind, the countdown bar, KEEP READING)
  src/game.rs    the engine's Game: the game crate's driver and session on the
                 CardsAndDice attachment, the HUD painted around the table, the
                 HUD buttons held on the press and acting on the release, the
                 table's keys, the paper rustle
  src/assets.rs  LOADING: the file list (THE CUNEIFORM SWITCH), the three
                 Merriweather faces (to the engine for the HUD, and as glyph
                 sources for the faces), every art picture, the CardsAndDice
                 catalog, back, dice and sounds; THE CARD FACES composed and read
                 a few per frame (12 ms of each frame) while the bar fills; the
                 HUD's Deco pieces and the panes' chrome cropped to their drawn
                 part
  src/files.rs   the generated file-source client: goddess_temple (art, fonts)
                 and cards_and_dice (catalog, backs, dice, sounds)
  src/journal.rs EXPORT PDF: the rules crate's JournalRecord into the generated
                 contract types, journal::build, then journal::download_url
                 (the byline goes without " · with <team>": the backend adds it)
  src/storage.rs the settings' LOCAL STORAGE, every access guarded
  src/selftest.rs THE SELF-TEST (below)

The game crate (crates/goddesstemplediscovery-game) mirrors the desktop game's
Game library: session/ queue (TableSession, PresentationQueue, the dice forced
to the rules engine's values through the table's roll_to), layout
(TableLayout), composer + text + svg (CardFaceComposer, VectorText,
SvgInliner: every letter a VECTOR PATH from the glyph outlines of a
GlyphSource - in the browser codebrix_webgpu::text over Merriweather, in the
host tests a stand-in), cards (CardPalette, CardText), hud (HudPainter),
controls (PlayerControls, Narrator), driver (GoddessTempleGameHost without the
window: pacing, input, what the panes show), views (CardViews), settings
(SettingsService as key/value text), setup (the seats), screens (the panes'
texts; screens_text.rs is GENERATED from the desktop's MainViewModel.Screens.cs
and Credits/HeritageNote.cs, byte for byte - edit the desktop source and
generate again, never the file). It is host-tested:

    cd frontend/crates/goddesstemplediscovery-game
    cargo test --offline

(after the build program's `generate`: the frontend's .cargo/config.toml, one
folder up, gives cargo the vendored crates). Its golden games
(driver::golden, GOLDEN_2718 and GOLDEN_1913) pin the outcome of the desktop
autoplay's seats on the game's own content; the self-test plays seed 2718 on
the animated table and compares.

THE TABLE is a fixed 1280 x 800 playfield, letterboxed (it does not widen
with the window). The start action: the
title's first click or tap starts the engine and the sound (one user action
starts both, as the browser requires) (GameHost::start_now from the title's click handler).

THE PANES' TEXTS are the desktop's, byte for byte, with these exceptions, which
say what the web sample is: the Credits items "The fonts" (adding that the
backend serves the fonts) and "The table" (naming the CardsAndDice package of
this repository), the art's license line (which names no repository), the
journal's status line after EXPORT PDF ("Downloading ...":
the browser saves the file; there is no OPEN FOLDER on the web).


LOCAL STORAGE
=============
The settings and the last setup are kept in the browser's local storage under
these keys, every one starting "GoddessTempleDiscovery.": SoundEnabled,
ReducedMotion, AnimationSpeed, RevealComputerDiscoveries,
HumanHeadlinesAutoDismiss, HumanHeadlinesSeconds, ComputerHeadlinesAutoDismiss,
ComputerHeadlinesSeconds, TurnsPerSeason, Difficulty, LastSeats (a JSON array of
seats, each with TeamName, TeamProfileId, EmblemProfileId, IsComputer and
Temperament). Each key's type, default and range is documented on its constant
in the game crate's settings.rs. A browser that refuses local storage gives the
defaults and keeps nothing; the game plays on.


THE SELF-TEST
=============
http://localhost:5260/?selftest plays an unattended walkthrough (EMPTIES the
game's local storage first: never open it in the profile you play in). It
needs a driver for the real input: headless Chrome over its debugging
protocol answering the page's "ACTION click X Y" / "ACTION right-click X Y" /
"ACTION tap X Y" console lines with Input.dispatchMouseEvent / TouchEvent (the
engine repository's work folder has the scratch driver; it lives outside the
repository). The checks: every face composed (count, size limit, SVG reader
reports), the title's texts, the start action, the setup by clicks, a whole
seeded game of four computer teams on the animated table against the golden
game, the Final Edition, the journal and its filter, EXPORT PDF (a real PDF
from the backend, and the download), the heritage note verbatim, How to Play
and the history, the gallery's paging, a human turn by real clicks (ROLL,
recruit and dig when the dice allow, PUBLISH offered only when a report is
legal, END TURN by a touch tap), the newspaper on a right click and on its
countdown, the journal's CLOSE by a tap, the settings written to local
storage; then the
page reloads itself (?selftest=after-reload) and checks that they are read
back. The page's title ends "DONE n passed, m failed". The whole game of the
walkthrough plays at 3x on the animated table and takes about nine minutes; the
walkthrough about eleven.


GIT
===
Commit the frontend's Cargo.lock once there is one. Everything the build
writes ignores itself (each build-output folder holds its own .gitignore);
the root .gitignore covers bin/ and obj/.


CODING CONVENTIONS
==================
C#: as the repository root's maintainer file says (no nullable annotations, no
implicit usings, file-scoped namespaces, XML doc comments on everything
public; tests xUnit v3 with SilverAssertions). Rust: doc comments on every
item.


================================================================================
END OF MAINTAINER-README
================================================================================
