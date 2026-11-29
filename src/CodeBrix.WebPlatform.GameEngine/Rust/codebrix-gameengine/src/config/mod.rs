//! [`EngineConfiguration`]: the engine's options, a plain struct with defaults (plan 5.8: no file,
//! no storage). Every field is `pub`; the engine reads them through `Engine::config` and changes
//! them through `Engine::set_config` (or the targeted setters), so a change that restarts
//! something (the fixed-step rate) is applied properly.

use crate::engine::StartGateOptions;
use crate::logging::LogLevel;
use crate::math::Color;
use crate::presentation::{RenderResolution, RenderScalingFilter};

/// The engine's options.
#[derive(Clone, Debug, PartialEq)]
pub struct EngineConfiguration {
    /// Fixed simulation steps per second (default 60; 0 = OFF: one variable step per frame).
    /// NOTE: the .NET engine's default is 0 (off); the web engine steps by default.
    pub fixed_update_rate: f64,
    /// The most fixed steps in one frame (5, as .NET); the rest of a stall is discarded.
    pub max_fixed_update_steps: u32,
    /// The longest frame delta, in seconds, used when the fixed step is off (0.25).
    pub max_frame_delta_seconds: f64,
    /// How the render resolution is chosen (default: established once from the first canvas
    /// size).
    pub render_resolution: RenderResolution,
    /// How the picture is filtered when scaled onto the canvas.
    pub scaling_filter: RenderScalingFilter,
    /// Whole-number presentation scales (pixel art; not in .NET).
    pub integer_scaling: bool,
    /// The colour of the letterbox bars and of the playfield before anything is drawn.
    pub clear_color: Color,
    /// Whether the engine waits for the first click, tap or key (default true).
    pub wait_for_start_action: bool,
    /// What counts as the start action.
    pub start_gate: StartGateOptions,
    /// Whether the WORLD runs while the engine waits for the start action (default true): its
    /// fixed steps and per-frame upkeep (sprites' animation and movement, cameras, particles,
    /// display effects, lighting, splashes, timers, the music director) run, so an opening or
    /// "Continue" screen can use them; the game's own `on_fixed_update` / `on_frame` do not run
    /// (`on_waiting_frame` does), and sound and gamepads still wait for the start action. False
    /// freezes the world until the start (only drawing and `on_waiting_frame` run). Not in .NET.
    pub run_world_while_waiting: bool,
    /// Whether the engine pauses while the page is hidden (default true).
    pub pause_when_hidden: bool,
    /// Whether the engine pauses while the canvas has lost the focus (default false).
    pub pause_when_focus_lost: bool,
    /// Whether mouse presses also count as touch (default false).
    pub emulate_mouse_as_touch: bool,
    /// The lowest level logged (default Warning).
    pub log_level: LogLevel,
}

impl Default for EngineConfiguration {
    fn default() -> Self {
        EngineConfiguration {
            fixed_update_rate: 60.0,
            max_fixed_update_steps: 5,
            max_frame_delta_seconds: 0.25,
            render_resolution: RenderResolution::default(),
            scaling_filter: RenderScalingFilter::Linear,
            integer_scaling: false,
            clear_color: Color::BLACK,
            wait_for_start_action: true,
            start_gate: StartGateOptions::default(),
            run_world_while_waiting: true,
            pause_when_hidden: true,
            pause_when_focus_lost: false,
            emulate_mouse_as_touch: false,
            log_level: LogLevel::Warning,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_the_documented_ones() {
        let c = EngineConfiguration::default();
        assert_eq!(c.fixed_update_rate, 60.0);
        assert_eq!(c.max_fixed_update_steps, 5);
        assert!(c.wait_for_start_action && c.pause_when_hidden && !c.pause_when_focus_lost);
        assert!(c.run_world_while_waiting);
        assert_eq!(c.render_resolution, RenderResolution::FromFirstSize { scale: 1.0 });
        assert_eq!(c.clear_color, Color::BLACK);
    }
}
