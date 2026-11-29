//! On-screen controls for touch: [`VirtualStick`], [`VirtualButton`] and [`VirtualControls`].
//! The game places them; the engine tracks the contacts on them and draws them; the action map
//! reads them as a pad of device kind Touch. Not in .NET.
//!
//! A contact that touches down ON a control (while the controls are visible) is CAPTURED by it:
//! gestures do not see it, and it stays with that control until it lifts, wherever it moves.

use super::gamepad::{GamepadButton, GamepadButtons, GamepadStick, GamepadStickState, DEFAULT_DEAD_ZONE};
use super::InputDeviceKind;
use crate::draw::{CircleOptions, DrawList, TextOptions};
use crate::ids::FontKey;
use crate::math::{Color, Vector2};

/// When the on-screen controls are shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum VirtualControlsVisibility {
    /// Shown while the last device used was touch (the default).
    #[default]
    Auto,
    /// Always shown.
    AlwaysShown,
    /// Never shown (and capture nothing).
    AlwaysHidden,
}

/// What a virtual button does.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum VirtualOutput {
    /// It acts as a gamepad button (every binding of that button sees it).
    Button(GamepadButton),
    /// It drives an action of the action map directly (bind it with
    /// `InputBinding::virtual_button(id)`).
    Action,
}

/// An on-screen stick.
#[derive(Clone, Debug, PartialEq)]
pub struct VirtualStick {
    /// Which pad stick it acts as.
    pub stick: GamepadStick,
    /// Its centre in playfield pixels (where it rests).
    pub center: Vector2,
    /// Its radius: a push this far from the centre is full deflection.
    pub radius: f32,
    /// The share of the radius that reads as centred.
    pub dead_zone: f32,
    /// A floating stick re-centres where a contact touches down within `capture_radius`.
    pub floating: bool,
    /// How far from the centre a contact is captured (at least the radius).
    pub capture_radius: f32,
    touch: Option<i64>,
    origin: Vector2,
    value: GamepadStickState,
}

impl VirtualStick {
    /// A fixed stick (dead zone 0.15, captured within its radius).
    pub fn new(stick: GamepadStick, center: Vector2, radius: f32) -> VirtualStick {
        VirtualStick {
            stick,
            center,
            radius: radius.max(1.0),
            dead_zone: DEFAULT_DEAD_ZONE,
            floating: false,
            capture_radius: radius.max(1.0),
            touch: None,
            origin: center,
            value: GamepadStickState::CENTERED,
        }
    }

    /// Its position now (y +1 = pushed UP).
    pub fn value(&self) -> GamepadStickState {
        self.value
    }

    /// The contact holding it.
    pub fn touch_id(&self) -> Option<i64> {
        self.touch
    }

    /// Where the knob is drawn (the origin plus the push).
    pub fn knob_position(&self) -> Vector2 {
        self.origin + Vector2::new(self.value.x, -self.value.y) * self.radius
    }

    fn set_from(&mut self, position: Vector2) {
        let offset = (position - self.origin) / self.radius;
        let length = offset.length();
        let clamped = if length > 1.0 { offset / length } else { offset };
        let state = GamepadStickState::new(clamped.x, -clamped.y);
        self.value = if state.magnitude() <= self.dead_zone { GamepadStickState::CENTERED } else { state };
    }

    fn release(&mut self) {
        self.touch = None;
        self.origin = self.center;
        self.value = GamepadStickState::CENTERED;
    }
}

/// An on-screen button.
#[derive(Clone, Debug, PartialEq)]
pub struct VirtualButton {
    /// The game's id for it (the action map's `virtual_button(id)` binding).
    pub id: String,
    /// Its centre in playfield pixels.
    pub center: Vector2,
    /// Its radius.
    pub radius: f32,
    /// What it does.
    pub output: VirtualOutput,
    /// A label drawn on it (with the controls' font).
    pub label: Option<String>,
    touch: Option<i64>,
    presses: u64,
    releases: u64,
}

impl VirtualButton {
    /// A button.
    pub fn new(id: &str, center: Vector2, radius: f32, output: VirtualOutput) -> VirtualButton {
        VirtualButton { id: id.to_string(), center, radius: radius.max(1.0), output, label: None, touch: None, presses: 0, releases: 0 }
    }

