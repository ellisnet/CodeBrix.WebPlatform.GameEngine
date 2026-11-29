//! The engine's lifecycle ([`EngineState`]) and THE START ACTION: [`StartAction`],
//! [`StartGateOptions`] and [`start_action_of`].
//!
//! A browser lets a page start sound only inside the handler of a user action, and a game does
//! not need its gamepad before its opening screen's first click. So the engine starts WAITING
//! for one click, tap or key press; that one action starts the audio and the gamepads. Which
//! events count follows the HTML standard's activation-triggering events: a MOUSE button going
//! down, a TOUCH or PEN contact LIFTING (a tap counts at its end), and a key going down other than
//! Escape and the bare modifier keys.

use crate::input::keyboard::KeyCode;
use crate::input::{InputEvent, PointerKind};
use crate::math::Vector2;
use crate::presentation::Presentation;

/// Where the engine is in its life. Pause is separate (a paused engine is still Running).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum EngineState {
    /// Waiting for the first click, tap or key (the default with `wait_for_start_action`): the
    /// game draws its opening screen; no simulation steps run; gamepads are not read.
    #[default]
    WaitingForStart,
    /// Running: the simulation steps (unless paused).
    Running,
    /// Stopped by the game: nothing steps until `start()`; frames are still drawn.
    Stopped,
}

/// What started the engine.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StartAction {
    /// A mouse button press.
    Click,
    /// A touch or pen tap (counted at its end).
    Tap,
    /// A key press.
    Key,
    /// The game called `start_now()` (it had a user action already, or needs no sound).
    Programmatic,
}

/// What counts as the start action.
#[derive(Clone, Debug, PartialEq)]
pub struct StartGateOptions {
    /// When set, a click or tap counts only inside the hit region of this id in the last frame's
    /// submitted draw lists (the game's own "Continue" button). Key presses still count.
    pub hit_region: Option<String>,
    /// Whether a key press counts (default true).
    pub keys_start: bool,
    /// When set, only these keys count (Escape and bare modifiers never do).
    pub allowed_keys: Option<Vec<KeyCode>>,
}

impl Default for StartGateOptions {
    fn default() -> Self {
        StartGateOptions { hit_region: None, keys_start: true, allowed_keys: None }
    }
}

/// Whether an event is a start action under these options. `hit_at` answers the id of the
/// topmost hit region at a playfield point (the engine passes its last frame's output).
pub fn start_action_of(
    event: &InputEvent,
    options: &StartGateOptions,
    presentation: &Presentation,
    hit_at: &dyn Fn(Vector2) -> Option<String>,
) -> Option<StartAction> {
    let in_region = |x: f32, y: f32| match &options.hit_region {
        None => true,
        Some(id) => hit_at(presentation.css_to_playfield(x, y)).as_deref() == Some(id.as_str()),
    };
    match event {
        InputEvent::KeyDown { code, key, repeat, .. } => {
            if *repeat || !options.keys_start {
                return None;
            }
            let code = KeyCode::from_code(code).or_else(|| KeyCode::from_key_value(key))?;
            if code == KeyCode::Escape || code.is_modifier() {
                return None;
            }
            if let Some(allowed) = &options.allowed_keys {
                if !allowed.contains(&code) {
                    return None;
                }
            }
            Some(StartAction::Key)
        }
        InputEvent::PointerDown { kind: PointerKind::Mouse, x, y, .. } if in_region(*x, *y) => Some(StartAction::Click),
        InputEvent::PointerUp { kind: PointerKind::Touch | PointerKind::Pen, x, y, .. } if in_region(*x, *y) => Some(StartAction::Tap),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::Modifiers;
    use crate::presentation::RenderResolution;

    fn p() -> Presentation {
        let mut p = Presentation::new(RenderResolution::Fixed { width: 100, height: 100 });
        p.update_canvas(100.0, 100.0, 1.0);
        p
    }

    fn none(_: Vector2) -> Option<String> {
        None
    }

    fn key(code: &str, repeat: bool) -> InputEvent {
        InputEvent::KeyDown { code: code.into(), key: String::new(), repeat, modifiers: Modifiers::NONE }
    }

    #[test]
    fn the_activation_events_count() {
        let o = StartGateOptions::default();
        let p = p();
        assert_eq!(start_action_of(&InputEvent::pointer_down(1, PointerKind::Mouse, 5.0, 5.0), &o, &p, &none), Some(StartAction::Click));
        assert_eq!(start_action_of(&InputEvent::pointer_up(1, PointerKind::Touch, 5.0, 5.0), &o, &p, &none), Some(StartAction::Tap));
        assert_eq!(start_action_of(&InputEvent::pointer_up(1, PointerKind::Pen, 5.0, 5.0), &o, &p, &none), Some(StartAction::Tap));
        assert_eq!(start_action_of(&key("Enter", false), &o, &p, &none), Some(StartAction::Key));
    }

    #[test]
    fn other_events_do_not() {
        let o = StartGateOptions::default();
        let p = p();
        for e in [
            InputEvent::pointer_down(1, PointerKind::Touch, 5.0, 5.0),
            InputEvent::pointer_up(1, PointerKind::Mouse, 5.0, 5.0),
            InputEvent::pointer_move(1, PointerKind::Mouse, 5.0, 5.0, true),
            key("Escape", false),
            key("ShiftLeft", false),
            key("KeyA", true),
            key("Nonsense", false),
            InputEvent::Wheel { delta_x: 0.0, delta_y: 1.0 },
            InputEvent::FocusGained,
        ] {
            assert_eq!(start_action_of(&e, &o, &p, &none), None, "{e:?}");
        }
    }

    #[test]
    fn a_hit_region_limits_clicks_and_taps_but_not_keys() {
        let o = StartGateOptions { hit_region: Some("continue".into()), ..StartGateOptions::default() };
        let p = p();
        let hit = |at: Vector2| if at.x < 50.0 { Some("continue".to_string()) } else { Some("other".to_string()) };
        assert_eq!(start_action_of(&InputEvent::pointer_down(1, PointerKind::Mouse, 10.0, 5.0), &o, &p, &hit), Some(StartAction::Click));
        assert_eq!(start_action_of(&InputEvent::pointer_down(1, PointerKind::Mouse, 80.0, 5.0), &o, &p, &hit), None);
        assert_eq!(start_action_of(&InputEvent::pointer_up(1, PointerKind::Touch, 80.0, 5.0), &o, &p, &hit), None);
        assert_eq!(start_action_of(&key("Space", false), &o, &p, &hit), Some(StartAction::Key));
    }

    #[test]
    fn keys_can_be_limited_or_switched_off() {
        let p = p();
        let only = StartGateOptions { allowed_keys: Some(vec![KeyCode::Enter, KeyCode::Space]), ..StartGateOptions::default() };
        assert_eq!(start_action_of(&key("KeyA", false), &only, &p, &none), None);
        assert_eq!(start_action_of(&key("Space", false), &only, &p, &none), Some(StartAction::Key));
        let off = StartGateOptions { keys_start: false, ..StartGateOptions::default() };
        assert_eq!(start_action_of(&key("Enter", false), &off, &p, &none), None);
    }
}
