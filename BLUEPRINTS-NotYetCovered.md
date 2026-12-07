# CodeBrix.WebPlatform.GameEngine Blueprints: Not yet covered by a sample

This file lists the topics that the game applications of this repository -
BrixInvaders, GoddessTempleDiscovery, GameEngineDemo and CardsAndDiceDemo - do
not demonstrate yet, so a reader looking for one of them knows the gap is known
rather than hidden in another file. It holds no recipes. Where the engine's
AGENT-README (the repository's AGENT-README.txt) or the CardsAndDice
AGENT-README (src/CodeBrix.WebPlatform.GameEngine.CardsAndDice/AGENT-README.txt)
documents a topic, the item names its section; where the blueprints of another
CodeBrix.WebPlatform repository cover it, the item names that repository.

This file is one of the CodeBrix.WebPlatform.GameEngine blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Related blueprints

- [BLUEPRINTS-GameHostingAndLoop.md](BLUEPRINTS-GameHostingAndLoop.md) - what the samples do show of hosting a game, its start, its loop and its pauses
- [BLUEPRINTS-GameGraphicsAndText.md](BLUEPRINTS-GameGraphicsAndText.md) - the tiles, sprites, cameras, particles, lighting and effects the samples do use
- [BLUEPRINTS-InputAndControls.md](BLUEPRINTS-InputAndControls.md) - the action map, gamepads and on-screen controls the samples do use
- [BLUEPRINTS-GameSoundAndMusic.md](BLUEPRINTS-GameSoundAndMusic.md) - the sound facade and the music director as the samples use them
- [BLUEPRINTS-SavesSettingsAndAssets.md](BLUEPRINTS-SavesSettingsAndAssets.md) - the settings, high scores and in-page save the samples do keep
- [BLUEPRINTS-CardsAndDice.md](BLUEPRINTS-CardsAndDice.md) - the CardsAndDice features the samples do use
- [BLUEPRINTS-BackendGeneratedDocuments.md](BLUEPRINTS-BackendGeneratedDocuments.md) - the PDF path the GoddessTempleDiscovery sample does show
- [BLUEPRINTS-TestingGames-InPageSelfTests.md](BLUEPRINTS-TestingGames-InPageSelfTests.md) - the in-page self-tests the samples use instead of browser tests

---

## Not yet covered by a sample

**Hosting a game and its loop**

- A layer of the application's own drawn under or over the engine's - a 3D
  scene from the WebGpu add-in's Graphics crate behind a 2D game, say - with
  `GameCanvas`'s `under` / `over` and a transparent `clear_color` (the
  AGENT-README section THE FRONTEND SIDE documents it, under SHOWING A GAME).
- An application with a WebGPU canvas of its own that puts the engine's layer
  among its layers (`host.engine_layer()`, `host.mount`) (the AGENT-README
  section THE FRONTEND SIDE documents it, under SHOWING A GAME).
- A texture the game drew on the GPU itself, handed to the engine as a render
  target (`browser::adopt_render_target`) (the AGENT-README section THE
  FRONTEND SIDE documents it, under THE RENDERER CONTRACT).
- Drawing between fixed steps for smooth motion
  (`step_clock().interpolation_alpha()`) (the AGENT-README section THE FRONTEND
  SIDE documents it, under THE GAME TRAIT AND ONE FRAME).
- A render resolution that follows the canvas as the window changes
  (`RenderResolution::TrackCanvas`), and a game that answers a new render size
  (`on_render_resized`) (the AGENT-README section THE FRONTEND SIDE documents
  them, under CONFIGURATION and THE GAME TRAIT AND ONE FRAME).
- Pausing when the canvas loses the keyboard focus (`pause_when_focus_lost`)
  and the focus notices (`on_focus_lost` / `on_focus_gained`) (the
  AGENT-README section THE FRONTEND SIDE documents it, under LIFECYCLE AND
  PAUSE).
- Engine plugins with hooks around every cycle and render (`EnginePlugin`), and
  typed value bags on the engine, scenes, layers and sprites (`TypedValueBag`,
  `ValueKey`) (the AGENT-README section THE FRONTEND SIDE documents them, under
  PAGE SERVICES, LOGGING, VALUE BAGS, PLUGINS).
