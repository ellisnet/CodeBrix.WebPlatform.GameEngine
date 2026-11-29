//! Particles: the engine's particle surface (the .NET `ParticleSurface`, `ParticleEmitter` and
//! `Particle`), simulated on the CPU and drawn into draw lists as circles or sprite images.
//!
//! - A [`ParticleSurface`] lives on a scene LAYER (world pixels: it scrolls with the camera and
//!   follows the layer's parallax and the view's zoom), on a VIEW (screen pixels, a HUD), or FREE
//!   (drawn only where the game draws it, with [`ParticleManager::draw_surface`] - the shape a
//!   game that builds its own draw lists uses). It holds [`ParticleEmitter`]s and the live
//!   [`Particle`]s, up to `max_particles`.
//! - An emitter has the .NET concepts and names: `position`, `emit_rate` (particles per second,
//!   scaled by the surface's `global_emit_scale`), `life_range`, `velocity_range_x` /
//!   `velocity_range_y`, `size_range`, `gravity_x` / `gravity_y`, `jitter_x` / `jitter_y`,
//!   `color`, `blend_mode`, `particle_sprite`, `max_velocity`, `spawn_distribution` (Uniform or
//!   Gaussian, with `gaussian_std_dev01`) and the `on_spawn` hook. Beyond .NET: a polar velocity
//!   (`speed_range` + `angle_range_degrees`), colour / size / alpha over life, rotation ranges.
//! - [`ParticleSurface::burst`] spawns a number of particles at once from an emitter value (the
//!   .NET `Burst(emitter, count)`), so a game builds a short-lived emitter per burst: explosions,
//!   impacts, click or tap feedback.
//! - A particle's `size` is its DIAMETER (and a sprite's width and height) in the surface's
//!   pixels.
//! - Particles leaving the surface's bounds grown by the culling margins are removed (the .NET
//!   `CullingMarginX`); a surface with empty bounds culls nothing.
//! - Randomness is a [`SeededRandom`] per surface: a seeded surface replays exactly.
//! - Particles advance on the FRAME ([`frame_step`]), which does not run while the engine is
//!   paused: a pause freezes them, and nothing jumps on resume.
//!
//! The graphics crate's GPU `ParticleSystem` stays available to a game directly; this surface is
//! the engine's CPU one, drawn through the same draw lists as everything else.
//!
//! NOT CHECKED against the .NET engine: the default values of the
//! emitter and surface fields (gravity, rates, margins, the fade over life). The .NET samples set
//! the fields they need explicitly; games should too.
//!
//! SAVING (the engine keeps no save of its own): every surface, emitter and particle is readable and settable.

pub mod random;

pub use random::SeededRandom;

use std::fmt;

use crate::draw::{BlendMode, CircleOptions, DrawImageFit, DrawList, FrameResolver, ImageOptions, ImageRegion, LayerDrawContext, LayerDrawContributor};
use crate::engine::{CycleContext, Managers};
use crate::handle::{Handle, HandleArena};
use crate::ids::{EmitterId, EmitterMarker, FrameRef, LayerId, ViewId};
use crate::math::{degrees_to_radians, Color, RectangleF, Transform2D, Vector2};

/// The marker of [`ParticleSurfaceId`].
#[derive(Debug)]
pub enum ParticleSurfaceMarker {}

/// A particle surface of the [`ParticleManager`].
pub type ParticleSurfaceId = Handle<ParticleSurfaceMarker>;

/// Where a surface is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ParticleSurfaceMode {
    /// On a scene layer, in world pixels (drawn by scene rendering with the layer).
    Layer(LayerId),
    /// On a view, in screen pixels (drawn by [`ParticleManager::draw_view`]).
    View(ViewId),
    /// Nowhere by itself: the game draws it with [`ParticleManager::draw_surface`]. Not in .NET.
    Free,
}

/// How spawn positions (jitter) and velocities are spread over their ranges (the .NET
/// `ParticleSpawnDistribution`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ParticleSpawnDistribution {
    /// Evenly over the range.
    #[default]
    Uniform,
    /// A normal curve centred on the middle of the range (standard deviation
    /// `gaussian_std_dev01` times the half-range), clamped to the range: round, dense bursts.
    Gaussian,
}

/// A particle's picture instead of a circle (the .NET `ParticleSprite`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ParticleSprite {
    /// A picture the game resolved (an image-library entry).
    Region(ImageRegion),
    /// A tilesheet frame.
    Frame(FrameRef),
}

/// One live particle (the .NET `Particle`). Every field is plain and settable, from the
/// emitter's `on_spawn` hook or through [`ParticleSurface::particles_mut`].
#[derive(Clone, Debug, PartialEq)]
pub struct Particle {
    /// Position, x.
    pub x: f32,
    /// Position, y.
    pub y: f32,
    /// Velocity, x (pixels per second).
    pub vx: f32,
    /// Velocity, y (pixels per second; positive is down).
    pub vy: f32,
    /// The emitter's gravity, x (pixels per second squared; the surface's is added).
    pub ax: f32,
    /// The emitter's gravity, y.
    pub ay: f32,
    /// The diameter at spawn, in pixels.
    pub size: f32,
    /// The size at the end of life as a multiple of `size` (1 = unchanged).
    pub size_end_scale: f32,
    /// The colour at spawn (its alpha is part of the drawn alpha).
    pub color: Color,
    /// The colour at the end of life, or `None` to keep `color`.
    pub end_color: Option<Color>,
    /// The alpha multiplier at spawn.
    pub alpha_start: f32,
    /// The alpha multiplier at the end of life.
    pub alpha_end: f32,
    /// Rotation in degrees, clockwise (sprites).
    pub rotation: f32,
    /// Rotation speed in degrees per second (the .NET `AngularVel`).
    pub angular_vel: f32,
    /// Seconds lived.
    pub age: f64,
    /// Seconds it lives.
    pub life: f64,
    /// The largest speed (0 = no limit).
    pub max_velocity: f32,
    /// How it blends.
    pub blend: BlendMode,
    /// Its picture, or `None` for a filled circle.
    pub sprite: Option<ParticleSprite>,
    /// The surface emitter it came from (`None` for a burst of an emitter value).
    pub emitter: Option<EmitterId>,
}

