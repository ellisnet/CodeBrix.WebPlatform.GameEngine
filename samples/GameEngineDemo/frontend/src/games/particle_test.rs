//! THE PARTICLE TEST (a sample game in the spirit of the .NET repository's): a free particle surface over the whole
//! playfield, drawn by the game into a draw list of its own, with three fountains (the middle one ADDITIVE, light)
//! and fireworks where you click; Up / Down change the fountains' rate, Space clears everything.

use codebrix_gameengine::draw::{BlendMode, DrawList};
use codebrix_gameengine::input::keyboard::KeyCode;
use codebrix_gameengine::input::mouse::{MouseButton, MouseEventKind};
use codebrix_gameengine::math::{Color, RectangleF, Vector2};
use codebrix_gameengine::particles::{ParticleEmitter, ParticleSurfaceId, ParticleSurfaceMode, SeededRandom};
use codebrix_gameengine::presentation::RenderResolution;
use codebrix_gameengine::{Engine, EngineConfiguration, FixedUpdateStep, FrameTime, Game};

use super::hud;

/// The engine's configuration: 320 x 180; starts at once (no sound).
pub fn configuration() -> EngineConfiguration {
    EngineConfiguration { render_resolution: RenderResolution::Fixed { width: 320, height: 180 }, wait_for_start_action: false, clear_color: Color::rgb(6, 6, 16), ..EngineConfiguration::default() }
}

/// The game.
#[derive(Default)]
pub struct ParticleTest {
    hud: DrawList,
    particles: DrawList,
    /// The surface.
    pub surface: Option<ParticleSurfaceId>,
    /// The fountains' rate (particles a second each).
    pub rate: f32,
    /// Fireworks set off.
    pub fireworks: u32,
}

fn fountain(x: f32, color: Color, blend: BlendMode, rate: f32) -> ParticleEmitter {
    ParticleEmitter { position: Vector2::new(x, 170.0), emit_rate: rate, life_range: (0.8, 1.6), velocity_range_x: (-20.0, 20.0), velocity_range_y: (-140.0, -90.0), size_range: (1.5, 3.5), gravity_y: 110.0, color, end_color: Some(Color::rgb(255, 255, 255)), alpha_end: 0.0, blend_mode: blend, ..ParticleEmitter::default() }
}

impl Game for ParticleTest {
    fn on_fixed_update(&mut self, engine: &mut Engine, _step: FixedUpdateStep) {
        let p = &mut engine.managers.particles;
        if self.surface.is_none() {
            self.rate = 60.0;
            let s = p.create_surface(ParticleSurfaceMode::Free, RectangleF::new(0.0, 0.0, 320.0, 180.0), Some("test"), 2000);
            if let Some(surface) = p.surface_mut(s) {
                surface.random = SeededRandom::new(3);
                surface.add_emitter(fountain(70.0, Color::rgb(80, 160, 255), BlendMode::Alpha, self.rate));
                surface.add_emitter(fountain(160.0, Color::rgb(255, 120, 40), BlendMode::Additive, self.rate));
                surface.add_emitter(fountain(250.0, Color::rgb(140, 255, 120), BlendMode::Alpha, self.rate));
            }
            self.surface = Some(s);
        }
        let Some(s) = self.surface else { return };
        let k = &engine.input.keyboard;
        let change = if k.was_pressed_this_frame(KeyCode::ArrowUp) { 2.0 } else if k.was_pressed_this_frame(KeyCode::ArrowDown) { 0.5 } else { 1.0 };
        if change != 1.0 {
            self.rate = (self.rate * change).clamp(5.0, 640.0);
            if let Some(surface) = p.surface_mut(s) {
                for id in surface.emitter_ids() {
                    if let Some(e) = surface.emitter_mut(id) {
                        e.emit_rate = self.rate;
                    }
                }
            }
        }
        if k.was_pressed_this_frame(KeyCode::Space) {
            p.clear(s);
        }
        for event in engine.input.mouse.events().to_vec() {
            if event.kind == MouseEventKind::ButtonPressed(MouseButton::Left) {
                let mut burst = ParticleEmitter { position: event.position, life_range: (0.5, 1.2), speed_range: Some((30.0, 140.0)), angle_range_degrees: (0.0, 360.0), size_range: (1.5, 3.0), gravity_y: 40.0, color: Color::rgb(255, 230, 120), end_color: Some(Color::rgb(255, 40, 120)), alpha_end: 0.0, blend_mode: BlendMode::Additive, ..ParticleEmitter::default() };
                p.burst(s, &mut burst, 150);
                self.fireworks += 1;
            }
        }
    }

    fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        let count = self.surface.and_then(|s| engine.managers.particles.surface(s)).map(|s| s.particles().len()).unwrap_or(0);
        self.particles.clear();
        if let Some(s) = self.surface {
            engine.managers.particles.draw_surface(s, codebrix_gameengine::math::Transform2D::IDENTITY, &mut self.particles);
        }
        let snapshot = self.particles.publish();
        engine.submit(5, snapshot);
        let l = &mut self.hud;
        l.clear();
        hud::lines(l, &[format!("particles {count}  rate {:.0}/s each  fireworks {}", self.rate, self.fireworks), "click: fireworks   Up / Down: rate   Space: clear".to_string()]);
        let snapshot = l.publish();
        engine.submit(10, snapshot);
    }
}
