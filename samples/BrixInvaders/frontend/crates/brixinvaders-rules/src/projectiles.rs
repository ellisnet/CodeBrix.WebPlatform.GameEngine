//! Bolts and missiles in flight: [`Projectile`] and the collection that moves, steers and culls
//! them, [`Projectiles`].

use std::f64::consts::PI;

use crate::hit_box::HitBox;
use crate::playfield;
use crate::simulation::{GameEvent, GameEventKind, GameEvents};

/// The three projectile kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ProjectileKind {
    /// A player laser bolt (optionally piercing).
    PlayerBolt = 0,
    /// An enemy or boss bolt.
    EnemyBolt = 1,
    /// A homing missile (turn-rate limited; can be shot down).
    Missile = 2,
}

/// A bolt or missile in flight.
#[derive(Clone, Debug, PartialEq)]
pub struct Projectile {
    pub(crate) id: i32,
    pub(crate) kind: ProjectileKind,
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) vx: f64,
    pub(crate) vy: f64,
    pub(crate) piercing: bool,
    pub(crate) age: f64,
    pub(crate) alive: bool,
    hit_ids: Vec<i32>,
}

impl Projectile {
    /// Player bolt hit-box width.
    pub const PLAYER_BOLT_WIDTH: f64 = 6.0;

    /// Player bolt hit-box height.
    pub const PLAYER_BOLT_HEIGHT: f64 = 24.0;

    /// Enemy bolt hit-box width.
    pub const ENEMY_BOLT_WIDTH: f64 = 6.0;

    /// Enemy bolt hit-box height.
    pub const ENEMY_BOLT_HEIGHT: f64 = 18.0;

    /// Missile hit-box size (square, so the box does not depend on the heading).
    pub const MISSILE_SIZE: f64 = 14.0;

    fn new(id: i32, kind: ProjectileKind, x: f64, y: f64, vx: f64, vy: f64, piercing: bool) -> Self {
        Self { id, kind, x, y, vx, vy, piercing, age: 0.0, alive: true, hit_ids: Vec::new() }
    }

    /// Unique id within the simulation.
    pub fn id(&self) -> i32 {
        self.id
    }

    /// The kind.
    pub fn kind(&self) -> ProjectileKind {
        self.kind
    }

    /// Centre x.
    pub fn x(&self) -> f64 {
        self.x
    }

    /// Centre y.
    pub fn y(&self) -> f64 {
        self.y
    }

    /// Velocity x in world units per second.
    pub fn vx(&self) -> f64 {
        self.vx
    }

    /// Velocity y in world units per second.
    pub fn vy(&self) -> f64 {
        self.vy
    }

    /// Direction of travel in radians (0 = right, pi/2 = down); use it to rotate the sprite.
    pub fn heading(&self) -> f64 {
        self.vy.atan2(self.vx)
    }

    /// True for a piercing player bolt: it passes through targets, hitting each one once.
    pub fn is_piercing(&self) -> bool {
        self.piercing
    }

    /// Seconds since launch.
    pub fn age(&self) -> f64 {
        self.age
    }

    /// False once the projectile has hit, left the playfield or expired.
    pub fn is_alive(&self) -> bool {
        self.alive
    }

    /// True once a player bolt has hit anything (so leaving the screen is not a miss).
    pub fn has_hit(&self) -> bool {
        !self.hit_ids.is_empty()
    }

    /// The hit box.
    pub fn hit_box(&self) -> HitBox {
        match self.kind {
            ProjectileKind::PlayerBolt => {
                HitBox::from_center(self.x, self.y, Self::PLAYER_BOLT_WIDTH, Self::PLAYER_BOLT_HEIGHT)
            }
            ProjectileKind::EnemyBolt => HitBox::from_center(self.x, self.y, Self::ENEMY_BOLT_WIDTH, Self::ENEMY_BOLT_HEIGHT),
            ProjectileKind::Missile => HitBox::from_center(self.x, self.y, Self::MISSILE_SIZE, Self::MISSILE_SIZE),
        }
    }

    pub(crate) fn has_hit_target(&self, target_id: i32) -> bool {
        self.hit_ids.contains(&target_id)
    }

    pub(crate) fn record_hit(&mut self, target_id: i32) {
        if !self.hit_ids.contains(&target_id) {
            self.hit_ids.push(target_id);
        }
    }
}

/// All projectiles in flight: player bolts, enemy bolts and homing missiles; movement, homing
/// and culling.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Projectiles {
    pub(crate) player_bolts: Vec<Projectile>,
    pub(crate) enemy_bolts: Vec<Projectile>,
    pub(crate) missiles: Vec<Projectile>,
}

impl Projectiles {
    /// Player bolt speed (straight up for a single shot).
    pub const PLAYER_BOLT_SPEED: f64 = 900.0;

    /// Homing missile speed before the loop speed scale.
    pub const MISSILE_SPEED: f64 = 220.0;

    /// Homing missile turn rate in radians per second (90 degrees per second).
    pub const MISSILE_TURN_RATE: f64 = PI / 2.0;

    /// Seconds a homing missile flies before it expires.
    pub const MISSILE_LIFETIME: f64 = 6.0;

    /// Distance beyond the playfield edge at which projectiles are culled.
    pub const CULL_MARGIN: f64 = 32.0;

