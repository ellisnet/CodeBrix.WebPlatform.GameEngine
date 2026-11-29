//! The mouse: [`MouseButton`], [`MouseState`] and [`MouseEvent`]. Positions are PLAYFIELD pixels
//! (the input layer maps them from the canvas's CSS pixels through the letterbox); a pointer
//! over the bars keeps its outside coordinates.

use super::latch::{Latched, LatchedSum};
use crate::math::Vector2;

/// A mouse button (the browser's button numbers).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MouseButton {
    /// The primary (usually left) button.
    Left,
    /// The secondary (usually right) button.
    Right,
    /// The wheel pressed.
    Middle,
    /// The "back" side button.
    Back,
    /// The "forward" side button.
    Forward,
    /// Any other button.
    Other,
}

impl MouseButton {
    /// Every button.
    pub const ALL: [MouseButton; 6] =
        [MouseButton::Left, MouseButton::Right, MouseButton::Middle, MouseButton::Back, MouseButton::Forward, MouseButton::Other];

    /// The bit of the browser's `buttons` value for this button (0 for Other).
    pub fn buttons_bit(self) -> u8 {
        match self {
            MouseButton::Left => 1,
            MouseButton::Right => 2,
            MouseButton::Middle => 4,
            MouseButton::Back => 8,
            MouseButton::Forward => 16,
            MouseButton::Other => 0,
        }
    }

    /// The button's name ("Left", "Right", ...).
    pub fn name(self) -> &'static str {
        match self {
            MouseButton::Left => "Left",
            MouseButton::Right => "Right",
            MouseButton::Middle => "Middle",
            MouseButton::Back => "Back",
            MouseButton::Forward => "Forward",
            MouseButton::Other => "Other",
        }
    }

    /// The button of a name.
    pub fn from_name(name: &str) -> Option<MouseButton> {
        MouseButton::ALL.iter().copied().find(|b| b.name() == name)
    }

    fn index(self) -> usize {
        self as usize
    }
}

/// What a mouse event was. Match it with a wildcard arm: kinds are added in time.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum MouseEventKind {
    /// A button went down.
    ButtonPressed(MouseButton),
    /// A button went up: the player let go of it, here.
    ButtonReleased(MouseButton),
    /// A held button was let go WITHOUT the player releasing it: the browser cancelled the pointer,
    /// the keyboard focus left the canvas or the window, the page was hidden. The button is up
    /// (and counted as released) - but a drag must be CANCELLED, not dropped where the pointer last
    /// was, and a press must not count as a click.
    ButtonCancelled(MouseButton),
    /// The pointer moved.
    Moved,
    /// The wheel turned (CSS pixels, the BROWSER's sign: positive y = scrolled towards the
    /// player, "down"). A game ported from the .NET engine, whose samples zoom IN on a positive
    /// `ScrollDelta` (the desktop's "away from the player" sign), negates `y` (UNVERIFIED: read
    /// from the CoordinateTest sample's use, not from the .NET source).
    Wheel(Vector2),
}

/// One mouse event of this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MouseEvent {
    /// What happened.
    pub kind: MouseEventKind,
    /// The pointer's position in playfield pixels at the time.
    pub position: Vector2,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct ButtonRecord {
    down: bool,
    presses: u64,
    releases: u64,
}

/// The mouse's state: position, held buttons with monotonic press / release counts, the wheel,
/// the relative movement of pointer lock, and this frame's events.
#[derive(Clone, Debug, Default)]
pub struct MouseState {
    position: Vector2,
    position_css: Vector2,
    inside: bool,
    known: bool,
    buttons: [ButtonRecord; 6],
    wheel_frame: LatchedSum,
    wheel_pending: Vector2,
    relative_frame: LatchedSum,
    events: Latched<MouseEvent>,
}

impl MouseState {
    /// A mouse with nothing held, position unknown.
    pub fn new() -> MouseState {
        MouseState::default()
    }

