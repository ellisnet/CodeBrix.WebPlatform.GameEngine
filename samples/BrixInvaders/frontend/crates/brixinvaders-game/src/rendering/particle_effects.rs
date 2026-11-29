//! Turns game events into bursts on one of the engine's particle surfaces (sparks, debris,
//! pickups). The surface is FREE (the engine advances it every frame; the game draws it into its
//! particle list, between the world and the overlay). Each burst is a short-lived emitter with
//! gravity y 60, jitter 6 and a Gaussian spread, as the desktop game's.

use brixinvaders_rules::{EnemyColour, GameEvent, GameEventKind};
use codebrix_gameengine::draw::DrawList;
use codebrix_gameengine::math::{RectangleF, Transform2D, Vector2};
use codebrix_gameengine::particles::{ParticleEmitter, ParticleManager, ParticleSpawnDistribution, ParticleSurfaceId, ParticleSurfaceMode};

use crate::palette::color;

/// The most particles alive at once.
pub const MAX_PARTICLES: usize = 3000;

/// The surface's name.
pub const SURFACE_NAME: &str = "brixinvaders-particles";

/// The colour of an enemy's burst (its tier colour).
pub fn burst_colour(colour: EnemyColour) -> u32 {
    match colour {
        EnemyColour::Red => 0xFFFF_6A4D,
        EnemyColour::Green => 0xFF8C_FF6A,
        EnemyColour::Blue => 0xFF6A_C8FF,
        EnemyColour::Black => 0xFFC8_C8D8,
    }
}

/// One burst: where, how many, how fast, sizes, lives and colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Burst {
    /// Centre x (playfield pixels).
    pub x: f64,
    /// Centre y.
    pub y: f64,
    /// Particle count.
    pub count: usize,
    /// Speed range half-width (each axis spans -speed..speed).
    pub speed: f32,
    /// Size range (diameter, pixels).
    pub size: (f32, f32),
    /// Life range (seconds).
    pub life: (f64, f64),
    /// ARGB colour.
    pub colour: u32,
}

fn burst(x: f64, y: f64, count: usize, speed: f32, size: (f32, f32), life: (f64, f64), colour: u32) -> Burst {
    Burst { x, y, count, speed, size, life, colour }
}

/// The bursts one event makes (none for most events).
pub fn bursts_for(event: &GameEvent) -> Vec<Burst> {
    let (x, y) = (event.x, event.y);
    match event.kind {
        GameEventKind::EnemyDestroyed => vec![
            burst(x, y, 26, 220.0, (2.0, 5.0), (0.25, 0.6), burst_colour(event.colour)),
            burst(x, y, 10, 90.0, (4.0, 8.0), (0.2, 0.4), 0xFFFF_E9A8),
        ],
        GameEventKind::UfoDestroyed | GameEventKind::BossSectionDestroyed => vec![
            burst(x, y, 60, 320.0, (3.0, 8.0), (0.4, 0.9), 0xFFFF_B347),
            burst(x, y, 20, 140.0, (6.0, 12.0), (0.3, 0.6), 0xFFFF_F2C0),
        ],
        GameEventKind::PlayerDestroyed | GameEventKind::BossDefeated => vec![
            burst(x, y, 140, 460.0, (4.0, 10.0), (0.6, 1.3), 0xFFFF_6622),
            burst(x, y, 60, 260.0, (6.0, 14.0), (0.7, 1.5), 0xFFFF_D670),
        ],
        GameEventKind::MeteorDestroyed => {
            vec![burst(x, y, if event.value == 1 { 34 } else { 18 }, 200.0, (2.0, 6.0), (0.3, 0.7), 0xFFB0_8A64)]
        }
        GameEventKind::MissileDestroyed | GameEventKind::EnemyShieldBroken => {
            vec![burst(x, y, 16, 180.0, (2.0, 4.0), (0.2, 0.45), 0xFF9B_E7FF)]
        }
        GameEventKind::PowerUpCollected => vec![burst(x, y, 24, 150.0, (2.0, 4.0), (0.3, 0.6), 0xFF7C_FF8B)],
        GameEventKind::PlayerHit | GameEventKind::ShieldAbsorbed => vec![burst(x, y, 18, 200.0, (2.0, 5.0), (0.2, 0.5), 0xFFFF_5C5C)],
        GameEventKind::BombDetonated => {
            (0..8).map(|i| burst(80.0 + f64::from(i) * 160.0, 300.0, 30, 380.0, (3.0, 9.0), (0.4, 0.9), 0xFFFF_FFFF)).collect()
        }
        _ => Vec::new(),
    }
}

