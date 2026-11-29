//! The whole rules engine ([`GameSimulation`]), what it reports ([`GameEvent`],
//! [`GameEvents`]), how a game starts ([`GameSetup`]), where it is ([`StagePhase`]) and its
//! determinism fingerprint ([`state_hash`]).

use std::error::Error;
use std::f64::consts::PI;
use std::fmt;

use crate::bosses::{Boss, BossDamageResult, BossSectionKind, BossState};
use crate::difficulty::{difficulty_table, Difficulty, DifficultySettings};
use crate::enemies::{Enemy, EnemyBehaviours, EnemyColour, EnemyRole, EnemyState, Ufo};
use crate::formation::FormationController;
use crate::hazards::{MeteorField, MeteorSize};
use crate::ids::IdSource;
use crate::player::{GameInput, PlayerHitResult, PlayerShip};
use crate::power_ups::{PowerUpKind, PowerUpSystem};
use crate::projectiles::{Projectile, Projectiles};
use crate::random::{GameRandom, RandomSource};
use crate::scoring::Scoring;
use crate::sectors::{sector_rules, wave_script, SectorFeatures};

/// Everything the simulation reports to the game (sprites, sounds, particles, HUD flashes). Each
/// variant says which [`GameEvent`] fields it fills.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GameEventKind {
    /// A wave's formation appeared. Value = wave number.
    WaveStarted,
    /// The last enemy of a wave died. Value = wave number.
    WaveCleared,
    /// The sector's boss is gone and the sector bonus is paid. Value = sector number.
    SectorCleared,
    /// Bonus points were awarded outside a kill (sector bonus, surplus power-ups). Points =
    /// amount.
    BonusAwarded,
    /// The player fired. Value = number of bolts in the volley. X/Y = ship position.
    PlayerFired,
    /// An enemy (or boss section) fired bolts. X/Y = muzzle; value = bolts in a boss
    /// fan.
    EnemyFired,
    /// A homing missile was launched. X/Y = launch point.
    MissileLaunched,
    /// The player used a bomb. X/Y = ship position.
    BombDetonated,
    /// A shielded enemy lost its shield. X/Y, role, colour describe it.
    EnemyShieldBroken,
    /// An enemy was destroyed. X/Y, role, colour, points (awarded, all multipliers applied).
    EnemyDestroyed,
    /// A diver left the formation. X/Y = start of the dive.
    DiverLaunched,
    /// The formation took a sideways step. Value = march note 0..3 (cycles).
    FormationStepped,
    /// The formation reached an edge and dropped a row.
    FormationDropped,
    /// The formation reached the player's line: a life is lost and the formation is pushed back
    /// up.
    FormationLanded,
    /// The player's hull took a hit. Value = hull remaining (1 or 2).
    PlayerHit,
    /// The shield bubble absorbed a hit. Value = shield strength remaining.
    ShieldAbsorbed,
    /// The player's ship was destroyed. Value = lives remaining. X/Y = ship position.
    PlayerDestroyed,
    /// The player's ship respawned (invulnerable for a while). X/Y = ship position.
    PlayerRespawned,
    /// No lives left. Points = final score.
    GameOver,
    /// A power-up dropped. Power-up, X/Y.
    PowerUpDropped,
    /// The player collected a power-up. Power-up, X/Y.
    PowerUpCollected,
    /// An active timed power-up ran out. Power-up.
    PowerUpExpired,
    /// A dropped power-up timed out or fell off the bottom uncollected. Power-up, X/Y.
    PowerUpLost,
    /// The UFO appeared. Value = direction (+1 right, -1 left).
    UfoAppeared,
    /// The UFO was shot. X/Y, points.
    UfoDestroyed,
    /// The UFO left the playfield.
    UfoEscaped,
    /// A homing missile was shot down. X/Y, points.
    MissileDestroyed,
    /// A homing missile ran out of fuel. X/Y.
    MissileExpired,
    /// A meteor shower began between waves.
    MeteorShowerStarted,
    /// The meteor shower ended.
    MeteorShowerEnded,
    /// A big meteor was hit but not destroyed. X/Y.
    MeteorHit,
    /// A meteor was destroyed. X/Y, points, value = 1 big / 0 small.
    MeteorDestroyed,
    /// A player shot missed and the chain reset. Value = the chain length that was lost.
    ChainBroken,
    /// The chain multiplier changed. Value = new multiplier (1..5).
    ChainMultiplierChanged,
    /// The boss warning starts. Value = sector number.
    BossIncoming,
    /// The boss entered the playfield. X/Y, value = design.
    BossAppeared,
    /// A boss section was hit. X/Y = the section. Value = 1 when armour absorbed the hit, else 0.
    BossHit,
    /// The boss switched attack phase. Value = new phase (2 or 3).
    BossPhaseChanged,
    /// A boss section was destroyed. Section, value = section index, X/Y, points.
    BossSectionDestroyed,
    /// The boss was defeated. X/Y, points, value = design.
    BossDefeated,
}