impl Particle {
    /// 0 at spawn .. 1 at the end of life.
    pub fn life_fraction(&self) -> f32 {
        if self.life <= 0.0 {
            1.0
        } else {
            (self.age / self.life).clamp(0.0, 1.0) as f32
        }
    }

    /// The colour now (straight alpha).
    pub fn current_color(&self) -> Color {
        match self.end_color {
            Some(end) => self.color.lerp(end, self.life_fraction()),
            None => self.color,
        }
    }

    /// The alpha multiplier now, 0..1.
    pub fn current_alpha(&self) -> f32 {
        crate::math::clamp01(self.alpha_start + (self.alpha_end - self.alpha_start) * self.life_fraction())
    }

    /// The diameter now.
    pub fn current_size(&self) -> f32 {
        (self.size * (1.0 + (self.size_end_scale - 1.0) * self.life_fraction())).max(0.0)
    }

    /// Whether it has lived its life.
    pub fn is_dead(&self) -> bool {
        self.age >= self.life
    }
}

/// The hook an emitter runs on every particle it spawns (the .NET `OnSpawn`), with the
/// surface's generator for reproducible randomness.
pub type ParticleSpawnHook = Box<dyn FnMut(&mut Particle, &mut SeededRandom)>;

/// An emitter (the .NET `ParticleEmitter`): where and how particles are born. Every field is
/// public; ranges are `(min, max)` and either order is accepted.
pub struct ParticleEmitter {
    /// Where particles are born (surface pixels).
    pub position: Vector2,
    /// Particles per second while `enabled` (0 = only bursts).
    pub emit_rate: f32,
    /// Life in seconds.
    pub life_range: (f64, f64),
    /// Starting velocity, x (pixels per second).
    pub velocity_range_x: (f32, f32),
    /// Starting velocity, y (pixels per second; positive is down).
    pub velocity_range_y: (f32, f32),
    /// A polar starting velocity instead of the x / y ranges: speed in pixels per second. Not in
    /// .NET.
    pub speed_range: Option<(f32, f32)>,
    /// The direction of a polar velocity, degrees clockwise from +x (y down). Not in .NET.
    pub angle_range_degrees: (f32, f32),
    /// Diameter in pixels.
    pub size_range: (f32, f32),
    /// Gravity, x (pixels per second squared).
    pub gravity_x: f32,
    /// Gravity, y (positive pulls down; negative makes flames rise).
    pub gravity_y: f32,
    /// Spawn positions spread up to this far either side of `position`, x.
    pub jitter_x: f32,
    /// Spawn positions spread up to this far either side of `position`, y.
    pub jitter_y: f32,
    /// The colour (straight alpha).
    pub color: Color,
    /// The colour at the end of life, or `None` to keep `color`. Not in .NET.
    pub end_color: Option<Color>,
    /// The alpha multiplier at spawn (1). Not in .NET.
    pub alpha_start: f32,
    /// The alpha multiplier at the end of life (0: particles fade out as they age). Not in .NET.
    pub alpha_end: f32,
    /// The size at the end of life as a multiple of the spawn size (1). Not in .NET.
    pub size_end_scale: f32,
    /// Starting rotation in degrees. Not in .NET.
    pub rotation_range_degrees: (f32, f32),
    /// Rotation speed in degrees per second. Not in .NET.
    pub angular_velocity_range: (f32, f32),
    /// The largest speed a particle reaches (0 = no limit).
    pub max_velocity: f32,
    /// How the particles blend.
    pub blend_mode: BlendMode,
    /// A picture for every particle, or `None` for filled circles.
    pub particle_sprite: Option<ParticleSprite>,
    /// How jitter and velocities are spread.
    pub spawn_distribution: ParticleSpawnDistribution,
    /// The standard deviation of the Gaussian spread as a fraction of the half-range (0.33).
    pub gaussian_std_dev01: f32,
    /// Whether it emits continuously (bursts work either way). Not in .NET.
    pub enabled: bool,
    /// The fraction of a particle carried to the next frame by continuous emission.
    pub emit_carry: f64,
    /// The hook run on each spawned particle.
    pub on_spawn: Option<ParticleSpawnHook>,
}

impl Default for ParticleEmitter {
    fn default() -> Self {
        ParticleEmitter {
            position: Vector2::ZERO,
            emit_rate: 0.0,
            life_range: (1.0, 1.0),
            velocity_range_x: (0.0, 0.0),
            velocity_range_y: (0.0, 0.0),
            speed_range: None,
            angle_range_degrees: (0.0, 360.0),
            size_range: (2.0, 2.0),
            gravity_x: 0.0,
            gravity_y: 0.0,
            jitter_x: 0.0,
            jitter_y: 0.0,
            color: Color::WHITE,
            end_color: None,
            alpha_start: 1.0,
            alpha_end: 0.0,
            size_end_scale: 1.0,
            rotation_range_degrees: (0.0, 0.0),
            angular_velocity_range: (0.0, 0.0),
            max_velocity: 0.0,
            blend_mode: BlendMode::Alpha,
            particle_sprite: None,
            spawn_distribution: ParticleSpawnDistribution::Uniform,
            gaussian_std_dev01: 0.33,
            enabled: true,
            emit_carry: 0.0,
            on_spawn: None,
        }
    }
}

impl fmt::Debug for ParticleEmitter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ParticleEmitter")
            .field("position", &self.position)
            .field("emit_rate", &self.emit_rate)
            .field("life_range", &self.life_range)
            .field("velocity_range_x", &self.velocity_range_x)
            .field("velocity_range_y", &self.velocity_range_y)
            .field("speed_range", &self.speed_range)
            .field("size_range", &self.size_range)
            .field("gravity", &(self.gravity_x, self.gravity_y))
            .field("jitter", &(self.jitter_x, self.jitter_y))
            .field("color", &self.color)
            .field("blend_mode", &self.blend_mode)
            .field("spawn_distribution", &self.spawn_distribution)
            .field("enabled", &self.enabled)
            .field("on_spawn", &self.on_spawn.is_some())
            .finish_non_exhaustive()
    }
}

impl ParticleEmitter {
    /// An emitter with the defaults.
    pub fn new() -> ParticleEmitter {
        ParticleEmitter::default()
    }