    /// The pointer moved to a position (playfield pixels; CSS pixels; whether it is over the
    /// picture rather than the bars).
    pub fn move_to(&mut self, position: Vector2, position_css: Vector2, inside: bool) {
        let moved = !self.known || position != self.position;
        self.position = position;
        self.position_css = position_css;
        self.inside = inside;
        self.known = true;
        if moved {
            self.events.push(MouseEvent { kind: MouseEventKind::Moved, position });
        }
    }

    /// A button went down (ignored when already down).
    pub fn press(&mut self, button: MouseButton) {
        let record = &mut self.buttons[button.index()];
        if !record.down {
            record.down = true;
            record.presses += 1;
            self.events.push(MouseEvent { kind: MouseEventKind::ButtonPressed(button), position: self.position });
        }
    }

    /// A button went up (ignored when not down).
    pub fn release(&mut self, button: MouseButton) {
        let record = &mut self.buttons[button.index()];
        if record.down {
            record.down = false;
            record.releases += 1;
            self.events.push(MouseEvent { kind: MouseEventKind::ButtonReleased(button), position: self.position });
        }
    }

    /// Brings the held buttons in line with the browser's `buttons` bits (a second button
    /// pressed while another is held arrives only as a move whose bits changed).
    pub fn reconcile_buttons(&mut self, bits: u8) {
        for button in MouseButton::ALL {
            let bit = button.buttons_bit();
            if bit == 0 {
                continue;
            }
            let should_be_down = bits & bit != 0;
            if should_be_down && !self.is_down(button) {
                self.press(button);
            } else if !should_be_down && self.is_down(button) {
                self.release(button);
            }
        }
    }

    /// Lets go of every held button WITHOUT a release by the player (focus lost, the page hidden, a
    /// cancelled pointer): each is up and counted as released, and its event is
    /// [`MouseEventKind::ButtonCancelled`] - never a `ButtonReleased` a game would take for a drop.
    pub fn release_all(&mut self) {
        for button in MouseButton::ALL {
            let record = &mut self.buttons[button.index()];
            if record.down {
                record.down = false;
                record.releases += 1;
                self.events.push(MouseEvent { kind: MouseEventKind::ButtonCancelled(button), position: self.position });
            }
        }
    }

    /// The wheel turned.
    pub fn wheel(&mut self, delta: Vector2) {
        if delta.is_finite() && delta != Vector2::ZERO {
            self.wheel_frame.add(delta);
            self.wheel_pending += delta;
            self.events.push(MouseEvent { kind: MouseEventKind::Wheel(delta), position: self.position });
        }
    }

    /// The pointer moved while locked (relative movement in CSS pixels).
    pub fn relative_move(&mut self, delta: Vector2) {
        if delta.is_finite() {
            self.relative_frame.add(delta);
        }
    }

    /// The position in playfield pixels (the last known one).
    pub fn position(&self) -> Vector2 {
        self.position
    }

    /// The position in the canvas's CSS pixels.
    pub fn position_css(&self) -> Vector2 {
        self.position_css
    }

    /// Whether the pointer is over the picture (not over the bars, and its position is known).
    pub fn is_inside(&self) -> bool {
        self.known && self.inside
    }

    /// Whether a position has been seen.
    pub fn has_position(&self) -> bool {
        self.known
    }

    /// Whether a button is held.
    pub fn is_down(&self, button: MouseButton) -> bool {
        self.buttons[button.index()].down
    }

    /// How many times the button has gone down, ever.
    pub fn press_count(&self, button: MouseButton) -> u64 {
        self.buttons[button.index()].presses
    }

    /// How many times the button has gone up, ever.
    pub fn release_count(&self, button: MouseButton) -> u64 {
        self.buttons[button.index()].releases
    }

    /// The wheel's movement: inside a fixed step since the previous step, outside a step this
    /// frame (THE INPUT LATCH, [`crate::input::latch`]).
    pub fn wheel_this_frame(&self) -> Vector2 {
        self.wheel_frame.view()
    }

    /// The wheel's movement since the last call (it resets).
    pub fn take_wheel(&mut self) -> Vector2 {
        std::mem::take(&mut self.wheel_pending)
    }