impl GameEventKind {
    /// Every kind, in declaration order (added for the browser game: its sound table is checked
    /// against every kind).
    pub const ALL: [GameEventKind; 40] = [
        GameEventKind::WaveStarted,
        GameEventKind::WaveCleared,
        GameEventKind::SectorCleared,
        GameEventKind::BonusAwarded,
        GameEventKind::PlayerFired,
        GameEventKind::EnemyFired,
        GameEventKind::MissileLaunched,
        GameEventKind::BombDetonated,
        GameEventKind::EnemyShieldBroken,
        GameEventKind::EnemyDestroyed,
        GameEventKind::DiverLaunched,
        GameEventKind::FormationStepped,
        GameEventKind::FormationDropped,
        GameEventKind::FormationLanded,
        GameEventKind::PlayerHit,
        GameEventKind::ShieldAbsorbed,
        GameEventKind::PlayerDestroyed,
        GameEventKind::PlayerRespawned,
        GameEventKind::GameOver,
        GameEventKind::PowerUpDropped,
        GameEventKind::PowerUpCollected,
        GameEventKind::PowerUpExpired,
        GameEventKind::PowerUpLost,
        GameEventKind::UfoAppeared,
        GameEventKind::UfoDestroyed,
        GameEventKind::UfoEscaped,
        GameEventKind::MissileDestroyed,
        GameEventKind::MissileExpired,
        GameEventKind::MeteorShowerStarted,
        GameEventKind::MeteorShowerEnded,
        GameEventKind::MeteorHit,
        GameEventKind::MeteorDestroyed,
        GameEventKind::ChainBroken,
        GameEventKind::ChainMultiplierChanged,
        GameEventKind::BossIncoming,
        GameEventKind::BossAppeared,
        GameEventKind::BossHit,
        GameEventKind::BossPhaseChanged,
        GameEventKind::BossSectionDestroyed,
        GameEventKind::BossDefeated,
    ];
}

/// One thing that happened during a simulation step. Which fields mean something depends on
/// [`Self::kind`] (see the [`GameEventKind`] variants); the others keep their defaults.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GameEvent {
    /// What happened.
    pub kind: GameEventKind,
    /// World x.
    pub x: f64,
    /// World y.
    pub y: f64,
    /// Points awarded (all multipliers applied).
    pub points: i64,
    /// Kind-specific integer.
    pub value: i32,
    /// Enemy role.
    pub role: EnemyRole,
    /// Enemy colour.
    pub colour: EnemyColour,
    /// Power-up kind.
    pub power_up: PowerUpKind,
    /// Boss section kind.
    pub section: BossSectionKind,
}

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

    /// The same event with a value.
    pub fn with_value(self, value: i32) -> Self {
        Self { value, ..self }
    }

    /// The same event with an enemy role.
    pub fn with_role(self, role: EnemyRole) -> Self {
        Self { role, ..self }
    }

    /// The same event with an enemy colour.
    pub fn with_colour(self, colour: EnemyColour) -> Self {
        Self { colour, ..self }
    }

    /// The same event with a power-up kind.
    pub fn with_power_up(self, power_up: PowerUpKind) -> Self {
        Self { power_up, ..self }
    }

    /// The same event with a boss section kind.
    pub fn with_section(self, section: BossSectionKind) -> Self {
        Self { section, ..self }
    }
}

impl fmt::Display for GameEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:?}(x={}, y={}, points={}, value={})",
            self.kind,
            one_decimal(self.x),
            one_decimal(self.y),
            self.points,
            self.value
        )
    }
}

/// A number with at most one decimal and no trailing ".0" ("12", "12.5").
fn one_decimal(value: f64) -> String {
    let rounded = (value * 10.0).round() / 10.0;
    if rounded == rounded.trunc() {
        format!("{}", rounded as i64)
    } else {
        format!("{rounded:.1}")
    }
}

/// The events of the most recent simulation step. Cleared at the start of every step.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GameEvents {
    items: Vec<GameEvent>,
}

impl GameEvents {
    /// Creates an empty list.
    pub fn new() -> Self {
        Self::default()
    }

    /// The events, in the order they happened.
    pub fn items(&self) -> &[GameEvent] {
        &self.items
    }

    /// Iterates over the events in order.
    pub fn iter(&self) -> std::slice::Iter<'_, GameEvent> {
        self.items.iter()
    }

    /// Number of events.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// True when nothing happened.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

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

    pub(crate) fn add_kind(&mut self, kind: GameEventKind) {
        self.items.push(GameEvent::new(kind));
    }

    pub(crate) fn clear(&mut self) {
        self.items.clear();
    }
}

impl std::ops::Index<usize> for GameEvents {
    type Output = GameEvent;

    fn index(&self, index: usize) -> &GameEvent {
        &self.items[index]
    }
}

impl<'a> IntoIterator for &'a GameEvents {
    type Item = &'a GameEvent;
    type IntoIter = std::slice::Iter<'a, GameEvent>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.iter()
    }
}

/// Everything needed to start a game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GameSetup {
    difficulty: Difficulty,
    start_sector: i32,
    seed: i32,
    ship_shape: i32,
    ship_colour: i32,
}

