//! The sector bosses: [`Boss`], its [`BossSection`]s, and the enums that describe them.

use std::f64::consts::PI;

use crate::difficulty::DifficultySettings;
use crate::hit_box::HitBox;
use crate::ids::IdSource;
use crate::player::PlayerShip;
use crate::playfield;
use crate::projectiles::Projectiles;
use crate::sectors::sector_rules;
use crate::simulation::{GameEvent, GameEventKind, GameEvents};

/// The kinds of boss section.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum BossSectionKind {
    /// The hull core: armoured until every other section is destroyed; destroying it defeats the
    /// boss.
    #[default]
    Core = 0,
    /// Fires aimed bolts (one turret on each side).
    Turret = 1,
    /// Fires a fan of five bolts (the cannon under the core).
    Cannon = 2,
    /// Launches homing missiles (one bay on each side).
    MissileBay = 3,
}

/// The boss life cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum BossState {
    /// Sliding in from above; every hit is absorbed by armour.
    #[default]
    Entering = 0,
    /// Weaving and attacking.
    Fighting = 1,
    /// Core destroyed; exploding for [`Boss::DYING_DURATION`] seconds (play the explosion chain).
    Dying = 2,
    /// Gone; the sector is clear.
    Gone = 3,
}

/// What a hit on a boss section did.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BossDamageResult {
    /// Nothing: the section is already destroyed or the boss is not fighting.
    Ignored = 0,
    /// The hit was absorbed by armour (an entering boss, or the core while other sections stand).
    Armoured = 1,
    /// The section lost health.
    Damaged = 2,
    /// The section was destroyed.
    SectionDestroyed = 3,
    /// The core was destroyed: the boss is defeated.
    Defeated = 4,
}

/// One destructible part of a boss, placed relative to the boss centre.
#[derive(Clone, Debug, PartialEq)]
pub struct BossSection {
    pub(crate) id: i32,
    pub(crate) index: usize,
    pub(crate) kind: BossSectionKind,
    pub(crate) offset_x: f64,
    pub(crate) offset_y: f64,
    pub(crate) width: f64,
    pub(crate) height: f64,
    pub(crate) max_health: i32,
    pub(crate) health: i32,
    pub(crate) fire_timer: f64,
}

impl BossSection {
    /// Unique id within the simulation.
    pub fn id(&self) -> i32 {
        self.id
    }

    /// Index within the boss's section list (0 is always the core).
    pub fn index(&self) -> usize {
        self.index
    }

    /// The kind.
    pub fn kind(&self) -> BossSectionKind {
        self.kind
    }

    /// Offset x from the boss centre.
    pub fn offset_x(&self) -> f64 {
        self.offset_x
    }

    /// Offset y from the boss centre.
    pub fn offset_y(&self) -> f64 {
        self.offset_y
    }

    /// Hit-box width.
    pub fn width(&self) -> f64 {
        self.width
    }

    /// Hit-box height.
    pub fn height(&self) -> f64 {
        self.height
    }

    /// Health at full strength.
    pub fn max_health(&self) -> i32 {
        self.max_health
    }

    /// Remaining health.
    pub fn health(&self) -> i32 {
        self.health
    }

    /// True once destroyed (draw the wreck / damage sprite).
    pub fn is_destroyed(&self) -> bool {
        self.health <= 0
    }

    /// The section's hit box for a boss centred at (`boss_x`, `boss_y`).
    pub fn box_at(&self, boss_x: f64, boss_y: f64) -> HitBox {
        HitBox::from_center(boss_x + self.offset_x, boss_y + self.offset_y, self.width, self.height)
    }
}

const WEAVE_SPEEDS: [f64; 3] = [0.5, 0.8, 1.1];
const TURRET_INTERVALS: [f64; 3] = [1.8, 1.3, 0.9];
const CANNON_INTERVALS: [f64; 3] = [3.0, 2.4, 1.8];
const MISSILE_INTERVALS: [f64; 3] = [5.0, 4.0, 3.0];
const CORE_INTERVALS: [f64; 3] = [2.0, 1.5, 1.1];
const CANNON_FAN_DEGREES: [f64; 5] = [-30.0, -15.0, 0.0, 15.0, 30.0];
const CORE_FAN_DEGREES: [f64; 3] = [-10.0, 0.0, 10.0];