- A lost GPU device on real hardware, and the CardsAndDice artwork store
  drawing its textures again on the new device (`device_generation`,
  `take_replaced`) (the CardsAndDice AGENT-README section THE FRONTEND SIDE
  documents it, under 5. TEXTURES).
- A game behind a code-split point, downloaded only by the pages that play it:
  no game sample is split; the CodeBrix.WebPlatform repository's blueprints on
  code splitting show a large add-in kept out of the pages that do not use it.

**The world: tiles, sprites, cameras and effects**

- Tilesheet definitions in the `.gts` JSON form, read, validated and written
  (`TilesheetDefinitionSerializer`, `TilesheetDefinitionValidator`), and
  regions with padding, margins and per-frame collision overrides
  (`add_region`) (the AGENT-README section THE FRONTEND SIDE documents them,
  under TILESHEETS AND .gts).
- Scripted sprite movement - a move to a point over a time with an easing
  curve, a sprite that follows another (`movement.move_to`, `move_by`,
  `follow_sprite_soft` / `_hard`) - and the sprite effects `pulse_to` and
  `start_jiggle` (the AGENT-README section THE FRONTEND SIDE documents them,
  under SPRITES, ANIMATION, MOVEMENT).
- Animated tiles from a Tiled map, with animators the game attaches from the
  import's `animated_tiles` (the AGENT-README section THE FRONTEND SIDE
  documents it, under TILED MAPS).
- Collision queries and colliders of the game's own (`query_aabb`,
  `ColliderOwner::Custom`) (the AGENT-README section THE FRONTEND SIDE
  documents them, under COLLISIONS).
- A minimap drawn as a second view kept where it is placed (`add_view`), a
  darkened room rather than a darkened view (`add_layer_darkness`), and an
  earthquake with its own easing (`earthquake_with`) (the AGENT-README section
  THE FRONTEND SIDE documents them, under VIEWS AND CAMERAS, LIGHTING and
  DISPLAY EFFECTS).
- A rules crate that uses the engine's browser-free modules - timers,
  collisions, components - and is still tested with `cargo test`; the samples'
  rules crates use none of them (the AGENT-README section OVERVIEW documents
  it).

**Input**

- Input profiles kept as JSON files (`input::profile_format`:
  `profile_to_json`, `profile_from_json`) (the AGENT-README section THE
  FRONTEND SIDE documents it, under INPUT, THE PROFILE FORMAT).
- A controls screen where the player rebinds an action and the changed profile
  is stored; the samples switch between profiles the game defines (the
  AGENT-README section THE FRONTEND SIDE documents the profile's `rebind`,
  `unbind` and the map's `set_profile`, under INPUT, ACTIONS).
- Ignoring what is held when a screen opens (`suppress_held`), and the button
  names the browser shows for a physical key on the player's layout
  (`display_name`) (the AGENT-README section THE FRONTEND SIDE documents them,
  under INPUT).
- A layout for a gamepad without the browser's standard mapping
  (`Gamepads::set_remap_hook`, `set_layout_for`) (the AGENT-README section THE
  FRONTEND SIDE documents it, under INPUT, GAMEPADS).
- Keyboard or gamepad control of a card table - choosing, selecting and
  dealing cards without a pointer; the card samples are mouse and touch only.

**Sound and music**

- A duck the game holds and releases itself (`push_duck` / `release_duck`),
  jumping to a marker of a track's timeline (`jump_to_marker`), seeking a
  playing track (`music.seek`), and a track made from a loaded sound rather
  than a stream (`MusicTrack::sound`) (the AGENT-README section THE FRONTEND
  SIDE documents them, under AUDIO, THE MUSIC DIRECTOR).

**Saving and loading**

- A game in progress saved across visits - in the browser's local storage or
  through a backend API of the application's own - and restored; the samples
  keep a save only while the page is open, and keep settings and high scores
  in local storage (the AGENT-README section THE FRONTEND SIDE documents it,
  under SAVING A GAME).
- Restoring saved ids into a fresh engine (`insert_at` and the other
  `insert_*_at` calls, `Handle::from_parts`) rather than building the world in
  the same order (the AGENT-README section THE FRONTEND SIDE documents it,
  under SAVING A GAME).
- A recorded replay of a real game - the inputs of every step stored and
  played back - and a check that a WebAssembly run of the rules matches a host
  run; the samples pin determinism with state hashes and golden seeds on the
  host.
- An asset provider of the game's own behind the engine's asset manager
  (`AssetProvider`, `MemoryAssetProvider`) (the AGENT-README section THE
  FRONTEND SIDE documents it, under ASSETS AND THE LOADER).

**Cards and dice**

- Saving a card table mid-deal and mid-roll and restoring it so it runs on
  identically (`set_queued_steps`, `set_in_flight`, `set_deal_sequences`, the
  generators' `state` / `set_state`) (the CardsAndDice AGENT-README section THE
  FRONTEND SIDE documents it, under 2. THE DECKS AND THE TABLE, SAVING).
- The table actions `rotate`, `place_card`, `try_drop`, `cut_pile` and
  `reset_deck`, queued steps with markers (`queue_step`, `StepReached`), and
  finishing every animation at once (`complete_animations`) (the CardsAndDice
  AGENT-README section THE FRONTEND SIDE documents them).
- Dropping cards by drag onto piles and reacting to the drop (`CardDropped`),
  and the `CardDealt` and `AnimationsCompleted` events (the CardsAndDice
  AGENT-README section THE FRONTEND SIDE documents them).
- The `CardLayout::Grid` and `CardLayout::Circle` area layouts (the
  CardsAndDice AGENT-README section THE FRONTEND SIDE documents them).
- A card table under a moving camera, with the pointer mapped by the game
  (`table.pointer`, or a `PointerFeed` of its own) (the CardsAndDice
  AGENT-README section THE FRONTEND SIDE documents it, under 4. ATTACHING THE
  TABLE).
- The card composer's title alignment (`title_align`) and a game's own SVG
  that carries `<text>`, drawn with the game's font (`set_svg_options`) (the
  CardsAndDice AGENT-README sections TEXT ON CARDS and WHAT THIS PACKAGE DOES
  NOT DO document them).