impl GameSetup {
    /// Number of selectable ship shapes.
    pub const SHIP_SHAPE_COUNT: i32 = 3;

    /// Number of selectable ship colours.
    pub const SHIP_COLOUR_COUNT: i32 = 4;

    /// A setup with everything given.
    ///
    /// # Panics
    ///
    /// When `start_sector` is below 1, `ship_shape` is not 0..2 or `ship_colour` is not 0..3.
    pub fn new(difficulty: Difficulty, start_sector: i32, seed: i32, ship_shape: i32, ship_colour: i32) -> Self {
        assert!(start_sector >= 1, "GameSetup: sectors start at 1, was {start_sector}");
        assert!(
            (0..Self::SHIP_SHAPE_COUNT).contains(&ship_shape),
            "GameSetup: the ship shape must be 0..2, was {ship_shape}"
        );
        assert!(
            (0..Self::SHIP_COLOUR_COUNT).contains(&ship_colour),
            "GameSetup: the ship colour must be 0..3, was {ship_colour}"
        );
        Self { difficulty, start_sector, seed, ship_shape, ship_colour }
    }

    /// A setup with the defaults: sector 1, seed 1, ship shape 0, colour 0.
    pub fn for_difficulty(difficulty: Difficulty) -> Self {
        Self::new(difficulty, 1, 1, 0, 0)
    }

    /// Difficulty level.
    pub fn difficulty(&self) -> Difficulty {
        self.difficulty
    }

    /// First sector.
    pub fn start_sector(&self) -> i32 {
        self.start_sector
    }

    /// Random seed.
    pub fn seed(&self) -> i32 {
        self.seed
    }

    /// Cosmetic ship shape, 0..2.
    pub fn ship_shape(&self) -> i32 {
        self.ship_shape
    }

    /// Cosmetic ship colour, 0..3.
    pub fn ship_colour(&self) -> i32 {
        self.ship_colour
    }
}

/// Where the simulation is within a sector.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum StagePhase {
    /// A wave's formation is on screen but not yet stepping or firing ("WAVE n" banner).
    #[default]
    WaveIntro = 0,
    /// The wave is being played.
    WaveActive = 1,
    /// Between waves (a meteor shower in sector designs 3..5).
    WaveIntermission = 2,
    /// The boss warning before the boss enters.
    BossWarning = 3,
    /// The boss fight.
    BossFight = 4,
    /// The sector is clear; the simulation idles until [`GameSimulation::begin_next_sector`].
    SectorComplete = 5,
    /// No lives left; the simulation is frozen.
    GameOver = 6,
}

/// [`GameSimulation::begin_next_sector`] was called before the sector was complete.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SectorNotCompleteError;

impl fmt::Display for SectorNotCompleteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the sector is not complete")
    }
}

impl Error for SectorNotCompleteError {}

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
        hash.int(i64::from(simulation.scoring.chain_count()));
        let player = &simulation.player;
        hash.int(i64::from(player.lives));
        hash.int(i64::from(player.hull));
        hash.int(i64::from(player.bombs));
        hash.int(i64::from(player.shield_strength));
        hash.int(i64::from(player.present));
        hash.real(player.x);
        for enemy in simulation.enemies() {
            if !enemy.is_alive() {
                continue;
            }
            hash.int(i64::from(enemy.id));
            hash.int(i64::from(enemy.health));
            hash.int(enemy.state as i64);
            hash.real(enemy.x);
            hash.real(enemy.y);
        }
        hash.projectiles(&simulation.projectiles.player_bolts);
        hash.projectiles(&simulation.projectiles.enemy_bolts);
        hash.projectiles(&simulation.projectiles.missiles);
        for meteor in &simulation.meteors.meteors {
            hash.int(i64::from(meteor.id));
            hash.int(i64::from(meteor.health));
            hash.real(meteor.x);
            hash.real(meteor.y);
        }
        for drop in &simulation.power_ups.drops {
            hash.int(i64::from(drop.id));
            hash.int(drop.kind as i64);
            hash.real(drop.y);
        }
        for (kind, seconds) in simulation.power_ups.active_timers() {
            hash.int(kind as i64);
            hash.real(seconds * 1000.0);
        }
        if let Some(ufo) = &simulation.ufo {
            hash.int(i64::from(ufo.id));
            hash.real(ufo.x);
        }
        if let Some(boss) = &simulation.boss {
            hash.int(boss.state() as i64);
            hash.int(i64::from(boss.phase()));
            hash.real(boss.x());
            hash.real(boss.y());
            for section in boss.sections() {
                hash.int(i64::from(section.health));
            }
        }
        hash.0
    }

    struct Hasher(u64);

    impl Hasher {
        fn projectiles(&mut self, projectiles: &[Projectile]) {
            for projectile in projectiles {
                self.int(i64::from(projectile.id));
                self.real(projectile.x);
                self.real(projectile.y);
            }
        }

        /// A real number, rounded half to even (as the desktop rules round) to a whole number.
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
    }
}

