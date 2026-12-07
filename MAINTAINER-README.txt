================================================================================
MAINTAINER-README: CodeBrix.WebPlatform.GameEngine
Notes for people and agents MAINTAINING this repository - not for package
consumers
================================================================================

If you are CONSUMING a NuGet package, stop reading and open AGENT-README.txt
(the GameEngine package) or
src/CodeBrix.WebPlatform.GameEngine.CardsAndDice/AGENT-README.txt (the
CardsAndDice package) instead. Everything below is about the repository
itself: how it is laid out, how it builds, how it is tested, how it is
packaged, and the conventions the source follows.


PURPOSE AND SCOPE
=================
This repository produces two NuGet packages, built and published together
under one version, each bringing a crate bundle to a CodeBrix.WebPlatform
frontend:

    PackageId:  CodeBrix.WebPlatform.GameEngine.ApacheLicenseForever
    Assembly:   CodeBrix.WebPlatform.GameEngine
    Project:    src/CodeBrix.WebPlatform.GameEngine/CodeBrix.WebPlatform.GameEngine.csproj
    Carries:    the first-party crate codebrix-gameengine and the third-party
                crates of its crate set, in one archive, and their generated
                notices; GameEngineCrates.Register() registers them after the
                bundles they build on.
    Depends on: Core, WebGpu, WebGpu.Graphics, Audio (exact pins)
    Consumer documentation: AGENT-README.txt (repo root)

    PackageId:  CodeBrix.WebPlatform.GameEngine.CardsAndDice.ApacheLicenseForever
    Assemblies: CodeBrix.WebPlatform.GameEngine.CardsAndDice and
                CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets (packed in)
    Project:    src/CodeBrix.WebPlatform.GameEngine.CardsAndDice/CodeBrix.WebPlatform.GameEngine.CardsAndDice.csproj
    Carries:    the first-party crate codebrix-gameengine-cardsanddice (and
                the third-party crates only it needs - none today), in one
                archive, and their generated notices; the assets assembly for
                the backend; CardsAndDiceCrates.Register() registers the
                engine's and the Animation package's bundles, then its own.
    Depends on: Core, the GameEngine package (same build), WebGpu.Animation
                (exact pins)
    Consumer documentation: src/CodeBrix.WebPlatform.GameEngine.CardsAndDice/AGENT-README.txt

    License:    Apache-2.0 (both)

The repository follows the model of CodeBrix.WebPlatform.Audio (one
crate-carrying package) and CodeBrix.WebPlatform.WebGpu (several packages in
one repository, the second pinning the first through a project reference);
those repositories' MAINTAINER-README.txt files are the fuller account of the
shared machinery. What is particular to this repository is written here.


THE RULES OF THE PACKAGES
=========================
  - EXACT PINS, ONE CORE. Every reference a packed project makes to another
    CodeBrix.WebPlatform package is exact (Version="[x.y.z.w]"), and the
    versions are written in ONE place, FamilyVersions.props (THE FAMILY'S
    PACKAGES). THE ONE-CORE RULE: the WebGpu family release and
    the Audio release used together pin the same Core, the Core this
    repository pins (LibraryChecker, group "platform", checks it from the
    referenced assemblies).
  - ONE VERSION FOR BOTH PACKAGES. The CardsAndDice project references the
    GameEngine project; ExactProjectReferencePins.targets makes that pack as
    an exact dependency on the GameEngine package of the same build.
  - NO ASP.NET IN src/ OR libs/: no Microsoft.AspNetCore.App
    framework reference, no Web SDK, no Microsoft.AspNetCore.* package
    (LibraryChecker, group "no-aspnet"; the package-contents tests check that
    neither packed nuspec declares a framework reference). Tests and samples
    may use ASP.NET for their backends.
  - THE DEPENDENCY RULES (LibraryChecker, group "family"): the engine library
    references Core, WebGpu, Graphics and Audio only (never Animation); the
    CardsAndDice library Core, Animation, the engine and the assets projects;
    the assets assembly Core only. The first-party crates name, of the
    codebrix-* crates, only those of the packages their package depends on
    and the platform's types crate.
  - THE MASTER-COPY RULE: a crate a package upstream of this one provides is
    always that package's copy, never taken from crates.io (VENDORED
    SNAPSHOTS).
  - LICENCE RULE. Everything a developer clones from this repository is
    available under Apache-2.0 or a more permissive licence. The allowlist in
    tools/licensing/license-allowlist.json is the owner's file: only he edits
    it.
  - NOTHING IS DOWNLOADED at build or test time (NuGet restore excepted). No
    Node.js, no JavaScript of ours, no shell scripts, no GitHub workflow
    files, no nuget.config and no feed folder in the repository.


