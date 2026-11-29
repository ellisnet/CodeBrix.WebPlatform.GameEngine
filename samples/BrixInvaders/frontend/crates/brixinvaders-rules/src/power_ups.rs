//! Power-ups: the kinds, the drops drifting down the playfield, and the active timers
//! ([`PowerUpSystem`]).

use crate::collision_resolver;
use crate::hit_box::HitBox;
use crate::player::PlayerShip;
use crate::playfield;
use crate::random::RandomSource;
use crate::scoring::Scoring;
use crate::simulation::{GameEvent, GameEventKind, GameEvents};

/// The seven power-ups.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub enum PowerUpKind {
    /// Timed: three bolts per shot in a fan.
    #[default]
    SpreadShot = 0,
    /// Timed: halves the fire interval.
    RapidFire = 1,
    /// Timed: bolts pass through targets.
    PiercingLaser = 2,
    /// Shield bubble: +1 strength (max 3); each strength absorbs one hit.
    ShieldBubble = 3,
    /// Timed: x1.5 movement speed.
    SpeedBoost = 4,
    /// +1 life (max 9; a surplus pays a bonus).
    ExtraLife = 5,
    /// +1 bomb (max 3; a surplus pays a bonus).
    Bomb = 6,
}

impl PowerUpKind {
    /// All kinds, in their fixed order.
    pub const ALL: [PowerUpKind; 7] = [
        PowerUpKind::SpreadShot,
        PowerUpKind::RapidFire,
        PowerUpKind::PiercingLaser,
        PowerUpKind::ShieldBubble,
        PowerUpKind::SpeedBoost,
        PowerUpKind::ExtraLife,
        PowerUpKind::Bomb,
    ];

    /// The kind's index, 0..6.
    pub fn index(self) -> usize {
        self as usize
    }
}

/// A power-up drifting down the playfield, waiting to be collected.
#[derive(Clone, Debug, PartialEq)]
pub struct PowerUpDrop {
    pub(crate) id: i32,
    pub(crate) kind: PowerUpKind,
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) age: f64,
    pub(crate) alive: bool,
}

impl PowerUpDrop {
    /// Hit-box size (square).
    pub const SIZE: f64 = 30.0;

    /// Unique id within the simulation.
    pub fn id(&self) -> i32 {
        self.id
    }

    /// The power-up.
    pub fn kind(&self) -> PowerUpKind {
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

    /// Seconds since it dropped (blink it during the last 2 seconds of
    /// [`PowerUpSystem::DROP_LIFETIME`]).
    pub fn age(&self) -> f64 {
        self.age
    }

    /// True until collected, timed out or fallen off the bottom.
    pub fn is_alive(&self) -> bool {
        self.alive
    }

    /// The hit box.
    pub fn hit_box(&self) -> HitBox {
        HitBox::from_center(self.x, self.y, Self::SIZE, Self::SIZE)
    }
}

const WEIGHTS: [i32; 7] = [20, 20, 15, 15, 15, 5, 10];

/// Power-up drops (a chance per destroyed enemy, a weighted kind, a drift down, a time-out) and
/// the active timed power-ups. Stacking: collecting a timed power-up that is already active
/// REFRESHES its timer to the full duration (it does not add); different timed power-ups run at
/// the same time; shield strength adds up to 3, extra lives up to 9, bombs up to 3; a surplus
/// life, bomb or shield pays a bonus instead.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PowerUpSystem {
    pub(crate) drops: Vec<PowerUpDrop>,
    timers: [f64; 7],
}

impl PowerUpSystem {
    /// Drift speed of a drop.
    pub const DRIFT_SPEED: f64 = 120.0;

    /// Seconds a drop stays before it times out.
    pub const DROP_LIFETIME: f64 = 8.0;

    /// Bonus base points for a surplus extra life.
    pub const SURPLUS_LIFE_BONUS: i32 = 1000;

    /// Bonus base points for a surplus bomb.
    pub const SURPLUS_BOMB_BONUS: i32 = 500;

    /// Bonus base points for a surplus shield.
    pub const SURPLUS_SHIELD_BONUS: i32 = 250;

    /// Creates a system with no drops and no active power-up.
    pub fn new() -> Self {
        Self::default()
    }

    /// Drops on the playfield.
    pub fn drops(&self) -> &[PowerUpDrop] {
        &self.drops
    }

    /// The weight (out of 100) used to pick a dropped power-up.
    pub fn weight_of(kind: PowerUpKind) -> i32 {
        WEIGHTS[kind.index()]
    }

    /// Duration of a timed power-up in seconds, or 0 for the instant ones.
    pub fn duration_of(kind: PowerUpKind) -> f64 {
        match kind {
            PowerUpKind::SpreadShot | PowerUpKind::RapidFire => 12.0,
            PowerUpKind::PiercingLaser | PowerUpKind::SpeedBoost => 10.0,
            PowerUpKind::ShieldBubble | PowerUpKind::ExtraLife | PowerUpKind::Bomb => 0.0,
        }
    }

    /// True for the power-ups that run on a timer.
    pub fn is_timed(kind: PowerUpKind) -> bool {
        Self::duration_of(kind) > 0.0
    }