    /// A copy of every setting except the `on_spawn` hook (a closure cannot be copied).
    pub fn clone_settings(&self) -> ParticleEmitter {
        ParticleEmitter {
            position: self.position,
            emit_rate: self.emit_rate,
            life_range: self.life_range,
            velocity_range_x: self.velocity_range_x,
            velocity_range_y: self.velocity_range_y,
            speed_range: self.speed_range,
            angle_range_degrees: self.angle_range_degrees,
            size_range: self.size_range,
            gravity_x: self.gravity_x,
            gravity_y: self.gravity_y,
            jitter_x: self.jitter_x,
            jitter_y: self.jitter_y,
            color: self.color,
            end_color: self.end_color,
            alpha_start: self.alpha_start,
            alpha_end: self.alpha_end,
            size_end_scale: self.size_end_scale,
            rotation_range_degrees: self.rotation_range_degrees,
            angular_velocity_range: self.angular_velocity_range,
            max_velocity: self.max_velocity,
            blend_mode: self.blend_mode,
            particle_sprite: self.particle_sprite,
            spawn_distribution: self.spawn_distribution,
            gaussian_std_dev01: self.gaussian_std_dev01,
            enabled: self.enabled,
            emit_carry: self.emit_carry,
            on_spawn: None,
        }
    }

    fn spread(&self, random: &mut SeededRandom, range: (f32, f32)) -> f32 {
        match self.spawn_distribution {
            ParticleSpawnDistribution::Uniform => random.range(range.0, range.1),
            ParticleSpawnDistribution::Gaussian => random.gaussian_range(range.0, range.1, self.gaussian_std_dev01),
        }
    }

    /// Makes one particle (the hook included); `None` when the position is not finite.
    fn spawn(&mut self, random: &mut SeededRandom, emitter: Option<EmitterId>) -> Option<Particle> {
        let jx = finite_abs(self.jitter_x);
        let jy = finite_abs(self.jitter_y);
        let x = self.position.x + self.spread(random, (-jx, jx));
        let y = self.position.y + self.spread(random, (-jy, jy));
        if !(x.is_finite() && y.is_finite()) {
            return None;
        }
        let (vx, vy) = match self.speed_range {
            Some(speed) => {
                let s = self.spread(random, speed);
                let a = degrees_to_radians(random.range(self.angle_range_degrees.0, self.angle_range_degrees.1));
                (s * a.cos(), s * a.sin())
            }
            None => (self.spread(random, self.velocity_range_x), self.spread(random, self.velocity_range_y)),
        };
        let mut particle = Particle {
            x,
            y,
            vx,
            vy,
            ax: finite_or(self.gravity_x, 0.0),
            ay: finite_or(self.gravity_y, 0.0),
            size: random.range(self.size_range.0, self.size_range.1).max(0.0),
            size_end_scale: finite_or(self.size_end_scale, 1.0),
            color: self.color,
            end_color: self.end_color,
            alpha_start: finite_or(self.alpha_start, 1.0),
            alpha_end: finite_or(self.alpha_end, 0.0),
            rotation: random.range(self.rotation_range_degrees.0, self.rotation_range_degrees.1),
            angular_vel: random.range(self.angular_velocity_range.0, self.angular_velocity_range.1),
            age: 0.0,
            life: (random.range(self.life_range.0 as f32, self.life_range.1 as f32) as f64).max(0.0),
            max_velocity: finite_abs(self.max_velocity),
            blend: self.blend_mode,
            sprite: self.particle_sprite,
            emitter,
        };
        if let Some(hook) = self.on_spawn.as_mut() {
            hook(&mut particle, random);
        }
        Some(particle)
    }
}

fn finite_or(v: f32, fallback: f32) -> f32 {
    if v.is_finite() {
        v
    } else {
        fallback
    }
}

fn finite_abs(v: f32) -> f32 {
    finite_or(v, 0.0).abs()
}

/// A particle surface (the .NET `ParticleSurface`): emitters, live particles, and where they are
/// drawn. Its plain settings are public fields.
#[derive(Debug)]
pub struct ParticleSurface {
    /// Where it is drawn.
    pub mode: ParticleSurfaceMode,
    /// Its area in its pixels (world pixels on a layer, screen pixels on a view); particles
    /// leaving it (grown by the margins) are removed. Empty = no culling.
    pub bounds: RectangleF,
    /// The game's name for it (the .NET nickname).
    pub name: Option<String>,
    /// The most live particles; spawns beyond it are dropped (counted).
    pub max_particles: usize,
    /// Gravity added to every particle's own, x (pixels per second squared).
    pub gravity_x: f32,
    /// Gravity added to every particle's own, y.
    pub gravity_y: f32,
    /// Scales every emitter's `emit_rate` (the .NET `GlobalEmitScale`, 1).
    pub global_emit_scale: f32,
    /// How far past the bounds particles live on, x (the .NET `CullingMarginX`).
    pub culling_margin_x: f32,
    /// How far past the bounds particles live on, y.
    pub culling_margin_y: f32,
    /// Whether it is drawn (it still simulates while hidden).
    pub visible: bool,
    /// Whether it simulates (a frozen surface keeps its particles still).
    pub active: bool,
    /// Orders surfaces drawn at the same place (lower first).
    pub z_order: i32,
    /// Its generator.
    pub random: SeededRandom,
    /// Spawns dropped because the surface was full.
    pub dropped_count: u64,
    /// The order it was created in (kept by the manager).
    pub sequence: u64,
    emitters: HandleArena<ParticleEmitter, EmitterMarker>,
    emitter_order: Vec<EmitterId>,
    particles: Vec<Particle>,
}

impl ParticleSurface {
    /// The default `max_particles`.
    pub const DEFAULT_MAX_PARTICLES: usize = 2000;
    /// The default culling margins.
    pub const DEFAULT_CULLING_MARGIN: f32 = 64.0;