- The add-in's artwork behind sign-in (`FileSourceAccess.Authorize`), served
  under another name, or served by the backend's own code with the route
  switched off (`ExcludedFileSources`, `ServeFileSources = false`), and the
  .NET `AssetCatalog` (`Find`, `Search`, `Open`, `ReadSvg`) (the CardsAndDice
  AGENT-README section THE BACKEND SIDE documents them).
- Host (native) tests of a card game's rules where the rules live in the
  browser game: CardsAndDiceDemo keeps its rules in the page and checks them
  with its in-page walkthrough; GoddessTempleDiscovery shows a rules crate
  tested natively.

**Documents a game exports**

- A test that starts the backend and checks the Field Journal's endpoints: the
  400 problem body and its field paths, the ticket, the download's headers,
  the 404 once a journal is gone, the request marker, and the 413 for an
  oversized body.
- A document written to a stream as it is built, or answered as a seekable
  file, rather than built whole in memory.
- Built documents kept across a restart or shared by several instances of the
  backend; the sample's shelf is in memory.
- PDF outlines, links and document security; SVG art that uses text, clip
  paths or CSS classes on its way into a PDF.
- Zip archives, Excel workbooks and CSV files: no game sample makes them; the
  CodeBrix.WebPlatform repository's blueprints on backend-generated documents
  show them.

**Testing and browsers**

- Browser tests of the game pages written with the PlayTest add-in; the
  samples test in the page with their own self-tests, and the outside driver
  that answers their ACTION lines is not part of the repository. The
  CodeBrix.WebPlatform.PlayTest repository's blueprints show the add-in.
- A real game controller, real rumble and pointer lock under test, and any
  browser other than Google Chrome on Linux (the AGENT-README section THE
  FRONTEND SIDE documents what has been run, under BROWSERS).

**Beyond one player in one page**

- Several players over the network - turns or positions sent through the
  platform's hubs; the CodeBrix.WebPlatform repository's blueprints on live
  updates show hubs and their generated clients.
- Sign-in, per-player data kept by the backend, and a backend API of the
  game's own for scores or saves; the CodeBrix.WebPlatform repository's
  blueprints cover sign-in and backend data.

Framework-level subjects the game samples do not show - theme tokens, the
build's size report and its shrinking options, Docker - are subjects of the
CodeBrix.WebPlatform repository's blueprints. An application may supply and use
fonts of its own, which is intended and supported; the libraries use only fonts
that ship in a CodeBrix.* NuGet package.
