//! # brixinvaders-rules
//!
//! The rules of BrixInvaders, the sample game: a pure, deterministic rules engine with no engine,
//! browser, drawing, sound or storage types in it. The game crate calls
//! [`GameSimulation::step`] once per fixed step with a [`GameInput`], reads the public state to
//! draw, and turns [`GameSimulation::events`] into sprites, sounds and particles; it never changes
//! simulation state itself. The screens around the play ([`ScreenStateMachine`]), the high-score
//! tables ([`HighScoreTable`]) and the settings rows ([`SettingsMenu`], [`GameSettings`]) are here
//! too, as data and functions.
//!
//! ## The modules
//!
//! One module per concept of the game; every module's behaviour is pinned by the crate's tests
//! (`src/tests`, one file per module or concept). The modules:
//!
//! - [`playfield`], [`hit_box`], [`random`], [`ids`], [`collision_resolver`]: the 1280 x 720
//!   world, rectangles, the seeded generator, id numbering, overlap tests.
//! - [`difficulty`] and [`difficulty_table`]: the four levels and their tuning numbers.
//! - [`sectors`] ([`sector_rules`], [`wave_script`]): sector designs, loops, wave layouts.
//! - [`formation`], [`enemies`], [`bosses`], [`projectiles`], [`hazards`], [`power_ups`],
//!   [`player`]: everything on the playfield.
//! - [`scoring`]: points, the hit chain, high-score tables.
//! - [`simulation`]: the whole rules engine, its events and [`state_hash`].
//! - [`attract`]: the attract-mode pilot.
//! - [`screens`]: the screen flow, menu input and name entry.
//! - [`settings`]: the settings rows, the stored preferences and the stored form of the
//!   high-score tables, as pure data (reading and writing the browser's storage is the game's).
//!
//! ## Words
//!
//! The game's vocabulary, in Rust casing: the player FIRES bolts (the input is `fire`), the
//! SHOOTER role fires aimed bolts, the column-fire rule fires a bolt from the lowest enemy of a
//! column, the boss's side sections are TURRETS and its fan section is the CANNON, and the bolt
//! power-ups are the SPREAD SHOT, RAPID FIRE and PIERCING LASER. Where the plain word is a Rust
//! keyword or clashes with a standard name, the name is longer: a box is a [`HitBox`], "for" is
//! `layout_for` / `for_level`, and "move" is `move_ship`.
//!
//! ## Randomness and replays
//!
//! Every random draw goes through the small [`RandomSource`] trait, and a game owns exactly one
//! source, seeded from [`GameSetup::seed`]. The crate's own [`GameRandom`] (xorshift64*, seeded
//! through SplitMix64) is the default. The same setup and the same inputs give the same game, step
//! for step, on the same build target: that is what the golden-seed tests fence.
//!
//! The golden-seed tests pin the scores and state hashes a 64-bit Linux host reaches; nothing
//! outside those tests should rely on the exact random sequence. A WebAssembly build uses Rust's
//! own implementations of `sin`, `cos`, `atan2` and `pow`, which may differ from the host's in the
//! last bit, so a run there is deterministic in itself but is not promised to match a host run.
//!
//! ## Errors
//!
//! Arguments outside their documented range (a sector below 1, a wave outside 1..6, a ship shape
//! outside 0..2, ...) are programming errors and panic; each such function says so under
//! "Panics". Parsing stored text never panics: it skips or defaults what it cannot read.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

pub mod attract;
pub mod bosses;
pub mod collision_resolver;
pub mod difficulty;
pub mod enemies;
pub mod formation;
pub mod hazards;
pub mod hit_box;
pub mod ids;
pub mod player;
pub mod playfield;
pub mod power_ups;
pub mod projectiles;
pub mod random;
pub mod scoring;
pub mod screens;
pub mod sectors;
pub mod settings;
pub mod simulation;

pub use attract::AttractPilot;
pub use bosses::{Boss, BossDamageResult, BossSection, BossSectionKind, BossState};
pub use difficulty::{difficulty_table, Difficulty, DifficultySettings};
pub use enemies::{Enemy, EnemyBehaviours, EnemyColour, EnemyRole, EnemyState, Ufo};
pub use formation::{FormationController, FormationGroup};
pub use hazards::{Meteor, MeteorField, MeteorSize};
pub use hit_box::HitBox;
pub use ids::IdSource;
pub use player::{GameInput, PlayerHitResult, PlayerShip};
pub use power_ups::{PowerUpDrop, PowerUpKind, PowerUpSystem};
pub use projectiles::{Projectile, ProjectileKind, Projectiles};
pub use random::{GameRandom, RandomSource};
pub use scoring::{HighScoreEntry, HighScoreTable, Scoring};
pub use screens::{
    GameScreen, MenuInput, NameEntry, PauseMenuItem, ScreenCommand, ScreenCommandKind,
    ScreenStateMachine, TitleMenuItem,
};
pub use sectors::{sector_rules, wave_script, SectorFeatures, WaveLayout};
pub use settings::{
    GameSettings, GamepadProfile, HighScoreRecord, InputDevice, SettingsChange, SettingsMenu,
};
pub use simulation::{
    state_hash, GameEvent, GameEventKind, GameEvents, GameSetup, GameSimulation,
    SectorNotCompleteError, StagePhase,
};

#[cfg(test)]
mod tests;
