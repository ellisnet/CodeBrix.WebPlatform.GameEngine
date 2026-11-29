//! The attract-mode pilot ([`AttractPilot`]).

use crate::bosses::{BossSectionKind, BossState};
use crate::enemies::{Enemy, EnemyState};
use crate::player::{GameInput, PlayerShip};
use crate::playfield;
use crate::projectiles::Projectile;
use crate::random::RandomSource;
use crate::simulation::GameSimulation;

/// The attract-mode pilot. Deterministic and without state: it dodges any enemy bolt, missile,
/// meteor or diver predicted to reach the ship within 0.9 s; otherwise it lines up under the
/// nearest target (an enemy, an exposed boss section, the UFO) and fires.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AttractPilot;

impl AttractPilot {
    /// A hazard predicted to reach the ship's line within this many seconds is a threat.
    pub const THREAT_SECONDS: f64 = 0.9;

    /// Horizontal distance within which a hazard is a threat.
    pub const THREAT_HALF_WIDTH: f64 = 44.0;

    /// The pilot fires when the target is within this horizontal distance.
    pub const FIRE_ALIGNMENT: f64 = 16.0;

    /// Creates the pilot.
    pub fn new() -> Self {
        Self
    }

    /// Decides the input for the next step.
    pub fn decide<R: RandomSource>(&self, simulation: &GameSimulation<R>) -> GameInput {
        let player = simulation.player();
        if !player.is_present() {
            return GameInput::NONE;
        }
        if let Some(threat_x) = Self::try_find_threat(simulation) {
            // Away from the threat; straight under it, toward the wider side of the playfield.
            let mut direction = if threat_x > player.x() {
                -1.0
            } else if threat_x < player.x() || player.x() < playfield::CENTER_X {
                1.0
            } else {
                -1.0
            };
            if (direction < 0.0 && player.x() <= PlayerShip::MIN_X + 4.0)
                || (direction > 0.0 && player.x() >= PlayerShip::MAX_X - 4.0)
            {
                direction = -direction;
            }
            return GameInput::new(direction, true, false);
        }
        let Some(target_x) = Self::try_find_target(simulation) else {
            let home = playfield::CENTER_X - player.x();
            let axis = if home.abs() < 4.0 { 0.0 } else { (home / 40.0).clamp(-1.0, 1.0) };
            return GameInput::new(axis, false, false);
        };
        let dx = target_x - player.x();
        let axis = if dx.abs() < 4.0 { 0.0 } else { (dx / 40.0).clamp(-1.0, 1.0) };
        GameInput::new(axis, dx.abs() < Self::FIRE_ALIGNMENT, false)
    }

    /// The predicted x of the soonest threat, or `None`.
    pub(crate) fn try_find_threat<R: RandomSource>(simulation: &GameSimulation<R>) -> Option<f64> {
        let player = simulation.player();
        let mut soonest = f64::MAX;
        let mut found_x = 0.0;
        let mut consider = |x: f64, y: f64, vx: f64, vy: f64, half_width: f64| {
            let below = player.y() - y;
            if below < -PlayerShip::HEIGHT || vy <= 0.0 {
                return;
            }
            let seconds = below.max(0.0) / vy;
            let predicted_x = x + (vx * seconds);
            if seconds <= Self::THREAT_SECONDS
                && (predicted_x - player.x()).abs() <= Self::THREAT_HALF_WIDTH + half_width
                && seconds < soonest
            {
                soonest = seconds;
                found_x = predicted_x;
            }
        };
        for bolt in simulation.projectiles().enemy_bolts() {
            consider(bolt.x(), bolt.y(), bolt.vx(), bolt.vy(), Projectile::ENEMY_BOLT_WIDTH / 2.0);
        }
        for missile in simulation.projectiles().missiles() {
            consider(missile.x(), missile.y(), 0.0, missile.vy().max(1.0), Projectile::MISSILE_SIZE / 2.0);
        }
        for meteor in simulation.meteors().meteors() {
            consider(meteor.x(), meteor.y(), meteor.vx(), meteor.vy(), meteor.hit_box().half_width);
        }
        for enemy in simulation.enemies() {
            if enemy.is_alive() && enemy.state() != EnemyState::InFormation {
                consider(enemy.x(), enemy.y(), 0.0, 200.0, Enemy::WIDTH / 2.0);
            }
        }
        (soonest < f64::MAX).then_some(found_x)
    }

    /// The x of the nearest target, or `None`.
    pub(crate) fn try_find_target<R: RandomSource>(simulation: &GameSimulation<R>) -> Option<f64> {
        let player = simulation.player();
        let mut target_x = 0.0;
        let mut best_distance = f64::MAX;
        for enemy in simulation.enemies() {
            if !enemy.is_alive() {
                continue;
            }
            let distance = (enemy.x() - player.x()).abs();
            if distance < best_distance {
                best_distance = distance;
                target_x = enemy.x();
            }
        }
        if let Some(boss) = simulation.boss() {
            if boss.state() == BossState::Fighting || boss.state() == BossState::Entering {
                for section in boss.sections() {
                    if section.is_destroyed() || (section.kind() == BossSectionKind::Core && boss.is_core_armoured()) {
                        continue;
                    }
                    let x = boss.box_of(section).center_x;
                    let distance = (x - player.x()).abs();
                    if distance < best_distance {
                        best_distance = distance;
                        target_x = x;
                    }
                }
            }
        }
        if best_distance == f64::MAX {
            if let Some(ufo) = simulation.ufo() {
                target_x = ufo.x();
                best_distance = (target_x - player.x()).abs();
            }
        }
        (best_distance < f64::MAX).then_some(target_x)
    }
}