    /// True while a timed power-up is active.
    pub fn is_active(&self, kind: PowerUpKind) -> bool {
        self.timers[kind.index()] > 0.0
    }

    /// Seconds left on a timed power-up (0 when inactive).
    pub fn time_left(&self, kind: PowerUpKind) -> f64 {
        self.timers[kind.index()]
    }

    /// The active timed power-ups with their time left, in kind order (for the HUD).
    pub fn active_timers(&self) -> Vec<(PowerUpKind, f64)> {
        PowerUpKind::ALL
            .iter()
            .filter(|kind| self.is_active(**kind))
            .map(|kind| (*kind, self.time_left(*kind)))
            .collect()
    }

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

    /// Rolls the drop chance; on success spawns a weighted random power-up.
    pub(crate) fn try_drop(
        &mut self,
        x: f64,
        y: f64,
        chance_percent: f64,
        random: &mut dyn RandomSource,
        id: i32,
        events: &mut GameEvents,
    ) -> Option<&PowerUpDrop> {
        if random.chance(chance_percent) {
            let kind = Self::choose_kind(random);
            Some(self.spawn(kind, x, y, id, events))
        } else {
            None
        }
    }

    /// Spawns a specific drop.
    pub(crate) fn spawn(&mut self, kind: PowerUpKind, x: f64, y: f64, id: i32, events: &mut GameEvents) -> &PowerUpDrop {
        self.drops.push(PowerUpDrop { id, kind, x, y, age: 0.0, alive: true });
        events.add(GameEvent::new(GameEventKind::PowerUpDropped).at(x, y).with_power_up(kind));
        self.drops.last().expect("just pushed")
    }

    /// Moves the drops, times them out and counts down the active timers.
    pub(crate) fn update(&mut self, dt: f64, events: &mut GameEvents) {
        for drop in &mut self.drops {
            drop.y += Self::DRIFT_SPEED * dt;
            drop.age += dt;
            if drop.age >= Self::DROP_LIFETIME || drop.hit_box().top() > playfield::HEIGHT {
                drop.alive = false;
                events.add(GameEvent::new(GameEventKind::PowerUpLost).at(drop.x, drop.y).with_power_up(drop.kind));
            }
        }
        self.drops.retain(|d| d.alive);
        for (index, timer) in self.timers.iter_mut().enumerate() {
            if *timer > 0.0 {
                *timer = (*timer - dt).max(0.0);
                if *timer == 0.0 {
                    events.add(GameEvent::new(GameEventKind::PowerUpExpired).with_power_up(PowerUpKind::ALL[index]));
                }
            }
        }
    }

    /// Collects every drop that touches the player's ship.
    pub(crate) fn collect_touching(&mut self, player: &mut PlayerShip, scoring: &mut Scoring, events: &mut GameEvents) {
        if !player.present {
            return;
        }
        let ship_box = player.hit_box();
        for index in 0..self.drops.len() {
            let drop_box = self.drops[index].hit_box();
            if collision_resolver::overlaps(ship_box, drop_box) {
                self.drops[index].alive = false;
                let (kind, x, y) = (self.drops[index].kind, self.drops[index].x, self.drops[index].y);
                self.apply(kind, player, scoring, events);
                events.add(GameEvent::new(GameEventKind::PowerUpCollected).at(x, y).with_power_up(kind));
            }
        }
        self.drops.retain(|d| d.alive);
    }

    /// Applies a power-up to the player (the stacking and surplus rules).
    pub(crate) fn apply(&mut self, kind: PowerUpKind, player: &mut PlayerShip, scoring: &mut Scoring, events: &mut GameEvents) {
        match kind {
            PowerUpKind::ShieldBubble => {
                if player.shield_strength < PlayerShip::MAX_SHIELD {
                    player.shield_strength += 1;
                } else {
                    Self::bonus(Self::SURPLUS_SHIELD_BONUS, scoring, events);
                }
            }
            PowerUpKind::ExtraLife => {
                if player.lives < PlayerShip::MAX_LIVES {
                    player.lives += 1;
                } else {
                    Self::bonus(Self::SURPLUS_LIFE_BONUS, scoring, events);
                }
            }
            PowerUpKind::Bomb => {
                if player.bombs < PlayerShip::MAX_BOMBS {
                    player.bombs += 1;
                } else {
                    Self::bonus(Self::SURPLUS_BOMB_BONUS, scoring, events);
                }
            }
            PowerUpKind::SpreadShot | PowerUpKind::RapidFire | PowerUpKind::PiercingLaser | PowerUpKind::SpeedBoost => {
                self.timers[kind.index()] = Self::duration_of(kind);
            }
        }
    }

    /// Removes all drops (between sectors).
    pub(crate) fn clear_drops(&mut self) {
        self.drops.clear();
    }

    fn bonus(points: i32, scoring: &mut Scoring, events: &mut GameEvents) {
        let awarded = scoring.award_bonus(points);
        events.add(GameEvent::new(GameEventKind::BonusAwarded).with_points(awarded));
    }
}