    /// A surface with no emitters (the .NET constructor `(host, layerOrView, bounds, nickname,
    /// maxParticles)`).
    pub fn new(mode: ParticleSurfaceMode, bounds: RectangleF, name: Option<&str>, max_particles: usize) -> ParticleSurface {
        ParticleSurface {
            mode,
            bounds,
            name: name.map(str::to_string),
            max_particles,
            gravity_x: 0.0,
            gravity_y: 0.0,
            global_emit_scale: 1.0,
            culling_margin_x: Self::DEFAULT_CULLING_MARGIN,
            culling_margin_y: Self::DEFAULT_CULLING_MARGIN,
            visible: true,
            active: true,
            z_order: 0,
            random: SeededRandom::default(),
            dropped_count: 0,
            sequence: 0,
            emitters: HandleArena::new(),
            emitter_order: Vec::new(),
            particles: Vec::new(),
        }
    }

    /// Adds an emitter (the .NET `Emitters.Add`).
    pub fn add_emitter(&mut self, emitter: ParticleEmitter) -> EmitterId {
        let id = self.emitters.insert(emitter);
        self.emitter_order.push(id);
        id
    }

    /// Puts an emitter back under a known id (a developer's own restore); it is ordered last.
    pub fn insert_emitter_at(&mut self, id: EmitterId, emitter: ParticleEmitter) {
        self.emitters.insert_at(id, emitter);
        self.emitter_order.retain(|e| *e != id);
        self.emitter_order.push(id);
    }

    /// Removes an emitter (its particles live on).
    pub fn remove_emitter(&mut self, id: EmitterId) -> Option<ParticleEmitter> {
        self.emitter_order.retain(|e| *e != id);
        self.emitters.remove(id)
    }

    /// Removes every emitter.
    pub fn clear_emitters(&mut self) {
        self.emitters.clear();
        self.emitter_order.clear();
    }

    /// An emitter.
    pub fn emitter(&self, id: EmitterId) -> Option<&ParticleEmitter> {
        self.emitters.get(id)
    }

    /// An emitter, for changing (move it, change its rate).
    pub fn emitter_mut(&mut self, id: EmitterId) -> Option<&mut ParticleEmitter> {
        self.emitters.get_mut(id)
    }

    /// The emitters' ids, in the order added.
    pub fn emitter_ids(&self) -> Vec<EmitterId> {
        self.emitter_order.clone()
    }

    /// The live particles.
    pub fn particles(&self) -> &[Particle] {
        &self.particles
    }

    /// The live particles, for changing, adding or removing.
    pub fn particles_mut(&mut self) -> &mut Vec<Particle> {
        &mut self.particles
    }

    /// How many particles are alive (the .NET `ActiveParticleCount`).
    pub fn active_particle_count(&self) -> usize {
        self.particles.len()
    }

    /// Removes every live particle (emitters stay).
    pub fn clear(&mut self) {
        self.particles.clear();
    }

    /// Spawns `count` particles at once from an emitter value (the .NET `Burst(emitter, count)`);
    /// returns how many were spawned (fewer when the surface fills up).
    pub fn burst(&mut self, emitter: &mut ParticleEmitter, count: usize) -> usize {
        let mut sink = self.sink();
        sink.spawn(emitter, None, count, 0.0)
    }

    /// Spawns `count` particles at once from one of the surface's emitters (0 when there is no
    /// such emitter).
    pub fn burst_emitter(&mut self, id: EmitterId, count: usize) -> usize {
        let ParticleSurface { emitters, particles, random, dropped_count, max_particles, gravity_x, gravity_y, .. } = self;
        let Some(emitter) = emitters.get_mut(id) else { return 0 };
        let mut sink = Sink { particles, random, dropped: dropped_count, max: *max_particles, gx: *gravity_x, gy: *gravity_y };
        sink.spawn(emitter, Some(id), count, 0.0)
    }

    fn sink(&mut self) -> Sink<'_> {
        Sink {
            particles: &mut self.particles,
            random: &mut self.random,
            dropped: &mut self.dropped_count,
            max: self.max_particles,
            gx: self.gravity_x,
            gy: self.gravity_y,
        }
    }

    /// Advances the surface by `delta_seconds` (NaN, infinite or negative count as 0): moves and
    /// ages the particles, removes the dead and the culled, then emits continuously.
    pub fn update(&mut self, delta_seconds: f64) {
        if !self.active {
            return;
        }
        let dt = if delta_seconds.is_finite() && delta_seconds > 0.0 { delta_seconds as f32 } else { 0.0 };
        let (gx, gy) = (finite_or(self.gravity_x, 0.0), finite_or(self.gravity_y, 0.0));
        for p in self.particles.iter_mut() {
            integrate(p, dt, gx, gy);
        }
        let keep = self.cull_area();
        self.particles.retain(|p| !p.is_dead() && keep.is_none_or(|r| inside(r, p)));
        if dt <= 0.0 {
            return;
        }
        let scale = finite_or(self.global_emit_scale, 0.0).max(0.0) as f64;
        let ParticleSurface { emitters, emitter_order, particles, random, dropped_count, max_particles, .. } = self;
        let mut sink = Sink { particles, random, dropped: dropped_count, max: *max_particles, gx, gy };
        for &id in emitter_order.iter() {
            let Some(emitter) = emitters.get_mut(id) else { continue };
            if !emitter.enabled {
                continue;
            }
            let rate = finite_or(emitter.emit_rate, 0.0).max(0.0) as f64 * scale;
            emitter.emit_carry = if emitter.emit_carry.is_finite() { emitter.emit_carry.max(0.0) } else { 0.0 } + rate * dt as f64;
            let whole = emitter.emit_carry.floor();
            emitter.emit_carry -= whole;
            // Spawning stops when the surface is full; the rest are counted as dropped.
            let count = whole.min(u32::MAX as f64) as usize;
            if count > 0 {
                sink.spawn(emitter, Some(id), count, dt);
            }
        }
    }

    fn cull_area(&self) -> Option<RectangleF> {
        if self.bounds.width <= 0.0 || self.bounds.height <= 0.0 || !(self.bounds.x.is_finite() && self.bounds.y.is_finite()) {
            return None;
        }
        Some(self.bounds.inflate(finite_abs(self.culling_margin_x), finite_abs(self.culling_margin_y)))
    }

    /// Draws the particles into a list through a transform (surface pixels to the list's), culled
    /// to `visible` (surface pixels) when given. Nothing is drawn while not `visible`.
    pub fn draw(&self, transform: Transform2D, visible: Option<RectangleF>, out: &mut DrawList) {
        if !self.visible || self.particles.is_empty() {
            return;
        }
        let pushed = !transform.is_identity();
        if pushed {
            out.push_transform(transform);
        }
        let mut blend = BlendMode::Alpha;
        for p in &self.particles {
            let size = p.current_size();
            if let Some(v) = visible {
                let half = size * 0.5;
                if p.x + half < v.left() || p.x - half > v.right() || p.y + half < v.top() || p.y - half > v.bottom() {
                    continue;
                }
            }
            if p.blend != blend {
                blend = p.blend;
                out.set_blend(blend);
            }
            let alpha = p.current_alpha();
            let color = p.current_color();
            match p.sprite {
                None => out.circle(p.x, p.y, size * 0.5, color, CircleOptions { alpha, ..CircleOptions::default() }),
                Some(sprite) => {
                    let options = ImageOptions { rotation: p.rotation, alpha: alpha * color.a as f32 / 255.0, fit: DrawImageFit::Stretch, tint: color.with_alpha(255) };
                    match sprite {
                        ParticleSprite::Region(region) => out.image_region(region, p.x, p.y, size, size, options),
                        ParticleSprite::Frame(frame) => out.image_frame(frame, p.x, p.y, size, size, options),
                    };
                }
            }
        }
        if blend != BlendMode::Alpha {
            out.set_blend(BlendMode::Alpha);
        }
        if pushed {
            out.pop_transform();
        }
    }
}