/// The whole rules engine. Advance it with [`Self::step`] at the fixed step
/// ([`crate::playfield::FIXED_STEP`]); read its public state to draw; turn [`Self::events`]
/// (cleared at the start of every step) into sprites, sounds and particles. Deterministic: the
/// same [`GameSetup`] and the same inputs give the same game.
///
/// `R` is the random source; the default is the crate's own [`GameRandom`], seeded from the
/// setup. A simulation can be cloned (a saved copy to go back to) when its source can.
#[derive(Clone, Debug)]
pub struct GameSimulation<R: RandomSource = GameRandom> {
    setup: GameSetup,
    settings: DifficultySettings,
    pub(crate) random: R,
    pub(crate) ids: IdSource,
    pub(crate) events: GameEvents,
    pub(crate) player: PlayerShip,
    pub(crate) scoring: Scoring,
    pub(crate) power_ups: PowerUpSystem,
    pub(crate) projectiles: Projectiles,
    pub(crate) meteors: MeteorField,
    pub(crate) formation: Option<FormationController>,
    pub(crate) behaviours: EnemyBehaviours,
    pub(crate) ufo: Option<Ufo>,
    pub(crate) boss: Option<Boss>,
    sector: i32,
    wave: i32,
    phase: StagePhase,
    phase_time_left: f64,
    time: f64,
    step_count: i64,
    bomb_held: bool,
    ufo_timer: f64,
}

impl GameSimulation<GameRandom> {
    /// Creates a new game at the setup's start sector (the wave 1 intro), with a [`GameRandom`]
    /// seeded from the setup.
    pub fn new(setup: GameSetup) -> Self {
        Self::with_random(setup, GameRandom::new(setup.seed()))
    }
}

impl<R: RandomSource> GameSimulation<R> {
    /// Seconds of the "WAVE n" intro before the formation starts moving.
    pub const WAVE_INTRO_DURATION: f64 = 2.0;

    /// Seconds between waves when there is no meteor shower.
    pub const INTERMISSION_DURATION: f64 = 2.0;

    /// Seconds of the boss warning.
    pub const BOSS_WARNING_DURATION: f64 = 3.0;

    /// Shortest seconds between UFO appearances.
    pub const UFO_MIN_INTERVAL: f64 = 16.0;

    /// Longest seconds between UFO appearances.
    pub const UFO_MAX_INTERVAL: f64 = 24.0;

    /// Spread-shot fan angles in degrees from straight up.
    pub const SPREAD_ANGLE_DEGREES: f64 = 12.0;

    /// Creates a new game at the setup's start sector with a random source of the caller's (the
    /// setup's seed is then only a record; the source decides every draw).
    pub fn with_random(setup: GameSetup, random: R) -> Self {
        let settings = *difficulty_table::for_level(setup.difficulty());
        let mut simulation = Self {
            setup,
            settings,
            random,
            ids: IdSource::new(),
            events: GameEvents::new(),
            player: PlayerShip::new(settings.lives, settings.starting_bombs),
            scoring: Scoring::new(settings.score_multiplier_percent),
            power_ups: PowerUpSystem::new(),
            projectiles: Projectiles::new(),
            meteors: MeteorField::new(),
            formation: None,
            behaviours: EnemyBehaviours::new(&settings, setup.start_sector()),
            ufo: None,
            boss: None,
            sector: setup.start_sector(),
            wave: 1,
            phase: StagePhase::WaveIntro,
            phase_time_left: 0.0,
            time: 0.0,
            step_count: 0,
            bomb_held: false,
            ufo_timer: 0.0,
        };
        simulation.begin_sector();
        simulation
    }

    /// The setup the game started with.
    pub fn setup(&self) -> &GameSetup {
        &self.setup
    }

    /// The difficulty settings.
    pub fn settings(&self) -> &DifficultySettings {
        &self.settings
    }

    /// Events of the most recent step.
    pub fn events(&self) -> &GameEvents {
        &self.events
    }

    /// The player's ship.
    pub fn player(&self) -> &PlayerShip {
        &self.player
    }

    /// Score, chain and multipliers.
    pub fn scoring(&self) -> &Scoring {
        &self.scoring
    }

    /// Power-up drops and active timers.
    pub fn power_ups(&self) -> &PowerUpSystem {
        &self.power_ups
    }

    /// Projectiles in flight.
    pub fn projectiles(&self) -> &Projectiles {
        &self.projectiles
    }

    /// Meteor showers and meteors.
    pub fn meteors(&self) -> &MeteorField {
        &self.meteors
    }

    /// The current wave's formation, or `None` during the boss warning and fight and after the
    /// sector.
    pub fn formation(&self) -> Option<&FormationController> {
        self.formation.as_ref()
    }

    /// The current wave's enemies (alive or not; skip the dead ones), or an empty slice.
    pub fn enemies(&self) -> &[Enemy] {
        self.formation.as_ref().map_or(&[], |formation| formation.enemies())
    }

    /// The UFO, or `None`.
    pub fn ufo(&self) -> Option<&Ufo> {
        self.ufo.as_ref()
    }

    /// The boss, or `None` outside the boss fight.
    pub fn boss(&self) -> Option<&Boss> {
        self.boss.as_ref()
    }

