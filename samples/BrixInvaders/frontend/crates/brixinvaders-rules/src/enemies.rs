//! Formation enemies ([`Enemy`]), the bonus [`Ufo`], and the enemy behaviours of a wave
//! ([`EnemyBehaviours`]).

use std::collections::BTreeMap;

use crate::difficulty::DifficultySettings;
use crate::formation::FormationController;
use crate::hit_box::HitBox;
use crate::ids::IdSource;
use crate::player::PlayerShip;
use crate::playfield;
use crate::projectiles::{Projectile, Projectiles};
use crate::random::RandomSource;
use crate::sectors::sector_rules;
use crate::simulation::{GameEvent, GameEventKind, GameEvents};

/// The four enemy colours. The colour is the point tier: black is worth least, red most.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub enum EnemyColour {
    /// Tier 0 (the bottom rows).
    #[default]
    Black = 0,
    /// Tier 1.
    Blue = 1,
    /// Tier 2.
    Green = 2,
    /// Tier 3 (the top row).
    Red = 3,
}

impl EnemyColour {
    /// All colours, lowest tier first.
    pub const ALL: [EnemyColour; 4] = [EnemyColour::Black, EnemyColour::Blue, EnemyColour::Green, EnemyColour::Red];

    /// The point tier, 0 (black) .. 3 (red).
    pub fn tier(self) -> i32 {
        self as i32
    }

    /// The colour's name as the Kenney enemy frames spell it ("Black", "Blue", "Green", "Red").
    pub fn name(self) -> &'static str {
        match self {
            EnemyColour::Black => "Black",
            EnemyColour::Blue => "Blue",
            EnemyColour::Green => "Green",
            EnemyColour::Red => "Red",
        }
    }
}

/// The five enemy roles. Each role is drawn with its own ship shape (Kenney's enemy shapes 1..5
/// in this order).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub enum EnemyRole {
    /// Plain formation member; fires only through the column-fire rule.
    #[default]
    Grunt = 0,
    /// Fires aimed bolts on its own cadence.
    Shooter = 1,
    /// Carries a shield: the first hit breaks the shield, the second destroys it.
    Shielded = 2,
    /// Leaves the formation, swoops at the player and returns.
    Diver = 3,
    /// Launches homing missiles.
    MissileCarrier = 4,
}

impl EnemyRole {
    /// All roles, in shape order.
    pub const ALL: [EnemyRole; 5] =
        [EnemyRole::Grunt, EnemyRole::Shooter, EnemyRole::Shielded, EnemyRole::Diver, EnemyRole::MissileCarrier];

    /// The role's index, 0..4 (its Kenney enemy shape is this + 1).
    pub fn index(self) -> usize {
        self as usize
    }

    /// The row-code letter of the role (`G`, `S`, `H`, `D`, `M`).
    pub fn letter(self) -> char {
        match self {
            EnemyRole::Grunt => 'G',
            EnemyRole::Shooter => 'S',
            EnemyRole::Shielded => 'H',
            EnemyRole::Diver => 'D',
            EnemyRole::MissileCarrier => 'M',
        }
    }
}

/// Where an enemy is relative to its formation slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum EnemyState {
    /// Sitting in its formation slot and moving with the formation.
    #[default]
    InFormation = 0,
    /// Flying its dive curve.
    Diving = 1,
    /// Flying back to its (moving) formation slot.
    Returning = 2,
}

/// A formation enemy. Read-only for the game; the simulation changes it.
#[derive(Clone, Debug, PartialEq)]
pub struct Enemy {
    pub(crate) id: i32,
    pub(crate) role: EnemyRole,
    pub(crate) colour: EnemyColour,
    pub(crate) column: i32,
    pub(crate) row: i32,
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) state: EnemyState,
    pub(crate) health: i32,
    pub(crate) max_health: i32,
    pub(crate) fire_timer: f64,
    pub(crate) dive_time: f64,
    pub(crate) dive_start_x: f64,
    pub(crate) dive_start_y: f64,
    pub(crate) dive_target_x: f64,
    pub(crate) dive_side: i32,
    pub(crate) has_fired_this_dive: bool,
}

impl Enemy {
    /// Hit-box width in world units.
    pub const WIDTH: f64 = 48.0;

