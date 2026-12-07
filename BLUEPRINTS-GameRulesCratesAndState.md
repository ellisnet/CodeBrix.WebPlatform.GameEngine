# CodeBrix.WebPlatform.GameEngine Blueprints: Rules crates, sessions and game state

These recipes cover how the code of a game is organised so that most of it can
be tested with plain `cargo test` on the development machine. The two complete
sample games, BrixInvaders and GoddessTempleDiscovery, are three layers each:
a rules crate that depends on nothing but the standard library, a game crate
that adds the engine but never touches the browser, and a thin frontend
application that owns the page, fetching and storage. The
recipes show the crate manifests and documentation that state that contract,
the seams the game crate declares for what only a page can supply, and a
single written policy on which errors panic and which never fail.

Between the engine and the rules sits a session: it holds the screen flow, the
running simulation, the settings and the high scores, is advanced one fixed
step at a time, and queues everything it wants done outside itself - sounds,
music moments, links, rumble - for the engine-facing game to carry out. The
real-time rules advance in fixed steps, count their timers in whole steps,
test overlaps in a fixed order and report what happened as a list of events;
the screens are a state machine that hands the game commands, with an
attract-mode demo played through the same input value as a player. A
turn-based game shows the other shape: a rules engine driven through its
state, its legal actions, `apply` and the events it returns, with presentation
steps queued behind the table's animations and computer turns paced to the
table. The last sections cover randomness - one seeded source per simulation,
seeds from the page, a trait that lets a cards-and-dice table decide the
shuffles and dice, a separate generator for the computer players, text
variants chosen from the seed - and rules and content kept as data: tuning
tables, level descriptions, content tables built once, and enums with stable
names.

Reach for this file when you are starting a game and deciding where its code
lives, when a test needs a game to replay exactly from a seed, or when the
engine-facing code is growing rules of its own that belong in the rules crate.

