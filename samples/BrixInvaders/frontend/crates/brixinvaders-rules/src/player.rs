//! The player: the in-play input of one step ([`GameInput`]) and the ship ([`PlayerShip`]).

use crate::hit_box::HitBox;
use crate::playfield;
use crate::simulation::{GameEvent, GameEventKind, GameEvents};

/// The in-play input for one simulation step. The game merges keyboard, gamepad and touch into
/// it (dead zone already applied to the stick). Fire is HELD (auto-fire at the fire rate);
/// Bomb is edge-detected by the simulation (holding it uses one bomb).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct GameInput {
    move_axis: f64,
    fire: bool,
    bomb: bool,
}

impl GameInput {
    /// No input.
    pub const NONE: GameInput = GameInput { move_axis: 0.0, fire: false, bomb: false };

    /// Creates the input of one step. `move_axis` is -1 (left) .. 1 (right), clamped; NaN reads as 0.
    pub fn new(move_axis: f64, fire: bool, bomb: bool) -> Self {
        let move_axis = if move_axis.is_nan() { 0.0 } else { move_axis.clamp(-1.0, 1.0) };
        Self { move_axis, fire, bomb }
    }

    /// Horizontal move, -1 .. 1.
    pub fn move_axis(&self) -> f64 {
        self.move_axis
    }

    /// Fire held.
    pub fn fire(&self) -> bool {
        self.fire
    }

    /// Bomb held.
    pub fn bomb(&self) -> bool {
        self.bomb
    }

    /// True when any control is active (attract mode uses it to return to the title).
    pub fn has_any_input(&self) -> bool {
        self.move_axis != 0.0 || self.fire || self.bomb
    }
}

/// What a hit on the player did.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlayerHitResult {
    /// Nothing: the ship was invulnerable or not on the playfield.
    Ignored = 0,
    /// The shield bubble absorbed it (strength -1).
    Absorbed = 1,
    /// The hull lost one point; the ship survives.
    Damaged = 2,
    /// The ship was destroyed and a life lost.
    Destroyed = 3,
}

/// The player's ship: movement clamped to the playfield, the fire cooldown, the hull with its
/// damage tiers, lives, respawn with invulnerability, bombs and the shield bubble.
#[derive(Clone, Debug, PartialEq)]
pub struct PlayerShip {
    pub(crate) x: f64,
    pub(crate) lives: i32,
    pub(crate) hull: i32,
    pub(crate) present: bool,
    pub(crate) respawn_timer: f64,
    pub(crate) invulnerable_time: f64,
    pub(crate) bombs: i32,
    pub(crate) shield_strength: i32,
    pub(crate) fire_cooldown: f64,
}

impl PlayerShip {
    /// Hit-box width.
    pub const WIDTH: f64 = 64.0;

    /// Hit-box height.
    pub const HEIGHT: f64 = 48.0;

    /// Centre y of the ship (fixed).
    pub const LINE_Y: f64 = 660.0;

    /// Movement speed.
    pub const SPEED: f64 = 420.0;

    /// Speed multiplier while the speed boost is active.
    pub const SPEED_BOOST_FACTOR: f64 = 1.5;

    /// Seconds between shots.
    pub const FIRE_INTERVAL: f64 = 0.30;

    /// Seconds between shots with rapid fire.
    pub const RAPID_FIRE_INTERVAL: f64 = 0.15;

    /// Hull points of a fresh ship. Damage overlays: hull 2 = 2/3, hull 1 = 1/3.
    pub const MAX_HULL: i32 = 3;

    /// Seconds between destruction and respawn.
    pub const RESPAWN_DELAY: f64 = 1.5;

    /// Invulnerability after a respawn.
    pub const RESPAWN_INVULNERABILITY: f64 = 2.5;

    /// Invulnerability after a hull hit that did not destroy the ship.
    pub const HIT_INVULNERABILITY: f64 = 1.0;

    /// Invulnerability after the shield absorbed a hit.
    pub const SHIELD_INVULNERABILITY: f64 = 0.5;

    /// Most lives the player can hold.
    pub const MAX_LIVES: i32 = 9;

    /// Most bombs the player can stock.
    pub const MAX_BOMBS: i32 = 3;

    /// Highest shield bubble strength.
    pub const MAX_SHIELD: i32 = 3;

    /// Smallest centre x (the ship never crosses the side margin).
    pub const MIN_X: f64 = playfield::SIDE_MARGIN + (Self::WIDTH / 2.0);

    /// Largest centre x.
    pub const MAX_X: f64 = playfield::WIDTH - playfield::SIDE_MARGIN - (Self::WIDTH / 2.0);

    /// Timers closer than this to zero count as expired (absorbs floating-point step residue).
    pub const TIMER_EPSILON: f64 = 1e-9;

    pub(crate) fn new(lives: i32, bombs: i32) -> Self {
        Self {
            x: playfield::CENTER_X,
            lives,
            hull: Self::MAX_HULL,
            present: true,
            respawn_timer: 0.0,
            invulnerable_time: 0.0,
            bombs: bombs.clamp(0, Self::MAX_BOMBS),
            shield_strength: 0,
            fire_cooldown: 0.0,
        }
    }