    /// The enemy behaviours of the current sector (their intervals, speeds and caps).
    pub fn behaviours(&self) -> &EnemyBehaviours {
        &self.behaviours
    }

    /// Current sector, 1 or more.
    pub fn sector(&self) -> i32 {
        self.sector
    }

    /// Current wave, 1..6 (6 during the boss).
    pub fn wave(&self) -> i32 {
        self.wave
    }

    /// Where the simulation is within the sector.
    pub fn phase(&self) -> StagePhase {
        self.phase
    }

    /// Seconds left in a timed phase (intro, intermission, boss warning), else 0.
    pub fn phase_time_left(&self) -> f64 {
        self.phase_time_left
    }

    /// Simulated seconds since the start.
    pub fn time(&self) -> f64 {
        self.time
    }

    /// Steps taken since the start.
    pub fn step_count(&self) -> i64 {
        self.step_count
    }

    /// Current score.
    pub fn score(&self) -> i64 {
        self.scoring.score()
    }

    /// True once the last life is gone.
    pub fn is_game_over(&self) -> bool {
        self.phase == StagePhase::GameOver
    }

    /// The sector's active features.
    pub fn features(&self) -> SectorFeatures {
        sector_rules::features_of(self.sector)
    }

    /// Advances the game by `dt` seconds (call it with [`crate::playfield::FIXED_STEP`]). Does
    /// nothing after game over or for a step that is not positive.
    pub fn step(&mut self, dt: f64, input: GameInput) {
        self.events.clear();
        if self.phase == StagePhase::GameOver || dt <= 0.0 || dt.is_nan() {
            return;
        }
        self.time += dt;
        self.step_count += 1;
        let bomb_pressed = input.bomb() && !self.bomb_held;
        self.bomb_held = input.bomb();
        self.player.update(dt, &mut self.events);
        self.player.move_ship(input.move_axis(), dt, self.power_ups.is_active(PowerUpKind::SpeedBoost));
        if self.phase != StagePhase::SectorComplete {
            if input.fire() {
                self.try_fire();
            }
            if bomb_pressed {
                self.try_bomb();
            }
        }
        self.update_stage(dt);
        self.update_ufo(dt);
        self.meteors.update(dt, &mut self.random, sector_rules::speed_scale(self.sector), &mut self.ids, &mut self.events);
        self.power_ups.update(dt, &mut self.events);
        let misses = self.projectiles.update(dt, self.player.x, self.player.y(), &mut self.events);
        for _ in 0..misses {
            self.scoring.register_miss(&mut self.events);
        }
        self.resolve_player_fire();
        self.resolve_hazards_on_player();
        self.power_ups.collect_touching(&mut self.player, &mut self.scoring, &mut self.events);
        self.check_landing();
        self.check_progress();
        self.check_game_over();
    }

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

    /// A hash of the public state (see [`state_hash`]), for determinism checks and replays.
    pub fn compute_state_hash(&self) -> u64 {
        state_hash::compute(self)
    }

    /// The simulation's random source.
    pub fn random(&self) -> &R {
        &self.random
    }

    #[cfg(test)]
    pub(crate) fn next_id(&mut self) -> i32 {
        self.ids.next_id()
    }

    #[cfg(test)]
    pub(crate) fn force_wave_cleared(&mut self) {
        if let Some(formation) = &mut self.formation {
            for enemy in &mut formation.enemies {
                enemy.health = 0;
            }
        }
    }

    fn begin_sector(&mut self) {
        self.wave = 1;
        self.behaviours = EnemyBehaviours::new(&self.settings, self.sector);
        self.projectiles.clear();
        self.power_ups.clear_drops();
        self.meteors.clear_all();
        self.ufo = None;
        self.boss = None;
        self.ufo_timer = self.random.next_double_in(Self::UFO_MIN_INTERVAL, Self::UFO_MAX_INTERVAL);
        self.start_wave();
    }

    fn start_wave(&mut self) {
        let mut formation =
            FormationController::new(wave_script::layout_for(self.sector, self.wave), &self.settings, &mut self.ids);
        self.behaviours.start_wave(&mut formation.enemies, &mut self.random);
        self.formation = Some(formation);
        self.set_phase(StagePhase::WaveIntro, Self::WAVE_INTRO_DURATION);
        self.events.add(GameEvent::new(GameEventKind::WaveStarted).with_value(self.wave));
    }

    fn set_phase(&mut self, phase: StagePhase, duration: f64) {
        self.phase = phase;
        self.phase_time_left = duration;
    }