    /// Whether a contact holds it.
    pub fn is_pressed(&self) -> bool {
        self.touch.is_some()
    }

    /// How many times it has been pressed, ever.
    pub fn press_count(&self) -> u64 {
        self.presses
    }

    /// How many times it has been released, ever.
    pub fn release_count(&self) -> u64 {
        self.releases
    }
}

/// How the engine draws the on-screen controls.
#[derive(Clone, Debug, PartialEq)]
pub struct VirtualControlsStyle {
    /// The stick's base and the buttons at rest.
    pub base: Color,
    /// The stick's knob.
    pub knob: Color,
    /// A pressed button.
    pub pressed: Color,
    /// The outlines.
    pub outline: Color,
    /// The font for button labels (`None`: no labels).
    pub font: Option<FontKey>,
}

impl Default for VirtualControlsStyle {
    fn default() -> Self {
        VirtualControlsStyle {
            base: Color::from_rgba(255, 255, 255, 48),
            knob: Color::from_rgba(255, 255, 255, 128),
            pressed: Color::from_rgba(255, 255, 255, 140),
            outline: Color::from_rgba(255, 255, 255, 160),
            font: None,
        }
    }
}

/// The game's on-screen sticks and buttons.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VirtualControls {
    /// When they are shown.
    pub visibility: VirtualControlsVisibility,
    /// The sticks.
    pub sticks: Vec<VirtualStick>,
    /// The buttons.
    pub buttons: Vec<VirtualButton>,
    /// How they are drawn.
    pub style: VirtualControlsStyle,
}

impl VirtualControls {
    /// No controls.
    pub fn new() -> VirtualControls {
        VirtualControls::default()
    }

    /// Adds a stick.
    pub fn add_stick(&mut self, stick: VirtualStick) {
        self.sticks.push(stick);
    }

    /// Adds a button (replacing one with the same id).
    pub fn add_button(&mut self, button: VirtualButton) {
        self.buttons.retain(|b| b.id != button.id);
        self.buttons.push(button);
    }

    /// Removes a button; returns whether it was there.
    pub fn remove_button(&mut self, id: &str) -> bool {
        let before = self.buttons.len();
        self.buttons.retain(|b| b.id != id);
        before != self.buttons.len()
    }

    /// A button by id.
    pub fn button(&self, id: &str) -> Option<&VirtualButton> {
        self.buttons.iter().find(|b| b.id == id)
    }

    /// Removes every control.
    pub fn clear(&mut self) {
        self.sticks.clear();
        self.buttons.clear();
    }

    /// Whether they are shown, given the last device used.
    pub fn is_visible(&self, last_device: InputDeviceKind) -> bool {
        match self.visibility {
            VirtualControlsVisibility::AlwaysShown => true,
            VirtualControlsVisibility::AlwaysHidden => false,
            VirtualControlsVisibility::Auto => last_device == InputDeviceKind::Touch,
        }
    }

    /// Whether a contact is captured by a control.
    pub fn is_captured(&self, touch_id: i64) -> bool {
        self.sticks.iter().any(|s| s.touch == Some(touch_id)) || self.buttons.iter().any(|b| b.touch == Some(touch_id))
    }

    /// A contact touched down; returns whether a control captured it (buttons first, then sticks).
    pub fn touch_began(&mut self, touch_id: i64, position: Vector2) -> bool {
        // An id the browser reuses while a control still holds it (its end never came): that
        // capture ends first.
        self.touch_ended(touch_id);
        if let Some(button) = self.buttons.iter_mut().find(|b| b.touch.is_none() && b.center.distance(position) <= b.radius) {
            button.touch = Some(touch_id);
            button.presses += 1;
            return true;
        }
        if let Some(stick) = self.sticks.iter_mut().find(|s| s.touch.is_none() && s.center.distance(position) <= s.capture_radius.max(s.radius)) {
            stick.touch = Some(touch_id);
            stick.origin = if stick.floating { position } else { stick.center };
            stick.set_from(position);
            return true;
        }
        false
    }