/// The game's particle effects over one engine surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParticleEffects {
    surface: ParticleSurfaceId,
}

impl ParticleEffects {
    /// Makes the free surface (1280 x 720, at most [`MAX_PARTICLES`], no surface gravity) in the
    /// engine's particle manager.
    pub fn new(particles: &mut ParticleManager) -> ParticleEffects {
        let surface = particles.create_surface(
            ParticleSurfaceMode::Free,
            RectangleF::new(0.0, 0.0, brixinvaders_rules::playfield::WIDTH as f32, brixinvaders_rules::playfield::HEIGHT as f32),
            Some(SURFACE_NAME),
            MAX_PARTICLES,
        );
        if let Some(s) = particles.surface_mut(surface) {
            s.gravity_x = 0.0;
            s.gravity_y = 0.0;
        }
        ParticleEffects { surface }
    }

    /// The surface.
    pub fn surface(&self) -> ParticleSurfaceId {
        self.surface
    }

    /// Bursts for every event that sparkles; returns the particles spawned.
    pub fn emit(&self, particles: &mut ParticleManager, events: &[GameEvent]) -> usize {
        let mut spawned = 0;
        for event in events {
            for b in bursts_for(event) {
                let mut emitter = ParticleEmitter {
                    position: Vector2::new(b.x as f32, b.y as f32),
                    emit_rate: 0.0,
                    life_range: b.life,
                    velocity_range_x: (-b.speed, b.speed),
                    velocity_range_y: (-b.speed, b.speed),
                    size_range: b.size,
                    color: color(b.colour),
                    gravity_x: 0.0,
                    gravity_y: 60.0,
                    jitter_x: 6.0,
                    jitter_y: 6.0,
                    spawn_distribution: ParticleSpawnDistribution::Gaussian,
                    ..ParticleEmitter::default()
                };
                spawned += particles.burst(self.surface, &mut emitter, b.count);
            }
        }
        spawned
    }

    /// Draws the live particles into a list (playfield pixels).
    pub fn draw(&self, particles: &ParticleManager, out: &mut DrawList) {
        particles.draw_surface(self.surface, Transform2D::IDENTITY, out);
    }

    /// Removes every particle (a new screen that should start clean).
    pub fn clear(&self, particles: &mut ParticleManager) {
        particles.clear(self.surface);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_burst_with_the_desktop_numbers() {
        let enemy = GameEvent::new(GameEventKind::EnemyDestroyed).at(10.0, 20.0).with_colour(EnemyColour::Green);
        let b = bursts_for(&enemy);
        assert_eq!(b.iter().map(|b| b.count).collect::<Vec<_>>(), vec![26, 10]);
        assert_eq!(b[0].colour, 0xFF8C_FF6A);
        assert_eq!(bursts_for(&GameEvent::new(GameEventKind::BombDetonated)).len(), 8);
        assert_eq!(bursts_for(&GameEvent::new(GameEventKind::MeteorDestroyed).with_value(1))[0].count, 34);
        assert_eq!(bursts_for(&GameEvent::new(GameEventKind::MeteorDestroyed))[0].count, 18);
        assert_eq!(bursts_for(&GameEvent::new(GameEventKind::BossDefeated)).iter().map(|b| b.count).sum::<usize>(), 200);
        assert!(bursts_for(&GameEvent::new(GameEventKind::WaveStarted)).is_empty());
    }

    #[test]
    fn bursts_spawn_on_the_surface_draw_and_are_capped() {
        let mut manager = ParticleManager::new();
        let effects = ParticleEffects::new(&mut manager);
        let spawned = effects.emit(&mut manager, &[GameEvent::new(GameEventKind::PlayerDestroyed).at(640.0, 360.0)]);
        assert_eq!(spawned, 200);
        let mut list = DrawList::new();
        effects.draw(&manager, &mut list);
        assert!(list.count() >= 200);
        let many: Vec<GameEvent> = (0..40).map(|_| GameEvent::new(GameEventKind::BossDefeated).at(640.0, 360.0)).collect();
        effects.emit(&mut manager, &many);
        assert!(manager.active_particle_count() <= MAX_PARTICLES);
        manager.update(5.0);
        assert_eq!(manager.active_particle_count(), 0, "every burst dies within its life");
        effects.emit(&mut manager, &[GameEvent::new(GameEventKind::PowerUpCollected)]);
        effects.clear(&mut manager);
        assert_eq!(manager.active_particle_count(), 0);
    }
}