    /// Hit-box height in world units.
    pub const HEIGHT: f64 = 40.0;

    pub(crate) fn new(id: i32, role: EnemyRole, colour: EnemyColour, column: i32, row: i32) -> Self {
        let max_health = if role == EnemyRole::Shielded { 2 } else { 1 };
        Self {
            id,
            role,
            colour,
            column,
            row,
            x: 0.0,
            y: 0.0,
            state: EnemyState::InFormation,
            health: max_health,
            max_health,
            fire_timer: 0.0,
            dive_time: 0.0,
            dive_start_x: 0.0,
            dive_start_y: 0.0,
            dive_target_x: 0.0,
            dive_side: 0,
            has_fired_this_dive: false,
        }
    }

    /// Unique id within the simulation.
    pub fn id(&self) -> i32 {
        self.id
    }

    /// The role (ship shape).
    pub fn role(&self) -> EnemyRole {
        self.role
    }

    /// The colour (point tier).
    pub fn colour(&self) -> EnemyColour {
        self.colour
    }

    /// Formation column, 0 = leftmost.
    pub fn column(&self) -> i32 {
        self.column
    }

    /// Formation row, 0 = top.
    pub fn row(&self) -> i32 {
        self.row
    }

    /// Centre x.
    pub fn x(&self) -> f64 {
        self.x
    }

    /// Centre y.
    pub fn y(&self) -> f64 {
        self.y
    }

    /// Formation / dive state.
    pub fn state(&self) -> EnemyState {
        self.state
    }

    /// Remaining hits.
    pub fn health(&self) -> i32 {
        self.health
    }

    /// Hits needed from full health (2 for shielded enemies, 1 otherwise).
    pub fn max_health(&self) -> i32 {
        self.max_health
    }

    /// True while the enemy has not been destroyed.
    pub fn is_alive(&self) -> bool {
        self.health > 0
    }

    /// True while a shielded enemy's shield is up (draw the shield sprite).
    pub fn has_shield(&self) -> bool {
        self.role == EnemyRole::Shielded && self.health >= 2
    }

    /// The hit box.
    pub fn hit_box(&self) -> HitBox {
        HitBox::from_center(self.x, self.y, Self::WIDTH, Self::HEIGHT)
    }
}

/// The bonus UFO crossing the top of the playfield.
#[derive(Clone, Debug, PartialEq)]
pub struct Ufo {
    pub(crate) id: i32,
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) direction: i32,
    pub(crate) points: i32,
}

impl Ufo {
    /// Hit-box width.
    pub const WIDTH: f64 = 64.0;

    /// Hit-box height.
    pub const HEIGHT: f64 = 28.0;

    /// Flight lane centre y.
    pub const LANE_Y: f64 = 76.0;

    /// Horizontal speed.
    pub const SPEED: f64 = 180.0;

    pub(crate) fn new(id: i32, direction: i32, points: i32) -> Self {
        let x = if direction > 0 { -Self::WIDTH } else { playfield::WIDTH + Self::WIDTH };
        Self { id, x, y: Self::LANE_Y, direction, points }
    }

    /// Unique id within the simulation.
    pub fn id(&self) -> i32 {
        self.id
    }

    /// Centre x.
    pub fn x(&self) -> f64 {
        self.x
    }

    /// Centre y.
    pub fn y(&self) -> f64 {
        self.y
    }

    /// +1 flying right, -1 flying left.
    pub fn direction(&self) -> i32 {
        self.direction
    }

    /// Base points (before the chain and difficulty multipliers).
    pub fn points(&self) -> i32 {
        self.points
    }

    /// The hit box.
    pub fn hit_box(&self) -> HitBox {
        HitBox::from_center(self.x, self.y, Self::WIDTH, Self::HEIGHT)
    }

    /// True once the UFO has crossed the whole playfield.
    pub fn has_escaped(&self) -> bool {
        if self.direction > 0 {
            self.x > playfield::WIDTH + Self::WIDTH
        } else {
            self.x < -Self::WIDTH
        }
    }
}

