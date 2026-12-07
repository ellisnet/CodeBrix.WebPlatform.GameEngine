# CodeBrix.WebPlatform.GameEngine Blueprints

These blueprints are a set of how-tos for building games on
CodeBrix.WebPlatform, drawn from the sample applications in this repository:
BrixInvaders, a whole arcade game with gamepad profiles, touch controls,
streamed music and high scores; GoddessTempleDiscovery, a turn-based game of
cards and dice that exports a Field Journal PDF its backend builds;
GameEngineDemo, a tour of the engine with a page and a small game per feature
group and a self-test of every group; and CardsAndDiceDemo, a table of cards
and dice built on the CardsAndDice add-in. Each blueprint says when you want
it, gives the code, and names the application and the files it came from, so
you can open the real thing and read the rest of it. Nothing here is
invented: every code block comes from a file in this repository. The
blueprints are grouped into files by topic, and this index is where to start:
pick the file that covers what you are building, or go to the full recipe list
below and jump straight to the one you need.

The blueprints are written in the shape a CodeBrix.WebPlatform application
takes: a C#/.NET backend on ASP.NET Core; one or more Rust frontends compiled
to WebAssembly, with as little JavaScript as possible; a .NET build program
that generates the frontend's client code from the backend, materializes the
crates the frontend is built from and builds and serves the site; and no
Node.js anywhere. The CodeBrix.WebPlatform.GameEngine add-in brings a 2D and
2.5D game engine to the frontend as a crate bundle the build program
registers: a page hosts the game on a WebGPU canvas, the engine runs its loop,
input, drawing, sound and music, and the game hands it every file as bytes
fetched through the platform's generated client; its CardsAndDice add-in puts
a table of cards and dice on the same canvas, with the artwork served by the
backend. The complete games keep their rules in a crate with no dependencies,
the rest of the game in a browser-free crate tested with `cargo test`, and
only a thin frontend in the page.

