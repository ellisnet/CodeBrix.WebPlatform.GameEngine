//! THE GAMEPAD PAGE's game: the live state of every real pad the browser shows - its name, whether it has the
//! standard mapping, every button under its .NET name (A B X Y Back Guide Start LeftStick RightStick LeftShoulder
//! RightShoulder DPadUp DPadDown DPadLeft DPadRight), both sticks (x, y, magnitude, angle, direction), both triggers
//! and whether the browser offers rumble for it. It opens on a Continue button: the click starts the gamepads (and
//! the sound), as in every game on the engine.

use codebrix_gameengine::draw::{DrawList, RectangleOptions, TextOptions};
use codebrix_gameengine::engine::StartAction;
use codebrix_gameengine::input::gamepad::{GamepadButton, GamepadStickState};
use codebrix_gameengine::math::Color;
use codebrix_gameengine::presentation::RenderResolution;
use codebrix_gameengine::{Engine, EngineConfiguration, FrameTime, Game};

use super::hud;

/// The Continue button: centre, size.
pub const CONTINUE: (f32, f32, f32, f32) = (240.0, 135.0, 110.0, 30.0);

/// Every named button, in the .NET order.
pub const BUTTONS: [GamepadButton; 15] = [
    GamepadButton::A, GamepadButton::B, GamepadButton::X, GamepadButton::Y, GamepadButton::Back, GamepadButton::Guide, GamepadButton::Start,
    GamepadButton::LeftStick, GamepadButton::RightStick, GamepadButton::LeftShoulder, GamepadButton::RightShoulder,
    GamepadButton::DPadUp, GamepadButton::DPadDown, GamepadButton::DPadLeft, GamepadButton::DPadRight,
];

/// The engine's configuration: 480 x 270, the start gate on the Continue button.
pub fn configuration() -> EngineConfiguration {
    let mut c = EngineConfiguration { render_resolution: RenderResolution::Fixed { width: 480, height: 270 }, clear_color: Color::rgb(10, 14, 22), ..EngineConfiguration::default() };
    c.start_gate.hit_region = Some("continue".to_string());
    c
}

/// The game.
#[derive(Default)]
pub struct PadsGame {
    hud: DrawList,
    /// The start action.
    pub started: Option<StartAction>,
}

fn stick(s: GamepadStickState) -> String {
    format!("x {:+.2} y {:+.2} |{:.2}| {:.0} deg {}", s.x, s.y, s.magnitude(), s.angle(), s.direction(0.5).name())
}

impl Game for PadsGame {
    fn on_started(&mut self, _engine: &mut Engine, action: StartAction) {
        self.started = Some(action);
    }

    fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        let l = &mut self.hud;
        l.clear();
        if engine.is_waiting_for_start() {
            hud::line(l, "Click Continue, then press a button on your pad.", 20.0, 100.0, 14.0, Color::WHITE);
            let (x, y, w, h) = CONTINUE;
            l.rectangle(x, y, w, h, Color::rgb(60, 90, 200), RectangleOptions { stroke: Color::WHITE, stroke_width: 1.0, corner_radius: 6.0, ..RectangleOptions::default() });
            l.text("Continue", x, y, &hud::ui(), 14.0, Color::WHITE, TextOptions::default());
            l.hit_region(x, y, w, h, "continue");
        } else {
            let pads: Vec<_> = engine.input.gamepads.connected().cloned().collect();
            if pads.is_empty() {
                hud::line(l, "No pad yet: press a button on it (the browser shows a pad only then).", 10.0, 14.0, 11.0, Color::WHITE);
            }
            let mut y = 12.0;
            for p in pads.iter().take(2) {
                hud::line(l, &format!("slot {}: {}", p.slot, p.name), 10.0, y, 10.0, Color::YELLOW);
                hud::line(l, &format!("standard mapping {}   rumble offered {}", p.mapped, p.has_rumble), 10.0, y + 13.0, 9.0, Color::WHITE);
                let mut x = 10.0;
                for b in BUTTONS {
                    let on = p.is_down(b);
                    let w = 8.0 + b.name().len() as f32 * 4.6;
                    l.rectangle(x + w / 2.0, y + 30.0, w, 13.0, if on { Color::rgb(80, 220, 120) } else { Color::rgb(40, 48, 64) }, RectangleOptions { corner_radius: 3.0, ..RectangleOptions::default() });
                    l.text(b.name(), x + w / 2.0, y + 30.0, &hud::ui(), 8.0, Color::WHITE, TextOptions::default());
                    x += w + 3.0;
                    if x > 440.0 {
                        x = 10.0;
                        y += 16.0;
                    }
                }
                hud::line(l, &format!("left stick  {}", stick(p.left_stick)), 10.0, y + 48.0, 9.0, Color::WHITE);
                hud::line(l, &format!("right stick {}", stick(p.right_stick)), 10.0, y + 60.0, 9.0, Color::WHITE);
                hud::line(l, &format!("triggers L {:.2}  R {:.2}", p.left_trigger, p.right_trigger), 10.0, y + 72.0, 9.0, Color::WHITE);
                y += 100.0;
            }
        }
        let snapshot = l.publish();
        engine.submit(10, snapshot);
    }
}