/// The enemy behaviours of a wave: the column-fire rule (the lowest enemy of a random column
/// fires straight down), shooter cadence (aimed bolts), missile carriers (homing missiles,
/// capped on screen), and divers (they leave the formation, fly a cubic Bezier swoop toward the
/// player, then return to their moving slot).
///
/// It draws from the game's one [`RandomSource`], which the caller passes in on every call (the
/// desktop design hands the generator over once, when the behaviours are made).
#[derive(Clone, Debug, PartialEq)]
pub struct EnemyBehaviours {
    difficulty: DifficultySettings,
    interval_scale: f64,
    speed_scale: f64,
    max_bolts: i32,
    max_divers: i32,
    missile_cap: i32,
    column_fire_timer: f64,
    dive_timer: f64,
}

impl EnemyBehaviours {
    /// Seconds a dive curve takes.
    pub const DIVE_DURATION: f64 = 1.8;

    /// Speed of a diver flying back to its slot.
    pub const RETURN_SPEED: f64 = 360.0;

    /// Largest horizontal speed of a shooter's aimed bolt.
    pub const MAX_AIMED_BOLT_VX: f64 = 120.0;

    /// A diver fires once when it passes this fraction of its dive.
    pub const DIVE_FIRE_AT: f64 = 0.5;

    /// Creates the behaviours for a sector.
    ///
    /// # Panics
    ///
    /// When `sector` is below 1.
    pub fn new(difficulty: &DifficultySettings, sector: i32) -> Self {
        Self {
            difficulty: *difficulty,
            interval_scale: sector_rules::interval_scale(sector),
            speed_scale: sector_rules::speed_scale(sector),
            max_bolts: difficulty.max_enemy_bolts + sector_rules::extra_enemy_bolts(sector),
            max_divers: difficulty.max_divers + sector_rules::loop_of(sector),
            missile_cap: difficulty.missile_cap + sector_rules::loop_of(sector),
            column_fire_timer: 0.0,
            dive_timer: 0.0,
        }
    }

    /// Seconds between column bolts.
    pub fn column_fire_interval(&self) -> f64 {
        self.difficulty.column_fire_interval * self.interval_scale
    }

    /// Seconds between each shooter's aimed shots.
    pub fn shooter_interval(&self) -> f64 {
        self.difficulty.shooter_interval * self.interval_scale
    }

    /// Seconds between each missile carrier's launches.
    pub fn missile_interval(&self) -> f64 {
        self.difficulty.missile_interval * self.interval_scale
    }

    /// Seconds between dive launches.
    pub fn dive_interval(&self) -> f64 {
        self.difficulty.dive_interval * self.interval_scale
    }

    /// Enemy bolt speed.
    pub fn bolt_speed(&self) -> f64 {
        self.difficulty.enemy_bolt_speed * self.speed_scale
    }

    /// Most enemy bolts on screen.
    pub fn max_bolts(&self) -> i32 {
        self.max_bolts
    }

    /// Most divers out of formation at once.
    pub fn max_divers(&self) -> i32 {
        self.max_divers
    }

    /// Most homing missiles on screen.
    pub fn missile_cap(&self) -> i32 {
        self.missile_cap
    }

    /// A point on the dive curve at `t` (0..1, clamped): P0 = start, P1 = (start x + side x 180,
    /// start y - 60), P2 = (target x, 900), P3 = (target x + side x 160, 560); x clamped to the
    /// playfield margins, y to at most 696. Returns (x, y).
    pub fn dive_point(t: f64, start_x: f64, start_y: f64, target_x: f64, side: i32) -> (f64, f64) {
        let t = t.clamp(0.0, 1.0);
        let side = f64::from(side);
        let u = 1.0 - t;
        let b0 = u * u * u;
        let b1 = 3.0 * u * u * t;
        let b2 = 3.0 * u * t * t;
        let b3 = t * t * t;
        let x = (b0 * start_x) + (b1 * (start_x + (side * 180.0))) + (b2 * target_x) + (b3 * (target_x + (side * 160.0)));
        let y = (b0 * start_y) + (b1 * (start_y - 60.0)) + (b2 * 900.0) + (b3 * 560.0);
        let half_width = Enemy::WIDTH / 2.0;
        let x = x.clamp(
            playfield::SIDE_MARGIN + half_width,
            playfield::WIDTH - playfield::SIDE_MARGIN - half_width,
        );
        let y = y.min(playfield::HEIGHT - playfield::SIDE_MARGIN);
        (x, y)
    }

