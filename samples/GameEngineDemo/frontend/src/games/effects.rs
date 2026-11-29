//! PARTICLES, LIGHT AND EFFECTS: a particle fountain on the scene's ground layer (and a burst where you click),
//! a torch that follows the mouse with DARKNESS over the view that the torch reveals (key L switches the darkness),
//! the DISPLAY EFFECTS on the view (fade, slide, fill, erase, zoom, earthquake: the page's buttons), a SPLASH
//! overlay, a HEALTH BAR over the runner, and TIMERS: a repeating one that takes health away and a one-time one.

use codebrix_gameengine::components::{ComponentEvent, HealthBar, HealthBarAnchor, SplashImage, SplashOptions, SplashOverlay};
use codebrix_gameengine::draw::DrawList;
use codebrix_gameengine::effects::{DisplayEffect, EffectDirection, EffectTarget};
use codebrix_gameengine::ids::{ComponentId, EffectId, LightId, TimerId};
use codebrix_gameengine::input::keyboard::KeyCode;
use codebrix_gameengine::input::mouse::{MouseButton, MouseEventKind};
use codebrix_gameengine::lighting::{DarknessOverlayId, TrackOptions};
use codebrix_gameengine::math::{Color, RectangleF, Vector2};
use codebrix_gameengine::particles::{ParticleEmitter, ParticleSurfaceId, ParticleSurfaceMode, SeededRandom};
use codebrix_gameengine::timers::{TimerCycles, TimerType};
use codebrix_gameengine::{Engine, FixedUpdateStep, FrameTime, Game};

use super::hud;
use super::scenes::{self, World};
use crate::games::first_run::{SHEET, SHIP};

/// The display effects the page offers, by name.
pub const EFFECTS: [&str; 9] = ["fade out", "fade in", "slide in", "slide out", "fill", "erase", "zoom in", "zoom out", "earthquake"];

/// A display effect by its name (1 second each; the zoom to 2x).
pub fn effect_named(name: &str) -> Option<DisplayEffect> {
    Some(match name {
        "fade out" => DisplayEffect::fade_out(1.0),
        "fade in" => DisplayEffect::fade_in(1.0),
        "slide in" => DisplayEffect::slide_in(EffectDirection::FromLeftToRight, 1.0),
        "slide out" => DisplayEffect::slide_out(EffectDirection::FromLeftToRight, 1.0),
        "fill" => DisplayEffect::fill(EffectDirection::FromLeftToRight, 1.0),
        "erase" => DisplayEffect::erase(EffectDirection::FromLeftToRight, 1.0),
        "zoom in" => DisplayEffect::zoom_in(2.0, 1.0),
        "zoom out" => DisplayEffect::zoom_out(2.0, 1.0),
        "earthquake" => DisplayEffect::earthquake(1.0),
        _ => return None,
    })
}

/// The game.
#[derive(Default)]
pub struct EffectsGame {
    hud: DrawList,
    /// The world (the scene of the Scenes page, built over the engine).
    pub world: Option<World>,
    /// The fountain's particle surface.
    pub surface: Option<ParticleSurfaceId>,
    /// The torch.
    pub torch: Option<LightId>,
    /// The darkness over the view (while on).
    pub darkness: Option<DarknessOverlayId>,
    /// The health bar over the runner.
    pub bar: Option<ComponentId>,
    /// The splash, while it shows.
    pub splash: Option<ComponentId>,
    /// Splash and component events seen.
    pub component_events: Vec<ComponentEvent>,
    /// The repeating timer's ticks.
    pub ticks: u32,
    /// The one-time timer's ticks.
    pub once_ticks: u32,
    /// The repeating timer.
    pub repeating: Option<TimerId>,
    /// The last display effect run.
    pub effect: Option<EffectId>,
    /// Particles burst by clicks.
    pub burst: usize,
}

impl EffectsGame {
    /// Builds everything over the engine (the scene sheet must be loadable).
    pub fn build(engine: &mut Engine) -> EffectsGame {
        let mut g = EffectsGame::default();
        let Some(frames) = scenes::load_sheet(engine) else { return g };
        let Some(world) = scenes::build_world(engine, frames) else { return g };
        g.world = Some(world);
        let m = &mut engine.managers;
        let surface = m.particles.create_surface(ParticleSurfaceMode::Layer(world.ground), RectangleF::new(0.0, 0.0, 960.0, 192.0), Some("fountain"), 600);
        if let Some(s) = m.particles.surface_mut(surface) {
            s.random = SeededRandom::new(11);
            s.add_emitter(ParticleEmitter {
                position: Vector2::new(200.0, 158.0),
                emit_rate: 60.0,
                life_range: (0.6, 1.2),
                velocity_range_x: (-25.0, 25.0),
                velocity_range_y: (-110.0, -70.0),
                size_range: (1.5, 3.0),
                gravity_y: 120.0,
                color: Color::rgb(120, 200, 255),
                end_color: Some(Color::rgb(255, 255, 255)),
                alpha_end: 0.0,
                ..ParticleEmitter::default()
            });
        }
        g.surface = Some(surface);
        g.torch = Some(m.lighting.add_radial_light(Color::rgb(255, 200, 130), world.ground, Vector2::new(120.0, 120.0), 50.0, Some("torch")));
        if let Some(t) = g.torch.and_then(|t| m.lighting.light_mut(t)) {
            t.flicker_enabled = true;
        }
        if let Ok(bar) = HealthBar::new(world.ground, HealthBarAnchor::Sprite(world.runner), 100.0, None, None) {
            g.bar = Some(m.components.add_health_bar(bar));
        }
        g.repeating = m.timers.add(Some("drain"), TimerType::PreCycle, TimerCycles::Repeating, 0.25).ok();
        let _ = m.timers.add(Some("once"), TimerType::PostCycle, TimerCycles::Once, 1.0);
        g
    }

