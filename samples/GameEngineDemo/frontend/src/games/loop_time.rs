//! LOOP, TIME AND PAUSE: the fixed-step loop (steps per second at the chosen rate, a capped catch-up), the engine's
//! time, the global pause (the game's own and the hidden page's: the simulation stops, drawing goes on), the start
//! gate, and the page-hidden / shown events. A hand turns with the simulation's time, so a pause is seen to stop it;
//! a second hand turns with the frame clock and keeps turning.

use codebrix_gameengine::draw::{DrawList, RectangleOptions};
use codebrix_gameengine::engine::{EngineEvent, PauseReasons, StartAction};
use codebrix_gameengine::math::{Color, Transform2D, Vector2};
use codebrix_gameengine::presentation::RenderResolution;
use codebrix_gameengine::{Engine, EngineConfiguration, FixedUpdateStep, FrameTime, Game};

use super::hud;

/// The engine's configuration: 320 x 180, the start gate on (any click or key: no button), pause when hidden.
pub fn configuration() -> EngineConfiguration {
    EngineConfiguration { render_resolution: RenderResolution::Fixed { width: 320, height: 180 }, clear_color: Color::rgb(12, 16, 34), ..EngineConfiguration::default() }
}

/// The game.
#[derive(Default)]
pub struct LoopGame {
    hud: DrawList,
    /// Fixed steps run.
    pub steps: u64,
    /// The largest number of steps one frame ran.
    pub most_steps_in_a_frame: u32,
    /// Steps in the last frame that ran any.
    pub last_frame_steps: u32,
    /// Frames the game saw running.
    pub running_frames: u64,
    /// Frames seen paused.
    pub paused_frames: u64,
    /// Frames seen while waiting for the start.
    pub waiting_frames: u64,
    /// The simulation's own time (sum of step lengths).
    pub sim_time: f64,
    /// What happened (start, pauses, the page hidden and shown), in order.
    pub events: Vec<EngineEvent>,
    /// The start action.
    pub started: Option<StartAction>,
}

impl Game for LoopGame {
    fn on_started(&mut self, _engine: &mut Engine, action: StartAction) {
        self.started = Some(action);
        self.events.push(EngineEvent::Started(action));
    }

    fn on_fixed_update(&mut self, _engine: &mut Engine, step: FixedUpdateStep) {
        self.steps += 1;
        self.sim_time += step.delta_seconds;
        if step.index_in_cycle == 0 {
            self.last_frame_steps = step.steps_in_cycle;
            self.most_steps_in_a_frame = self.most_steps_in_a_frame.max(step.steps_in_cycle);
        }
    }

    fn on_frame(&mut self, _engine: &mut Engine, _frame: &FrameTime) {
        self.running_frames += 1;
    }

    fn on_paused_frame(&mut self, _engine: &mut Engine, _frame: &FrameTime) {
        self.paused_frames += 1;
    }

    fn on_waiting_frame(&mut self, _engine: &mut Engine, _frame: &FrameTime) {
        self.waiting_frames += 1;
    }

    fn on_paused(&mut self, _engine: &mut Engine, reasons: PauseReasons) {
        self.events.push(EngineEvent::Paused(reasons));
    }

    fn on_resumed(&mut self, _engine: &mut Engine) {
        self.events.push(EngineEvent::Resumed);
    }

    fn on_page_hidden(&mut self, _engine: &mut Engine) {
        self.events.push(EngineEvent::PageHidden);
    }

    fn on_page_shown(&mut self, _engine: &mut Engine) {
        self.events.push(EngineEvent::PageShown);
    }

    fn on_render(&mut self, engine: &mut Engine, frame: &FrameTime) {
        let list = &mut self.hud;
        list.clear();
        let centre = Vector2::new(230.0, 100.0);
        list.circle(centre.x, centre.y, 52.0, Color::rgb(30, 40, 80), Default::default());
        // The simulation's hand (stops while paused) and the frame clock's hand (never stops).
        for (angle, length, colour) in [((self.sim_time * 90.0) as f32, 48.0, Color::YELLOW), ((frame.time * 30.0) as f32, 36.0, Color::rgb(120, 200, 255))] {
            list.push_transform(Transform2D::rotation_degrees_about(angle, centre));
            list.rectangle(centre.x, centre.y - length / 2.0, 4.0, length, colour, RectangleOptions::default());
            list.pop_transform();
        }
        let state = if engine.is_waiting_for_start() { "WAITING for the start action (click or press a key)".to_string() } else if engine.is_paused() { format!("PAUSED ({})", engine.pause_reasons().names().join(", ")) } else { "RUNNING".to_string() };
        hud::lines(list, &[
            state,
            format!("rate {:.0} steps/s, cap {} a frame", engine.step_clock().rate(), engine.step_clock().max_steps()),
            format!("steps {}   last frame {}   most {}", self.steps, self.last_frame_steps, self.most_steps_in_a_frame),
            format!("engine time {:.2} s   sim {:.2} s", engine.time(), self.sim_time),
            format!("frames: running {} paused {} waiting {}", self.running_frames, self.paused_frames, self.waiting_frames),
            format!("fps {:.0}   page hidden {}   focus {}", engine.frames_per_second(), engine.is_page_hidden(), engine.has_focus()),
            format!("events {}", self.events.len()),
        ]);
        let snapshot = list.publish();
        engine.submit(10, snapshot);
    }
}