    fn update_stage(&mut self, dt: f64) {
        if self.phase_time_left > 0.0 {
            self.phase_time_left = (self.phase_time_left - dt).max(0.0);
        }
        match self.phase {
            StagePhase::WaveIntro => {
                if self.phase_time_left <= 0.0 {
                    self.set_phase(StagePhase::WaveActive, 0.0);
                }
            }
            StagePhase::WaveActive => {
                if let Some(formation) = &mut self.formation {
                    formation.update(dt, &mut self.events);
                    self.behaviours.update(
                        dt,
                        formation,
                        &self.player,
                        &mut self.projectiles,
                        &mut self.ids,
                        &mut self.events,
                        &mut self.random,
                    );
                }
            }
            StagePhase::WaveIntermission => {
                if self.phase_time_left <= 0.0 {
                    self.wave += 1;
                    self.start_wave();
                }
            }
            StagePhase::BossWarning => {
                if self.phase_time_left <= 0.0 {
                    let boss = Boss::create(self.sector, &self.settings, &mut self.ids);
                    let appeared = GameEvent::new(GameEventKind::BossAppeared).at(boss.x(), boss.y()).with_value(boss.design());
                    self.boss = Some(boss);
                    self.set_phase(StagePhase::BossFight, 0.0);
                    self.events.add(appeared);
                }
            }
            StagePhase::BossFight => {
                if let Some(boss) = &mut self.boss {
                    boss.update(dt, &self.player, &mut self.projectiles, &mut self.ids, &mut self.events);
                }
            }
            StagePhase::SectorComplete | StagePhase::GameOver => {}
        }
    }

    fn update_ufo(&mut self, dt: f64) {
        if let Some(ufo) = &mut self.ufo {
            ufo.x += f64::from(ufo.direction) * Ufo::SPEED * dt;
            if ufo.has_escaped() {
                self.ufo = None;
                self.events.add_kind(GameEventKind::UfoEscaped);
            }
            return;
        }
        if self.phase != StagePhase::WaveActive || !self.features().contains(SectorFeatures::UFO) {
            return;
        }
        self.ufo_timer -= dt;
        if self.ufo_timer <= 0.0 {
            self.ufo_timer = self.random.next_double_in(Self::UFO_MIN_INTERVAL, Self::UFO_MAX_INTERVAL);
            let direction = if self.random.next_int(2) == 0 { 1 } else { -1 };
            let id = self.ids.next_id();
            let points = Scoring::ufo_points(self.random.next_int(Scoring::UFO_VALUE_COUNT), self.sector);
            let ufo = Ufo::new(id, direction, points);
            self.events.add(GameEvent::new(GameEventKind::UfoAppeared).at(ufo.x, ufo.y).with_value(direction));
            self.ufo = Some(ufo);
        }
    }

    fn try_fire(&mut self) {
        if !self.player.can_fire() {
            return;
        }
        self.player.fire_cooldown = if self.power_ups.is_active(PowerUpKind::RapidFire) {
            PlayerShip::RAPID_FIRE_INTERVAL
        } else {
            PlayerShip::FIRE_INTERVAL
        };
        let piercing = self.power_ups.is_active(PowerUpKind::PiercingLaser);
        let y = PlayerShip::LINE_Y - (PlayerShip::HEIGHT / 2.0) - (Projectile::PLAYER_BOLT_HEIGHT / 2.0);
        let x = self.player.x;
        if self.power_ups.is_active(PowerUpKind::SpreadShot) {
            for degrees in [-Self::SPREAD_ANGLE_DEGREES, 0.0, Self::SPREAD_ANGLE_DEGREES] {
                let radians = degrees * PI / 180.0;
                let id = self.ids.next_id();
                self.projectiles.add_player_bolt(
                    id,
                    x,
                    y,
                    radians.sin() * Projectiles::PLAYER_BOLT_SPEED,
                    -radians.cos() * Projectiles::PLAYER_BOLT_SPEED,
                    piercing,
                );
            }
            self.events.add(GameEvent::new(GameEventKind::PlayerFired).at(x, y).with_value(3));
        } else {
            let id = self.ids.next_id();
            self.projectiles.add_player_bolt(id, x, y, 0.0, -Projectiles::PLAYER_BOLT_SPEED, piercing);
            self.events.add(GameEvent::new(GameEventKind::PlayerFired).at(x, y).with_value(1));
        }
    }

    fn try_bomb(&mut self) {
        if !self.player.present || self.player.bombs <= 0 {
            return;
        }
        self.player.bombs -= 1;
        self.events.add(GameEvent::new(GameEventKind::BombDetonated).at(self.player.x, self.player.y()));
        self.projectiles.clear_enemy_fire();
        self.meteors.clear_all();
        if self.formation.is_some() && (self.phase == StagePhase::WaveActive || self.phase == StagePhase::WaveIntro) {
            let count = self.enemies().len();
            for index in 0..count {
                if self.enemies()[index].is_alive() {
                    self.damage_enemy(index);
                }
            }
        }
        if let Some(count) = self.boss.as_ref().map(|boss| boss.sections.len()) {
            for index in 0..count {
                self.damage_boss(index, Boss::BOMB_DAMAGE);
            }
        }
    }

    fn damage_enemy(&mut self, index: usize) {
        let sector = self.sector;
        let drop_percent = self.settings.power_up_drop_percent;
        let Some(formation) = &mut self.formation else {
            return;
        };
        let enemy = &mut formation.enemies[index];
        if enemy.has_shield() {
            enemy.health -= 1;
            self.events.add(
                GameEvent::new(GameEventKind::EnemyShieldBroken)
                    .at(enemy.x, enemy.y)
                    .with_role(enemy.role)
                    .with_colour(enemy.colour),
            );
            return;
        }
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
        let id = self.ids.next_id();
        self.power_ups.try_drop(x, y, drop_percent, &mut self.random, id, &mut self.events);
    }