This file is one of the CodeBrix.WebPlatform.GameEngine blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Split a game into a rules crate, a browser-free game crate and a thin frontend](#split-a-game-into-a-rules-crate-a-browser-free-game-crate-and-a-thin-frontend)
- [Keep a game's rules in a crate with no dependencies beside the game crate](#keep-a-games-rules-in-a-crate-with-no-dependencies-beside-the-game-crate)
- [Keep a turn-based game's rules and content in a crate with no dependencies](#keep-a-turn-based-games-rules-and-content-in-a-crate-with-no-dependencies)
- [Keep the game crate browser-free with seams the frontend fills](#keep-the-game-crate-browser-free-with-seams-the-frontend-fills)
- [Decide once which errors panic and which never fail](#decide-once-which-errors-panic-and-which-never-fail)
- [Keep the whole game in a session with no engine in it](#keep-the-whole-game-in-a-session-with-no-engine-in-it)
- [Carry out the session's requests: sounds, levels, music, links, rumble](#carry-out-the-sessions-requests-sounds-levels-music-links-rumble)
- [Report game moments to the page as one enum the game crate owns](#report-game-moments-to-the-page-as-one-enum-the-game-crate-owns)
- [Advance the rules one fixed step at a time from the engine](#advance-the-rules-one-fixed-step-at-a-time-from-the-engine)
- [Count timers down so a whole number of steps lasts exactly that many steps](#count-timers-down-so-a-whole-number-of-steps-lasts-exactly-that-many-steps)
- [Test overlap with centre-and-half-extent boxes in a fixed order](#test-overlap-with-centre-and-half-extent-boxes-in-a-fixed-order)
- [Report what happened in a step as a list of events the game turns into sound and pictures](#report-what-happened-in-a-step-as-a-list-of-events-the-game-turns-into-sound-and-pictures)
- [Drive the screens with a state machine that hands the game commands](#drive-the-screens-with-a-state-machine-that-hands-the-game-commands)
- [Leave Quit out of the title menu in a browser page](#leave-quit-out-of-the-title-menu-in-a-browser-page)
- [Play an attract-mode demo through the same input value](#play-an-attract-mode-demo-through-the-same-input-value)
- [Drive a turn-based rules engine through state, legal actions, apply and events](#drive-a-turn-based-rules-engine-through-state-legal-actions-apply-and-events)
- [Queue presentation steps that wait for the table and a hold time](#queue-presentation-steps-that-wait-for-the-table-and-a-hold-time)
- [Pace computer turns so they act only when the table is idle and no page is open](#pace-computer-turns-so-they-act-only-when-the-table-is-idle-and-no-page-is-open)
- [Route every random draw through one seeded source the simulation owns](#route-every-random-draw-through-one-seeded-source-the-simulation-owns)
- [Seed each game from the page, not from inside the rules](#seed-each-game-from-the-page-not-from-inside-the-rules)
- [Put every shuffle and die behind one trait so a cards-and-dice table can decide them](#put-every-shuffle-and-die-behind-one-trait-so-a-cards-and-dice-table-can-decide-them)
- [Give the computer players their own random source](#give-the-computer-players-their-own-random-source)
- [Pick one of several text variants from the seed without touching the random source](#pick-one-of-several-text-variants-from-the-seed-without-touching-the-random-source)
- [Keep the tuning numbers in one static table per difficulty](#keep-the-tuning-numbers-in-one-static-table-per-difficulty)
- [Describe each level as data: cumulative feature flags and letter-coded wave rows](#describe-each-level-as-data-cumulative-feature-flags-and-letter-coded-wave-rows)
- [Build the content tables once and hand out static slices](#build-the-content-tables-once-and-hand-out-static-slices)
- [Give enums stable names with one small macro](#give-enums-stable-names-with-one-small-macro)

## Related blueprints

- [BLUEPRINTS-GameHostingAndLoop.md](BLUEPRINTS-GameHostingAndLoop.md) - the page, the engine configuration and the `Game` callbacks that step the session
- [BLUEPRINTS-InputAndControls.md](BLUEPRINTS-InputAndControls.md) - how keys, pointers and gamepads become the device-free input values the rules take
- [BLUEPRINTS-SavesSettingsAndAssets.md](BLUEPRINTS-SavesSettingsAndAssets.md) - the settings and high-score tables the rules crate turns into stored text
- [BLUEPRINTS-GameSoundAndMusic.md](BLUEPRINTS-GameSoundAndMusic.md) - the sound table and music moments the rules' events turn into
- [BLUEPRINTS-TestingGames-RulesAndBackendTests.md](BLUEPRINTS-TestingGames-RulesAndBackendTests.md) - native tests of the rules and game crates, state hashes and golden-seed runs
- [BLUEPRINTS-CardsAndDice.md](BLUEPRINTS-CardsAndDice.md) - the table a turn-based rules engine is presented on
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - the engine's scene, entity and state helpers no sample uses yet

---

## Splitting a game into crates

### Split a game into a rules crate, a browser-free game crate and a thin frontend

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates (goddesstemplediscovery-rules and -game)

**When you want this.** A game big enough to need tests. You want the rules
tested with plain `cargo test`, the game on the engine (screens, input, sound,
music, storage, assets) tested on the host too, and only the browser-facing
glue in the frontend application.

**The shape.** Three layers, each depending only on the one below:
`brixinvaders-rules` (pure Rust, no engine, no browser), `brixinvaders-game`
(the rules crate plus `codebrix-gameengine`, browser-free: it uses only the
engine's non-`browser` modules), and the frontend (`src/`), which owns the
page, fetching, local storage and the self-test. The game crate reaches the
browser only through seams it declares (a storage trait, the engine's `Game`
callbacks, the asset manifest the frontend loads by).

**Code.**

```toml
# Adapted from CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/Cargo.toml
# brixinvaders-game: the BrixInvaders sample game on the engine, browser-free. It holds everything
# of the game that is not the browser: the session (the screen flow, the running game, the attract
# demo, the high-score tables, the settings), the screen painters that turn it into DRAW LISTS, the
# HUD, the star field, the particle bursts, the input actions with both gamepad profiles and the
# on-screen touch controls, the sound table, the music moments over the engine's music director,
# rumble, persistence as plain key / value text, the asset manifest, and the engine `Game` that
# ties them together.
#
# It builds and tests on the host (`cargo test`) and for wasm32-unknown-unknown. The browser
# (canvas, renderer, real audio, gamepad polling, local storage, fetching the assets) is the
# frontend application's, through the seams this crate documents.
#
# DEPENDENCIES: the rules crate beside it, and the engine by name at its exact version (the
# frontend's build program brings it from the CodeBrix.WebPlatform.GameEngine package's crate
# bundle).
[package]
name = "brixinvaders-game"
# ...

[dependencies]
# The rules of the game (in this sample, beside this crate).
brixinvaders-rules = { path = "../brixinvaders-rules" }
# The game engine, from the CodeBrix.WebPlatform.GameEngine package's crate bundle (the build program registers it).
codebrix-gameengine = "..."
```

The crate root says what each module holds, and keeps its test-only modules
behind `cfg(test)`:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/lib.rs
#![warn(missing_docs)]
#![forbid(unsafe_code)]

pub mod assets;
pub mod audio;
pub mod credits;
pub mod game;
pub mod hud;
pub mod input;
pub mod log;
pub mod palette;
pub mod persistence;
pub mod rendering;
pub mod rumble;
pub mod screens;
pub mod session;

pub use game::BrixInvadersGame;

#[cfg(test)]
mod test_support;

#[cfg(test)]
mod full_game_tests;
```

**Watch for.**
- The game crate has no `web-sys` dependency and never names the engine's
  `browser` module; that is what lets `cargo test` run it on the host. The
  frontend names `web-sys` for its own glue.
- The game crate names the engine at the same exact version as the frontend
  does; the build program's crate bundle provides it to both.
- The crates under `frontend/crates/` each have their own `Cargo.lock`; they
  are path dependencies of the frontend, not a cargo workspace.

**See also.** "Keep a game's rules in a crate with no dependencies beside the
game crate"; "Keep the whole game in a session with no engine in it"; "Play a
whole game through the real engine in a host test" in
BLUEPRINTS-TestingGames-RulesAndBackendTests.md.

### Keep a game's rules in a crate with no dependencies beside the game crate

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules

**When you want this.** Any game with real rules - waves, scoring, a screen flow,
high scores - that you want to test with plain `cargo test` on the development
machine, replay exactly, and keep free of everything that only works in a page.
The rules crate cannot reach the canvas, the audio engine or storage even by
accident, because it has nothing to reach them with.

**The shape.** Three crates in the frontend folder. The rules crate
(`crates/brixinvaders-rules`) depends on nothing but the standard library. The
game crate (`crates/brixinvaders-game`) depends on the rules crate by path and on
the engine; it steps the rules, draws their state and plays their events. The
frontend application depends on both by path and is the only crate that touches
the browser. The rules crate's documentation states the contract with the game
crate in its first paragraph.

**Code.**

The rules crate's manifest says why the dependency table is empty:

```toml
# From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/Cargo.toml
# NO DEPENDENCIES: the standard library only. It builds for the host (where its tests run) and for
# wasm32-unknown-unknown (where the game runs): no threads, no clock, no files.
[package]
name = "brixinvaders-rules"
version = "0.1.0"
edition = "2021"
publish = false
description = "The rules of the BrixInvaders sample game: playfield, formations, enemies, bosses, bolts, power-ups, scoring, high-score tables, the screen flow and the settings rows, as deterministic browser-free Rust."
license = "Apache-2.0"

[dependencies]
```

The game crate takes it by path:

```toml
# From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/Cargo.toml
[dependencies]
# The rules of the game (in this sample, beside this crate).
brixinvaders-rules = { path = "../brixinvaders-rules" }
```

and so does the frontend application, which also uses rules types directly:

```toml
# From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/Cargo.toml
# The game (browser-free) and its rules, in this sample.
brixinvaders-game = { path = "crates/brixinvaders-game" }
brixinvaders-rules = { path = "crates/brixinvaders-rules" }
```

The crate documentation opens with the contract: one call per fixed step, state
read for drawing, events turned into sprites, sounds and particles, and the game
never changing simulation state itself:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/lib.rs
//! # brixinvaders-rules
//!
//! The rules of BrixInvaders, the sample game: a pure, deterministic rules engine with no engine,
//! browser, drawing, sound or storage types in it. The game crate calls
//! [`GameSimulation::step`] once per fixed step with a [`GameInput`], reads the public state to
//! draw, and turns [`GameSimulation::events`] into sprites, sounds and particles; it never changes
//! simulation state itself. The screens around the play ([`ScreenStateMachine`]), the high-score
//! tables ([`HighScoreTable`]) and the settings rows ([`SettingsMenu`], [`GameSettings`]) are here
//! too, as data and functions.
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/lib.rs
#![warn(missing_docs)]
#![forbid(unsafe_code)]
```

The state the game reads is exposed through getters; the fields are `pub(crate)`,
so only the rules (and the rules' own tests) can change them:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/simulation.rs
    /// Events of the most recent step.
    pub fn events(&self) -> &GameEvents {
        &self.events
    }

    /// The player's ship.
    pub fn player(&self) -> &PlayerShip {
        &self.player
    }
```

**Watch for.**
- The engine's AGENT-README allows a rules crate to use the engine's browser-free
  modules and still test with `cargo test`. This sample goes further: the rules
  crate does not depend on the engine at all, so even the engine's types (input
  maps, draw lists, timers) stay in the game crate.
- "No clock" is part of the rule. Time arrives as the `dt` of each step and the
  seed arrives in the setup; nothing in the rules reads the time of day.
- Storage is described the same way: the settings module turns values into text
  and text into values, and "reading and writing the browser's storage is the
  game's" (`src/settings.rs`).
- A frontend's `[patch]` and source replacement live in `frontend/.cargo/config.toml`,
  which cargo also finds when it runs inside `crates/brixinvaders-rules`; the
  crate's own `Cargo.lock` then lists the platform crates as `[[patch.unused]]`.
  That is harmless for a crate with no dependencies.

**See also.** "Split a game into a rules crate, a browser-free game crate and
a thin frontend"; "Advance the rules one fixed step at a time from the
engine"; "Report what happened in a step as a list of events the game turns
into sound and pictures"; "Test the rules crate natively from a test module
inside the crate" in BLUEPRINTS-TestingGames-RulesAndBackendTests.md. The AGENT-README's opening
section on the crate's two parts.

### Keep a turn-based game's rules and content in a crate with no dependencies

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules

**When you want this.** A turn-based board or card game whose rules, decks and texts you want
to test with plain `cargo test` on the development machine, replay exactly from a seed, and
keep away from everything that only works in a page. The rules crate cannot reach the canvas,
storage or the network even by accident, because it has nothing to reach them with - and the
same crate can feed a backend document (the Field Journal) because its output is plain data.

**The shape.** Three crates in the frontend folder. `crates/goddesstemplediscovery-rules`
depends on nothing but the standard library. `crates/goddesstemplediscovery-game` depends on it
by path and on the engine and the CardsAndDice crate; it is browser-free too and host-tested.
The frontend application depends on the rules crate by path as well (it builds the journal
record from it) and is the only crate that touches the browser. The rule is written twice: in
the manifest's comment and in the crate documentation.

**Code.**

```toml
# From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/Cargo.toml
# goddesstemplediscovery-rules: the rules of Goddess Temple Discovery and every card's content, as
# plain Rust with no dependency at all (the standard library only): the concepts and their names,
# the numbers, the behaviour and the data tables of the game. It knows nothing of a browser, a
# canvas, storage, PDF or rendering: it builds for the
# host (its tests) and for wasm32-unknown-unknown (the frontend) alike.
```

```toml
# Adapted from CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/Cargo.toml
[package]
name = "goddesstemplediscovery-rules"
version = "..."
edition = "2021"
publish = false
# ...

[dependencies]
```

The crate documentation states the same contract, and the crate root keeps the lints and the
test tree:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/src/lib.rs
//! It knows nothing of a browser: no canvas, no storage, no PDF, no rendering, no threads, no
//! clock and no file access. It builds for the host (where its tests run) and for
//! `wasm32-unknown-unknown` (the game's frontend) alike.
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/src/lib.rs
#![warn(missing_docs)]
#![forbid(unsafe_code)]

#[macro_use]
mod named_enum;

pub mod brains;
pub mod cards;
pub mod content;
pub mod editions;
pub mod engine;
pub mod journal;
pub mod random;
pub mod scoring;

#[cfg(test)]
mod tests;
```

Both dependents name it by path; no version is involved:

```toml
# From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/Cargo.toml
[dependencies]
goddesstemplediscovery-rules = { path = "../goddesstemplediscovery-rules" }
```

```toml
# From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/Cargo.toml
goddesstemplediscovery-rules = { path = "crates/goddesstemplediscovery-rules" }
```

**Watch for.**
- An empty `[dependencies]` table is the whole enforcement. Adding even a small utility crate
  makes the rules depend on whatever the frontend's crate set provides; this frontend builds in
  `CrateMode.PlatformCratesOnly`, where only vendored crates exist at all.
- Plain data in, plain data out: actions, events, the state and the journal record are structs
  and enums with public fields, so the game crate, the frontend and the backend contract can all
  be written against them.
- No clock: anything date-like (the journal's cover date) is a parameter, and a seed for a game
  started without one comes from `fresh_seed`, which says plainly it is not a strong source
  (see "Put every shuffle and die behind one trait so a cards-and-dice table can decide
  them").
- `cargo test` run inside the crate folder picks up the frontend's `.cargo/config.toml` from the
  parent folder, which is why the crate's own `Cargo.lock` lists the platform crates under
  `[[patch.unused]]`. The rules crate needs none of them, so its tests do not depend on the build
  program having run; the game crate's tests do (MAINTAINER-README.txt: run `generate` first,
  then `cargo test --offline` in the game crate's folder).
- The repository AGENT-README.txt says the same of any game: "A game's own rules crate that uses
  only these modules depends on nothing from the browser and is tested with `cargo test`."

**See also.** "Keep a game's rules in a crate with no dependencies beside the game crate" (a
real-time game organised the same way); "Keep the game crate browser-free with seams the
frontend fills"; "Drive a turn-based rules engine through state, legal actions, apply and
events". The AGENT-README's overview.

### Keep the game crate browser-free with seams the frontend fills

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/lib.rs

**When you want this.** Most of a game (session, pacing, input decisions, HUD
painting, card composition, settings) can be tested with `cargo test` on the
host if it never touches the browser. Only fonts, art bytes, GPU drawing and
storage need the page.

**The shape.** Three crates: the rules crate (no dependency at all), the game
crate (rules + engine + CardsAndDice table model + an XML reader, no web-sys,
no Dioxus), and the frontend (Dioxus, web-sys, the generated client). The game
crate declares a trait for each thing the page supplies - `GlyphSource` and
`TextMeasure` (fonts), `ArtSource` (SVG text), `DecoDrawer` (drawing pieces
through the texture store), `KeyValueStore` (storage) - and its tests supply
stand-ins (`BoxFont`, `Even`, `Recording`, `MemoryStore`).

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/lib.rs
//! # goddesstemplediscovery-game
//!
//! The GoddessTempleDiscovery game on the table, browser-free (host-tested), over the CodeBrix.WebPlatform game engine's draw lists
//! and the CardsAndDice crate's browser-free table model. It knows nothing of a browser: the frontend gives it the
//! fonts (as a [`text::GlyphSource`] and a [`hud::TextMeasure`]), the art (SVG text), the Deco pieces' drawing
//! ([`hud::DecoDrawer`]) and the storage ([`settings::KeyValueStore`]).
//!
//! ## The modules
//!
//! - [`session`]: the table session (`TableSession`): decks per rules deck with the rules card as card data, the
//!   areas, three dice forced to the rules engine's values, every engine event a queued table step ([`queue`]).
//! - [`driver`]: the host logic (`GoddessTempleGameHost` without the window): new game, the computer teams' pace,
//!   the human player's clicks, keys and HUD buttons, the events the panes show.
//! - [`controls`]: the human player's choices and the ticker's wire-service lines.
//! - [`composer`]: the card faces as SVG text, every letter a vector path ([`text`], [`svg`]).
//! - [`hud`]: the table's chrome painted into draw lists; [`layout`]: where everything sits.
//! - [`views`]: the newspaper pages; [`screens`]: the panes' texts, the heritage note verbatim; [`setup`]: the seats.
//! - [`settings`]: the settings and the last setup as key/value text (every key starts "GoddessTempleDiscovery.").
//! - [`cards`]: the palette and the short labels.
#![warn(missing_docs)]
#![forbid(unsafe_code)]
```

**Watch for.** `#![forbid(unsafe_code)]` and `#![warn(missing_docs)]` at the
crate root follow the sample's convention of a doc comment on every item.

**See also.** "Keep a turn-based game's rules and content in a crate with no
dependencies" (the rules crate beneath this one); "Split a game into a rules
crate, a browser-free game crate and a thin frontend" (the same three layers
in a real-time game).

### Decide once which errors panic and which never fail

**When you want this.** A rules crate has two kinds of bad input: a caller
passing an argument outside its range (a bug) and stored or typed text that is
garbage (normal life). You want a single policy, written down, so every
function behaves predictably.

**The shape.** The crate documentation states the policy: out-of-range arguments
panic, and each such function documents it under "Panics"; parsing stored text
never panics - it skips or defaults. A call that is a normal "not yet" returns a
`Result` with a small error type instead. Tests check panics with a
`catch_unwind` helper.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/lib.rs
//! ## Errors
//!
//! Arguments outside their documented range (a sector below 1, a wave outside 1..6, a ship shape
//! outside 0..2, ...) are programming errors and panic; each such function says so under
//! "Panics". Parsing stored text never panics: it skips or defaults what it cannot read.
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/simulation.rs
    /// Starts the next sector after [`StagePhase::SectorComplete`].
    ///
    /// # Errors
    ///
    /// [`SectorNotCompleteError`] when the sector is not complete (nothing changes).
    pub fn begin_next_sector(&mut self) -> Result<(), SectorNotCompleteError> {
        if self.phase != StagePhase::SectorComplete {
            return Err(SectorNotCompleteError);
        }
        self.sector += 1;
        self.begin_sector();
        Ok(())
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/tests/support.rs
/// True when `action` panics.
pub fn panics<F: FnOnce()>(action: F) -> bool {
    catch_unwind(AssertUnwindSafe(action)).is_err()
}
```

**Watch for.**
- The frontend's release profile builds with `panic = "abort"`, so a panic in
  the rules ends the game in the page; the policy only works if the game crate
  never passes unchecked values (the session clamps a start sector with
  `start_sector.max(1)` before building a `GameSetup`).
- The game crate logs a failed `begin_next_sector` instead of unwrapping it.

## The session between the engine and the rules

### Keep the whole game in a session with no engine in it

**When you want this.** You want the screen flow, the running game, the high
scores and the settings testable without an engine, a renderer or a sound
device - and the engine-facing code to be a thin translation layer.

**The shape.** `GameSession` holds the screen state machine (from the rules
crate), the running simulation, the attract demo, the settings and high-score
tables, and its storage. It is advanced one fixed step at a time with the
menu presses and held play input. Everything it wants done outside itself -
sounds, mixer levels, music moments, links, rumble - is queued as a
`SessionRequest`; game events and screen changes are queued too. The engine
`Game` takes all three queues each step.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/session/game_session.rs
/// Something the session wants done outside it.
#[derive(Clone, Debug, PartialEq)]
pub enum SessionRequest {
    /// Play a sound effect.
    Sound(SoundCue),
    /// Set the three buses.
    Levels(VolumeLevels),
    /// A musical moment.
    Music(MusicCall),
    /// Open a link in a new tab (tell the session with [`GameSession::notify_link_failed`] when
    /// it could not be opened).
    OpenLink(String),
    /// Rumble the gamepads (only queued while the rumble option is on).
    Rumble(RumbleCue),
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/session/game_session.rs
    /// Advances everything by one fixed step: `dt` seconds, the menu presses since the last
    /// step and the held play input.
    pub fn update(&mut self, dt: f64, menu: MenuInput, play: GameInput) {
        self.time += dt;
        self.update_message(dt);
        let before = self.screens.current_screen();
        self.processed = 0;
        self.screens.update(dt, menu);
        self.play_menu_sounds(before, menu);
        self.process_commands();
        let screen = self.screens.current_screen();
        if screen == GameScreen::Playing && self.game.is_some() {
            let game = self.game.as_mut().expect("checked");
            game.step(dt, play);
            let events: Vec<GameEvent> = game.events().items().to_vec();
            self.handle_game_events(&events);
            self.process_commands();
        } else if screen == GameScreen::Attract && self.attract.is_some() {
            let attract = self.attract.as_mut().expect("checked");
            let input = self.pilot.decide(attract);
            attract.step(dt, input);
            let events: Vec<GameEvent> = attract.events().items().to_vec();
            let ended = attract.is_game_over() || attract.phase() == StagePhase::SectorComplete;
            self.keep_events(&events);
            if ended {
                self.screens.notify_attract_ended();
                self.process_commands();
            }
        }
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/session/game_session.rs
    /// Takes the game events (the game turns them into particles and flashes).
    pub fn take_events(&mut self) -> Vec<GameEvent> {
        std::mem::take(&mut self.events)
    }

    /// Takes the requests for the world outside.
    pub fn take_requests(&mut self) -> Vec<SessionRequest> {
        std::mem::take(&mut self.requests)
    }

    /// The requests waiting (not taken).
    pub fn requests(&self) -> &[SessionRequest] {
        &self.requests
    }

    /// Takes the screen changes (from, to) since the last take.
    pub fn take_screen_changes(&mut self) -> Vec<(GameScreen, GameScreen)> {
        std::mem::take(&mut self.screen_changes)
    }
```

The screen machine's commands are handled in order, and a page-specific case
is answered without breaking the shared rules:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/session/game_session.rs
            // Not offered on the browser's title menu (a page cannot close itself).
            ScreenCommandKind::QuitGame => self.log.write("quit asked for - a browser page stays open"),
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/session/game_session.rs
    fn create_machine(&self) -> ScreenStateMachine {
        let mut machine =
            ScreenStateMachine::new(SETTINGS_ROW_COUNT, self.settings.difficulty(), self.settings.ship_shape(), self.settings.ship_colour());
        machine.set_quit_offered(false);
```

**Watch for.**
- Queued game events are capped (`MAX_KEPT_EVENTS`), so a caller that never
  takes them stays bounded.
- A browser page cannot close itself: the session turns the title's Quit item
  off (`set_quit_offered(false)`) and only logs a stray quit command.
- A changed default (ship, difficulty) is applied by rebuilding the screen
  machine once the title is on show, because the machine holds what it offers
  first (`rebuild_machine` in `process_commands`).
- `requests()` lets a test read the queue without taking it.

**See also.** "Drive the screens with a state machine that hands the game
commands"; "Test the session's screen flow without an engine" in
BLUEPRINTS-TestingGames-RulesAndBackendTests.md.

### Carry out the session's requests: sounds, levels, music, links, rumble

**When you want this.** The session decides what should happen; one place in
the engine-facing game does it. That one place is also where engine failures
are reported back (a refused link) and where helper logs are folded into the
session's log.

**The shape.** `carry_out` drains `take_requests()` and matches each request
to an engine call: the sound facade, the bus volumes, the music director, the
engine's `open_link`, and `engine.rumble` for each connected pad. It is called
at the end of every step and from `on_started`, `on_page_hidden` and
`on_page_shown`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/game.rs
    fn apply_levels(&self, engine: &mut Engine) {
        let levels = self.session.volume_levels();
        let audio = &mut engine.managers.audio;
        audio.set_bus_volume(&Bus::Master, levels.master as f32);
        audio.set_bus_volume(&Bus::Music, levels.music as f32);
        audio.set_bus_volume(&Bus::Effects, levels.effects as f32);
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/game.rs
    fn carry_out(&mut self, engine: &mut Engine) {
        for request in self.session.take_requests() {
            match request {
                SessionRequest::Sound(cue) => {
                    engine.managers.audio.try_play_sfx(cue.key(), cue.volume, 0.0, cue.priority);
                }
                SessionRequest::Levels(_) => self.apply_levels(engine),
                SessionRequest::Music(call) => self.music.apply(&mut engine.managers.music, call),
                SessionRequest::OpenLink(url) => {
                    if engine.open_link(&url).is_err() {
                        self.session.notify_link_failed();
                    }
                }
                SessionRequest::Rumble(cue) => {
                    let slots: Vec<usize> = engine.input.gamepads.connected().map(|p| p.slot).collect();
                    for slot in slots {
                        engine.rumble(slot, cue.low, cue.high, cue.seconds);
                        self.rumble_requests += 1;
                    }
                }
            }
        }
        for line in self.playfield.take_log().into_iter().chain(self.music.take_log()) {
            self.session.write_log(line);
        }
    }
```

**Watch for.**
- `try_play_sfx` with a priority: when voices run out the facade culls the
  lowest priority (set in the constructor).
- A link can fail twice over: `open_link` refuses anything it will not open
  (an `Err` at once), and the browser can refuse the tab later
  (`Game::on_link_refused`). Both lead to `notify_link_failed`.

### Report game moments to the page as one enum the game crate owns

**When you want this.** The browser-free game crate must tell the page what to
show without knowing about Dioxus, signals or the browser.

**The shape.** The game crate defines `UiEvent` and its driver collects them
in a plain `Vec` (`take_ui_events`). The frontend's `Game` implementation
drains them every frame: an event the frontend handles inside the engine
(the paper rustle, a sound) is handled there; the rest go to the outbox the
page pumps.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/driver.rs
/// Something the panes must show.
#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::large_enum_variant)] // A few a second at most, each read once: boxing would only add noise.
pub enum UiEvent {
    /// Open the newspaper on a card.
    ShowCard(CardView),
    /// The season line: "1912/13: ...  ·  SEASON 1 OF 12".
    SeasonChanged(String),
    /// The standings.
    TeamsChanged(Vec<TeamView>),
    /// The ticker or prompt line changed.
    Prompt(String),
    /// The Field Journal's entries so far.
    JournalChanged(Vec<JournalEntry>),
    /// The game ended with these scores.
    GameEnded(Vec<FinalScore>),
    /// A pane was asked for by a key or a header button: "journal", "settings", "gallery" or "escape".
    PaneRequested(&'static str),
    /// The paper's rustle (the newspaper opened).
    Rustle,
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/driver.rs
    fn show_card(&mut self, view: CardView, auto_close: f64) {
        self.inspector_open = true;
        self.inspector_seconds = 0.0;
        self.inspector_limit = if auto_close <= 0.0 { 0.0 } else { auto_close + 30.0 };
        self.outbox.push(UiEvent::Rustle);
        self.outbox.push(UiEvent::ShowCard(view));
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/game.rs
        self.driver.update(&mut self.cards.table, dt, false);
        for e in self.driver.take_ui_events() {
            if e == UiEvent::Rustle {
                if self.cards.table.sound_enabled && engine.managers.audio.try_play_sfx(RUSTLE, 0.5, 0.0, 0) {
                    self.rustles += 1;
                }
                continue;
            }
            self.outbox.borrow_mut().push(e);
        }
```

**Watch for.** A host test can play a whole game through the driver and assert
on the events it collected (see "Play a whole game through the game driver
and the card table in a host test" in
BLUEPRINTS-TestingGames-RulesAndBackendTests.md).

## Stepping real-time rules

### Advance the rules one fixed step at a time from the engine

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/hud.rs and src/rendering/playfield_painter.rs (their tests step a simulation with `FIXED_STEP`)

**When you want this.** Your rules must give the same game on a fast machine, a
slow machine and in a test that runs ten thousand steps in a loop. A step of fixed
length is what makes a replay, a pinned test value and "every 0.15 s means every
nine steps" possible.

**The shape.** The rules crate owns the step length as a constant. The game crate
reads that constant when it configures the engine's fixed update rate, so the
engine's accumulator calls the game's `on_fixed_update` sixty times a simulated
second; the game hands that step to its session, which steps the simulation with
the step's `delta_seconds`. The rules' `step` ignores a step that is not positive
and does nothing once the game is over.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/playfield.rs
/// The fixed simulation step, in seconds (60 steps per second).
pub const FIXED_STEP: f64 = 1.0 / 60.0;
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/simulation.rs
    /// Advances the game by `dt` seconds (call it with [`crate::playfield::FIXED_STEP`]). Does
    /// nothing after game over or for a step that is not positive.
    pub fn step(&mut self, dt: f64, input: GameInput) {
        self.events.clear();
        if self.phase == StagePhase::GameOver || dt <= 0.0 || dt.is_nan() {
            return;
        }
        self.time += dt;
        self.step_count += 1;
```

The game crate derives the engine's rate from the rules' constant rather than
writing 60 a second time:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/game.rs
    /// The engine configuration the game is made for: the 1280 x 720 playfield letterboxed, 60
    /// fixed steps a second (at most 5 a frame), the space clear colour, the start gate on the
    /// start splash's Continue button, the engine paused while the page is hidden.
    pub fn engine_configuration() -> EngineConfiguration {
        EngineConfiguration {
            render_resolution: RenderResolution::Fixed { width: RENDER_WIDTH, height: RENDER_HEIGHT },
            fixed_update_rate: (1.0 / brixinvaders_rules::playfield::FIXED_STEP).round(),
            max_fixed_update_steps: 5,
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/game.rs
    fn on_fixed_update(&mut self, engine: &mut Engine, step: FixedUpdateStep) {
        if engine.is_waiting_for_start() {
            return;
        }
        self.step(engine, step.delta_seconds);
    }
```

The session steps the simulation only while the screen is the play screen, so
pausing the game is simply not stepping it:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/session/game_session.rs
        let screen = self.screens.current_screen();
        if screen == GameScreen::Playing && self.game.is_some() {
            let game = self.game.as_mut().expect("checked");
            game.step(dt, play);
            let events: Vec<GameEvent> = game.events().items().to_vec();
            self.handle_game_events(&events);
            self.process_commands();
```

Tests use the same constant:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/tests/support.rs
/// One fixed step.
pub const DT: f64 = playfield::FIXED_STEP;
```

**Watch for.**
- The engine caps the steps it runs in one frame (`max_fixed_update_steps`) and
  discards the rest of a stall rather than replaying it (AGENT-README, the fixed
  step). The rules do not care: they only ever see whole steps.
- Keep `dt` a parameter even though it is always the same. The rules then work
  with any step a caller chooses, and the guard against a zero, negative or NaN
  step lives in one place; a test (`step_ignores_a_non_positive_step`) pins it.
- The rules keep their own simulated clock (`time()`) and step counter
  (`step_count()`). They are part of the state hash, so two runs that took a
  different number of steps never compare equal.

**See also.** "Count timers down so a whole number of steps lasts exactly that
many steps"; "Run the rules in fixed steps and see how many ran in a frame" in
BLUEPRINTS-GameHostingAndLoop.md; "Fence determinism with a state hash and
golden-seed runs" in BLUEPRINTS-TestingGames-RulesAndBackendTests.md. The
AGENT-README section "THE FIXED STEP IS ON BY DEFAULT".

### Count timers down so a whole number of steps lasts exactly that many steps

**When you want this.** A rule says "fire every 0.15 s" and the step is 1/60 s.
Subtracting 1/60 from 0.15 nine times leaves a tiny positive residue in floating
point, and the shot comes a step late.

**The shape.** One count-down helper snaps a value within an epsilon of zero to
zero and never goes negative; the ship's fire cooldown and invulnerability use it. A test checks the
outcome in steps: holding fire for 60 steps fires exactly four bolts at 0.30 s
and seven with rapid fire at 0.15 s.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/player.rs
    /// Counts a timer down, snapping values within [`Self::TIMER_EPSILON`] of zero to zero so
    /// that an interval that is a whole number of fixed steps (0.15 s = 9 steps) really lasts
    /// that many steps. Never negative.
    pub(crate) fn count_down(value: f64, dt: f64) -> f64 {
        let next = value - dt;
        if next < Self::TIMER_EPSILON {
            0.0
        } else {
            next
        }
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/tests/game_simulation_tests.rs
#[test]
fn the_rapid_fire_doubles_the_rate() {
    let mut simulation = default_simulation();
    apply(&mut simulation, PowerUpKind::RapidFire);
    let mut shots = 0;
    for _ in 0..60 {
        simulation.step(DT, fire());
        shots += simulation.events().count_of(GameEventKind::PlayerFired);
    }
    assert_eq!(shots, 7);
}
```

**Watch for.**
- Phase timers in the simulation use `(left - dt).max(0.0)` and act when the
  value is not positive; whichever form you choose, test the outcome in steps,
  not in seconds.

### Test overlap with centre-and-half-extent boxes in a fixed order

**When you want this.** Your rules need simple, exact collision tests between
rectangles and you want the result of "which target did this bolt hit first" to
be the same in every run.

**The shape.** A small `Copy` rectangle type described by its centre and half
extents, with an overlap test that does not count touching edges, and a resolver
module whose "first overlap" walks a slice in order. Every playfield object
exposes a `hit_box()`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/hit_box.rs
    /// True when the two boxes overlap with a positive area. Boxes that only touch along an edge
    /// do not intersect.
    pub fn intersects(&self, other: HitBox) -> bool {
        self.left() < other.right()
            && other.left() < self.right()
            && self.top() < other.bottom()
            && other.top() < self.bottom()
    }

    /// True when this box lies completely inside `outer` (edges may touch).
    pub fn is_inside(&self, outer: HitBox) -> bool {
        self.left() >= outer.left()
            && self.right() <= outer.right()
            && self.top() >= outer.top()
            && self.bottom() <= outer.bottom()
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/collision_resolver.rs
/// The index of the first target (in slice order) that overlaps the probe, or `None`. The
/// simulation relies on slice order so that the result is deterministic.
pub fn first_overlap(probe: HitBox, targets: &[HitBox]) -> Option<usize> {
    targets.iter().position(|target| probe.intersects(*target))
}
```

**Watch for.**
- The type is named `HitBox` because `Box` is the standard library's heap
  pointer; the crate documentation records such renames in one place.
- Collections of objects are cleaned with `retain` after a pass (for example
  `self.player_bolts.retain(|p| p.alive)` in `src/projectiles.rs`), which keeps
  the order of the survivors - a removal that swaps elements would change which
  target is "first" on the next step.
- The game engine has its own collision manager; this crate does not use it, so
  that the rules stay free of the engine.

### Report what happened in a step as a list of events the game turns into sound and pictures

**When you want this.** Things happen inside a step - an enemy dies, the player
is hit, a wave starts - and the game crate must react with a sound, a particle
burst, rumble, a HUD flash or a change of screen, without the rules knowing about
any of them.

**The shape.** The simulation owns a `GameEvents` list that it clears at the
start of every step and appends to as things happen. Each `GameEvent` is a small
`Copy` struct: a kind plus a few general fields (position, points, a
kind-specific integer, enum details) whose meaning each kind documents. A
builder (`GameEvent::new(kind).at(x, y).with_points(p)`) fills only what a kind
needs. The game reads `events()` after each step and maps each event through its
own tables.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/simulation.rs
/// Everything the simulation reports to the game (sprites, sounds, particles, HUD flashes). Each
/// variant says which [`GameEvent`] fields it fills.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GameEventKind {
    /// A wave's formation appeared. Value = wave number.
    WaveStarted,
    /// The last enemy of a wave died. Value = wave number.
    WaveCleared,
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/simulation.rs
impl GameEvent {
    /// An event of a kind with every other field at its default.
    pub fn new(kind: GameEventKind) -> Self {
        Self {
            kind,
            x: 0.0,
            y: 0.0,
            points: 0,
            value: 0,
            role: EnemyRole::Grunt,
            colour: EnemyColour::Black,
            power_up: PowerUpKind::SpreadShot,
            section: BossSectionKind::Core,
        }
    }

    /// The same event at a world position.
    pub fn at(self, x: f64, y: f64) -> Self {
        Self { x, y, ..self }
    }

    /// The same event with points.
    pub fn with_points(self, points: i64) -> Self {
        Self { points, ..self }
    }
```

The list is read-only outside the crate; adding and clearing are `pub(crate)`:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/simulation.rs
    /// True when at least one event of the kind happened.
    pub fn contains(&self, kind: GameEventKind) -> bool {
        self.items.iter().any(|item| item.kind == kind)
    }

    /// How many events of the kind happened.
    pub fn count_of(&self, kind: GameEventKind) -> usize {
        self.items.iter().filter(|item| item.kind == kind).count()
    }

    pub(crate) fn add(&mut self, item: GameEvent) {
        self.items.push(item);
    }
```

Inside the rules an event is emitted where the thing happens:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/simulation.rs
        enemy.health = 0;
        let base_points = Scoring::enemy_base_points(enemy.role, enemy.colour, sector, enemy.state != EnemyState::InFormation);
        let points = self.scoring.award(base_points);
        let (x, y) = (enemy.x, enemy.y);
        self.events.add(
            GameEvent::new(GameEventKind::EnemyDestroyed)
                .at(x, y)
                .with_points(points)
                .with_role(enemy.role)
                .with_colour(enemy.colour),
        );
```

The game session maps each event to a sound cue and a rumble cue through its own
tables, and only a few kinds go on to change the screen flow:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/session/game_session.rs
    fn handle_game_events(&mut self, events: &[GameEvent]) {
        self.keep_events(events);
        for event in events {
            if let Some(cue) = sound_table::cue_for(event) {
                self.requests.push(SessionRequest::Sound(cue));
            }
            if self.options.rumble {
                if let Some(cue) = rumble::rumble_for(event) {
                    self.requests.push(SessionRequest::Rumble(cue));
                }
            }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/session/game_session.rs
                GameEventKind::SectorCleared => {
                    self.settings.record_sector_cleared(difficulty, event.value);
                    self.save_settings();
                    self.log.write(format!("sector {} cleared on {} - score {score}", event.value, difficulty.name()));
                    self.screens.notify_sector_cleared(event.value);
                }
                GameEventKind::GameOver => {
                    let qualifies = self.high_scores.qualifies(difficulty, score);
                    self.log.write(format!(
                        "game over: {score} points in sector {sector} on {}{}",
                        difficulty.name(),
                        if qualifies { " - a new high score" } else { " - no high score" }
                    ));
                    self.screens.notify_game_over(score, qualifies);
                }
```

**Watch for.**
- The list is cleared at the start of `step`, before the early return for a
  finished game, so a frozen simulation reports nothing rather than repeating
  its last events.
- Copy the events out (`game.events().items().to_vec()`) before acting on them
  if the handler needs `&mut self` of the owner; the session does.
- Order inside a step is part of the contract: a test checks that the sector
  bonus is reported before `SectorCleared`
  (`the_sector_clear_steps_the_screen_flow_events_in_order`).
- `points` is the amount actually awarded, every multiplier applied, so the game
  can show a score popup without recomputing it.
- A readable `Display` (`BossHit(x=12.3, y=7, points=5, value=1)`) makes event
  lists usable in logs and assertion messages.

**See also.** "Drive the screens with a state machine that hands the game
commands"; "List every event kind so the game's tables can be checked against
it" in BLUEPRINTS-TestingGames-RulesAndBackendTests.md; "Keep every sound cue in one table from
game events to effects" in BLUEPRINTS-GameSoundAndMusic.md.

## Screens and game states

### Drive the screens with a state machine that hands the game commands

**When you want this.** Your game has a splash, a title menu, ship and
difficulty selection, a briefing, play, a pause overlay, game over, name entry,
high scores, settings and credits, and you want every transition, timer and
cursor rule testable without drawing a frame or playing a sound.

**The shape.** `ScreenStateMachine` in the rules crate holds the current screen,
the cursors, the choices made so far and two timers (time on this screen, idle
time). Each frame the game calls `update(dt, menu_input)`; the machine moves
between screens and appends `ScreenCommand`s for the game to act on - "the screen
changed", "start a new game", "pause", "store the high score", "adjust settings
row 3 by -1". The machine never touches the simulation; when the simulation
reports a cleared sector or a game over, the game tells the machine through
`notify_*` methods, and acts on the commands that produced. Commands are cleared
at the start of the next `update`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/screens.rs
/// The screen flow: Splash -> Title (attract mode after 15 s idle) -> ShipSelect ->
/// DifficultySelect -> SectorBriefing -> Playing (Paused overlay) -> SectorClear ->
/// SectorBriefing ... -> GameOver -> HighScoreEntry -> HighScores -> Title; Settings, HighScores
/// and Credits are reachable from the title menu.
///
/// Per frame the game calls [`Self::update`] first, then any `notify_*` method the simulation's
/// events call for, then acts on [`Self::commands`] (cleared at the start of the next update).
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/screens.rs
/// What the screen state machine asks the game to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ScreenCommandKind {
    /// The screen changed. Value = the new [`GameScreen`]'s index.
    ScreenChanged,
    /// Create a new [`crate::GameSimulation`] (difficulty, ship and start sector from the
    /// machine). Value = start sector.
    StartNewGame,
    /// Start playing a sector (the first one, or [`crate::GameSimulation::begin_next_sector`]).
    /// Value = sector.
    BeginSector,
    /// Stop stepping the simulation (the pause overlay is shown).
    PauseGame,
```

One `update` per frame, one `match` on the current screen; every move to a new
screen goes through `go`, which resets the timers and announces the change:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/screens.rs
    /// Advances the timers and applies one frame of menu input.
    pub fn update(&mut self, dt: f64, input: MenuInput) {
        self.commands.clear();
        self.screen_time += dt.max(0.0);
        self.idle_time = if input.has_any_input() { 0.0 } else { self.idle_time + dt.max(0.0) };
        let confirm = input.confirm || input.start;
        match self.current_screen {
            GameScreen::Splash => {
                if confirm || input.back || self.screen_time >= Self::SPLASH_MAX_SECONDS {
                    self.go(GameScreen::Title);
                }
            }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/screens.rs
    fn go(&mut self, screen: GameScreen) {
        self.previous_screen = self.current_screen;
        self.current_screen = screen;
        self.screen_time = 0.0;
        self.idle_time = 0.0;
        self.commands.push(ScreenCommand::with_value(ScreenCommandKind::ScreenChanged, screen.index()));
    }
```

The simulation's events come back in through `notify_*`, which ignore a call on
an unrelated screen:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/screens.rs
    /// The simulation reported `GameOver`.
    pub fn notify_game_over(&mut self, final_score: i64, qualifies_for_high_score: bool) {
        if self.current_screen != GameScreen::Playing && self.current_screen != GameScreen::Paused {
            return;
        }
        self.final_score = final_score;
        self.pending_high_score = qualifies_for_high_score;
        self.go(GameScreen::GameOver);
    }
```

In the game crate the session walks the command list with a cursor, so commands
appended while it handles earlier ones (from a `notify_*` call) are handled in
the same pass:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/session/game_session.rs
    fn process_commands(&mut self) {
        while self.processed < self.screens.commands().len() {
            let command = self.screens.commands()[self.processed].clone();
            self.processed += 1;
            self.handle(command);
        }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/session/game_session.rs
    fn handle(&mut self, command: ScreenCommand) {
        match command.kind {
            ScreenCommandKind::ScreenChanged => {
                if let Some(screen) = GameScreen::from_index(command.value) {
                    self.on_screen_changed(screen);
                }
            }
            ScreenCommandKind::StartNewGame => self.start_new_game(command.value),
```

The tests drive the machine with single-action inputs and small helpers that
reach a screen:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/tests/screen_state_machine_tests.rs
const FRAME: f64 = 1.0 / 60.0;

const CONFIRM: MenuInput = MenuInput { confirm: true, ..MenuInput::NONE };
const BACK: MenuInput = MenuInput { back: true, ..MenuInput::NONE };
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/tests/screen_state_machine_tests.rs
fn wait(machine: &mut ScreenStateMachine, seconds: f64) {
    let frames = (seconds / FRAME).ceil() as i32;
    for _ in 0..frames {
        machine.update(FRAME, MenuInput::NONE);
    }
}

fn at_playing() -> ScreenStateMachine {
    let mut machine = at_title();
    machine.update(FRAME, CONFIRM);
    machine.update(FRAME, CONFIRM);
    machine.update(FRAME, CONFIRM);
    wait(&mut machine, ScreenStateMachine::BRIEFING_MIN_SECONDS);
    machine.update(FRAME, CONFIRM);
    machine
}
```

Screens that follow a burst of play ignore confirm for a moment, so a button
still held from the game does not skip them; each delay is a named constant:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/screens.rs
    /// The briefing ignores confirm for this long (so a held button does not skip it).
    pub const BRIEFING_MIN_SECONDS: f64 = 1.0;
```

**Watch for.**
- Screens that must not hang have a ceiling too (`SPLASH_MAX_SECONDS`,
  `GAME_OVER_AUTO_SECONDS`).
- The order of commands in one update is part of the contract: a test checks
  that `SubmitHighScore` comes before the `ScreenChanged` to the tables
  (`a_high_score_submission_names_its_screen_change_after_it`).
- A `ScreenCommand` carries a kind plus a general `value`, `delta` and `text`,
  each kind documenting which it uses - the same shape as the game events.
- The machine is built from stored settings (default ship, difficulty, unlocked
  sectors, last name). A changed default therefore needs a new machine; the
  session rebuilds it once the player is back on the title.

**See also.** "Leave Quit out of the title menu in a browser page"; "Play an
attract-mode demo through the same input value"; "Hand the rules one
device-free input value per step" in BLUEPRINTS-InputAndControls.md; "Let a
settings menu model change stored values and report what changed" in
BLUEPRINTS-SavesSettingsAndAssets.md.

### Leave Quit out of the title menu in a browser page

**When you want this.** Your rules offer a Quit item for a host that can close
itself; a browser page cannot. You want the same rules to serve any host, with
the item gone in a page rather than doing nothing.

**The shape.** The title menu items exist as two arrays, with and without Quit.
The machine offers Quit by default; `set_quit_offered(false)` switches the menu
to the shorter array and moves a cursor that sat on Quit. Choosing Quit, where
offered, only emits a `QuitGame` command - "the host decides what leaving means".
The browser game's session switches it off when it builds the machine.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/screens.rs
    /// Every item but [`TitleMenuItem::Quit`], top to bottom: the menu of a host that cannot close
    /// itself (a browser page); see [`ScreenStateMachine::set_quit_offered`].
    pub const WITHOUT_QUIT: [TitleMenuItem; 4] =
        [TitleMenuItem::Play, TitleMenuItem::HighScores, TitleMenuItem::Settings, TitleMenuItem::Credits];
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/screens.rs
    /// Offers [`TitleMenuItem::Quit`] on the title menu (true, the default) or leaves it out
    /// (false: a browser page cannot close itself). Leaving it out with the cursor on Quit moves
    /// the cursor to the first item.
    pub fn set_quit_offered(&mut self, offered: bool) {
        self.quit_offered = offered;
        if !offered && self.title_cursor == TitleMenuItem::Quit {
            self.title_cursor = TitleMenuItem::Play;
        }
    }

    /// The title menu's items, top to bottom ([`TitleMenuItem::ALL`], or
    /// [`TitleMenuItem::WITHOUT_QUIT`] when Quit is not offered).
    pub fn title_items(&self) -> &'static [TitleMenuItem] {
        if self.quit_offered {
            &TitleMenuItem::ALL
        } else {
            &TitleMenuItem::WITHOUT_QUIT
        }
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/session/game_session.rs
    fn create_machine(&self) -> ScreenStateMachine {
        let mut machine =
            ScreenStateMachine::new(SETTINGS_ROW_COUNT, self.settings.difficulty(), self.settings.ship_shape(), self.settings.ship_colour());
        machine.set_quit_offered(false);
        for level in Difficulty::ALL {
            machine.set_unlocked_sector(level, self.settings.unlocked_start_sector(level));
        }
        machine.set_last_name(self.settings.last_name());
        machine
    }
```

**Watch for.**
- The cursor wraps over `title_items()`, so the painter must draw the same list;
  ask the machine for it rather than drawing `TitleMenuItem::ALL`.
- The session still handles `QuitGame` (it logs "quit asked for - a browser page
  stays open"), so the `match` over commands stays exhaustive.
- The test `a_title_without_quit_wraps_over_four_items_and_never_sends_quit`
  pins the wrap and the absence of the command.

### Play an attract-mode demo through the same input value

**When you want this.** The title screen should start a demo after the player
has been idle for a while, and you would like the same "player" for scripted
tests and an unattended run.

**The shape.** The screen machine counts idle time and, past a threshold on the
title, moves to the attract screen and emits `StartAttract`. The game builds a
second simulation for the demo and, each step, asks the `AttractPilot` - a
stateless function of the simulation's public state - for a `GameInput`, then
steps the demo with it. Any input, a time limit, or the demo's game ending sends
the machine back to the title with `StopAttract`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/screens.rs
        if self.idle_time >= Self::ATTRACT_IDLE_SECONDS {
            self.commands.push(ScreenCommand::new(ScreenCommandKind::StartAttract));
            self.go(GameScreen::Attract);
        }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/attract.rs
/// The attract-mode pilot. Deterministic and without state: it dodges any enemy bolt, missile,
/// meteor or diver predicted to reach the ship within 0.9 s; otherwise it lines up under the
/// nearest target (an enemy, an exposed boss section, the UFO) and fires.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AttractPilot;
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/attract.rs
    /// Decides the input for the next step.
    pub fn decide<R: RandomSource>(&self, simulation: &GameSimulation<R>) -> GameInput {
        let player = simulation.player();
        if !player.is_present() {
            return GameInput::NONE;
        }
```

The session steps the demo with the pilot's input, as it steps a real game with the
player's, and ends the demo when its game ends:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/session/game_session.rs
        let screen = self.screens.current_screen();
        if screen == GameScreen::Playing && self.game.is_some() {
            let game = self.game.as_mut().expect("checked");
            game.step(dt, play);
            let events: Vec<GameEvent> = game.events().items().to_vec();
            self.handle_game_events(&events);
            self.process_commands();
        } else if screen == GameScreen::Attract && self.attract.is_some() {
            let attract = self.attract.as_mut().expect("checked");
            let input = self.pilot.decide(attract);
            attract.step(dt, input);
            let events: Vec<GameEvent> = attract.events().items().to_vec();
            let ended = attract.is_game_over() || attract.phase() == StagePhase::SectorComplete;
            self.keep_events(&events);
            if ended {
                self.screens.notify_attract_ended();
                self.process_commands();
            }
        }
```

**Watch for.**
- Because the pilot reads only public state through the same accessors the
  painter uses, it cannot cheat, and it is exactly as deterministic as the
  simulation. That is why the golden-seed tests and several game crate tests use
  it as their scripted player.
- The demo's events are kept for particles but are not passed to the sound and
  screen handlers the real game uses (`keep_events` rather than
  `handle_game_events`), so a demo never ends the player's game or saves a score.
- The pilot's own tests place bolts by hand (through `pub(crate)` fields, from
  the in-crate test module) to check one decision at a time
  (`attract_pilot_tests.rs`).
- The game crate's own autopilot (`brixinvaders-game/src/session/auto_pilot.rs`)
  uses `AttractPilot` too: an unattended player for self-tests that walks the
  menus with `MenuInput` presses and plays with the pilot's `GameInput`.

## Turn-based rules and their pacing

### Drive a turn-based rules engine through state, legal actions, apply and events

**When you want this.** The presentation (a table of cards and dice, a HUD, a computer team, a
test) must never decide what is legal or change the game itself. One small surface lets every
caller ask "what may happen now", do it, and animate what it caused - and makes a game
replayable from its setup and its list of actions.

**The shape.** `GameEngine` owns the state. The presentation reads `state()`, offers
`legal_actions()` (a computer team asks `ComputerBrain`), calls `apply(action)`, animates the
`GameEvent`s in the returned `ApplyResult`, and calls `clear_events()` once they are shown. A
refused action is an `IllegalAction` with the same plain-words reason `why_illegal` gives, and
changes nothing.

**Code.**

The loop is written down where a developer looks first, in the module documentation:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/src/engine/mod.rs
//! The game itself: [`GameEngine`] deals the
//! decks, runs seasons and turns, checks and applies every action, raises events for the
//! presentation, keeps the Field Journal, and scores.
//!
//! A presentation drives it in a loop: read [`GameEngine::state`], offer the actions in
//! [`GameEngine::legal_actions`] (a computer team asks [`crate::brains::ComputerBrain`]), call
//! [`GameEngine::apply`], animate the [`GameEvent`]s it returns, and repeat until
//! [`GameState::is_game_over`]. Actions are plain data, so a setup and the list of actions applied
//! is enough to rebuild a game exactly.
```

`apply` checks first, dispatches to one applier per action, counts the action and hands back
the events it raised:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/src/engine/game_engine_apply.rs
    /// Applies one action of the current team and returns it with the events it raised, in
    /// order. An action that is not legal now is refused with the reason
    /// [`why_illegal`](Self::why_illegal) gives, and the game is unchanged.
    pub fn apply(&mut self, action: GameAction) -> Result<ApplyResult, IllegalAction> {
        if let Some(reason) = self.validate(&action) {
            return Err(IllegalAction { reason });
        }

        self.apply_events.clear();
        match &action {
            GameAction::Roll => self.apply_roll(),
            GameAction::Reroll { die_index } => self.apply_reroll(*die_index),
            GameAction::Dig {
                slot,
                dice,
                workers,
                tablet_id,
            } => self.apply_dig(*slot, *dice, *workers, tablet_id.as_deref()),
            GameAction::Recruit { slot, dice } => self.apply_recruit(*slot, *dice),
            GameAction::Study { dice } => self.apply_study(*dice),
            GameAction::Survey { slot, dice } => self.apply_survey(*slot, *dice),
            GameAction::Publish { card_ids } => self.apply_publish(card_ids),
            GameAction::Discard { card_id } => self.apply_discard(card_id),
            GameAction::EndTurn => self.apply_end_turn(),
        }

        self.state.action_count += 1;
        Ok(ApplyResult {
            action,
            events: std::mem::take(&mut self.apply_events),
        })
    }

```

The legal list is stable in order, so a test or a computer team can take "the first legal
action" and get the same thing every time:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/src/engine/game_engine_legal.rs
    /// Every action the current team may take now, in a stable order.
    ///
    /// The roll in [`GamePhase::SeasonStart`] and [`GamePhase::AwaitRoll`]; one discard per card
    /// (the Discoveries, then the Tablets) in [`GamePhase::TurnEnd`]; in [`GamePhase::Spend`]:
    /// re-rolls, every successful dig (each die choice, each Tablet or none, each Worker count),
    /// recruits, studies, surveys, every publishable subset of the hand (smallest first), and
    /// ending the turn, last. Nothing once the game is over.
    pub fn legal_actions(&self) -> Vec<GameAction> {
        let mut list = Vec::new();
        let s = &self.state;
        match s.phase {
            GamePhase::SeasonStart | GamePhase::AwaitRoll => list.push(GameAction::Roll),
            GamePhase::TurnEnd => {
                let team = s.current_team();
                list.extend(team.hand.iter().map(|c| GameAction::discard(&c.id)));
                list.extend(team.tablets.iter().map(|t| GameAction::discard(&t.id)));
            }
            GamePhase::Spend => self.add_spend_actions(&mut list, s.current_team_index()),
            GamePhase::GameOver => {}
        }

        list
    }

    /// True when `action` may be applied now.
    pub fn is_legal(&self, action: &GameAction) -> bool {
        self.validate(action).is_none()
    }

    /// Why `action` may not be applied now, in plain words, or `None` when it may.
    pub fn why_illegal(&self, action: &GameAction) -> Option<&'static str> {
        self.validate(action)
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/src/engine/apply_result.rs
use super::{GameAction, GameEvent};

/// The outcome of [`super::GameEngine::apply`].
#[derive(Debug, Clone, PartialEq)]
pub struct ApplyResult {
    /// The action applied.
    pub action: GameAction,
    /// The events the action raised, in order.
    pub events: Vec<GameEvent>,
}
```

The game crate's driver refuses an action with the engine's reason before it acts:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/driver.rs
    /// Applies an action for the current team (refused with the engine's reason in the prompt).
    pub fn act(&mut self, table: &mut CardsAndDiceTable, action: GameAction) {
        let Some(session) = self.session.as_mut() else { return };
        if let Some(reason) = session.engine().why_illegal(&action) {
            self.prompt(reason.to_string());
```

**Watch for.**
- Events are kept in two places: `apply` returns the events of that one action, and
  `GameState::events` accumulates until the presentation calls `clear_events()`. A presentation
  that never clears them grows the list for the whole game.
- `SetupError` and `IllegalAction` carry `&'static str` messages and implement `Display` and
  `std::error::Error`, so the frontend can show them as text (`map_err(|e| e.to_string())` in the
  driver) without the rules crate knowing anything about the UI.
- Programming errors (a tier outside 1 to 9, a report number below 1) panic instead; the crate
  documentation lists that error policy.

### Queue presentation steps that wait for the table and a hold time

**When you want this.** Steps must play in order, each after the table's
animation has settled and a minimum hold, without blocking the frame - and
steps that animate nothing should not cost a frame each.

**The shape.** `PresentationQueue<T>` holds named items with hold times.
`tick(seconds)` advances its clocks; `next_ready(table_busy)` hands over the
next item when the running one is done (table settled, hold passed). The owner
calls it in a bounded loop (`STEPS_PER_UPDATE`) and starts each item against
the table it owns.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/queue.rs
//! The pending presentation steps of the table, drained one at a time: a
//! step starts (it queues its table animation), then the queue waits until the table has settled and the step's hold
//! time has passed before starting the next. Nothing blocks; steps that start no animation pass at once (up to 64 in
//! one update, so a burst of bookkeeping steps never costs a frame each).
//!
//! The queue holds the steps; whoever owns it starts each one ([`PresentationQueue::next_ready`] hands the next step
//! over when the previous one is done), because starting a step needs the table, which the queue does not own.
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/queue.rs
    /// The next step to start, when the running one is done (the table settled and its hold passed): the step becomes
    /// the running one. `None` while the running step is not done, or when nothing waits.
    pub fn next_ready(&mut self, table_busy: bool) -> Option<T> {
        if let Some((_, hold)) = &self.current {
            if table_busy || self.current_seconds < *hold {
                return None;
            }
            self.current = None;
        }
        match self.steps.pop_front() {
            None => {
                if self.flush_steps > 0 {
                    self.flushes.push(Flush { seconds: self.flush_seconds, steps: self.flush_steps });
                }
                self.flush_seconds = 0.0;
                self.flush_steps = 0;
                None
            }
            Some(step) => {
                self.current = Some((step.name, step.hold));
                self.current_seconds = 0.0;
                self.flush_steps += 1;
                Some(step.item)
            }
        }
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/queue.rs
    #[test]
    fn a_step_waits_for_the_table_and_its_hold() {
        let mut q = PresentationQueue::new();
        q.enqueue("a", 1, 0.5);
        q.enqueue("b", 2, 0.0);
        assert_eq!(q.next_ready(false), Some(1));
        q.tick(0.2);
        assert_eq!(q.next_ready(false), None, "the hold has not passed");
        q.tick(0.4);
        assert_eq!(q.next_ready(true), None, "the table is still animating");
        assert_eq!(q.next_ready(false), Some(2));
        assert_eq!(q.current(), Some("b"));
    }
```

### Pace computer turns so they act only when the table is idle and no page is open

**When you want this.** Computer players must not act faster than the table
can show, nor while the player is reading an inspector page; the pace should
follow the animation speed setting.

**The shape.** Each update the driver's `pace` resets its idle timer while the
game waits to start, is over, the session is busy, or the inspector is open;
otherwise it accumulates time for a computer team and, once the pause has
passed, asks the rules crate's computer brain for an action. The pause is
divided by the animation speed and drops to 0.1 s with reduced motion. A
safety limit closes the inspector state if the page never reports it closed.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/driver.rs
    /// One update: the presentation queue (and the table itself when `drive_table`: a headless run), the events
    /// presented, the table's clicks, and the computer teams' pace.
    pub fn update(&mut self, table: &mut CardsAndDiceTable, seconds: f64, drive_table: bool) {
        let Some(session) = self.session.as_mut() else { return };
        if drive_table {
            session.update(table, seconds);
        } else {
            session.update_queue(table, seconds);
        }
        let presented = session.take_presented();
        let clicks = session.take_table_events();
        for e in presented {
            self.on_event_presented(&e);
        }
        for e in clicks {
            match e {
                TableEvent::CardClicked(card) => self.card_clicked(table, card),
                TableEvent::DieClicked(die) => self.die_clicked(table, die),
                TableEvent::InspectRequested(card) => self.inspect(table, card),
                _ => {}
            }
        }
        self.pace(table, seconds);
    }

    fn pace(&mut self, table: &mut CardsAndDiceTable, dt: f64) {
        if self.inspector_open {
            self.inspector_seconds += dt;
            if self.inspector_limit > 0.0 && self.inspector_seconds > self.inspector_limit + 1.0 {
                // The page did not report the inspector closed (no page, or it stayed open under the pointer long).
                self.inspector_open = false;
            }
        }
        let Some(session) = self.session.as_ref() else { return };
        if self.waiting_to_start || session.engine().state().is_game_over() || session.is_busy(table) || self.inspector_open {
            self.idle_seconds = 0.0;
            return;
        }
        let team = session.engine().state().current_team();
        if team.kind() != SeatKind::Computer {
            return;
        }
        self.idle_seconds += dt;
        let pause = if table.reduced_motion { 0.1 } else { COMPUTER_PAUSE_SECONDS / (table.animation_speed() as f64).max(0.25) };
        if self.idle_seconds < pause {
            return;
        }
        self.idle_seconds = 0.0;
        let temperament = team.temperament();
        if let Some(action) = ComputerBrain::choose(session.engine(), temperament, &mut self.brain_random) {
            self.act(table, action);
        }
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/driver.rs
    /// The seconds a page stays: one setting for the human teams' pages (and the season front pages), one for the
    /// computer teams'; 0 keeps it open. An unattended run always closes them, quickly.
    pub fn auto_close_for(&self, human: bool) -> f64 {
        if self.autoplay {
            AUTOPLAY_INSPECTOR_HOLD_SECONDS
        } else if human {
            self.settings.human_auto_close()
        } else {
            self.settings.computer_auto_close()
        }
    }
```

## Randomness and seeds

### Route every random draw through one seeded source the simulation owns

**When you want this.** Your game has randomness - which column fires, when the
UFO comes, which power-up drops - and you still want the same seed and the same
inputs to give the same game, step for step, in a test and in a replay. You do
not want a random-number crate in the rules crate either.

**The shape.** A `RandomSource` trait with one required method, `next_u64`, and
provided methods for every draw the rules need. The crate's own `GameRandom`
(xorshift64*, seeded through SplitMix64) implements it in a few lines. The
simulation is generic over the source with `GameRandom` as the default, owns
exactly one, and lends it to each subsystem per call as `&mut dyn RandomSource`.
Object ids come from one `IdSource` the same way, so ids also replay.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/random.rs
/// A source of pseudo-random 64-bit values, with the derived draws the rules use.
pub trait RandomSource {
    /// Returns the next raw 64-bit value.
    fn next_u64(&mut self) -> u64;

    /// Returns a value in `[0, 1)` (the top 53 bits of the next raw value).
    fn next_double(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / 9_007_199_254_740_992.0)
    }

    /// Returns a value in `[min, max)`.
    fn next_double_in(&mut self, min: f64, max: f64) -> f64 {
        min + (self.next_double() * (max - min))
    }

    /// Returns an integer in `[0, max_exclusive)`.
    ///
    /// # Panics
    ///
    /// When `max_exclusive` is not positive.
    fn next_int(&mut self, max_exclusive: i32) -> i32 {
        assert!(max_exclusive > 0, "next_int: the bound must be positive, was {max_exclusive}");
        (self.next_u64() % max_exclusive as u64) as i32
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/random.rs
/// Seed 0 would leave the generator stuck at zero; it is replaced by this constant.
const ZERO_SEED_REPLACEMENT: u64 = 0x9E37_79B9_7F4A_7C15;

/// A small, seedable xorshift64* generator, seeded through SplitMix64. It depends on nothing
/// outside this crate, so a seed gives the same sequence on every build target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameRandom {
    seed: i32,
    state: u64,
}

impl GameRandom {
    /// Creates a generator from a seed. Any seed works, 0 included.
    pub fn new(seed: i32) -> Self {
        let mixed = split_mix(u64::from(seed as u32));
        Self { seed, state: if mixed == 0 { ZERO_SEED_REPLACEMENT } else { mixed } }
    }

    /// The seed this generator was created with.
    pub fn seed(&self) -> i32 {
        self.seed
    }
}

impl RandomSource for GameRandom {
    fn next_u64(&mut self) -> u64 {
        self.state ^= self.state >> 12;
        self.state ^= self.state << 25;
        self.state ^= self.state >> 27;
        self.state.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
}
```

The simulation takes the source as a type parameter with a default, and seeds it
from the setup:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/simulation.rs
/// `R` is the random source; the default is the crate's own [`GameRandom`], seeded from the
/// setup. A simulation can be cloned (a saved copy to go back to) when its source can.
#[derive(Clone, Debug)]
pub struct GameSimulation<R: RandomSource = GameRandom> {
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/simulation.rs
impl GameSimulation<GameRandom> {
    /// Creates a new game at the setup's start sector (the wave 1 intro), with a [`GameRandom`]
    /// seeded from the setup.
    pub fn new(setup: GameSetup) -> Self {
        Self::with_random(setup, GameRandom::new(setup.seed()))
    }
}
```

Subsystems borrow the one source for the length of a call, which keeps them free
of lifetimes and of a second generator:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/enemies.rs
/// It draws from the game's one [`RandomSource`], which the caller passes in on every call.
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/power_ups.rs
    /// Picks a power-up kind by weight.
    pub(crate) fn choose_kind(random: &mut dyn RandomSource) -> PowerUpKind {
        let total: i32 = WEIGHTS.iter().sum();
        let mut roll = random.next_int(total);
        for (index, weight) in WEIGHTS.iter().enumerate() {
            if roll < *weight {
                return PowerUpKind::ALL[index];
            }
            roll -= weight;
        }
        PowerUpKind::ALL[PowerUpKind::ALL.len() - 1]
    }
```

Ids are numbered by the same simulation, so they are the same in every replay:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/ids.rs
/// Hands out ids 1, 2, 3, ... Every enemy, bolt, missile, meteor, drop, UFO and boss section of a
/// simulation takes its id from the simulation's one source, so ids are unique within a game and
/// the same in every replay of it.
```

**Watch for.**
- Determinism depends on the ORDER of draws as much as on the seed. A draw added
  in the middle of a step changes every later value; the golden-seed tests are
  what tell you.
- `chance(percent)` always makes one draw, even for 0 and 100, so the number of
  draws in a step does not depend on a tuning value.
- The crate documentation is explicit about where the promise ends: the same
  build target gives the same game, but a WebAssembly build uses Rust's own
  `sin`, `cos`, `atan2` and `pow`, which may differ from the host's in the last
  bit, so a browser run is not promised to match a host run.
- Seed 0 is handled; negative seeds work and differ from their positive twins
  (`game_random_tests.rs`).

**See also.** "Seed each game from the page, not from inside the rules"; "Put
every shuffle and die behind one trait so a cards-and-dice table can decide
them" (the same idea in a turn-based game); "Fence determinism with a state
hash and golden-seed runs" and "Swap the random source and clone the
simulation in tests" in BLUEPRINTS-TestingGames-RulesAndBackendTests.md.

### Seed each game from the page, not from inside the rules

**When you want this.** Every new game should be different, but the rules crate
has no clock, and a test must still be able to fix the seed.

**The shape.** The frontend computes one seed from the time and passes it to the
game when the engine makes it. The game session keeps a `GameRandom` of its own
built from that seed and draws each new game's seed (and the attract demo's seed
and ship) from it. The rules only ever see a `GameSetup` that carries a seed; a
test passes a constant.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/web.rs
/// A seed for the games: the time in milliseconds, folded into a positive 32-bit number.
pub fn time_seed() -> i32 {
    (js_sys::Date::now() as i64).rem_euclid(i32::MAX as i64) as i32
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/game_page.rs
    let seed = crate::web::time_seed();
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/session/game_session.rs
    fn start_new_game(&mut self, start_sector: i32) {
        let setup = GameSetup::new(
            self.screens.difficulty(),
            start_sector.max(1),
            self.seeds.next_int(i32::MAX),
            self.screens.ship_shape(),
            self.screens.ship_colour(),
        );
```

The setup validates its values; an out-of-range one is a programming error:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/simulation.rs
    /// A setup with everything given.
    ///
    /// # Panics
    ///
    /// When `start_sector` is below 1, `ship_shape` is not 0..2 or `ship_colour` is not 0..3.
    pub fn new(difficulty: Difficulty, start_sector: i32, seed: i32, ship_shape: i32, ship_colour: i32) -> Self {
```

**Watch for.**
- Logging the seed with the new game (the session writes "new game: ..., seed N")
  makes a reported game reproducible on the host with the rules' own tests.
- The session's seed generator is a `GameRandom` too, so a game crate test that
  builds the session with a constant seed gets the same sequence of games.

### Put every shuffle and die behind one trait so a cards-and-dice table can decide them

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game (the session that forces the table's dice to the engine's values)

**When you want this.** The default is a seeded generator so a game replays exactly. But a
presentation library may want to decide outcomes itself - a deck shuffled once by the table, a
die rolled and shown before the rules hear about it - and the rules must then deal and score
from those outcomes, not from their own draws.

**The shape.** The engine owns ONE `Box<dyn RulesRandom>`. Only `next_u64` and
`state_fingerprint` must be written; `next_below`, `next_f64`, `roll_die`, `order_key` and
`shuffle_order` have defaults built on `next_u64`. `ShuffledDeck` and `DieRoll` tell an
overriding source which deck or die the engine is asking about. `GameEngine::new` uses the
default `GameRandom`; `GameEngine::with_random` takes any source and still reports the seed.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/src/random.rs
pub trait RulesRandom {
    /// The next 64 random bits. Every default method draws from this.
    fn next_u64(&mut self) -> u64;

    /// A number that changes whenever the source's state changes, for
    /// [`crate::engine::GameEngine::state_hash`] (the generator's own state is part of the hash, so
    /// two games that agree on everything else but not on what comes next do not hash alike).
    fn state_fingerprint(&self) -> u64;

    /// A whole number from 0 to `max_exclusive - 1`: `next_u64() % max_exclusive`.
    ///
    /// # Panics
    ///
    /// When `max_exclusive` is 0.
    fn next_below(&mut self, max_exclusive: usize) -> usize {
        assert!(max_exclusive > 0, "max_exclusive must be positive");
        (self.next_u64() % max_exclusive as u64) as usize
    }

    /// A number in `[0, 1)`, from the top 53 bits of [`next_u64`](Self::next_u64).
    fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }

    /// One six-sided die, 1 to 6: `next_below(6) + 1`.
    fn roll_die(&mut self, roll: DieRoll) -> i32 {
        let _ = roll;
        self.next_below(6) as i32 + 1
    }

    /// The sort key of one Discovery when the Site deck is built: the cards are put in order of
    /// tier and, within a tier, of this key (one key is drawn per card, in catalog order).
    fn order_key(&mut self) -> u64 {
        self.next_u64()
    }

    /// The new order of a deck of `len` cards: a list holding each of `0..len` once, where entry
    /// `k` is the index (in the deck's present order) of the card that goes to position `k`.
    ///
    /// The default is a Fisher-Yates shuffle: for `i` from `len - 1` down
    /// to 1, swap position `i` with position `next_below(i + 1)`.
    fn shuffle_order(&mut self, len: usize, deck: ShuffledDeck) -> Vec<usize> {
        let _ = deck;
        let mut order: Vec<usize> = (0..len).collect();
        for i in (1..len).rev() {
            let j = self.next_below(i + 1);
            order.swap(i, j);
        }

        order
    }
}
```

The engine refuses a source that hands back something other than a permutation, because dealing
from it would lose or repeat cards:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/src/random.rs
/// Puts `items` into the order a [`RulesRandom::shuffle_order`] returned.
///
/// # Panics
///
/// When `order` is not a permutation of `0..items.len()`: a source that returns anything else is
/// broken, and dealing from it would lose or repeat cards.
pub(crate) fn shuffle_with<T>(
    random: &mut dyn RulesRandom,
    items: &mut Vec<T>,
    deck: ShuffledDeck,
) {
    let len = items.len();
    let order = random.shuffle_order(len, deck);
    assert_eq!(
        order.len(),
        len,
        "shuffle_order returned {} entries for a deck of {len}",
        order.len()
    );
    let mut seen = vec![false; len];
    for &i in &order {
        assert!(
            i < len && !seen[i],
            "shuffle_order did not return a permutation of 0..{len}"
        );
        seen[i] = true;
    }

    let mut slots: Vec<Option<T>> = items.drain(..).map(Some).collect();
    for i in order {
        items.push(slots[i].take().expect("each index appears once"));
    }
}
```

The two constructors:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/src/engine/game_engine.rs
impl GameEngine {
    /// Starts a game on the game's own content ([`CatalogSnapshot::from_catalog`]) when `catalog`
    /// is `None`, or on the given decks: shuffles the seat order and the decks, deals the rows,
    /// and flips the first Season card. Every shuffle and die comes from a [`GameRandom`] seeded
    /// with the setup's seed (or, with none, [`random::fresh_seed`], reported in
    /// [`GameState::seed`]).
    ///
    /// Decisions: a seat whose profile id is not in the catalog gets a plain profile of its own. An
    /// empty team name takes the profile's name; a name already taken (ignoring case) gets " 2",
    /// " 3" appended. The starting Tablets are drawn before the first Season card flips, so their
    /// journal entries come first.
    pub fn new(
        setup: GameSetup,
        catalog: Option<&dyn CardCatalog>,
    ) -> Result<GameEngine, SetupError> {
        let seed = setup.seed.unwrap_or_else(random::fresh_seed);
        Self::start(setup, seed, catalog, Box::new(GameRandom::new(seed)))
    }

    /// Starts a game whose shuffles and dice come from `random` instead of a [`GameRandom`] (for
    /// one, a deck-and-dice library that decides each outcome up front). The setup's seed (or a
    /// fresh one) is still reported in [`GameState::seed`]: the presentation uses it to choose each
    /// headline's edition.
    pub fn with_random(
        setup: GameSetup,
        catalog: Option<&dyn CardCatalog>,
        random: Box<dyn RulesRandom>,
    ) -> Result<GameEngine, SetupError> {
        let seed = setup.seed.unwrap_or_else(random::fresh_seed);
        Self::start(setup, seed, catalog, random)
    }
```

A test shows a source that decides everything up front driving the engine, and a broken one
being refused:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/src/tests/random_tests.rs
/// A source that decides every outcome up front, as a deck-and-dice library would: the decks keep
/// their order and every die shows a six.
struct Decided {
    draws: u64,
}

impl RulesRandom for Decided {
    fn next_u64(&mut self) -> u64 {
        self.draws += 1;
        self.draws
    }

    fn state_fingerprint(&self) -> u64 {
        self.draws
    }

    fn roll_die(&mut self, _roll: DieRoll) -> i32 {
        self.draws += 1;
        6
    }

    fn shuffle_order(&mut self, len: usize, _deck: ShuffledDeck) -> Vec<usize> {
        self.draws += 1;
        (0..len).collect()
    }
}

#[test]
fn a_source_that_decides_its_outcomes_up_front_drives_the_engine() {
    use super::support::fixtures;
    use crate::engine::{GameAction, GameEngine};

    let mut engine = GameEngine::with_random(
        fixtures::setup(),
        Some(&fixtures::catalog()),
        Box::new(Decided { draws: 0 }),
    )
    .unwrap();

    // The seat order is kept, and the decks are dealt in catalog order (the Site deck by tier).
    assert_eq!(
        engine
            .state()
            .teams()
            .iter()
            .map(|t| t.setup_index())
            .collect::<Vec<_>>(),
        [0, 1]
    );
    assert_eq!(
        engine.state().teams()[0].tablets()[0].id,
        fixtures::tablets()[0].id
    );
    assert!(engine
        .state()
        .site_row()
        .iter()
        .flatten()
        .all(|c| c.tier == 1 || c.tier == 2));
    engine.apply(GameAction::Roll).unwrap();
    assert_eq!(engine.state().dice(), [6, 6]);
    assert_eq!(engine.state().seed(), 7);
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/src/tests/random_tests.rs
#[test]
#[should_panic(expected = "permutation")]
fn a_source_that_returns_no_permutation_is_refused() {
    struct Broken;
    impl RulesRandom for Broken {
        fn next_u64(&mut self) -> u64 {
            1
        }

        fn state_fingerprint(&self) -> u64 {
            0
        }

        fn shuffle_order(&mut self, len: usize, _deck: ShuffledDeck) -> Vec<usize> {
            vec![0; len]
        }
    }

    let _ = crate::engine::GameEngine::with_random(
        super::support::fixtures::setup(),
        Some(&super::support::fixtures::catalog()),
        Box::new(Broken),
    );
}
```

**Watch for.**
- `state_fingerprint` is part of the state hash, so two games that agree on everything but what
  comes next do not hash alike. A source you write must change its fingerprint when it draws.
- The seed is still reported (`GameState::seed`) when a custom source is used: the presentation
  uses it for things the source does not decide (here, which newspaper edition prints).

**See also.** "Give the computer players their own random source"; "Pick one of several text
variants from the seed without touching the random source"; "Route every random draw through one
seeded source the simulation owns" (the same idea in a real-time game).

### Give the computer players their own random source

**When you want this.** Computer players add a little jitter so games differ. If that jitter
came from the engine's generator, every decision a computer made would shift the deck order for
everyone after it, and a human's game would replay differently depending on how long a
computer "thought".

**The shape.** `ComputerBrain::choose` takes the engine (read-only), a temperament and a
`&mut dyn RulesRandom` that the CALLER owns. The game crate's driver keeps a
`SubtractiveRandom` seeded from the game's seed beside the engine.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/src/brains/computer_brain.rs
pub struct ComputerBrain;

impl ComputerBrain {
    /// The largest random jitter added to a candidate's score so games differ.
    pub const JITTER: f64 = 0.25;

    /// Chooses the current team's next action with the given temperament, or `None` when the game
    /// is over and nothing is legal.
    ///
    /// Rolls when the dice wait; at the hand limit discards the card it values least (keep value
    /// plus up to 0.1 of jitter); in the Spend phase scores every legal action except ending the
    /// turn (points now plus the temperament's weights, minus what it spends, plus up to
    /// [`JITTER`](Self::JITTER)), takes the best, and ends the turn when no candidate scores above
    /// zero.
    pub fn choose(
        engine: &GameEngine,
        temperament: Temperament,
        random: &mut dyn RulesRandom,
    ) -> Option<GameAction> {
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/driver.rs
    /// Sets a new game on the table (its areas and dice); the deal waits for [`start_game`](Self::start_game), which
    /// the page calls once the cards' textures are ready (a headless run calls it at once).
    pub fn new_game(&mut self, setup: GameSetup, table: &mut CardsAndDiceTable, width: f32) -> Result<(), String> {
        let engine = GameEngine::new(setup, None).map_err(|e| e.to_string())?;
        self.controls.reset();
        self.inspector_open = false;
        self.game_end_handled = false;
        self.idle_seconds = 0.0;
        self.actions.clear();
        self.brain_random = SubtractiveRandom::new(engine.state().seed());
        self.session = Some(TableSession::new(engine, table, None, width)?);
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/driver.rs
        let temperament = team.temperament();
        if let Some(action) = ComputerBrain::choose(session.engine(), temperament, &mut self.brain_random) {
            self.act(table, action);
        }
```

**Watch for.**
- The brain only ever returns an action from `legal_actions()`; it never mutates the engine. The
  test harness's `play_out` still asserts `why_illegal(&action) == None` for every choice.
- Seeding the brain's generator from the game's seed keeps a whole computer-only game
  reproducible; the golden-game tests rely on it.

### Pick one of several text variants from the seed without touching the random source

**When you want this.** A card has several written editions, and a game should show the same
one every time it is shown (and in the printed journal), while different games usually differ.
Drawing from the engine's generator would change the deal; this needs no draw at all.

**The shape.** A pure function of `(seed, id)`: a stable 32-bit FNV-1a hash of the id with the
seed mixed in, modulo the number of editions.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/src/editions.rs
//! Which edition of a headline a game prints, and the few text helpers it rests on. They live here, beside the
//! headline tables, because they are pure and because both the frontend (the inspector, the
//! season banner, the journal pane) and the Field Journal record need the same answer.
//!
//! Every Discovery and every Season is written up in several editions ([`crate::content`]). A
//! game prints one of them, chosen from the game's seed and the card's id by a stable hash
//! (32-bit FNV-1a of the id's UTF-8 bytes, the seed mixed in byte by byte, then `hash ^= hash >>
//! 15` and one more multiply by the FNV prime), so one game always shows the same edition of a
//! card and different games usually differ.
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/src/editions.rs
/// The stable hash of an id within a game.
pub fn hash(seed: i32, id: &str) -> u32 {
    let mut hash = FNV_OFFSET;
    for b in id.as_bytes() {
        hash = (hash ^ u32::from(*b)).wrapping_mul(FNV_PRIME);
    }

    // Mix the seed in byte by byte, then once more through the prime so neighbouring seeds spread apart.
    let s = seed as u32;
    for i in 0..4 {
        hash = (hash ^ ((s >> (8 * i)) & 0xFF)).wrapping_mul(FNV_PRIME);
    }

    hash ^= hash >> 15;
    hash.wrapping_mul(FNV_PRIME)
}

/// The edition a game prints for an id (a discovery id or a season year): 0 to the id's
/// [`content::headline_variant_count`] less one.
pub fn edition(seed: i32, id: &str) -> usize {
    let count = content::headline_variant_count(id).max(1) as u32;
    (hash(seed, id) % count) as usize
}
```

**Watch for.**
- Hash the id's UTF-8 BYTES, not `str::hash`: the standard hasher is randomly keyed per process
  and would choose a different edition on every page load.
- Because it is pure, the frontend's inspector, the journal pane and the journal record all get
  the same answer without sharing state.

## Rules and content as data

### Keep the tuning numbers in one static table per difficulty

**When you want this.** Your game has difficulty levels that differ in a dozen
numbers - lives, fire intervals, caps, speeds, drop chances, score multiplier -
and you want them in one place a designer can read as a table and a test can pin.

**The shape.** A `Difficulty` enum with `ALL`, an index, a stored name and a
wrapping step for menus. A `Copy` struct of every tuning number, with units in
its documentation. A `difficulty_table` module of `static` instances, one per
level, and a `for_level` function that returns a reference. The simulation copies
its level's struct once, when it is made.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/difficulty.rs
/// The tuning numbers for one difficulty level (see [`difficulty_table`]). Intervals are in
/// seconds, speeds in world units per second. These are the first-loop values; the
/// [`sector_rules`](crate::sector_rules) scales tighten them on every loop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DifficultySettings {
    /// The level these settings belong to.
    pub level: Difficulty,
    /// Lives at the start of a game.
    pub lives: i32,
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/difficulty.rs
/// The difficulty table: one [`DifficultySettings`] per [`Difficulty`].
pub mod difficulty_table {
    use super::{Difficulty, DifficultySettings};

    static CADET: DifficultySettings = DifficultySettings {
        level: Difficulty::Cadet,
        lives: 5,
        starting_bombs: 2,
        column_fire_interval: 1.4,
        shooter_interval: 4.0,
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/difficulty.rs
    /// The settings of a level.
    pub fn for_level(level: Difficulty) -> &'static DifficultySettings {
        match level {
            Difficulty::Cadet => &CADET,
            Difficulty::Pilot => &PILOT,
            Difficulty::Ace => &ACE,
            Difficulty::Legend => &LEGEND,
        }
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/difficulty.rs
    /// The next level in the given direction, wrapping (Legend + 1 = Cadet, Cadet - 1 = Legend).
    pub fn wrapped(self, delta: i32) -> Difficulty {
        Self::ALL[(self as i32 + delta).rem_euclid(4) as usize]
    }
```

**Watch for.**
- Text the HUD shows from a table value is a rule too (`multiplier_text` turns
  150 into "x1.5"), so the painter never formats it.
- A `match` in `for_level` rather than an array index keeps a new level from
  compiling until it has a table entry.
- Per-loop scaling (every interval times 0.85 per loop, speeds +10%) is applied
  on top of the table by functions in `sector_rules`, so the table stays the
  first-loop design values.
- Arrays indexed by `Difficulty::index()` (`unlocked_sector: [i32; 4]`,
  `tables: [Vec<HighScoreEntry>; 4]`) keep per-level state without a map.

### Describe each level as data: cumulative feature flags and letter-coded wave rows

**When you want this.** Your levels introduce one behaviour each and keep the
earlier ones, the level list repeats with tighter numbers after the last design,
and wave layouts should be editable at a glance.

**The shape.** `SectorFeatures` is a small hand-written flag set over a `u32`
(`|`, `&`, `contains`, and a `Debug` that prints flag names) - no bitflags crate.
`sector_rules` maps a sector number to its design and loop, gives the flags each
design introduces and folds them together. `wave_script` keeps every wave as a
string of row letters (`G` grunt, `S` shooter, ...) in a constant table and
turns one into a `WaveLayout`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/sectors.rs
/// The behaviours active in a sector, as a set of flags. Each sector design adds its own and
/// keeps the earlier ones.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct SectorFeatures(u32);

impl SectorFeatures {
    /// Nothing.
    pub const NONE: SectorFeatures = SectorFeatures(0);
    /// The bonus UFO crosses the top of the playfield (design 1 onwards).
    pub const UFO: SectorFeatures = SectorFeatures(1);
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/sectors.rs
    /// Every feature active in a sector (cumulative over the designs up to its own).
    ///
    /// # Panics
    ///
    /// When `sector` is below 1.
    pub fn features_of(sector: i32) -> SectorFeatures {
        let design = design_of(sector);
        let mut features = SectorFeatures::NONE;
        for d in 1..=design {
            features |= introduced_by(d);
        }
        features
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/sectors.rs
    const CODES: [[&str; 6]; 5] = [
        ["SGGG", "SSGG", "SGGGG", "SSGGG", "SGSGG", "SSSGG"],
        ["SDGG", "SDDGG", "DSGGG", "SDSGG", "DSDGG", "SDDSG"],
        ["HSGG", "SHHGG", "HSDGG", "SHDHG", "HHSDG", "SHHDG"],
        ["MSGG", "SMHGG", "MSDGG", "MHSDG", "SMDHG", "MMSHG"],
        ["MSHD", "MSHDG", "SMDHG", "MHSDD", "MSHHD", "MMSHD"],
    ];

    const COLUMNS_PER_WAVE: [i32; 6] = [8, 9, 10, 11, 11, 11];
```

The simulation asks the flags before it runs a behaviour:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/simulation.rs
        if self.phase != StagePhase::WaveActive || !self.features().contains(SectorFeatures::UFO) {
            return;
        }
```

**Watch for.**
- A hand-written `Debug` that names the set flags (`SectorFeatures(UFO | DIVERS)`)
  makes assertion failures readable.
- Display text that belongs to a level - names, briefings, the loop suffix in
  Roman numerals ("Raider Lanes II") - lives with the level data, so screens
  only print it.
- The test helper `layout(code, columns, sector)` builds a layout from a letter
  code, so a test describes its formation in the same notation as the table
  (`src/tests/support.rs`).

### Build the content tables once and hand out static slices

**When you want this.** Hundreds of cards and texts written as Rust data, read from many places
(the engine, the inspector, the journal), and you want them built once, lazily, with no global
mutable state.

**The shape.** Each deck or table lives in its own file and returns a `Vec`; `content/mod.rs`
assembles them in one `OnceLock` and exposes `&'static [T]` accessors.

**Code.**

The module's one doorway builds every table the first time any of them is
read and keeps them for the life of the program:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/src/content/mod.rs
fn data() -> &'static CatalogData {
    static DATA: OnceLock<CatalogData> = OnceLock::new();
    DATA.get_or_init(|| {
        let mut discoveries = discoveries::discovery_cards();
        discoveries.extend(discoveries2::more_discovery_cards());
        let mut headline_table: HashMap<String, HeadlinePair> = headlines::first_pass_headlines()
            .into_iter()
            .map(|(id, pair)| (s(id), pair))
            .collect();
        let mut headline_variants = HashMap::new();
        let mut bylines = vec![s("From our correspondent with the expedition")];
        headline_variants::add_first_pass_headline_variants(&mut headline_variants, &mut bylines);
        headlines2::add_second_pass_headlines(&mut headline_table, &mut headline_variants);
        CatalogData {
            discoveries,
            tablets: tablets::tablet_cards(),
            specialists: specialists::specialist_cards(),
            seasons: seasons::season_cards(),
            favors: favors::favor_cards(),
            teams: teams::team_profiles(),
            people: people::person_cards(),
            periods: periods::period_infos(),
            glossary: glossary::glossary_entries(),
            quotations: quotations::quotation_list(),
            headline_table,
            headline_variants,
            bylines,
        }
    })
}

/// The Site deck: one card per real discovery, from both content passes.
pub fn discoveries() -> &'static [DiscoveryCard] {
    &data().discoveries
}
```

**Watch for.**
- `OnceLock` is in the standard library, so the dependency-free rule holds, and it works on
  `wasm32-unknown-unknown` as on the host.
- Text helpers whose result must not vary are written out rather than left to the standard
  library: `upper_invariant` capitals one character for one, so a letter whose capital is two
  letters (such as "ß") is kept as it is.

**See also.** "Keep a turn-based game's rules and content in a crate with no dependencies"
(the crate these tables live in).

### Give enums stable names with one small macro

**When you want this.** Enum value names appear outside Rust: in the state hash, in test
fixtures, in a JSON record a backend reads by name. You want `ALL`, a name that never depends on
`Debug` formatting, and a position, without a derive crate.

**The shape.** A `macro_rules!` in its own module, imported with `#[macro_use]` at the crate
root; each enum is declared inside `named_enum! { ... }`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/src/named_enum.rs
//! The one macro the crate uses: a plain enum with stable value names.

/// Declares an enum whose values carry stable names: `ALL` lists the values in declaration
/// order, `name` gives a value's name exactly as declared (it appears in the state hash, the
/// journal and the fixtures), `index` gives its position in that order, and `Display` writes the
/// name.
macro_rules! named_enum {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident {
            $(
                $(#[$vmeta:meta])*
                $variant:ident,
            )+
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        $vis enum $name {
            $(
                $(#[$vmeta])*
                $variant,
            )+
        }

        impl $name {
            /// Every value, in declaration order.
            pub const ALL: &'static [$name] = &[$($name::$variant,)+];

            /// The value's name, as declared.
            pub fn name(self) -> &'static str {
                match self {
                    $($name::$variant => stringify!($variant),)+
                }
            }

            /// The value's position in declaration order, from 0.
            pub fn index(self) -> usize {
                self as usize
            }
        }

        impl ::core::fmt::Display for $name {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                f.write_str(self.name())
            }
        }
    };
}
```

The frontend maps such names onto the generated contract enums by name (the generated enums
have `ALL` and `as_str`):

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/journal.rs
fn entry_kind(name: &str) -> FieldJournalEntryKind {
    FieldJournalEntryKind::ALL.iter().copied().find(|k| k.as_str() == name).unwrap_or(FieldJournalEntryKind::Note)
}

fn season_effect(name: &str) -> FieldJournalSeasonEffect {
    FieldJournalSeasonEffect::ALL.iter().copied().find(|k| k.as_str() == name).unwrap_or(FieldJournalSeasonEffect::None)
}
```

**Watch for.**
- The mapping falls back to a harmless value (`Note`, `None`) for a name the contract does not
  know; the backend's validator would refuse an undefined value anyway.
- `index()` is the declaration order; reordering variants changes every hash that uses it.