    /// Creates an empty collection.
    pub fn new() -> Self {
        Self::default()
    }

    /// Player bolts in flight.
    pub fn player_bolts(&self) -> &[Projectile] {
        &self.player_bolts
    }

    /// Enemy bolts in flight.
    pub fn enemy_bolts(&self) -> &[Projectile] {
        &self.enemy_bolts
    }

    /// Homing missiles in flight.
    pub fn missiles(&self) -> &[Projectile] {
        &self.missiles
    }

    pub(crate) fn add_player_bolt(&mut self, id: i32, x: f64, y: f64, vx: f64, vy: f64, piercing: bool) -> &mut Projectile {
        self.player_bolts.push(Projectile::new(id, ProjectileKind::PlayerBolt, x, y, vx, vy, piercing));
        self.player_bolts.last_mut().expect("just pushed")
    }

    pub(crate) fn add_enemy_bolt(&mut self, id: i32, x: f64, y: f64, vx: f64, vy: f64) -> &mut Projectile {
        self.enemy_bolts.push(Projectile::new(id, ProjectileKind::EnemyBolt, x, y, vx, vy, false));
        self.enemy_bolts.last_mut().expect("just pushed")
    }

    pub(crate) fn add_missile(&mut self, id: i32, x: f64, y: f64, speed: f64) -> &mut Projectile {
        self.missiles.push(Projectile::new(id, ProjectileKind::Missile, x, y, 0.0, speed, false));
        self.missiles.last_mut().expect("just pushed")
    }

    /// Moves every projectile, steers missiles toward the target, expires old missiles and culls
    /// projectiles that left the playfield. Returns the number of player bolts that left the top
    /// without hitting anything (misses).
    pub(crate) fn update(&mut self, dt: f64, target_x: f64, target_y: f64, events: &mut GameEvents) -> i32 {
        let mut misses = 0;
        for bolt in &mut self.player_bolts {
            Self::advance(bolt, dt);
            if bolt.hit_box().bottom() < 0.0 || Self::is_outside(bolt) {
                bolt.alive = false;
                if !bolt.has_hit() {
                    misses += 1;
                }
            }
        }
        for bolt in &mut self.enemy_bolts {
            Self::advance(bolt, dt);
            if Self::is_outside(bolt) {
                bolt.alive = false;
            }
        }
        for missile in &mut self.missiles {
            Self::steer(missile, dt, target_x, target_y);
            Self::advance(missile, dt);
            if missile.age >= Self::MISSILE_LIFETIME {
                missile.alive = false;
                events.add(GameEvent::new(GameEventKind::MissileExpired).at(missile.x, missile.y));
            } else if Self::is_outside(missile) {
                missile.alive = false;
            }
        }
        self.remove_dead();
        misses
    }

    /// Turns a missile toward the target by at most [`Self::MISSILE_TURN_RATE`] x `dt`, keeping
    /// its speed.
    pub(crate) fn steer(missile: &mut Projectile, dt: f64, target_x: f64, target_y: f64) {
        let speed = ((missile.vx * missile.vx) + (missile.vy * missile.vy)).sqrt();
        let mut heading = missile.vy.atan2(missile.vx);
        let desired = (target_y - missile.y).atan2(target_x - missile.x);
        let difference = Self::normalize_angle(desired - heading);
        let max_turn = Self::MISSILE_TURN_RATE * dt;
        heading += difference.clamp(-max_turn, max_turn);
        missile.vx = heading.cos() * speed;
        missile.vy = heading.sin() * speed;
    }

    /// Normalises an angle to (-pi, pi].
    pub(crate) fn normalize_angle(angle: f64) -> f64 {
        let mut angle = angle;
        while angle > PI {
            angle -= 2.0 * PI;
        }
        while angle <= -PI {
            angle += 2.0 * PI;
        }
        angle
    }

    /// Removes every enemy bolt and missile (the bomb). Returns how many were removed.
    pub(crate) fn clear_enemy_fire(&mut self) -> i32 {
        let removed = (self.enemy_bolts.len() + self.missiles.len()) as i32;
        self.enemy_bolts.clear();
        self.missiles.clear();
        removed
    }

    /// Removes everything (between sectors).
    pub(crate) fn clear(&mut self) {
        self.player_bolts.clear();
        self.enemy_bolts.clear();
        self.missiles.clear();
    }

    /// Drops projectiles flagged dead by movement or collisions.
    pub(crate) fn remove_dead(&mut self) {
        self.player_bolts.retain(|p| p.alive);
        self.enemy_bolts.retain(|p| p.alive);
        self.missiles.retain(|p| p.alive);
    }

    fn advance(projectile: &mut Projectile, dt: f64) {
        projectile.x += projectile.vx * dt;
        projectile.y += projectile.vy * dt;
        projectile.age += dt;
    }

    fn is_outside(projectile: &Projectile) -> bool {
        let hit_box = projectile.hit_box();
        hit_box.bottom() < -Self::CULL_MARGIN
            || hit_box.top() > playfield::HEIGHT + Self::CULL_MARGIN
            || hit_box.right() < -Self::CULL_MARGIN
            || hit_box.left() > playfield::WIDTH + Self::CULL_MARGIN
    }
}