    /// Switches the darkness over the view (revealed around the torch).
    pub fn toggle_darkness(&mut self, engine: &mut Engine) {
        let Some(world) = self.world else { return };
        let m = &mut engine.managers;
        if let Some(d) = self.darkness.take() {
            m.lighting.remove_darkness(d);
        } else {
            let d = m.lighting.add_view_darkness(world.view, world.ground, Some("night"));
            if let Some(t) = self.torch {
                let _ = m.lighting.track_light(d, t, TrackOptions::default());
            }
            self.darkness = Some(d);
        }
    }

    /// Runs a display effect on the view.
    pub fn run_effect(&mut self, engine: &mut Engine, name: &str) -> Option<EffectId> {
        let world = self.world?;
        let effect = effect_named(name)?;
        self.effect = engine.managers.effects.run(EffectTarget::View(world.view), effect).ok();
        self.effect
    }

    /// Shows a splash (Kenney's ship from the atlas; short timings).
    pub fn show_splash(&mut self, engine: &mut Engine) -> bool {
        let Some(world) = self.world else { return false };
        let Some(region) = engine.managers.images.get(SHEET, Some(SHIP)) else { return false };
        let options = SplashOptions { fade_in_seconds: 0.3, hold_seconds: 0.8, fade_out_seconds: 0.3, background: Color::from_rgba(0, 0, 0, 140), ..SplashOptions::default() };
        match SplashOverlay::new(world.view, SplashImage::Region(region), options) {
            Ok(s) => {
                self.splash = Some(engine.managers.components.add_splash(s));
                true
            }
            Err(_) => false,
        }
    }
}

impl Game for EffectsGame {
    fn on_fixed_update(&mut self, engine: &mut Engine, _step: FixedUpdateStep) {
        // The torch follows the mouse (playfield -> world through the view).
        let mouse = engine.input.mouse.position();
        if let (Some(world), Some(torch)) = (self.world, self.torch) {
            let at = engine.managers.scenes.layer(world.ground).and_then(|l| engine.managers.views.view(world.view).map(|v| v.screen_px_to_world_px(l, mouse)));
            if let (Some(at), Some(t)) = (at, engine.managers.lighting.light_mut(torch)) {
                if engine.input.mouse.has_position() {
                    t.move_to(at);
                }
            }
            for event in engine.input.mouse.events().to_vec() {
                if event.kind == MouseEventKind::ButtonPressed(MouseButton::Left) {
                    if let (Some(s), Some(at)) = (self.surface, at) {
                        let mut burst = ParticleEmitter { position: at, life_range: (0.4, 0.9), speed_range: Some((40.0, 120.0)), angle_range_degrees: (0.0, 360.0), size_range: (1.5, 3.5), color: Color::rgb(255, 210, 80), end_color: Some(Color::rgb(255, 60, 30)), alpha_end: 0.0, ..ParticleEmitter::default() };
                        self.burst += engine.managers.particles.burst(s, &mut burst, 80);
                    }
                }
            }
        }
        if engine.input.keyboard.was_pressed_this_frame(KeyCode::KeyL) {
            self.toggle_darkness(engine);
        }
        for tick in engine.managers.timers.take_ticks() {
            match tick.name.as_deref() {
                Some("drain") => {
                    self.ticks += 1;
                    if let Some(bar) = self.bar.and_then(|b| engine.managers.components.health_bar_mut(b)) {
                        let v = bar.value();
                        bar.set_value(if v <= 5.0 { 100.0 } else { v - 5.0 });
                    }
                }
                Some("once") => self.once_ticks += 1,
                _ => {}
            }
        }
        self.component_events.extend(engine.managers.components.take_events());
    }

    fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        let l = &mut self.hud;
        l.clear();
        let m = &engine.managers;
        let particles = self.surface.and_then(|s| m.particles.surface(s)).map(|s| s.particles().len()).unwrap_or(0);
        let health = self.bar.and_then(|b| m.components.health_bar(b)).map(|b| b.value()).unwrap_or(0.0);
        let effect = self.effect.and_then(|e| m.effects.status(e)).map(|s| format!("{s:?}")).unwrap_or_else(|| "-".to_string());
        if engine.is_waiting_for_start() {
            hud::line(l, "Click or press a key to begin", 90.0, 90.0, 11.0, Color::WHITE);
        }
        hud::lines(l, &[format!("particles {particles}  burst {}  darkness {}", self.burst, self.darkness.is_some()), format!("health {health:.0}  timer ticks {}  once {}  effect {effect}", self.ticks, self.once_ticks)]);
        let snapshot = l.publish();
        engine.submit(10, snapshot);
    }
}