    fn damage_boss(&mut self, section_index: usize, damage: i32) {
        let sector = self.sector;
        let Some(boss) = &mut self.boss else {
            return;
        };
        match boss.apply_damage(section_index, damage, &mut self.events) {
            BossDamageResult::SectionDestroyed => {
                let section = &boss.sections[section_index];
                let hit_box = boss.box_of(section);
                let points = self.scoring.award(Scoring::BOSS_SECTION_POINTS);
                self.events.add(
                    GameEvent::new(GameEventKind::BossSectionDestroyed)
                        .at(hit_box.center_x, hit_box.center_y)
                        .with_points(points)
                        .with_value(section.index as i32)
                        .with_section(section.kind),
                );
            }
            BossDamageResult::Defeated => {
                let points = self.scoring.award(Scoring::boss_defeat_points(sector));
                self.events.add(
                    GameEvent::new(GameEventKind::BossDefeated)
                        .at(boss.x(), boss.y())
                        .with_points(points)
                        .with_value(boss.design()),
                );
            }
            BossDamageResult::Ignored | BossDamageResult::Armoured | BossDamageResult::Damaged => {}
        }
    }

    fn resolve_player_fire(&mut self) {
        for bolt_index in 0..self.projectiles.player_bolts.len() {
            if !self.projectiles.player_bolts[bolt_index].alive {
                continue;
            }
            let bolt_box = self.projectiles.player_bolts[bolt_index].hit_box();

            for enemy_index in 0..self.enemies().len() {
                let enemy = &self.enemies()[enemy_index];
                let (enemy_id, enemy_alive, enemy_box) = (enemy.id, enemy.is_alive(), enemy.hit_box());
                let bolt = &self.projectiles.player_bolts[bolt_index];
                if bolt.alive && enemy_alive && !bolt.has_hit_target(enemy_id) && bolt_box.intersects(enemy_box) {
                    self.register_bolt_hit(bolt_index, enemy_id);
                    self.damage_enemy(enemy_index);
                }
            }

            let section_count = self.boss.as_ref().map_or(0, |boss| boss.sections.len());
            for section_index in 0..section_count {
                let Some(boss) = &self.boss else {
                    break;
                };
                let section = &boss.sections[section_index];
                let bolt = &self.projectiles.player_bolts[bolt_index];
                if bolt.alive
                    && !section.is_destroyed()
                    && !bolt.has_hit_target(section.id)
                    && bolt_box.intersects(boss.box_of(section))
                    && boss.state() != BossState::Dying
                    && boss.state() != BossState::Gone
                {
                    let armoured = boss.state() == BossState::Entering
                        || (section.kind == BossSectionKind::Core && boss.is_core_armoured());
                    let section_id = section.id;
                    self.register_bolt_hit(bolt_index, section_id);
                    if armoured {
                        self.projectiles.player_bolts[bolt_index].alive = false;
                    }
                    self.damage_boss(section_index, 1);
                }
            }

            if let Some(ufo) = &self.ufo {
                let bolt = &self.projectiles.player_bolts[bolt_index];
                if bolt.alive && !bolt.has_hit_target(ufo.id) && bolt_box.intersects(ufo.hit_box()) {
                    let (ufo_id, ufo_x, ufo_y, ufo_points) = (ufo.id, ufo.x, ufo.y, ufo.points);
                    self.register_bolt_hit(bolt_index, ufo_id);
                    let points = self.scoring.award(ufo_points);
                    self.events.add(GameEvent::new(GameEventKind::UfoDestroyed).at(ufo_x, ufo_y).with_points(points));
                    let kind = PowerUpSystem::choose_kind(&mut self.random);
                    let id = self.ids.next_id();
                    self.power_ups.spawn(kind, ufo_x, ufo_y, id, &mut self.events);
                    self.ufo = None;
                }
            }

            for missile_index in 0..self.projectiles.missiles.len() {
                let missile = &self.projectiles.missiles[missile_index];
                if self.projectiles.player_bolts[bolt_index].alive && missile.alive && bolt_box.intersects(missile.hit_box()) {
                    let (missile_id, missile_x, missile_y) = (missile.id, missile.x, missile.y);
                    self.register_bolt_hit(bolt_index, missile_id);
                    self.projectiles.missiles[missile_index].alive = false;
                    let points = self.scoring.award(Scoring::MISSILE_POINTS);
                    self.events
                        .add(GameEvent::new(GameEventKind::MissileDestroyed).at(missile_x, missile_y).with_points(points));
                }
            }

            for meteor_index in 0..self.meteors.meteors.len() {
                let meteor = &self.meteors.meteors[meteor_index];
                let bolt = &self.projectiles.player_bolts[bolt_index];
                if bolt.alive && meteor.alive && !bolt.has_hit_target(meteor.id) && bolt_box.intersects(meteor.hit_box()) {
                    let meteor_id = meteor.id;
                    self.register_bolt_hit(bolt_index, meteor_id);
                    let meteor = &mut self.meteors.meteors[meteor_index];
                    meteor.health -= 1;
                    if meteor.health > 0 {
                        self.events.add(GameEvent::new(GameEventKind::MeteorHit).at(meteor.x, meteor.y));
                    } else {
                        meteor.alive = false;
                        let big = meteor.size == MeteorSize::Big;
                        let (x, y) = (meteor.x, meteor.y);
                        let points =
                            self.scoring.award(if big { Scoring::BIG_METEOR_POINTS } else { Scoring::SMALL_METEOR_POINTS });
                        self.events.add(
                            GameEvent::new(GameEventKind::MeteorDestroyed)
                                .at(x, y)
                                .with_points(points)
                                .with_value(i32::from(big)),
                        );
                    }
                }
            }
        }
        self.projectiles.remove_dead();
        self.meteors.remove_dead();
    }

