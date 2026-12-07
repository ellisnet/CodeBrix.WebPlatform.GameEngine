# CodeBrix.WebPlatform.GameEngine Blueprints: Testing rules crates, game crates and backends

These recipes test everything that does not need a browser. A game's rules
live in a crate with no web dependency, tested natively from a module inside
the crate with a harness that sets exact positions, its decks supplied through
a trait so tests never depend on the content, and every event kind listed so
the game's tables can be checked against it. Determinism is fenced with a
state hash and golden-seed runs, a replay test and a swappable random source.
The game crate is tested on the host too: the session's screen flow without an
engine, input bindings with simulated keys and pads, music moments against a
recording sound output, painters through the draw lists they produce, and
whole games played through the real engine or the game driver and the card
table. On the backend, test projects share one set of packages and a few
conventions - failure messages that name the item, an expensive result built
once per class, a clock moved by hand - and file sources are tested as a
library, against the game crate's manifest, and over HTTP from a real backend
on a free port, down to ranges, ETags, 304 and 416. The last section reads
real request records from JSON fixtures and throws hostile input at a
validator.

Reach for this file when you are setting up the tests of a new game or
backend, when a rule change must not change a pinned game by accident, or when
you want to prove the files the frontend asks for are the files the backend
serves. Tests that need the page itself are in the companion file.