REPOSITORY LAYOUT
=================
    src/CodeBrix.WebPlatform.GameEngine/     the engine library (packable)
      GameEngineCrates.cs                    the registration call, the paths,
                                             the notices, the identity
      InternalsVisibleTo.cs                  the grant to the test project
      FamilyVersions.props                   the versions of the other
                                             CodeBrix.WebPlatform packages
                                             (imported; never packed)
      ExactProjectReferencePins.targets      makes a project reference pack as
                                             an exact pin (imported by the
                                             CardsAndDice project; never packed)
      GameEngineCratesArchive.targets        the archive writer of BOTH
                                             packages (an inline MSBuild task;
                                             never packed)
      buildTransitive/CodeBrix.WebPlatform.GameEngine.ApacheLicenseForever.targets
                                             copies gameengine-crates/ beside a
                                             consuming program
      Rust/gameengine-crates/                THE CRATE SET (Cargo.toml, its
                                             Cargo.lock, an empty src/lib.rs,
                                             .cargo/config.toml pointing cargo
                                             at ../vendor, offline)
      Rust/vendor/                           the vendored crates: private
                                             copies of their masters
      Rust/codebrix-gameengine/              THE FIRST-PARTY CRATE
      Rust/vendoring/<library>/              UPGRADE-README.txt per library
      Rust/notices/                          notices-header-GameEngineCrates.txt
                                             (hand-written) and
                                             THIRD-PARTY-NOTICES-GameEngineCrates
                                             .txt (generated)

    src/CodeBrix.WebPlatform.GameEngine.CardsAndDice/
                                             the CardsAndDice library
                                             (packable); the same shape:
                                             CardsAndDiceCrates.cs,
                                             AGENT-README.txt (this package's
                                             guide), buildTransitive/, and
                                             Rust/cardsanddice-crates,
                                             Rust/codebrix-gameengine-cardsanddice,
                                             Rust/notices (no vendor folder while
                                             the set names no crate)
    src/CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets/
                                             the assets assembly, packed into the
                                             CardsAndDice package (not packable
                                             on its own)

    libs/CodeBrix.WebPlatform.GameEngine.LibraryChecker/
                                             the maintainer tool (THE
                                             MAINTAINER TOOL). Not packable.

    tests/CodeBrix.WebPlatform.GameEngine.Tests/
                                             the engine library's tests: the
                                             registration, the archive, what the
                                             package carries, and the
                                             real-materialize tests (Materialize/)
    tests/CodeBrix.WebPlatform.GameEngine.Tests.SampleBackend/
                                             the fixture backend the materialize
                                             tests read (never run)
    tests/CodeBrix.WebPlatform.GameEngine.CardsAndDice.Tests/
                                             the CardsAndDice library's tests,
                                             and the crate's offline cargo builds
    tests/CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets.Tests/
                                             the assets assembly's tests
    tests/CodeBrix.WebPlatform.GameEngine.LibraryChecker.Tests/
                                             the maintainer tool's tests

    tools/licensing/license-allowlist.json   the approved licences (the
                                             owner's file)

    samples/                                 the sample games and demos, each
                                             with its own solution (NOT in the
                                             root solution)

    CodeBrix.WebPlatform.GameEngine.slnx     the solution: the three library
                                             projects, the maintainer tool and,
                                             in the Tests folder, every test
                                             project and the fixture backend;
                                             its Solution Items folder carries
                                             .gitignore, AGENT-README.txt,
                                             EXTRAS-README.txt, global.json,
                                             icon-codebrix-128.png, LICENSE,
                                             MAINTAINER-README.txt,
                                             README-INDEX.txt, README.md and
                                             THIRD-PARTY-NOTICES.txt

    global.json                              pins the .NET SDK (the family's
                                             file for this repository family)
                                             and selects the
                                             Microsoft.Testing.Platform test
                                             runner

    .gitattributes, .gitignore               LF line endings everywhere; binary
                                             files declared binary; see GIT AND
                                             THE VENDORED FOLDERS

    AGENTS.md, CLAUDE.md, .clinerules, .cursorrules,
    .cursor/rules/agent-readme.mdc, .windsurfrules,
    .github/copilot-instructions.md, .junie/guidelines.md
                                             the AI-agent pointer stubs; all
                                             point at README-INDEX.txt


BUILDING
========
    dotnet restore CodeBrix.WebPlatform.GameEngine.slnx
    dotnet build   CodeBrix.WebPlatform.GameEngine.slnx
    dotnet build   --configuration Release CodeBrix.WebPlatform.GameEngine.slnx

Every family package the repository pins is published, from nuget.org. A
family release that is not yet on nuget.org is restored from a local folder of
its packages, named on the command line (never in the repository):

    dotnet build CodeBrix.WebPlatform.GameEngine.slnx -p:RestoreAdditionalProjectSources=<folder>

The build must report 0 warnings and 0 errors. Target framework: net10.0 only;
never retarget. global.json pins the SDK the CodeBrix.WebPlatform family
builds with; keep it as it is unless the whole family moves together.
GenerateDocumentationFile is ON: fix CS1591 at the source, never NoWarn.

THE CRATE ARCHIVES. Each library writes its archive with the task of
GameEngineCratesArchive.targets (the one place the task lives):
obj/gameengine-crates/gameengine-crates.zip and
obj/gameengine-cardsanddice-crates/gameengine-cardsanddice-crates.zip. Each
holds the name-version folders at its top and nothing else: every vendored
crate byte for byte, and the first-party crate in VENDORED FORM (folder
<name>-<version> from its Cargo.toml, its files except target/, .cargo/ and
Cargo.lock, and a GENERATED .cargo-checksum.json with "package":null). THE
ARCHIVES ARE DETERMINISTIC: ordinal path order, one fixed time stamp, no file
permissions. They are written incrementally: only when a file of the vendor
folder or the first-party crate, the crate set's lock, the project file or the
task's file is newer than the archive. Each archive and its generated notices
are packed under tools/<folder>/ and copied to the output folder (for project
references) and, in a consuming project, by the package's buildTransitive
targets with CopyToOutputDirectory IfDifferent - not PreserveNewest, which
would keep the newer archive of a later package when a program moves to an
OLDER version. The folder names gameengine-crates/ and
gameengine-cardsanddice-crates/ are contracts.

A CHANGED CRATE AT AN UNCHANGED VERSION IS NOT RECOMPILED by a frontend's cargo
target folder that already built it (every archive entry has the same time
stamp, and cargo takes a vendored name and version as fixed): raise the
crate's version, or delete its compiled files from the frontend's target
folder.

`dotnet build` compiles no Rust: the library projects exclude Rust/ from their
items. The crates are built with cargo, OFFLINE, against a MATERIALIZED
FRONTEND (the real-materialize tests do it on every run, TESTING), because a
first-party crate may name crates that come from other packages' bundles and
the platform's patch table. codebrix-gameengine names codebrix-webgpu,
codebrix-webgpu-graphics, codebrix-audio, dioxus, web-sys and the platform's
types crate (all wasm32-only dependencies) and roxmltree, flate2 and ruzstd
(every target), so cargo cannot even RESOLVE it from this repository alone. By
hand, take a frontend materialized by the FrontendBuilder of the Core pin with
the WebGpu, Graphics and Audio bundles registered AND this package's own
(GameEngineCrates.Register() from this repository's build: ruzstd and
twox-hash are in no other bundle), so that its platform/vendor holds every
crate the engine names (the engine itself is built from this repository's
folder),
and point cargo at it on the command line, from the repository root (nothing
is written into the repository but the crate's git-ignored Cargo.lock):

    F=<that frontend's folder>
    C="--config source.crates-io.replace-with=\"v\" --config source.v.directory=\"$F/platform/vendor\" --config patch.crates-io.codebrix-webplatform-types.path=\"$F/platform/codebrix-webplatform/types\""
    M=src/CodeBrix.WebPlatform.GameEngine/Rust/codebrix-gameengine/Cargo.toml
    CARGO_TARGET_DIR=<a folder outside the repository> cargo test --offline $C --manifest-path $M
    CARGO_TARGET_DIR=... cargo build --offline $C --manifest-path $M --target wasm32-unknown-unknown
    CARGO_TARGET_DIR=... cargo clippy $C --offline --manifest-path $M --target wasm32-unknown-unknown
    CARGO_TARGET_DIR=... cargo clippy $C --offline --manifest-path $M --all-targets

(`cargo clippy` takes the --config switches AFTER the word clippy.) Each must
report no warning. THE HOST BUILD COMPILES ONLY roxmltree and memchr, flate2
(with miniz_oxide, adler2, simd-adler32, crc32fast and cfg-if) and ruzstd
(with twox-hash) besides the crate: every module but src/browser/ is browser-free and host-tested, and
so is src/browser_support/, the browser module's own decisions (the render
plan of the renderer contract, the gamepad snapshot from the browser's
numbers, key claiming, the sound bridge's instance table, arithmetic and the
back-off of failing streams, links, frame times and the canvas geometry, the
audio tick per engine, the text raster size and the consistent plan over the
glyph atlas, user activation and the wake lock's state, the pixel-frame host),
which the browser module only carries out with web-sys and the canvas,
graphics and audio crates. What only a browser can show - pixels read off a
real canvas for every blend and a premultiplied target, a host mounted again,
the opener, the wake lock, the fullscreen refusal, focus leaving the canvas,
the music pause - is the GameEngineDemo sample's self-test (its
MAINTAINER-README). A game's crate that names codebrix-gameengine is built the same
way (with a patch line for codebrix-gameengine when it names it by version).

THE CardsAndDice CRATE names codebrix-gameengine by VERSION (and, for wasm32,
codebrix-webgpu-animation and the platform's types crate), so its builds take
a frontend materialized with CardsAndDiceCrates.Register() (the Animation
bundle with the others) and one more switch that points the engine's name at
this repository's folder:

    E=src/CodeBrix.WebPlatform.GameEngine/Rust/codebrix-gameengine
    CV="$C --config patch.crates-io.codebrix-gameengine.path=\"$PWD/$E\""
    M=src/CodeBrix.WebPlatform.GameEngine.CardsAndDice/Rust/codebrix-gameengine-cardsanddice/Cargo.toml
    CARGO_TARGET_DIR=... cargo test --offline $CV --manifest-path $M
    CARGO_TARGET_DIR=... cargo build --offline $CV --manifest-path $M --target wasm32-unknown-unknown

Use a target folder of its own for each crate copy you build: two copies of a
crate of one name and version in one target folder make cargo reuse the
wrong test binary. Each run writes the crate's git-ignored Cargo.lock.


TESTING
=======
    dotnet test --solution CodeBrix.WebPlatform.GameEngine.slnx

or one project:

    dotnet test --project tests/CodeBrix.WebPlatform.GameEngine.Tests/CodeBrix.WebPlatform.GameEngine.Tests.csproj

THE TEST RUNNER IS Microsoft.Testing.Platform (MTP), selected by the "test"
section of global.json. Keep it - without it `dotnet test` falls back to the
VSTest bridge, which xUnit v3 no longer supports on the .NET 10 SDK. If
`dotnet test --solution` reports that zero tests ran, run a test assembly
directly (dotnet tests/<project>/bin/Debug/net10.0/<project>.dll) and read its
counts. The test projects are xUnit v3 (xunit.v3, xunit.runner.visualstudio
and Microsoft.NET.Test.Sdk) with SilverAssertions. No coverage collector is
referenced. No network is needed.

GameEngine.Tests: the registration (the engine's bundle after the WebGpu,
Graphics and Audio bundles; again changes nothing), the identity against the
project file and the crate's Cargo.toml, the paths, the messages for a missing
archive and missing notices, the archive (only name-version folders; the
vendor folder byte for byte plus codebrix-gameengine and nothing else; the
generated checksum file; path order and one time stamp), what the package
carries (PackageContentsChecks.cs: the documents, the archive and notices,
the buildTransitive targets with IfDifferent, the exact pins of the four
dependencies and nothing else, no framework reference, no Web SDK - and the
newest built .nupkg, opened: its entries, its four exact dependencies and NO
framework reference in its nuspec).

THE REAL-MATERIALIZE TESTS (GameEngine.Tests, Materialize/) run the platform's
own PlatformFrontend.MaterializeAsync with GameEngineCrates.Register() called,
against the REAL platform archive, the REAL WebGpu, Graphics and Audio
archives and this package's archive, OFFLINE. ONE frontend is materialized in
a temporary folder (its Cargo.toml names the platform's shared crate,
codebrix-gameengine at its version and dioxus at the version the crate names,
as a frontend that shows the game canvas does; its main.rs is
Materialize/frontend-main.rs: a small game on the public API, with the game
host, the GameCanvas component, fonts, images, asynchronous loading, the sound
bridge and a streamed track registered with the stream helper). The tests check the reported bundles, the
added and shared crates (the engine's bundle adds codebrix-gameengine and its
own ruzstd and twox-hash; every other crate is shared), the vendor folder (one folder per crate of all the archives),
the cargo configuration, a second Materialize that rewrites nothing,
`cargo metadata --offline` (one copy of the platform's types crate, the
frontend's own, for codebrix-gameengine), `cargo check --offline --target
wasm32-unknown-unknown` of the frontend without a warning from the crate, and
`cargo test --offline` of the crate's own unit tests on the host from the
materialized vendor folder. The cargo tests are skipped, with the reason, on a
machine without cargo or the wasm32 target. A new part of the crate's public
API gets a use in frontend-main.rs.

CardsAndDice.Tests: the same for the CardsAndDice package (its registration
after the engine's and the Animation bundles; an archive that carries no crate
an upstream package provides; the assets assembly and its documentation in
lib/net10.0 of the built package; three exact dependencies, the engine's at
the version of the same build; no framework reference), and its own
REAL-MATERIALIZE tests (Materialize/): CardsAndDiceCrates.Register() against
the real platform, WebGpu, Graphics, Audio and Animation archives and this
repository's two archives, offline - the bundles reported,
codebrix-gameengine-cardsanddice the only crate its bundle adds, `cargo
metadata` resolving the engine and Animation crates from the vendor folder, a
wasm32 `cargo check` of a frontend that uses the crate (Materialize/
frontend-main.rs) and the crate's host `cargo test`, each without a warning.
CardsAndDice.Assets.Tests: the assets assembly's identity and that
it references the platform's Core and the base class library only.

The LibraryChecker tests run the checks on small made-up trees and the whole
gate against this repository, group by group (they need cargo, offline).


THE SAMPLES AND THE BROWSER PROOF. The browser module is proven only in a
browser, and that is the samples' work. Each sample is a whole
CodeBrix.WebPlatform application under samples/<name>/ with its own .slnx
(NOT in the root solution), its own README.md and MAINTAINER-README.txt (the
commands, the layout, its self-test), and its own THIRD-PARTY-NOTICES.txt for
the files it copies; each takes this repository's packages as PACKAGES (never
a project reference into src/), at the versions in its project files:
  GameEngineDemo          one page and one small game per feature group of
                          the engine, sample games (a platformer on a Tiled
                          map, a slider, a coordinate-system test, a particle
                          test) and a SELF-TEST page that runs every check;
                          http://localhost:5270/
  BrixInvaders            the arcade game adapted from the .NET engine's
                          desktop sample: keyboard, two gamepad profiles,
                          touch controls, streamed music, settings and high
                          scores in local storage; a two-part self-test;
                          http://localhost:5250/
  CardsAndDiceDemo        the CardsAndDice package whole (seven tables, the one
                          backend line serving the artwork) and its unattended
                          walkthrough; http://localhost:5280/
  GoddessTempleDiscovery  a cards-and-dice board game on the engine and the
                          CardsAndDice package, with Dioxus panes over the
                          canvas and a PDF Field Journal from the backend;
                          http://localhost:5260/
From a sample's folder: `dotnet run --project build/<name>.BuildFrontend --
run` (check, generate, build, run, serve; --debug for a faster debug build);
the packages they pin are published, from nuget.org (a sample that takes a
package not yet on nuget.org restores with
-p:RestoreAdditionalProjectSources=<folder>). After taking a new package at an UNCHANGED crate
version, delete the frontend's cached build of that crate
(frontend/target/**/build/codebrix-gameengine*) before building again.

THE SELF-TESTS run in HEADLESS CHROME with real WebGPU and REAL INPUT: the
page asks for what only a user can do with console lines "ACTION ..."
(clicks, keys, taps, swipes, pinches, hiding the page, another tab), and a
DRIVER answers each over Chrome's debugging protocol (Input.dispatchMouseEvent,
dispatchKeyEvent, dispatchTouchEvent with touch emulation, Target.createTarget
/ activateTarget), so that the browser treats it as the user's - the start
action, the sound and fullscreen depend on that. The page writes one PASS or
FAIL line per check and ends with the title "DONE n passed, m failed"; the
driver also collects every console warning and error, exception and failed
request. THE DRIVER IS NOT IN THE REPOSITORY (the family keeps no scripts in
its repositories): any CDP driver that answers the ACTION lines will do; the
one used is a small program kept outside the repository. On a Linux laptop
with a GPU, headless Chrome needs real WebGPU over Vulkan and a window tall
enough for the canvas:

    google-chrome --headless=new --use-angle=vulkan --enable-features=Vulkan \
        --enable-gpu --window-size=1280,1000 --remote-debugging-port=<port> \
        --user-data-dir=<an empty folder> about:blank

(BrixInvaders also needs --host-resolver-rules so that its Kenney link does
not reach the internet; its MAINTAINER-README has the line). Gamepads are
tested at the engine's seam with its simulated source: headless Chrome has
no game controller.

WHAT IS AND IS NOT PROVEN. Only GOOGLE CHROME ON LINUX was run (headless, on
the development laptop, through the self-tests above). NOT run: Edge, Firefox
(which has no WebGPU: it should show the "WebGPU is not available" message),
Safari or any other browser or system; a REAL game controller and REAL rumble
(rumble in Chrome and Edge with default settings is believed, not proven);
pointer lock (headless Chrome never locks); a lost GPU device on real
hardware. How anything looks or sounds is not judged by any test; that is for
a person on the samples' pages.

THE MAINTAINER TOOL
===================
libs/CodeBrix.WebPlatform.GameEngine.LibraryChecker (assembly LibraryChecker)
is this repository's licence and vendoring gate, on the model of the Audio and
WebGpu repositories' tools, for both packages. It runs from the repository:

    dotnet run --project libs/CodeBrix.WebPlatform.GameEngine.LibraryChecker
    dotnet run --project libs/CodeBrix.WebPlatform.GameEngine.LibraryChecker -- <group>
    dotnet run --project libs/CodeBrix.WebPlatform.GameEngine.LibraryChecker -- notices --write
    dotnet run --project libs/CodeBrix.WebPlatform.GameEngine.LibraryChecker -- revendor --plan [gameengine|cardsanddice]
    dotnet run --project libs/CodeBrix.WebPlatform.GameEngine.LibraryChecker -- revendor [gameengine|cardsanddice] [--offline] [--update]

It references FrontendBuilder (the platform's crate archive, its lock and its
shared crate) and the WebGpu, Graphics, Animation and Audio packages, all at
the versions of FamilyVersions.props: their buildTransitive targets copy their
crate archives beside the tool, and those archives are the MASTERS of the
crates they provide. Its check groups:

    no-node      nothing of ours uses Node.js outside samples/ and the
                 vendored crates
    no-aspnet    nothing under src/ or libs/ references ASP.NET (the
                 MSBuild files read: *.csproj, *.props, *.targets)
    vendor       each package's vendor folder holds exactly the crates its set
                 derives (GameEngine: every crate of its lock; CardsAndDice:
                 the crates of its lock no upstream package provides), every
                 file as its checksum file records it, each crate IDENTICAL TO
                 ITS MASTER where an upstream package provides its name and as
                 crates.io published it only where none does; git ignores no
                 vendored file; no GitHub workflow files
    platform     THE STRICT RULE for each vendor folder against the platform's
                 archive; the browser binding crates a first-party crate names
                 are the platform's versions (and, for the GameEngine package,
                 named by its set and vendored); every package project pins
                 Core to the platform version compared against; THE FAMILY
                 PINS: WebGpu, Graphics, Audio (engine) and Animation
                 (CardsAndDice) pinned exactly at the versions the tool's
                 masters come from, and every one of those packages built
                 against the same Core
    first-party  codebrix-gameengine and codebrix-gameengine-cardsanddice are
                 ours (Apache-2.0, publish = false, names no other crate has),
                 every dependency at an exact version the vendored crates or
                 the package's masters carry (the masters' archives hold their
                 own first-party crates, such as codebrix-webgpu, in vendored
                 form); the platform's shared crates at exactly the version of
                 the referenced FrontendBuilder; the CardsAndDice crate may
                 name codebrix-gameengine at its manifest's version
    family       THE DEPENDENCY RULES (THE RULES OF THE PACKAGES)
    web-sys      the web-sys features each first-party crate names, and which
                 of them are among the platform's RELEASED web-sys features
                 (the list the platform ships, read from the FrontendBuilder
                 assembly by reflection; the platform's web-sys patch). A released
                 declaration is used by naming its cargo feature - never
                 --cfg=web_sys_unstable_apis, never a binding of the crate's
                 own (the engine's rumble: GamepadHapticActuator,
                 GamepadEffectParameters, GamepadHapticEffectType; its wake
                 lock: WakeLock, WakeLockSentinel, WakeLockType)
    licenses     per package: the crates compiled into a wasm32 application
                 against the "everywhere" tier, every crate of the set against
                 the vendored tier, the crate folders scanned for undeclared
                 licence files; every vendored crate audited
    notices      per package: the generated notices are the header plus what
                 the audit produces (`notices --write` regenerates them); the
                 header and the generated file state that the first-party crate
                 is ours under Apache-2.0 and name every crate the set chooses
                 by name; the project packs the file beside its archive
    documents    every path README-INDEX.txt lists exists; the root
                 THIRD-PARTY-NOTICES.txt points at both generated notices and
                 names every crate a set chooses by name

Exit code 0 when every check passes, 1 when one fails, 2 for a usage error.
Run it before every commit that touches a crate set, a vendor tree, a
first-party crate's manifest, the notices or FamilyVersions.props.

`revendor` re-takes the vendored crates under THE MASTER-COPY RULE, in chain
order (the GameEngine set first: its vendor folder is a master of the
CardsAndDice set). The masters, furthest upstream first:
    GameEngine:    the platform -> WebGpu -> Graphics -> Audio
    CardsAndDice:  the platform -> WebGpu -> Graphics -> Audio
                   -> the GameEngine package (its vendor folder) -> Animation
A crate an upstream package provides is copied from that package's archive,
byte for byte, and NEVER fetched from crates.io; only crates no master
provides are fetched (in scratch folders outside the repository, with a cargo
home of their own; a requirement a master's version does not meet stops the
run before anything is downloaded). --offline runs cargo offline throughout,
which is enough while every crate a set needs is in a master or already in
its vendor folder (today ruzstd and twox-hash are the GameEngine set's only
crates from crates.io; a revendor that keeps their versions copies nothing
new and so runs offline as well). A vendor folder already identical to its source is left untouched; a
lock is rewritten only when it differs. `revendor --plan` prints, from the
current locks and without running cargo, where each crate would come from -
run it first. A master archive stores no file permissions, so a crate copied
fresh from one loses executable bits (git shows a mode change); folders that
are already identical are never touched.

WHEN THE GATE REJECTS A LICENCE: never add a licence to the allowlist (the
owner's file); drop the crate or the feature that brings it, or take it to the
owner.


PACKAGING AND PUBLISHING
========================
GeneratePackageOnBuild is true for both libraries, so every build emits fresh
.nupkg files (src/<library>/bin/<Configuration>/). Versioning is the CodeBrix
date-stamped scheme, computed in each project from System.DateTime.UtcNow as
1.<years-since-base>.<day-of-year>.<minute-of-day> (not SemVer; two builds in
one UTC minute give the same version - never publish two packages from one
minute). Each library computes its version when it is evaluated; the
CardsAndDice package's pin on the GameEngine package is the version the
GameEngine project had in the same build, so publish the two packages of ONE
build together. The registration classes read their package version from the
assembly.

The GameEngine package ships: its assembly and XML documentation, the icon,
README.md, AGENT-README.txt (repository root), THIRD-PARTY-NOTICES.txt (root),
tools/gameengine-crates/gameengine-crates.zip and
THIRD-PARTY-NOTICES-GameEngineCrates.txt, and its buildTransitive targets.
The CardsAndDice package ships: its assembly and the assets assembly with
their XML documentation (lib/net10.0), the icon, README.md, its OWN
AGENT-README.txt (from its project folder), THIRD-PARTY-NOTICES.txt (root),
tools/gameengine-cardsanddice-crates/ (archive and notices) and its
buildTransitive targets. MAINTAINER-README.txt, EXTRAS-README.txt and
README-INDEX.txt are repo-only. Look in each nuspec: exact dependencies, no
frameworkReferences.

Never publish a package built without its crates or its generated notices:
run the gate first and look inside the .nupkg files. Publish after the family
packages they pin are on nuget.org. Jeremy publishes the packages; agents
never publish.


THE FAMILY'S PACKAGES
=====================
The other CodeBrix.WebPlatform packages are referenced as NuGet packages,
never as projects of another repository. Their versions are written ONLY in
src/CodeBrix.WebPlatform.GameEngine/FamilyVersions.props:
  CodeBrixWebPlatformVersion        the platform's packages (the Core pins of
                                    the three library projects; the
                                    FrontendBuilder references of the
                                    maintainer tool and the engine's tests)
  CodeBrixWebPlatformWebGpuVersion  WebGpu, Graphics (engine pins), Animation
                                    (CardsAndDice pin), and the maintainer
                                    tool's references
  CodeBrixWebPlatformAudioVersion   Audio (engine pin) and the maintainer
                                    tool's reference
Every project that references one imports the file. There is no nuget.config
in the repository: a release not yet on nuget.org is restored from a local
folder passed to the restore (BUILDING), and the versions move to the
published ones before these packages are published.

WHEN A FAMILY PACKAGE IS REPUBLISHED: set the new version(s) in
FamilyVersions.props (the WebGpu family and Audio releases must pin the same
Core as CodeBrixWebPlatformVersion), restore, run `LibraryChecker revendor
--plan`, then `LibraryChecker revendor` (the master crates are copied from the
new releases' archives), move the exact versions in the first-party crates'
Cargo.toml files where they name crates of those packages, raise the
first-party crates' versions, run the gate (`notices --write` if a vendor
folder changed) and the tests, then republish both packages.

WHEN A FIRST-PARTY CRATE NAMES A CRATE OF A PACKAGE IT DEPENDS ON
(codebrix-webgpu, codebrix-webgpu-graphics, codebrix-audio, the platform's
codebrix-webplatform-types; for CardsAndDice also codebrix-gameengine and
codebrix-webgpu-animation): name it in the crate's own Cargo.toml at EXACTLY
the version the master archive carries (the first-party group says which),
never in a crate set. A THIRD-PARTY crate the crate uses goes into its
package's crate set at the master's exact version (the master-copy rule then
takes it from its master); one no upstream package provides is a new crate:
the owner approves it first. Then revendor, regenerate the notices, give the
materialize test frontend a use of the new API, run the gate and the tests.


CODING CONVENTIONS
==================
  - Nullable reference types are OFF. Never use '?' on reference types and
    never the null-forgiveness '!' operator. Value-type nullables are fine.
  - No <ImplicitUsings> and no global usings: every file lists its own using
    directives at the top, System.* first, alphabetical within each group.
  - File-scoped namespaces only. No fabricated banner comments.
  - XML doc comments on every public member; CS1591 is fixed at the source.
  - InternalsVisibleTo grants live in InternalsVisibleTo.cs at the project
    root, never in the csproj.
  - Tests: xUnit v3 with SilverAssertions' fluent form; files named
    <ClassUnderTest>Tests.cs (descriptive names for files that check several
    things, such as PackageContentsChecks.cs, and for helpers); methods
    MemberName_snake_case_description or plain snake_case; //Arrange //Act
    //Assert in multi-statement tests, expression bodies for single
    statements; every cancellable call gets TestContext.Current.CancellationToken.
  - The library projects carry the canonical date-stamped version block.


VENDORED SNAPSHOTS
==================
The vendor folders hold point-in-time snapshots of crates (`cargo vendor
--versioned-dirs` form, each folder with its .cargo-checksum.json). They are
never edited: cargo records a checksum for every file and refuses to build
from a crate whose files no longer match. What we know about them lives in
Rust/vendoring/<library>/UPGRADE-README.txt.

THE MASTER-COPY RULE (for every CodeBrix.WebPlatform.*
repository): if package C depends on package B, B's crates are the master
copies of those crates for C; if B depends on package A, A's copy of a crate A
provides is the master for B and for C. So a crate's master is the copy of the
FURTHEST-UPSTREAM package that provides its name. A crate an upstream package
provides is NEVER taken from crates.io, here or by a revendor, and the gate
checks it against its master, not against crates.io. The GameEngine package
keeps private copies of its masters in its vendor folder (the repository is
self-contained; a frontend still gets one copy of each); the CardsAndDice
package holds only what no upstream package provides.

THE CRATE SETS decide the crates. Rust/gameengine-crates/Cargo.toml names the
XML reader roxmltree (the PLATFORM's crate: its copy is the master; it brings
memchr), the decompressors of compressed Tiled layer data - flate2 (the
PLATFORM's crate, default features: its pure-Rust backend miniz_oxide with
adler2, crc32fast and simd-adler32, all the platform's;
vendoring/flate2/UPGRADE-README.txt) and ruzstd (THIS PACKAGE'S OWN, from
crates.io, with twox-hash; vendoring/ruzstd/UPGRADE-README.txt) - and the
platform's browser binding crates (wasm-bindgen, js-sys, web-sys,
wasm-bindgen-futures) at the platform's exact versions
(vendoring/web-bindings/UPGRADE-README.txt). ruzstd and twox-hash are the
only crates of either set no upstream package provides. The
crates the engine takes from the WebGpu, Graphics and Audio packages (and
dioxus, the platform's) are not in the set: they reach a frontend through
those packages' bundles and the platform's.
Rust/cardsanddice-crates/Cargo.toml names none. A crate set NEVER names a
first-party crate (codebrix-*): those are not on crates.io and reach a
frontend through their own packages' bundles. Adding a crate or a feature that
brings one is a new crate set: the owner approves it first, and the licence
files inside every new crate are READ before it comes in.


THE FIRST-PARTY CRATES
======================
Rust/codebrix-gameengine (the engine) and
Rust/codebrix-gameengine-cardsanddice (cards, decks, piles, dice and the
tabletop) are written here: Apache-2.0 under the repository's LICENSE,
publish = false, every dependency at an exact version their package's vendored
crates or masters carry. Change `version` in a crate's Cargo.toml whenever its
content changes in a package that ships. Each keeps a browser-free part (plain
Rust, built and tested on the host) apart from a browser layer compiled for
wasm32 only, as codebrix-audio does. NO FETCHING AND NO STORAGE: the crates
never talk to the network and keep no settings, scores or saved games; the
application hands them bytes.


NOTICES
=======
THE ROOT THIRD-PARTY-NOTICES.txt is packed into both packages, so it is short
and written by hand: what the LICENSE covers, an entry for the vendored crates
that names each crate a crate set chooses by name, with pointers to the
GENERATED notices of both packages. Never paste generated text into it (the
gate's documents group checks the pointers and the names).

THE GENERATED FILES (Rust/notices/THIRD-PARTY-NOTICES-<name>.txt of each
library) are the hand-written header notices-header-<name>.txt plus what the
licence audit produces (`LibraryChecker notices --write`): Part 1, the crates
compiled into an application that uses the first-party crate, Part 2, the
crates carried but not compiled in, each with its declared licence, the licence
used, source, checksum and licence files, and each distinct licence text.
Edit only the headers; regenerate after every change of a header or a vendor
folder, and read the difference. Each is packed into its package and handed to
applications by ReadNotices().

The root LICENSE covers the code written here. Do not describe the repository
as "Apache-2.0" without that qualification anywhere.


GIT AND THE VENDORED FOLDERS
============================
  - LINE ENDINGS. .gitattributes keeps text files LF everywhere (the SVG
    artwork included), declares the binary types, and marks both packages'
    vendor trees `-text`, so git never touches a byte in them.
  - IGNORED FILES. The last lines of the root .gitignore un-ignore everything
    inside both vendor trees. Keep those lines LAST. The gate's vendor group
    asks git and fails if any vendored file is ignored.
Never commit: target folders, the first-party crates' Cargo.lock files, bin/
and obj/ (the archives are written under obj/). The crate sets' Cargo.lock
files ARE committed (they are the pins).


PROVENANCE AND VENDORED SOURCES
===============================
The assemblies contain no third-party source. The repository CARRIES
third-party code outside the assemblies: the vendored crates in
src/CodeBrix.WebPlatform.GameEngine/Rust/vendor, shipped in the GameEngine
package as an archive and recorded in the generated notices and the
UPGRADE-README.txt files under Rust/vendoring/. The first-party crates,
shipped in the same archives, are this repository's own.
THIRD-PARTY-NOTICES.txt is updated whenever any of this changes.


NOTES
=====
  - LICENSE, .gitignore, .gitattributes and global.json are the family's files
    for this repository family; keep them as they are, apart from the rules
    for the Rust material at the end of .gitignore and .gitattributes.
  - The AI-agent pointer stubs at the repo root are byte-for-byte copies of the
    canonical family versions (the CodeBrix.SkiaSvg repository); they are not
    per-repo content and are never edited here.
  - Everything in the repository uses LF line endings.


================================================================================
END OF MAINTAINER-README
================================================================================