    /// A contact moved; returns whether a control holds it.
    pub fn touch_moved(&mut self, touch_id: i64, position: Vector2) -> bool {
        if let Some(stick) = self.sticks.iter_mut().find(|s| s.touch == Some(touch_id)) {
            stick.set_from(position);
            return true;
        }
        self.buttons.iter().any(|b| b.touch == Some(touch_id))
    }

    /// A contact lifted or was cancelled; returns whether a control held it (every control
    /// holding it lets go).
    pub fn touch_ended(&mut self, touch_id: i64) -> bool {
        let mut held = false;
        for stick in self.sticks.iter_mut().filter(|s| s.touch == Some(touch_id)) {
            stick.release();
            held = true;
        }
        for button in self.buttons.iter_mut().filter(|b| b.touch == Some(touch_id)) {
            button.touch = None;
            button.releases += 1;
            held = true;
        }
        held
    }

    /// Lets go of every capture whose contact is not among `active` (its end was lost: the
    /// input layer calls this whenever a contact touches down, so a stuck control frees itself
    /// at the next touch). Returns how many were let go. Not in .NET.
    pub fn release_stale(&mut self, active: &[i64]) -> usize {
        let mut n = 0;
        for stick in self.sticks.iter_mut() {
            if stick.touch.is_some_and(|t| !active.contains(&t)) {
                stick.release();
                n += 1;
            }
        }
        for button in self.buttons.iter_mut() {
            if button.touch.is_some_and(|t| !active.contains(&t)) {
                button.touch = None;
                button.releases += 1;
                n += 1;
            }
        }
        n
    }

    /// Lets go of every control.
    pub fn release_all(&mut self) {
        for stick in &mut self.sticks {
            stick.release();
        }
        for button in &mut self.buttons {
            if button.touch.take().is_some() {
                button.releases += 1;
            }
        }
    }

    /// The gamepad buttons the controls hold now.
    pub fn pad_buttons(&self) -> GamepadButtons {
        let mut set = GamepadButtons::NONE;
        for b in self.buttons.iter().filter(|b| b.is_pressed()) {
            if let VirtualOutput::Button(button) = b.output {
                set.insert(button);
            }
        }
        set
    }

    /// How many times buttons acting as this gamepad button were pressed, ever.
    pub fn button_press_count(&self, button: GamepadButton) -> u64 {
        self.buttons.iter().filter(|b| b.output == VirtualOutput::Button(button)).map(|b| b.presses).sum()
    }

    /// The position of the virtual stick acting as this pad stick (the furthest pushed).
    pub fn stick(&self, stick: GamepadStick) -> GamepadStickState {
        self.sticks
            .iter()
            .filter(|s| s.stick == stick)
            .map(|s| s.value)
            .fold(GamepadStickState::CENTERED, |best, s| if s.magnitude() > best.magnitude() { s } else { best })
    }