fn integrate(p: &mut Particle, dt: f32, gx: f32, gy: f32) {
    if dt <= 0.0 {
        return;
    }
    p.vx += (p.ax + gx) * dt;
    p.vy += (p.ay + gy) * dt;
    if p.max_velocity > 0.0 {
        let speed = (p.vx * p.vx + p.vy * p.vy).sqrt();
        if speed > p.max_velocity {
            let k = p.max_velocity / speed;
            p.vx *= k;
            p.vy *= k;
        }
    }
    p.x += p.vx * dt;
    p.y += p.vy * dt;
    p.rotation += p.angular_vel * dt;
    p.age += dt as f64;
}

/// Where spawned particles go: the parts of a surface a spawn changes.
struct Sink<'a> {
    particles: &'a mut Vec<Particle>,
    random: &'a mut SeededRandom,
    dropped: &'a mut u64,
    max: usize,
    gx: f32,
    gy: f32,
}

impl Sink<'_> {
    fn spawn(&mut self, emitter: &mut ParticleEmitter, id: Option<EmitterId>, count: usize, spread_seconds: f32) -> usize {
        let mut spawned = 0;
        for _ in 0..count {
            if self.particles.len() >= self.max {
                *self.dropped += (count - spawned) as u64;
                break;
            }
            if let Some(mut p) = emitter.spawn(self.random, id) {
                if spread_seconds > 0.0 {
                    // Born at a random moment inside the frame, so a steady stream does not clump.
                    let dt = self.random.next_f32() * spread_seconds;
                    integrate(&mut p, dt, finite_or(self.gx, 0.0), finite_or(self.gy, 0.0));
                }
                self.particles.push(p);
                spawned += 1;
            }
        }
        spawned
    }
}

fn inside(r: RectangleF, p: &Particle) -> bool {
    p.x >= r.left() && p.x <= r.right() && p.y >= r.top() && p.y <= r.bottom()
}

/// The particle surfaces of the engine (`Managers::particles`).
#[derive(Debug, Default)]
pub struct ParticleManager {
    surfaces: HandleArena<ParticleSurface, ParticleSurfaceMarker>,
    next_sequence: u64,
}

impl ParticleManager {
    /// No surfaces.
    pub fn new() -> ParticleManager {
        ParticleManager::default()
    }

    /// Makes a surface (the .NET `new ParticleSurface(host, layerOrView, bounds, nickname,
    /// maxParticles)`). Each new surface's generator gets its own seed (set `random` for a seed
    /// of your own).
    pub fn create_surface(&mut self, mode: ParticleSurfaceMode, bounds: RectangleF, name: Option<&str>, max_particles: usize) -> ParticleSurfaceId {
        let mut surface = ParticleSurface::new(mode, bounds, name, max_particles);
        surface.random = SeededRandom::new(0x5EED_0000 + self.next_sequence);
        self.insert_surface(surface)
    }

    /// Adds a surface built by the caller (its sequence is set by the manager).
    pub fn insert_surface(&mut self, mut surface: ParticleSurface) -> ParticleSurfaceId {
        surface.sequence = self.next_sequence;
        self.next_sequence += 1;
        self.surfaces.insert(surface)
    }

    /// Puts a surface back under a known id (a developer's own restore).
    pub fn insert_surface_at(&mut self, id: ParticleSurfaceId, surface: ParticleSurface) {
        self.next_sequence = self.next_sequence.max(surface.sequence + 1);
        self.surfaces.insert_at(id, surface);
    }

    /// Removes a surface (the .NET `Dispose`).
    pub fn remove_surface(&mut self, id: ParticleSurfaceId) -> Option<ParticleSurface> {
        self.surfaces.remove(id)
    }

    /// A surface.
    pub fn surface(&self, id: ParticleSurfaceId) -> Option<&ParticleSurface> {
        self.surfaces.get(id)
    }

    /// A surface, for changing.
    pub fn surface_mut(&mut self, id: ParticleSurfaceId) -> Option<&mut ParticleSurface> {
        self.surfaces.get_mut(id)
    }

    /// The surface with a name.
    pub fn find_surface(&self, name: &str) -> Option<ParticleSurfaceId> {
        self.surfaces.iter().find(|(_, s)| s.name.as_deref() == Some(name)).map(|(id, _)| id)
    }

    /// Every surface id in drawing order (z order, then creation order).
    pub fn surface_ids(&self) -> Vec<ParticleSurfaceId> {
        let mut ids: Vec<(i32, u64, ParticleSurfaceId)> = self.surfaces.iter().map(|(id, s)| (s.z_order, s.sequence, id)).collect();
        ids.sort();
        ids.into_iter().map(|(_, _, id)| id).collect()
    }

    /// Spawns `count` particles on a surface from an emitter value; 0 when there is no such
    /// surface.
    pub fn burst(&mut self, surface: ParticleSurfaceId, emitter: &mut ParticleEmitter, count: usize) -> usize {
        self.surfaces.get_mut(surface).map_or(0, |s| s.burst(emitter, count))
    }