This file is one of the CodeBrix.WebPlatform.GameEngine blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Test the rules crate natively from a test module inside the crate](#test-the-rules-crate-natively-from-a-test-module-inside-the-crate)
- [Keep the native tests inside the crate with a harness that sets exact positions](#keep-the-native-tests-inside-the-crate-with-a-harness-that-sets-exact-positions)
- [Supply the decks through a catalog trait so tests never depend on the content](#supply-the-decks-through-a-catalog-trait-so-tests-never-depend-on-the-content)
- [List every event kind so the game's tables can be checked against it](#list-every-event-kind-so-the-games-tables-can-be-checked-against-it)
- [Fence determinism with a state hash and golden-seed runs](#fence-determinism-with-a-state-hash-and-golden-seed-runs)
- [Pin whole games with golden seeds, a state hash and a replay test](#pin-whole-games-with-golden-seeds-a-state-hash-and-a-replay-test)
- [Swap the random source and clone the simulation in tests](#swap-the-random-source-and-clone-the-simulation-in-tests)
- [Test the session's screen flow without an engine](#test-the-sessions-screen-flow-without-an-engine)
- [Test input bindings with simulated keys and a simulated pad, on the host](#test-input-bindings-with-simulated-keys-and-a-simulated-pad-on-the-host)
- [Test music moments against a recording sound output](#test-music-moments-against-a-recording-sound-output)
- [Test painters by reading their draw lists back](#test-painters-by-reading-their-draw-lists-back)
- [Play a whole game through the real engine in a host test](#play-a-whole-game-through-the-real-engine-in-a-host-test)
- [Play a whole game through the game driver and the card table in a host test](#play-a-whole-game-through-the-game-driver-and-the-card-table-in-a-host-test)
- [Test the manifest against the backend's asset folder from cargo test](#test-the-manifest-against-the-backends-asset-folder-from-cargo-test)
- [Give every backend test project the same set of test packages](#give-every-backend-test-project-the-same-set-of-test-packages)
- [Lay out backend test projects with xUnit v3 and SilverAssertions](#lay-out-backend-test-projects-with-xunit-v3-and-silverassertions)
- [Give a failure message the item it failed on](#give-a-failure-message-the-item-it-failed-on)
- [Build an expensive result once for a whole class with a static Lazy](#build-an-expensive-result-once-for-a-whole-class-with-a-static-lazy)
- [Test a stateful service by handing it a clock you move by hand](#test-a-stateful-service-by-handing-it-a-clock-you-move-by-hand)
- [Hold a file source to the game crate's manifest in a .NET test](#hold-a-file-source-to-the-game-crates-manifest-in-a-net-test)
- [Test a file source the way the platform will use it](#test-a-file-source-the-way-the-platform-will-use-it)
- [Test a file source as a library: refusals, cancellation, concurrency, declarability](#test-a-file-source-as-a-library-refusals-cancellation-concurrency-declarability)
- [Test that every file the frontend asks for is served](#test-that-every-file-the-frontend-asks-for-is-served)
- [Test a file source's content types, ETags, seeking and refusals](#test-a-file-sources-content-types-etags-seeking-and-refusals)
- [Start the real backend on a free port in a test and check what it sends](#start-the-real-backend-on-a-free-port-in-a-test-and-check-what-it-sends)
- [Test a file source over HTTP: whole files, ranges, 304 and 416](#test-a-file-source-over-http-whole-files-ranges-304-and-416)
- [Read real records from JSON fixtures the way the backend reads a request body](#read-real-records-from-json-fixtures-the-way-the-backend-reads-a-request-body)
- [Test a validator with hostile input and assert the exact field paths](#test-a-validator-with-hostile-input-and-assert-the-exact-field-paths)

## Related blueprints

- [BLUEPRINTS-TestingGames-InPageSelfTests.md](BLUEPRINTS-TestingGames-InPageSelfTests.md) - the tests that run in the page: self-tests, an outside driver, pixels and GPU read-backs
- [BLUEPRINTS-GameRulesCratesAndState.md](BLUEPRINTS-GameRulesCratesAndState.md) - the rules crate and game crate split these tests rely on, and the seeded random source
- [BLUEPRINTS-BackendGeneratedDocuments.md](BLUEPRINTS-BackendGeneratedDocuments.md) - the document the validator guards, and the tests of the PDF itself
- [BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md) - the file sources and the solution layout the backend tests cover
- [BLUEPRINTS-CardsAndDice.md](BLUEPRINTS-CardsAndDice.md) - the card table the driver tests play through
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - the testing approaches no sample shows yet

---

## Native tests of rules crates

### Test the rules crate natively from a test module inside the crate

**When you want this.** You want hundreds of rule tests that run in seconds with
`cargo test` on the development machine, can reach state the public API keeps
read-only, and share helpers.

**The shape.** `lib.rs` ends with `#[cfg(test)] mod tests;`. The `src/tests/`
folder holds one file per area and a `support.rs` of shared helpers. Being
inside the crate, the tests can read and set `pub(crate)` fields (to put a bolt
exactly over the ship, or make the player safe), and the simulation offers a
few `#[cfg(test)]` hooks that do not exist in a release build.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/lib.rs
#[cfg(test)]
mod tests;
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/simulation.rs
    #[cfg(test)]
    pub(crate) fn force_wave_cleared(&mut self) {
        if let Some(formation) = &mut self.formation {
            for enemy in &mut formation.enemies {
                enemy.health = 0;
            }
        }
    }
```

Helpers step a simulation until something holds, with a step limit so a broken
rule fails instead of hanging:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/tests/support.rs
/// Steps with `input` until `condition` holds (checked before each step); returns the steps taken.
///
/// # Panics
///
/// When the condition is not reached within `max_steps`.
pub fn step_until_with<F>(simulation: &mut GameSimulation, mut condition: F, input: GameInput, max_steps: usize) -> usize
where
    F: FnMut(&mut GameSimulation) -> bool,
{
    for i in 0..max_steps {
        if condition(simulation) {
            return i;
        }
        simulation.step(DT, input);
    }
    panic!("condition not reached within {max_steps} steps");
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/tests/support.rs
/// Nine lives and a very long invulnerability.
pub fn make_safe(simulation: &mut GameSimulation) {
    simulation.player.lives = 9;
    simulation.player.invulnerable_time = 1000.0;
}

/// Steps until the wave is active.
pub fn advance_to_wave_active(simulation: &mut GameSimulation) {
    step_until(simulation, |s| s.phase() == StagePhase::WaveActive);
}

/// Clears every wave (by force) until the boss fight starts.
pub fn clear_waves_until_boss(simulation: &mut GameSimulation) {
    make_safe(simulation);
    step_until(simulation, |s| {
        if s.phase() == StagePhase::WaveActive || s.phase() == StagePhase::WaveIntro {
            s.force_wave_cleared();
        }
        s.phase() == StagePhase::BossFight
    });
}
```

A test sets up a situation directly through crate-visible fields:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/tests/attract_pilot_tests.rs
#[test]
fn decide_dodges_a_bolt_falling_onto_the_ship() {
    let mut simulation = default_simulation();
    let id = simulation.next_id();
    let (x, y) = (simulation.player().x(), simulation.player().y());
    simulation.projectiles.add_enemy_bolt(id, x + 10.0, y - 150.0, 0.0, 300.0);
    assert_eq!(AttractPilot::new().decide(&simulation).move_axis(), -1.0);
}
```

**Watch for.**
- Run `cargo test` in `frontend/crates/brixinvaders-rules` (or the game crate's
  folder); the crate builds for the host there. The frontend application itself
  is built for wasm32 by the build program.
- An in-crate test module trades the guarantee of testing only the public API
  for reach. Here the public API is read-only by design, so the trade is what
  makes situation tests possible; anything a test sets is `pub(crate)`, never
  `pub`.
- `src/tests/mod.rs` lists one test file per module or concept of the rules,
  and each file opens with a doc comment naming the area it covers.
- Keep the test-only hooks behind `#[cfg(test)]` (`next_id`,
  `force_wave_cleared`), so the shipped crate offers no way to change the state
  from outside the rules.

**See also.** "Keep the native tests inside the crate with a harness that sets
exact positions" (GoddessTempleDiscovery); "Fence determinism with a state hash
and golden-seed runs".

### Keep the native tests inside the crate with a harness that sets exact positions

**When you want this.** Rule tests need to reach state no public API should expose (put this
card in slot 2, make the dice a 3 and a 5) without making that state public.

**The shape.** `#[cfg(test)] mod tests;` at the crate root, one test module per area, and a
`support` module with `fixtures` (made-up catalogs, builders) and `harness` (position setters
and loops) that use `pub(crate)` access. Run with `cargo test` in the crate folder.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/src/tests/mod.rs
//! The rules tests: every rule's cases with their expected values, and the content checks of
//! the catalog.

mod support;

mod catalog_tests;
mod computer_brain_tests;
mod depth_tiers_tests;
mod editions_tests;
mod final_scoring_tests;
mod game_engine_determinism_tests;
mod game_engine_dig_tests;
mod game_engine_favor_tests;
mod game_engine_hand_limit_tests;
mod game_engine_phase_tests;
mod game_engine_publish_tests;
mod game_engine_recruit_study_survey_tests;
mod game_engine_season_tests;
mod game_engine_setup_tests;
mod game_rules_tests;
mod journal_writer_tests;
mod random_tests;
mod report_scoring_tests;
mod site_deck_builder_tests;
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/src/tests/support/mod.rs
//! Small catalogs of made-up cards and a harness that puts an engine into the exact position a
//! test needs (through the crate's internals).

pub(crate) mod fixtures;
pub(crate) mod harness;
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/src/tests/support/harness.rs
//! Puts an engine into the exact position a test needs (through the crate's internals).

use super::fixtures;
use crate::brains::ComputerBrain;
use crate::cards::{DiscoveryCard, SpecialistRole};
use crate::engine::{GameAction, GameEngine, GameEvent, GamePhase};
use crate::random::RulesRandom;

/// Rolls, then sets the two kept dice to the given values.
pub(crate) fn roll(engine: &mut GameEngine, a: i32, b: i32) {
    engine.apply(GameAction::Roll).expect("the roll is legal");
    let s = &mut engine.state;
    let (ia, ib) = (s.chosen[0], s.chosen[1]);
    s.dice[ia] = a;
    s.dice[ib] = b;
}

pub(crate) fn put_site(engine: &mut GameEngine, slot: usize, card: DiscoveryCard) {
    engine.state.site_row[slot] = Some(card);
}

pub(crate) fn give(engine: &mut GameEngine, role: SpecialistRole) {
    engine
        .state
        .current_team_mut()
        .specialists
        .push(fixtures::specialist(role, 3));
}

pub(crate) fn give_discovery(engine: &mut GameEngine, card: DiscoveryCard) {
    engine.state.current_team_mut().hand.push(card);
}

/// Applies an action that must be legal.
pub(crate) fn act(engine: &mut GameEngine, action: GameAction) -> Vec<GameEvent> {
    match engine.apply(action.clone()) {
        Ok(result) => result.events,
        Err(e) => panic!("{action:?} should be legal: {e}"),
    }
}

/// Rolls (if needed) and ends the turn, discarding the first cards at the hand limit.
pub(crate) fn pass_turn(engine: &mut GameEngine) {
    let phase = engine.state().phase();
    if phase == GamePhase::SeasonStart || phase == GamePhase::AwaitRoll {
        act(engine, GameAction::Roll);
    }

    act(engine, GameAction::EndTurn);
    while engine.state().phase() == GamePhase::TurnEnd {
        let first = engine.legal_actions()[0].clone();
        act(engine, first);
    }
}

/// Passes turns until the season index changes or the game ends.
pub(crate) fn pass_season(engine: &mut GameEngine) {
    let season = engine.state().season_index();
    while !engine.state().is_game_over() && engine.state().season_index() == season {
        pass_turn(engine);
    }
}

/// Plays the game out with the computer brain, checking every choice is legal; returns the
/// action count.
pub(crate) fn play_out(
    engine: &mut GameEngine,
    random: &mut dyn RulesRandom,
    max_actions: usize,
) -> usize {
    let mut count = 0;
    while !engine.state().is_game_over() && count < max_actions {
        let action = ComputerBrain::choose_for_current_team(engine, random)
            .expect("an action while the game runs");
        assert_eq!(engine.why_illegal(&action), None);
        act(engine, action);
        engine.clear_events();
        count += 1;
    }

    count
}
```

**Watch for.**
- The harness changes state through the crate's internals (`engine.state.site_row[slot] = ...`),
  which is why the tests live inside the crate and not in `tests/`.
- `act` panics with the action and the engine's reason when an action is refused, so a failing
  test says why.

**See also.** "Supply the decks through a catalog trait so tests never depend on the content";
"Test the rules crate natively from a test module inside the crate" (BrixInvaders).

### Supply the decks through a catalog trait so tests never depend on the content

**When you want this.** The game's real content is large and will be edited. Rule tests that
dealt from it would break whenever a card text or a deck size changed, and could not set up the
rare case they want to test.

**The shape.** `GameEngine::new(setup, catalog)` takes `Option<&dyn CardCatalog>`: `None` means
the game's own content (`CatalogSnapshot::from_catalog()`), `Some` means the decks given. The
tests' `fixtures` module builds small catalogs of made-up cards with exactly the season effects
and Favors a test needs.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/src/engine/card_catalog.rs
use crate::cards::{DiscoveryCard, FavorCard, SeasonCard, SpecialistCard, TabletCard, TeamProfile};

/// The decks a game is dealt from. [`super::CatalogSnapshot::from_catalog`]
/// reads the game's own content; a test or a variant of the game may supply its own decks.
pub trait CardCatalog {
    /// The Site deck's cards.
    fn discoveries(&self) -> &[DiscoveryCard];

    /// The Tablet deck's cards.
    fn tablets(&self) -> &[TabletCard];

    /// The Expedition deck's cards (copies included).
    fn specialists(&self) -> &[SpecialistCard];

    /// The seasons, in play order.
    fn seasons(&self) -> &[SeasonCard];

    /// The Favor deck's cards.
    fn favors(&self) -> &[FavorCard];

    /// The team profiles seats may choose.
    fn teams(&self) -> &[TeamProfile];

    /// The id of the discovery the FinalSeason effect brings into the Site Row if it has not
    /// appeared (the Mask of Warka), or `None` for none.
    fn final_season_discovery_id(&self) -> Option<&str>;
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/src/tests/support/fixtures.rs
//! Small catalogs of made-up cards, so the tests never depend on the content.
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/src/tests/support/fixtures.rs
/// A catalog with the given season effects and Favors, and the standard decks.
pub(crate) fn catalog_with(effects: &[SeasonEffect], favors: Vec<FavorCard>) -> CatalogSnapshot {
    CatalogSnapshot::new(
        discoveries(),
        tablets(),
        specialists(),
        effects
            .iter()
            .enumerate()
            .map(|(i, e)| season(i, *e))
            .collect(),
        favors,
        teams(),
        Some(MASK_ID.to_owned()),
    )
}

/// The twelve seasons with the game's own Season effects, and every Favor.
pub(crate) fn catalog() -> CatalogSnapshot {
    catalog_with(&DESIGN_EFFECTS, all_favors())
}
```

Builders with `Default` options let each test change only what it is about, through struct
update syntax:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/src/tests/support/fixtures.rs
/// The options a test sets up a game with.
#[derive(Clone)]
pub(crate) struct SetupOptions {
    pub(crate) seats: usize,
    pub(crate) seed: i32,
    pub(crate) turns_per_season: i32,
    pub(crate) difficulty: Difficulty,
    pub(crate) kind: SeatKind,
    pub(crate) temperaments: Option<Vec<Temperament>>,
}

impl Default for SetupOptions {
    fn default() -> SetupOptions {
        SetupOptions {
            seats: 2,
            seed: 7,
            turns_per_season: 2,
            difficulty: Difficulty::Standard,
            kind: SeatKind::Computer,
            temperaments: None,
        }
    }
}

pub(crate) fn setup_with(o: &SetupOptions) -> GameSetup {
    let teams = teams();
    let seats = (0..o.seats)
        .map(|i| {
            let temperament = match &o.temperaments {
                None => Temperament::ALL[i % 3],
                Some(t) => t[i % t.len()],
            };
            SeatSetup::new(
                "",
                Some(teams[i % teams.len()].id.clone()),
                o.kind,
                temperament,
            )
        })
        .collect();
    GameSetup {
        seats,
        turns_per_season: o.turns_per_season,
        difficulty: o.difficulty,
        seed: Some(o.seed),
    }
}

/// The default setup: two computer seats, seed 7, two turns a season, Standard.
pub(crate) fn setup() -> GameSetup {
    setup_with(&SetupOptions::default())
}
```

**Watch for.**
- Production code passes `None` (the driver: `GameEngine::new(setup, None)`); only tests and
  variants pass a catalog.
- A separate `catalog_tests.rs` checks the real content (deck sizes, unique ids, every tier
  filled, cuneiform fields hold only cuneiform signs, names keep their diacritics) - content
  checks and rule checks stay apart.

**See also.** "Keep the native tests inside the crate with a harness that sets
exact positions"; "Swap the random source and clone the simulation in tests"
(BrixInvaders).

### List every event kind so the game's tables can be checked against it

**When you want this.** The game crate has tables keyed by event kind - a sound
table, a rumble table - and you want a test to fail when a new kind is added
without anyone deciding whether it makes a sound.

**The shape.** The rules crate exposes `GameEventKind::ALL`, an array of every
kind in declaration order, as an associated constant in `impl GameEventKind`.
A rules test proves the array is complete with an exhaustive `match`
(adding a kind without listing it stops the test from compiling). The game
crate's tests walk `ALL` and require every kind to be mapped or listed as
deliberately silent.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/simulation.rs
    pub const ALL: [GameEventKind; 40] = [
        GameEventKind::WaveStarted,
        GameEventKind::WaveCleared,
```

```rust
// Adapted from CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/tests/game_events_tests.rs
// `GameEventKind::ALL` lists every kind exactly once.
#[test]
fn all_lists_every_event_kind_once() {
    use crate::GameEventKind;
    let mut seen = std::collections::HashSet::new();
    for kind in GameEventKind::ALL {
        assert!(seen.insert(kind), "{kind:?} is listed twice");
        // An exhaustive match: adding a kind without listing it fails to compile here.
        match kind {
            GameEventKind::WaveStarted | GameEventKind::WaveCleared | GameEventKind::SectorCleared | GameEventKind::BonusAwarded
            // ... every other kind, no `_` arm ...
            | GameEventKind::BossSectionDestroyed | GameEventKind::BossDefeated => {}
        }
    }
    assert_eq!(seen.len(), 40);
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/audio/sound_table.rs
    #[test]
    fn every_event_kind_is_either_mapped_or_deliberately_silent() {
        for kind in GameEventKind::ALL {
            let sounds = cue_for(&sounding(kind)).is_some();
            let silent = SILENT_KINDS.contains(&kind);
            assert!(sounds || silent, "{kind:?} needs a sound or a place in SILENT_KINDS");
            assert!(!(sounds && silent), "{kind:?} is both silent and mapped");
        }
    }
```

**Watch for.**
- The array's length is in its type, so the array itself also fails to compile
  when its length and its contents disagree; the exhaustive match catches the
  case where a kind is added to the enum and to neither.
- The same pattern serves screens (`GameScreen::ALL`, used by
  `GameScreen::from_index`), title menu items and difficulties.
- The game crate's rumble table is checked the same way (`src/rumble.rs` filters
  `GameEventKind::ALL`).

## Determinism: golden seeds and state hashes

### Fence determinism with a state hash and golden-seed runs

**When you want this.** You want any unintended change to the rules - a tuning
value, an event order, an extra random draw - to fail a test, and you want a
cheap way to compare two runs step by step.

**The shape.** A `state_hash` module computes a 64-bit FNV-1a hash over the
simulation's public state, with positions rounded to whole world units. Golden
runs play a fixed number of steps from a fixed seed with a scripted input (the
attract pilot plus a bomb on a timer) and compare the score and the hash with
pinned values. Further tests run two simulations side by side and compare hashes
after every step.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/simulation.rs
/// A 64-bit FNV-1a hash over the public simulation state (positions rounded to whole world
/// units). Two runs with the same setup and inputs give the same hash after every step; the
/// golden-seed tests pin it.
pub mod state_hash {
    use super::GameSimulation;
    use crate::projectiles::Projectile;
    use crate::random::RandomSource;

    const OFFSET_BASIS: u64 = 14_695_981_039_346_656_037;
    const PRIME: u64 = 1_099_511_628_211;

    /// Hashes the simulation's public state.
    pub fn compute<R: RandomSource>(simulation: &GameSimulation<R>) -> u64 {
        let mut hash = Hasher(OFFSET_BASIS);
        hash.int(simulation.step_count);
        hash.int(i64::from(simulation.sector));
        hash.int(i64::from(simulation.wave));
        hash.int(simulation.phase as i64);
        hash.int(simulation.score());
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/simulation.rs
        /// A real number, rounded half to even to a whole number.
        fn real(&mut self, value: f64) {
            self.int(value.round_ties_even() as i64);
        }

        fn int(&mut self, value: i64) {
            let bits = value as u64;
            for i in 0..8 {
                self.0 ^= (bits >> (i * 8)) & 0xFF;
                self.0 = self.0.wrapping_mul(PRIME);
            }
        }
```

Each golden run plays ten thousand steps with a scripted input and pins the
result:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/tests/golden_seed_runs.rs
use crate::{playfield, AttractPilot, Difficulty, GameInput, GameSetup, GameSimulation, StagePhase};

const STEPS: i32 = 10_000;

fn play(difficulty: Difficulty, start_sector: i32, seed: i32) -> (i64, u64, i32, i32, StagePhase) {
    let mut simulation = GameSimulation::new(GameSetup::new(difficulty, start_sector, seed, 0, 0));
    let pilot = AttractPilot::new();
    for i in 0..STEPS {
        let decided = pilot.decide(&simulation);
        let input = GameInput::new(decided.move_axis(), decided.fire(), i % 1200 == 600);
        simulation.step(playfield::FIXED_STEP, input);
        if simulation.phase() == StagePhase::SectorComplete {
            simulation.begin_next_sector().expect("the sector is complete");
        }
    }
    (simulation.score(), simulation.compute_state_hash(), simulation.sector(), simulation.wave(), simulation.phase())
}

#[test]
fn golden_seed_pilot_run() {
    assert_eq!(play(Difficulty::Pilot, 1, 20_260_923), (7740, 17_892_244_461_283_368_371, 1, 4, StagePhase::WaveActive));
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/tests/golden_seed_runs.rs
#[test]
fn a_golden_run_repeats_exactly() {
    let first = play(Difficulty::Legend, 1, 42);
    let second = play(Difficulty::Legend, 1, 42);
    assert_eq!(second, first);
}
```

A step-by-step comparison counts the steps on which two runs disagree:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/tests/game_simulation_tests.rs
#[test]
fn the_same_seed_and_inputs_give_the_same_game() {
    let mut a = simulation(Difficulty::Ace, 1, 123);
    let mut b = simulation(Difficulty::Ace, 1, 123);
    let pilot = AttractPilot::new();
    let mut mismatches = 0;
    for _ in 0..3000 {
        let input_a = pilot.decide(&a);
        a.step(DT, input_a);
        let input_b = pilot.decide(&b);
        b.step(DT, input_b);
        if a.compute_state_hash() != b.compute_state_hash() {
            mismatches += 1;
        }
    }
    assert_eq!(mismatches, 0);
}
```

**Watch for.**
- Hash only what you would call the game's state, in a fixed order: skip dead
  enemies, round positions to whole units, include the step count and the
  phase. Rounding keeps the hash stable against harmless last-bit differences
  in arithmetic order.
- The scripted input must itself be deterministic: the golden runs use the
  attract pilot (a pure function of state) and `i % 1200 == 600` for the bomb,
  and start the next sector as soon as one is complete.
- Pinned values are a statement about the rules. The module documentation tells
  the next developer that a deliberate change means updating the pins and saying
  so, and an unintended one is a bug.
- Pinned hashes are host values. The crate documentation ("Randomness and
  replays" in `lib.rs`) pins what a 64-bit Linux host reaches: a WebAssembly
  build uses Rust's own `sin`, `cos`, `atan2` and `pow`, which may differ in
  the last bit, so a run there is deterministic in itself but is not promised
  to match a host run.

**See also.** "Swap the random source and clone the simulation in tests"; "Route
every random draw through one seeded source the simulation owns" in
BLUEPRINTS-GameRulesCratesAndState.md and "Play an attract-mode demo through the
same input value" in BLUEPRINTS-GameRulesCratesAndState.md; "Pin whole games
with golden seeds, a state hash and a replay test" (GoddessTempleDiscovery).

### Pin whole games with golden seeds, a state hash and a replay test

**When you want this.** A rule change should never slip in unnoticed, and "deterministic" should
be a test, not a hope.

**The shape.** `state_hash()` is a 64-bit FNV-1a over a canonical text of the whole state (decks
in order, rows, dice, every team, the journal's length, the random source's state). Golden
tests play a seeded computer-only game to the end and compare action count, scores and hash in
ONE assertion. Other tests check that two engines stay identical, that the hash changes with
every action, and that a game replays from its setup and its action list.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/src/engine/game_engine_hash.rs
    /// A stable 64-bit FNV-1a hash (16 lower-case hex digits) of the whole state: decks in order,
    /// rows, dice, every team, the journal's length and the random source's state. Identical for
    /// identical seeds and actions; it changes with every applied action.
    ///
    /// The hash runs over the UTF-16 code units of [`canonical_state`](Self::canonical_state) (the
    /// characters of a .NET string), so a .NET program hashing the same text gets the same value.
    pub fn state_hash(&self) -> String {
        let mut hash: u64 = 14_695_981_039_346_656_037;
        for unit in self.canonical_state().encode_utf16() {
            hash ^= u64::from(unit);
            hash = hash.wrapping_mul(1_099_511_628_211);
        }

        format!("{hash:016x}")
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/src/tests/game_engine_determinism_tests.rs
/// The pinned outcomes of the golden-seed games. Re-pin only when a rule change is intended.
mod golden {
    pub(super) const ACTIONS_2718: usize = 273;
    pub(super) const SCORES_2718: &str =
        "Boat of Heaven Expedition=39#3;Star of Evening Expedition=47#1;Reed Gate Expedition=40#2;Lion Expedition=32#4";
    pub(super) const HASH_2718: &str = "bd8da63ec490bec0";

    pub(super) const ACTIONS_1913: usize = 283;
    pub(super) const SCORES_1913: &str =
        "Boat of Heaven Expedition=45#1;Lion Expedition=27#4;Star of Evening Expedition=34#3;Reed Gate Expedition=43#2";
    pub(super) const HASH_1913: &str = "efcc6daec50d36a2";
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/src/tests/game_engine_determinism_tests.rs
fn golden_game(seed: i32) -> (GameEngine, usize) {
    let mut engine = GameEngine::new(mixed_setup(4, seed), Some(&fixtures::catalog())).unwrap();
    let actions = harness::play_out(&mut engine, &mut SubtractiveRandom::new(seed), 20_000);
    (engine, actions)
}

fn scores(engine: &GameEngine) -> String {
    engine
        .final_scores()
        .iter()
        .map(|s| format!("{}={}#{}", s.team_name, s.total, s.rank))
        .collect::<Vec<_>>()
        .join(";")
}

#[test]
fn golden_seed_2718_full_game() {
    let (engine, actions) = golden_game(2718);

    assert!(engine.state().is_game_over());
    // One assertion over all three pinned values, so a rule change shows every new value at once.
    assert_eq!(
        format!("{actions}|{}|{}", scores(&engine), engine.state_hash()),
        format!(
            "{}|{}|{}",
            golden::ACTIONS_2718,
            golden::SCORES_2718,
            golden::HASH_2718
        )
    );
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/src/tests/game_engine_determinism_tests.rs
#[test]
fn the_hash_changes_with_every_action() {
    let setup = fixtures::setup_with(&SetupOptions {
        seats: 2,
        seed: 31,
        ..SetupOptions::default()
    });
    let mut engine = GameEngine::new(setup, Some(&fixtures::catalog())).unwrap();
    let mut random = SubtractiveRandom::new(31);
    let mut seen = HashSet::from([engine.state_hash()]);

    while !engine.state().is_game_over() {
        let action = ComputerBrain::choose_for_current_team(&engine, &mut random).unwrap();
        act(&mut engine, action);
        assert!(seen.insert(engine.state_hash()));
    }

    assert_eq!(seen.len(), engine.state().action_count() + 1);
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-rules/src/tests/game_engine_determinism_tests.rs
#[test]
fn a_seeded_game_replays_from_its_setup_and_its_list_of_actions() {
    let (engine, _) = golden_game(1913);
    let mut replay = GameEngine::new(mixed_setup(4, 1913), Some(&fixtures::catalog())).unwrap();
    let mut original = GameEngine::new(mixed_setup(4, 1913), Some(&fixtures::catalog())).unwrap();
    let mut random = SubtractiveRandom::new(1913);
    let mut actions = Vec::new();
    while !original.state().is_game_over() {
        let action = ComputerBrain::choose_for_current_team(&original, &mut random).unwrap();
        act(&mut original, action.clone());
        actions.push(action);
    }

    for action in actions {
        act(&mut replay, action);
    }

    assert_eq!(replay.state_hash(), engine.state_hash());
}
```

**Watch for.**
- One assertion over all three pinned values shows every new value at once when a rule change
  is intended; re-pin only then, as the `golden` module's comment says.
- The hash runs over UTF-16 code units so that it agrees with an implementation whose strings
  are UTF-16; if you only have one implementation, any stable encoding will do.
- The test harness's `play_out` takes a cap on the number of actions (the golden games pass
  20 000), so the loop ends even if the game does not.
- These golden games deal from the tests' made-up catalog; the game crate pins a second pair
  of golden games on the real content for the browser self-test to replay.

**See also.** "Compare a game played on the animated table with a pinned golden
game" in BLUEPRINTS-TestingGames-InPageSelfTests.md; "Fence determinism with a
state hash and golden-seed runs" (BrixInvaders).

### Swap the random source and clone the simulation in tests

**When you want this.** You want to test what the trait's derived draws do with
known raw values, run the whole simulation with a source of your own, or keep a
saved copy of a game to go back to.

**The shape.** Because `RandomSource` needs only `next_u64`, a test can write a
two-line source that plays back fixed values or always returns the middle of the
range, and build a simulation on it with `with_random`. Because the simulation
and `GameRandom` derive `Clone`, a clone is a complete saved copy, generator
state included.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/tests/game_random_tests.rs
/// A source that plays back fixed values, to show the trait's provided draws.
struct Scripted(Vec<u64>, usize);

impl RandomSource for Scripted {
    fn next_u64(&mut self) -> u64 {
        let value = self.0[self.1 % self.0.len()];
        self.1 += 1;
        value
    }
}

#[test]
fn the_provided_draws_are_built_on_next_u64_alone() {
    let mut source = Scripted(vec![0, u64::MAX, 7], 0);
    assert_eq!(source.next_double(), 0.0);
    assert!(source.next_double() < 1.0);
    assert_eq!(source.next_int(5), 2);
    assert_eq!(source.next_int_in(10, 12), 10);
    assert!(source.chance(100.0));
    assert!(!source.chance(0.0));
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/tests/game_simulation_tests.rs
/// A random source of the caller's: every draw is the middle of the range.
#[derive(Clone, Debug)]
struct Middle;

impl crate::RandomSource for Middle {
    fn next_u64(&mut self) -> u64 {
        1 << 63
    }
}

#[test]
fn a_simulation_runs_on_a_random_source_of_the_callers() {
    let mut simulation = GameSimulation::with_random(GameSetup::for_difficulty(Difficulty::Pilot), Middle);
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/tests/game_simulation_tests.rs
#[test]
fn a_cloned_simulation_is_a_saved_copy_that_replays_identically() {
    let mut original = simulation(Difficulty::Pilot, 2, 99);
    let pilot = AttractPilot::new();
    for _ in 0..600 {
        let input = pilot.decide(&original);
        original.step(DT, input);
    }
    let mut copy = original.clone();
    for _ in 0..2400 {
        let input = pilot.decide(&original);
        original.step(DT, input);
        let input = pilot.decide(&copy);
        copy.step(DT, input);
        assert_eq!(original.compute_state_hash(), copy.compute_state_hash());
    }
}
```

**Watch for.**
- `with_random` makes the setup's seed "only a record; the source decides every
  draw" (its documentation), so a log that prints the seed is misleading for a
  simulation built that way.
- A clone is a save only while the game stays in memory. Saving across visits
  needs the state turned into stored text; this crate does that for settings and
  high scores only, not for a game in progress (see "Turn stored settings into
  key and text pairs and read them back through a closure" in
  BLUEPRINTS-SavesSettingsAndAssets.md).

## Host tests of the game crate

### Test the session's screen flow without an engine

**When you want this.** You want to walk the whole flow - title, ship select,
difficulty, briefing, play, pause, game over, high scores, settings - and
check what the session asked the outside world to do, in fast host tests.

**The shape.** A test `Driver` holds a `MemoryStorage` clone and a
`GameSession` over another clone, steps the session at the rules crate's
fixed step, and after every step drains `take_requests()` into separate
lists: sounds, music calls, links, levels, rumbles. Helpers walk to a screen
with menu presses; assertions read the screen, the lists and the store.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/session/tests.rs
/// A session over a memory store, and helpers to drive it screen by screen.
struct Driver {
    storage: MemoryStorage,
    session: GameSession,
    sounds: Vec<SoundEffect>,
    music: Vec<MusicCall>,
    links: Vec<String>,
    levels: Vec<(f64, f64, f64)>,
    rumbles: usize,
}

impl Driver {
    fn new() -> Driver {
        Driver::with(&[])
    }

    fn with(values: &[(&str, &str)]) -> Driver {
        let storage = MemoryStorage::with_values(values.iter().copied());
        let session = GameSession::new(Box::new(storage.clone()), 11);
        Driver { storage, session, sounds: Vec::new(), music: Vec::new(), links: Vec::new(), levels: Vec::new(), rumbles: 0 }
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/session/tests.rs
    fn press(&mut self, input: MenuInput) {
        self.session.update(STEP, input, GameInput::NONE);
        self.collect();
    }

    fn wait(&mut self, seconds: f64, play: GameInput) {
        for _ in 0..(seconds / STEP).ceil() as usize {
            self.session.update(STEP, MenuInput::NONE, play);
        }
        self.collect();
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/session/tests.rs
#[test]
fn pause_freezes_the_game_and_tells_the_music() {
    let mut driver = Driver::new();
    driver.go_playing();
    driver.press(PAUSE);
    let frozen_at = driver.session.game().map(|g| g.step_count());
    driver.wait(1.0, NO_INPUT);
    let paused = driver.session.current_screen();
    let frozen_after = driver.session.game().map(|g| g.step_count());
    driver.press(PAUSE);
    assert_eq!(paused, GameScreen::Paused);
    assert_eq!(frozen_after, frozen_at);
    assert_eq!(driver.session.current_screen(), GameScreen::Playing);
    assert_eq!(driver.music, vec![MusicCall::Sector(1), MusicCall::Pause, MusicCall::Resume]);
}
```

**Watch for.**
- A long run collects millions of sound requests; the driver stops keeping
  them past a bound and just drains (`play_until`).
- Seed the session with a constant (here 11) so every run plays the same game.
- `MemoryStorage::with_values` seeds the store, e.g. a stored difficulty, to
  test start-up reads.

### Test input bindings with simulated keys and a simulated pad, on the host

**When you want this.** You want to prove each binding, both profiles, the
dead zone, tap latching and menu repeat timing without a browser.

**The shape.** A test rig holds the engine's `Input`, a `Presentation` sized
to the playfield, and a `SimulatedGamepadSource` with one standard pad. It
sends key-down/up events for the keys held this step, sets the pad's buttons
and axes, polls the pad into `Input`, and updates the map by one 60 Hz step.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/input/controls.rs
    /// A keyboard and one standard gamepad, driving a map with the game's bindings.
    struct Devices {
        input: Input,
        presentation: Presentation,
        pads: SimulatedGamepadSource,
        held: Vec<KeyCode>,
    }

    impl Devices {
        fn new() -> Devices {
            let mut presentation = Presentation::new(RenderResolution::Fixed { width: 1280, height: 720 });
            presentation.update_canvas(1280.0, 720.0, 1.0);
            let mut pads = SimulatedGamepadSource::default();
            pads.pads.push(RawGamepadSnapshot::standard(0, "fake pad"));
            Devices { input: Input::new(), presentation, pads, held: Vec::new() }
        }

        fn keys(&mut self, keys: &[KeyCode]) {
            for code in self.held.clone() {
                if !keys.contains(&code) {
                    self.input.handle_event(&InputEvent::key_up(code), &self.presentation);
                }
            }
            for code in keys {
                if !self.held.contains(code) {
                    self.input.handle_event(&InputEvent::key_down(*code), &self.presentation);
                }
            }
            self.held = keys.to_vec();
        }

        fn pad(&mut self, buttons: &[usize], stick_x: f64, stick_up: f64) {
            let pad = &mut self.pads.pads[0];
            for (i, b) in pad.buttons.iter_mut().enumerate() {
                *b = RawButton::digital(buttons.contains(&i));
            }
            pad.axes[0] = stick_x;
            pad.axes[1] = -stick_up;
            pad.timestamp += 1.0;
        }

        fn none(&mut self) {
            self.keys(&[]);
            self.pad(&[], 0.0, 0.0);
        }

        fn update(&mut self, map: &mut InputActionMap) {
            self.input.poll_gamepads(&mut self.pads);
            map.update(&mut self.input, FRAME);
        }
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/input/controls.rs
    #[test]
    fn a_tap_shorter_than_a_step_still_fires_and_confirms() {
        let (mut devices, mut map) = started(GamepadProfile::Classic);
        devices.keys(&[KeyCode::Space, KeyCode::Enter]);
        devices.none();
        devices.update(&mut map);
        assert!(read_play(&map).fire());
        assert!(read_menu(&map, false).confirm);
    }
```

**Watch for.**
- The pad's y axis is inverted (`axes[1] = -stick_up`): the standard mapping
  reports up as negative.
- Bump the snapshot's `timestamp` on every change, as the browser does.
- "A tap shorter than a step" is the case that matters most on the web: key
  down and up can both arrive between two fixed steps.

### Test music moments against a recording sound output

**When you want this.** You want to prove that a cross-fade lands on the right
track, that a stinger plays on the effects bus, and that a duck reaches its
depth and comes back - on the host, with no audio device.

**The shape.** The engine's `RecordingSoundOutput` stands in for the audio
engine: the test registers every manifest stream and sound on it, marks it
started, hands it to a `MusicManager` through `SharedSoundOutput`, and then
advances the recording and the manager together in 60 Hz steps. Assertions
read the recorded instances, what is playing, and the manager's duck
multiplier.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/audio/music_director.rs
    fn rig() -> (RecordingSoundOutput, MusicManager, MusicDirector) {
        let recording = RecordingSoundOutput::new();
        for track in manifest::MUSIC {
            recording.add_stream(track.key, Some(TRACK_SECONDS));
        }
        for sound in manifest::SOUNDS {
            recording.add_sound(sound.key, Some(1.0));
        }
        recording.set_started(true);
        let mut music = MusicManager::default();
        music.set_output(SharedSoundOutput::new(recording.clone()));
        (recording, music, MusicDirector::new())
    }

    fn streams(recording: &RecordingSoundOutput) -> Vec<String> {
        recording.instances().into_iter().filter(|i| i.kind == RecordedKind::Stream).map(|i| i.name).collect()
    }

    fn playing_streams(recording: &RecordingSoundOutput) -> Vec<String> {
        recording.playing().into_iter().filter(|i| i.kind == RecordedKind::Stream).map(|i| i.name).collect()
    }

    fn settle(recording: &RecordingSoundOutput, music: &mut MusicManager, seconds: f64) {
        for _ in 0..(seconds * 60.0) as usize {
            recording.advance(1.0 / 60.0);
            music.update(1.0 / 60.0);
        }
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/audio/music_director.rs
    #[test]
    fn the_boss_plays_the_warning_stinger_on_the_effects_bus_ducks_and_moves_to_the_boss_track() {
        let (recording, mut music, mut director) = rig();
        director.start(&mut music);
        director.apply(&mut music, MusicCall::Sector(2));
        director.apply(&mut music, MusicCall::Boss(2));
        let stinger = recording.instances().into_iter().find(|i| i.name == sfx::BOSS_WARNING).expect("the stinger played");
        assert_eq!(stinger.request.group.as_deref(), Some(codebrix_gameengine::audio::EFFECTS_GROUP));
        assert!(music.duck_multiplier() <= 1.0);
        settle(&recording, &mut music, 1.0);
        assert!(music.duck_multiplier() < 0.5, "ducked under the warning");
        settle(&recording, &mut music, BOSS_HOLD + BOSS_RELEASE + 0.5);
        assert!((music.duck_multiplier() - 1.0).abs() < 1e-3, "back after the warning");
        assert_eq!(director.current_track(), Some(music_table::BOSS_TRACK));
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/audio/music_director.rs
    #[test]
    fn without_an_output_nothing_plays_and_the_game_carries_on() {
        let mut music = MusicManager::default();
        let mut director = MusicDirector::new();
        director.start(&mut music);
        director.apply(&mut music, MusicCall::Boss(1));
        director.apply(&mut music, MusicCall::GameOver);
        assert_eq!(director.current_track(), None);
        assert!(director.take_log().iter().any(|l| l.contains("could not play")));
    }
```

**Watch for.** Advance the recording and the manager by the same step; the
recording's clock is what moves fades and ducks along.

**See also.** "Turn musical moments into cross-fades, stingers and ducks over
the engine's music director" in BLUEPRINTS-GameSoundAndMusic.md; the
AGENT-README's audio section, which lists `RecordingSoundOutput`.

### Test painters by reading their draw lists back

**When you want this.** You want to know that each screen draws its heading,
its prompts, its pictures and its links - without a GPU and without comparing
images.

**The shape.** A test image library registers every key the sprite catalog
can draw as a 1 x 1 picture on its own texture id, with a reverse map from
texture to key; reading a list's image commands back through it gives the
keys drawn, in order. Text commands and hit regions are read straight from
the list. A real session (over `MemoryStorage`) is stepped to the screen
under test, and the screen director paints it into fresh `FrameLists`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/test_support.rs
impl TestImages {
    /// The library (see the type's documentation).
    pub fn new() -> TestImages {
        let mut images = DrawImageLibrary::new();
        let mut keys = HashMap::new();
        for (i, key) in sprite_catalog::all_atlas_frames().into_iter().chain(sprite_catalog::loose_pictures()).enumerate() {
            images.add_image(&key, None, ImageRegion::new(TextureId(i as u32 + 1), RectangleF::new(0.0, 0.0, 1.0, 1.0)));
            keys.insert(i as u32 + 1, key);
        }
        TestImages { images, keys }
    }

    /// The keys of every image command of a list, in order.
    pub fn image_keys(&self, list: &DrawList) -> Vec<String> {
        list.commands()
            .iter()
            .filter_map(|c| match c {
                DrawCommand::Image(i) => match &i.source {
                    ImageSource::Region(r) => self.keys.get(&r.texture.0).cloned(),
                    _ => None,
                },
                _ => None,
            })
            .collect()
    }
}

/// Every text of a list's text commands, in order.
pub fn texts(list: &DrawList) -> Vec<String> {
    list.commands()
        .iter()
        .filter_map(|c| match c {
            DrawCommand::Text(t) => Some(t.text.clone()),
            _ => None,
        })
        .collect()
}

/// Whether some text command of a list contains `text`.
pub fn has_text(list: &DrawList, text: &str) -> bool {
    texts(list).iter().any(|t| t.contains(text))
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/screens/tests.rs
fn paint(s: &GameSession, device: InputDevice) -> Painted {
    let images = TestImages::new();
    let mut frame = FrameLists::new(TestImages::new().images);
    let mut playfield = PlayfieldPainter::new();
    let mut director = ScreenDirector::new();
    director.follow(s.current_screen());
    director.update(0.5);
    let mut context = PaintContext {
        session: s,
        frame: &mut frame,
        playfield: &mut playfield,
        device,
        profile: GamepadProfile::Classic,
        gamepad_status: "Gamepad: none connected",
    };
    director.paint(&mut context);
    assert!(frame.images.missing().is_empty(), "every picture a painter draws is one the game loads: {:?}", frame.images.missing());
    Painted { frame, images }
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/screens/tests.rs
#[test]
fn the_briefing_shows_the_sector_and_a_clickable_kenney_card() {
    let mut s = session(&[]);
    to_briefing(&mut s);
    let painted = keyboard(&s);
    assert!(painted.text(&sector_rules::name_of(1).to_uppercase()));
    assert!(painted.text(kenney_card::PACKS_LINE));
    assert!(painted.text(kenney_card::BUNDLE_CAPTION));
    for preview in sprite_catalog::PACK_PREVIEWS {
        assert!(painted.overlay_keys().contains(&preview.to_string()));
    }
    assert!(painted.overlay_keys().contains(&sprite_catalog::PROMO_CARD.to_string()), "Kenney's bundle picture is on the card");
    assert!(!painted.text("GAME ASSETS"), "no plain panel in the picture's place");
    assert!(painted.links().contains(&BUNDLE_URL.to_string()));
    assert!(painted.text("Fire"), "the play footer names the fire control");
}
```

A bound on every screen's command count keeps a painter from running away:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/screens/tests.rs
#[test]
fn every_screen_paints_within_bounded_draw_lists() {
    for screen in GameScreen::ALL {
        let s = session(&[]);
        let images = TestImages::new();
        let mut frame = FrameLists::new(images.images);
        let mut playfield = PlayfieldPainter::new();
        let mut director = ScreenDirector::new();
        director.follow(screen);
        let mut context = PaintContext { session: &s, frame: &mut frame, playfield: &mut playfield, device: InputDevice::Touch, profile: GamepadProfile::Shoulder, gamepad_status: "" };
        director.paint(&mut context);
        assert!(frame.world.count() + frame.overlay.count() < 2000, "{screen:?}");
    }
}
```

**Watch for.**
- The test atlases are the REAL XML files, read into the test binary with
  `include_bytes!` from the backend's assets folder, so a frame-name typo
  fails here.
- Because every image is 1 x 1, the test never needs the real pictures, only
  their keys.

### Play a whole game through the real engine in a host test

**When you want this.** Beyond unit tests, you want proof that the game runs
for thousands of frames through the real `Engine` - start action,
menus, play, page hidden and shown, game over, high-score entry - with every
frame drawing something, nothing unbounded, and the right sounds, music,
links and rumble asked for.

**The shape.** A test `Rig` makes an `Engine` with the game's configuration
and a canvas size, gives the sound facade and music director a shared
`RecordingSoundOutput` with every manifest sound and stream registered, puts
a simulated pad in, and makes the game over it with the REAL atlas XML and
dummy pixels. It drives the engine as the browser module does:
`handle_input` for events, `run_frame` with a `FrameTime` per frame, and
`take_platform_requests` to see what the engine asked the page for (start
audio, open a link).

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/full_game_tests.rs
impl Rig {
    fn new(storage: Box<dyn GameStorage>) -> Rig {
        let mut engine = Engine::new(BrixInvadersGame::engine_configuration());
        engine.set_canvas_size(1280.0, 720.0, 1.0);
        let recording = RecordingSoundOutput::new();
        for sound in manifest::SOUNDS {
            recording.add_sound(sound.key, Some(0.5));
        }
        for track in manifest::MUSIC {
            recording.add_stream(track.key, Some(music_table::TRACK_SECONDS));
        }
        let output = SharedSoundOutput::new(recording.clone());
        engine.managers.audio.set_output(output.clone());
        engine.managers.music.set_output(output);
        let pads = Rc::new(RefCell::new(SimulatedGamepadSource::default()));
        {
            let mut p = pads.borrow_mut();
            p.pads.push(RawGamepadSnapshot::standard(0, "Simulated Xbox pad (STANDARD GAMEPAD)"));
            p.rumble_supported = true;
        }
        engine.set_gamepad_source(Box::new(pads.clone()));
        let mut game = BrixInvadersGame::new(&mut engine, storage, 7);
        for (atlas, asset) in [(main_atlas(), manifest::ATLASES[0]), (extension_atlas(), manifest::ATLASES[1])] {
            let rgba = vec![255u8; (asset.width * asset.height * 4) as usize];
            let count = game.add_atlas(&mut engine, asset.key, &atlas, asset.width, asset.height, rgba).expect("atlas");
            assert!(count > 250);
        }
        for picture in manifest::PICTURES {
            game.add_picture(&mut engine, picture.key, 1, 1, vec![255; 4]).expect("picture");
        }
        Rig { engine, game, recording, pads, frame: 0, links: Vec::new(), max_commands: 0 }
    }

    fn drain_requests(&mut self) {
        for request in self.engine.take_platform_requests() {
            match request {
                PlatformRequest::StartAudio => self.recording.set_started(true),
                PlatformRequest::OpenLink(url) => self.links.push(url),
                _ => {}
            }
        }
    }

    fn input(&mut self, event: InputEvent) {
        self.engine.handle_input(event);
        self.drain_requests();
    }

    fn run(&mut self, frames: u64) {
        for _ in 0..frames {
            self.frame += 1;
            self.recording.advance(1.0 / 60.0);
            let time = FrameTime::new(self.frame, self.frame as f64 / 60.0, if self.frame == 1 { 0.0 } else { 1.0 / 60.0 });
            self.engine.run_frame(&mut self.game, time);
            self.drain_requests();
            let output = self.engine.frame_output();
            let commands: usize = output.lists.iter().map(|l| l.snapshot.commands().len()).sum();
            assert!(commands > 0, "frame {} drew nothing", self.frame);
            assert!(commands < MAX_COMMANDS_PER_FRAME, "frame {} drew {commands} commands", self.frame);
            self.max_commands = self.max_commands.max(commands);
        }
    }
```

The start action, as the browser would deliver it - and what it must and must
not do:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/full_game_tests.rs
    fn start(&mut self) {
        self.run(30);
        assert!(self.engine.is_waiting_for_start());
        assert!(!self.game.is_started());
        assert!(self.recording.instances().is_empty(), "nothing plays before the start action");
        let (x, y, _, _) = start_splash::BUTTON;
        let outcome = self.engine.handle_input(InputEvent::pointer_down(1, PointerKind::Mouse, x as f32, y as f32));
        assert!(outcome.started.is_some(), "the Continue click is the start action");
        let requests = self.engine.take_platform_requests();
        assert!(requests.contains(&PlatformRequest::StartAudio) && requests.contains(&PlatformRequest::StartGamepads));
        self.recording.set_started(true);
        self.input(InputEvent::pointer_up(1, PointerKind::Mouse, x as f32, y as f32));
        self.run(2);
        assert!(self.game.is_started());
    }
```

Page visibility is an input event too:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/full_game_tests.rs
    // The page is hidden in the middle of play and comes back: the pause menu is up.
    rig.input(InputEvent::PageHidden);
    rig.run(30);
    rig.input(InputEvent::PageShown);
    rig.run(3);
    assert_eq!(rig.screen(), GameScreen::Paused, "a hidden page pauses the game");
    assert!(rig.game.music().is_pause_ducked());
```

And the game must run when storage always fails:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/full_game_tests.rs
#[test]
fn the_game_runs_with_a_storage_that_always_fails() {
    let mut rig = Rig::new(Box::new(NoStorage));
    rig.start();
    rig.game.set_autopilot(true);
    assert!(rig.run_until(60 * 60, |r| r.screen() == GameScreen::Playing));
    rig.run(600);
    assert!(rig.game.session().storage_failures() > 0);
}
```

**Watch for.**
- The recording output is not "started" until the test answers the engine's
  `StartAudio` request, exactly as the browser's audio engine starts only in
  the start action's handler.
- A click beside the Continue button must not start the engine (a test
  checks `outcome.started.is_none()`).
- The first `FrameTime` has a zero delta.
- The real atlas XML with all-white pixels is enough to register every frame;
  the test never decodes a PNG.

**See also.** "Play a whole game through the game driver and the card table in a host test"
(GoddessTempleDiscovery); the AGENT-README's "A host test of the game (no
browser)".

### Play a whole game through the game driver and the card table in a host test

**When you want this.** The driver's pacing, the presentation queue and the
event translation should be proved end to end with no browser and no GPU.

**The shape.** A host test makes a `CardsAndDiceTable` (reduced motion on), a
`GameDriver` in autoplay, starts a seeded game of computer teams, and calls
`driver.update(&mut table, 1/60, true)` in a loop - `true` makes the session
update the table itself - closing every page as soon as it opens, until the
game is over. A second test compares the result with the rules crate alone.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/driver.rs
    /// Plays a game of computer teams through the driver as the page does (frames of 1/60 s, every page closed by
    /// the page as soon as it opens), and returns the driver and the frames it took.
    fn play_through(seed: i32) -> (GameDriver, CardsAndDiceTable, u64, Vec<UiEvent>) {
        let mut table = CardsAndDiceTable::new(Some(7));
        table.reduced_motion = true;
        let mut driver = GameDriver::new();
        driver.autoplay = true;
        driver.new_game(computer_setup(seed), &mut table, 1280.0).unwrap();
        driver.start_game(&mut table).unwrap();
        let mut frames = 0;
        let mut seen = Vec::new();
        while !driver.session().unwrap().engine().state().is_game_over() && frames < 400_000 {
            driver.update(&mut table, 1.0 / 60.0, true);
            for e in driver.take_ui_events() {
                if matches!(e, UiEvent::ShowCard(_)) {
                    driver.notify_inspector_closed();
                }
                seen.push(e);
            }
            frames += 1;
        }
        for _ in 0..600 {
            driver.update(&mut table, 1.0 / 60.0, true);
            seen.extend(driver.take_ui_events());
        }
        (driver, table, frames, seen)
    }

    #[test]
    fn a_game_of_computer_teams_plays_to_the_final_edition_through_the_table() {
        let (driver, table, _frames, seen) = play_through(2718);
        let session = driver.session().unwrap();

        assert!(session.engine().state().is_game_over());
        assert!(!session.is_busy(&table));
        assert!(seen.iter().any(|e| matches!(e, UiEvent::GameEnded(_))));
        assert!(seen.iter().any(|e| matches!(e, UiEvent::ShowCard(v) if v.kind == crate::views::CardKind::Season)));
        assert!(seen.iter().any(|e| matches!(e, UiEvent::JournalChanged(j) if !j.is_empty())));
    }

    #[test]
    fn the_table_game_ends_exactly_as_the_rules_alone_play_it() {
        let (driver, _table, _frames, _) = play_through(1913);
        let animated = driver.session().unwrap().engine();

        // The same game played by the rules crate alone, with the same computer random source.
        let mut alone = GameEngine::new(computer_setup(1913), None).unwrap();
        let mut random = SubtractiveRandom::new(1913);
        let mut actions = Vec::new();
        while let Some(a) = ComputerBrain::choose_for_current_team(&alone, &mut random) {
            alone.apply(a.clone()).unwrap();
            actions.push(a);
        }

        assert_eq!(driver.actions, actions);
        assert_eq!(animated.state_hash(), alone.state_hash());
        assert_eq!(animated.final_scores(), alone.final_scores());
    }
```

**See also.** "Play a whole game through the real engine in a host test"
(BrixInvaders); "Compare a game played on the animated table with a pinned
golden game" in BLUEPRINTS-TestingGames-InPageSelfTests.md.

### Test the manifest against the backend's asset folder from cargo test

**When you want this.** The manifest names files that live in a .NET project
folder in the same repository. A missing or extra file should fail a plain
`cargo test` of the game crate, before anything is built or served.

**The shape.** The manifest's test module finds the backend's assets folder
from `CARGO_MANIFEST_DIR`, checks every manifest path exists, walks only the
two asset sub-folders (the folder is also the .NET project's) and checks
nothing is there that the manifest does not name, and reads each atlas PNG's
header for its size.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/assets/manifest.rs
    /// The sample backend's asset folder, from this crate's folder.
    pub(crate) fn assets_folder() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../backend/BrixInvaders.Assets")
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/assets/manifest.rs
    #[test]
    fn every_manifest_file_is_in_the_backend_asset_folder() {
        let base = assets_folder();
        for (key, path) in all_files() {
            assert!(base.join(path).is_file(), "{key}: {path} is missing from BrixInvaders.Assets");
        }
        for path in LICENCE_FILES {
            assert!(base.join(path).is_file(), "{path} is missing");
        }
    }

    #[test]
    fn the_asset_folder_holds_nothing_the_manifest_does_not_name() {
        let base = assets_folder();
        let mut found = Vec::new();
        // Only the two asset folders: the folder is also the .NET project's (its project file,
        // its code, bin/ and obj/ sit beside them).
        for top in ["Kenney", "Music"] {
            files_under(&base.join(top), &base, &mut found);
        }
        let named: HashSet<&str> = all_files().into_iter().map(|(_, p)| p).chain(LICENCE_FILES).collect();
        let extra: Vec<&String> = found.iter().filter(|f| !named.contains(f.as_str())).collect();
        assert!(extra.is_empty(), "files not in the manifest: {extra:?}");
        assert_eq!(found.len(), named.len());
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/assets/manifest.rs
    #[test]
    fn the_atlas_sizes_are_the_sizes_of_the_sheet_pictures() {
        for atlas in ATLASES {
            let bytes = std::fs::read(assets_folder().join(atlas.image_path)).expect("sheet");
            let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
            let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
            assert_eq!((width, height), (atlas.width, atlas.height), "{}", atlas.image_path);
        }
    }
```

**Watch for.**
- Normalize separators (`replace('\\', "/")`) when listing, so the test runs
  on Windows too.
- The .NET side checks the same agreement from the other direction (see
  "Hold a file source to the game crate's manifest in a .NET test").

## Backend tests: projects and fixtures

### Give every backend test project the same set of test packages

**Also seen in.** every sample test project (WorkSite, SoundAndPicture, BrixInvaders, GameEngineDemo, GraphicsDemo, AudioDemo, PlotterDemo)

**When you want this.** You are adding a test project for a backend library,
the API project or the build program and want it to look like every other test
project in the family, so any developer can run it the same way.

**The shape.** An SDK-style project targeting the same framework as the
backend, with nullable reference types and implicit usings off (the family's
coding rule), not packable, one ProjectReference to the project under test, and
the same test packages: the test SDK, the xUnit runner for Visual Studio,
xUnit v3 and SilverAssertions. Nothing else unless the tests need it.

**Code.**

```xml
<!-- Adapted from CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/tests/GoddessTempleDiscovery.Assets.Tests/GoddessTempleDiscovery.Assets.Tests.csproj -->
<Project Sdk="Microsoft.NET.Sdk">

  <PropertyGroup>
    <TargetFramework>net10.0</TargetFramework>
    <Nullable>disable</Nullable>
    <ImplicitUsings>disable</ImplicitUsings>
    <IsPackable>false</IsPackable>
  </PropertyGroup>

  <ItemGroup>
    <!-- The library under test, with the art and the fonts embedded in it. -->
    <ProjectReference Include="..\..\backend\GoddessTempleDiscovery.Assets\GoddessTempleDiscovery.Assets.csproj" />
  </ItemGroup>

  <!-- The test packages at the versions of the repository's own test projects. -->
  <ItemGroup>
    <PackageReference Include="Microsoft.NET.Test.Sdk" Version="..." />
    <PackageReference Include="xunit.runner.visualstudio" Version="...">
      <PrivateAssets>all</PrivateAssets>
      <IncludeAssets>runtime; build; native; contentfiles; analyzers; buildtransitive</IncludeAssets>
    </PackageReference>
    <PackageReference Include="xunit.v3" Version="..." />
    <PackageReference Include="SilverAssertions" Version="..." />
  </ItemGroup>

</Project>
```

The project file is the source of truth for the package identifiers and
versions; the comment "at the versions of the repository's own test projects"
is the rule the samples follow - pin what the repository's own tests pin.

What the other test projects add on top, each for one reason:

```xml
<!-- Adapted from CodeBrix.WebPlatform/samples/WorkSite/backend/tests/WorkSite.Api.Tests/WorkSite.Api.Tests.csproj -->
  <PropertyGroup>
    <!-- ... -->
    <OutputType>Exe</OutputType>
    <IsPackable>false</IsPackable>
    <RootNamespace>WorkSite.Api.Tests</RootNamespace>
  </PropertyGroup>

  <ItemGroup>
    <PackageReference Include="CodeBrix.Docker" Version="..." />
    <PackageReference Include="Microsoft.AspNetCore.Mvc.Testing" Version="..." />
    <!-- ... the same test packages ... -->
  </ItemGroup>
```

```xml
<!-- From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/tests/BrixInvaders.Api.Tests/BrixInvaders.Api.Tests.csproj -->
  <ItemGroup>
    <FrameworkReference Include="Microsoft.AspNetCore.App" />
  </ItemGroup>
```

- Microsoft.AspNetCore.Mvc.Testing (WorkSite.Api.Tests) - to host the backend
  in memory with WebApplicationFactory.
- CodeBrix.Docker (WorkSite.Api.Tests, WorkSite.DataAccess.Tests) - to start a
  throw-away PostgreSQL container.
- The ASP.NET Core shared framework (BrixInvaders.Api.Tests) - to start the
  real backend with Kestrel itself, without Mvc.Testing.
- A ProjectReference to the backend from the build program's tests
  (WorkSite.BuildFrontend.Tests) - so a test can map the real backend's
  contract.
- `<None Include="Fixtures\**\*" CopyToOutputDirectory="PreserveNewest" />`
  (GoddessTempleDiscovery.Journal.Tests) - JSON fixtures beside the assembly.

**Watch for.**
- WorkSite's three backend test projects set `<OutputType>Exe</OutputType>`
  explicitly; the other samples' test projects do not set it.
- WorkSite.BuildFrontend.Tests is the one project that leaves Nullable and
  ImplicitUsings at the SDK defaults rather than stating them; its files still
  carry their own usings.
- An asset library's ProjectReference also brings the library's copied files
  (Audio/, Sounds/, BrixInvaders.Assets/, GameEngineDemo.Assets/) beside the
  test assembly; the comments in those project files say so, and the tests
  read the files from AppContext.BaseDirectory.

**See also.** "Lay out backend test projects with xUnit v3 and SilverAssertions"
for the conventions inside the tests; WorkSite's test projects in the
CodeBrix.WebPlatform repository; the SilverAssertions AGENT-README.txt,
INSTALLATION and MINIMUM VIABLE PROJECT.

### Lay out backend test projects with xUnit v3 and SilverAssertions

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/tests, CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/tests

**When you want this.** Each backend library gets its own test project that references it
directly and runs with `dotnet test --solution <sample>.slnx`.

**The shape.** One test project per backend project under `tests/`, in the solution's Tests
folder: a project reference to the project under test, the test SDK, `xunit.v3`, the Visual
Studio runner and SilverAssertions. Test data files are copied to the output folder.
Conventions in the tests: `//Arrange`, `//Act`, `//Assert` comments;
`TestContext.Current.CancellationToken` wherever an API takes a token; underscore-separated
test names that read as a sentence.

**Code.**

```xml
<!-- From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/tests/GoddessTempleDiscovery.Api.Tests/GoddessTempleDiscovery.Api.Tests.csproj -->
  <ItemGroup>
    <!-- The backend under test (its Field Journal shelf). -->
    <ProjectReference Include="..\..\backend\GoddessTempleDiscovery.Api\GoddessTempleDiscovery.Api.csproj" />
  </ItemGroup>
```

```xml
<!-- From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/tests/GoddessTempleDiscovery.Journal.Tests/GoddessTempleDiscovery.Journal.Tests.csproj -->
  <ItemGroup>
    <!--
      Two real records, written by the rules crate (GameEngine::journal_record) for seeded games of three computer
      teams on the real content and turned into the wire form of the contract: a whole game (seed 1913, with the
      final scores) and its first three seasons (seed 2718, no scores yet).
    -->
    <None Include="Fixtures\**\*" CopyToOutputDirectory="PreserveNewest" />
  </ItemGroup>
```

```xml
<!-- Adapted from CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/tests/GoddessTempleDiscovery.Journal.Tests/GoddessTempleDiscovery.Journal.Tests.csproj -->
<!-- The test packages at the versions of the repository's own test projects. -->
<ItemGroup>
  <PackageReference Include="Microsoft.NET.Test.Sdk" Version="..." />
  <PackageReference Include="xunit.runner.visualstudio" Version="...">
    <PrivateAssets>all</PrivateAssets>
    <IncludeAssets>runtime; build; native; contentfiles; analyzers; buildtransitive</IncludeAssets>
  </PackageReference>
  <PackageReference Include="xunit.v3" Version="..." />
  <PackageReference Include="SilverAssertions..." Version="..." />
</ItemGroup>
```

The project files are the source of truth for the package identifiers and versions; the
SilverAssertions entry is shortened here.

**Watch for.**
- The Api test project references the web project itself, which is enough to test the
  application's own classes (the shelf); it does not start a host.
- `Nullable` and `ImplicitUsings` are disabled in the test projects as in the libraries, so every
  test file lists its usings.

**See also.** "Give every backend test project the same set of test packages".

### Give a failure message the item it failed on

**Also seen in.** GameEngineDemo (`Should().Be(expected[...], file.Name)`), GoddessTempleDiscovery ArtCatalogTests (`BeTrue(key)`), PlotterDemo (`BeTrue(licence)`), GraphicsDemo (`"a .glb file starts with 'glTF'"`), WorkSite WorkSiteFrontendTests (`BeEmpty("the session-refresh path is generated")`), GoddessTempleDiscovery JournalPdfBuilderTests

**When you want this.** A test loops over every file, key or font, or asserts
something whose reason is not obvious from the value: when it fails you want to
read WHICH item and WHY without a debugger.

**The shape.** Every SilverAssertions assertion ends with
`(string because = "", params object[] becauseArgs)`. Inside a loop the samples
pass the item's name as the "because"; elsewhere they pass the reason as a
phrase. A status object's own message can be the "because" too.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/tests/BrixInvaders.Assets.Tests/BrixInvadersFileSourceTests.cs
    [Fact]
    public void ListFiles_gives_each_kind_of_file_its_content_type()
    {
        //Arrange
        var expected = new Dictionary<string, string>
        {
            [".png"] = "image/png",
            [".xml"] = "application/xml",
            [".ttf"] = "font/ttf",
            [".ogg"] = "audio/ogg",
            [".txt"] = "text/plain; charset=utf-8",
        };

        foreach (var file in Source.ListFiles())
        {
            //Act
            var extension = Path.GetExtension(file.Name).ToLowerInvariant();

            //Assert
            expected.Should().ContainKey(extension, file.Name);
            file.ContentType.Should().Be(expected[extension], file.Name);
        }
    }

    [Fact]
    public void ListFiles_gives_every_file_the_length_and_last_change_of_its_copy_and_the_tag_of_its_bytes()
    {
        foreach (var file in Source.ListFiles())
        {
            //Arrange
            var path = Path.Combine(Source.Folder, file.Name);

            //Act
            var bytes = File.ReadAllBytes(path);

            //Assert
            file.Length.Should().Be(bytes.LongLength, file.Name);
            file.ETag.Should().Be(FileSourceFile.ETagFromContent(bytes), file.Name);
            file.LastModified.Should().Be(new DateTimeOffset(File.GetLastWriteTimeUtc(path), TimeSpan.Zero), file.Name);
        }
    }
```

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/tests/GraphicsDemo.Assets.Tests/ModelLibraryTests.cs
    /// <summary>The JSON chunk of a .glb file (glTF 2.0 binary container: a 12-byte header, then the JSON chunk).</summary>
    private static JsonDocument GlbJson(byte[] glb)
    {
        BinaryPrimitives.ReadUInt32LittleEndian(glb).Should().Be(0x46546C67u, "a .glb file starts with 'glTF'");
        BinaryPrimitives.ReadUInt32LittleEndian(glb.AsSpan(4)).Should().Be(2u, "the container is glTF 2.0");
        int length = (int)BinaryPrimitives.ReadUInt32LittleEndian(glb.AsSpan(12));
        BinaryPrimitives.ReadUInt32LittleEndian(glb.AsSpan(16)).Should().Be(0x4E4F534Au, "the first chunk is JSON");
        return JsonDocument.Parse(glb.AsMemory(20, length));
    }
```

```csharp
// From CodeBrix.WebPlatform/samples/WorkSite/build/WorkSite.BuildFrontend.Tests/WorkSiteFrontendTests.cs
    [Fact]
    public async Task the_build_program_finds_dx_wasm_bindgen_and_tailwind_in_the_host_tools_package()
    {
        //Arrange
        using var folder = new TempFolder();
        var frontend = new PlatformFrontend(WorkSiteFrontend.CreateOptions(ArrangePaths(folder), null));

        //Act
        var report = await frontend.CheckPrerequisitesAsync(TestContext.Current.CancellationToken);

        //Assert
        report[PrerequisiteKind.HostTools].Status.Should().Be(PrerequisiteStatus.Ok, report[PrerequisiteKind.HostTools].Message);
        report.HostTools.Source.Should().Be(HostToolsSource.Package);
        report[PrerequisiteKind.HostTools].Message.Should().Contain("package");
        report[PrerequisiteKind.Tailwind].Status.Should().Be(PrerequisiteStatus.Ok, report[PrerequisiteKind.Tailwind].Message);
        report[PrerequisiteKind.Tailwind].Message.Should().Contain(PackagedTailwind.GetPackageId(HostTools.CurrentRuntimeIdentifier));
    }
```

**Watch for.** "because" text is appended to the failure message, and the word
"because" is added in front when the text does not start with it
(the SilverAssertions AGENT-README, The "because" phrase): write it as the end
of a sentence.

### Build an expensive result once for a whole class with a static Lazy

**Also seen in.** every asset-library test class (`private static readonly AudioLibrary Library = new AudioLibrary();` and the same for SoundLibrary, FontLibrary, ModelLibrary, LottieLibrary, the file sources, WeatherStation)

**When you want this.** Many tests read different facts off the same
expensive, immutable result (a whole PDF built from a recorded game) and need
no set-up or tear-down.

**The shape.** A `private static readonly Lazy<...>` per input: the first test
that touches `.Value` builds it, the rest reuse it. No fixture class, no
`IAsyncLifetime`. The same reasoning gives every library test class one
static instance of the library under test.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/tests/GoddessTempleDiscovery.Journal.Tests/JournalPdfBuilderTests.cs
/// <summary>The Field Journal PDF, built from real records.</summary>
public class JournalPdfBuilderTests
{
    private static readonly Lazy<(FieldJournalRecord Record, JournalPdf Pdf)> Full = new(() => Build(Records.FullGame()));

    private static readonly Lazy<(FieldJournalRecord Record, JournalPdf Pdf)> Short = new(() => Build(Records.ThreeSeasons()));

    private static (FieldJournalRecord, JournalPdf) Build(FieldJournalRecord record) => (record, new JournalPdfBuilder().Build(record));

    private static string Words(string text) => string.Join(" ", text.Split((char[])null, StringSplitOptions.RemoveEmptyEntries));

    [Fact]
    public void a_short_game_builds_a_pdf()
    {
        //Arrange
        var bytes = Short.Value.Pdf.Bytes;

        //Assert
        Encoding.ASCII.GetString(bytes, 0, 5).Should().Be("%PDF-");
        Encoding.ASCII.GetString(bytes, bytes.Length - 32, 32).TrimEnd('\r', '\n', ' ').Should().EndWith("%%EOF");
    }
```

**Watch for.** Only share what the tests do not change. A test that needs a
library in a different state (a second instance over the same folder, a
missing folder) builds its own, as AudioDemo's AudioLibraryTests (`another`)
and BrixInvaders' `Two_sources_over_the_same_folder_give_the_same_tags` do.

**See also.** "Test a generated PDF: header, page count, drawn text, embedded
fonts" in BLUEPRINTS-BackendGeneratedDocuments.md for what the tests read off the shared PDF.

### Test a stateful service by handing it a clock you move by hand

**When you want this.** A service expires things over time (here kept PDFs), and the tests must
check expiry and eviction without sleeping.

**The shape.** The service has a constructor taking `Func<DateTimeOffset>`; the test class holds
a `_now` field, builds the service with `() => _now`, and advances `_now` between steps.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/tests/GoddessTempleDiscovery.Api.Tests/JournalShelfTests.cs
public class JournalShelfTests
{
    private DateTimeOffset _now = new DateTimeOffset(2026, 11, 28, 12, 0, 0, TimeSpan.Zero);

    private JournalShelf Shelf() => new JournalShelf(() => _now);
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/tests/GoddessTempleDiscovery.Api.Tests/JournalShelfTests.cs
    [Fact]
    public void Build_keeps_the_pdf_under_a_new_id_with_the_journals_file_name()
    {
        //Arrange
        var shelf = Shelf();

        //Act
        var (id, pdf) = shelf.Build(Record(), TestContext.Current.CancellationToken);

        //Assert
        id.Should().MatchRegex("^[0-9a-f]{32}$");
        shelf.Find(id).Should().BeSameAs(pdf);
        pdf.FileName.Should().Be("Goddess Temple Discovery - Field Journal 2026-11-28.pdf");
        System.Text.Encoding.ASCII.GetString(pdf.Bytes, 0, 5).Should().Be("%PDF-");
    }

    [Fact]
    public void Find_gives_nothing_for_an_unknown_id_or_after_the_journal_is_given_up()
    {
        //Arrange
        var shelf = Shelf();
        var (id, _) = shelf.Build(Record(), TestContext.Current.CancellationToken);

        //Act
        _now += JournalShelf.KeptFor;

        //Assert
        shelf.Find(id).Should().BeNull();
        shelf.Find("no-such-id").Should().BeNull();
        shelf.Find(null).Should().BeNull();
    }

    [Fact]
    public void Build_gives_up_the_oldest_journal_when_the_shelf_is_full()
    {
        //Arrange
        var shelf = Shelf();
        var ids = new List<string>();

        //Act
        for (var i = 0; i <= JournalShelf.MaximumKept; i++)
        {
            ids.Add(shelf.Build(Record(), TestContext.Current.CancellationToken).Id);
            _now += TimeSpan.FromSeconds(1);
        }

        //Assert
        shelf.Find(ids[0]).Should().BeNull();
        ids.Skip(1).Should().OnlyContain(id => shelf.Find(id) != null);
    }
```

**Watch for.**
- The public parameterless constructor uses the system clock, so DI needs no factory.
- The eviction test advances the clock one second per build so "oldest" is well defined.

**See also.** "Keep built documents on an in-memory shelf for their download" in
BLUEPRINTS-BackendGeneratedDocuments.md.

## Backend tests: file sources

### Hold a file source to the game crate's manifest in a .NET test

**When you want this.** The Rust manifest is the one list of names; the .NET
file source must serve exactly that set. A test should fail when either side
changes alone - without compiling any Rust.

**The shape.** A small test helper reads `manifest.rs` from the source tree
(found by walking up to the solution file), cuts it at `#[cfg(test)]`, and
takes every string literal ending in a loaded extension. A second count from
the arrays' declared lengths (two per atlas) catches a layout change the
reading missed. The tests compare both to `ListFiles()` and to the files on
disk.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/tests/BrixInvaders.Assets.Tests/AssetManifest.cs
    public static IReadOnlyList<string> Paths()
    {
        var code = CodeWithoutTests();
        var paths = new List<string>();
        foreach (Match match in Regex.Matches(code, "\"([^\"\\\\]+\\.(?:png|xml|ttf|ogg|txt))\""))
        {
            paths.Add(match.Groups[1].Value);
        }

        return paths;
    }

    /// <summary>
    /// The number of paths the manifest's arrays declare by their lengths: two per atlas (the picture and the
    /// document), one per entry of every other array (<c>pub const NAME: [Type; n]</c>).
    /// </summary>
    public static int DeclaredPathCount()
    {
        var total = 0;
        foreach (Match match in Regex.Matches(CodeWithoutTests(), @"pub const (\w+): \[([^;\]]+); (\d+)\]"))
        {
            var count = int.Parse(match.Groups[3].Value, System.Globalization.CultureInfo.InvariantCulture);
            total += match.Groups[2].Value.Trim() == "AtlasAsset" ? 2 * count : count;
        }

        return total;
    }

    private static string CodeWithoutTests()
    {
        var text = Text.Value;
        var tests = text.IndexOf("#[cfg(test)]", StringComparison.Ordinal);
        return tests < 0 ? text : text.Substring(0, tests);
    }
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/tests/BrixInvaders.Assets.Tests/BrixInvadersFileSourceTests.cs
    [Fact]
    public void ListFiles_serves_exactly_the_paths_of_the_game_crate_asset_manifest()
    {
        //Arrange
        var manifest = AssetManifest.Paths();

        //Act
        var served = Source.ListFiles().Select(f => f.Name).ToList();

        //Assert
        manifest.Should().OnlyHaveUniqueItems();
        served.Should().BeEquivalentTo(manifest);
    }

    [Fact]
    public void The_manifest_reading_finds_as_many_paths_as_the_manifest_arrays_declare()
        => AssetManifest.Paths().Count.Should().Be(AssetManifest.DeclaredPathCount());
```

The same project checks the file-source contract itself, and that the type can
be declared with the wire attribute under the expected name:

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/tests/BrixInvaders.Assets.Tests/BrixInvadersFileSourceTests.cs
    [Theory]
    [InlineData("Kenney/planets/Planets/planet06.png")]
    [InlineData("kenney/planets/Planets/planet00.png")]
    [InlineData("Music/OUT-OF-THE-FLOOD.ogg")]
    [InlineData("BrixInvaders.Assets.dll")]
    [InlineData("Kenney/../Music/out-of-the-flood.ogg")]
    [InlineData("Kenney_asset_bundle.png")]
    [InlineData("Kenney/kenney_asset_bundle.png")]
    public async Task OpenReadAsync_and_FindFile_give_null_for_a_name_the_source_does_not_serve(string name)
    {
        //Act
        var stream = await Source.OpenReadAsync(name, TestContext.Current.CancellationToken);

        //Assert
        stream.Should().BeNull();
        Source.FindFile(name).Should().BeNull();
    }
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/tests/BrixInvaders.Assets.Tests/BrixInvadersFileSourceTests.cs
    [Fact]
    public void The_type_can_be_declared_and_its_default_name_is_SourceName()
    {
        WireFileSourceAttribute.DescribeTypeProblem(typeof(BrixInvadersFileSource)).Should().BeNull();
        WireFileSourceAttribute.DefaultName(nameof(BrixInvadersFileSource)).Should().Be(BrixInvadersFileSource.SourceName);
    }
```

**Watch for.**
- Negative cases worth copying: other casing, a path with `..`, a file of the
  folder that is not listed, the assembly itself - all must give null.
- The project also opens every file at once from many tasks
  (`OpenReadAsync_reads_the_right_bytes_when_many_files_are_opened_at_once`),
  because the backend serves concurrent requests.
- The Assets library keeps its `InternalsVisibleTo` line, naming the test
  assembly, in a file of its own (`InternalsVisibleTo.cs`).

### Test a file source the way the platform will use it

**When you want this.** A file source is served by the platform, so a mistake shows up only in
the browser. Test the type against the platform's own rules and test every file it lists.

**The shape.** `WireFileSourceAttribute.DefaultName` and `DescribeTypeProblem` check the name and
that the platform can make and serve the type; then the listing order, the length, ETag and
content type of every file, a seekable stream at position 0, and unknown names (null, empty,
wrong case, `../`) finding nothing.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/tests/GoddessTempleDiscovery.Assets.Tests/GoddessTempleFileSourceTests.cs
    private static readonly GoddessTempleFileSource Source = new GoddessTempleFileSource();

    [Fact]
    public void SourceName_is_the_name_the_platform_makes_of_the_type()
        => WireFileSourceAttribute.DefaultName(nameof(GoddessTempleFileSource)).Should().Be(GoddessTempleFileSource.SourceName);

    [Fact]
    public void The_type_is_one_the_platform_can_make_and_serve()
        => WireFileSourceAttribute.DescribeTypeProblem(typeof(GoddessTempleFileSource)).Should().BeNull();
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/tests/GoddessTempleDiscovery.Assets.Tests/GoddessTempleFileSourceTests.cs
    [Fact]
    public void Every_file_has_its_content_type_its_length_and_a_strong_etag_of_its_bytes()
    {
        foreach (var file in Source.ListFiles())
        {
            //Arrange
            var bytes = AssetFiles.ReadBytes(file.Name);

            //Assert
            file.Length.Should().Be(bytes.Length, file.Name);
            file.ETag.Should().Be(FileSourceFile.ETagFromContent(bytes), file.Name);
            file.ContentType.Should().Be(Path.GetExtension(file.Name) switch
            {
                ".svg" => "image/svg+xml",
                ".ttf" => "font/ttf",
                ".md" => "text/markdown; charset=utf-8",
                ".txt" => "text/plain; charset=utf-8",
                _ => "unexpected",
            }, file.Name);
        }
    }

    [Fact]
    public async Task OpenReadAsync_gives_a_seekable_stream_of_the_file_at_its_start()
    {
        //Arrange
        var file = Source.FindFile("art/deities/deity-inanna.svg");

        //Act
        await using var stream = await Source.OpenReadAsync(file.Name, TestContext.Current.CancellationToken);

        //Assert
        stream.CanSeek.Should().BeTrue();
        stream.Position.Should().Be(0);
        stream.Length.Should().Be(file.Length);
        using var reader = new StreamReader(stream);
        (await reader.ReadToEndAsync(TestContext.Current.CancellationToken)).Should().Contain("<svg");
    }

    [Theory]
    [InlineData(null)]
    [InlineData("")]
    [InlineData("art/deities/no-such-picture.svg")]
    [InlineData("ART/deities/deity-inanna.svg")]
    [InlineData("../art/deities/deity-inanna.svg")]
    public async Task An_unknown_name_finds_and_opens_nothing(string name)
    {
        //Act
        var stream = await Source.OpenReadAsync(name, TestContext.Current.CancellationToken);

        //Assert
        Source.FindFile(name).Should().BeNull();
        stream.Should().BeNull();
    }
```

Font files are checked by their TrueType magic number, with the licence beside them:

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/tests/GoddessTempleDiscovery.Assets.Tests/ArtCatalogTests.cs
    [Fact]
    public void The_three_merriweather_faces_are_truetype_fonts_with_the_licence_beside_them()
    {
        foreach (var face in new[] { FontAssets.MerriweatherRegular, FontAssets.MerriweatherBold, FontAssets.MerriweatherItalic })
        {
            FontAssets.ReadBytes(face).Take(4).Should().Equal(new byte[] { 0, 1, 0, 0 }, face);
        }

        System.Text.Encoding.UTF8.GetString(AssetFiles.ReadBytes(FontAssets.MerriweatherLicense)).Should().Contain("SIL Open Font License");
    }

    [Fact]
    public void HasCuneiformFont_is_true_exactly_when_the_cuneiform_font_is_embedded()
        => FontAssets.HasCuneiformFont.Should().Be(AssetFiles.Names.Contains(FontAssets.NotoSansCuneiform));
```

**Watch for.**
- The content-type expectation is written out in the test as a `switch` with `"unexpected"` as
  the default, so a new file extension fails until someone decides its type.
- `await using` the stream from `OpenReadAsync`; the caller owns it.

**See also.** "Serve embedded files as a file source with content ETags" in
BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md; "Hold a file source to the game
crate's manifest in a .NET test" (BrixInvaders), "Test a file source's content types, ETags,
seeking and refusals" (GameEngineDemo) and "Test a file source as a library: refusals,
cancellation, concurrency, declarability".

### Test a file source as a library: refusals, cancellation, concurrency, declarability

**Also seen in.** GameEngineDemoFileSourceTests (`DescribeNameProblem`, `DefaultName`), GoddessTempleFileSourceTests

**When you want this.** Your file-source class is the only thing standing
between a request path and the disk: it must refuse every name it does not
list, honour a canceled token, open many files at once correctly, and be
acceptable to the platform's contract attribute.

**The shape.** A theory of hostile names (another case, a path with `..`, the
assembly itself, a name outside the list) asserts null from both lookups; a
test with a token canceled before the call
(`OpenReadAsync_throws_when_canceled`) expects `OperationCanceledException`; a
concurrent test opens every file eight times at once and compares content tags;
the platform's own checks (`WireFileSourceAttribute.DescribeTypeProblem`,
`WireFileSourceAttribute.DefaultName`) are asserted so the type is known to be
declarable before the backend starts.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/tests/BrixInvaders.Assets.Tests/BrixInvadersFileSourceTests.cs
    [Theory]
    [InlineData("Kenney/planets/Planets/planet06.png")]
    [InlineData("kenney/planets/Planets/planet00.png")]
    [InlineData("Music/OUT-OF-THE-FLOOD.ogg")]
    [InlineData("BrixInvaders.Assets.dll")]
    [InlineData("Kenney/../Music/out-of-the-flood.ogg")]
    [InlineData("Kenney_asset_bundle.png")]
    [InlineData("Kenney/kenney_asset_bundle.png")]
    public async Task OpenReadAsync_and_FindFile_give_null_for_a_name_the_source_does_not_serve(string name)
    {
        //Act
        var stream = await Source.OpenReadAsync(name, TestContext.Current.CancellationToken);

        //Assert
        stream.Should().BeNull();
        Source.FindFile(name).Should().BeNull();
    }
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/tests/BrixInvaders.Assets.Tests/BrixInvadersFileSourceTests.cs
    [Fact]
    public async Task OpenReadAsync_reads_the_right_bytes_when_many_files_are_opened_at_once()
    {
        //Arrange
        var files = Source.ListFiles().Where(f => !f.Name.StartsWith("Music/", StringComparison.Ordinal)).ToList();

        //Act
        var tags = await Task.WhenAll(Enumerable.Range(0, 8).SelectMany(_ => files).Select(async file =>
        {
            await using var stream = await Source.OpenReadAsync(file.Name, TestContext.Current.CancellationToken);
            return (file, tag: FileSourceFile.ETagFromContent(await ReadAllAsync(stream, TestContext.Current.CancellationToken)));
        }));

        //Assert
        foreach (var (file, tag) in tags)
        {
            tag.Should().Be(file.ETag, file.Name);
        }
    }

    [Fact]
    public void The_type_can_be_declared_and_its_default_name_is_SourceName()
    {
        WireFileSourceAttribute.DescribeTypeProblem(typeof(BrixInvadersFileSource)).Should().BeNull();
        WireFileSourceAttribute.DefaultName(nameof(BrixInvadersFileSource)).Should().Be(BrixInvadersFileSource.SourceName);
    }
```

**Watch for.** `Task.WhenAll` over eight copies of the list is what finds a
shared, non-thread-safe stream or buffer; a sequential loop never would.

**See also.** "Hold a file source to the game crate's manifest in a .NET test",
which also shows the hostile-names theory and the declarability check; "Test a
file source's content types, ETags, seeking and refusals"; "Test a file source
the way the platform will use it".

### Test that every file the frontend asks for is served

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/tests (asset tests)

**When you want this.** A frontend names files by string ("Kenney/...", "Music/...") and a typo
or a moved file shows up only in the browser. A backend test that scans the frontend's Rust
for those strings and asks the real source for each one catches it at `dotnet test`.

**The shape.** The test project references the assets library, so the files are copied beside
the test assembly. A helper finds the sample folder (the one with the `.slnx`) above the test
assembly. One test compares the embedded list with the folder on disk; one collects every
quoted name with a known prefix from `frontend/src/**/*.rs` and asks `FindFile` for each.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/tests/GameEngineDemo.Assets.Tests/SampleFolder.cs
/// <summary>The sample's folder (the one with GameEngineDemo.slnx), found above the test assembly.</summary>
internal static class SampleFolder
{
    /// <summary>The folder's full path.</summary>
    public static string Path { get; } = Find();

    private static string Find()
    {
        for (var directory = new DirectoryInfo(AppContext.BaseDirectory); directory != null; directory = directory.Parent)
        {
            if (File.Exists(System.IO.Path.Combine(directory.FullName, "GameEngineDemo.slnx")))
            {
                return directory.FullName;
            }
        }

        throw new InvalidOperationException("The sample's folder (the one with GameEngineDemo.slnx) was not found above " + AppContext.BaseDirectory + ".");
    }
}
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/tests/GameEngineDemo.Assets.Tests/GameEngineDemoFileSourceTests.cs
/// <summary>The demo's files beside the assembly, served by name exactly as the frontend names them.</summary>
public class GameEngineDemoFileSourceTests
{
    private static readonly GameEngineDemoFileSource Source = new GameEngineDemoFileSource();

    [Fact]
    public void The_source_name_is_what_the_platform_makes_of_the_type_name()
        => WireFileSourceAttribute.DefaultName(nameof(GameEngineDemoFileSource)).Should().Be(GameEngineDemoFileSource.SourceName);

    [Fact]
    public void FileNames_are_the_files_below_the_project_Files_folder_in_ordinal_order()
    {
        //Arrange
        var files = Path.Combine(SampleFolder.Path, "backend", "GameEngineDemo.Assets", "Files");

        //Act
        var onDisk = Directory.GetFiles(files, "*", SearchOption.AllDirectories)
            .Select(path => Path.GetRelativePath(files, path).Replace(Path.DirectorySeparatorChar, '/'))
            .ToList();

        //Assert
        GameEngineDemoFileSource.FileNames.Should().BeEquivalentTo(onDisk);
        GameEngineDemoFileSource.FileNames.Should().BeInAscendingOrder(StringComparer.Ordinal);
    }

    [Fact]
    public void Every_file_name_the_frontend_asks_for_is_served()
    {
        //Arrange: every "Kenney/...", "Fonts/...", "Music/..." and "Maps/..." string in the frontend's Rust.
        var src = Path.Combine(SampleFolder.Path, "frontend", "src");
        var asked = Directory.GetFiles(src, "*.rs", SearchOption.AllDirectories)
            .SelectMany(f => Regex.Matches(File.ReadAllText(f), "\"((?:Kenney|Fonts|Music|Maps)/[^\"]+)\"").Select(m => m.Groups[1].Value))
            .Distinct()
            .ToList();

        //Act
        var missing = asked.Where(n => Source.FindFile(n) == null).ToList();

        //Assert
        asked.Should().HaveCountGreaterThan(8);
        missing.Should().BeEmpty();
    }

    [Fact]
    public void Each_copied_pack_keeps_its_licence_file_beside_it()
    {
        //Act
        var names = GameEngineDemoFileSource.FileNames;

        //Assert
        names.Should().Contain("Kenney/space-shooter-remastered/license.txt");
        names.Should().Contain("Fonts/Roboto/OFL.txt");
        names.Should().Contain("Maps/MAPS.txt");
    }
```

**Watch for.** `HaveCountGreaterThan(8)` guards the regex itself: if the prefixes changed and the
scan found nothing, "nothing missing" would pass silently.

**See also.** "Hold a file source to the game crate's manifest in a .NET test",
which checks the same promise against a Rust manifest instead of a scan of the
sources; "Test a file source's content types, ETags, seeking and refusals".

### Test a file source's content types, ETags, seeking and refusals

**Also seen in.** CodeBrix.WebPlatform/samples/SoundAndPicture tests

**When you want this.** Pin what the browser depends on: the right content type per extension
(Web Audio needs `audio/ogg`), strong ETags (no `W/`), names the platform accepts, a seekable
stream of the listed length (ranges cost one seek), and clear refusals.

**The shape.** xUnit v3 facts with SilverAssertions, Arrange/Act/Assert comments, the test
context's cancellation token on every async call. `InternalsVisibleTo` lets the tests call the
internal `ContentTypeOf`.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/tests/GameEngineDemo.Assets.Tests/GameEngineDemoFileSourceTests.cs
    [Fact]
    public void ListFiles_gives_each_kind_of_file_its_content_type_and_a_strong_etag()
    {
        //Arrange
        var expected = new Dictionary<string, string>
        {
            [".png"] = "image/png",
            [".xml"] = "application/xml",
            [".tmx"] = "application/xml",
            [".tsx"] = "application/xml",
            [".ttf"] = "font/ttf",
            [".ogg"] = "audio/ogg",
            [".txt"] = "text/plain; charset=utf-8",
        };

        foreach (var file in Source.ListFiles())
        {
            //Assert
            file.ContentType.Should().Be(expected[Path.GetExtension(file.Name)], file.Name);
            file.ETag.Should().StartWith("\"").And.EndWith("\"").And.NotStartWith("W/");
            file.Length.Should().BeGreaterThan(0);
            FileSourceFile.DescribeNameProblem(file.Name).Should().BeNull();
        }
    }

    [Fact]
    public async Task OpenReadAsync_gives_a_seekable_stream_of_the_listed_length()
    {
        //Arrange
        var file = Source.FindFile("Music/a-signal-from-the-helicopter.ogg");

        //Act
        await using var stream = await Source.OpenReadAsync(file.Name, TestContext.Current.CancellationToken);
        var start = new byte[4];
        await stream.ReadExactlyAsync(start, TestContext.Current.CancellationToken);
        stream.Seek(-16, SeekOrigin.End);

        //Assert
        stream.CanSeek.Should().BeTrue();
        stream.Length.Should().Be(file.Length);
        System.Text.Encoding.ASCII.GetString(start).Should().Be("OggS");
    }

    [Fact]
    public async Task An_unknown_name_opens_nothing_and_is_not_found()
    {
        //Act
        var stream = await Source.OpenReadAsync("Music/none.ogg", TestContext.Current.CancellationToken);

        //Assert
        stream.Should().BeNull();
        Source.FindFile("Music/none.ogg").Should().BeNull();
        Source.FindFile(null).Should().BeNull();
    }

    [Fact]
    public void A_missing_folder_is_refused_with_what_to_do()
    {
        //Act
        Action make = () => _ = new GameEngineDemoFileSource(Path.Combine(Path.GetTempPath(), "no-such-folder-" + Guid.NewGuid().ToString("N")));

        //Assert
        make.Should().Throw<InvalidOperationException>().WithMessage("*copies its files*");
    }

    [Fact]
    public void ContentTypeOf_answers_octet_stream_for_an_unknown_extension()
        => GameEngineDemoFileSource.ContentTypeOf("a.bin").Should().Be("application/octet-stream");
```

**Watch for.** `FileSourceFile.DescribeNameProblem(name)` is the platform's own name check; asking
it for every listed file catches a name the Backend library would refuse.

**See also.** "Test a file source the way the platform will use it" and "Test a
file source as a library: refusals, cancellation, concurrency, declarability"
for the same checks on the other samples' sources; "Test a file source over
HTTP: whole files, ranges, 304 and 416" for what the running backend sends.

### Start the real backend on a free port in a test and check what it sends

**When you want this.** You want to prove the file source is served as a
browser will see it - whole files, ranges, compression, conditional requests,
the standard 404 body - through a real server, not a test host.

**The shape.** An xUnit `IAsyncLifetime` fixture calls the backend's own
`Program.CreateApplication` with `--urls http://127.0.0.1:0` (a free port), an
empty temporary content root (no frontend built) and quiet logging, starts
it, and makes an `HttpClient` that decodes nothing so the test sees the
answers as sent. The test project references the backend project (which
copies the asset files beside the test assembly) and the ASP.NET Core
framework.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/tests/BrixInvaders.Api.Tests/RunningBackend.cs
public sealed class RunningBackend : IAsyncLifetime
{
    private WebApplication _app;
    private DirectoryInfo _contentRoot;

    /// <summary>The client, its base address the backend's.</summary>
    public HttpClient Client { get; private set; }

    /// <summary>The folder the backend serves the game's files from (beside the test assembly).</summary>
    public static string FilesFolder => Path.Combine(AppContext.BaseDirectory, "BrixInvaders.Assets");

    /// <inheritdoc/>
    public async ValueTask InitializeAsync()
    {
        _contentRoot = Directory.CreateTempSubdirectory("brixinvaders-api-tests-");
        _app = Program.CreateApplication(new[]
        {
            "--urls", "http://127.0.0.1:0",
            "--contentRoot", _contentRoot.FullName,
            "--Logging:LogLevel:Default", "Warning",
        });
        await _app.StartAsync(TestContext.Current.CancellationToken);
        Client = new HttpClient(new HttpClientHandler { AutomaticDecompression = System.Net.DecompressionMethods.None })
        {
            BaseAddress = new Uri(_app.Urls.First()),
        };
    }

    /// <inheritdoc/>
    public async ValueTask DisposeAsync()
    {
        Client?.Dispose();
        if (_app != null)
        {
            await _app.StopAsync();
            await _app.DisposeAsync();
        }

        _contentRoot?.Delete(true);
    }
}
```

A ranged read of a music track, and a compressed atlas document:

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/tests/BrixInvaders.Api.Tests/FileSourceServingTests.cs
    [Fact]
    public async Task An_Ogg_track_is_served_by_range_with_its_Content_Range()
    {
        //Arrange
        var bytes = File.ReadAllBytes(Path.Combine(RunningBackend.FilesFolder, Track));
        using var request = new HttpRequestMessage(HttpMethod.Get, Prefix + Track);
        request.Headers.Range = new RangeHeaderValue(1_000_000, 1_065_535);
        request.Headers.AcceptEncoding.Add(new StringWithQualityHeaderValue("br"));

        //Act
        using var answer = await _backend.Client.SendAsync(request, TestContext.Current.CancellationToken);
        var body = await answer.Content.ReadAsByteArrayAsync(TestContext.Current.CancellationToken);

        //Assert
        answer.StatusCode.Should().Be(HttpStatusCode.PartialContent);
        answer.Content.Headers.ContentType.MediaType.Should().Be("audio/ogg");
        answer.Content.Headers.ContentEncoding.Should().BeEmpty();
        answer.Content.Headers.ContentRange.ToString().Should().Be($"bytes 1000000-1065535/{bytes.Length}");
        answer.Headers.ETag.IsWeak.Should().BeFalse();
        body.Should().Equal(bytes.Skip(1_000_000).Take(65_536));
    }
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/tests/BrixInvaders.Api.Tests/FileSourceServingTests.cs
    [Fact]
    public async Task The_atlas_XML_is_served_compressed_with_a_weak_ETag_and_decodes_to_the_file()
    {
        //Arrange
        var bytes = File.ReadAllBytes(Path.Combine(RunningBackend.FilesFolder, SheetXml));
        using var request = new HttpRequestMessage(HttpMethod.Get, Prefix + SheetXml);
        request.Headers.AcceptEncoding.Add(new StringWithQualityHeaderValue("br"));

        //Act
        using var answer = await _backend.Client.SendAsync(request, TestContext.Current.CancellationToken);
        var sent = await answer.Content.ReadAsByteArrayAsync(TestContext.Current.CancellationToken);
        using var decoded = new MemoryStream();
        using (var brotli = new BrotliStream(new MemoryStream(sent), CompressionMode.Decompress))
        {
            await brotli.CopyToAsync(decoded, TestContext.Current.CancellationToken);
        }

        //Assert
        answer.StatusCode.Should().Be(HttpStatusCode.OK);
        answer.Content.Headers.ContentType.MediaType.Should().Be("application/xml");
        answer.Content.Headers.ContentEncoding.Should().Equal("br");
        answer.Headers.ETag.IsWeak.Should().BeTrue();
        answer.Headers.ETag.Tag.Should().Be(FileSourceFile.ETagFromContent(bytes));
        answer.Headers.Vary.Should().Contain("Accept-Encoding");
        sent.Length.Should().BeLessThan(bytes.Length / 2);
        decoded.ToArray().Should().Equal(bytes);
    }
```

```xml
<!-- From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/tests/BrixInvaders.Api.Tests/BrixInvaders.Api.Tests.csproj -->
  <ItemGroup>
    <FrameworkReference Include="Microsoft.AspNetCore.App" />
  </ItemGroup>

  <ItemGroup>
    <!--
      The backend, started on a free loopback port as it starts in a normal run (Program.CreateApplication), and,
      through it, the game's files copied beside the test assembly (BrixInvaders.Assets/).
    -->
    <ProjectReference Include="..\..\backend\BrixInvaders.Api\BrixInvaders.Api.csproj" />
  </ItemGroup>
```

**Watch for.**
- `AutomaticDecompression = None` is what lets the test see that a PNG is
  NOT compressed even when the client accepts Brotli, and that the XML is.
- A compressed answer carries a weak ETag (same tag value, `IsWeak` true) and
  `Vary: Accept-Encoding`; a range answer is never compressed.
- A file the source does not serve answers 404 with
  `application/problem+json` (the platform's standard body).
- The fixture is shared by the class (`IClassFixture<RunningBackend>`): one
  server per test class.

**See also.** "Test a file source over HTTP: whole files, ranges, 304 and 416"
(more tests of the same class); "Test a file source as a library: refusals,
cancellation, concurrency, declarability".

### Test a file source over HTTP: whole files, ranges, 304 and 416

**Also seen in.** GameEngineDemo and GoddessTempleDiscovery (their file sources tested without a host)

**When you want this.** The backend serves files through a declared file
source, and you want proof that the platform's serving rules hold for YOUR
files: content type, length, strong ETag, byte ranges, conditional requests.

**The shape.** Against the running backend (a real Kestrel port, no automatic
decompression): a GET with `Accept-Encoding: br, gzip` returns a picture whole,
uncompressed, with a strong ETag equal to `FileSourceFile.ETagFromContent` of
the file's bytes; a range past the end answers 416 with `bytes */<size>`; an
`If-None-Match` with that tag answers 304.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/tests/BrixInvaders.Api.Tests/FileSourceServingTests.cs
    [Fact]
    public async Task A_PNG_is_served_whole_with_its_content_type_length_and_strong_ETag()
    {
        //Arrange
        var bytes = File.ReadAllBytes(Path.Combine(RunningBackend.FilesFolder, Sheet));
        using var request = new HttpRequestMessage(HttpMethod.Get, Prefix + Sheet);
        request.Headers.AcceptEncoding.Add(new StringWithQualityHeaderValue("br"));
        request.Headers.AcceptEncoding.Add(new StringWithQualityHeaderValue("gzip"));

        //Act
        using var answer = await _backend.Client.SendAsync(request, TestContext.Current.CancellationToken);
        var body = await answer.Content.ReadAsByteArrayAsync(TestContext.Current.CancellationToken);

        //Assert
        answer.StatusCode.Should().Be(HttpStatusCode.OK);
        answer.Content.Headers.ContentType.MediaType.Should().Be("image/png");
        answer.Content.Headers.ContentEncoding.Should().BeEmpty();
        answer.Content.Headers.ContentLength.Should().Be(bytes.Length);
        answer.Headers.ETag.IsWeak.Should().BeFalse();
        answer.Headers.ETag.Tag.Should().Be(FileSourceFile.ETagFromContent(bytes));
        answer.Headers.AcceptRanges.Should().Contain("bytes");
        body.Should().Equal(bytes);
    }
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/tests/BrixInvaders.Api.Tests/FileSourceServingTests.cs
    [Fact]
    public async Task A_range_past_the_end_of_a_track_is_refused_with_its_size()
    {
        //Arrange
        var length = new FileInfo(Path.Combine(RunningBackend.FilesFolder, Track)).Length;
        using var request = new HttpRequestMessage(HttpMethod.Get, Prefix + Track);
        request.Headers.Range = new RangeHeaderValue(length, null);

        //Act
        using var answer = await _backend.Client.SendAsync(request, TestContext.Current.CancellationToken);

        //Assert
        answer.StatusCode.Should().Be(HttpStatusCode.RequestedRangeNotSatisfiable);
        answer.Content.Headers.ContentRange.ToString().Should().Be($"bytes */{length}");
    }
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/tests/BrixInvaders.Api.Tests/FileSourceServingTests.cs
    [Fact]
    public async Task A_file_the_browser_holds_is_answered_not_modified()
    {
        //Arrange
        var bytes = File.ReadAllBytes(Path.Combine(RunningBackend.FilesFolder, Sheet));
        using var request = new HttpRequestMessage(HttpMethod.Get, Prefix + Sheet);
        request.Headers.IfNoneMatch.Add(new EntityTagHeaderValue(FileSourceFile.ETagFromContent(bytes)));

        //Act
        using var answer = await _backend.Client.SendAsync(request, TestContext.Current.CancellationToken);

        //Assert
        answer.StatusCode.Should().Be(HttpStatusCode.NotModified);
    }
```

**Watch for.**
- The expected ETag is computed from the file's bytes with the platform's own
  helper, so the test does not restate the tag format.
- A compressible document (the atlas XML) is the opposite case: compressed,
  with a WEAK ETag and `Vary: Accept-Encoding` (the same file,
  `The_atlas_XML_is_served_compressed_with_a_weak_ETag_and_decodes_to_the_file`).

**See also.** "Start the real backend on a free port in a test and check what
it sends" for the fixture that starts the backend and for the range and
compressed cases.

## Backend tests: requests and validation

### Read real records from JSON fixtures the way the backend reads a request body

**When you want this.** The backend's input is produced by another program (the rules crate in
the browser). Tests should use real output, read with the same JSON settings the backend uses,
plus a small hand-made valid record to break on purpose.

**The shape.** Two fixture files written by the rules crate for seeded games of computer teams,
copied to the output folder; a static `Records` helper reads them with
`JsonSerializerDefaults.Web` (camelCase, as a platform backend reads bodies) and offers
`Small()`, a valid record of one page of each printed kind.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/tests/GoddessTempleDiscovery.Journal.Tests/Records.cs
/// <summary>
/// The two real records of the fixtures, read as the backend reads a request body (camelCase JSON, enums by name),
/// and a small valid record to break in the hostile-input tests.
/// </summary>
internal static class Records
{
    /// <summary>The JSON options of a platform backend's request bodies.</summary>
    public static readonly JsonSerializerOptions Web = new JsonSerializerOptions(JsonSerializerDefaults.Web);

    /// <summary>A whole game (seed 1913, three teams, with the final scores).</summary>
    public static FieldJournalRecord FullGame() => Read("journal-record-full-game-seed-1913.json");

    /// <summary>The first three seasons of a game (seed 2718, three teams, no scores yet).</summary>
    public static FieldJournalRecord ThreeSeasons() => Read("journal-record-three-seasons-seed-2718.json");

    /// <summary>Reads JSON as the backend does.</summary>
    /// <param name="json">The JSON text.</param>
    /// <returns>The record.</returns>
    public static FieldJournalRecord Parse(string json) => JsonSerializer.Deserialize<FieldJournalRecord>(json, Web);
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/tests/GoddessTempleDiscovery.Journal.Tests/Records.cs
    private static FieldJournalRecord Read(string file)
        => Parse(File.ReadAllText(Path.Combine(AppContext.BaseDirectory, "Fixtures", file)));
```

**Watch for.**
- The fixture JSON carries the content's real texts (typographic quotes, diacritics, cuneiform
  signs), which is the point: the validator and the PDF see what a real game sends.
- `Small()` returns a fresh object on every call, so each test can mutate its copy.

**See also.** "Test a validator with hostile input and assert the exact field paths"; "Make a
self-sufficient record for a document the backend builds" in
BLUEPRINTS-BackendGeneratedDocuments.md.

### Test a validator with hostile input and assert the exact field paths

**When you want this.** A validator guards a server against browser input. Each test breaks a
valid record in one way and asserts exactly which fields are reported - no more, no less.

**The shape.** A `Fields(record)` helper returns the problem keys; real records must pass;
theories feed bad dates, control characters and bad keys; surrogates are built in code; enums
are cast to undefined values; the wire form is checked by serialising with the web options.

**Code.**

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/tests/GoddessTempleDiscovery.Journal.Tests/FieldJournalValidatorTests.cs
    private static string[] Fields(FieldJournalRecord record) => FieldJournalValidator.Validate(record).Keys.ToArray();

    [Fact]
    public void the_records_of_real_games_pass()
    {
        //Assert
        FieldJournalValidator.Validate(Records.FullGame()).Should().BeEmpty();
        FieldJournalValidator.Validate(Records.ThreeSeasons()).Should().BeEmpty();
        FieldJournalValidator.Validate(Records.Small()).Should().BeEmpty();
    }

    [Fact]
    public void the_wire_form_names_its_fields_in_camel_case_and_its_kinds_by_name()
    {
        //Act
        var json = JsonSerializer.Serialize(Records.Small(), Records.Web);

        //Assert
        json.Should().Contain("\"teamNames\":");
        json.Should().Contain("\"kind\":\"Season\"");
        json.Should().Contain("\"effect\":\"None\"");
        json.Should().Contain("\"subHead\":");
        Records.Parse(json).Pages[1].Discovery.Cuneiform.Should().Be("\U00012239");
    }
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/tests/GoddessTempleDiscovery.Journal.Tests/FieldJournalValidatorTests.cs
    [Theory]
    [InlineData(null)]
    [InlineData("")]
    [InlineData("28/11/2026")]
    [InlineData("2026-13-01")]
    [InlineData("2026-02-30")]
    [InlineData("1899-12-31")]
    [InlineData("2026-11-28T00:00")]
    [InlineData(" 2026-11-28")]
    public void a_date_that_is_not_a_real_yyyy_mm_dd_date_is_refused(string date)
    {
        //Arrange
        var record = Records.Small();
        record.Date = date;

        //Assert
        Fields(record).Should().Equal("date");
    }
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/tests/GoddessTempleDiscovery.Journal.Tests/FieldJournalValidatorTests.cs
    [Fact]
    public void broken_surrogates_are_refused_and_whole_pairs_allowed()
    {
        //Arrange - made here, not as theory data: a lone surrogate does not survive the trip through the test runner
        var lone = Records.Small();
        lone.Pages[0].Entry.Text = "A" + '\uD800' + "B";
        lone.Pages[1].Entry.Text = "A" + '\uDC00';
        var paired = Records.Small();
        paired.Pages[0].Entry.Text = "A" + '\uD83D' + '\uDE00' + "B";

        //Assert
        Fields(lone).Should().BeEquivalentTo("pages[0].entry.text", "pages[1].entry.text");
        Fields(paired).Should().BeEmpty();
    }
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/tests/GoddessTempleDiscovery.Journal.Tests/FieldJournalValidatorTests.cs
    [Theory]
    [InlineData("../secret")]
    [InlineData("Deity-Inanna")]
    [InlineData("deity inanna")]
    [InlineData("art/deities/deity-inanna.svg")]
    public void an_art_key_that_is_not_of_the_key_form_is_refused(string key)
    {
        //Arrange
        var record = Records.Small();
        record.Pages[2].Entry.ArtKey = key;

        //Assert
        Fields(record).Should().Equal("pages[2].entry.artKey");
    }
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/tests/GoddessTempleDiscovery.Journal.Tests/FieldJournalValidatorTests.cs
    [Fact]
    public void an_unknown_kind_name_on_the_wire_is_not_read_at_all()
    {
        //Arrange
        var json = JsonSerializer.Serialize(Records.Small(), Records.Web).Replace("\"kind\":\"Tablet\"", "\"kind\":\"Treasure\"");
        Action act = () => Records.Parse(json);

        //Assert
        act.Should().Throw<JsonException>();
    }
```

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/tests/GoddessTempleDiscovery.Journal.Tests/FieldJournalValidatorTests.cs
    [Fact]
    public void the_problems_reported_stop_at_the_maximum()
    {
        //Arrange
        var record = Records.Small();
        var tablet = record.Pages[2];
        tablet.Entry.Title = "\u0001";
        record.Pages = Enumerable.Repeat(tablet, 200).ToList();

        //Act
        var problems = FieldJournalValidator.Validate(record);

        //Assert
        problems.Values.Sum(v => v.Length).Should().Be(FieldJournalValidator.MaximumProblems);
    }
```

**Watch for.**
- "A lone surrogate does not survive the trip through the test runner": build such strings in
  the test body, not as `[InlineData]`.
- `Should().Equal(...)` for one expected field (order matters, nothing extra) and
  `Should().BeEquivalentTo(...)` for several (any order).
- An unknown enum NAME fails JSON reading itself (`JsonException`), which is a different path
  from an undefined enum VALUE, which the validator reports; test both.

**See also.** "Check an untrusted record against explicit limits and report problems by field
path" in BLUEPRINTS-BackendGeneratedDocuments.md.