    /// Draws the controls (stick bases and knobs, buttons, labels) into a list.
    pub fn draw(&self, out: &mut DrawList) {
        let style = &self.style;
        let ring = CircleOptions { stroke: style.outline, stroke_width: 2.0, alpha: 1.0 };
        for stick in &self.sticks {
            out.circle(stick.origin.x, stick.origin.y, stick.radius, style.base, ring);
            let knob = stick.knob_position();
            out.circle(knob.x, knob.y, stick.radius * 0.4, style.knob, ring);
        }
        for button in &self.buttons {
            let fill = if button.is_pressed() { style.pressed } else { style.base };
            out.circle(button.center.x, button.center.y, button.radius, fill, ring);
            if let (Some(label), Some(font)) = (&button.label, &style.font) {
                out.text(label, button.center.x, button.center.y, font, button.radius * 0.8, style.outline, TextOptions::default());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw::DrawCommand;

    fn controls() -> VirtualControls {
        let mut c = VirtualControls::new();
        c.add_stick(VirtualStick::new(GamepadStick::Left, Vector2::new(100.0, 500.0), 50.0));
        c.add_button(VirtualButton::new("fire", Vector2::new(700.0, 500.0), 40.0, VirtualOutput::Button(GamepadButton::A)));
        c.add_button(VirtualButton::new("bomb", Vector2::new(600.0, 500.0), 40.0, VirtualOutput::Action));
        c
    }

    #[test]
    fn visibility_follows_the_last_device() {
        let mut c = controls();
        assert!(c.is_visible(InputDeviceKind::Touch));
        assert!(!c.is_visible(InputDeviceKind::Gamepad));
        c.visibility = VirtualControlsVisibility::AlwaysShown;
        assert!(c.is_visible(InputDeviceKind::KeyboardMouse));
        c.visibility = VirtualControlsVisibility::AlwaysHidden;
        assert!(!c.is_visible(InputDeviceKind::Touch));
    }

    #[test]
    fn the_stick_follows_its_contact_and_clamps() {
        let mut c = controls();
        assert!(c.touch_began(1, Vector2::new(100.0, 500.0)));
        assert!(c.is_captured(1));
        assert!(c.touch_moved(1, Vector2::new(100.0, 450.0)));
        let v = c.stick(GamepadStick::Left);
        assert!((v.y - 1.0).abs() < 1e-6, "dragging up reads +1 up");
        c.touch_moved(1, Vector2::new(300.0, 500.0));
        assert!((c.stick(GamepadStick::Left).x - 1.0).abs() < 1e-6);
        assert_eq!(c.sticks[0].knob_position(), Vector2::new(150.0, 500.0));
        c.touch_moved(1, Vector2::new(103.0, 500.0));
        assert_eq!(c.stick(GamepadStick::Left), GamepadStickState::CENTERED, "inside the dead zone");
        assert!(c.touch_ended(1));
        assert!(!c.is_captured(1));
        assert_eq!(c.stick(GamepadStick::Right), GamepadStickState::CENTERED);
    }

    #[test]
    fn a_floating_stick_recentres_where_touched() {
        let mut c = VirtualControls::new();
        let mut s = VirtualStick::new(GamepadStick::Left, Vector2::new(100.0, 100.0), 50.0);
        s.floating = true;
        s.capture_radius = 200.0;
        c.add_stick(s);
        assert!(c.touch_began(5, Vector2::new(200.0, 100.0)));
        assert_eq!(c.stick(GamepadStick::Left), GamepadStickState::CENTERED);
        c.touch_moved(5, Vector2::new(250.0, 100.0));
        assert!((c.stick(GamepadStick::Left).x - 1.0).abs() < 1e-6);
        assert_eq!(c.sticks[0].touch_id(), Some(5));
        c.release_all();
        assert_eq!(c.sticks[0].knob_position(), Vector2::new(100.0, 100.0));
    }

    #[test]
    fn buttons_press_and_count() {
        let mut c = controls();
        assert!(!c.touch_began(2, Vector2::new(400.0, 100.0)), "nothing there");
        assert!(c.touch_began(3, Vector2::new(700.0, 520.0)));
        assert!(c.pad_buttons().contains(GamepadButton::A));
        assert_eq!(c.button_press_count(GamepadButton::A), 1);
        assert!(c.touch_moved(3, Vector2::new(0.0, 0.0)), "a held button keeps its contact");
        assert!(c.touch_ended(3));
        assert!(!c.touch_ended(3));
        assert!(c.pad_buttons().is_empty());
        assert!(c.touch_began(4, Vector2::new(600.0, 500.0)));
        assert!(c.button("bomb").unwrap().is_pressed());
        c.release_all();
        assert_eq!(c.button("bomb").unwrap().release_count(), 1);
        assert_eq!(c.button("bomb").unwrap().press_count(), 1);
        assert!(c.remove_button("bomb"));
        assert!(!c.remove_button("bomb"));
        c.clear();
        assert!(c.buttons.is_empty() && c.sticks.is_empty());
    }

    #[test]
    fn drawing_makes_circles_and_labels() {
        let mut c = controls();
        c.buttons[0].label = Some("A".into());
        c.style.font = Some(FontKey::new("ui"));
        let mut list = DrawList::new();
        c.draw(&mut list);
        let circles = list.commands().iter().filter(|cmd| matches!(cmd, DrawCommand::Circle(_))).count();
        let texts = list.commands().iter().filter(|cmd| matches!(cmd, DrawCommand::Text(_))).count();
        assert_eq!((circles, texts), (4, 1));
    }
}