    /// Removes the live particles of one surface.
    pub fn clear(&mut self, surface: ParticleSurfaceId) {
        if let Some(s) = self.surfaces.get_mut(surface) {
            s.clear();
        }
    }

    /// Removes the live particles of every surface.
    pub fn clear_all(&mut self) {
        for (_, s) in self.surfaces.iter_mut() {
            s.clear();
        }
    }

    /// Live particles on every surface.
    pub fn active_particle_count(&self) -> usize {
        self.surfaces.iter().map(|(_, s)| s.active_particle_count()).sum()
    }

    /// Advances every surface by `delta_seconds`.
    pub fn update(&mut self, delta_seconds: f64) {
        for (_, s) in self.surfaces.iter_mut() {
            s.update(delta_seconds);
        }
    }

    /// Draws one surface into a list through a transform (for FREE surfaces, or any surface the
    /// game draws itself).
    pub fn draw_surface(&self, id: ParticleSurfaceId, transform: Transform2D, out: &mut DrawList) {
        if let Some(s) = self.surfaces.get(id) {
            s.draw(transform, None, out);
        }
    }

    /// Draws the surfaces on a view (screen pixels), in z order. Scene rendering calls it after the
    /// view's layers; a game without scenes may call it itself.
    pub fn draw_view(&self, view: ViewId, out: &mut DrawList) {
        for id in self.surface_ids() {
            let s = &self.surfaces.get(id).expect("listed");
            if s.mode == ParticleSurfaceMode::View(view) {
                s.draw(Transform2D::IDENTITY, None, out);
            }
        }
    }
}

impl LayerDrawContributor for ParticleManager {
    fn draw_layer(&self, ctx: &LayerDrawContext, frames: &dyn FrameResolver, out: &mut DrawList) {
        let _ = frames;
        for id in self.surface_ids() {
            let s = &self.surfaces.get(id).expect("listed");
            if s.mode == ParticleSurfaceMode::Layer(ctx.layer) {
                s.draw(ctx.world_to_screen, Some(ctx.visible_world), out);
            }
        }
    }
}