    fn register_bolt_hit(&mut self, bolt_index: usize, target_id: i32) {
        let bolt = &mut self.projectiles.player_bolts[bolt_index];
        bolt.record_hit(target_id);
        if !bolt.piercing {
            bolt.alive = false;
        }
        self.scoring.register_hit(&mut self.events);
    }

    fn resolve_hazards_on_player(&mut self) {
        if !self.player.present {
            return;
        }
        for bolt in &mut self.projectiles.enemy_bolts {
            if self.player.present
                && bolt.alive
                && bolt.hit_box().intersects(self.player.hit_box())
                && self.player.apply_hit(&mut self.events) != PlayerHitResult::Ignored
            {
                bolt.alive = false;
            }
        }
        for missile in &mut self.projectiles.missiles {
            if self.player.present
                && missile.alive
                && missile.hit_box().intersects(self.player.hit_box())
                && self.player.apply_hit(&mut self.events) != PlayerHitResult::Ignored
            {
                missile.alive = false;
            }
        }
        for meteor in &mut self.meteors.meteors {
            if self.player.present
                && meteor.alive
                && meteor.hit_box().intersects(self.player.hit_box())
                && self.player.apply_hit(&mut self.events) != PlayerHitResult::Ignored
            {
                meteor.alive = false;
            }
        }
        if let Some(formation) = &mut self.formation {
            for enemy in &mut formation.enemies {
                if self.player.present
                    && enemy.is_alive()
                    && enemy.state != EnemyState::InFormation
                    && enemy.hit_box().intersects(self.player.hit_box())
                    && self.player.apply_hit(&mut self.events) != PlayerHitResult::Ignored
                {
                    enemy.health = 0;
                    self.events.add(
                        GameEvent::new(GameEventKind::EnemyDestroyed)
                            .at(enemy.x, enemy.y)
                            .with_points(0)
                            .with_role(enemy.role)
                            .with_colour(enemy.colour),
                    );
                }
            }
        }
        self.projectiles.remove_dead();
        self.meteors.remove_dead();
    }

    fn check_landing(&mut self) {
        if self.phase != StagePhase::WaveActive {
            return;
        }
        let Some(formation) = &mut self.formation else {
            return;
        };
        if !formation.has_landed() {
            return;
        }
        self.events.add_kind(GameEventKind::FormationLanded);
        self.player.destroy(&mut self.events);
        formation.reset_height();
    }

    fn check_progress(&mut self) {
        if self.phase == StagePhase::WaveActive || self.phase == StagePhase::WaveIntro {
            if self.formation.as_ref().is_some_and(|formation| formation.alive_count() > 0) {
                return;
            }
            self.events.add(GameEvent::new(GameEventKind::WaveCleared).with_value(self.wave));
            if self.wave < sector_rules::WAVES_PER_SECTOR {
                if self.features().contains(SectorFeatures::METEOR_SHOWERS) {
                    self.meteors.start_shower(&mut self.events);
                    self.set_phase(StagePhase::WaveIntermission, MeteorField::SHOWER_DURATION);
                } else {
                    self.set_phase(StagePhase::WaveIntermission, Self::INTERMISSION_DURATION);
                }
            } else {
                self.formation = None;
                self.set_phase(StagePhase::BossWarning, Self::BOSS_WARNING_DURATION);
                self.events.add(GameEvent::new(GameEventKind::BossIncoming).with_value(self.sector));
            }
        } else if self.phase == StagePhase::BossFight && self.boss.as_ref().is_some_and(|boss| boss.state() == BossState::Gone) {
            self.boss = None;
            let bonus = self.scoring.award_bonus(Scoring::sector_clear_bonus(self.sector));
            self.events.add(GameEvent::new(GameEventKind::BonusAwarded).with_points(bonus));
            self.events.add(GameEvent::new(GameEventKind::SectorCleared).with_value(self.sector));
            self.set_phase(StagePhase::SectorComplete, 0.0);
        }
    }

    fn check_game_over(&mut self) {
        if self.player.lives <= 0 && !self.player.present {
            self.set_phase(StagePhase::GameOver, 0.0);
            self.events.add(GameEvent::new(GameEventKind::GameOver).with_points(self.scoring.score()));
        }
    }
}