A code block introduced by a `// From` comment (or the same marker in the
block's own comment form, such as `# From` or `<!-- From -->`) is verbatim
from the file it names. A block introduced by `// Adapted from` was trimmed
or recast, and the file it names is the original. Packages are referred to by
library or add-in name rather than by package identifier or version; the
application's own project file is the source of truth for the exact package
it references. The framework-level subjects - the backend contract and its
generated client, routing, state, styling, security, live updates, code
splitting, deployment - have blueprints of their own in the
CodeBrix.WebPlatform repository; the files here show them only as the game
samples use them.

## The blueprint files

**Setting up a game application**

- [BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md) - Everything around the game that is not the game: the .NET solution and its projects, the build program's commands and the crate bundles it registers, the frontend's Cargo.toml, a backend with no controller behind a strict Content-Security-Policy, file sources on disk or embedded with content ETags, large asset folders and optional assets, fonts kept byte for byte, a small release build and the built site's notices
- [BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md](BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md) - The game as a web page: a dark, full-window index.html, the frontend's start with the query string kept and a log sink installed, routes per feature group, Dioxus panes over the canvas with their state, settings and read-outs, an inspector and a paged grid, Tailwind class constants, async waits for a frame or a timer, and links, fullscreen, pointer lock, the cursor and the wake lock asked for from a key or a click

**The game**

- [BLUEPRINTS-GameHostingAndLoop.md](BLUEPRINTS-GameHostingAndLoop.md) - Getting a game into a page and running it: GameHost and GameCanvas inside a WebGPU boundary, one host per page or one shared with every pane, the engine configuration and a letterboxed playfield, the start action and a Continue button the game draws itself, the Game callbacks and the fixed step, timers and trigger contacts, pausing from the game or the page, a bounded game log, and an autopilot that plays through the player's input path
- [BLUEPRINTS-GameRulesCratesAndState.md](BLUEPRINTS-GameRulesCratesAndState.md) - How a game's code is organised so most of it is tested natively: a rules crate with no dependencies, a browser-free game crate with seams the frontend fills, a session with no engine in it, events and requests the game turns into sound and pictures, a screen state machine and an attract mode, a turn-based rules engine with legal actions and paced computer turns, seeded random sources, and tuning and content kept as data
- [BLUEPRINTS-InputAndControls.md](BLUEPRINTS-InputAndControls.md) - Reading the player: an action map bound once to keys, mouse, touch, gamepads and on-screen controls, device-free input values handed to the rules each step, physical keys and claimed keys, the mouse, wheel, touches and gestures, buttons made from hit regions, drags cancelled by a pause, a gamepad's live state and rumble, prompts in the glyphs of the device used last, and name entry from any device
- [BLUEPRINTS-GameGraphicsAndText.md](BLUEPRINTS-GameGraphicsAndText.md) - What a game puts on screen: draw lists with pictures, shapes, transforms, clips, blends and render targets, a fixed playfield the engine letterboxes, texture atlases and sprite catalogs, fonts from bytes and text that wraps, shrinks or becomes vector paths, tile scenes with sprites, cameras, split views, seven coordinate systems and Tiled maps, particles, lighting and display effects, painters per screen, HUDs and credits, and pixel frames the game renders itself
- [BLUEPRINTS-GameSoundAndMusic.md](BLUEPRINTS-GameSoundAndMusic.md) - Sound effects and music: one audio engine for the application started by the first click, effects loaded once and played through the engine's sound facade with a voice pool, sound tables from game events, bus volumes for the player's mixer, music streamed from the backend in parts, and the music director's cross-fades, quantised transitions, ducks, stingers, stems and playlists
- [BLUEPRINTS-SavesSettingsAndAssets.md](BLUEPRINTS-SavesSettingsAndAssets.md) - What a game loads and keeps: fetching its files through the generated file-source client, one asset manifest shared by the frontend and the backend, loading screens with file and byte progress, parallel fetches and time-budgeted work per frame, settings and high scores in local storage behind a storage seam, records as JSON without a JSON crate, and a running game saved and restored with the engine's public API

**Cards and dice**

- [BLUEPRINTS-CardsAndDice.md](BLUEPRINTS-CardsAndDice.md) - The CardsAndDice add-in end to end: the package in the build program and the backend, the artwork served and fetched by catalog key, a seeded table attached to the engine and driven from the game's callbacks, built-in and custom decks, areas, shuffles, deals, flips, selection and inspection, dice rolled to decided values, a rules engine's events played as queued table steps, textures prepared before the action, and card faces composed with text as outlines of the game's font

**Documents**

- [BLUEPRINTS-BackendGeneratedDocuments.md](BLUEPRINTS-BackendGeneratedDocuments.md) - A PDF the backend builds from a finished game and the page downloads: a self-sufficient record declared as a wire contract and checked against explicit limits, an in-memory shelf for the download, a multi-page PDF drawn by hand with embedded fonts, wrapped text and balanced columns, SVG art drawn as vector shapes and cropped to its drawn part, and tests that read the document back

**Testing**

- [BLUEPRINTS-TestingGames-RulesAndBackendTests.md](BLUEPRINTS-TestingGames-RulesAndBackendTests.md) - Tests that need no browser: rules crates tested natively, determinism fenced with state hashes and golden seeds, the session, input bindings, music and painters tested without an engine, whole games played on the host, the asset manifest held to the backend's files, and the backend's .NET tests of file sources, a stateful service and a validator, with xUnit v3 and SilverAssertions
- [BLUEPRINTS-TestingGames-InPageSelfTests.md](BLUEPRINTS-TestingGames-InPageSelfTests.md) - Tests that run in the page on the real engine: self-tests switched on from the address that report PASS and FAIL lines and carry their counts across a reload, walkthroughs and autopilots, real input asked of an outside driver, pixels read off the canvas and textures read back from the GPU, a simulated gamepad, checks of the sound, the music and the start action, and the engine's log kept for checks

**What is not here yet**

- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - Lists the topics that no game application in this repository demonstrates yet - engine and CardsAndDice features the AGENT-README files document, and subjects a game developer may look for - so a reader looking for one of them knows the gap is known rather than hidden in another file

## Every recipe

### ApplicationAndBuild-BackendAssetsAndBuild

- [Keep a sample's .NET projects in their own solution with Build and Tests folders](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md#keep-a-samples-net-projects-in-their-own-solution-with-build-and-tests-folders)
- [Keep the backend to one web project and plain libraries in one solution](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md#keep-the-backend-to-one-web-project-and-plain-libraries-in-one-solution)
- [Turn off the SDK's static web assets when the platform serves the built frontend](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md#turn-off-the-sdks-static-web-assets-when-the-platform-serves-the-built-frontend)
- [Take an add-in's assets assembly into the backend without its build files](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md#take-an-add-ins-assets-assembly-into-the-backend-without-its-build-files)
- [Give the build program check, generate, build, run and serve commands](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md#give-the-build-program-check-generate-build-run-and-serve-commands)
- [Find the sample folder from the build program wherever it was built](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md#find-the-sample-folder-from-the-build-program-wherever-it-was-built)
- [Reference the host-tools package that matches the build machine](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md#reference-the-host-tools-package-that-matches-the-build-machine)
- [Register the game engine's crate bundle in the build program before anything is materialized](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md#register-the-game-engines-crate-bundle-in-the-build-program-before-anything-is-materialized)
- [Register the CardsAndDice bundle chain and serve with the devtools feature](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md#register-the-cardsanddice-bundle-chain-and-serve-with-the-devtools-feature)
- [Report what each crate bundle brought when the frontend is materialized](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md#report-what-each-crate-bundle-brought-when-the-frontend-is-materialized)
- [Know what the build writes into the frontend's .cargo folder](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md#know-what-the-build-writes-into-the-frontends-cargo-folder)
- [Name the engine crate in the frontend's Cargo.toml and reach WebGpu and Audio through it](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md#name-the-engine-crate-in-the-frontends-cargotoml-and-reach-webgpu-and-audio-through-it)
- [Name the engine, the CardsAndDice crate and the game's own crates in Cargo.toml](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md#name-the-engine-the-cardsanddice-crate-and-the-games-own-crates-in-cargotoml)
- [Serve a game backend with no controller, a strict CSP and compressed file answers](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md#serve-a-game-backend-with-no-controller-a-strict-csp-and-compressed-file-answers)
- [Start a backend that adds controllers and an application singleton after the two platform calls](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md#start-a-backend-that-adds-controllers-and-an-application-singleton-after-the-two-platform-calls)
- [Send a strict Content-Security-Policy that still lets WebGPU, Web Audio and gamepads work](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md#send-a-strict-content-security-policy-that-still-lets-webgpu-web-audio-and-gamepads-work)
- [Declare the request marker and the file sources in one wire-declarations file](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md#declare-the-request-marker-and-the-file-sources-in-one-wire-declarations-file)
- [Read the generated file-source client a file source gives the frontend](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md#read-the-generated-file-source-client-a-file-source-gives-the-frontend)
- [Answer the standard validation and not-found bodies from a controller](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md#answer-the-standard-validation-and-not-found-bodies-from-a-controller)
- [Declare a file source in one line and fetch its files by name](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md#declare-a-file-source-in-one-line-and-fetch-its-files-by-name)
- [Serve every game file from one file source on disk](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md#serve-every-game-file-from-one-file-source-on-disk)
- [Serve embedded files as a file source with content ETags](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md#serve-embedded-files-as-a-file-source-with-content-etags)
- [Copy a large asset folder beside the output and embed only its file list](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md#copy-a-large-asset-folder-beside-the-output-and-embed-only-its-file-list)
- [Embed art and fonts under the names the file source serves](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md#embed-art-and-fonts-under-the-names-the-file-source-serves)
- [Look art up by key from the embedded files](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md#look-art-up-by-key-from-the-embedded-files)
- [Turn an optional asset into a switch that is on exactly when the file is embedded](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md#turn-an-optional-asset-into-a-switch-that-is-on-exactly-when-the-file-is-embedded)
- [Keep font and licence files out of line-ending normalisation](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md#keep-font-and-licence-files-out-of-line-ending-normalisation)
- [Build the release frontend small and keep hot reload out of it](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md#build-the-release-frontend-small-and-keep-hot-reload-out-of-it)
- [Write the site's notices file from every crate bundle and the game's own art](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md#write-the-sites-notices-file-from-every-crate-bundle-and-the-games-own-art)
- [Write the built site's notices from every crate bundle compiled in](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md#write-the-built-sites-notices-from-every-crate-bundle-compiled-in)

### ApplicationAndBuild-PagesAndPanes

- [Give a full-window game page a dark, non-scrolling index.html](BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md#give-a-full-window-game-page-a-dark-non-scrolling-indexhtml)
- [Give the page one mount point and let Dioxus.toml fill its title](BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md#give-the-page-one-mount-point-and-let-dioxustoml-fill-its-title)
- [Start a game frontend with one stylesheet, one icon and one page](BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md#start-a-game-frontend-with-one-stylesheet-one-icon-and-one-page)
- [Start a game application: keep the query string, install the log sink, provide shared state](BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md#start-a-game-application-keep-the-query-string-install-the-log-sink-provide-shared-state)
- [Keep the start-up query string and read switches from it](BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md#keep-the-start-up-query-string-and-read-switches-from-it)
- [Route each feature group to a page inside one layout](BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md#route-each-feature-group-to-a-page-inside-one-layout)
- [Keep the panes' state in one Copy struct of signals](BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md#keep-the-panes-state-in-one-copy-struct-of-signals)
- [Store settings from a pane and hand them to the game in one call](BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md#store-settings-from-a-pane-and-hand-them-to-the-game-in-one-call)
- [Show live read-outs of a running game on the page](BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md#show-live-read-outs-of-a-running-game-on-the-page)
- [Act on the engine from page buttons](BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md#act-on-the-engine-from-page-buttons)
- [Close the topmost pane with Escape](BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md#close-the-topmost-pane-with-escape)
- [Open a timed inspector over the game that waits for the pointer to leave](BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md#open-a-timed-inspector-over-the-game-that-waits-for-the-pointer-to-leave)
- [Show a filtered list in a pane over the game](BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md#show-a-filtered-list-in-a-pane-over-the-game)
- [Page a grid with wrap-around and a large view, from buttons and keys](BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md#page-a-grid-with-wrap-around-and-a-large-view-from-buttons-and-keys)
- [Edit a cloned form model through one helper](BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md#edit-a-cloned-form-model-through-one-helper)
- [Crop an SVG picture to its drawn part and show it in a pane as a blob address](BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md#crop-an-svg-picture-to-its-drawn-part-and-show-it-in-a-pane-as-a-blob-address)
- [Style every pane from a few Tailwind class constants](BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md#style-every-pane-from-a-few-tailwind-class-constants)
- [Use exact brand colours with arbitrary values](BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md#use-exact-brand-colours-with-arbitrary-values)
- [Wait for the next animation frame or a timer from async Rust](BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md#wait-for-the-next-animation-frame-or-a-timer-from-async-rust)
- [Set the page title and write console lines from Rust](BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md#set-the-page-title-and-write-console-lines-from-rust)
- [Open links from overlay hit regions and show a message when the browser refuses](BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md#open-links-from-overlay-hit-regions-and-show-a-message-when-the-browser-refuses)
- [Open an external link and hear when the browser refuses it](BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md#open-an-external-link-and-hear-when-the-browser-refuses-it)
- [Go fullscreen, lock the pointer, hide the cursor and keep the screen awake from a key](BLUEPRINTS-ApplicationAndBuild-PagesAndPanes.md#go-fullscreen-lock-the-pointer-hide-the-cursor-and-keep-the-screen-awake-from-a-key)

### GameHostingAndLoop

- [Host a game in a page with GameHost and GameCanvas inside a WebGPU boundary](BLUEPRINTS-GameHostingAndLoop.md#host-a-game-in-a-page-with-gamehost-and-gamecanvas-inside-a-webgpu-boundary)
- [Size the game canvas with Tailwind classes and show a message where WebGPU is missing](BLUEPRINTS-GameHostingAndLoop.md#size-the-game-canvas-with-tailwind-classes-and-show-a-message-where-webgpu-is-missing)
- [Give each page its own game host and stop its sound when the page is left](BLUEPRINTS-GameHostingAndLoop.md#give-each-page-its-own-game-host-and-stop-its-sound-when-the-page-is-left)
- [Show a different game host in the same place by keying the canvas](BLUEPRINTS-GameHostingAndLoop.md#show-a-different-game-host-in-the-same-place-by-keying-the-canvas)
- [Host a game canvas under ordinary Dioxus panes in one page](BLUEPRINTS-GameHostingAndLoop.md#host-a-game-canvas-under-ordinary-dioxus-panes-in-one-page)
- [Make the game's host once and share it with every pane](BLUEPRINTS-GameHostingAndLoop.md#make-the-games-host-once-and-share-it-with-every-pane)
- [Call into the running game from a pane's handler](BLUEPRINTS-GameHostingAndLoop.md#call-into-the-running-game-from-a-panes-handler)
- [Carry what the game reports into the panes every animation frame](BLUEPRINTS-GameHostingAndLoop.md#carry-what-the-game-reports-into-the-panes-every-animation-frame)
- [Describe the game to the engine in one configuration function](BLUEPRINTS-GameHostingAndLoop.md#describe-the-game-to-the-engine-in-one-configuration-function)
- [Configure a fixed, letterboxed playfield that waits for the start action](BLUEPRINTS-GameHostingAndLoop.md#configure-a-fixed-letterboxed-playfield-that-waits-for-the-start-action)
- [Make the game over the host's engine and register what it needs](BLUEPRINTS-GameHostingAndLoop.md#make-the-game-over-the-hosts-engine-and-register-what-it-needs)
- [Make the game over the host's engine when it needs the engine to be built](BLUEPRINTS-GameHostingAndLoop.md#make-the-game-over-the-hosts-engine-when-it-needs-the-engine-to-be-built)
- [Draw a start splash whose Continue button is the engine's start gate](BLUEPRINTS-GameHostingAndLoop.md#draw-a-start-splash-whose-continue-button-is-the-engines-start-gate)
- [Start a game behind a Continue button the game draws itself](BLUEPRINTS-GameHostingAndLoop.md#start-a-game-behind-a-continue-button-the-game-draws-itself)
- [Open on a Continue button the engine waits for, on a fixed letterboxed playfield](BLUEPRINTS-GameHostingAndLoop.md#open-on-a-continue-button-the-engine-waits-for-on-a-fixed-letterboxed-playfield)
- [Skip the start gate on a page that needs no sound](BLUEPRINTS-GameHostingAndLoop.md#skip-the-start-gate-on-a-page-that-needs-no-sound)
- [Implement the engine's Game callbacks: start, fixed step, render](BLUEPRINTS-GameHostingAndLoop.md#implement-the-engines-game-callbacks-start-fixed-step-render)
- [Run the rules in fixed steps and see how many ran in a frame](BLUEPRINTS-GameHostingAndLoop.md#run-the-rules-in-fixed-steps-and-see-how-many-ran-in-a-frame)
- [Implement the Game callbacks for a table game on the CardsAndDice attachment](BLUEPRINTS-GameHostingAndLoop.md#implement-the-game-callbacks-for-a-table-game-on-the-cardsanddice-attachment)
- [Drive a platformer runner from the action map and count trigger contacts](BLUEPRINTS-GameHostingAndLoop.md#drive-a-platformer-runner-from-the-action-map-and-count-trigger-contacts)
- [Tick timers and drain their ticks](BLUEPRINTS-GameHostingAndLoop.md#tick-timers-and-drain-their-ticks)
- [Take a collected item off the map when the player touches it](BLUEPRINTS-GameHostingAndLoop.md#take-a-collected-item-off-the-map-when-the-player-touches-it)
- [Hear the start, pauses and the page being hidden](BLUEPRINTS-GameHostingAndLoop.md#hear-the-start-pauses-and-the-page-being-hidden)
- [Pause the game's own way when the page is hidden](BLUEPRINTS-GameHostingAndLoop.md#pause-the-games-own-way-when-the-page-is-hidden)
- [Pause, stop and change the step rate from the page](BLUEPRINTS-GameHostingAndLoop.md#pause-stop-and-change-the-step-rate-from-the-page)
- [Keep a bounded, prefixed game log that tests and the console both read](BLUEPRINTS-GameHostingAndLoop.md#keep-a-bounded-prefixed-game-log-that-tests-and-the-console-both-read)
- [Drive the game with an autopilot through the player's input path](BLUEPRINTS-GameHostingAndLoop.md#drive-the-game-with-an-autopilot-through-the-players-input-path)

### GameRulesCratesAndState

- [Split a game into a rules crate, a browser-free game crate and a thin frontend](BLUEPRINTS-GameRulesCratesAndState.md#split-a-game-into-a-rules-crate-a-browser-free-game-crate-and-a-thin-frontend)
- [Keep a game's rules in a crate with no dependencies beside the game crate](BLUEPRINTS-GameRulesCratesAndState.md#keep-a-games-rules-in-a-crate-with-no-dependencies-beside-the-game-crate)
- [Keep a turn-based game's rules and content in a crate with no dependencies](BLUEPRINTS-GameRulesCratesAndState.md#keep-a-turn-based-games-rules-and-content-in-a-crate-with-no-dependencies)
- [Keep the game crate browser-free with seams the frontend fills](BLUEPRINTS-GameRulesCratesAndState.md#keep-the-game-crate-browser-free-with-seams-the-frontend-fills)
- [Decide once which errors panic and which never fail](BLUEPRINTS-GameRulesCratesAndState.md#decide-once-which-errors-panic-and-which-never-fail)
- [Keep the whole game in a session with no engine in it](BLUEPRINTS-GameRulesCratesAndState.md#keep-the-whole-game-in-a-session-with-no-engine-in-it)
- [Carry out the session's requests: sounds, levels, music, links, rumble](BLUEPRINTS-GameRulesCratesAndState.md#carry-out-the-sessions-requests-sounds-levels-music-links-rumble)
- [Report game moments to the page as one enum the game crate owns](BLUEPRINTS-GameRulesCratesAndState.md#report-game-moments-to-the-page-as-one-enum-the-game-crate-owns)
- [Advance the rules one fixed step at a time from the engine](BLUEPRINTS-GameRulesCratesAndState.md#advance-the-rules-one-fixed-step-at-a-time-from-the-engine)
- [Count timers down so a whole number of steps lasts exactly that many steps](BLUEPRINTS-GameRulesCratesAndState.md#count-timers-down-so-a-whole-number-of-steps-lasts-exactly-that-many-steps)
- [Test overlap with centre-and-half-extent boxes in a fixed order](BLUEPRINTS-GameRulesCratesAndState.md#test-overlap-with-centre-and-half-extent-boxes-in-a-fixed-order)
- [Report what happened in a step as a list of events the game turns into sound and pictures](BLUEPRINTS-GameRulesCratesAndState.md#report-what-happened-in-a-step-as-a-list-of-events-the-game-turns-into-sound-and-pictures)
- [Drive the screens with a state machine that hands the game commands](BLUEPRINTS-GameRulesCratesAndState.md#drive-the-screens-with-a-state-machine-that-hands-the-game-commands)
- [Leave Quit out of the title menu in a browser page](BLUEPRINTS-GameRulesCratesAndState.md#leave-quit-out-of-the-title-menu-in-a-browser-page)
- [Play an attract-mode demo through the same input value](BLUEPRINTS-GameRulesCratesAndState.md#play-an-attract-mode-demo-through-the-same-input-value)
- [Drive a turn-based rules engine through state, legal actions, apply and events](BLUEPRINTS-GameRulesCratesAndState.md#drive-a-turn-based-rules-engine-through-state-legal-actions-apply-and-events)
- [Queue presentation steps that wait for the table and a hold time](BLUEPRINTS-GameRulesCratesAndState.md#queue-presentation-steps-that-wait-for-the-table-and-a-hold-time)
- [Pace computer turns so they act only when the table is idle and no page is open](BLUEPRINTS-GameRulesCratesAndState.md#pace-computer-turns-so-they-act-only-when-the-table-is-idle-and-no-page-is-open)
- [Route every random draw through one seeded source the simulation owns](BLUEPRINTS-GameRulesCratesAndState.md#route-every-random-draw-through-one-seeded-source-the-simulation-owns)
- [Seed each game from the page, not from inside the rules](BLUEPRINTS-GameRulesCratesAndState.md#seed-each-game-from-the-page-not-from-inside-the-rules)
- [Put every shuffle and die behind one trait so a cards-and-dice table can decide them](BLUEPRINTS-GameRulesCratesAndState.md#put-every-shuffle-and-die-behind-one-trait-so-a-cards-and-dice-table-can-decide-them)
- [Give the computer players their own random source](BLUEPRINTS-GameRulesCratesAndState.md#give-the-computer-players-their-own-random-source)
- [Pick one of several text variants from the seed without touching the random source](BLUEPRINTS-GameRulesCratesAndState.md#pick-one-of-several-text-variants-from-the-seed-without-touching-the-random-source)
- [Keep the tuning numbers in one static table per difficulty](BLUEPRINTS-GameRulesCratesAndState.md#keep-the-tuning-numbers-in-one-static-table-per-difficulty)
- [Describe each level as data: cumulative feature flags and letter-coded wave rows](BLUEPRINTS-GameRulesCratesAndState.md#describe-each-level-as-data-cumulative-feature-flags-and-letter-coded-wave-rows)
- [Build the content tables once and hand out static slices](BLUEPRINTS-GameRulesCratesAndState.md#build-the-content-tables-once-and-hand-out-static-slices)
- [Give enums stable names with one small macro](BLUEPRINTS-GameRulesCratesAndState.md#give-enums-stable-names-with-one-small-macro)

### InputAndControls

- [Bind actions once and read them from keyboard, mouse, touch and gamepad alike](BLUEPRINTS-InputAndControls.md#bind-actions-once-and-read-them-from-keyboard-mouse-touch-and-gamepad-alike)
- [Bind keyboard, gamepad and touch to named actions with two gamepad profiles](BLUEPRINTS-InputAndControls.md#bind-keyboard-gamepad-and-touch-to-named-actions-with-two-gamepad-profiles)
- [Read one step of the action map into the rules crate's input types](BLUEPRINTS-InputAndControls.md#read-one-step-of-the-action-map-into-the-rules-crates-input-types)
- [Hand the rules one device-free input value per step](BLUEPRINTS-InputAndControls.md#hand-the-rules-one-device-free-input-value-per-step)
- [Read keys by physical position, with the key's name and the modifiers, and claim the game's keys](BLUEPRINTS-InputAndControls.md#read-keys-by-physical-position-with-the-keys-name-and-the-modifiers-and-claim-the-games-keys)
- [Read the mouse, the wheel, touches and gestures](BLUEPRINTS-InputAndControls.md#read-the-mouse-the-wheel-touches-and-gestures)
- [Map physical key codes to table actions and leave page keys to the page](BLUEPRINTS-InputAndControls.md#map-physical-key-codes-to-table-actions-and-leave-page-keys-to-the-page)
- [Make clickable areas with hit regions and find what was clicked](BLUEPRINTS-InputAndControls.md#make-clickable-areas-with-hit-regions-and-find-what-was-clicked)
- [Make the game's buttons from hit regions and route them by id](BLUEPRINTS-InputAndControls.md#make-the-games-buttons-from-hit-regions-and-route-them-by-id)
- [Act on a HUD button on the release over the button the press held](BLUEPRINTS-InputAndControls.md#act-on-a-hud-button-on-the-release-over-the-button-the-press-held)
- [Feed mouse, touch and keys to the HUD and the table, and block both while a pane is open](BLUEPRINTS-InputAndControls.md#feed-mouse-touch-and-keys-to-the-hud-and-the-table-and-block-both-while-a-pane-is-open)
- [Prove an engine pause cancels a drag and a finger lifted while paused does not stick](BLUEPRINTS-InputAndControls.md#prove-an-engine-pause-cancels-a-drag-and-a-finger-lifted-while-paused-does-not-stick)
- [Add an on-screen stick and button that appear for touch players](BLUEPRINTS-InputAndControls.md#add-an-on-screen-stick-and-button-that-appear-for-touch-players)
- [Lay out on-screen touch controls per screen on the engine's virtual controls](BLUEPRINTS-InputAndControls.md#lay-out-on-screen-touch-controls-per-screen-on-the-engines-virtual-controls)
- [Show a gamepad's live state: its buttons, sticks and triggers](BLUEPRINTS-InputAndControls.md#show-a-gamepads-live-state-its-buttons-sticks-and-triggers)
- [Show control prompts in the glyphs of the device used last](BLUEPRINTS-InputAndControls.md#show-control-prompts-in-the-glyphs-of-the-device-used-last)
- [Rumble a gamepad, through the engine and straight through the browser](BLUEPRINTS-InputAndControls.md#rumble-a-gamepad-through-the-engine-and-straight-through-the-browser)
- [Rumble the gamepads on the events that deserve it, behind an option](BLUEPRINTS-InputAndControls.md#rumble-the-gamepads-on-the-events-that-deserve-it-behind-an-option)
- [Enter a three-letter name with menu input from any device](BLUEPRINTS-InputAndControls.md#enter-a-three-letter-name-with-menu-input-from-any-device)

### GameGraphicsAndText

- [Build a draw list every frame and submit it](BLUEPRINTS-GameGraphicsAndText.md#build-a-draw-list-every-frame-and-submit-it)
- [Draw each frame into three z-ordered draw lists and submit them to the engine](BLUEPRINTS-GameGraphicsAndText.md#draw-each-frame-into-three-z-ordered-draw-lists-and-submit-them-to-the-engine)
- [Draw pictures from an atlas plain, rotated, tinted and faded](BLUEPRINTS-GameGraphicsAndText.md#draw-pictures-from-an-atlas-plain-rotated-tinted-and-faded)
- [Draw shapes: rounded and outlined rectangles, circles, lines and polygons](BLUEPRINTS-GameGraphicsAndText.md#draw-shapes-rounded-and-outlined-rectangles-circles-lines-and-polygons)
- [Turn a group of drawings with a transform and cut them with a clip](BLUEPRINTS-GameGraphicsAndText.md#turn-a-group-of-drawings-with-a-transform-and-cut-them-with-a-clip)
- [Blend with Additive and Multiply](BLUEPRINTS-GameGraphicsAndText.md#blend-with-additive-and-multiply)
- [Draw a small scene into a render target and show it several times](BLUEPRINTS-GameGraphicsAndText.md#draw-a-small-scene-into-a-render-target-and-show-it-several-times)
- [Keep the game's colours in one ARGB palette](BLUEPRINTS-GameGraphicsAndText.md#keep-the-games-colours-in-one-argb-palette)
- [Read what the renderer did last frame](BLUEPRINTS-GameGraphicsAndText.md#read-what-the-renderer-did-last-frame)
- [Fix the playfield in world units and let the engine letterbox it](BLUEPRINTS-GameGraphicsAndText.md#fix-the-playfield-in-world-units-and-let-the-engine-letterbox-it)
- [Fix the playfield size and switch between smooth and sharp scaling at run time](BLUEPRINTS-GameGraphicsAndText.md#fix-the-playfield-size-and-switch-between-smooth-and-sharp-scaling-at-run-time)
- [Load a texture atlas into the engine's image library](BLUEPRINTS-GameGraphicsAndText.md#load-a-texture-atlas-into-the-engines-image-library)
- [Register atlas frames and loose pictures under one image key each](BLUEPRINTS-GameGraphicsAndText.md#register-atlas-frames-and-loose-pictures-under-one-image-key-each)
- [Name atlas frames and asset keys with constants and small builder functions](BLUEPRINTS-GameGraphicsAndText.md#name-atlas-frames-and-asset-keys-with-constants-and-small-builder-functions)
- [Keep the picture of every game object in one sprite catalog](BLUEPRINTS-GameGraphicsAndText.md#keep-the-picture-of-every-game-object-in-one-sprite-catalog)
- [Make pictures in code and register them as textures and tilesheets](BLUEPRINTS-GameGraphicsAndText.md#make-pictures-in-code-and-register-them-as-textures-and-tilesheets)
- [Show the game canvas only once its font is in](BLUEPRINTS-GameGraphicsAndText.md#show-the-game-canvas-only-once-its-font-is-in)
- [Compile the game's font into the frontend and use it for the HUD, the table's labels and composed cards](BLUEPRINTS-GameGraphicsAndText.md#compile-the-games-font-into-the-frontend-and-use-it-for-the-hud-the-tables-labels-and-composed-cards)
- [Give the engine the game's fonts from bytes, and read the same fonts as glyph outlines](BLUEPRINTS-GameGraphicsAndText.md#give-the-engine-the-games-fonts-from-bytes-and-read-the-same-fonts-as-glyph-outlines)
- [Draw text at several sizes, rotated, and know what a missing character does](BLUEPRINTS-GameGraphicsAndText.md#draw-text-at-several-sizes-rotated-and-know-what-a-missing-character-does)
- [Wrap a paragraph in a box and shrink a label to fit](BLUEPRINTS-GameGraphicsAndText.md#wrap-a-paragraph-in-a-box-and-shrink-a-label-to-fit)
- [Draw letter-spaced text one character at a time](BLUEPRINTS-GameGraphicsAndText.md#draw-letter-spaced-text-one-character-at-a-time)
- [Set text as vector paths through a glyph-source seam](BLUEPRINTS-GameGraphicsAndText.md#set-text-as-vector-paths-through-a-glyph-source-seam)
- [Build a scene of tile layers with parallax, wrapping, blocking tiles and a trigger](BLUEPRINTS-GameGraphicsAndText.md#build-a-scene-of-tile-layers-with-parallax-wrapping-blocking-tiles-and-a-trigger)
- [Add an animated sprite with gravity that collides with the tiles](BLUEPRINTS-GameGraphicsAndText.md#add-an-animated-sprite-with-gravity-that-collides-with-the-tiles)
- [Make the camera follow the player inside the world's bounds, and zoom](BLUEPRINTS-GameGraphicsAndText.md#make-the-camera-follow-the-player-inside-the-worlds-bounds-and-zoom)
- [Show the collision boxes while debugging](BLUEPRINTS-GameGraphicsAndText.md#show-the-collision-boxes-while-debugging)
- [Split the screen into two views with their own cameras](BLUEPRINTS-GameGraphicsAndText.md#split-the-screen-into-two-views-with-their-own-cameras)
- [Use the seven coordinate systems and pick the cell under the pointer](BLUEPRINTS-GameGraphicsAndText.md#use-the-seven-coordinate-systems-and-pick-the-cell-under-the-pointer)
- [Import a Tiled map with an external tile set and read its spawn points](BLUEPRINTS-GameGraphicsAndText.md#import-a-tiled-map-with-an-external-tile-set-and-read-its-spawn-points)
- [Emit particles on a layer and burst them where the player clicks](BLUEPRINTS-GameGraphicsAndText.md#emit-particles-on-a-layer-and-burst-them-where-the-player-clicks)
- [Draw a free particle surface yourself and change every emitter's rate](BLUEPRINTS-GameGraphicsAndText.md#draw-a-free-particle-surface-yourself-and-change-every-emitters-rate)
- [Turn game events into particle bursts on an engine particle surface](BLUEPRINTS-GameGraphicsAndText.md#turn-game-events-into-particle-bursts-on-an-engine-particle-surface)
- [Draw short-lived impact flashes from hit events](BLUEPRINTS-GameGraphicsAndText.md#draw-short-lived-impact-flashes-from-hit-events)
- [Light the world with a torch and darken it around the light](BLUEPRINTS-GameGraphicsAndText.md#light-the-world-with-a-torch-and-darken-it-around-the-light)
- [Run display effects on a view: fades, slides, fills, zooms and an earthquake](BLUEPRINTS-GameGraphicsAndText.md#run-display-effects-on-a-view-fades-slides-fills-zooms-and-an-earthquake)
- [Show a splash overlay and a health bar over a sprite](BLUEPRINTS-GameGraphicsAndText.md#show-a-splash-overlay-and-a-health-bar-over-a-sprite)
- [Give every screen its own painter, opened by a screen director](BLUEPRINTS-GameGraphicsAndText.md#give-every-screen-its-own-painter-opened-by-a-screen-director)
- [Share overlay furniture: panels, headings, menu rows, footers, messages](BLUEPRINTS-GameGraphicsAndText.md#share-overlay-furniture-panels-headings-menu-rows-footers-messages)
- [Draw a scrolling backdrop and parallax stars as a pure function of time](BLUEPRINTS-GameGraphicsAndText.md#draw-a-scrolling-backdrop-and-parallax-stars-as-a-pure-function-of-time)
- [Compose a timed splash from sprites and text with fades](BLUEPRINTS-GameGraphicsAndText.md#compose-a-timed-splash-from-sprites-and-text-with-fades)
- [Paint a heads-up display and stage banners from the running simulation](BLUEPRINTS-GameGraphicsAndText.md#paint-a-heads-up-display-and-stage-banners-from-the-running-simulation)
- [Enable HUD buttons from the rules engine's legal actions](BLUEPRINTS-GameGraphicsAndText.md#enable-hud-buttons-from-the-rules-engines-legal-actions)
- [Keep credits as styled data lines that painters and tests both read](BLUEPRINTS-GameGraphicsAndText.md#keep-credits-as-styled-data-lines-that-painters-and-tests-both-read)
- [Make a clickable credits card and credits screen out of hit regions](BLUEPRINTS-GameGraphicsAndText.md#make-a-clickable-credits-card-and-credits-screen-out-of-hit-regions)
- [Draw every pixel yourself with the pixel-frame presenter](BLUEPRINTS-GameGraphicsAndText.md#draw-every-pixel-yourself-with-the-pixel-frame-presenter)

### GameSoundAndMusic

- [Keep one audio engine for the whole application and hand it to every game host](BLUEPRINTS-GameSoundAndMusic.md#keep-one-audio-engine-for-the-whole-application-and-hand-it-to-every-game-host)
- [Start the engine and the sound from the title's first click](BLUEPRINTS-GameSoundAndMusic.md#start-the-engine-and-the-sound-from-the-titles-first-click)
- [Start music from the start action](BLUEPRINTS-GameSoundAndMusic.md#start-music-from-the-start-action)
- [Load sound effects into the audio engine once and register them with the game's facade](BLUEPRINTS-GameSoundAndMusic.md#load-sound-effects-into-the-audio-engine-once-and-register-them-with-the-games-facade)
- [Register every manifest sound with the engine's sound facade under the same key](BLUEPRINTS-GameSoundAndMusic.md#register-every-manifest-sound-with-the-engines-sound-facade-under-the-same-key)
- [Play sound effects with volume, pan and priority, within a voice pool and copy limits](BLUEPRINTS-GameSoundAndMusic.md#play-sound-effects-with-volume-pan-and-priority-within-a-voice-pool-and-copy-limits)
- [Keep every sound cue in one table from game events to effects](BLUEPRINTS-GameSoundAndMusic.md#keep-every-sound-cue-in-one-table-from-game-events-to-effects)
- [Play a sound effect for a game moment, honouring the sound setting](BLUEPRINTS-GameSoundAndMusic.md#play-a-sound-effect-for-a-game-moment-honouring-the-sound-setting)
- [Set bus volumes, mutes and fades for the player's mixer](BLUEPRINTS-GameSoundAndMusic.md#set-bus-volumes-mutes-and-fades-for-the-players-mixer)
- [Stream music from the backend in parts as it plays](BLUEPRINTS-GameSoundAndMusic.md#stream-music-from-the-backend-in-parts-as-it-plays)
- [Map game moments to music tracks in one table](BLUEPRINTS-GameSoundAndMusic.md#map-game-moments-to-music-tracks-in-one-table)
- [Play, cross-fade and quantise music with the music director](BLUEPRINTS-GameSoundAndMusic.md#play-cross-fade-and-quantise-music-with-the-music-director)
- [Turn musical moments into cross-fades, stingers and ducks over the engine's music director](BLUEPRINTS-GameSoundAndMusic.md#turn-musical-moments-into-cross-fades-stingers-and-ducks-over-the-engines-music-director)
- [Duck the music and play a stinger over it](BLUEPRINTS-GameSoundAndMusic.md#duck-the-music-and-play-a-stinger-over-it)
- [Play stems in lock and a playlist](BLUEPRINTS-GameSoundAndMusic.md#play-stems-in-lock-and-a-playlist)
- [Drain the music director's events while running and while paused](BLUEPRINTS-GameSoundAndMusic.md#drain-the-music-directors-events-while-running-and-while-paused)

### SavesSettingsAndAssets

- [Fetch a game's files once through the generated file-source client](BLUEPRINTS-SavesSettingsAndAssets.md#fetch-a-games-files-once-through-the-generated-file-source-client)
- [Fetch every game file through the generated file-source client](BLUEPRINTS-SavesSettingsAndAssets.md#fetch-every-game-file-through-the-generated-file-source-client)
- [Keep one asset manifest that the frontend loads and the backend serves](BLUEPRINTS-SavesSettingsAndAssets.md#keep-one-asset-manifest-that-the-frontend-loads-and-the-backend-serves)
- [Switch a feature on only when the backend lists its file](BLUEPRINTS-SavesSettingsAndAssets.md#switch-a-feature-on-only-when-the-backend-lists-its-file)
- [Show a loading screen with file and byte progress before the canvas](BLUEPRINTS-SavesSettingsAndAssets.md#show-a-loading-screen-with-file-and-byte-progress-before-the-canvas)
- [Load every game file by the asset manifest through the engine's asset loader](BLUEPRINTS-SavesSettingsAndAssets.md#load-every-game-file-by-the-asset-manifest-through-the-engines-asset-loader)
- [Load a level's files with the asset loader behind a loading screen](BLUEPRINTS-SavesSettingsAndAssets.md#load-a-levels-files-with-the-asset-loader-behind-a-loading-screen)
- [Show a loading pane driven by a progress signal](BLUEPRINTS-SavesSettingsAndAssets.md#show-a-loading-pane-driven-by-a-progress-signal)
- [Fetch many files in parallel lanes and report progress every frame](BLUEPRINTS-SavesSettingsAndAssets.md#fetch-many-files-in-parallel-lanes-and-report-progress-every-frame)
- [Compose many pictures within a time budget per animation frame](BLUEPRINTS-SavesSettingsAndAssets.md#compose-many-pictures-within-a-time-budget-per-animation-frame)
- [Keep settings and high scores in local storage behind the game crate's storage seam](BLUEPRINTS-SavesSettingsAndAssets.md#keep-settings-and-high-scores-in-local-storage-behind-the-game-crates-storage-seam)
- [Persist settings and high scores as plain text through a two-method storage trait](BLUEPRINTS-SavesSettingsAndAssets.md#persist-settings-and-high-scores-as-plain-text-through-a-two-method-storage-trait)
- [Turn stored settings into key and text pairs and read them back through a closure](BLUEPRINTS-SavesSettingsAndAssets.md#turn-stored-settings-into-key-and-text-pairs-and-read-them-back-through-a-closure)
- [Keep settings as key/value text behind a storage seam, with defaults and clamping](BLUEPRINTS-SavesSettingsAndAssets.md#keep-settings-as-keyvalue-text-behind-a-storage-seam-with-defaults-and-clamping)
- [Let a settings menu model change stored values and report what changed](BLUEPRINTS-SavesSettingsAndAssets.md#let-a-settings-menu-model-change-stored-values-and-report-what-changed)
- [Keep ranked high-score tables in the rules and store them as JSON without a JSON crate](BLUEPRINTS-SavesSettingsAndAssets.md#keep-ranked-high-score-tables-in-the-rules-and-store-them-as-json-without-a-json-crate)
- [Keep a list of records in one storage key as JSON](BLUEPRINTS-SavesSettingsAndAssets.md#keep-a-list-of-records-in-one-storage-key-as-json)
- [Save a running game into plain data with public getters only](BLUEPRINTS-SavesSettingsAndAssets.md#save-a-running-game-into-plain-data-with-public-getters-only)
- [Restore a save into a fresh engine with public setters](BLUEPRINTS-SavesSettingsAndAssets.md#restore-a-save-into-a-fresh-engine-with-public-setters)

### CardsAndDice

- [Reference the CardsAndDice package from the build program and the backend](BLUEPRINTS-CardsAndDice.md#reference-the-cardsanddice-package-from-the-build-program-and-the-backend)
- [Register the CardsAndDice crate bundle in the build program before materializing](BLUEPRINTS-CardsAndDice.md#register-the-cardsanddice-crate-bundle-in-the-build-program-before-materializing)
- [Name the engine and the CardsAndDice crates in the frontend's Cargo.toml](BLUEPRINTS-CardsAndDice.md#name-the-engine-and-the-cardsanddice-crates-in-the-frontends-cargotoml)
- [Serve the CardsAndDice artwork from the backend with one assembly-level line](BLUEPRINTS-CardsAndDice.md#serve-the-cardsanddice-artwork-from-the-backend-with-one-assembly-level-line)
- [Compress the SVG artwork and the catalog as they are served](BLUEPRINTS-CardsAndDice.md#compress-the-svg-artwork-and-the-catalog-as-they-are-served)
- [Fetch the add-in's files by catalog key through the generated client](BLUEPRINTS-CardsAndDice.md#fetch-the-add-ins-files-by-catalog-key-through-the-generated-client)
- [Share the game host, the artwork store and the load queue through one page context](BLUEPRINTS-CardsAndDice.md#share-the-game-host-the-artwork-store-and-the-load-queue-through-one-page-context)
- [Put the artwork store's GPU layer under the engine's layer on the game canvas](BLUEPRINTS-CardsAndDice.md#put-the-artwork-stores-gpu-layer-under-the-engines-layer-on-the-game-canvas)
- [Start the page in order: font, catalog, composed cards, then the sounds](BLUEPRINTS-CardsAndDice.md#start-the-page-in-order-font-catalog-composed-cards-then-the-sounds)
- [Load the CardsAndDice catalog, card back, dice and table sounds](BLUEPRINTS-CardsAndDice.md#load-the-cardsanddice-catalog-card-back-dice-and-table-sounds)
- [Let the game ask the page for documents through a shared queue](BLUEPRINTS-CardsAndDice.md#let-the-game-ask-the-page-for-documents-through-a-shared-queue)
- [Play the table's sounds through the engine's sound facade](BLUEPRINTS-CardsAndDice.md#play-the-tables-sounds-through-the-engines-sound-facade)
- [Create a seeded card table and attach it to the engine](BLUEPRINTS-CardsAndDice.md#create-a-seeded-card-table-and-attach-it-to-the-engine)
- [Attach a CardsAndDice table with a texture budget and the game's label font](BLUEPRINTS-CardsAndDice.md#attach-a-cardsanddice-table-with-a-texture-budget-and-the-games-label-font)
- [Drive the attached table from the game's callbacks](BLUEPRINTS-CardsAndDice.md#drive-the-attached-table-from-the-games-callbacks)
- [Drain the table's events every frame and react to them](BLUEPRINTS-CardsAndDice.md#drain-the-tables-events-every-frame-and-react-to-them)
- [Draw the attached table between the game's own background and HUD](BLUEPRINTS-CardsAndDice.md#draw-the-attached-table-between-the-games-own-background-and-hud)
- [Paint a HUD into draw lists around the table and submit it](BLUEPRINTS-CardsAndDice.md#paint-a-hud-into-draw-lists-around-the-table-and-submit-it)
- [Draw the game's own SVG pieces through the table's texture store](BLUEPRINTS-CardsAndDice.md#draw-the-games-own-svg-pieces-through-the-tables-texture-store)
- [Reset a table and reseed it so the same set-up replays the same cards and dice](BLUEPRINTS-CardsAndDice.md#reset-a-table-and-reseed-it-so-the-same-set-up-replays-the-same-cards-and-dice)
- [Make the built-in playing-card and tarot decks](BLUEPRINTS-CardsAndDice.md#make-the-built-in-playing-card-and-tarot-decks)
- [Make a deck of your own cards, with values and a back of its own](BLUEPRINTS-CardsAndDice.md#make-a-deck-of-your-own-cards-with-values-and-a-back-of-its-own)
- [Show piles as table areas: a stacked stock, a fanned hand, a discard stack](BLUEPRINTS-CardsAndDice.md#show-piles-as-table-areas-a-stacked-stock-a-fanned-hand-a-discard-stack)
- [Set up a dealer table: a centre stock, three player hands and a free board](BLUEPRINTS-CardsAndDice.md#set-up-a-dealer-table-a-centre-stock-three-player-hands-and-a-free-board)
- [Shuffle a deck's draw pile on the table with the deck's own generator](BLUEPRINTS-CardsAndDice.md#shuffle-a-decks-draw-pile-on-the-table-with-the-decks-own-generator)
- [Shuffle, then deal once the riffle has finished](BLUEPRINTS-CardsAndDice.md#shuffle-then-deal-once-the-riffle-has-finished)
- [Discard the unkept cards and deal as many new ones](BLUEPRINTS-CardsAndDice.md#discard-the-unkept-cards-and-deal-as-many-new-ones)
- [Deal around the players one card at a time, face up or face down](BLUEPRINTS-CardsAndDice.md#deal-around-the-players-one-card-at-a-time-face-up-or-face-down)
- [Toss the top card to an exact point and angle on a free board](BLUEPRINTS-CardsAndDice.md#toss-the-top-card-to-an-exact-point-and-angle-on-a-free-board)
- [Turn the selected cards over](BLUEPRINTS-CardsAndDice.md#turn-the-selected-cards-over)
- [Decide which cards may be selected or dragged from the game's own state](BLUEPRINTS-CardsAndDice.md#decide-which-cards-may-be-selected-or-dragged-from-the-games-own-state)
- [Turn a hidden card over when it is clicked](BLUEPRINTS-CardsAndDice.md#turn-a-hidden-card-over-when-it-is-clicked)
- [Inspect a card at a larger size on right click or long press](BLUEPRINTS-CardsAndDice.md#inspect-a-card-at-a-larger-size-on-right-click-or-long-press)
- [Give the player sound, reduced motion and animation speed switches](BLUEPRINTS-CardsAndDice.md#give-the-player-sound-reduced-motion-and-animation-speed-switches)
- [Score and label the cards from their definitions and resting poses](BLUEPRINTS-CardsAndDice.md#score-and-label-the-cards-from-their-definitions-and-resting-poses)
- [Put a set of dice on the table: pips, polyhedral, any number of sides, percentile](BLUEPRINTS-CardsAndDice.md#put-a-set-of-dice-on-the-table-pips-polyhedral-any-number-of-sides-percentile)
- [Work out the artwork a set of dice needs](BLUEPRINTS-CardsAndDice.md#work-out-the-artwork-a-set-of-dice-needs)
- [Roll, hold and reroll the dice once](BLUEPRINTS-CardsAndDice.md#roll-hold-and-reroll-the-dice-once)
- [Score dice, including a percentile pair, and label each die](BLUEPRINTS-CardsAndDice.md#score-dice-including-a-percentile-pair-and-label-each-die)
- [Build decks whose cards carry the rules card as data](BLUEPRINTS-CardsAndDice.md#build-decks-whose-cards-carry-the-rules-card-as-data)
- [Translate rule-engine events into queued table steps](BLUEPRINTS-CardsAndDice.md#translate-rule-engine-events-into-queued-table-steps)
- [Roll the table's dice to values the rules decided](BLUEPRINTS-CardsAndDice.md#roll-the-tables-dice-to-values-the-rules-decided)
- [Fetch only what a table shows, then draw its textures before the action](BLUEPRINTS-CardsAndDice.md#fetch-only-what-a-table-shows-then-draw-its-textures-before-the-action)
- [Hold the player's action until the table's textures are ready, then run it](BLUEPRINTS-CardsAndDice.md#hold-the-players-action-until-the-tables-textures-are-ready-then-run-it)
- [Show the preparation's progress as a bar on the table](BLUEPRINTS-CardsAndDice.md#show-the-preparations-progress-as-a-bar-on-the-table)
- [Prepare a new game's first cards before dealing them](BLUEPRINTS-CardsAndDice.md#prepare-a-new-games-first-cards-before-dealing-them)
- [Change the texture budget while the game runs](BLUEPRINTS-CardsAndDice.md#change-the-texture-budget-while-the-game-runs)
- [Compose cards with text drawn as outlines of the game's own font](BLUEPRINTS-CardsAndDice.md#compose-cards-with-text-drawn-as-outlines-of-the-games-own-font)
- [Compose self-contained SVG card faces and test them on the host](BLUEPRINTS-CardsAndDice.md#compose-self-contained-svg-card-faces-and-test-them-on-the-host)
- [Browse every SVG of the catalog page by page, and open one large](BLUEPRINTS-CardsAndDice.md#browse-every-svg-of-the-catalog-page-by-page-and-open-one-large)

### BackendGeneratedDocuments

- [Generate a PDF on the backend from a record the frontend sends (the whole path)](BLUEPRINTS-BackendGeneratedDocuments.md#generate-a-pdf-on-the-backend-from-a-record-the-frontend-sends-the-whole-path)
- [Keep built documents on an in-memory shelf for their download](BLUEPRINTS-BackendGeneratedDocuments.md#keep-built-documents-on-an-in-memory-shelf-for-their-download)
- [Make a self-sufficient record for a document the backend builds](BLUEPRINTS-BackendGeneratedDocuments.md#make-a-self-sufficient-record-for-a-document-the-backend-builds)
- [Declare a document request as a wire contract with required and optional members](BLUEPRINTS-BackendGeneratedDocuments.md#declare-a-document-request-as-a-wire-contract-with-required-and-optional-members)
- [Convert a rules crate's record into the generated contract types](BLUEPRINTS-BackendGeneratedDocuments.md#convert-a-rules-crates-record-into-the-generated-contract-types)
- [Check an untrusted record against explicit limits and report problems by field path](BLUEPRINTS-BackendGeneratedDocuments.md#check-an-untrusted-record-against-explicit-limits-and-report-problems-by-field-path)
- [Cap the size of a request body for one action](BLUEPRINTS-BackendGeneratedDocuments.md#cap-the-size-of-a-request-body-for-one-action)
- [Build a multi-page PDF by hand with CodeBrix.PdfDocuments](BLUEPRINTS-BackendGeneratedDocuments.md#build-a-multi-page-pdf-by-hand-with-codebrixpdfdocuments)
- [Register embedded fonts with the PDF library so no system font is ever used](BLUEPRINTS-BackendGeneratedDocuments.md#register-embedded-fonts-with-the-pdf-library-so-no-system-font-is-ever-used)
- [Wrap text by measuring words and flow it onto new pages](BLUEPRINTS-BackendGeneratedDocuments.md#wrap-text-by-measuring-words-and-flow-it-onto-new-pages)
- [Set a story in two balanced columns that continue on the next page](BLUEPRINTS-BackendGeneratedDocuments.md#set-a-story-in-two-balanced-columns-that-continue-on-the-next-page)
- [Set a line in a font that may refuse it, and leave it out if it does](BLUEPRINTS-BackendGeneratedDocuments.md#set-a-line-in-a-font-that-may-refuse-it-and-leave-it-out-if-it-does)
- [Draw SVG art onto a PDF page as vector shapes](BLUEPRINTS-BackendGeneratedDocuments.md#draw-svg-art-onto-a-pdf-page-as-vector-shapes)
- [Crop a picture to the part that is drawn, worked out from its shapes](BLUEPRINTS-BackendGeneratedDocuments.md#crop-a-picture-to-the-part-that-is-drawn-worked-out-from-its-shapes)
- [Parse SVG path data once and send it to several sinks](BLUEPRINTS-BackendGeneratedDocuments.md#parse-svg-path-data-once-and-send-it-to-several-sinks)
- [Record every drawn line so tests can read the document back](BLUEPRINTS-BackendGeneratedDocuments.md#record-every-drawn-line-so-tests-can-read-the-document-back)
- [Test a generated PDF: header, page count, drawn text, embedded fonts](BLUEPRINTS-BackendGeneratedDocuments.md#test-a-generated-pdf-header-page-count-drawn-text-embedded-fonts)
- [Let a developer dump the generated document from a test run](BLUEPRINTS-BackendGeneratedDocuments.md#let-a-developer-dump-the-generated-document-from-a-test-run)
- [Test SVG-to-PDF drawing with a fixture of every element, transform arithmetic and real art](BLUEPRINTS-BackendGeneratedDocuments.md#test-svg-to-pdf-drawing-with-a-fixture-of-every-element-transform-arithmetic-and-real-art)

### TestingGames-RulesAndBackendTests

- [Test the rules crate natively from a test module inside the crate](BLUEPRINTS-TestingGames-RulesAndBackendTests.md#test-the-rules-crate-natively-from-a-test-module-inside-the-crate)
- [Keep the native tests inside the crate with a harness that sets exact positions](BLUEPRINTS-TestingGames-RulesAndBackendTests.md#keep-the-native-tests-inside-the-crate-with-a-harness-that-sets-exact-positions)
- [Supply the decks through a catalog trait so tests never depend on the content](BLUEPRINTS-TestingGames-RulesAndBackendTests.md#supply-the-decks-through-a-catalog-trait-so-tests-never-depend-on-the-content)
- [List every event kind so the game's tables can be checked against it](BLUEPRINTS-TestingGames-RulesAndBackendTests.md#list-every-event-kind-so-the-games-tables-can-be-checked-against-it)
- [Fence determinism with a state hash and golden-seed runs](BLUEPRINTS-TestingGames-RulesAndBackendTests.md#fence-determinism-with-a-state-hash-and-golden-seed-runs)
- [Pin whole games with golden seeds, a state hash and a replay test](BLUEPRINTS-TestingGames-RulesAndBackendTests.md#pin-whole-games-with-golden-seeds-a-state-hash-and-a-replay-test)
- [Swap the random source and clone the simulation in tests](BLUEPRINTS-TestingGames-RulesAndBackendTests.md#swap-the-random-source-and-clone-the-simulation-in-tests)
- [Test the session's screen flow without an engine](BLUEPRINTS-TestingGames-RulesAndBackendTests.md#test-the-sessions-screen-flow-without-an-engine)
- [Test input bindings with simulated keys and a simulated pad, on the host](BLUEPRINTS-TestingGames-RulesAndBackendTests.md#test-input-bindings-with-simulated-keys-and-a-simulated-pad-on-the-host)
- [Test music moments against a recording sound output](BLUEPRINTS-TestingGames-RulesAndBackendTests.md#test-music-moments-against-a-recording-sound-output)
- [Test painters by reading their draw lists back](BLUEPRINTS-TestingGames-RulesAndBackendTests.md#test-painters-by-reading-their-draw-lists-back)
- [Play a whole game through the real engine in a host test](BLUEPRINTS-TestingGames-RulesAndBackendTests.md#play-a-whole-game-through-the-real-engine-in-a-host-test)
- [Play a whole game through the game driver and the card table in a host test](BLUEPRINTS-TestingGames-RulesAndBackendTests.md#play-a-whole-game-through-the-game-driver-and-the-card-table-in-a-host-test)
- [Test the manifest against the backend's asset folder from cargo test](BLUEPRINTS-TestingGames-RulesAndBackendTests.md#test-the-manifest-against-the-backends-asset-folder-from-cargo-test)
- [Give every backend test project the same set of test packages](BLUEPRINTS-TestingGames-RulesAndBackendTests.md#give-every-backend-test-project-the-same-set-of-test-packages)
- [Lay out backend test projects with xUnit v3 and SilverAssertions](BLUEPRINTS-TestingGames-RulesAndBackendTests.md#lay-out-backend-test-projects-with-xunit-v3-and-silverassertions)
- [Give a failure message the item it failed on](BLUEPRINTS-TestingGames-RulesAndBackendTests.md#give-a-failure-message-the-item-it-failed-on)
- [Build an expensive result once for a whole class with a static Lazy](BLUEPRINTS-TestingGames-RulesAndBackendTests.md#build-an-expensive-result-once-for-a-whole-class-with-a-static-lazy)
- [Test a stateful service by handing it a clock you move by hand](BLUEPRINTS-TestingGames-RulesAndBackendTests.md#test-a-stateful-service-by-handing-it-a-clock-you-move-by-hand)
- [Hold a file source to the game crate's manifest in a .NET test](BLUEPRINTS-TestingGames-RulesAndBackendTests.md#hold-a-file-source-to-the-game-crates-manifest-in-a-net-test)
- [Test a file source the way the platform will use it](BLUEPRINTS-TestingGames-RulesAndBackendTests.md#test-a-file-source-the-way-the-platform-will-use-it)
- [Test a file source as a library: refusals, cancellation, concurrency, declarability](BLUEPRINTS-TestingGames-RulesAndBackendTests.md#test-a-file-source-as-a-library-refusals-cancellation-concurrency-declarability)
- [Test that every file the frontend asks for is served](BLUEPRINTS-TestingGames-RulesAndBackendTests.md#test-that-every-file-the-frontend-asks-for-is-served)
- [Test a file source's content types, ETags, seeking and refusals](BLUEPRINTS-TestingGames-RulesAndBackendTests.md#test-a-file-sources-content-types-etags-seeking-and-refusals)
- [Start the real backend on a free port in a test and check what it sends](BLUEPRINTS-TestingGames-RulesAndBackendTests.md#start-the-real-backend-on-a-free-port-in-a-test-and-check-what-it-sends)
- [Test a file source over HTTP: whole files, ranges, 304 and 416](BLUEPRINTS-TestingGames-RulesAndBackendTests.md#test-a-file-source-over-http-whole-files-ranges-304-and-416)
- [Read real records from JSON fixtures the way the backend reads a request body](BLUEPRINTS-TestingGames-RulesAndBackendTests.md#read-real-records-from-json-fixtures-the-way-the-backend-reads-a-request-body)
- [Test a validator with hostile input and assert the exact field paths](BLUEPRINTS-TestingGames-RulesAndBackendTests.md#test-a-validator-with-hostile-input-and-assert-the-exact-field-paths)

### TestingGames-InPageSelfTests

- [Run an in-page self-test of the real game from ?selftest](BLUEPRINTS-TestingGames-InPageSelfTests.md#run-an-in-page-self-test-of-the-real-game-from-selftest)
- [Run a self-test across a reload by carrying its counts in the address](BLUEPRINTS-TestingGames-InPageSelfTests.md#run-a-self-test-across-a-reload-by-carrying-its-counts-in-the-address)
- [Run an unattended walkthrough that carries its counts across a reload in session storage](BLUEPRINTS-TestingGames-InPageSelfTests.md#run-an-unattended-walkthrough-that-carries-its-counts-across-a-reload-in-session-storage)
- [Run grouped checks on a self-test page and choose the groups from the address](BLUEPRINTS-TestingGames-InPageSelfTests.md#run-grouped-checks-on-a-self-test-page-and-choose-the-groups-from-the-address)
- [Show one game host at a time on the self-test page](BLUEPRINTS-TestingGames-InPageSelfTests.md#show-one-game-host-at-a-time-on-the-self-test-page)
- [Walk a card table through every screen in the page and report PASS or FAIL lines](BLUEPRINTS-TestingGames-InPageSelfTests.md#walk-a-card-table-through-every-screen-in-the-page-and-report-pass-or-fail-lines)
- [Wait on the game from page code without blocking it](BLUEPRINTS-TestingGames-InPageSelfTests.md#wait-on-the-game-from-page-code-without-blocking-it)
- [Let an autopilot play a whole game inside the self-test](BLUEPRINTS-TestingGames-InPageSelfTests.md#let-an-autopilot-play-a-whole-game-inside-the-self-test)
- [Compare a game played on the animated table with a pinned golden game](BLUEPRINTS-TestingGames-InPageSelfTests.md#compare-a-game-played-on-the-animated-table-with-a-pinned-golden-game)
- [Check the exported PDF end to end from the page](BLUEPRINTS-TestingGames-InPageSelfTests.md#check-the-exported-pdf-end-to-end-from-the-page)
- [Time the artwork pipeline from set-up to the first face on the table](BLUEPRINTS-TestingGames-InPageSelfTests.md#time-the-artwork-pipeline-from-set-up-to-the-first-face-on-the-table)
- [Ask an outside driver for real input with ACTION and MARK console lines](BLUEPRINTS-TestingGames-InPageSelfTests.md#ask-an-outside-driver-for-real-input-with-action-and-mark-console-lines)
- [Ask an outside driver for real clicks, taps and right clicks on page elements](BLUEPRINTS-TestingGames-InPageSelfTests.md#ask-an-outside-driver-for-real-clicks-taps-and-right-clicks-on-page-elements)
- [Click a button the game drew on the canvas, by its hit region](BLUEPRINTS-TestingGames-InPageSelfTests.md#click-a-button-the-game-drew-on-the-canvas-by-its-hit-region)
- [Ask a driver for real clicks, keys and touches with ACTION lines](BLUEPRINTS-TestingGames-InPageSelfTests.md#ask-a-driver-for-real-clicks-keys-and-touches-with-action-lines)
- [Ask a driver for real clicks, drags and touches on a card table](BLUEPRINTS-TestingGames-InPageSelfTests.md#ask-a-driver-for-real-clicks-drags-and-touches-on-a-card-table)
- [Check that the start click really started the sound](BLUEPRINTS-TestingGames-InPageSelfTests.md#check-that-the-start-click-really-started-the-sound)
- [Check that page requests without a user activation are refused and reported](BLUEPRINTS-TestingGames-InPageSelfTests.md#check-that-page-requests-without-a-user-activation-are-refused-and-reported)
- [Find where a playfield point is on the page, and check the canvas is drawing](BLUEPRINTS-TestingGames-InPageSelfTests.md#find-where-a-playfield-point-is-on-the-page-and-check-the-canvas-is-drawing)
- [Check that the game canvas draws and changes by copying it into a 2D canvas](BLUEPRINTS-TestingGames-InPageSelfTests.md#check-that-the-game-canvas-draws-and-changes-by-copying-it-into-a-2d-canvas)
- [Read pixels off the WebGPU canvas and compare them with the blending arithmetic](BLUEPRINTS-TestingGames-InPageSelfTests.md#read-pixels-off-the-webgpu-canvas-and-compare-them-with-the-blending-arithmetic)
- [Check that a host shown again by a new canvas keeps its GPU resources](BLUEPRINTS-TestingGames-InPageSelfTests.md#check-that-a-host-shown-again-by-a-new-canvas-keeps-its-gpu-resources)
- [Read a texture back from the GPU and compare it with a reference drawing](BLUEPRINTS-TestingGames-InPageSelfTests.md#read-a-texture-back-from-the-gpu-and-compare-it-with-a-reference-drawing)
- [Check a composed card's text layout from what the composer reports](BLUEPRINTS-TestingGames-InPageSelfTests.md#check-a-composed-cards-text-layout-from-what-the-composer-reports)
- [Put a simulated gamepad in place of the browser's in a self-test](BLUEPRINTS-TestingGames-InPageSelfTests.md#put-a-simulated-gamepad-in-place-of-the-browsers-in-a-self-test)
- [Put a simulated gamepad at the engine's seam to test pad input without a pad](BLUEPRINTS-TestingGames-InPageSelfTests.md#put-a-simulated-gamepad-at-the-engines-seam-to-test-pad-input-without-a-pad)
- [Check the music, the pause duck and page hiding from engine and audio state](BLUEPRINTS-TestingGames-InPageSelfTests.md#check-the-music-the-pause-duck-and-page-hiding-from-engine-and-audio-state)
- [Count what a stream asks for, to prove it reads in parts](BLUEPRINTS-TestingGames-InPageSelfTests.md#count-what-a-stream-asks-for-to-prove-it-reads-in-parts)
- [Tee the engine's log to the console and a buffer the walkthrough checks](BLUEPRINTS-TestingGames-InPageSelfTests.md#tee-the-engines-log-to-the-console-and-a-buffer-the-walkthrough-checks)