/// Advances every surface by one frame (the engine calls it once per frame
/// while running and not paused, with the frame's delta).
pub fn frame_step(m: &mut Managers, ctx: &CycleContext) {
    m.particles.update(ctx.delta_seconds);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw::{DrawCommand, NoFrames};
    use crate::ids::{SceneId, TextureId};

    fn free_surface() -> ParticleSurface {
        ParticleSurface::new(ParticleSurfaceMode::Free, RectangleF::new(0.0, 0.0, 1000.0, 1000.0), Some("test"), 100)
    }

    fn spark() -> ParticleEmitter {
        ParticleEmitter {
            position: Vector2::new(500.0, 500.0),
            life_range: (1.0, 1.0),
            velocity_range_x: (-10.0, 10.0),
            velocity_range_y: (-10.0, 10.0),
            size_range: (2.0, 4.0),
            ..ParticleEmitter::default()
        }
    }

    #[test]
    fn burst_spawns_inside_the_ranges() {
        let mut s = free_surface();
        let mut e = ParticleEmitter { jitter_x: 5.0, jitter_y: 3.0, ..spark() };
        assert_eq!(s.burst(&mut e, 50), 50);
        assert_eq!(s.active_particle_count(), 50);
        for p in s.particles() {
            assert!((495.0..=505.0).contains(&p.x) && (497.0..=503.0).contains(&p.y));
            assert!((-10.0..=10.0).contains(&p.vx) && (-10.0..=10.0).contains(&p.vy));
            assert!((2.0..=4.0).contains(&p.size));
            assert_eq!(p.emitter, None);
        }
    }

    #[test]
    fn a_full_surface_drops_and_counts() {
        let mut s = free_surface();
        assert_eq!(s.burst(&mut spark(), 150), 100);
        assert_eq!(s.dropped_count, 50);
        assert_eq!(s.burst(&mut spark(), 1), 0);
        assert_eq!(s.dropped_count, 51);
    }

    #[test]
    fn continuous_emission_follows_the_rate_and_global_scale() {
        let mut s = free_surface();
        s.max_particles = 10_000;
        let id = s.add_emitter(ParticleEmitter { emit_rate: 90.0, life_range: (100.0, 100.0), ..spark() });
        for _ in 0..60 {
            s.update(1.0 / 60.0);
        }
        assert!((89..=91).contains(&s.active_particle_count()), "{}", s.active_particle_count());
        assert!(s.particles().iter().all(|p| p.emitter == Some(id)));
        s.clear();
        s.global_emit_scale = 0.5;
        for _ in 0..60 {
            s.update(1.0 / 60.0);
        }
        assert!((44..=46).contains(&s.active_particle_count()));
        s.emitter_mut(id).unwrap().enabled = false;
        s.clear();
        s.update(1.0);
        assert_eq!(s.active_particle_count(), 0);
        // A slow rate carries fractions across frames.
        s.emitter_mut(id).unwrap().enabled = true;
        s.emitter_mut(id).unwrap().emit_rate = 0.65;
        s.global_emit_scale = 1.0;
        let mut n = 0;
        for _ in 0..200 {
            s.update(0.05);
            n = s.active_particle_count();
        }
        assert_eq!(n, 6);
    }

    #[test]
    fn particles_move_with_gravity_age_and_die() {
        let mut s = free_surface();
        s.gravity_y = 10.0;
        let mut e = ParticleEmitter { velocity_range_x: (100.0, 100.0), velocity_range_y: (0.0, 0.0), gravity_y: 10.0, life_range: (1.0, 1.0), ..spark() };
        s.burst(&mut e, 1);
        s.update(0.5);
        let p = &s.particles()[0];
        assert!((p.x - 550.0).abs() < 1e-3);
        assert!((p.vy - 10.0).abs() < 1e-3, "surface + emitter gravity");
        assert!((p.life_fraction() - 0.5).abs() < 1e-6);
        assert!((p.current_alpha() - 0.5).abs() < 1e-6, "fades out over life by default");
        s.update(0.5);
        assert_eq!(s.active_particle_count(), 0);
    }

    #[test]
    fn max_velocity_limits_speed() {
        let mut s = free_surface();
        let mut e = ParticleEmitter { velocity_range_x: (300.0, 300.0), velocity_range_y: (400.0, 400.0), max_velocity: 100.0, life_range: (10.0, 10.0), ..spark() };
        s.burst(&mut e, 1);
        s.update(0.01);
        let p = &s.particles()[0];
        assert!(((p.vx * p.vx + p.vy * p.vy).sqrt() - 100.0).abs() < 1e-3);
    }

    #[test]
    fn particles_leaving_the_bounds_plus_margin_are_culled() {
        let mut s = free_surface();
        s.culling_margin_x = 10.0;
        let mut e = ParticleEmitter { position: Vector2::new(995.0, 500.0), velocity_range_x: (100.0, 100.0), velocity_range_y: (0.0, 0.0), life_range: (10.0, 10.0), ..spark() };
        s.burst(&mut e, 1);
        s.update(0.1);
        assert_eq!(s.active_particle_count(), 1, "1005 is inside the margin");
        s.update(0.1);
        assert_eq!(s.active_particle_count(), 0);
        // Empty bounds cull nothing.
        let mut open = ParticleSurface::new(ParticleSurfaceMode::Free, RectangleF::EMPTY, None, 10);
        open.burst(&mut ParticleEmitter { position: Vector2::new(-1e6, 0.0), life_range: (5.0, 5.0), ..spark() }, 1);
        open.update(0.1);
        assert_eq!(open.active_particle_count(), 1);
    }

    #[test]
    fn the_spawn_hook_changes_particles() {
        let mut s = free_surface();
        let mut e = spark();
        e.on_spawn = Some(Box::new(|p: &mut Particle, r: &mut SeededRandom| {
            p.color = Color::RED;
            p.x = r.range(0.0, 1.0);
        }));
        s.burst(&mut e, 3);
        assert!(s.particles().iter().all(|p| p.color == Color::RED && p.x <= 1.0));
        assert!(format!("{e:?}").contains("on_spawn: true"));
        assert!(e.clone_settings().on_spawn.is_none());
    }

    #[test]
    fn polar_velocity_and_gaussian_spread() {
        let mut s = free_surface();
        let mut e = ParticleEmitter { speed_range: Some((50.0, 50.0)), angle_range_degrees: (90.0, 90.0), ..spark() };
        s.burst(&mut e, 1);
        let p = &s.particles()[0];
        assert!(p.vx.abs() < 1e-3 && (p.vy - 50.0).abs() < 1e-3, "90 degrees clockwise is straight down");
        let mut g = ParticleEmitter { spawn_distribution: ParticleSpawnDistribution::Gaussian, gaussian_std_dev01: 0.1, jitter_x: 100.0, ..spark() };
        s.clear();
        s.burst(&mut g, 100);
        let near = s.particles().iter().filter(|p| (p.x - 500.0).abs() < 30.0).count();
        assert!(near > 90, "{near}");
    }

    #[test]
    fn same_seed_same_particles() {
        let run = || {
            let mut s = free_surface();
            s.random = SeededRandom::new(11);
            s.add_emitter(ParticleEmitter { emit_rate: 50.0, ..spark() });
            for _ in 0..10 {
                s.update(1.0 / 60.0);
            }
            s.particles().to_vec()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn bad_numbers_do_not_spawn_or_move() {
        let mut s = free_surface();
        assert_eq!(s.burst(&mut ParticleEmitter { position: Vector2::new(f32::NAN, 0.0), ..spark() }, 5), 0);
        let mut e = ParticleEmitter { life_range: (f64::NAN, 2.0), size_range: (-5.0, -1.0), jitter_x: f32::NAN, ..spark() };
        assert_eq!(s.burst(&mut e, 1), 1);
        assert_eq!(s.particles()[0].size, 0.0);
        assert_eq!(s.particles()[0].life, 2.0);
        let mut no_life = ParticleEmitter { life_range: (f64::NAN, f64::INFINITY), ..spark() };
        s.burst(&mut no_life, 1);
        assert_eq!(s.particles()[1].life, 0.0, "no finite life: it dies at the next update");
        let before = s.particles()[0].clone();
        s.update(f64::NAN);
        s.update(-1.0);
        assert_eq!(s.particles()[0].x, before.x);
        assert_eq!(s.active_particle_count(), 1, "the lifeless one died");
        s.add_emitter(ParticleEmitter { emit_rate: f32::NAN, ..spark() });
        s.update(1.0);
    }

    #[test]
    fn drawing_makes_circles_or_images_with_blend_changes() {
        let mut s = free_surface();
        s.burst(&mut ParticleEmitter { size_range: (4.0, 4.0), color: Color::YELLOW, ..spark() }, 1);
        let region = ImageRegion::new(TextureId(3), RectangleF::new(0.0, 0.0, 8.0, 8.0));
        s.burst(&mut ParticleEmitter { particle_sprite: Some(ParticleSprite::Region(region)), blend_mode: BlendMode::Additive, ..spark() }, 1);
        let mut out = DrawList::new();
        s.draw(Transform2D::translation(Vector2::new(10.0, 0.0)), None, &mut out);
        let kinds: Vec<&str> = out
            .commands()
            .iter()
            .map(|c| match c {
                DrawCommand::PushTransform(_) => "push",
                DrawCommand::PopTransform => "pop",
                DrawCommand::Circle(c) => {
                    assert_eq!(c.radius, 2.0);
                    assert_eq!(c.fill, Color::YELLOW);
                    "circle"
                }
                DrawCommand::Image(i) => {
                    assert_eq!(i.fit, DrawImageFit::Stretch);
                    "image"
                }
                DrawCommand::SetBlend(BlendMode::Additive) => "additive",
                DrawCommand::SetBlend(BlendMode::Alpha) => "alpha",
                _ => "other",
            })
            .collect();
        assert_eq!(kinds, ["push", "circle", "additive", "image", "alpha", "pop"]);
        s.visible = false;
        let mut hidden = DrawList::new();
        s.draw(Transform2D::IDENTITY, None, &mut hidden);
        assert_eq!(hidden.count(), 0);
    }

    #[test]
    fn over_life_colour_and_size() {
        let mut s = free_surface();
        s.burst(&mut ParticleEmitter { color: Color::BLACK, end_color: Some(Color::WHITE), size_end_scale: 3.0, size_range: (2.0, 2.0), alpha_end: 1.0, ..spark() }, 1);
        s.particles_mut()[0].age = 0.5;
        let p = &s.particles()[0];
        assert_eq!(p.current_color(), Color::rgb(128, 128, 128));
        assert_eq!(p.current_size(), 4.0);
        assert_eq!(p.current_alpha(), 1.0);
    }

    #[test]
    fn the_manager_draws_layer_and_view_surfaces_where_they_belong() {
        let mut m = ParticleManager::new();
        let layer: LayerId = Handle::from_parts(2, 0);
        let other: LayerId = Handle::from_parts(3, 0);
        let view: ViewId = Handle::from_parts(0, 0);
        let on_layer = m.create_surface(ParticleSurfaceMode::Layer(layer), RectangleF::new(0.0, 0.0, 100.0, 100.0), Some("world"), 10);
        let on_view = m.create_surface(ParticleSurfaceMode::View(view), RectangleF::new(0.0, 0.0, 100.0, 100.0), Some("hud"), 10);
        m.burst(on_layer, &mut ParticleEmitter { position: Vector2::new(50.0, 50.0), ..spark() }, 2);
        m.burst(on_view, &mut ParticleEmitter { position: Vector2::new(50.0, 50.0), ..spark() }, 3);
        assert_eq!(m.active_particle_count(), 5);
        assert_eq!(m.find_surface("hud"), Some(on_view));
        let ctx = |l: LayerId, visible: RectangleF| LayerDrawContext {
            scene: SceneId::from_parts(0, 0),
            layer: l,
            view,
            world_to_screen: Transform2D::IDENTITY,
            visible_world: visible,
            zoom: 1.0,
            time: 0.0,
            image_index: 0,
            image_offsets: &[Vector2::ZERO],
        };
        let mut out = DrawList::new();
        m.draw_layer(&ctx(layer, RectangleF::new(0.0, 0.0, 100.0, 100.0)), &NoFrames, &mut out);
        assert_eq!(out.count(), 2);
        let mut culled = DrawList::new();
        m.draw_layer(&ctx(layer, RectangleF::new(500.0, 500.0, 10.0, 10.0)), &NoFrames, &mut culled);
        assert_eq!(culled.count(), 0, "culled to the visible world");
        let mut none = DrawList::new();
        m.draw_layer(&ctx(other, RectangleF::new(0.0, 0.0, 100.0, 100.0)), &NoFrames, &mut none);
        assert_eq!(none.count(), 0);
        let mut hud = DrawList::new();
        m.draw_view(view, &mut hud);
        assert_eq!(hud.count(), 3);
        let mut direct = DrawList::new();
        m.draw_surface(on_view, Transform2D::IDENTITY, &mut direct);
        assert_eq!(direct.count(), 3);
        m.clear(on_view);
        assert_eq!(m.active_particle_count(), 2);
        m.clear_all();
        assert_eq!(m.active_particle_count(), 0);
        assert!(m.remove_surface(on_layer).is_some());
        assert_eq!(m.surface_ids(), [on_view]);
        assert_eq!(m.burst(on_layer, &mut spark(), 1), 0);
    }

    #[test]
    fn frame_step_advances_every_surface() {
        let mut managers = Managers::default();
        let id = managers.particles.create_surface(ParticleSurfaceMode::Free, RectangleF::EMPTY, None, 10);
        let e = managers.particles.surface_mut(id).unwrap().add_emitter(ParticleEmitter { emit_rate: 60.0, ..spark() });
        frame_step(&mut managers, &CycleContext { delta_seconds: 0.5, time: 0.5, frame_number: 1, step: None });
        assert_eq!(managers.particles.surface(id).unwrap().active_particle_count(), 10);
        assert_eq!(managers.particles.surface(id).unwrap().dropped_count, 20);
        assert_eq!(managers.particles.surface_mut(id).unwrap().burst_emitter(e, 1), 0);
    }

    #[test]
    fn public_api_round_trip_rebuilds_surfaces() {
        let mut m = ParticleManager::new();
        let id = m.create_surface(ParticleSurfaceMode::Free, RectangleF::new(0.0, 0.0, 1000.0, 1000.0), Some("fx"), 500);
        {
            let s = m.surface_mut(id).unwrap();
            s.gravity_y = 30.0;
            s.z_order = 4;
            s.add_emitter(ParticleEmitter { emit_rate: 40.0, ..spark() });
            s.add_emitter(ParticleEmitter { emit_rate: 10.0, color: Color::CYAN, ..spark() });
        }
        for _ in 0..20 {
            m.update(1.0 / 60.0);
        }
        // Read everything ...
        let s = m.surface(id).unwrap();
        let mut copy = ParticleSurface::new(s.mode, s.bounds, s.name.as_deref(), s.max_particles);
        copy.gravity_x = s.gravity_x;
        copy.gravity_y = s.gravity_y;
        copy.global_emit_scale = s.global_emit_scale;
        copy.culling_margin_x = s.culling_margin_x;
        copy.culling_margin_y = s.culling_margin_y;
        copy.visible = s.visible;
        copy.active = s.active;
        copy.z_order = s.z_order;
        copy.random = s.random;
        copy.dropped_count = s.dropped_count;
        copy.sequence = s.sequence;
        for e in s.emitter_ids() {
            copy.insert_emitter_at(e, s.emitter(e).unwrap().clone_settings());
        }
        *copy.particles_mut() = s.particles().to_vec();
        // ... and set it into a fresh manager.
        let mut r = ParticleManager::new();
        r.insert_surface_at(id, copy);
        assert_eq!(r.surface_ids(), m.surface_ids());
        m.update(0.1);
        r.update(0.1);
        assert_eq!(r.surface(id).unwrap().particles(), m.surface(id).unwrap().particles());
        assert_eq!(r.surface(id).unwrap().emitter_ids(), m.surface(id).unwrap().emitter_ids());
        let later = r.create_surface(ParticleSurfaceMode::Free, RectangleF::EMPTY, None, 1);
        assert_eq!(*r.surface_ids().first().unwrap(), later, "z 0 sorts before z 4");
    }
}