    /// Centre x.
    pub fn x(&self) -> f64 {
        self.x
    }

    /// Centre y (always [`Self::LINE_Y`]).
    pub fn y(&self) -> f64 {
        Self::LINE_Y
    }

    /// Lives left, the ship on screen included.
    pub fn lives(&self) -> i32 {
        self.lives
    }

    /// Hull points, 1..3 while present.
    pub fn hull(&self) -> i32 {
        self.hull
    }

    /// Damage overlay tier: 0 intact, 1 at 2/3 hull, 2 at 1/3 hull.
    pub fn damage_tier(&self) -> i32 {
        Self::MAX_HULL - self.hull.clamp(1, Self::MAX_HULL)
    }

    /// False between destruction and respawn (and after the last life).
    pub fn is_present(&self) -> bool {
        self.present
    }

    /// Seconds until respawn while not present.
    pub fn respawn_timer(&self) -> f64 {
        self.respawn_timer
    }

    /// Seconds of invulnerability left.
    pub fn invulnerable_time(&self) -> f64 {
        self.invulnerable_time
    }

    /// True while hits are ignored (blink the ship).
    pub fn is_invulnerable(&self) -> bool {
        self.invulnerable_time > 0.0
    }

    /// Bombs in stock, 0..3.
    pub fn bombs(&self) -> i32 {
        self.bombs
    }

    /// Shield bubble strength, 0..3.
    pub fn shield_strength(&self) -> i32 {
        self.shield_strength
    }

    /// Seconds until the next shot is allowed.
    pub fn fire_cooldown(&self) -> f64 {
        self.fire_cooldown
    }

    /// The hit box.
    pub fn hit_box(&self) -> HitBox {
        HitBox::from_center(self.x, Self::LINE_Y, Self::WIDTH, Self::HEIGHT)
    }

    /// Moves the ship horizontally (`axis` -1 .. 1, clamped) and clamps it to the playfield.
    pub(crate) fn move_ship(&mut self, axis: f64, dt: f64, boosted: bool) {
        if !self.present {
            return;
        }
        let speed = if boosted { Self::SPEED * Self::SPEED_BOOST_FACTOR } else { Self::SPEED };
        self.x = (self.x + (axis.clamp(-1.0, 1.0) * speed * dt)).clamp(Self::MIN_X, Self::MAX_X);
    }

    /// Counts down the cooldown, the invulnerability and the respawn timer; respawns when due.
    pub(crate) fn update(&mut self, dt: f64, events: &mut GameEvents) {
        self.fire_cooldown = Self::count_down(self.fire_cooldown, dt);
        self.invulnerable_time = Self::count_down(self.invulnerable_time, dt);
        if !self.present && self.lives > 0 {
            self.respawn_timer -= dt;
            if self.respawn_timer <= 0.0 {
                self.respawn_timer = 0.0;
                self.present = true;
                self.hull = Self::MAX_HULL;
                self.x = playfield::CENTER_X;
                self.invulnerable_time = Self::RESPAWN_INVULNERABILITY;
                events.add(GameEvent::new(GameEventKind::PlayerRespawned).at(self.x, Self::LINE_Y));
            }
        }
    }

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

    /// True when a shot may be fired now.
    pub(crate) fn can_fire(&self) -> bool {
        self.present && self.fire_cooldown <= 0.0
    }

    /// Applies one hit: shield first, then hull; destroys the ship at hull 0.
    pub(crate) fn apply_hit(&mut self, events: &mut GameEvents) -> PlayerHitResult {
        if !self.present || self.is_invulnerable() {
            return PlayerHitResult::Ignored;
        }
        if self.shield_strength > 0 {
            self.shield_strength -= 1;
            self.invulnerable_time = Self::SHIELD_INVULNERABILITY;
            events.add(
                GameEvent::new(GameEventKind::ShieldAbsorbed).at(self.x, Self::LINE_Y).with_value(self.shield_strength),
            );
            return PlayerHitResult::Absorbed;
        }
        self.hull -= 1;
        if self.hull > 0 {
            self.invulnerable_time = Self::HIT_INVULNERABILITY;
            events.add(GameEvent::new(GameEventKind::PlayerHit).at(self.x, Self::LINE_Y).with_value(self.hull));
            return PlayerHitResult::Damaged;
        }
        self.destroy(events);
        PlayerHitResult::Destroyed
    }

    /// Destroys the ship regardless of shield and invulnerability (the formation landed). Returns
    /// true when the ship was present and is now destroyed.
    pub(crate) fn destroy(&mut self, events: &mut GameEvents) -> bool {
        if !self.present {
            return false;
        }
        self.present = false;
        self.hull = 0;
        self.shield_strength = 0;
        self.invulnerable_time = 0.0;
        self.lives = (self.lives - 1).max(0);
        self.respawn_timer = Self::RESPAWN_DELAY;
        events.add(GameEvent::new(GameEventKind::PlayerDestroyed).at(self.x, Self::LINE_Y).with_value(self.lives));
        true
    }
}