    /// Arms the timers for a new wave (random first delays, so enemies do not fire in unison).
    pub(crate) fn start_wave(&mut self, enemies: &mut [Enemy], random: &mut dyn RandomSource) {
        self.column_fire_timer = self.column_fire_interval();
        self.dive_timer = self.dive_interval();
        let shooter_interval = self.shooter_interval();
        let missile_interval = self.missile_interval();
        for enemy in enemies.iter_mut() {
            if enemy.role == EnemyRole::Shooter {
                enemy.fire_timer = shooter_interval * random.next_double_in(0.5, 1.0);
            } else if enemy.role == EnemyRole::MissileCarrier {
                enemy.fire_timer = missile_interval * random.next_double_in(0.5, 1.0);
            }
        }
    }

    /// Runs every behaviour for one step.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn update(
        &mut self,
        dt: f64,
        formation: &mut FormationController,
        player: &PlayerShip,
        projectiles: &mut Projectiles,
        ids: &mut IdSource,
        events: &mut GameEvents,
        random: &mut dyn RandomSource,
    ) {
        self.column_fire(dt, formation, projectiles, ids, events, random);
        let shooter_interval = self.shooter_interval();
        let missile_interval = self.missile_interval();
        let bolt_speed = self.bolt_speed();
        for enemy in formation.enemies.iter_mut() {
            if !enemy.is_alive() {
                continue;
            }
            if enemy.role == EnemyRole::Shooter && enemy.state == EnemyState::InFormation {
                enemy.fire_timer -= dt;
                if enemy.fire_timer <= 0.0 {
                    enemy.fire_timer += shooter_interval;
                    if (projectiles.enemy_bolts.len() as i32) < self.max_bolts {
                        let vx = ((player.x - enemy.x) * 0.5).clamp(-Self::MAX_AIMED_BOLT_VX, Self::MAX_AIMED_BOLT_VX);
                        Self::fire_bolt(enemy.x, enemy.y, vx, bolt_speed, projectiles, ids, events);
                    }
                }
            } else if enemy.role == EnemyRole::MissileCarrier && enemy.state == EnemyState::InFormation {
                enemy.fire_timer -= dt;
                if enemy.fire_timer <= 0.0 {
                    enemy.fire_timer += missile_interval;
                    if (projectiles.missiles.len() as i32) < self.missile_cap {
                        let y = enemy.y + (Enemy::HEIGHT / 2.0) + (Projectile::MISSILE_SIZE / 2.0);
                        projectiles.add_missile(ids.next_id(), enemy.x, y, Projectiles::MISSILE_SPEED * self.speed_scale);
                        events.add(GameEvent::new(GameEventKind::MissileLaunched).at(enemy.x, y));
                    }
                }
            }
        }
        self.launch_dives(dt, formation, player, events, random);
        self.move_divers(dt, formation, projectiles, ids, events);
    }

    /// The number of live enemies out of formation (diving or returning).
    pub fn diving_count(&self, formation: &FormationController) -> i32 {
        formation
            .enemies
            .iter()
            .filter(|enemy| enemy.is_alive() && enemy.state != EnemyState::InFormation)
            .count() as i32
    }

    fn column_fire(
        &mut self,
        dt: f64,
        formation: &FormationController,
        projectiles: &mut Projectiles,
        ids: &mut IdSource,
        events: &mut GameEvents,
        random: &mut dyn RandomSource,
    ) {
        self.column_fire_timer -= dt;
        if self.column_fire_timer > 0.0 {
            return;
        }
        self.column_fire_timer += self.column_fire_interval();
        if projectiles.enemy_bolts.len() as i32 >= self.max_bolts {
            return;
        }
        // Column -> index of the lowest live in-formation enemy of that column, in column order.
        let mut lowest_by_column: BTreeMap<i32, usize> = BTreeMap::new();
        for (index, enemy) in formation.enemies.iter().enumerate() {
            if !enemy.is_alive() || enemy.state != EnemyState::InFormation {
                continue;
            }
            match lowest_by_column.get(&enemy.column) {
                Some(&current) if formation.enemies[current].row >= enemy.row => {}
                _ => {
                    lowest_by_column.insert(enemy.column, index);
                }
            }
        }
        if lowest_by_column.is_empty() {
            return;
        }
        let pick = random.next_int(lowest_by_column.len() as i32) as usize;
        if let Some(&index) = lowest_by_column.values().nth(pick) {
            let shooter = &formation.enemies[index];
            Self::fire_bolt(shooter.x, shooter.y, 0.0, self.bolt_speed(), projectiles, ids, events);
        }
    }

    fn fire_bolt(
        x: f64,
        enemy_y: f64,
        vx: f64,
        speed: f64,
        projectiles: &mut Projectiles,
        ids: &mut IdSource,
        events: &mut GameEvents,
    ) {
        let y = enemy_y + (Enemy::HEIGHT / 2.0) + (Projectile::ENEMY_BOLT_HEIGHT / 2.0);
        projectiles.add_enemy_bolt(ids.next_id(), x, y, vx, speed);
        events.add(GameEvent::new(GameEventKind::EnemyFired).at(x, y));
    }

    fn launch_dives(
        &mut self,
        dt: f64,
        formation: &mut FormationController,
        player: &PlayerShip,
        events: &mut GameEvents,
        random: &mut dyn RandomSource,
    ) {
        self.dive_timer -= dt;
        if self.dive_timer > 0.0 {
            return;
        }
        self.dive_timer += self.dive_interval();
        if self.diving_count(formation) >= self.max_divers {
            return;
        }
        let candidates: Vec<usize> = formation
            .enemies
            .iter()
            .enumerate()
            .filter(|(_, e)| e.is_alive() && e.role == EnemyRole::Diver && e.state == EnemyState::InFormation)
            .map(|(index, _)| index)
            .collect();
        if candidates.is_empty() {
            return;
        }
        let diver = &mut formation.enemies[candidates[random.next_int(candidates.len() as i32) as usize]];
        diver.state = EnemyState::Diving;
        diver.dive_time = 0.0;
        diver.dive_start_x = diver.x;
        diver.dive_start_y = diver.y;
        diver.dive_target_x = player.x;
        diver.dive_side = if diver.x < playfield::CENTER_X { -1 } else { 1 };
        diver.has_fired_this_dive = false;
        events.add(
            GameEvent::new(GameEventKind::DiverLaunched)
                .at(diver.x, diver.y)
                .with_role(diver.role)
                .with_colour(diver.colour),
        );
    }

    fn move_divers(
        &self,
        dt: f64,
        formation: &mut FormationController,
        projectiles: &mut Projectiles,
        ids: &mut IdSource,
        events: &mut GameEvents,
    ) {
        let bolt_speed = self.bolt_speed();
        for index in 0..formation.enemies.len() {
            if !formation.enemies[index].is_alive() {
                continue;
            }
            match formation.enemies[index].state {
                EnemyState::Diving => {
                    let enemy = &mut formation.enemies[index];
                    enemy.dive_time += dt;
                    let t = enemy.dive_time / Self::DIVE_DURATION;
                    let (x, y) =
                        Self::dive_point(t, enemy.dive_start_x, enemy.dive_start_y, enemy.dive_target_x, enemy.dive_side);
                    enemy.x = x;
                    enemy.y = y;
                    if !enemy.has_fired_this_dive && t >= Self::DIVE_FIRE_AT {
                        enemy.has_fired_this_dive = true;
                        if (projectiles.enemy_bolts.len() as i32) < self.max_bolts {
                            Self::fire_bolt(enemy.x, enemy.y, 0.0, bolt_speed, projectiles, ids, events);
                        }
                    }
                    if t >= 1.0 {
                        enemy.state = EnemyState::Returning;
                    }
                }
                EnemyState::Returning => {
                    let home_x = f64::from(formation.home_x(&formation.enemies[index]));
                    let home_y = f64::from(formation.home_y(&formation.enemies[index]));
                    let enemy = &mut formation.enemies[index];
                    let dx = home_x - enemy.x;
                    let dy = home_y - enemy.y;
                    let distance = ((dx * dx) + (dy * dy)).sqrt();
                    let travel = Self::RETURN_SPEED * dt;
                    if distance <= travel {
                        enemy.state = EnemyState::InFormation;
                        enemy.x = home_x;
                        enemy.y = home_y;
                    } else {
                        enemy.x += dx / distance * travel;
                        enemy.y += dy / distance * travel;
                    }
                }
                EnemyState::InFormation => {}
            }
        }
    }
}