/// A sector boss: a many-part ship with destructible sections, 2 or 3 attack phases switched at
/// total-health thresholds, a weaving movement, and per-section attacks. Designs 1..5 repeat on
/// every loop with more health.
#[derive(Clone, Debug, PartialEq)]
pub struct Boss {
    sector: i32,
    design: i32,
    x: f64,
    y: f64,
    state: BossState,
    phase: i32,
    pub(crate) sections: Vec<BossSection>,
    thresholds: Vec<f64>,
    fire_scale: f64,
    bolt_speed: f64,
    missile_cap: i32,
    missile_speed: f64,
    weave_angle: f64,
    total_health: i32,
    dying_time: f64,
}

impl Boss {
    /// Centre y the boss settles at.
    pub const FIGHT_Y: f64 = 170.0;

    /// Centre y the boss enters from.
    pub const ENTRY_Y: f64 = -160.0;

    /// Entry speed.
    pub const ENTRY_SPEED: f64 = 110.0;

    /// Horizontal weave amplitude around the playfield centre.
    pub const WEAVE_AMPLITUDE: f64 = 340.0;

    /// Seconds the defeated boss explodes before it is gone.
    pub const DYING_DURATION: f64 = 2.0;

    /// Damage a bomb does to every damageable section.
    pub const BOMB_DAMAGE: i32 = 10;

    /// Creates the boss of a sector (section ids from `ids`, core first).
    ///
    /// # Panics
    ///
    /// When `sector` is below 1.
    pub fn create(sector: i32, difficulty: &DifficultySettings, ids: &mut IdSource) -> Boss {
        let design = sector_rules::design_of(sector);
        let health_scale = f64::from(difficulty.boss_health_percent) / 100.0 * sector_rules::boss_health_scale(sector);
        let mut sections: Vec<BossSection> = Vec::new();
        let mut add = |kind: BossSectionKind, offset_x: f64, offset_y: f64, width: f64, height: f64, base_health: i32| {
            let max_health = ((f64::from(base_health) * health_scale).round_ties_even() as i32).max(1);
            let index = sections.len();
            sections.push(BossSection {
                id: ids.next_id(),
                index,
                kind,
                offset_x,
                offset_y,
                width,
                height,
                max_health,
                health: max_health,
                fire_timer: 0.0,
            });
        };
        let healths = Self::base_healths(design);
        add(BossSectionKind::Core, 0.0, 0.0, 160.0, 96.0, healths[0]);
        add(BossSectionKind::Turret, -150.0, 20.0, 56.0, 56.0, healths[1]);
        add(BossSectionKind::Turret, 150.0, 20.0, 56.0, 56.0, healths[1]);
        if design == 2 || design == 3 || design == 5 {
            add(BossSectionKind::Cannon, 0.0, 70.0, 64.0, 40.0, healths[2]);
        }
        if design >= 4 {
            add(BossSectionKind::MissileBay, -230.0, -10.0, 56.0, 48.0, healths[3]);
            add(BossSectionKind::MissileBay, 230.0, -10.0, 56.0, 48.0, healths[3]);
        }
        let thresholds = if design == 1 { vec![0.5] } else { vec![0.66, 0.33] };
        let mut boss = Boss {
            sector,
            design,
            x: playfield::CENTER_X,
            y: Self::ENTRY_Y,
            state: BossState::Entering,
            phase: 1,
            sections,
            thresholds,
            fire_scale: difficulty.boss_fire_scale * sector_rules::interval_scale(sector),
            bolt_speed: difficulty.enemy_bolt_speed * sector_rules::speed_scale(sector),
            missile_cap: difficulty.missile_cap + sector_rules::loop_of(sector),
            missile_speed: Projectiles::MISSILE_SPEED * sector_rules::speed_scale(sector),
            weave_angle: 0.0,
            total_health: 0,
            dying_time: 0.0,
        };
        for index in 0..boss.sections.len() {
            boss.total_health += boss.sections[index].max_health;
            let interval = boss.interval_of(boss.sections[index].kind);
            boss.sections[index].fire_timer = interval * (0.5 + (0.15 * index as f64));
        }
        boss
    }

    /// The base (Pilot, first loop) section health of a design: core, each turret, cannon, each
    /// missile bay (0 where the design has no such section).
    ///
    /// # Panics
    ///
    /// When the design is not 1..5.
    pub fn base_healths(design: i32) -> [i32; 4] {
        match design {
            1 => [60, 20, 0, 0],
            2 => [80, 25, 35, 0],
            3 => [100, 30, 40, 0],
            4 => [120, 30, 0, 35],
            5 => [150, 35, 45, 40],
            _ => panic!("base_healths: the design must be 1..5, was {design}"),
        }
    }

