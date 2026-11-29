//! [`Managers`]: every subsystem of the engine in one struct, and [`CycleContext`], what each
//! subsystem's step is told. The order the engine calls the subsystems in is written HERE, once.
//!
//! Every subsystem keeps its own state in its own module; the engine owns one of each. The
//! subsystems' step functions take `&mut Managers`, so a step can read and change any other
//! subsystem (collisions read the scene's tiles and move sprites) without the engine knowing.

use crate::animation::AnimationManager;
use crate::assets::AssetManager;
use crate::audio::AudioManager;
use crate::collision::CollisionManager;
use crate::components::ComponentManager;
use crate::draw::{DrawImageLibrary, DrawList, TextureRegistry};
use crate::effects::EffectsManager;
use crate::lighting::LightingManager;
use crate::music::MusicManager;
use crate::particles::ParticleManager;
use crate::plugins::{EnginePluginRegistry, PluginHook};
use crate::scene::SceneManager;
use crate::sprite::SpriteManager;
use crate::tilesheet::TilesheetRegistry;
use crate::time::FixedUpdateStep;
use crate::timers::TimerManager;
use crate::value_bag::TypedValueBag;
use crate::view::ViewManager;

/// What a subsystem's step is told.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CycleContext {
    /// The seconds this step (or frame) advances by: the fixed step's length in a fixed step, the
    /// frame's delta in a frame step (0 while paused - frame steps do not run then).
    pub delta_seconds: f64,
    /// The engine's simulated time in seconds at the END of this step (pauses excluded).
    pub time: f64,
    /// The animation frame's number.
    pub frame_number: u64,
    /// The fixed step, when this is one (`None` for per-frame upkeep and when the fixed step is
    /// off).
    pub step: Option<FixedUpdateStep>,
}

/// Every subsystem of the engine (`engine.managers`). Each field is that subsystem's own manager;
/// they are `pub` so a game reaches them directly (`engine.managers.sprites`).
#[derive(Default)]
pub struct Managers {
    /// Scenes, layers and tiles.
    pub scenes: SceneManager,
    /// Views, cameras and viewports.
    pub views: ViewManager,
    /// Tilesheets (also the frame resolver of scene rendering).
    pub tilesheets: TilesheetRegistry,
    /// Sprites.
    pub sprites: SpriteManager,
    /// The animators of tiles and the cycle library.
    pub animations: AnimationManager,
    /// Collision groups, profiles, per-layer colliders and contacts.
    pub collisions: CollisionManager,
    /// Particle emitters.
    pub particles: ParticleManager,
    /// Lights and darkness overlays.
    pub lighting: LightingManager,
    /// Display effects.
    pub effects: EffectsManager,
    /// Splash overlays and health bars.
    pub components: ComponentManager,
    /// The sound-effect facade and buses.
    pub audio: AudioManager,
    /// The music director.
    pub music: MusicManager,
    /// Timers.
    pub timers: TimerManager,
    /// The engine's own value bag.
    pub values: TypedValueBag,
    /// Plugins.
    pub plugins: EnginePluginRegistry,
    /// Asset providers.
    pub assets: AssetManager,
    /// Named pictures for draw lists.
    pub images: DrawImageLibrary,
    /// Textures and render targets.
    pub textures: TextureRegistry,
}

impl Managers {
    /// One simulation step, in this order (the .NET cycle's steps 3, 5, 6, 7, 8): plugins'
    /// pre-cycle hook, PreCycle timers, animators, movement, collisions, cameras.
    pub fn step(&mut self, ctx: &CycleContext) {
        crate::plugins::run_hook(self, PluginHook::PreCycle, ctx);
        crate::timers::pre_step(self, ctx);
        crate::animation::cycle_step(self, ctx);
        crate::movement::cycle_step(self, ctx);
        crate::collision::cycle_step(self, ctx);
        crate::view::cycle_step(self, ctx);
    }

    /// Per-frame upkeep while running, in this order: particles, display effects, lighting,
    /// components, music, sound effects, PostCycle timers, plugins' post-cycle hook.
    pub fn frame(&mut self, ctx: &CycleContext) {
        crate::particles::frame_step(self, ctx);
        crate::effects::frame_step(self, ctx);
        crate::lighting::frame_step(self, ctx);
        crate::components::frame_step(self, ctx);
        crate::music::frame_step(self, ctx);
        crate::audio::frame_step(self, ctx);
        crate::timers::post_step(self, ctx);
        crate::plugins::run_hook(self, PluginHook::PostCycle, ctx);
    }

    /// The upkeep that goes on while the engine is PAUSED or STOPPED (frame delta): the music
    /// director and the sound-effect facade (so a pause-menu duck, a fade or a cross-fade is heard
    /// and their clock keeps running; quantised transitions keep following the output's own
    /// position). Everything that freezes with the game - the simulation, engine timers,
    /// animation, movement, particles, display effects - does not run.
    pub fn paused_frame(&mut self, ctx: &CycleContext) {
        crate::music::frame_step(self, ctx);
        crate::audio::frame_step(self, ctx);
    }

    /// Draws the world (every view of the active scene) into `out`: the sprites take their
    /// layers' grids, the lighting's missing textures and light maps are made and the display
    /// effects take the views' rectangles
    /// (both also while paused and while waiting for the start action, when `frame` does not
    /// run), then plugins' pre-render hook, scene rendering, plugins' post-render hook. Runs every
    /// frame.
    pub fn render(&mut self, ctx: &CycleContext, out: &mut DrawList) {
        self.sprites.sync_layer_grids(&self.scenes);
        crate::lighting::render_prepare(self);
        self.effects.sync_view_rects(&self.views);
        crate::plugins::run_hook(self, PluginHook::PreFrameRender, ctx);
        crate::scene::render::render_world(self, &self.tilesheets, out);
        crate::plugins::run_hook(self, PluginHook::PostFrameRender, ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_stage_runs_on_empty_managers() {
        let mut m = Managers::default();
        let ctx = CycleContext { delta_seconds: 1.0 / 60.0, time: 1.0, frame_number: 1, step: None };
        m.step(&ctx);
        m.frame(&ctx);
        let mut out = DrawList::new();
        m.render(&ctx, &mut out);
    }
}