    /// The relative movement (pointer lock): inside a fixed step since the previous step,
    /// outside a step this frame (THE INPUT LATCH).
    pub fn relative_delta(&self) -> Vector2 {
        self.relative_frame.view()
    }

    /// The events, in order: inside a fixed step since the previous step, outside a step this
    /// frame's (THE INPUT LATCH).
    pub fn events(&self) -> &[MouseEvent] {
        self.events.view()
    }

    /// Whether the button went down: inside a fixed step since the previous step, outside a step
    /// this frame (THE INPUT LATCH).
    pub fn was_pressed_this_frame(&self, button: MouseButton) -> bool {
        self.events.view().iter().any(|e| e.kind == MouseEventKind::ButtonPressed(button))
    }

    /// Clears this frame's events, wheel and relative movement (the engine calls it; what no
    /// fixed step has seen yet keeps waiting for one).
    pub fn end_frame(&mut self) {
        self.events.end_frame();
        self.wheel_frame.end_frame();
        self.relative_frame.end_frame();
    }

    /// A fixed step begins (the engine calls it).
    pub fn begin_step(&mut self) {
        self.events.begin_step();
        self.wheel_frame.begin_step();
        self.relative_frame.begin_step();
    }

    /// The fixed step ended (the engine calls it).
    pub fn end_step(&mut self) {
        self.events.end_step();
        self.wheel_frame.end_step();
        self.relative_frame.end_step();
    }

    /// Drops what waits for a step (the engine calls it after a frame that did not step).
    pub fn discard_step_events(&mut self) {
        self.events.discard_pending();
        self.wheel_frame.discard_pending();
        self.relative_frame.discard_pending();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_are_counted_and_reconciled() {
        let mut m = MouseState::new();
        assert!(!m.has_position());
        m.move_to(Vector2::new(10.0, 20.0), Vector2::new(5.0, 10.0), true);
        m.press(MouseButton::Left);
        m.press(MouseButton::Left);
        m.reconcile_buttons(1 | 2);
        assert!(m.is_down(MouseButton::Right));
        m.reconcile_buttons(2);
        assert!(!m.is_down(MouseButton::Left));
        assert_eq!((m.press_count(MouseButton::Left), m.release_count(MouseButton::Left)), (1, 1));
        assert!(m.was_pressed_this_frame(MouseButton::Right));
        m.release_all();
        assert!(!m.is_down(MouseButton::Right));
        assert_eq!(m.position(), Vector2::new(10.0, 20.0));
        assert_eq!(m.position_css(), Vector2::new(5.0, 10.0));
        assert!(m.is_inside());
        m.release(MouseButton::Other);
        assert_eq!(MouseButton::from_name("Middle"), Some(MouseButton::Middle));
        assert_eq!(MouseButton::from_name("x"), None);
    }

    #[test]
    fn wheel_and_relative_movement() {
        let mut m = MouseState::new();
        m.wheel(Vector2::new(0.0, 3.0));
        m.wheel(Vector2::new(0.0, f32::NAN));
        m.wheel(Vector2::ZERO);
        m.relative_move(Vector2::new(1.0, 2.0));
        m.relative_move(Vector2::new(1.0, 2.0));
        assert_eq!(m.wheel_this_frame(), Vector2::new(0.0, 3.0));
        assert_eq!(m.relative_delta(), Vector2::new(2.0, 4.0));
        assert_eq!(m.events().len(), 1);
        m.end_frame();
        assert_eq!(m.wheel_this_frame(), Vector2::ZERO);
        assert_eq!(m.relative_delta(), Vector2::ZERO);
        assert_eq!(m.take_wheel(), Vector2::new(0.0, 3.0));
        assert_eq!(m.take_wheel(), Vector2::ZERO);
    }

    #[test]
    fn a_move_to_the_same_place_is_no_event() {
        let mut m = MouseState::new();
        m.move_to(Vector2::ZERO, Vector2::ZERO, false);
        m.move_to(Vector2::ZERO, Vector2::ZERO, false);
        assert_eq!(m.events().len(), 1);
        assert!(!m.is_inside());
    }
}
