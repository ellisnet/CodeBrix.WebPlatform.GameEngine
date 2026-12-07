# CodeBrix.WebPlatform.GameEngine Blueprints: Cards and dice

These recipes cover the CardsAndDice add-in of CodeBrix.WebPlatform.GameEngine:
a table of cards and dice that a game attaches to the running engine, and the
artwork, catalog and sounds the add-in carries. The first recipes set an
application up for it - the package in the build program and the backend, the
crate bundle registered before anything is materialized, the crates named in
the frontend, and the one assembly-level line that serves the artwork - and
then start the page: the shared artwork store and its GPU layer under the
engine's, the catalog, the sounds, and a queue through which the game asks the
page for documents.

The middle of the file is the table itself: making it with a seed and
attaching it, calling it from the game's callbacks and draining its events,
drawing it between the game's own background and HUD, and resetting it so the
same set-up replays exactly. Then come decks (the built-in playing cards and
tarot, and decks of the game's own cards), piles shown as areas, shuffling,
dealing (to a hand, round robin to several players, or tossed to an exact
point), flipping, selection and drag rules, inspecting a card large, the
player's sound and motion switches, and dice of any kind rolled, held, scored
and labelled. A game with a rules engine of its own keeps the rules card on
each table card, plays the engine's events on the table one queued step at a
time, and rolls the table's dice to the values the rules decided. The last
sections are about textures - fetching only what a table shows, preparing its
textures before the action, showing the progress, changing the budget - and
about card faces composed in the game's own font.

Reach for this file when a game deals, shows or rolls anything, when cards
appear as placeholders or a deal stalls, or when you want faces of your own
rather than the bundled artwork.

This file is one of the CodeBrix.WebPlatform.GameEngine blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Reference the CardsAndDice package from the build program and the backend](#reference-the-cardsanddice-package-from-the-build-program-and-the-backend)
- [Register the CardsAndDice crate bundle in the build program before materializing](#register-the-cardsanddice-crate-bundle-in-the-build-program-before-materializing)
- [Name the engine and the CardsAndDice crates in the frontend's Cargo.toml](#name-the-engine-and-the-cardsanddice-crates-in-the-frontends-cargotoml)
- [Serve the CardsAndDice artwork from the backend with one assembly-level line](#serve-the-cardsanddice-artwork-from-the-backend-with-one-assembly-level-line)
- [Compress the SVG artwork and the catalog as they are served](#compress-the-svg-artwork-and-the-catalog-as-they-are-served)
- [Fetch the add-in's files by catalog key through the generated client](#fetch-the-add-ins-files-by-catalog-key-through-the-generated-client)
- [Share the game host, the artwork store and the load queue through one page context](#share-the-game-host-the-artwork-store-and-the-load-queue-through-one-page-context)
- [Put the artwork store's GPU layer under the engine's layer on the game canvas](#put-the-artwork-stores-gpu-layer-under-the-engines-layer-on-the-game-canvas)
- [Start the page in order: font, catalog, composed cards, then the sounds](#start-the-page-in-order-font-catalog-composed-cards-then-the-sounds)
- [Load the CardsAndDice catalog, card back, dice and table sounds](#load-the-cardsanddice-catalog-card-back-dice-and-table-sounds)
- [Let the game ask the page for documents through a shared queue](#let-the-game-ask-the-page-for-documents-through-a-shared-queue)
- [Play the table's sounds through the engine's sound facade](#play-the-tables-sounds-through-the-engines-sound-facade)
- [Create a seeded card table and attach it to the engine](#create-a-seeded-card-table-and-attach-it-to-the-engine)
- [Attach a CardsAndDice table with a texture budget and the game's label font](#attach-a-cardsanddice-table-with-a-texture-budget-and-the-games-label-font)
- [Drive the attached table from the game's callbacks](#drive-the-attached-table-from-the-games-callbacks)
- [Drain the table's events every frame and react to them](#drain-the-tables-events-every-frame-and-react-to-them)
- [Draw the attached table between the game's own background and HUD](#draw-the-attached-table-between-the-games-own-background-and-hud)
- [Paint a HUD into draw lists around the table and submit it](#paint-a-hud-into-draw-lists-around-the-table-and-submit-it)
- [Draw the game's own SVG pieces through the table's texture store](#draw-the-games-own-svg-pieces-through-the-tables-texture-store)
- [Reset a table and reseed it so the same set-up replays the same cards and dice](#reset-a-table-and-reseed-it-so-the-same-set-up-replays-the-same-cards-and-dice)
- [Make the built-in playing-card and tarot decks](#make-the-built-in-playing-card-and-tarot-decks)
- [Make a deck of your own cards, with values and a back of its own](#make-a-deck-of-your-own-cards-with-values-and-a-back-of-its-own)
- [Show piles as table areas: a stacked stock, a fanned hand, a discard stack](#show-piles-as-table-areas-a-stacked-stock-a-fanned-hand-a-discard-stack)
- [Set up a dealer table: a centre stock, three player hands and a free board](#set-up-a-dealer-table-a-centre-stock-three-player-hands-and-a-free-board)
- [Shuffle a deck's draw pile on the table with the deck's own generator](#shuffle-a-decks-draw-pile-on-the-table-with-the-decks-own-generator)
- [Shuffle, then deal once the riffle has finished](#shuffle-then-deal-once-the-riffle-has-finished)
- [Discard the unkept cards and deal as many new ones](#discard-the-unkept-cards-and-deal-as-many-new-ones)
- [Deal around the players one card at a time, face up or face down](#deal-around-the-players-one-card-at-a-time-face-up-or-face-down)
- [Toss the top card to an exact point and angle on a free board](#toss-the-top-card-to-an-exact-point-and-angle-on-a-free-board)
- [Turn the selected cards over](#turn-the-selected-cards-over)
- [Decide which cards may be selected or dragged from the game's own state](#decide-which-cards-may-be-selected-or-dragged-from-the-games-own-state)
- [Turn a hidden card over when it is clicked](#turn-a-hidden-card-over-when-it-is-clicked)
- [Inspect a card at a larger size on right click or long press](#inspect-a-card-at-a-larger-size-on-right-click-or-long-press)
- [Give the player sound, reduced motion and animation speed switches](#give-the-player-sound-reduced-motion-and-animation-speed-switches)
- [Score and label the cards from their definitions and resting poses](#score-and-label-the-cards-from-their-definitions-and-resting-poses)
- [Put a set of dice on the table: pips, polyhedral, any number of sides, percentile](#put-a-set-of-dice-on-the-table-pips-polyhedral-any-number-of-sides-percentile)
- [Work out the artwork a set of dice needs](#work-out-the-artwork-a-set-of-dice-needs)
- [Roll, hold and reroll the dice once](#roll-hold-and-reroll-the-dice-once)
- [Score dice, including a percentile pair, and label each die](#score-dice-including-a-percentile-pair-and-label-each-die)
- [Build decks whose cards carry the rules card as data](#build-decks-whose-cards-carry-the-rules-card-as-data)
- [Translate rule-engine events into queued table steps](#translate-rule-engine-events-into-queued-table-steps)
- [Roll the table's dice to values the rules decided](#roll-the-tables-dice-to-values-the-rules-decided)
- [Fetch only what a table shows, then draw its textures before the action](#fetch-only-what-a-table-shows-then-draw-its-textures-before-the-action)
- [Hold the player's action until the table's textures are ready, then run it](#hold-the-players-action-until-the-tables-textures-are-ready-then-run-it)
- [Show the preparation's progress as a bar on the table](#show-the-preparations-progress-as-a-bar-on-the-table)
- [Prepare a new game's first cards before dealing them](#prepare-a-new-games-first-cards-before-dealing-them)
- [Change the texture budget while the game runs](#change-the-texture-budget-while-the-game-runs)
- [Compose cards with text drawn as outlines of the game's own font](#compose-cards-with-text-drawn-as-outlines-of-the-games-own-font)
- [Compose self-contained SVG card faces and test them on the host](#compose-self-contained-svg-card-faces-and-test-them-on-the-host)
- [Browse every SVG of the catalog page by page, and open one large](#browse-every-svg-of-the-catalog-page-by-page-and-open-one-large)

## Related blueprints

- [BLUEPRINTS-GameGraphicsAndText.md](BLUEPRINTS-GameGraphicsAndText.md) - draw lists, fonts and the vector text the composed card faces are written in
- [BLUEPRINTS-GameHostingAndLoop.md](BLUEPRINTS-GameHostingAndLoop.md) - the Game callbacks the table is driven from, the start action and paused frames
- [BLUEPRINTS-GameRulesCratesAndState.md](BLUEPRINTS-GameRulesCratesAndState.md) - a turn-based rules crate with no web dependency, the shape the table follows
- [BLUEPRINTS-GameSoundAndMusic.md](BLUEPRINTS-GameSoundAndMusic.md) - the engine's sound facade the table's sounds play through
- [BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md) - the build program, file sources and the generated client this file builds on
- [BLUEPRINTS-TestingGames-InPageSelfTests.md](BLUEPRINTS-TestingGames-InPageSelfTests.md) - the in-page walkthrough that checks the table
- [BLUEPRINTS-TestingGames-RulesAndBackendTests.md](BLUEPRINTS-TestingGames-RulesAndBackendTests.md) - host tests that play whole games through the game driver and the card table
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - the CardsAndDice features no sample uses yet

---

## Setting up an application for the add-in

### Reference the CardsAndDice package from the build program and the backend

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Api/GoddessTempleDiscovery.Api.csproj

**When you want this.** Setting up an application that uses the add-in. One package plays
two roles: for the build program it carries the Rust crate as a crate bundle; for the backend
it carries the assets assembly with the artwork and the file source.

**The shape.** The build program references the FrontendBuilder and the CardsAndDice
package (which brings the GameEngine package and the WebGpu Animation package with it, and
through the engine the WebGpu, Graphics and Audio packages). The backend references the
Backend library and the same CardsAndDice package with its build files left out, because
those only copy crate archives beside a build program. Both project files keep the
versions in properties; the application's own project files are the source of truth for
the exact packages and versions.

**Code.**

```xml
<!-- Adapted from CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/build/CardsAndDiceDemo.BuildFrontend/CardsAndDiceDemo.BuildFrontend.csproj -->
<ItemGroup>
  <!--
    CodeBrix.WebPlatform.FrontendBuilder brings Core, BackendMapper, WasmShrink (wasm-opt), CodeBrix.LibGit2 and
    CodeBrix.RustTools with it, and copies the platform's crates beside this program (frontend-crates/).
  -->
  <PackageReference Include="CodeBrix.WebPlatform.FrontendBuilder" Version="..." />
  <!--
    The CardsAndDice crate (codebrix-gameengine-cardsanddice) as a crate bundle, and through the package's own
    dependencies the GameEngine, WebGpu, Graphics, Audio and Animation bundles it builds on: each package copies its
    archive and notices beside this program, and Program registers them (CardsAndDiceCrates.Register()) before
    materializing. (The package's assets assembly comes along too, unused here: the backend serves it.)
  -->
  <PackageReference Include="CodeBrix.WebPlatform.GameEngine.CardsAndDice" Version="..." />
</ItemGroup>
```

```xml
<!-- Adapted from CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/backend/CardsAndDiceDemo.Api/CardsAndDiceDemo.Api.csproj -->
<ItemGroup>
  <!-- The platform's backend library; it brings CodeBrix.WebPlatform.Core with it. -->
  <PackageReference Include="CodeBrix.WebPlatform.Backend" Version="..." />
  <!--
    The CardsAndDice package for its ASSETS assembly (the card, dice and symbol artwork, the five sounds and the
    catalog as embedded files, and the file source that serves them - WireDeclarations.cs registers it). Its build
    files are left out: they copy crate archives beside a BUILD PROGRAM, which a backend does not need.
  -->
  <PackageReference Include="CodeBrix.WebPlatform.GameEngine.CardsAndDice" Version="..." ExcludeAssets="build;buildTransitive" />
</ItemGroup>
```

The build program also names the FrontendBuilder's host-tools package for the machine it
runs on (dx and wasm-bindgen), one `ItemGroup` per operating system and processor, each with
an MSBuild condition on `IsOSPlatform` and `ProcessArchitecture`; the sample's project file
shows one for each supported machine.

**Watch for.**
- Referencing the package from the backend only: the crate archive is copied beside the
  program that references it, so the build program must reference it too.
- The sample takes the package as a package, never as a project reference into the
  repository's `src/`, so it uses the add-in exactly as any application does.
- The backend keeps the static-web-assets layer switched off
  (`<StaticWebAssetsEnabled>false</StaticWebAssetsEnabled>`), so a development or test host
  serves exactly the built `frontend-built/` folder.

**See also.** The CardsAndDice AGENT-README, INSTALLATION and THE RULES OF THE PACKAGE (exact
pins).

### Register the CardsAndDice crate bundle in the build program before materializing

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/build (the same call); the GameEngine-only samples call GameEngineCrates.Register() instead

**When you want this.** Your frontend's Cargo.toml names `codebrix-gameengine-cardsanddice`.
The crate is not on crates.io; it comes from the package's crate archive, and the
FrontendBuilder only vendors it when the bundle was registered first.

**The shape.** One static call at the top of `Main`, before the `PlatformFrontend` does
anything. `CardsAndDiceCrates.Register()` registers the GameEngine bundle (which registers
the WebGpu, Graphics and Audio bundles), the Animation bundle, then its own. Calling it
again, or after `GameEngineCrates.Register()`, changes nothing.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/build/CardsAndDiceDemo.BuildFrontend/Program.cs
        // THE ONE REGISTRATION CALL. The crate bundles are registered BEFORE anything is materialized, or the
        // frontend's dependency on codebrix-gameengine-cardsanddice is "no matching package". CardsAndDice's Register()
        // registers the GameEngine bundle (which registers the WebGpu, Graphics and Audio bundles) and the Animation
        // bundle first.
        CardsAndDiceCrates.Register();

        var root = FindSampleRoot();
        var frontend = new PlatformFrontend(CreateOptions(root, Console.Out));
```

The options that follow are the plain single-frontend ones: the frontend folder, the
backend project the build writes into, and `CrateMode.PlatformCratesOnly` (every crate
comes from the vendored folder and cargo never uses the network).

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/build/CardsAndDiceDemo.BuildFrontend/Program.cs
    /// <summary>
    /// The sample's one frontend application, frontend/, without a name: it is served at the site root, and the
    /// backend answers every path its API does not with the application's page.
    /// </summary>
    /// <param name="root">The sample's folder.</param>
    /// <param name="output">Where progress is written.</param>
    /// <returns>The options for the platform's FrontendBuilder.</returns>
    public static PlatformFrontendOptions CreateOptions(string root, TextWriter output) => new PlatformFrontendOptions
    {
        FrontendDirectory = Path.Combine(root, "frontend"),
        BackendProjectPath = BackendProject(root),
        CrateMode = CrateMode.PlatformCratesOnly,
```

**Watch for.**
- Register BEFORE anything is materialized, or the frontend's dependency on
  `codebrix-gameengine-cardsanddice` fails as "no matching package".
- With `CrateMode.PlatformCratesOnly` a crate that is not in the vendored folder is an
  error; an application that adds crates of its own switches to
  `CrateMode.ApplicationAddsCrates` (the comment in the generated `.cargo/config.toml` says
  so).

**See also.** The CardsAndDice AGENT-README, THE BUILD PROGRAM SIDE; the engine's
AGENT-README, THE BUILD PROGRAM SIDE (the crate modes).

### Name the engine and the CardsAndDice crates in the frontend's Cargo.toml

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/Cargo.toml (the cards crate named from a game crate too)

**When you want this.** A frontend that hosts a game with cards or dice. The two crates come
from the registered bundles, and the crates they build on (WebGpu, Audio, Animation) are
reached through re-exports rather than named again.

**The shape.** The frontend names `codebrix-webplatform` by path (the shared crate the build
writes into `platform/`), Dioxus with the web features, and `codebrix-gameengine` and
`codebrix-gameengine-cardsanddice` by exact version (the version each archive carries). The
browser bindings are pinned to the versions the platform's crate set carries and given only
the features the page uses directly.

**Code.**

```toml
# Adapted from CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/Cargo.toml
[dependencies]
# The platform's shared crate (the one set-up call, REST transport), written into `platform/` by the build program;
# the generated client code (src/generated) uses it.
codebrix-webplatform = { path = "platform/codebrix-webplatform" }
dioxus = { version = "...", default-features = false, features = ["minimal", "web", "document", "mounted", "asset"] }
serde = { version = "...", features = ["derive"] }
# The game engine and the cards, from the CodeBrix.WebPlatform.GameEngine and .CardsAndDice packages' crate bundles
# (the build program registers them, and with them the WebGpu, Graphics, Audio and Animation bundles they build on;
# their crates are reached through the re-exports, `codebrix_gameengine::browser::{codebrix_webgpu, codebrix_audio,
# ..}` and `codebrix_gameengine_cardsanddice::browser::codebrix_webgpu_animation`).
codebrix-gameengine = "..."
codebrix-gameengine-cardsanddice = "..."
# The browser bindings, at the versions the platform's crate set carries: the page's address (the self-test switch),
# the clock the walkthrough measures with, the title it writes its result into, and the canvas and element positions
# its driver lines are measured from.
web-sys = { version = "...", features = ["Document", "DomRect", "Element", "HtmlCanvasElement", "Location", "Performance", "Window", "console"] }
js-sys = "..."
wasm-bindgen = "..."
wasm-bindgen-futures = "..."
```

The frontend's Cargo.toml is the source of truth for the exact versions; the engine and
cards crates are named at the versions the packages' archives carry.

**Watch for.**
- The WebGpu, Audio and Animation crates are not named here: the sample reaches their
  types through the re-exports, as the comment says
  (`codebrix_gameengine::browser::codebrix_webgpu::RendererHandle` in `main.rs`,
  `codebrix_gameengine_cardsanddice::browser::codebrix_webgpu_animation::svg::DrawingSvg` in
  the walkthrough).
- With `CrateMode.PlatformCratesOnly` every crate here must be one the platform or a
  registered bundle vendors.

### Serve the CardsAndDice artwork from the backend with one assembly-level line

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Api/WireDeclarations.cs (the same line beside the game's own file source)

**When you want this.** Your frontend draws the add-in's cards, dice, symbols or plays its
table sounds. The artwork, the sounds and the catalog live as embedded files in the
add-in's assets assembly; the backend's whole job is to serve them, and it does that with
one declaration and no controller.

**The shape.** `WireDeclarations.cs` on the backend assembly (no namespace) carries the
request marker every platform backend has and a `WireFileSource` line naming
`CardsAndDiceFileSource`. That line is the registration: the Backend library serves the
files below `/api/file-sources/cards-and-dice`, and the build program's generate step writes
a `cards_and_dice` module into the frontend's generated client. Nothing goes in
`Program.cs`.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/backend/CardsAndDiceDemo.Api/WireDeclarations.cs
using CodeBrix.WebPlatform.Core.Mapping;
using CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets;

//What this backend declares about itself for the generated frontend code: the value every
//state-changing request must carry in X-Requested-With (the platform's backend library reads it
//back from here, and the generated client code of the frontend application sends it), and the
//ONE line that serves the CardsAndDice artwork - the platform's Backend package serves its files
//below /api/file-sources/cards-and-dice, and the generated client fetches them by catalog key
//(generated::file_sources::cards_and_dice). Nothing else is needed: no line in Program.cs.
[assembly: WireRequestMarker("CardsAndDiceDemo")]
[assembly: WireFileSource(typeof(CardsAndDiceFileSource), FileSourceAccess.AllowAnonymous)]
```

Every file is served under its catalog key - the path inside the artwork, with its
category folder and extension (`playing/traditional/AS.svg`, `sounds/card-shuffle.ogg`) -
plus `catalog.json` itself and the licence texts. The second argument is who may call:
`FileSourceAccess.AllowAnonymous` is the usual choice for game art;
`FileSourceAccess.Authorize` makes the source sign-in only.

**Watch for.**
- The line belongs on the BACKEND assembly, the one the request marker is on. In a library
  or the build program nothing is served and no client module is generated.
- Names are case-sensitive and exact: no leading `/`, no `cardsdice/` resource prefix. A
  wrong name answers 404.
- To keep the line but serve the files your own way, add the source's name (not the type's
  name) to `options.ExcludedFileSources` in `AddPlatformBackend`.
- The backend has no code that knows about cards; the sample's `Program.cs` comment says so.

**See also.** The CardsAndDice AGENT-README, THE BACKEND SIDE (addresses, ETags, ranges,
switching the route off, `AssetCatalog` in .NET); the platform's AGENT-README, FILE SOURCES.

### Compress the SVG artwork and the catalog as they are served

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Api/Program.cs

**When you want this.** The add-in's SVG files are large (the tarot traces above all), and
SVG and JSON compress well. Turning on file-answer compression is one option.

**The shape.** `options.CompressResponses = ResponseCompression.FileAnswers` in
`AddPlatformBackend`. Whole-file answers of compressible types (SVG, JSON, the file list)
are compressed when the browser accepts Brotli or gzip; the generated client needs nothing,
the browser decodes.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/backend/CardsAndDiceDemo.Api/Program.cs
        // The platform's backend library, first call. Whole-file answers of compressible types are compressed as they
        // are sent: the SVG artwork (the tarot's cards are its largest part; SVG compresses to under a third of its
        // stored size) and the catalog. The Ogg sounds are compressed already, and ranges never are.
        builder.Services.AddPlatformBackend(options =>
        {
            options.ContentSecurityPolicy = ContentSecurityPolicy;
            options.CompressResponses = ResponseCompression.FileAnswers;
        });
```

**Watch for.**
- The Ogg sounds are already compressed and are never compressed again.
- Range answers are always the file's own bytes; only whole-file answers are compressed.
- Compression is off unless the backend turns it on.

**See also.** The CardsAndDice AGENT-README, THE BACKEND SIDE (COMPRESSION) and PERFORMANCE
TIPS.

### Fetch the add-in's files by catalog key through the generated client

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/files.rs, .../BrixInvaders/frontend/src/files.rs, .../GoddessTempleDiscovery/frontend/src/files.rs (the same helper over each game's own file source)

**When you want this.** The cards crate never fetches: the game hands it bytes. One small
module turns the generated client of the backend's file source into the two shapes the
crate's loaders want - a fetch closure `String -> Result<Vec<u8>, String>`, and the catalog
as text.

**The shape.** The backend's `WireFileSource` line makes BackendMapper write
`generated::file_sources::cards_and_dice`; `files.rs` wraps its `bytes` function and maps
the `ApiError` to a message that names the key.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/files.rs
//! The artwork's bytes, fetched with the GENERATED CLIENT of the backend's one file source
//! (`[assembly: WireFileSource(typeof(CardsAndDiceFileSource), ..)]`: `generated::file_sources::cards_and_dice`), by
//! CATALOG KEY - each file's name in the source is its key. The CardsAndDice crate never fetches: these helpers hand
//! it bytes.

use crate::generated::file_sources::cards_and_dice;

/// The catalog's file name in the source.
pub const CATALOG: &str = "catalog.json";

/// A file's bytes by its catalog key, or the error's message.
pub async fn bytes(key: String) -> Result<Vec<u8>, String> {
    cards_and_dice::bytes(&key).await.map_err(|e| format!("{key}: {}", e.message()))
}

/// The catalog's text.
pub async fn catalog_text() -> Result<String, String> {
    let bytes = bytes(CATALOG.to_string()).await?;
    String::from_utf8(bytes).map_err(|_| "catalog.json is not UTF-8 text".to_string())
}
```

What the generator writes for the source (generated code, rewritten on every build; shown
so you know which functions exist):

```rust
// Adapted from CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/generated/file_sources.rs
/// The file source `cards-and-dice` (`CodeBrix.WebPlatform.GameEngine.CardsAndDice.Assets.CardsAndDiceFileSource`, open to everyone).
pub mod cards_and_dice {
    use super::*;

    /// The source's name, as the backend declares it.
    pub const NAME: &str = "cards-and-dice";

    /// The source's address: its list of files, and each file below it.
    pub const PATH: &str = "/api/file-sources/cards-and-dice";

    /// The address of a file of the source (open to everyone), for the browser to fetch or show.
    pub fn url(name: &str) -> String {
        file_address(PATH, name)
    }

    /// `GET /api/file-sources/cards-and-dice` (open to everyone), the files of the source.
    pub async fn list() -> ApiResult<Vec<FileSourceEntry>> {
        client::send_json(Method::GET, PATH, None, Auth::Public).await
    }

    /// `GET /api/file-sources/cards-and-dice/<name>` (open to everyone), the file read as bytes.
    pub async fn bytes(name: &str) -> ApiResult<Vec<u8>> {
        client::send_bytes(Method::GET, &url(name), None, Auth::Public).await
    }

    // ... stream(name), range(name, range) and stream_from(name, offset) for files read in pieces
}
```

**Watch for.**
- Each `/`-separated segment of a key is encoded on its own by the generated
  `file_address`, so keys with folders (`playing/traditional/AS.svg`) work as they are.
- The generated module is build output (`src/generated/` ignores itself in git); the
  application module (`files`) is the one to edit.

## Starting the page and delivering the artwork

### Share the game host, the artwork store and the load queue through one page context

**When you want this.** Several parts of the page - the start-up task, the canvas, a
self-test - need the same game host and the same artwork store. Make them once, on the first
render, and provide them as context.

**The shape.** A `Clone` struct of cheap handles: the `GameHost`, the `CardsArtwork` store
(shared by the page and the table), the `Loads` queue the game fills, the store's GPU layer
and a status signal. `use_hook` builds them; `use_context_provider` shares them; a
`use_future` runs the start-up sequence.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/main.rs
/// What the page shares: the game's host, the artwork store and the documents the game asked for.
#[derive(Clone)]
pub struct Page {
    /// The game's host (engine, game, canvas services).
    pub host: GameHost,
    /// The artwork store (the game's table draws from it).
    pub artwork: CardsArtwork,
    /// The documents the game wants fetched.
    pub loads: Loads,
    /// The canvas layer that hands the canvas's GPU to the artwork store.
    pub gpu_layer: RendererHandle,
    /// What the page's loading reported (an error, or how far it got).
    pub status: Signal<String>,
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/main.rs
#[component]
fn App() -> Element {
    // The platform's REST client, set up for this backend, on the first render.
    use_hook(generated::configure_platform);
    let status = use_signal(|| "loading...".to_string());
    let page = use_hook(|| {
        let artwork = CardsArtwork::new(None);
        let loads = Loads::default();
        // The engine's log goes to the console through the application's own sink (`install_log`), which also keeps
        // the lines for the walkthrough: the host must not replace it with its plain console sink.
        let options = GameHostOptions { console_log: false, ..GameHostOptions::default() };
        let host = GameHost::with_options(game::configuration(), FortuneTable::new(artwork.clone(), loads.clone()), options);
        let gpu_layer = artwork.gpu_layer();
        Page { host, artwork, loads, gpu_layer, status }
    });
    use_context_provider(|| page.clone());
    {
        let page = page.clone();
        use_future(move || start_page(page.clone()));
    }
    let selftest = web::query_flag("selftest");
```

The artwork store starts without a catalog (`CardsArtwork::new(None)`); the page gives it
one with `set_catalog` once `catalog.json` is in. The same store handle goes into the game
(through `FortuneTable::new`, which attaches the table to it) and stays with the page, so
the page can load documents into the store the table draws from.

**Watch for.**
- Keep the host alive as long as its canvas shows it: here `use_hook` in the root component.
  The engine's layer holds the host weakly.
- `generated::configure_platform` runs first, on the first render, before any request.

**See also.** The engine's AGENT-README, SHOWING A GAME: GameCanvas AND GameHost.

### Put the artwork store's GPU layer under the engine's layer on the game canvas

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/main.rs

**When you want this.** Always, with the attached table: the store draws each artwork into
a texture with the canvas's GPU, and it only gets that GPU through a layer on the canvas.

**The shape.** `artwork.gpu_layer()` is a `RendererHandle` that draws nothing; put it in
`GameCanvas`'s `under` list. The canvas gets a size from `canvas_class` (here a 16:10
aspect box), and `unavailable_class` styles the "WebGPU is not available" message a browser
without WebGPU shows instead.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/main.rs
    rsx! {
        document::Stylesheet { href: TAILWIND_CSS }
        document::Link { rel: "icon", r#type: "image/x-icon", href: FAVICON }
        main { class: "mx-auto max-w-[1600px] px-4 py-4",
            h1 { class: "text-xl font-semibold", "The Fortune Table" }
            p { class: "text-sm text-slate-600", "Cards, dice and a little chance, on the CodeBrix.WebPlatform game engine. Click Continue to begin; click cards to keep, drag them between areas, right-click (or long-press) to inspect." }
            div { id: BOX_ID, class: "mt-3",
                GameCanvas {
                    host: page.host.clone(),
                    under: vec![page.gpu_layer.clone()],
                    class: "w-full",
                    canvas_class: "block aspect-[16/10] w-full rounded bg-black outline-none",
                    label: "The Fortune Table",
                    unavailable_class: "mt-4 rounded border border-amber-300 bg-amber-50 p-4 text-amber-900",
                }
            }
            p { class: "mt-2 font-mono text-xs text-slate-600", "{status}" }
            if selftest {
                selftest::Walkthrough {}
            }
        }
    }
}
```

**Watch for.**
- Without the store's GPU layer nothing is ever drawn into a texture and every card shows
  the placeholder colour. It goes UNDER the engine's layer.
- Give the canvas a size with CSS (`canvas_class`); the surface follows its displayed size
  and the engine letterboxes the fixed playfield into it.
- The wrapping `div` has an id (`BOX_ID`) so the walkthrough can find the canvas element.

### Start the page in order: font, catalog, composed cards, then the sounds

**When you want this.** Several things must be in before the game can set up a table: its
font, the catalog (a table works out its artwork keys from it), cards the game composes
itself, and the table sounds. The game's host is busy during frames, so each hand-over may
have to wait a frame.

**The shape.** One async function run by `use_future`. Each step reports a failure into the
status signal and stops. Values reach the game through `host.with_game::<FortuneTable, _>`,
retried on the next animation frame while it answers `None` (the host is busy). The catalog
goes to the artwork store first and to the game last, because giving it to the game may set
up a table. The function ends by serving the game's load requests for as long as the page
lives.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/main.rs
/// The font, the catalog and the sounds; then the documents the game asks for.
async fn start_page(page: Page) {
    let mut status = page.status;
    if let Err(e) = page.host.fonts().add_font(game::FONT, ROBOTO.to_vec()) {
        status.set(format!("Error: the font: {e}"));
        return;
    }
    while page.host.with_game::<FortuneTable, _>(|g, _| g.font_ready = true).is_none() {
        web::next_frame().await;
    }
    let catalog = match files::catalog_text().await.and_then(|t| AssetCatalog::from_json(&t).map_err(|e| e.to_string())) {
        Ok(c) => Rc::new(c),
        Err(e) => {
            status.set(format!("Error: the catalog: {e}"));
            return;
        }
    };
    page.artwork.set_catalog(catalog.clone());
    // The ELEMENTS table's 24 cards, composed in the game's font with the four bundled symbols (fetched by catalog
    // key), before the game sees the catalog: a table is set up only after that.
    let mut symbols = Vec::new();
    for (element, _, _, _) in elements::ELEMENTS {
        match files::bytes(elements::symbol_key(element)).await.and_then(|b| String::from_utf8(b).map_err(|_| "not UTF-8".to_string())) {
            Ok(text) => symbols.push((element.to_string(), text)),
            Err(e) => {
                status.set(format!("Error: the {element} symbol: {e}"));
                return;
            }
        }
    }
    let composed = WebCardFont::from_bytes(ROBOTO.to_vec()).map_err(|e| e.to_string()).and_then(|font| elements::compose_all(&font, &symbols, &page.artwork));
    let composed = match composed {
        Ok(c) => c,
        Err(e) => {
            status.set(format!("Error: the element cards: {e}"));
            return;
        }
    };
    loop {
        if page.host.with_game::<FortuneTable, _>(|g, _| g.elements = composed.clone()).is_some() {
            break;
        }
        web::next_frame().await;
    }
    loop {
        let given = page.host.with_game::<FortuneTable, _>(|g, _| g.set_catalog(catalog.clone()));
        if given.is_some() {
            break;
        }
        web::next_frame().await;
    }
    if let Some(bridge) = page.host.audio() {
        if let Err(e) = load_table_sounds(&bridge.engine(), files::bytes).await {
            status.set(format!("Error: the sounds: {e}"));
        }
    }
    status.set("ready".to_string());
    serve_loads(page).await;
}
```

**Watch for.**
- Never call `with_game` / `with_engine` from inside a Game callback; the page side retries
  them, as here.
- The composed cards are made BEFORE the game sees the catalog, so no table can be set up
  that needs them first.
- `AssetCatalog::from_json` reads the same `catalog.json` the backend serves; it is fetched
  like any other file.

### Load the CardsAndDice catalog, card back, dice and table sounds

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/main.rs

**When you want this.** A game on the CardsAndDice table needs the add-on's
catalog (it maps artwork keys to files), the card back and dice it shows, and
the table's sounds - all from the backend's `cards-and-dice` file source.

**The shape.** The catalog's JSON is read with `AssetCatalog::from_json` and
given to the artwork store with `set_catalog`. `artwork.load(&keys, fetch)`
fetches the keys the store lacks with the game's own fetch closure and reads
each SVG document once. When the host has an audio bridge,
`load_table_sounds(&bridge.engine(), fetch)` loads the Ogg sounds into the
page's audio engine under their catalog keys.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/assets.rs
    set(0.31, "Reading the table's catalog, card back and dice…");
    let catalog = Rc::new(AssetCatalog::from_json(&files::catalog_text().await?).map_err(|e| e.to_string())?);
    artwork.set_catalog(catalog.clone());
    let mut keys = vec![goddesstemplediscovery_game::session::CELESTIAL_BACK.to_string()];
    keys.extend((1..=6).map(|i| format!("dice/pips/{i}.svg")));
    keys.push(codebrix_gameengine_cardsanddice::catalog::die_shape_key(6));
    artwork.load(&keys, files::cards_bytes).await?;
    if let Some(bridge) = host.audio() {
        set(0.33, "Reading the table's sounds…");
        load_table_sounds(&bridge.engine(), files::cards_bytes).await?;
    }
```

**Watch for.**
- THE CRATE NEVER FETCHES: every byte comes through the closure you give it
  (CardsAndDice AGENT-README, 3. THE ARTWORK).
- `host.audio()` is `None` when the host was made with audio off; the sounds
  are then skipped rather than failing the load.
- The sample loads the sound bytes during loading, before the start action;
  the game registers them with the engine's sound facade in `on_started`
  (`cards.register_sounds(engine)`).

**See also.** "Start the page in order: font, catalog, composed cards, then the
sounds" (the same loading in a page that composes cards of its own); "Play the
table's sounds through the engine's sound facade".

### Let the game ask the page for documents through a shared queue

**When you want this.** A table works out what it needs inside a Game callback, but loading
is async and belongs to the page (`CardsArtwork::load` must not be called from a callback;
the host is busy there). A small shared queue carries the game's wishes to the page.

**The shape.** `Loads` is an `Rc<RefCell<VecDeque<Vec<String>>>>`: the game `ask`s with a
list of catalog keys, the page `take`s requests and splits each into four parts, each
loaded by its own spawned task through `artwork.load(&part, files::bytes)`. The loop polls
every 16 ms.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
/// Documents the game wants the page to fetch (each request a list of catalog keys).
#[derive(Clone, Default)]
pub struct Loads(Rc<RefCell<VecDeque<Vec<String>>>>);

impl Loads {
    /// Asks for keys.
    pub fn ask(&self, keys: Vec<String>) {
        if !keys.is_empty() {
            self.0.borrow_mut().push_back(keys);
        }
    }

    /// The next request.
    pub fn take(&self) -> Option<Vec<String>> {
        self.0.borrow_mut().pop_front()
    }
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/main.rs
/// Fetches the documents the game asks for, four at a time.
async fn serve_loads(page: Page) {
    loop {
        while let Some(keys) = page.loads.take() {
            let chunk = keys.len().div_ceil(4).max(1);
            for part in keys.chunks(chunk) {
                let (artwork, part, mut status) = (page.artwork.clone(), part.to_vec(), page.status);
                spawn(async move {
                    if let Err(e) = artwork.load(&part, files::bytes).await {
                        status.set(format!("Error: {e}"));
                    }
                });
            }
        }
        web::sleep_ms(16.0).await;
    }
}
```

The game asks only for what the store lacks (`artwork.missing(..)`), and remembers the
whole key list so it can start the preparation once every key is in (see "Fetch only what a
table shows, then draw its textures before the action"):

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
    /// Fetches what is missing of `keys` (through the page), then draws their textures over the next frames.
    fn prepare_keys(&mut self, keys: Vec<String>) {
        self.deck_keys = keys.clone();
        let missing = self.cards.artwork.missing(keys.iter().map(String::as_str));
        if missing.is_empty() {
            self.timing.documents_at = Some(web::now_ms());
            self.preparation = Some(self.cards.prepare(keys.iter().map(String::as_str)));
        } else {
            self.loads.ask(missing);
            self.pending_keys = Some(keys);
        }
    }
```

**Watch for.**
- `load` fetches only the keys the store lacks and reads each document once (the Animation
  package's SVG reader), so asking twice for the same key costs nothing.
- A failed load is visible to the game: `artwork.failure(key)` (see "Fetch only what a table
  shows, then draw its textures before the action").

**See also.** The CardsAndDice AGENT-README, THE FRONTEND SIDE, 3. THE ARTWORK and COMMON
PITFALLS ("Calling CardsArtwork::load from inside a Game callback").

### Play the table's sounds through the engine's sound facade

**When you want this.** The table plays a shuffle, a slide, card places and dice sounds
when it animates. The sounds are Ogg files in the add-in's assets; the table asks for them
by catalog key.

**The shape.** The page loads the sounds into the host's audio engine with
`load_table_sounds(&audio_engine, fetch)` (the same fetch closure as for the artwork); the
game registers them with the engine at the start action with `cards.register_sounds(engine)`.
From then on `cards.update` plays the table's sound requests. The footer toggles
`table.sound_enabled`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/main.rs
    if let Some(bridge) = page.host.audio() {
        if let Err(e) = load_table_sounds(&bridge.engine(), files::bytes).await {
            status.set(format!("Error: the sounds: {e}"));
        }
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
    fn on_started(&mut self, engine: &mut Engine, action: StartAction) {
        self.started = Some(action);
        self.cards.register_sounds(engine);
        if self.catalog.is_some() {
            self.setup();
        }
    }
```

The walkthrough checks that the sounds reached the facade through the attached table's
statistics:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/selftest/mod.rs
    report
        .run("classic: the table's sounds reached the engine's sound facade", async {
            let s = drive.with(|g, _| g.cards.stats()).await;
            verdict(s.sounds_played >= 3 && s.sounds_refused == 0, format!("{} played, {} refused (the shuffle, the slide and the flips)", s.sounds_played, s.sounds_refused))
        })
        .await;
```

**Watch for.**
- `host.audio()` is `None` when the host was made without audio; the page skips the sounds
  then.
- Sound starts only inside a user action; the engine's start gate (the Continue click) is
  that action, and `on_started` is where the game registers the sounds.
- The shuffle keeps its length at every animation speed so that it stays with its sound
  (README).

## Creating, driving and drawing the table

### Create a seeded card table and attach it to the engine

**When you want this.** The start of every cards-and-dice game: one `CardsAndDiceTable`
holds the card world (decks, piles, cards), the areas that show piles, and the dice; the
attached form puts it on the running engine and the artwork store.

**The shape.** `CardsAndDiceTable::new(Some(seed))` makes a table with its own seeded
generator; set its selection mode and the font key for its labels, then
`CardsAndDice::attach(table, artwork, AttachOptions::default())`. The game owns the
attached value (`cards`), reaches the plain table as `cards.table`, and the store as
`cards.artwork`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
impl FortuneTable {
    /// The game before the start: the CLASSIC table is set up when the catalog is in.
    pub fn new(artwork: CardsArtwork, loads: Loads) -> FortuneTable {
        let mut table = CardsAndDiceTable::new(Some(2718));
        table.selection_mode = CardSelectionMode::Multiple;
        table.label_font = Some(FONT.to_string());
        let rules = Rc::new(Cell::new(Rules::default()));
        let r = rules.clone();
        table.set_can_select(Some(Box::new(move |world, card| {
            let r = r.get();
            let pile = world.card(card).and_then(|c| c.pile());
            (r.mode == DEALER && pile != r.draw) || (r.stage == 1 && pile.is_some() && pile == r.hand)
        })));
        let r = rules.clone();
        table.set_can_drag(Some(Box::new(move |world, card| world.card(card).and_then(|c| c.pile()) != r.get().draw)));
        let cards = CardsAndDice::attach(table, artwork, AttachOptions::default());
```

**Watch for.**
- `CardSelectionMode::Multiple` lets several cards be selected at once (the KEEP choice);
  a click on a card selects it, and `card.selected` says so.
- Everything but the crate's `browser` module is plain Rust that builds and tests on the
  host, so a game's rules over the table can be tested without a browser.
- `AttachOptions` also carries `origin` and `scale` (table units to playfield), the number
  of textures drawn per frame (`draws_per_frame`, 2 by default), the long-press time and
  slop, the placeholder colour and the texture policy.

**See also.** "Decide which cards may be selected or dragged from the game's own state"
(the two rule closures in this block); "Attach a CardsAndDice table with a texture budget
and the game's label font"; the CardsAndDice AGENT-README, THE FRONTEND SIDE, 2. and 4.

### Attach a CardsAndDice table with a texture budget and the game's label font

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs

**When you want this.** Your game's `Game` type owns the table: it should be
attached to the page's artwork store with options that fit the game - a larger
texture budget for hundreds of composed faces, no placeholder colour, and the
game's own font for the dice labels.

**The shape.** The table is made with a seed, its `label_font` set to one of
the font keys the loader adds to the engine, and attached with
`CardsAndDice::attach(table, artwork, AttachOptions { policy, placeholder,
.. })`. The game keeps the attachment (`cards`), its driver and the outbox.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/game.rs
/// The game the engine runs.
pub struct TableGame {
    /// The table attached to the engine (its artwork, its texture cache).
    pub cards: CardsAndDice,
    /// The game's host logic.
    pub driver: GameDriver,
    /// What the panes must show (the page drains it every frame).
    pub outbox: Rc<RefCell<Vec<UiEvent>>>,
    hud: DrawList,
    assets: Option<Rc<Assets>>,
    preparation: Option<PreparationId>,
    last_time: Option<f64>,
    /// The engine started (the title's first click).
    pub started: Option<StartAction>,
    /// The timings.
    pub timing: Timing,
    /// Sounds played for the newspaper.
    pub rustles: u64,
    /// Frames run.
    pub frames: u64,
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/game.rs
impl TableGame {
    /// The game before the start: an empty table on the artwork store.
    pub fn new(artwork: CardsArtwork) -> TableGame {
        let mut table = CardsAndDiceTable::new(Some(1));
        table.label_font = Some(goddesstemplediscovery_game::hud::Face::Bold.key().to_string());
        let options = AttachOptions { policy: TexturePolicy { budget_bytes: 384 * 1024 * 1024, ..TexturePolicy::default() }, placeholder: None, ..AttachOptions::default() };
        TableGame {
            cards: CardsAndDice::attach(table, artwork, options),
            driver: GameDriver::new(),
            outbox: Rc::new(RefCell::new(Vec::new())),
            hud: DrawList::new(),
            assets: None,
            preparation: None,
            last_time: None,
            started: None,
            timing: Timing::default(),
            rustles: 0,
            frames: 0,
        }
    }
```

**Watch for.**
- `TexturePolicy::budget_bytes` defaults to 256 MiB; the cache evicts the
  least recently used textures beyond it but never one shown in the frame
  (CardsAndDice AGENT-README, 5. TEXTURES).
- `label_font` names a font key the engine must have: add the font before the
  table draws a die label.

**See also.** "Create a seeded card table and attach it to the engine" (the
default options, with selection rules); "Change the texture budget while the
game runs".

### Drive the attached table from the game's callbacks

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game (the table inside a game crate)

**When you want this.** Every game with an attached table: it advances, takes input, plays
sounds and draws only when the game calls it.

**The shape.** `on_started`: `register_sounds`. `on_frame`: `update` (and the game's step).
`on_paused_frame`: `update` again, and drain the events. `on_render`: the game's draw,
which calls `cards.draw(engine, &mut list)` between its own commands.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
impl Game for FortuneTable {
    fn on_started(&mut self, engine: &mut Engine, action: StartAction) {
        self.started = Some(action);
        self.cards.register_sounds(engine);
        if self.catalog.is_some() {
            self.setup();
        }
    }

    fn on_frame(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        self.step(engine);
    }

    fn on_paused_frame(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        self.cards.update(engine);
        // Drained every frame, paused or not (the table holds its queue of steps until they are taken).
        for event in self.cards.table.take_events() {
            if let TableEvent::InspectRequested(card) = event {
                if let Some(c) = self.cards.table.cards.card(card) {
                    self.inspect = Some(c.definition().face.clone());
                    self.cards.table.set_input_enabled(false);
                }
            }
        }
    }

    fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        self.draw(engine);
    }
}
```

**Watch for.**
- Call `update` from `on_paused_frame` too: while paused the drag is not cancelled and the
  sounds asked for wait otherwise.
- Never call `update` from `on_fixed_update`: the table's time is per frame.
- `update` advances the table by the engine's SIMULATED time, so an engine pause stops the
  table's animation and cancels a drag in progress (the walkthrough checks it).

### Drain the table's events every frame and react to them

**When you want this.** The table reports what happened - a card clicked, a die clicked, an
inspect request, a card dropped or dealt, dice rolled, animations completed - as a queue
the game drains, never as callbacks. Draining is not optional.

**The shape.** Right after `cards.update(engine)`, loop over `cards.table.take_events()` and
match the variants the game cares about; ignore the rest with `_ => {}`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
    fn step(&mut self, engine: &mut Engine) {
        self.frames += 1;
        self.cards.update(engine);
        // EVERY frame: the table's queue of steps holds after a dealt card until the events are taken.
        for event in self.cards.table.take_events() {
            match event {
                TableEvent::CardClicked(card) if self.mode == DEALER => {
                    let draw = self.rules.get().draw;
                    let t = &mut self.cards.table;
                    if let Some(c) = t.cards.card_mut(card) {
                        if !c.face_up && c.pile() != draw {
                            c.selected = false;
                            let _ = t.flip(card, None);
                        }
                    }
                }
                TableEvent::InspectRequested(card) => {
                    if let Some(c) = self.cards.table.cards.card(card) {
                        self.inspect = Some(c.definition().face.clone());
                        self.cards.table.set_input_enabled(false);
                    }
                }
                _ => {}
            }
        }
```

**Watch for.**
- THE EVENT HOLD: after a queued step that queued an event (a dealt card, a marker, a
  queued roll) the table's queue of steps stands still until the game has called
  `take_events`. A table nobody drains stalls after its first dealt card. The hold makes a
  game that reacts to events act at the same point of the queue at any frame step, speed or
  reduced motion. A game that only watches may set `hold_steps_until_events_taken = false`.
- Drain in `on_paused_frame` as well (the sample does, handling only the inspect request).

**See also.** "Turn a hidden card over when it is clicked" and "Inspect a card at a larger
size on right click or long press" (the two events handled here); the CardsAndDice
AGENT-README, THE FRONTEND SIDE, 2. (THE EVENT HOLD) and COMMON PITFALLS.

### Draw the attached table between the game's own background and HUD

**When you want this.** The table's cards, dice and labels belong between the felt behind
them and the buttons, scores and overlays in front - all in one draw list the game
publishes each frame.

**The shape.** Take the game's `DrawList`, clear it, draw the background, call
`cards.draw(engine, &mut hud)` (which turns the table's frame into sprites of the artwork
textures, rectangles, circles and labels), add the HUD, publish and submit at one z order.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
    fn draw(&mut self, engine: &mut Engine) {
        let font = FontKey::new(FONT);
        let left = TextOptions { align: TextAlign::Left, ..TextOptions::default() };
        let right = TextOptions { align: TextAlign::Right, ..TextOptions::default() };
        let mut hud = std::mem::take(&mut self.hud);
        hud.clear();
        hud.rectangle(CX, HEIGHT / 2.0, WIDTH, HEIGHT, FELT, RectangleOptions::default());
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
        self.cards.draw(engine, &mut hud);
        if self.mode == GALLERY {
            self.gallery(engine, &mut hud);
        }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
        self.hud = hud;
        let snapshot = self.hud.publish();
        engine.submit(10, snapshot);
    }
```

**Watch for.**
- Table units map to the playfield through `AttachOptions { origin, scale }` - a plain
  offset and scale; there is no camera mapping, so a game with a moving camera maps points
  itself.
- `cards.stats().artwork_drawn` counts what was drawn from textures in the frame; the sample
  uses it to time the first artwork on the table.
- `std::mem::take` the list out of `self` so `self` can be borrowed by the drawing helpers,
  then put it back before publishing.

**See also.** "Paint a HUD into draw lists around the table and submit it" (the same
arrangement with a board under the table and a HUD painter over it); "Compile the game's
font into the frontend and use it for the HUD, the table's labels and composed cards" in
BLUEPRINTS-GameGraphicsAndText.md.

### Paint a HUD into draw lists around the table and submit it

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs

**When you want this.** The game's chrome (board, plates, header, banners,
labels, buttons) sits under and over the CardsAndDice table's cards and dice.

**The shape.** One `DrawList` is kept on the game, cleared and rebuilt in
`on_render`. The painter draws the board (`paint_under`), the attachment draws
the table into the same list (`cards.draw`), the painter draws everything on
top (`paint_over`), then the list is published and the snapshot submitted at z
10 (the engine's world is at 0). The published snapshot is kept on the game,
so the next frame's input can hit-test it and the self-test can find buttons.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/game.rs
    fn draw(&mut self, engine: &mut Engine) {
        let mut hud = std::mem::take(&mut self.hud);
        hud.clear();
        if let Some(assets) = self.assets.clone() {
            let layout = self.driver.session().map_or(TableLayout::new(WIDTH), |s| s.layout());
            let in_game = self.driver.session().is_some() && !self.driver.is_waiting_to_start();
            let painter = HudPainter::new(&assets.fonts);
            let snapshot = self.driver.session().map(|s| TableSnapshot::of(&self.cards.table, s)).unwrap_or_default();
            if let Some(session) = self.driver.session() {
                HudPainter::sync_selection(&mut self.cards.table, session, &self.driver.controls);
            }
            self.driver.frame.is_human_turn = self.driver.is_human_turn();
            self.driver.frame.is_game_over = self.driver.session().is_some_and(|s| s.engine().state().is_game_over());
            self.driver.frame.preparation = if self.driver.is_waiting_to_start() { self.preparing().unwrap_or(0.99) } else { -1.0 };
            let mut deco = WebDeco { cards: &mut self.cards, engine, sizes: &assets.deco_sizes };
            painter.paint_under(&mut hud, &mut deco, layout, in_game);
            // The table is drawn every frame (also under the preparation's progress): drawing is
            // also what draws the waiting textures, a few a frame.
            deco.cards.draw(deco.engine, &mut hud);
            let session = if in_game { self.driver.session() } else { None };
            painter.paint_over(&mut hud, &mut deco, &snapshot, session, &self.driver.controls, &self.driver.frame, layout);
            if in_game && self.timing.first_table_frame_at.is_none() && self.cards.stats().artwork_drawn > 0 {
                self.timing.first_table_frame_at = Some(web::now_ms());
            }
        }
        self.hud = hud;
        let snapshot = self.hud.publish();
        engine.submit(10, snapshot);
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/hud.rs
    /// Everything over the table: the header, and in a game the banner, ribbons, labels, dice labels, preview,
    /// buttons, bottom band and prompt; the preparation progress last.
    #[allow(clippy::too_many_arguments)]
    pub fn paint_over(&self, list: &mut DrawList, deco: &mut dyn DecoDrawer, table: &TableSnapshot, session: Option<&TableSession>, controls: &PlayerControls, frame: &HudFrame, layout: TableLayout) {
        self.header(list, deco, layout, frame);
        if let Some(session) = session {
            self.banner(list, deco, layout, session);
            self.ribbons(list, deco, layout, session);
            self.slot_labels(list, deco, layout, session, controls, frame);
            self.expedition(list, layout, session);
            self.dice(list, table, session, controls);
            self.preview(list, layout, session, controls, frame);
            self.buttons(list, deco, layout, session, table, controls, frame);
            self.bottom(list, layout, session);
            self.prompt(list, layout, frame);
        }
        if frame.preparation >= 0.0 {
            self.preparation(list, deco, layout, frame.preparation);
        }
    }
```

**Watch for.**
- Coordinates are playfield pixels, y down; `x, y` is the centre of a
  rectangle and of a hit region (AGENT-README, DRAWING).
- `std::mem::take` lifts the list off `self` so the painter and the
  attachment can borrow the game's other fields at the same time.

**See also.** "Draw the attached table between the game's own background and
HUD"; "Enable HUD buttons from the rules engine's legal actions" and "Draw
letter-spaced text one character at a time" in
BLUEPRINTS-GameGraphicsAndText.md.

### Draw the game's own SVG pieces through the table's texture store

**When you want this.** The HUD uses decorative SVG pieces; the CardsAndDice
attachment already turns SVG documents into cached GPU textures, so the HUD
should draw through it instead of building another texture path.

**The shape.** The pieces are added to the artwork store under `hud/<key>`
(see "Crop an SVG picture to its drawn part and show it in a pane as a blob
address" in BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md). The game crate's painter only
knows the `DecoDrawer` seam (fill a target box, report a piece's size); the
frontend's `WebDeco` implements it with `cards.draw_artwork(engine, list, key,
centre, size, rotation, alpha, fit)`. Host tests implement the seam with a
recorder.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/hud.rs
/// Draws the Deco pieces, cropped to their drawn part.
pub trait DecoDrawer {
    /// Draws a piece so that its drawn part fills `target` exactly (`rotation` clockwise degrees about its centre).
    fn fill(&mut self, list: &mut DrawList, key: &str, target: Rect, alpha: f32, rotation: f32);
    /// The size of a piece's drawn part, when the piece is known.
    fn size_of(&self, key: &str) -> Option<(f32, f32)>;
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/game.rs
/// The HUD's Deco pieces drawn through the attachment's artwork textures.
struct WebDeco<'a> {
    cards: &'a mut CardsAndDice,
    engine: &'a mut Engine,
    sizes: &'a HashMap<String, (f32, f32)>,
}

impl DecoDrawer for WebDeco<'_> {
    fn fill(&mut self, list: &mut DrawList, key: &str, target: Rect, alpha: f32, rotation: f32) {
        if !self.sizes.contains_key(key) {
            return;
        }
        // A quarter turn swaps the box's sides, so the picture is drawn into the turned box.
        let quarter = ((rotation / 90.0).round().abs() as i64) % 2 == 1;
        let (w, h) = if quarter { (target.height(), target.width()) } else { (target.width(), target.height()) };
        self.cards.draw_artwork(self.engine, list, &hud_key(key), Vector2::new(target.mid_x(), target.mid_y()), SizeF::new(w, h), rotation, alpha, DrawImageFit::Stretch);
    }

    fn size_of(&self, key: &str) -> Option<(f32, f32)> {
        self.sizes.get(key).copied()
    }
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/hud.rs
#[cfg(test)]
pub(crate) mod testing {
    //! Stand-ins: text 0.6 em a character; a Deco drawer that records what it was asked to draw.
    use super::*;

    pub(crate) struct Even;
    impl TextMeasure for Even {
        fn width(&self, _: Face, text: &str, size: f32) -> f32 {
            text.chars().count() as f32 * size * 0.6
        }
    }

    #[derive(Default)]
    pub(crate) struct Recording {
        pub(crate) drawn: Vec<String>,
    }
    impl DecoDrawer for Recording {
        fn fill(&mut self, _: &mut DrawList, key: &str, _: Rect, _: f32, _: f32) {
            self.drawn.push(key.to_string());
        }
        fn size_of(&self, _: &str) -> Option<(f32, f32)> {
            Some((100.0, 100.0))
        }
    }
}
```

**Watch for.** A quarter-turned piece is drawn into the turned box: swap width
and height before calling `draw_artwork` with a rotation of 90 or 270.

### Reset a table and reseed it so the same set-up replays the same cards and dice

**When you want this.** RESET TABLE, a new round, or another table: clear everything, cancel
any texture preparation still running, and seed the table's generator again from the round
and the settings, so a table set up twice deals and rolls the same.

**The shape.** `cancel_preparation`, `table.clear()`, `set_input_enabled(true)`, a fresh
`SeededRandom` assigned to `table.random`, the game's own ids dropped, then the per-table
set-up.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
    /// Sets the table up again for the current mode and round.
    pub fn setup(&mut self) {
        if let Some(p) = self.preparation.take() {
            self.cards.cancel_preparation(p);
        }
        self.after = None;
        self.pending_keys = None;
        self.deal_after_shuffle = false;
        self.cards.table.clear();
        self.cards.table.set_input_enabled(true);
        // The table's own generator starts again from the round and the table's settings, so that a table set up
        // again plays the same dice as before (the walkthrough's replay check).
        self.cards.table.random = SeededRandom::new(9000 + self.round as u64 * 31 + self.mode as u64 * 7 + self.dice_set as u64);
        self.deck = None;
        self.hand = None;
        self.bonus_deck = None;
        self.bonus = None;
        self.hand_area = None;
        self.discard_area = None;
        self.stock_area = None;
        self.players.clear();
        self.board = None;
        self.dealer_sequence = None;
        self.stage = 0;
        self.score = 0;
        self.inspect = None;
        self.deck_keys.clear();
        self.timing = Timing { setup_at: web::now_ms(), ..Timing::default() };
        self.setup_frame = self.frames;
        self.message = "Deal, choose cards to KEEP, then replace once or bank your score.".to_string();
        if let Err(e) = self.setup_mode() {
            self.message = format!("The table could not be set up: {e}");
        }
        self.sync_rules();
    }
```

The walkthrough checks the replay from a really shuffled deck:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/selftest/mod.rs
    report
        .run("seeded replay: the same table set up twice deals the same cards in the same order", async {
            let mut runs = Vec::new();
            for _ in 0..2 {
                drive.press("reset").await?;
                drive.shuffle_and_deal().await?;
                let hand = drive.hand().await;
                let faces = drive.faces(&hand).await;
                let rest = drive.with(|g, _| draw_faces(g)).await;
                runs.push((faces, rest));
            }
            // The deck really was shuffled (not in the order the deck is made in: spades A, 2, 3 ...).
            let made: Vec<String> = drive.with(|g, _| g.deck.and_then(|d| g.cards.table.cards.deck(d)).map(|d| d.definitions().iter().map(|x| x.face.clone()).collect()).unwrap_or_default()).await;
            let shuffled = runs[0].1.len() == 47 && runs[0].1.as_slice() != &made[5..];
            verdict(runs[0] == runs[1] && runs[0].0.len() == 5 && shuffled, format!("hand {:?} both times; the 47 left in the deck in the same order: {}; shuffled (not the made order): {shuffled}", runs[0].0, runs[0].1 == runs[1].1))
        })
        .await;
```

**Watch for.** Every outcome comes from a seeded generator (the table's `random`, each deck's
`random`), and the animation never draws a number; reseeding is what makes the replay exact.

## Decks, piles and areas

### Make the built-in playing-card and tarot decks

**When you want this.** A standard deck without defining 52 cards: `BuiltInDecks` makes the
traditional or the minimal ("simple") playing cards, or the tarot from the catalog, each
with its own seeded generator.

**The shape.** `BuiltInDecks::playing_cards(world, PlayingCardsOptions { seed, theme, .. })`
and `BuiltInDecks::tarot(world, &catalog, TarotOptions { seed, .. })` add a deck to the
table's `CardWorld` and return its `DeckId`. `world.shuffle_deck(deck)` shuffles it at once
(no animation). The deck has a draw pile and a discard pile of its own.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
        let deck = match self.mode {
            ELEMENTS => {
                if self.elements.is_empty() {
                    return Err("the element cards are not composed yet".to_string());
                }
                world.create_deck(element_definitions(["fire", "water"], None)?, DeckOptions { name: "Flame & tide".to_string(), seed: Some(seed), ..DeckOptions::default() }).map_err(e)?
            }
            TAROT => {
                let catalog = self.catalog.clone().ok_or("the catalog is not in yet")?;
                BuiltInDecks::tarot(world, &catalog, TarotOptions { seed: Some(seed), ..TarotOptions::default() }).map_err(e)?
            }
            _ => BuiltInDecks::playing_cards(world, PlayingCardsOptions { seed: Some(seed), theme: if self.mode == MINIMAL { PlayingCardTheme::Simple } else { PlayingCardTheme::Traditional }, ..PlayingCardsOptions::default() }).map_err(e)?,
        };
        world.shuffle_deck(deck).map_err(e)?;
        let hand = world.create_pile("Hand").map_err(e)?;
        let (draw, discard) = {
            let d = world.deck(deck).ok_or("no deck")?;
            (d.draw_pile(), d.discard_pile())
        };
```

**Watch for.**
- The tarot needs the catalog; set a table up only after the catalog is in.
- A deck's seed makes its shuffles repeatable (the sample seeds from the round); the same
  seed does not give another implementation's order, so share decided orders as data
  (`shuffle_to_order`) rather than seeds.
- Card errors are `CardsError`; the sample maps them to text with a small closure
  (`let e = |e: CardsError| e.to_string();`) and `map_err(e)?`.

### Make a deck of your own cards, with values and a back of its own

**When you want this.** Cards that are not a built-in deck: faces from artwork keys you
choose (bundled, or composed by the game), each with a value the game scores, and a second
deck with a different back so the two can be told apart.

**The shape.** `CardDefinition::new(key, name, face_artwork_key)?` with `.with_value(n)` and
optionally `.with_back(back_key)`; `world.create_deck(definitions, DeckOptions { name, seed,
.. })`. The second deck gets its own draw pile area and a `Row` area for the cards it deals.
The artwork keys a table needs come from `artwork_keys_for_cards` over both decks' cards
(faces and backs).

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
        let world = &mut self.cards.table.cards;
        let element_definitions = |names: [&str; 2], back: Option<&str>| -> Result<Vec<CardDefinition>, String> {
            let mut out = Vec::new();
            for name in names {
                for value in 1..=6i64 {
                    let d = CardDefinition::new(format!("{name}{value}"), format!("{name} {value}"), elements::key(name, value)).map_err(e)?.with_value(value as i32);
                    out.push(match back {
                        Some(b) => d.with_back(b),
                        None => d,
                    });
                }
            }
            Ok(out)
        };
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
        if self.mode == ELEMENTS {
            // The second deck, with the crimson back, and the bonus row it deals into.
            let world = &mut self.cards.table.cards;
            let bonus_deck = world.create_deck(element_definitions(["earth", "air"], Some("backs/crimson.svg"))?, DeckOptions { name: "Stone & sky".to_string(), seed: Some(321 + self.round as u64), ..DeckOptions::default() }).map_err(e)?;
            world.shuffle_deck(bonus_deck).map_err(e)?;
            let bonus = world.create_pile("Bonus").map_err(e)?;
            let second_draw = world.deck(bonus_deck).ok_or("no deck")?.draw_pile();
            let t = &mut self.cards.table;
            let second = t.add_area(second_draw, RectangleF::from_ltrb(40.0, 540.0, 220.0, 725.0), CardLayout::Stack).map_err(e)?;
            if let Some(a) = t.area_mut(second) {
                a.accepts_drops = false;
                a.set_card_size(SizeF::new(78.0, 125.0)).map_err(e)?;
            }
            let row = t.add_area(bonus, RectangleF::from_ltrb(1060.0, 550.0, 1235.0, 735.0), CardLayout::Row).map_err(e)?;
            t.area_mut(row).ok_or("no area")?.set_card_size(SizeF::new(78.0, 125.0)).map_err(e)?;
            self.bonus_deck = Some(bonus_deck);
            self.bonus = Some(bonus);
            let mut cards: Vec<CardId> = self.cards.table.cards.deck(deck).map(|d| d.cards().to_vec()).unwrap_or_default();
            cards.extend(self.cards.table.cards.deck(bonus_deck).map(|d| d.cards().to_vec()).unwrap_or_default());
            let keys = self.cards.table.artwork_keys_for_cards(&cards);
            self.prepare_keys(keys);
            return Ok(());
        }
```

**Watch for.**
- A face key that the store does not hold is a "not loaded" preparation failure: here the
  faces are composed cards the page added before the table is set up, and the set-up refuses
  to run until they exist.
- `backs/crimson.svg` is one of the bundled backs (the catalog's `backs` category);
  `back_keys()` on the catalog lists them.

### Show piles as table areas: a stacked stock, a fanned hand, a discard stack

**When you want this.** Piles exist in the card world; areas are where and how the table
shows them. A stock as a stack, the hand as a fan, the discards as a stack - each with its
bounds in table units and its own card size.

**The shape.** `table.add_area(pile, RectangleF::from_ltrb(..), CardLayout::..)` returns an
`AreaId`; `table.area_mut(id)` sets `accepts_drops` and `set_card_size(SizeF)`. Layouts are
`Stack`, `Row`, `Fan`, `Grid`, `Circle` and `Manual`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
        let t = &mut self.cards.table;
        let stock = t.add_area(draw, RectangleF::from_ltrb(40.0, 200.0, 220.0, 510.0), CardLayout::Stack).map_err(e)?;
        let hand_area = t.add_area(hand, RectangleF::from_ltrb(260.0, 200.0, 1030.0, 545.0), CardLayout::Fan).map_err(e)?;
        let discard_area = t.add_area(discard, RectangleF::from_ltrb(1060.0, 220.0, 1235.0, 520.0), CardLayout::Stack).map_err(e)?;
        if let Some(a) = t.area_mut(stock) {
            a.accepts_drops = false;
            a.set_card_size(SizeF::new(130.0, 208.0)).map_err(e)?;
        }
        if let Some(a) = t.area_mut(hand_area) {
            a.set_card_size(if self.mode == TAROT { SizeF::new(145.0, 243.0) } else { SizeF::new(130.0, 208.0) }).map_err(e)?;
        }
        self.deck = Some(deck);
        self.hand = Some(hand);
        self.hand_area = Some(hand_area);
        self.discard_area = Some(discard_area);
        self.stock_area = Some(stock);
```

**Watch for.**
- `accepts_drops = false` on the stock keeps dragged cards from being dropped onto it.
- Card sizes are per area: the tarot hand uses a taller card than the playing-card hand.

### Set up a dealer table: a centre stock, three player hands and a free board

**When you want this.** A table where cards go to several players and anywhere on the felt:
player areas as fans around a stock, and a board area with the `Manual` layout where a card
rests exactly where it was put.

**The shape.** One deck, a pile per player and a pile for the board. The board area covers
the middle of the table, with the stock and the player areas inside its bounds. Every area
gets the same card size; the stock refuses drops.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
    fn setup_dealer(&mut self, seed: u64) -> Result<(), String> {
        let e = |e: codebrix_gameengine_cardsanddice::CardsError| e.to_string();
        let world = &mut self.cards.table.cards;
        let deck = BuiltInDecks::playing_cards(world, PlayingCardsOptions { seed: Some(seed), ..PlayingCardsOptions::default() }).map_err(e)?;
        world.shuffle_deck(deck).map_err(e)?;
        let board_pile = world.create_pile("Free board").map_err(e)?;
        let draw = world.deck(deck).ok_or("no deck")?.draw_pile();
        let mut player_piles = Vec::new();
        for i in 0..3 {
            player_piles.push(world.create_pile(format!("Player {}", i + 1)).map_err(e)?);
        }
        let t = &mut self.cards.table;
        let card = SizeF::new(88.0, 140.0);
        let board = t.add_area(board_pile, RectangleF::from_ltrb(20.0, 170.0, WIDTH - 20.0, 650.0), CardLayout::Manual).map_err(e)?;
        t.area_mut(board).ok_or("no board")?.set_card_size(card).map_err(e)?;
        let stock = t.add_area(draw, RectangleF::from_ltrb(CX - 70.0, 240.0, CX + 70.0, 440.0), CardLayout::Stack).map_err(e)?;
        {
            let a = t.area_mut(stock).ok_or("no stock")?;
            a.set_card_size(card).map_err(e)?;
            a.accepts_drops = false;
        }
        let bounds = [RectangleF::from_ltrb(40.0, 250.0, 390.0, 450.0), RectangleF::from_ltrb(WIDTH - 390.0, 250.0, WIDTH - 40.0, 450.0), RectangleF::from_ltrb(CX - 260.0, 485.0, CX + 260.0, 650.0)];
        for (pile, b) in player_piles.into_iter().zip(bounds) {
            let a = t.add_area(pile, b, CardLayout::Fan).map_err(e)?;
            t.area_mut(a).ok_or("no area")?.set_card_size(card).map_err(e)?;
            self.players.push(a);
        }
        self.deck = Some(deck);
        self.board = Some(board);
        self.stock_area = Some(stock);
        self.message = "Click a hidden card to flip it. Select or drag revealed cards around the table.".to_string();
        self.prepare_deck(deck);
        Ok(())
    }
```

**Watch for.** On the `Manual` board a dragged card rests where it was let go; the walkthrough
checks it lands within 40 units of the release point.

## Shuffling, dealing and flipping

### Shuffle a deck's draw pile on the table with the deck's own generator

**When you want this.** A visible, animated shuffle (the riffle with its sound) whose result
is still decided by the deck's seeded generator, so a seeded game replays identically.

**The shape.** Clone the deck's `random`, call `table.shuffle_with(draw_pile, &mut random)`,
and store the advanced generator back on the deck. The order is decided at once; the
animation plays afterwards.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
    fn shuffle_deck_pile(&mut self) {
        let Some(deck) = self.deck else { return };
        let Some(d) = self.cards.table.cards.deck(deck) else { return };
        let (pile, mut random) = (d.draw_pile(), d.random.clone());
        let _ = self.cards.table.shuffle_with(pile, &mut random);
        if let Some(d) = self.cards.table.cards.deck_mut(deck) {
            d.random = random;
        }
    }
```

**Watch for.**
- A shuffle is never refused, not even while that pile's riffle runs: the pile is shuffled
  again and the riffle carries on, so what is drawn depends on the calls alone, never on
  time, frame step or reduced motion.
- `table.shuffle(pile)` uses the table's own generator; `shuffle_with` lets the deck keep
  its own sequence.

### Shuffle, then deal once the riffle has finished

**When you want this.** SHUFFLE & DEAL as the player sees it: the riffle plays (with its
sound), and the cards fly to the hand only after it.

**The shape.** The button shuffles the draw pile(s) and sets a flag; the game's per-frame
step deals when the flag is set and `table.is_animating()` is false.
`table.deal(deck, pile, n, face_up)` deals from the deck's draw pile.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
        if self.stage == 0 {
            self.shuffle_deck_pile();
            if let Some(d) = self.bonus_deck.and_then(|d| self.cards.table.cards.deck(d)) {
                let (pile, mut random) = (d.draw_pile(), d.random.clone());
                let _ = self.cards.table.shuffle_with(pile, &mut random);
                if let Some(d) = self.bonus_deck.and_then(|d| self.cards.table.cards.deck_mut(d)) {
                    d.random = random;
                }
            }
            self.deal_after_shuffle = true;
            self.message = "Shuffling the deck...".to_string();
            return;
        }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
        if self.deal_after_shuffle && !self.cards.table.is_animating() {
            self.deal_after_shuffle = false;
            if let (Some(deck), Some(hand)) = (self.deck, self.hand) {
                let _ = self.cards.table.deal(deck, hand, if self.mode == TAROT || self.mode == ELEMENTS { 3 } else { 5 }, true);
            }
            if let (Some(bonus_deck), Some(bonus)) = (self.bonus_deck, self.bonus) {
                let _ = self.cards.table.deal(bonus_deck, bonus, 1, true);
            }
            self.stage = 1;
            self.sync_rules();
            self.message = "Choose cards to KEEP, then replace once or bank your score.".to_string();
        }
```

**Watch for.**
- With reduced motion the riffle is not waited for: the walkthrough checks that the
  deal settles within 1.5 s of the click.
- The shuffle keeps its length at every animation speed so that it stays with its sound
  (the walkthrough checks it); the deal itself takes about half as long at 2x.

### Discard the unkept cards and deal as many new ones

**When you want this.** A draw-poker style REPLACE: the selected cards stay, the others go
to the discard pile, and the same number come from the deck.

**The shape.** Collect the hand's unselected cards, `cards.discard(deck, card)` each, then
`table.deal(deck, hand, unselected.len(), true)`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
        let world = &self.cards.table.cards;
        let unselected: Vec<CardId> = world.pile(hand).map(|p| p.cards().iter().copied().filter(|c| !world.card(*c).is_some_and(|c| c.selected)).collect()).unwrap_or_default();
        for c in &unselected {
            let _ = self.cards.table.cards.discard(deck, *c);
        }
        let _ = self.cards.table.deal(deck, hand, unselected.len(), true);
        self.stage = 2;
        self.sync_rules();
    }
```

**Watch for.** Selection is a field of the card (`card.selected`); the walkthrough's REPLACE
check confirms the kept cards stay, as many new cards arrive as were discarded, and the score
is the hand's sum.

### Deal around the players one card at a time, face up or face down

**When you want this.** Dealing as a dealer does: player 1, player 2, player 3, then round
again, with a round dealt face down.

**The shape.** `table.deal_round_robin(deck, &areas, n, DealOptions { face_up, .. })` queues
the deal one card at a time and returns a `DealSequenceId`. Three calls queue three rounds;
the last id tells when the whole deal is complete (`table.deal_sequence(id)
.is_complete()`). `table.is_dealing()` is true while the queue runs.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
    fn deal_players(&mut self) {
        if self.wait_for_artwork(After::DealPlayers) || self.cards.table.is_animating() {
            return;
        }
        let Some(deck) = self.deck else { return };
        self.shuffle_deck_pile();
        let players = self.players.clone();
        let t = &mut self.cards.table;
        let _ = t.deal_round_robin(deck, &players, 1, DealOptions { face_up: true, ..DealOptions::default() });
        let _ = t.deal_round_robin(deck, &players, 1, DealOptions { face_up: false, ..DealOptions::default() });
        self.dealer_sequence = t.deal_round_robin(deck, &players, 1, DealOptions { face_up: true, ..DealOptions::default() }).ok();
    }
```

The walkthrough waits for the last sequence and checks round robin order (card k of each
deal went to player k) and one face-down card per player:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/selftest/mod.rs
            drive.press("deal-players").await?;
            let done = wait_for(20.0, || drive.game(|g, _| g.dealer_sequence.and_then(|s| g.cards.table.deal_sequence(s)).is_some_and(|s| s.is_complete()) && !g.cards.table.is_animating()).unwrap_or(false)).await;
            let counts = drive.with(|g, _| players(g)).await;
            // Round robin: card k of each of the three deals went to player k; the middle round face down.
            let (round_robin, hidden) = drive
                .with(|g, _| {
                    let t = &g.cards.table;
                    let Some(last) = g.dealer_sequence else { return (false, vec![]) };
                    let deals: Vec<Vec<CardId>> = (0..3).filter_map(|i| t.deal_sequence(DealSequenceId(last.0 - 2 + i)).map(|s| s.cards().to_vec())).collect();
                    let piles: Vec<Vec<CardId>> = g.players.iter().filter_map(|a| t.area(*a)).filter_map(|a| t.cards.pile(a.pile())).map(|p| p.cards().to_vec()).collect();
                    let ok = deals.len() == 3 && piles.len() == 3 && (0..3).all(|p| deals.iter().all(|d| d.get(p).is_some_and(|c| piles[p].contains(c))));
                    let hidden = piles.iter().map(|p| p.iter().filter(|c| t.cards.card(**c).is_some_and(|c| !c.face_up)).count()).collect();
                    (ok, hidden)
                })
                .await;
            verdict(done && counts == vec![3, 3, 3] && round_robin && hidden == vec![1, 1, 1], format!("{drawn} of {keys} deck artworks are textures; players hold {counts:?}; dealt round robin: {round_robin}; face down per player {hidden:?}"))
```

**Watch for.** The queued deal moves only while the game drains the table's events every
frame (THE EVENT HOLD).

### Toss the top card to an exact point and angle on a free board

**When you want this.** A card that should land at a chosen place - a trick, a play area,
the middle of the board - with a toss rather than a slide.

**The shape.** `table.deal_to(deck, board_area, DealToOptions { pose:
Some(CardPose::new(center, rotation_degrees)), animation: DealAnimation { style:
DealStyle::Toss, duration_seconds, .. }, .. })`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
    fn deal_point(&mut self) {
        if self.wait_for_artwork(After::DealPoint) || self.cards.table.is_animating() {
            return;
        }
        let (Some(deck), Some(board)) = (self.deck, self.board) else { return };
        let options = DealToOptions { pose: Some(CardPose::new(Vector2::new(CX + 180.0, 270.0), 18.0)), animation: DealAnimation { style: DealStyle::Toss, duration_seconds: 0.65, ..DealAnimation::default() }, ..DealToOptions::default() };
        self.dealer_sequence = self.cards.table.deal_to(deck, board, options).ok();
    }
```

The card's resting pose is read back with `card_target_pose`:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/selftest/mod.rs
    report
        .run("dealer: DEAL TO A POINT tosses the top card onto the free board", async {
            drive.press("deal-point").await?;
            let done = wait_for(8.0, || drive.game(|g, _| board(g) == 1 && !g.cards.table.is_animating()).unwrap_or(false)).await;
            let pose = drive.with(|g, _| g.board.and_then(|a| g.cards.table.area(a)).and_then(|a| g.cards.table.cards.pile(a.pile())).and_then(|p| p.peek()).and_then(|c| g.cards.table.card_target_pose(c))).await;
            let exact = pose.is_some_and(|p| p.center.distance(Vector2::new(game::WIDTH / 2.0 + 180.0, 270.0)) < 0.5 && (p.rotation - 18.0).abs() < 0.01);
            verdict(done && exact, format!("{} card on the board, at {pose:?} (asked: ({:.0}, 270), 18 degrees)", drive.with(|g, _| board(g)).await, game::WIDTH / 2.0 + 180.0))
        })
        .await;
```

### Turn the selected cards over

**When you want this.** A button that flips the chosen cards, or any rule that hides or
reveals a card. The flip is animated: the card squeezes across.

**The shape.** `table.flip(card, None)` for each card; `card.face_up` tells which side shows.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
            "flip" => {
                if let Some(hand) = self.hand {
                    let world = &self.cards.table.cards;
                    let chosen: Vec<CardId> = world.pile(hand).map(|p| p.cards().iter().copied().filter(|c| world.card(*c).is_some_and(|c| c.selected)).collect()).unwrap_or_default();
                    for c in chosen {
                        let _ = self.cards.table.flip(c, None);
                    }
                }
            }
```

**Watch for.** Hit testing follows what is drawn: a flipping card is squeezed across, so a
click during the flip hits the narrow card.

## Input on cards and the player's settings

### Decide which cards may be selected or dragged from the game's own state

**When you want this.** Only some cards should respond: a hand card is selectable only
while the player is choosing, the deck's draw pile is never dragged, and on another table
any revealed card may be moved.

**The shape.** The table takes two rule closures, `set_can_select` and `set_can_drag`, each
`Box<dyn Fn(&CardWorld, CardId) -> bool>`. They cannot borrow the game, so the game keeps
the facts they need in a small `Copy` struct behind an `Rc<Cell<..>>`, and refreshes it
whenever the table, the stage or the hand changes.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
#[derive(Clone, Copy, Default)]
struct Rules {
    mode: usize,
    stage: u8,
    hand: Option<PileId>,
    draw: Option<PileId>,
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
        let rules = Rc::new(Cell::new(Rules::default()));
        let r = rules.clone();
        table.set_can_select(Some(Box::new(move |world, card| {
            let r = r.get();
            let pile = world.card(card).and_then(|c| c.pile());
            (r.mode == DEALER && pile != r.draw) || (r.stage == 1 && pile.is_some() && pile == r.hand)
        })));
        let r = rules.clone();
        table.set_can_drag(Some(Box::new(move |world, card| world.card(card).and_then(|c| c.pile()) != r.get().draw)));
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
    fn sync_rules(&self) {
        let draw = self.deck.and_then(|d| self.cards.table.cards.deck(d)).map(|d| d.draw_pile());
        self.rules.set(Rules { mode: self.mode, stage: self.stage, hand: self.hand, draw });
    }
```

**Watch for.** Call the refresh (`sync_rules`) after every change the closures read - the
sample calls it at the end of set-up, after each deal, roll and bank - or the rules act on
stale facts.

### Turn a hidden card over when it is clicked

**When you want this.** Input on cards as a rule: on the dealer table a click on a face-down
card in a player's hand reveals it.

**The shape.** React to `TableEvent::CardClicked(card)` in the event drain; check the card's
`face_up` and pile; clear the selection the click made and `flip` it.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
                TableEvent::CardClicked(card) if self.mode == DEALER => {
                    let draw = self.rules.get().draw;
                    let t = &mut self.cards.table;
                    if let Some(c) = t.cards.card_mut(card) {
                        if !c.face_up && c.pile() != draw {
                            c.selected = false;
                            let _ = t.flip(card, None);
                        }
                    }
                }
```

**Watch for.** The click also went through the selection rule, so the handler resets
`selected` before flipping.

**See also.** "Drain the table's events every frame and react to them" (where this arm
sits); "Decide which cards may be selected or dragged from the game's own state".

### Inspect a card at a larger size on right click or long press

**When you want this.** Let the player look closely at a card: right-click with a mouse, or
press and hold on a touch screen; click or tap anywhere to close.

**The shape.** The table raises `TableEvent::InspectRequested(card)` for both gestures (the
long press is timed on the input clock, `AttachOptions::long_press_seconds`). The game keeps
the card's face key, disables the table's input while the inspector shows, and draws the
artwork large with `cards.draw_artwork(.., DrawImageFit::Contain)` over a dark veil. Its own
click handler closes it.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
                TableEvent::InspectRequested(card) => {
                    if let Some(c) = self.cards.table.cards.card(card) {
                        self.inspect = Some(c.definition().face.clone());
                        self.cards.table.set_input_enabled(false);
                    }
                }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
        if let Some(key) = self.inspect.clone() {
            hud.rectangle(CX, HEIGHT / 2.0, WIDTH, HEIGHT, Color::from_rgba(3, 11, 18, 235), RectangleOptions::default());
            self.cards.draw_artwork(engine, &mut hud, &key, Vector2::new(CX, 372.5), SizeF::new(520.0, 675.0), 0.0, 1.0, DrawImageFit::Contain);
            hud.text(&key, CX, 736.0, &font, 17.0, GOLD, TextOptions::default());
            hud.text("Click anywhere to return", CX, 772.0, &font, 16.0, CREAM, TextOptions::default());
        }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
    fn click(&mut self, at: Vector2) {
        if self.inspect.is_some() {
            self.inspect = None;
            self.cards.table.set_input_enabled(true);
            return;
        }
```

The walkthrough right-clicks a hand card and checks both the inspector and the larger
redraw (`cards.texture_size(face)` before and after):

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/selftest/mod.rs
    report
        .run("classic: a right click inspects a card, and its texture is drawn again larger", async {
            let card = *drive.hand().await.get(1).ok_or("no card")?;
            let face = drive.faces(&[card]).await.pop().ok_or("no face")?;
            let before = drive.with(|g, _| g.cards.texture_size(&face)).await.ok_or("the face has no texture")?;
            let at = drive.card_at(card).await.ok_or("no visual")?;
            let (x, y) = drive.client(at)?;
            action(&format!("right-click {x:.1} {y:.1}"));
            let shown = wait_for(3.0, || drive.game(|g, _| g.inspect.as_deref() == Some(face.as_str())).unwrap_or(false)).await;
            let larger = wait_for(5.0, || drive.game(|g, _| g.cards.texture_size(&face).is_some_and(|s| s.width > before.width)).unwrap_or(false)).await;
            let after = drive.with(|g, _| g.cards.texture_size(&face)).await.unwrap_or_default();
            drive.click_at(Vector2::new(640.0, 400.0)).await?;
            let closed = wait_for(2.0, || drive.game(|g, _| g.inspect.is_none()).unwrap_or(false)).await;
            let device = drive.with(|_, e| e.presentation().device_transform().scale).await;
            verdict(shown && larger && closed, format!("{face}: inspector shown {shown}, its 520 x 675 box is {:.0} x {:.0} device pixels; texture {}x{} -> {}x{}; closed by a click {closed}", 520.0 * device, 675.0 * device, before.width, before.height, after.width, after.height))
        })
        .await;
```

**Watch for.**
- The texture is drawn again larger when the inspector's box needs more pixels than the
  texture has (in steps of 1.5); the walkthrough checks the texture's width grew.
- `draw_artwork` draws any key, not only cards on the table: the gallery uses it too.

### Give the player sound, reduced motion and animation speed switches

**When you want this.** Accessibility and comfort settings for the table: sound on or off,
reduced motion, and a faster or slower animation.

**The shape.** Plain fields and setters on the table: `sound_enabled`, `reduced_motion`,
`animation_speed()` / `set_animation_speed(x)`. The footer buttons toggle and cycle them, and
their labels read them back.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
            "sound" => self.cards.table.sound_enabled = !self.cards.table.sound_enabled,
            "motion" => self.cards.table.reduced_motion = !self.cards.table.reduced_motion,
            "speed" => {
                let s = self.cards.table.animation_speed();
                let next = if s == 1.0 { 2.0 } else if s == 2.0 { 0.5 } else { 1.0 };
                let _ = self.cards.table.set_animation_speed(next);
            }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
        hud.rectangle(CX, 777.0, WIDTH, 46.0, BAR, RectangleOptions::default());
        let t = &self.cards.table;
        Self::button(&mut hud, "sound", if t.sound_enabled { "SOUND ON" } else { "SOUND OFF" }, 42.0, 758.0 - 4.0, 155.0, false);
        Self::button(&mut hud, "motion", if t.reduced_motion { "MOTION OFF" } else { "MOTION ON" }, 213.0, 758.0 - 4.0, 165.0, false);
        Self::button(&mut hud, "speed", &format!("SPEED {}×", t.animation_speed()), 394.0, 758.0 - 4.0, 155.0, false);
        Self::button(&mut hud, "reset", "RESET TABLE", 1060.0, 758.0 - 4.0, 175.0, false);
```

**Watch for.** Speed changes the deal's length but not the shuffle's (it stays with its
sound); reduced motion skips the wait for the riffle.

### Score and label the cards from their definitions and resting poses

**When you want this.** Showing each card's value under it, a total per hand, or the number
of cards left in the deck - all read from the table, never kept twice.

**The shape.** `card.definition().value` for the score; `table.card_target_pose(card)` for
where a card will rest (not where it is mid-flight); `area.bounds()` for a label over an
area; `pile.count()` for the cards left; `deck.name()` for the deck's name.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
    fn card_hud(&self, hud: &mut DrawList) {
        let font = FontKey::new(FONT);
        let t = &self.cards.table;
        if self.mode != DICE {
            if let Some(deck) = self.deck.and_then(|d| t.cards.deck(d)) {
                let count = t.cards.pile(deck.draw_pile()).map_or(0, |p| p.count());
                hud.text(&format!("{} · {}", deck.name().to_uppercase(), count), 130.0, 186.0, &font, 13.0, MUTED, TextOptions::default());
            }
            hud.text("DISCARDS", 1148.0, 200.0, &font, 13.0, MUTED, TextOptions::default());
            if let Some(hand) = self.hand {
                for c in t.cards.pile(hand).map(|p| p.cards().to_vec()).unwrap_or_default() {
                    if let (Some(pose), Some(card)) = (t.card_target_pose(c), t.cards.card(c)) {
                        hud.text(&format!("+{}", card.definition().value), pose.center.x, 560.0, &font, 18.0, GOLD, TextOptions::default());
                    }
                }
            }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
    fn dealer_hud(&self, hud: &mut DrawList) {
        let font = FontKey::new(FONT);
        let t = &self.cards.table;
        if let Some(deck) = self.deck.and_then(|d| t.cards.deck(d)) {
            hud.text(&format!("DECK - {} cards", t.cards.pile(deck.draw_pile()).map_or(0, |p| p.count())), CX, 220.0, &font, 15.0, MUTED, TextOptions::default());
        }
        for a in &self.players {
            let Some(area) = t.area(*a) else { continue };
            let Some(pile) = t.cards.pile(area.pile()) else { continue };
            let points: i32 = pile.cards().iter().filter_map(|c| t.cards.card(*c)).filter(|c| c.face_up).map(|c| c.definition().value).sum();
            let b = area.bounds();
            hud.text(&format!("{} - {} points", pile.name().to_uppercase(), points), b.center().x, b.top() - 15.0, &font, 15.0, GOLD, TextOptions::default());
        }
        let line = if t.is_dealing() { "Dealing one card at a time: player 1, player 2, player 3..." } else { "Click a hidden card to flip it. Select or drag revealed cards around the table." };
        hud.text(line, CX, 665.0, &font, 15.0, CREAM, TextOptions::default());
```

**Watch for.** The targets and the win message (`update_score`, `target`) are demo rules;
the points are sums of `CardDefinition` values the decks were given.

## Dice

### Put a set of dice on the table: pips, polyhedral, any number of sides, percentile

**When you want this.** Dice in a game: five six-sided dice with pips, a polyhedral set
(d4 to d20), dice of an unusual size, or a percentile pair.

**The shape.** `Die::traditional()` (a d6 with pip faces), `Die::new(sides)?` (numbered
faces), `Die::percentile_tens()` / `Die::percentile_units()`; each is placed with
`table.add_die(die, center, Some(size))`. The sample then spaces whatever set it made evenly
across the table by setting each die's `center` through `die_mut`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
            DICE => {
                let sets: [&[u32]; 4] = [&[6, 6, 6, 6, 6], &[4, 6, 8, 12, 20], &[7, 7, 7, 7, 7], &[10, 10]];
                let sides = sets[self.dice_set];
                for (i, &n) in sides.iter().enumerate() {
                    let die = if self.dice_set == 3 {
                        if i == 0 {
                            Die::percentile_tens()
                        } else {
                            Die::percentile_units()
                        }
                    } else if self.dice_set == 0 {
                        Die::traditional()
                    } else {
                        Die::new(n).map_err(e)?
                    };
                    self.cards.table.add_die(die, Vector2::new(250.0 + i as f32 * 185.0, 380.0), Some(115.0)).map_err(e)?;
                }
                self.layout_dice();
                self.message = "Roll, click dice to HOLD, then reroll once or bank the total.".to_string();
                let keys = self.dice_keys();
                self.prepare_keys(keys);
                return Ok(());
            }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
    fn layout_dice(&mut self) {
        let n = self.cards.table.dice().len();
        let step = 220f32.min((WIDTH - 400.0) / n.max(1) as f32);
        let ids: Vec<_> = self.cards.table.dice().iter().map(|d| d.id()).collect();
        for (i, id) in ids.into_iter().enumerate() {
            if let Some(d) = self.cards.table.die_mut(id) {
                d.center = Vector2::new(CX + (i as f32 - (n as f32 - 1.0) / 2.0) * step, 380.0);
            }
        }
    }
```

**Watch for.** Changing the set is a full set-up again (the sample's dice button bumps
`dice_set` and calls `setup`), so the table's generator is reseeded with the new set.

### Work out the artwork a set of dice needs

**When you want this.** Before the first roll, fetch and draw the textures the dice use: the
face artwork of each die (the pips) and the shape of each die by its number of sides.

**The shape.** Each die's `faces()` may name an artwork key; `catalog::die_shape_key(sides)`
names the shape (`dice/d6.svg`, `dice/d20.svg` ...). Collect them without duplicates and
prepare them like a deck's keys.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
    fn dice_keys(&self) -> Vec<String> {
        let mut keys: Vec<String> = Vec::new();
        for d in self.cards.table.dice() {
            for f in d.die.faces() {
                if let Some(a) = &f.artwork {
                    if !keys.contains(a) {
                        keys.push(a.clone());
                    }
                }
            }
            let shape = codebrix_gameengine_cardsanddice::catalog::die_shape_key(d.die.face_count());
            if !keys.contains(&shape) {
                keys.push(shape);
            }
        }
        keys
    }
```

### Roll, hold and reroll the dice once

**When you want this.** A dice round: ROLL, click dice to HOLD them, REROLL the rest once,
or bank the total.

**The shape.** `table.roll()` rolls every die that is not held, decided at once from the
table's generator and animated afterwards. A click on a die holds it (`die.held`); the game
tracks only its own stage.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
        if self.mode == DICE {
            self.cards.table.roll();
            if self.stage == 1 {
                self.stage = 2;
                self.message = "Dice settling…".to_string();
            } else {
                self.stage = 1;
                self.message = "Click dice to HOLD. Reroll once, or bank this roll.".to_string();
            }
            self.sync_rules();
            return;
        }
```

The walkthrough clicks the first die's centre (mapped to playfield coordinates with
`playfield_point`), checks it is held, rerolls and checks the held die kept its face:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/selftest/mod.rs
            drive.press("act").await?;
            if !drive.wait_settled(6.0).await {
                return Err("the roll did not settle".to_string());
            }
            first_roll = drive.with(|g, _| dice(g)).await;
            let center = drive.with(|g, _| g.cards.table.dice().first().map(|d| g.cards.playfield_point(d.center))).await.ok_or("no die")?;
            drive.click_at(center).await?;
            let held = wait_for(2.0, || drive.game(|g, _| g.cards.table.dice().first().is_some_and(|d| d.die.held)).unwrap_or(false)).await;
            drive.press("act").await?;
            drive.wait_settled(6.0).await;
            let second = drive.with(|g, _| dice(g)).await;
            let stage = drive.with(|g, _| g.stage).await;
            verdict(first_roll.iter().all(|v| v.is_some()) && held && second.first() == first_roll.first() && stage == 2, format!("{drawn} of {keys} dice artworks are textures; first roll {first_roll:?}, die 1 held {held}, reroll {second:?}"))
```

**Watch for.**
- `roll_to` rolls to faces decided elsewhere; share faces between programs as data, not
  seeds.
- The same table set up twice rolls the same faces (the table is reseeded at set-up).

### Score dice, including a percentile pair, and label each die

**When you want this.** Adding up the dice, reading a percentile roll as one number, and
naming each die under it.

**The shape.** `die.result()` is the face shown once settled (`None` before a roll);
`face.value` its value. `Die::percentile_result(&tens, &units)` combines a percentile pair.
`die.face_count()` names the die for its label.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
        let t = &self.cards.table;
        self.score = if self.mode == DICE {
            let dice = t.dice();
            if self.dice_set == 3 && dice.len() == 2 && dice.iter().all(|d| d.die.result().is_some()) {
                Die::percentile_result(&dice[0].die, &dice[1].die).unwrap_or(0)
            } else {
                dice.iter().map(|d| d.die.result().map_or(0, |f| f.value)).sum()
            }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
            let dice = t.dice();
            for (i, d) in dice.iter().enumerate() {
                let label = if self.dice_set == 3 { if i == 0 { "TENS".to_string() } else { "UNITS".to_string() } } else { format!("D{}", d.die.face_count()) };
                hud.text(&label, d.center.x, 505.0, &font, 15.0, MUTED, TextOptions::default());
            }
```

## Following a rules engine on the table

### Build decks whose cards carry the rules card as data

**When you want this.** The rules live in their own crate with their own card
types; the table needs table cards with faces and backs. When the player clicks
a table card, the game must know which rules card it is.

**The shape.** One deck per rules deck is created in the table's `CardWorld`
from `CardDefinition`s: key, name, face key, the shared back, and the rules
card itself as the definition's data (`with_data`). `data_as::<RulesCard>()`
reads it back from any table card.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/session.rs
        let world = &mut table.cards;
        let deck = |world: &mut codebrix_gameengine_cardsanddice::CardWorld, name: &str, defs: Vec<CardDefinition>| {
            world.create_deck(defs, DeckOptions { name: name.to_string(), copies: 1, seed: Some(1) }).map_err(err)
        };
        let def = |key: String, name: &str, face: String, data: RulesCard| -> Result<CardDefinition, String> {
            Ok(CardDefinition::new(key, name, face).map_err(err)?.with_back(CELESTIAL_BACK).with_data(data))
        };
        let site_deck = deck(world, "Site deck", discoveries.iter().map(|d| def(d.id.clone(), &d.title, face_key(&d.id), RulesCard::Discovery(d.clone()))).collect::<Result<_, _>>()?)?;
        let tablet_deck = deck(world, "Tablet deck", tablets.iter().map(|t| def(t.id.clone(), &t.title, face_key(&t.id), RulesCard::Tablet(t.clone()))).collect::<Result<_, _>>()?)?;
        let expedition_deck = deck(
            world,
            "Expedition deck",
            specialists.iter().map(|s| def(format!("specialist-{}", role_key(s.role)), &s.title, specialist_face_key(s.role), RulesCard::Specialist(s.clone()))).collect::<Result<_, _>>()?,
        )?;
        let favor_deck = deck(world, "Favor deck", favors.iter().map(|f| def(f.id.clone(), &f.title, favor_face_key(f), RulesCard::Favor(f.clone()))).collect::<Result<_, _>>()?)?;
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/session.rs
    /// The rules card behind a table card.
    pub fn rules_card(table: &CardsAndDiceTable, card: CardId) -> Option<RulesCard> {
        table.cards.card(card)?.definition().data_as::<RulesCard>().cloned()
    }
```

**Watch for.** Specialists come in equal copies that share one face key; the
session finds "a copy in this pile, else any copy" rather than a fixed card id.

### Translate rule-engine events into queued table steps

**When you want this.** The rules engine decides everything at once and
reports events; the table should then show them one after another - a flip,
then the card going to the hand, then a refill - each waiting for the last.

**The shape.** `TableSession` owns the rules engine. `apply` hands an action
to the engine, clears its event list, and `translate`s the events into named
steps with an optional hold time (scaled by the animation speed, zero with
reduced motion) on a `PresentationQueue`. `update_queue` drains the table's
events, ticks the queue and starts each ready step against the table; a
started step remembers its event so the driver can react (open the newspaper,
update the standings) exactly when the table shows it.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/session.rs
//! One game on the table: owns the rules engine and lays its state out on the
//! CardsAndDice table. Every rules card is one table card of a deck per rules deck (the rules card is the card's
//! data); every engine event becomes a queued table step (a deal, a flip, a roll, a gather), drained one step at a
//! time. The session never decides a rule: actions go through [`TableSession::apply`] to the engine, and only the
//! events that come back move cards.
//!
//! DICE: the engine rolls. The table's three traditional dice then tumble to the engine's values through the table's
//! `roll_to` (a roll decided elsewhere: no random number drawn). [`FixedFaceRandom`], a random source that can only
//! answer one face, forces a die rolled by hand.
//!
//! HANDS: only the current team's hand and specialist shelf are on the table (a Fan and a Row); the other teams'
//! cards wait in piles with no area and change places when a turn starts.
//!
//! The table itself is not owned here: in the browser the CardsAndDice attachment owns it (it draws it and feeds it
//! the pointer), so every call takes it.
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/session.rs
    /// Applies one action to the engine and queues the table animation of every event it raised.
    pub fn apply(&mut self, table: &CardsAndDiceTable, action: GameAction) -> Result<ApplyResult, IllegalAction> {
        let result = self.engine.apply(action)?;
        self.engine.clear_events();
        self.translate(table, &result.events);
        Ok(result)
    }

    /// Advances the presentation queue by `seconds` (call it after the table's own update, once a frame). The table's
    /// events are drained here every update (the table holds its queue of steps until they are taken) and kept for
    /// the game ([`take_table_events`](Self::take_table_events)).
    pub fn update_queue(&mut self, table: &mut CardsAndDiceTable, seconds: f64) {
        self.table_events.extend(table.take_events());
        self.queue.tick(seconds.max(0.0));
        for _ in 0..STEPS_PER_UPDATE {
            let busy = table.is_animating();
            match self.queue.next_ready(busy) {
                Some(step) => self.begin(table, step),
                None => break,
            }
            self.table_events.extend(table.take_events());
        }
    }

    /// Advances the table and the queue by `seconds` (headless use: in the browser the attachment updates the table).
    pub fn update(&mut self, table: &mut CardsAndDiceTable, seconds: f64) {
        self.table_events.extend(table.take_events());
        let _ = table.update(seconds.max(0.0));
        self.update_queue(table, seconds);
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/session.rs
    fn hold(table: &CardsAndDiceTable, seconds: f64) -> f64 {
        if table.reduced_motion {
            0.0
        } else {
            seconds / (table.animation_speed() as f64).max(0.25)
        }
    }

    fn push(&mut self, name: String, action: Move, event: Option<GameEvent>, hold: f64) {
        self.queue.enqueue(name, Step { action, event }, hold);
    }

    fn translate(&mut self, table: &CardsAndDiceTable, events: &[GameEvent]) {
        for e in events {
            self.translated.insert(event_kind(e));
            let ev = Some(e.clone());
            match e {
                GameEvent::SeasonStarted { season } => self.push(format!("season {}", season.year), Move::Season(season.clone()), ev, Self::hold(table, 0.6)),
                GameEvent::TurnStarted { team_name } => self.push(format!("turn {team_name}"), Move::Turn(team_name.clone()), ev, 0.0),
                GameEvent::DiceRolled { values, .. } => self.push("roll".into(), Move::Roll(values.clone()), ev, Self::hold(table, 0.2)),
                GameEvent::DieRerolled { index, value, .. } => self.push("reroll".into(), Move::Reroll { index: *index, value: *value }, ev, Self::hold(table, 0.2)),
                GameEvent::SiteExcavated { team_name, slot, card, .. } => {
                    self.push(format!("flip {}", card.id), Move::Flip { slot: *slot, id: card.id.clone() }, ev, Self::hold(table, 0.5));
                    self.push(format!("to hand {}", card.id), Move::ToHand { team: team_name.clone(), id: card.id.clone() }, None, 0.0);
                }
                GameEvent::SiteRefilled { slot, card, .. } => self.push(format!("refill site {slot}"), Move::RefillSite { slot: *slot, id: card.as_ref().map(|c| c.id.clone()) }, ev, 0.0),
                GameEvent::SpecialistRecruited { team_name, slot, card } => {
                    self.push(format!("recruit {}", card.title), Move::Recruit { team: team_name.clone(), slot: *slot, card: card.clone() }, ev, 0.0)
                }
                GameEvent::ExpeditionRefilled { slot, card, .. } => self.push(format!("refill expedition {slot}"), Move::RefillExpedition { slot: *slot, card: card.clone() }, ev, 0.0),
                GameEvent::TabletDrawn { team_name, card } => {
                    self.push(format!("tablet {}", card.id), Move::Tablet { team: team_name.clone(), id: card.id.clone() }, ev, 0.0);
                    self.push("sort hand".into(), Move::SortHand, None, 0.0);
                }
                GameEvent::TabletSpent { card, .. } => self.push(format!("spend tablet {}", card.id), Move::SpendTablet { id: card.id.clone() }, ev, 0.0),
                GameEvent::Surveyed { slot, removed, added, .. } => {
                    self.push(format!("survey {slot}"), Move::Survey { removed: removed.id.clone() }, ev, Self::hold(table, 0.2));
                    self.push(format!("survey deal {slot}"), Move::SurveyDeal { slot: *slot, added: added.id.clone() }, None, 0.0);
                }
                GameEvent::ReportPublished { team_name, report } => self.push(format!("report {}", report.title()), Move::Report { team: team_name.clone(), report: report.clone() }, ev, Self::hold(table, 0.4)),
                GameEvent::FavorDrawn { card, .. } => {
                    self.push(format!("favor {}", card.id), Move::Favor { id: card.id.clone() }, ev, Self::hold(table, 1.4));
                    self.push(format!("favor away {}", card.id), Move::FavorAway { id: card.id.clone() }, None, 0.0);
                }
                GameEvent::HandLimitDiscard { card_id, .. } => self.push(format!("discard {card_id}"), Move::Discard { id: card_id.clone() }, ev, 0.0),
                GameEvent::TurnEnded { .. } => self.push("turn ended".into(), Move::TurnEnded, ev, 0.0),
                // WorkerGained, WorkersSpent, JournalEntryAdded and GameEnded move no card: the HUD and the panes show
                // them when their step comes up.
                other => self.push(event_kind(other).to_string(), Move::Nothing, ev, 0.0),
            }
        }
    }
```

**Watch for.**
- The session never decides a rule: only events that come back from the
  engine move cards.
- `update` (table and queue) is for headless runs; in the browser the
  attachment updates the table and the game calls `update_queue` only.
- A host test plays a whole game and asserts that every event kind the engine
  raised was translated (`every_event_kind_of_the_engine_is_translated_over_a_whole_game`).

### Roll the table's dice to values the rules decided

**When you want this.** The rules engine rolls the dice (seeded, testable);
the table should tumble its dice and land on exactly those faces.

**The shape.** For each die in play the session finds the face index of the
engine's value (`face_index_of_value`) and calls `table.roll_to(&results)` -
a roll decided elsewhere, so the table draws no random number. Unused dice
are parked off the table.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/session.rs
    fn roll_to(&mut self, table: &mut CardsAndDiceTable, values: &[i32], only: Option<usize>) {
        let count = values.len().min(self.dice.len());
        self.dice_in_play = count;
        self.place_dice(table, count);
        let mut results = Vec::new();
        for (i, value) in values.iter().enumerate().take(count) {
            if only.is_none_or(|o| o == i) {
                if let Some(face) = table.die(self.dice[i]).and_then(|d| d.die.face_index_of_value(*value)) {
                    results.push((self.dice[i], face));
                }
            }
        }
        let _ = table.roll_to(&results);
        for d in &self.dice {
            if let Some(die) = table.die_mut(*d) {
                die.die.held = false;
            }
        }
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/session.rs
    #[test]
    fn the_table_dice_show_the_engine_values_after_a_roll() {
        let (mut session, mut table) = started(31);

        session.apply(&table, GameAction::Roll).unwrap();
        session.settle(&mut table, 600.0);

        let values = session.engine().state().dice().to_vec();
        assert_eq!(session.dice_in_play(), values.len());
        for (i, v) in values.iter().enumerate() {
            assert_eq!(table.die(session.dice()[i]).unwrap().die.result().unwrap().value, *v);
        }
    }
```

**Watch for.** The CardsAndDice table's seed does not reproduce another
implementation's sequence: share faces and orders as data (`roll_to`,
`shuffle_to_order`), not seeds (CardsAndDice AGENT-README, 2. THE DECKS AND
THE TABLE).

**See also.** "Roll, hold and reroll the dice once" (a roll the table decides
itself).

## Textures and preparation

### Fetch only what a table shows, then draw its textures before the action

**When you want this.** Every table: each artwork is drawn once into a texture, and a deck
that is dealt before its textures exist shows placeholders. Fetch the deck's documents when
the table is chosen (the tarot's large documents only when the tarot table is), then prepare
the textures, then deal.

**The shape.** `table.artwork_keys_for_cards(&cards)` gives a deck's faces and backs. Keys
the store lacks go to the page (the load queue); when every key is in the store the game
starts `cards.prepare(keys)`, which draws a few textures per frame. A key that failed to
load shows a message instead.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
    fn prepare_deck(&mut self, deck: DeckId) {
        let cards: Vec<CardId> = self.cards.table.cards.deck(deck).map(|d| d.cards().to_vec()).unwrap_or_default();
        let keys = self.cards.table.artwork_keys_for_cards(&cards);
        self.prepare_keys(keys);
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
        // The documents the table waits for, then its textures, then the action asked for meanwhile.
        if let Some(keys) = &self.pending_keys {
            if keys.iter().all(|k| self.cards.artwork.contains(k)) {
                let keys = self.pending_keys.take().unwrap_or_default();
                self.timing.documents_at = Some(web::now_ms());
                self.preparation = Some(self.cards.prepare(keys.iter().map(String::as_str)));
            } else if let Some(k) = keys.iter().find(|k| self.cards.artwork.failure(k).is_some()) {
                self.message = format!("Card artwork could not be loaded ({}). Choose another table or reset it.", self.cards.artwork.failure(k).unwrap_or_default());
            }
        }
```

**Watch for.**
- Preparing keys whose documents are not loaded fails with "not loaded": load first, then
  prepare.
- Every key of a preparation is protected from eviction while it runs and for
  `TexturePolicy::preparation_grace_frames` frames after it completes, so a deck prepared on
  another screen is still there when its table opens - within that grace period.
- Raise `AttachOptions::draws_per_frame` to prepare faster at the cost of longer frames;
  lower it to keep the frame rate.
- Choosing another table while a preparation runs cancels it (`cancel_preparation` at
  set-up).

**See also.** The CardsAndDice AGENT-README, THE FRONTEND SIDE, 5. TEXTURES, and PERFORMANCE
TIPS.

### Hold the player's action until the table's textures are ready, then run it

**When you want this.** The player clicks SHUFFLE & DEAL (or DEAL 3 EACH) before the deck's
artwork is ready. Rather than ignore the click, remember it and run it as soon as the
textures are drawn.

**The shape.** A small `After` enum names the deferred action. Each action first asks
`wait_for_artwork`, which stores the action (only the first one) and answers true while the
documents are pending or the preparation is incomplete - or shows the error. The per-frame
step notices the preparation completing and runs the stored action.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
/// What a deferred action is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum After {
    /// The main button (deal, replace, roll ...).
    Act,
    /// DEAL 3 EACH.
    DealPlayers,
    /// DEAL TO A POINT.
    DealPoint,
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
    /// Whether every texture of the table's decks is drawn.
    pub fn textures_ready(&self) -> bool {
        self.pending_keys.is_none() && self.preparation.and_then(|p| self.cards.preparation(p)).is_some_and(|p| p.is_complete() && p.error.is_none())
    }

    fn wait_for_artwork(&mut self, action: After) -> bool {
        if let Some(err) = self.preparation.and_then(|p| self.cards.preparation(p)).and_then(|p| p.error.clone()) {
            self.message = format!("Card artwork could not be drawn ({err}). Choose another table or reset it.");
            return true;
        }
        if self.pending_keys.is_some() || self.preparation.and_then(|p| self.cards.preparation(p)).is_some_and(|p| !p.is_complete()) {
            self.after.get_or_insert(action);
            return true;
        }
        false
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
        if self.timing.textures_at.is_none() && self.textures_ready() {
            self.timing.textures_at = Some(web::now_ms());
            self.timing.frames_to_textures = self.frames - self.setup_frame;
            if let Some(action) = self.after.take() {
                match action {
                    After::Act => self.act(),
                    After::DealPlayers => self.deal_players(),
                    After::DealPoint => self.deal_point(),
                }
            }
        }
```

**Watch for.** A preparation can complete with an error (`p.error`); `textures_ready` treats
that as not ready, and `wait_for_artwork` reports it instead of waiting forever.

### Show the preparation's progress as a bar on the table

**When you want this.** While a deferred action waits, show how far the fetching and drawing
has got.

**The shape.** Progress counts in two halves: documents in the store (first half), then the
preparation's own `progress()` (second half). `cards.preparation(id)` gives `total`,
`completed`, `error`, `progress()` and `is_complete()`. The bar is drawn into the HUD only
while an action waits.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
    /// The preparation's progress (0 to 1), or None when there is nothing to wait for.
    pub fn preparing(&self) -> Option<f64> {
        if let Some(keys) = &self.pending_keys {
            let loaded = keys.iter().filter(|k| self.cards.artwork.contains(k)).count();
            return Some(0.5 * loaded as f64 / keys.len().max(1) as f64);
        }
        let p = self.cards.preparation(self.preparation?)?;
        (!p.is_complete()).then(|| 0.5 + 0.5 * p.progress())
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
        if self.after.is_some() {
            if let Some(progress) = self.preparing() {
                hud.rectangle(CX, 590.0, 580.0, 100.0, BAR, RectangleOptions { stroke: GOLD, stroke_width: 1.0, corner_radius: 12.0, ..RectangleOptions::default() });
                hud.text(&format!("Preparing cards - {:.0} %", progress * 100.0), CX, 571.0, &font, 19.0, CREAM, TextOptions::default());
                hud.rectangle(CX, 606.0, 520.0, 14.0, Color::rgb(0x28, 0x45, 0x4b), RectangleOptions { corner_radius: 6.0, ..RectangleOptions::default() });
                let filled = progress as f32 * 520.0;
                if filled > 0.0 {
                    hud.rectangle(CX - 260.0 + filled / 2.0, 606.0, filled, 14.0, GOLD, RectangleOptions { corner_radius: 6.0, ..RectangleOptions::default() });
                }
            }
        }
```

### Prepare a new game's first cards before dealing them

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs

**When you want this.** Each artwork is drawn into a GPU texture the first time
the table needs it, a few per frame; dealing before the faces are ready would
show placeholders. You want the deal to wait, with a progress bar.

**The shape.** `begin` sets the new game up on the table (decks, areas, dice)
without dealing, lists the keys the first deal shows (the card back, the dice
pips, the Expedition Row's faces, the teams' tablets, the first season) and
asks `cards.prepare(keys)` for a preparation id. Every frame, `step` deals
(`driver.start_game`) once the preparation is complete; meanwhile the HUD
paints the progress. The table is drawn every frame during the wait, because
drawing is what draws the waiting textures. The HUD pieces are prepared the
same way the moment the assets arrive.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/game.rs
    /// The loaded assets (the page hands them over once loading is done); the HUD pieces are prepared at once.
    pub fn set_assets(&mut self, assets: Rc<Assets>) {
        let mut keys: Vec<String> = DECO_PIECES.iter().map(|k| hud_key(k)).collect();
        keys.extend(goddesstemplediscovery_rules::content::teams().iter().map(|t| hud_key(&t.art_key)));
        keys.retain(|k| self.cards.artwork.contains(k));
        self.cards.prepare(keys.iter().map(String::as_str));
        self.assets = Some(assets);
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/game.rs
    /// A new game: the table is set, and the deal waits for the textures of what it shows first.
    pub fn begin(&mut self, setup: GameSetup) -> Result<(), String> {
        self.timing = Timing { game_asked_at: Some(web::now_ms()), ..Timing::default() };
        self.driver.new_game(setup, &mut self.cards.table, WIDTH)?;
        let mut keys = vec![goddesstemplediscovery_game::session::CELESTIAL_BACK.to_string()];
        keys.extend((1..=6).map(|i| format!("dice/pips/{i}.svg")));
        if let Some(session) = self.driver.session() {
            let state = session.engine().state();
            for s in state.expedition_row().iter().flatten() {
                keys.push(goddesstemplediscovery_game::composer::specialist_face_key(s.role));
            }
            for t in state.teams() {
                keys.extend(t.tablets().iter().map(|c| goddesstemplediscovery_game::composer::face_key(&c.id)));
            }
            keys.extend(state.seasons().first().map(goddesstemplediscovery_game::composer::season_face_key));
        }
        keys.retain(|k| self.cards.artwork.contains(k));
        self.preparation = Some(self.cards.prepare(keys.iter().map(String::as_str)));
        Ok(())
    }

    /// The preparation's progress (0 to 1) while a new game waits for its cards.
    pub fn preparing(&self) -> Option<f64> {
        let p = self.cards.preparation(self.preparation?)?;
        (!p.is_complete()).then(|| p.progress())
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/game.rs
        if self.driver.is_waiting_to_start() && self.preparation.and_then(|p| self.cards.preparation(p)).is_none_or(|p| p.is_complete()) {
            self.preparation = None;
            self.timing.dealt_at = Some(web::now_ms());
            if let Err(e) = self.driver.start_game(&mut self.cards.table) {
                codebrix_gameengine::logging::warn_once("goddess-start", &format!("the game could not start: {e}"));
            }
        }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/hud.rs
    fn preparation(&self, list: &mut DrawList, deco: &mut dyn DecoDrawer, layout: TableLayout, progress: f64) {
        let cx = layout.centre_x();
        let r = Rect::create(cx - 300.0, 330.0, 600.0, 120.0);
        rect_fill(list, r, Color::from_rgba(8, 13, 26, 240), GOLD, 1.5, 0.0, 1.0);
        Self::corners(deco, list, r, 26.0);
        let percent = (progress.clamp(0.0, 1.0) * 100.0).round() as i64;
        self.tracked(list, &format!("PREPARING THE CARDS · {percent}%"), cx, 365.0, Face::Bold, 15.0, LIMESTONE, 0.1, TextAlign::Center, 1.0);
        list.rectangle(cx, 405.0, 520.0, 12.0, Color::from_rgba(42, 75, 141, 160), RectangleOptions { stroke: GOLD_DEEP, stroke_width: 1.0, ..RectangleOptions::default() });
        let filled = progress.clamp(0.0, 1.0) as f32 * 520.0;
        if filled > 0.0 {
            list.rectangle(cx - 260.0 + filled / 2.0, 405.0, filled, 12.0, GOLD, RectangleOptions::default());
        }
    }
```

**Watch for.**
- `keys.retain(|k| self.cards.artwork.contains(k))` keeps the preparation to
  documents the store has; a key it lacks would never complete.
- Every key of a preparation is protected from eviction while it runs and for
  a grace period after (CardsAndDice AGENT-README, 5. TEXTURES).

**See also.** "Fetch only what a table shows, then draw its textures before the
action" and "Show the preparation's progress as a bar on the table" (the same
wait in a page that fetches each table's documents on demand).

### Change the texture budget while the game runs

**When you want this.** The GPU memory the cards may use depends on the device or on what
else the game shows; you want to lower or raise it at run time.

**The shape.** `cards.options.policy` is read every update and draw, so setting its
`budget_bytes` takes effect at the next frame; `cards.set_policy(engine, policy)` applies a
whole `TexturePolicy` at once. A lower budget evicts down to it at once, least recently used
first, never a texture shown in the frame. `cards.cache()` reports `used_bytes()`,
`policy()`, `len()` and `over_budget()`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/selftest/mod.rs
    report
        .run("the texture policy changes at run time: a lower budget evicts down to it at once", async {
            let (used, evicted_before, budget_before) = drive.with(|g, _| (g.cards.cache().used_bytes(), g.cards.stats().textures_evicted, g.cards.options.policy.budget_bytes)).await;
            let lower = (used / 2).max(48 * 1024 * 1024);
            drive.with(move |g, _| g.cards.options.policy.budget_bytes = lower).await;
            let kept = wait_for(3.0, || drive.game(|g, _| g.cards.cache().policy().budget_bytes == lower && !g.cards.cache().over_budget()).unwrap_or(false)).await;
            frames(3).await;
            let (after, evicted) = drive.with(|g, _| (g.cards.cache().used_bytes(), g.cards.stats().textures_evicted)).await;
            drive.with(move |g, e| g.cards.set_policy(e, codebrix_gameengine_cardsanddice::artwork::TexturePolicy { budget_bytes: budget_before, ..g.cards.options.policy })).await;
            let back = drive.with(|g, _| g.cards.cache().policy().budget_bytes).await;
            verdict(
                used > lower && kept && after <= lower && evicted > evicted_before && back == budget_before,
                format!("{:.1} MiB in use, budget lowered to {:.1} MiB: {:.1} MiB after, {} textures evicted; budget back to {:.0} MiB", used as f64 / 1048576.0, lower as f64 / 1048576.0, after as f64 / 1048576.0, evicted - evicted_before, back as f64 / 1048576.0),
            )
        })
        .await;
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/selftest/mod.rs
    async fn budget(&self) -> String {
        self.with(|g, _| {
            let c = g.cards.cache();
            format!("texture memory {:.1} MiB of a {:.0} MiB budget, {} textures cached", c.used_bytes() as f64 / 1048576.0, c.policy().budget_bytes as f64 / 1048576.0, c.len())
        })
        .await
    }
```

**Watch for.** The default budget is 256 MiB; a game showing several large decks at once
may need more (the CardsAndDice AGENT-README, PERFORMANCE TIPS, gives what one card texture
costs).

**See also.** "Attach a CardsAndDice table with a texture budget and the game's label font"
(the budget chosen at attach time).

## Card faces and the artwork catalog

### Compose cards with text drawn as outlines of the game's own font

**When you want this.** Cards the game writes itself - a title, a value, a bundled symbol
in an accent colour, a description that wraps - with no `<text>` element, so they look the
same everywhere and need no system font.

**The shape.** The page fetches each symbol's SVG by catalog key and reads the game's font
bytes with `WebCardFont::from_bytes`. `CardComposer::new(&font)` composes a `CardFace`
(title, value, `symbol_svg`, `description`, `accent`, `description_align`) into a
`ComposedCard`; its `svg` goes into the artwork store with `add_svg(key, bytes)` under a key
of the game's own, and from then on it is artwork like any other (a `CardDefinition` names
it as a face).

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/elements.rs
pub const ELEMENTS: [(&str, &str, CardTextAlign, &str); 4] = [
    ("fire", "#f29b75", CardTextAlign::Left, "Fire warms the hand that holds it and burns the hand that grips it too tightly."),
    ("water", "#80c6dd", CardTextAlign::Center, "Water finds its way around every stone: patient, quiet and certain of the sea."),
    ("earth", "#a2c586", CardTextAlign::Right, "Earth keeps what is planted in it and gives it back a hundredfold in its season."),
    ("air", "#ddccf2", CardTextAlign::Center, "Air carries the seed, the song and the storm, and asks nothing of any of them."),
];
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/elements.rs
pub fn key(element: &str, value: i64) -> String {
    format!("custom/{element}-{value}")
}

/// The catalog key of an element's bundled symbol.
pub fn symbol_key(element: &str) -> String {
    format!("symbols/original/{element}.svg")
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/elements.rs
/// Composes the 24 cards in `font` with the four symbols' documents (element, SVG text) and adds them to the artwork
/// store; returns what each came to.
pub fn compose_all(font: &WebCardFont, symbols: &[(String, String)], artwork: &CardsArtwork) -> Result<Vec<ComposedSummary>, String> {
    let composer = CardComposer::new(font);
    let (left, top, width, height) = CardComposer::DESCRIPTION_BOX;
    let mut out = Vec::new();
    for (element, accent, align, description) in ELEMENTS {
        let symbol = symbols.iter().find(|(e, _)| e == element).map(|(_, s)| s.clone()).ok_or_else(|| format!("no symbol for {element}"))?;
        for value in 1..=6 {
            let mut face = CardFace::new(&element.to_uppercase(), Some(value));
            face.symbol_svg = Some(symbol.clone());
            face.description = description.to_string();
            face.accent = accent.to_string();
            face.description_align = align;
            let card = composer.compose(&face).map_err(|e| format!("{element} {value}: {e}"))?;
            let key = key(element, value);
            artwork.add_svg(&key, card.svg.as_bytes()).map_err(|e| format!("{key}: {e}"))?;
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/main.rs
    // The ELEMENTS table's 24 cards, composed in the game's font with the four bundled symbols (fetched by catalog
    // key), before the game sees the catalog: a table is set up only after that.
    let mut symbols = Vec::new();
    for (element, _, _, _) in elements::ELEMENTS {
        match files::bytes(elements::symbol_key(element)).await.and_then(|b| String::from_utf8(b).map_err(|_| "not UTF-8".to_string())) {
            Ok(text) => symbols.push((element.to_string(), text)),
            Err(e) => {
                status.set(format!("Error: the {element} symbol: {e}"));
                return;
            }
        }
    }
    let composed = WebCardFont::from_bytes(ROBOTO.to_vec()).map_err(|e| e.to_string()).and_then(|font| elements::compose_all(&font, &symbols, &page.artwork));
    let composed = match composed {
        Ok(c) => c,
        Err(e) => {
            status.set(format!("Error: the element cards: {e}"));
            return;
        }
    };
```

**Watch for.**
- The description SHRINKS to fit by default (down to `DESCRIPTION_MIN_SIZE`); read
  `card.description.size`, or choose `TextOverflow::Cut` and read
  `card.description_cut()`.
- `card.missing` lists characters the font lacks (drawn as its missing-glyph box): choose a
  font that covers the text.
- Colours must be CSS hex. The text enters the SVG only as path data, so nothing needs
  escaping.
- A document added again under the same key replaces the old one; the attached table lets
  go of the old texture at its next draw.
- For text on artwork of your own (not the card layout), `compose_text_svg(&font, text,
  &CardTextBox { .. })` gives a `<path>` element to put in your own SVG.

**See also.** The CardsAndDice AGENT-README, TEXT ON CARDS.

### Compose self-contained SVG card faces and test them on the host

**When you want this.** Every card's face is built from data (title, text,
art, numbers) rather than drawn by hand, and each must be a standalone SVG the
CardsAndDice store can read: no fonts, no external references.

**The shape.** `CardFaceComposer` holds the bold, regular and optional
cuneiform `VectorText`s and an `ArtSource` (any `Fn(&str) -> Option<String>`
works). It starts a face with the art inlined in the window and the frame over
it, adds the band, title, text and badges as `<path>` elements, and closes the
`<svg>`. `all_face_jobs()` lists every face a game can deal; the loader and the
tests both walk it. Host tests parse each face with roxmltree and assert the
rules.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/composer.rs
/// Where the composer finds the art: the SVG text of an art key, or `None` when the game has no such picture.
pub trait ArtSource {
    /// The SVG text of an art key.
    fn svg(&self, key: &str) -> Option<String>;
}

impl<F: Fn(&str) -> Option<String>> ArtSource for F {
    fn svg(&self, key: &str) -> Option<String> {
        self(key)
    }
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/composer.rs
    /// Composes one face of the game's content by its job.
    pub fn compose(&mut self, job: &FaceJob) -> String {
        match job {
            FaceJob::Discovery(i) => self.compose_discovery(&content::discoveries()[*i]),
            FaceJob::Tablet(i) => self.compose_tablet(&content::tablets()[*i]),
            FaceJob::Specialist(i) => self.compose_specialist(&content::specialists()[*i]),
            FaceJob::Favor(i) => self.compose_favor(&content::favors()[*i]),
            FaceJob::Season(i) => self.compose_season(&content::seasons()[*i]),
        }
    }
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/composer.rs
/// Every face a game can deal, in this order: the discoveries, the tablets, one face per specialist role, the
/// favors, the seasons.
pub fn all_face_jobs() -> Vec<FaceJob> {
    let mut jobs: Vec<FaceJob> = (0..content::discoveries().len()).map(FaceJob::Discovery).collect();
    jobs.extend((0..content::tablets().len()).map(FaceJob::Tablet));
    let mut roles = Vec::new();
    for (i, s) in content::specialists().iter().enumerate() {
        if !roles.contains(&s.role) {
            roles.push(s.role);
            jobs.push(FaceJob::Specialist(i));
        }
    }
    jobs.extend((0..content::favors().len()).map(FaceJob::Favor));
    jobs.extend((0..content::seasons().len()).map(FaceJob::Season));
    jobs
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/composer.rs
    #[test]
    fn every_face_is_well_formed_self_contained_svg_under_the_size_limit() {
        let mut c = composer(true);
        for (job, svg) in compose_all(&mut c) {
            let doc = roxmltree::Document::parse(&svg).unwrap_or_else(|e| panic!("{}: {e}", job.key()));
            let root = doc.root_element();
            assert_eq!(root.tag_name().name(), "svg", "{}", job.key());
            assert_eq!(root.attribute("viewBox"), Some("0 0 250 400"), "{}", job.key());
            assert!(svg.len() < MAX_BYTES, "{}", job.key());
            assert!(!svg.contains("<text"), "{}", job.key());
            assert!(!svg.contains("<image"), "{}", job.key());
            assert!(!svg.contains("<!--"), "{}", job.key());
            assert!(!svg.replace("xmlns=\"http://www.w3.org/2000/svg\"", "").contains("http"), "{}", job.key());
        }
    }
```

**Watch for.**
- Inlined pictures get an id prefix per piece (`p1-`, `p2-`, ...) so two
  inlined pictures never collide; a test checks ids are unique in a face.
- The face keys (`face/<id>`) are what the table's card definitions name as
  their face (see "Build decks whose cards carry the rules card as data").

**See also.** "Set text as vector paths through a glyph-source seam" in
BLUEPRINTS-GameGraphicsAndText.md (the `VectorText` the composer writes with);
"Compose cards with text drawn as outlines of the game's own font" (the
CardsAndDice crate's own composer).

### Browse every SVG of the catalog page by page, and open one large

**When you want this.** An artwork browser or picker: every SVG the add-in carries, a page
at a time, each drawn from its texture and clickable.

**The shape.** The catalog lists every entry; keep the keys ending in `.svg`. A page's
missing documents go to the load queue (no preparation: `draw_artwork` draws a texture once
the document is in). Each tile is a background rectangle, `cards.draw_artwork(..,
DrawImageFit::Contain)`, the entry's name, and a hit region `asset:<key>` that opens the
inspector.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
    /// Every SVG key of the catalog, in key order (the gallery's list).
    pub fn svg_keys(&self) -> Vec<String> {
        self.catalog.as_ref().map(|c| c.all().iter().filter(|e| e.key.ends_with(".svg")).map(|e| e.key.clone()).collect()).unwrap_or_default()
    }

    /// The keys of the gallery's current page.
    pub fn gallery_keys(&self) -> Vec<String> {
        let all = self.svg_keys();
        let pages = all.len().div_ceil(GALLERY_PAGE).max(1);
        let page = self.gallery_page % pages;
        all.into_iter().skip(page * GALLERY_PAGE).take(GALLERY_PAGE).collect()
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
    fn load_gallery_page(&mut self) {
        let keys = self.gallery_keys();
        let missing = self.cards.artwork.missing(keys.iter().map(String::as_str));
        self.loads.ask(missing);
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/game.rs
    fn gallery(&mut self, engine: &mut Engine, hud: &mut DrawList) {
        let font = FontKey::new(FONT);
        let all = self.svg_keys();
        let pages = all.len().div_ceil(GALLERY_PAGE).max(1);
        let page = self.gallery_page % pages;
        let names: Vec<(String, String)> = all
            .iter()
            .skip(page * GALLERY_PAGE)
            .take(GALLERY_PAGE)
            .map(|k| (k.clone(), self.catalog.as_ref().and_then(|c| c.get(k)).map(|e| e.name.clone()).unwrap_or_default()))
            .collect();
        for (i, (key, name)) in names.iter().enumerate() {
            let x = 45.0 + (i % 8) as f32 * 150.0;
            let y = 175.0 + (i / 8) as f32 * 166.0;
            hud.rectangle(x + 70.0, y + 78.0, 140.0, 156.0, Color::rgb(232, 220, 193), RectangleOptions { corner_radius: 9.0, ..RectangleOptions::default() });
            self.cards.draw_artwork(engine, hud, key, Vector2::new(x + 70.0, y + 63.0), SizeF::new(110.0, 112.0), 0.0, 1.0, DrawImageFit::Contain);
            let short: String = if name.chars().count() > 18 { name.chars().take(17).collect::<String>() + "…" } else { name.clone() };
            hud.text(&short, x + 70.0, y + 142.0, &font, 12.0, Color::rgb(0x19, 0x31, 0x39), TextOptions::default());
            hud.hit_region(x + 70.0, y + 78.0, 140.0, 156.0, &format!("asset:{key}"));
        }
        Self::button(hud, "prev", "PREVIOUS", 390.0, 690.0, 160.0, false);
        Self::button(hud, "act", "NEXT PAGE", 735.0, 690.0, 160.0, false);
        hud.text(&format!("{} / {} · {} SVGs", page + 1, pages, all.len()), CX + 5.0, 718.0, &font, 16.0, CREAM, TextOptions::default());
    }
```

**Watch for.**
- Some symbols state no size (the catalog entry's `fit()` is `NaturalSource`: drawn around
  (0, 0)). The store draws them through their natural source so the whole symbol lands in
  the texture, not its bottom-right quarter; the walkthrough checks that pixel for pixel.
- The catalog's `in_category`, `keys_under`, `back_keys`, `tarot_keys` and `sound_keys`
  select narrower lists.