    /// The phase for a health fraction: 1 + the number of thresholds at or above the fraction.
    pub fn phase_for(fraction: f64, thresholds: &[f64]) -> i32 {
        1 + thresholds.iter().filter(|&&threshold| fraction <= threshold).count() as i32
    }

    /// Sector number.
    pub fn sector(&self) -> i32 {
        self.sector
    }

    /// Design 1..5.
    pub fn design(&self) -> i32 {
        self.design
    }

    /// Centre x.
    pub fn x(&self) -> f64 {
        self.x
    }

    /// Centre y.
    pub fn y(&self) -> f64 {
        self.y
    }

    /// Life-cycle state.
    pub fn state(&self) -> BossState {
        self.state
    }

    /// Current attack phase, 1..[`Self::phase_count`].
    pub fn phase(&self) -> i32 {
        self.phase
    }

    /// Number of attack phases (2 for design 1, else 3).
    pub fn phase_count(&self) -> i32 {
        self.thresholds.len() as i32 + 1
    }

    /// The total-health fractions at which the phase advances (e.g. 0.66 and 0.33).
    pub fn phase_thresholds(&self) -> &[f64] {
        &self.thresholds
    }

    /// The sections; index 0 is the core.
    pub fn sections(&self) -> &[BossSection] {
        &self.sections
    }

    /// Sum of all sections' full health.
    pub fn total_health(&self) -> i32 {
        self.total_health
    }

    /// Sum of all sections' remaining health.
    pub fn remaining_health(&self) -> i32 {
        self.sections.iter().map(|section| section.health.max(0)).sum()
    }

    /// Remaining / total health, 0..1 (for the health bar).
    pub fn health_fraction(&self) -> f64 {
        if self.total_health == 0 {
            0.0
        } else {
            f64::from(self.remaining_health()) / f64::from(self.total_health)
        }
    }

    /// True while the core is armoured (some other section still stands).
    pub fn is_core_armoured(&self) -> bool {
        self.sections.iter().skip(1).any(|section| !section.is_destroyed())
    }

    /// Seconds spent in the [`BossState::Dying`] state.
    pub fn dying_time(&self) -> f64 {
        self.dying_time
    }

    /// The hit box of a section at the boss's current position.
    pub fn box_of(&self, section: &BossSection) -> HitBox {
        section.box_at(self.x, self.y)
    }

    /// Advances movement and attacks.
    pub(crate) fn update(
        &mut self,
        dt: f64,
        player: &PlayerShip,
        projectiles: &mut Projectiles,
        ids: &mut IdSource,
        events: &mut GameEvents,
    ) {
        match self.state {
            BossState::Entering => {
                self.y = Self::FIGHT_Y.min(self.y + (Self::ENTRY_SPEED * dt));
                if self.y >= Self::FIGHT_Y {
                    self.state = BossState::Fighting;
                }
            }
            BossState::Fighting => {
                self.weave_angle += WEAVE_SPEEDS[(self.phase - 1) as usize] * dt;
                self.x = playfield::CENTER_X + (Self::WEAVE_AMPLITUDE * self.weave_angle.sin());
                self.attack(dt, player, projectiles, ids, events);
            }
            BossState::Dying => {
                self.dying_time += dt;
                if self.dying_time >= Self::DYING_DURATION {
                    self.state = BossState::Gone;
                }
            }
            BossState::Gone => {}
        }
    }

