//! Meteor showers: [`Meteor`] and [`MeteorField`].

use crate::hit_box::HitBox;
use crate::ids::IdSource;
use crate::playfield;
use crate::random::RandomSource;
use crate::simulation::{GameEventKind, GameEvents};

/// Meteor sizes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MeteorSize {
    /// Small meteor: one hit.
    Small = 0,
    /// Big meteor: two hits.
    Big = 1,
}

/// A meteor of a meteor shower. It damages the player on contact and can be shot.
#[derive(Clone, Debug, PartialEq)]
pub struct Meteor {
    pub(crate) id: i32,
    pub(crate) size: MeteorSize,
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) vx: f64,
    pub(crate) vy: f64,
    pub(crate) rotation: f64,
    pub(crate) rotation_speed: f64,
    pub(crate) health: i32,
    pub(crate) alive: bool,
}

impl Meteor {
    /// Hit-box size of a big meteor (square).
    pub const BIG_SIZE: f64 = 64.0;

    /// Hit-box size of a small meteor (square).
    pub const SMALL_SIZE: f64 = 32.0;

    pub(crate) fn new(id: i32, size: MeteorSize, x: f64, y: f64, vx: f64, vy: f64, rotation_speed: f64) -> Self {
        let health = if size == MeteorSize::Big { 2 } else { 1 };
        Self { id, size, x, y, vx, vy, rotation: 0.0, rotation_speed, health, alive: true }
    }

    /// Unique id within the simulation.
    pub fn id(&self) -> i32 {
        self.id
    }

    /// Size.
    pub fn size(&self) -> MeteorSize {
        self.size
    }

    /// Centre x.
    pub fn x(&self) -> f64 {
        self.x
    }

    /// Centre y.
    pub fn y(&self) -> f64 {
        self.y
    }

    /// Velocity x.
    pub fn vx(&self) -> f64 {
        self.vx
    }

    /// Velocity y.
    pub fn vy(&self) -> f64 {
        self.vy
    }

    /// Current rotation in radians (cosmetic).
    pub fn rotation(&self) -> f64 {
        self.rotation
    }

    /// Rotation speed in radians per second (cosmetic).
    pub fn rotation_speed(&self) -> f64 {
        self.rotation_speed
    }

    /// Remaining hits.
    pub fn health(&self) -> i32 {
        self.health
    }

    /// True until destroyed or off screen.
    pub fn is_alive(&self) -> bool {
        self.alive
    }

    /// The hit box.
    pub fn hit_box(&self) -> HitBox {
        let size = if self.size == MeteorSize::Big { Self::BIG_SIZE } else { Self::SMALL_SIZE };
        HitBox::from_center(self.x, self.y, size, size)
    }
}

/// Meteor showers between waves (sector design 3 onwards) and the meteors still falling
/// afterwards.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeteorField {
    pub(crate) meteors: Vec<Meteor>,
    spawn_timer: f64,
    shower_time_left: f64,
}

impl MeteorField {
    /// Length of a shower in seconds (the intermission lasts this long).
    pub const SHOWER_DURATION: f64 = 6.0;

    /// Seconds between meteor spawns during a shower.
    pub const SPAWN_INTERVAL: f64 = 0.4;

    /// No meteors spawn during the last second of a shower.
    pub const QUIET_TAIL: f64 = 1.0;

    /// Chance in percent that a spawned meteor is big.
    pub const BIG_CHANCE_PERCENT: f64 = 30.0;

    /// Creates an empty field.
    pub fn new() -> Self {
        Self::default()
    }

    /// Meteors in flight.
    pub fn meteors(&self) -> &[Meteor] {
        &self.meteors
    }

    /// True while a shower is running.
    pub fn is_shower_active(&self) -> bool {
        self.shower_time_left > 0.0
    }

    /// Seconds left in the current shower.
    pub fn shower_time_left(&self) -> f64 {
        self.shower_time_left
    }

    pub(crate) fn start_shower(&mut self, events: &mut GameEvents) {
        self.shower_time_left = Self::SHOWER_DURATION;
        self.spawn_timer = 0.0;
        events.add_kind(GameEventKind::MeteorShowerStarted);
    }

    pub(crate) fn update(
        &mut self,
        dt: f64,
        random: &mut dyn RandomSource,
        speed_scale: f64,
        ids: &mut IdSource,
        events: &mut GameEvents,
    ) {
        if self.shower_time_left > 0.0 {
            self.spawn_timer -= dt;
            while self.spawn_timer <= 0.0 && self.shower_time_left > Self::QUIET_TAIL {
                self.spawn_timer += Self::SPAWN_INTERVAL;
                let size = if random.chance(Self::BIG_CHANCE_PERCENT) { MeteorSize::Big } else { MeteorSize::Small };
                let x = random.next_double_in(40.0, playfield::WIDTH - 40.0);
                let vx = random.next_double_in(-60.0, 60.0);
                let vy = random.next_double_in(180.0, 300.0) * speed_scale;
                let spin = random.next_double_in(-2.0, 2.0);
                self.meteors.push(Meteor::new(ids.next_id(), size, x, -40.0, vx, vy, spin));
            }
            self.shower_time_left -= dt;
            if self.shower_time_left <= 0.0 {
                self.shower_time_left = 0.0;
                events.add_kind(GameEventKind::MeteorShowerEnded);
            }
        }
        for meteor in &mut self.meteors {
            meteor.x += meteor.vx * dt;
            meteor.y += meteor.vy * dt;
            meteor.rotation += meteor.rotation_speed * dt;
            let hit_box = meteor.hit_box();
            if hit_box.top() > playfield::HEIGHT || hit_box.right() < 0.0 || hit_box.left() > playfield::WIDTH {
                meteor.alive = false;
            }
        }
        self.remove_dead();
    }

    pub(crate) fn remove_dead(&mut self) {
        self.meteors.retain(|m| m.alive);
    }

    pub(crate) fn clear_all(&mut self) -> i32 {
        let count = self.meteors.len() as i32;
        self.meteors.clear();
        count
    }
}