    /// Applies damage to the section at `section_index` and handles phase changes and defeat.
    /// Emits `BossHit` and `BossPhaseChanged`; the simulation emits `BossSectionDestroyed` /
    /// `BossDefeated` with the awarded points.
    pub(crate) fn apply_damage(&mut self, section_index: usize, damage: i32, events: &mut GameEvents) -> BossDamageResult {
        if self.state == BossState::Dying || self.state == BossState::Gone || self.sections[section_index].is_destroyed() {
            return BossDamageResult::Ignored;
        }
        let hit_box = self.box_of(&self.sections[section_index]);
        let kind = self.sections[section_index].kind;
        if self.state == BossState::Entering || (kind == BossSectionKind::Core && self.is_core_armoured()) {
            events.add(
                GameEvent::new(GameEventKind::BossHit)
                    .at(hit_box.center_x, hit_box.center_y)
                    .with_value(1)
                    .with_section(kind),
            );
            return BossDamageResult::Armoured;
        }
        let section = &mut self.sections[section_index];
        section.health = (section.health - damage).max(0);
        let destroyed = section.is_destroyed();
        events.add(
            GameEvent::new(GameEventKind::BossHit)
                .at(hit_box.center_x, hit_box.center_y)
                .with_value(0)
                .with_section(kind),
        );
        let new_phase = self.phase.max(Self::phase_for(self.health_fraction(), &self.thresholds));
        if !destroyed {
            self.change_phase(new_phase, events);
            return BossDamageResult::Damaged;
        }
        if kind == BossSectionKind::Core {
            self.state = BossState::Dying;
            self.dying_time = 0.0;
            return BossDamageResult::Defeated;
        }
        self.change_phase(new_phase, events);
        BossDamageResult::SectionDestroyed
    }

    fn change_phase(&mut self, new_phase: i32, events: &mut GameEvents) {
        if new_phase > self.phase {
            self.phase = new_phase.min(self.phase_count());
            events.add(GameEvent::new(GameEventKind::BossPhaseChanged).at(self.x, self.y).with_value(self.phase));
        }
    }

    fn interval_of(&self, kind: BossSectionKind) -> f64 {
        let index = (self.phase - 1).clamp(0, 2) as usize;
        let seconds = match kind {
            BossSectionKind::Turret => TURRET_INTERVALS[index],
            BossSectionKind::Cannon => CANNON_INTERVALS[index],
            BossSectionKind::MissileBay => MISSILE_INTERVALS[index],
            BossSectionKind::Core => CORE_INTERVALS[index],
        };
        seconds * self.fire_scale
    }

    fn attack(&mut self, dt: f64, player: &PlayerShip, projectiles: &mut Projectiles, ids: &mut IdSource, events: &mut GameEvents) {
        let core_armoured = self.is_core_armoured();
        for index in 0..self.sections.len() {
            let kind = self.sections[index].kind;
            if self.sections[index].is_destroyed() || (kind == BossSectionKind::Core && core_armoured) {
                continue;
            }
            let interval = self.interval_of(kind);
            let section = &mut self.sections[index];
            section.fire_timer -= dt;
            if section.fire_timer > 0.0 {
                continue;
            }
            section.fire_timer += interval;
            let hit_box = self.box_of(&self.sections[index]);
            let muzzle_x = hit_box.center_x;
            let muzzle_y = hit_box.bottom();
            match kind {
                BossSectionKind::Turret => {
                    let mut dx = player.x - muzzle_x;
                    let mut dy = player.y() - muzzle_y;
                    let mut length = ((dx * dx) + (dy * dy)).sqrt();
                    if length < 1.0 {
                        dx = 0.0;
                        dy = 1.0;
                        length = 1.0;
                    }
                    projectiles.add_enemy_bolt(
                        ids.next_id(),
                        muzzle_x,
                        muzzle_y,
                        dx / length * self.bolt_speed,
                        dy / length * self.bolt_speed,
                    );
                    events.add(GameEvent::new(GameEventKind::EnemyFired).at(muzzle_x, muzzle_y));
                }
                BossSectionKind::Cannon => {
                    self.fan(&CANNON_FAN_DEGREES, muzzle_x, muzzle_y, projectiles, ids, events);
                }
                BossSectionKind::MissileBay => {
                    if (projectiles.missiles.len() as i32) < self.missile_cap {
                        projectiles.add_missile(ids.next_id(), muzzle_x, muzzle_y, self.missile_speed);
                        events.add(GameEvent::new(GameEventKind::MissileLaunched).at(muzzle_x, muzzle_y));
                    }
                }
                BossSectionKind::Core => {
                    self.fan(&CORE_FAN_DEGREES, muzzle_x, muzzle_y, projectiles, ids, events);
                }
            }
        }
    }

    fn fan(&self, degrees: &[f64], x: f64, y: f64, projectiles: &mut Projectiles, ids: &mut IdSource, events: &mut GameEvents) {
        for degree in degrees {
            let radians = degree * PI / 180.0;
            projectiles.add_enemy_bolt(ids.next_id(), x, y, radians.sin() * self.bolt_speed, radians.cos() * self.bolt_speed);
        }
        events.add(GameEvent::new(GameEventKind::EnemyFired).at(x, y).with_value(degrees.len() as i32));
    }
}
