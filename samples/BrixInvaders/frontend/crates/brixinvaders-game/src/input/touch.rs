//! The ON-SCREEN TOUCH CONTROLS, on the engine's virtual sticks and buttons. They show while the
//! last device used was touch (the engine's `Auto` visibility) and feed the same action map as
//! the keyboard and the pads (their buttons are bound by id in both profiles, see
//! [`super::controls`]). Two layouts, chosen by the screen:
//!
//! - PLAY (Playing only): a floating stick on the left (move), FIRE and BOMB on the right, a
//!   pause button top right.
//! - MENUS (every other screen, the pause menu among them): a four-way pad on the left, OK and
//!   BACK on the right.
//!
//! A tap anywhere else stays a tap: the game hit-tests it against the overlay's links.

use brixinvaders_rules::GameScreen;
use codebrix_gameengine::ids::FontKey;
use codebrix_gameengine::input::gamepad::GamepadStick;
use codebrix_gameengine::input::virtual_controls::{VirtualButton, VirtualControls, VirtualOutput, VirtualStick};
use codebrix_gameengine::math::{Color, Vector2};

use crate::assets::keys;

/// The fire button's id.
pub const FIRE: &str = "touch-fire";
/// The bomb button's id.
pub const BOMB: &str = "touch-bomb";
/// The pause button's id.
pub const PAUSE: &str = "touch-pause";
/// The OK (confirm) button's id.
pub const OK: &str = "touch-ok";
/// The BACK button's id.
pub const BACK: &str = "touch-back";
/// The pad's up button.
pub const UP: &str = "touch-up";
/// The pad's down button.
pub const DOWN: &str = "touch-down";
/// The pad's left button.
pub const LEFT: &str = "touch-left";
/// The pad's right button.
pub const RIGHT: &str = "touch-right";

/// Which set of controls is on screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TouchLayout {
    /// The stick, FIRE, BOMB and pause.
    Play,
    /// The four-way pad, OK and BACK.
    Menus,
}

/// The layout a screen uses.
pub fn layout_for(screen: GameScreen) -> TouchLayout {
    match screen {
        GameScreen::Playing => TouchLayout::Play,
        _ => TouchLayout::Menus,
    }
}

fn button(id: &str, x: f32, y: f32, radius: f32, label: &str) -> VirtualButton {
    let mut b = VirtualButton::new(id, Vector2::new(x, y), radius, VirtualOutput::Action);
    b.label = Some(label.to_string());
    b
}

/// Replaces the controls with a layout (the visibility setting is kept).
pub fn apply_layout(controls: &mut VirtualControls, layout: TouchLayout) {
    controls.clear();
    controls.style.font = Some(FontKey::new(keys::fonts::FUTURE_THIN));
    controls.style.outline = Color::from_rgba(180, 230, 255, 190);
    match layout {
        TouchLayout::Play => {
            let mut stick = VirtualStick::new(GamepadStick::Left, Vector2::new(150.0, 590.0), 90.0);
            stick.floating = true;
            stick.capture_radius = 260.0;
            controls.add_stick(stick);
            controls.add_button(button(FIRE, 1160.0, 590.0, 72.0, "FIRE"));
            controls.add_button(button(BOMB, 1010.0, 640.0, 50.0, "BOMB"));
            controls.add_button(button(PAUSE, 1225.0, 96.0, 34.0, "II"));
        }
        TouchLayout::Menus => {
            controls.add_button(button(UP, 150.0, 500.0, 44.0, "^"));
            controls.add_button(button(DOWN, 150.0, 650.0, 44.0, "v"));
            controls.add_button(button(LEFT, 75.0, 575.0, 44.0, "<"));
            controls.add_button(button(RIGHT, 225.0, 575.0, 44.0, ">"));
            controls.add_button(button(OK, 1160.0, 590.0, 64.0, "OK"));
            controls.add_button(button(BACK, 1020.0, 645.0, 46.0, "BACK"));
        }
    }
}

/// The current layout of a set of controls (by what is in it).
pub fn current_layout(controls: &VirtualControls) -> Option<TouchLayout> {
    if controls.button(FIRE).is_some() {
        Some(TouchLayout::Play)
    } else if controls.button(OK).is_some() {
        Some(TouchLayout::Menus)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::controls::{self, read_menu, read_play};
    use brixinvaders_rules::GamepadProfile;
    use codebrix_gameengine::input::{Input, InputDeviceKind, InputEvent, PointerKind};
    use codebrix_gameengine::presentation::{Presentation, RenderResolution};

    fn rig(layout: TouchLayout, profile: GamepadProfile) -> (Input, Presentation, codebrix_gameengine::input::actions::InputActionMap) {
        let mut presentation = Presentation::new(RenderResolution::Fixed { width: 1280, height: 720 });
        presentation.update_canvas(1280.0, 720.0, 1.0);
        let mut input = Input::new();
        apply_layout(&mut input.virtual_controls, layout);
        let mut map = controls::new_map(profile);
        map.update(&mut input, 1.0 / 60.0);
        (input, presentation, map)
    }

    fn touch(input: &mut Input, p: &Presentation, id: i64, x: f32, y: f32) {
        input.handle_event(&InputEvent::pointer_down(id, PointerKind::Touch, x, y), p);
    }

    #[test]
    fn the_play_layout_fires_bombs_pauses_and_moves_in_both_profiles() {
        for profile in [GamepadProfile::Classic, GamepadProfile::Shoulder] {
            let (mut input, p, mut map) = rig(TouchLayout::Play, profile);
            touch(&mut input, &p, 1, 1160.0, 590.0);
            touch(&mut input, &p, 2, 1010.0, 640.0);
            touch(&mut input, &p, 3, 150.0, 590.0);
            input.handle_event(&InputEvent::pointer_move(3, PointerKind::Touch, 240.0, 590.0, true), &p);
            map.update(&mut input, 1.0 / 60.0);
            let play = read_play(&map);
            assert!(play.fire() && play.bomb(), "{profile:?}");
            assert!(play.move_axis() > 0.9, "the floating stick pushed right: {}", play.move_axis());
            assert_eq!(map.last_device(), InputDeviceKind::Touch);
            touch(&mut input, &p, 4, 1225.0, 96.0);
            map.update(&mut input, 1.0 / 60.0);
            assert!(read_menu(&map, false).pause);
        }
    }

    #[test]
    fn the_menu_layout_drives_the_menus() {
        let (mut input, p, mut map) = rig(TouchLayout::Menus, GamepadProfile::Classic);
        touch(&mut input, &p, 1, 150.0, 650.0);
        map.update(&mut input, 1.0 / 60.0);
        assert!(read_menu(&map, false).down);
        touch(&mut input, &p, 2, 1160.0, 590.0);
        touch(&mut input, &p, 3, 1020.0, 645.0);
        map.update(&mut input, 1.0 / 60.0);
        let menu = read_menu(&map, false);
        assert!(menu.confirm && menu.back);
    }

    #[test]
    fn layouts_follow_the_screen_and_replace_each_other() {
        assert_eq!(layout_for(GameScreen::Playing), TouchLayout::Play);
        assert_eq!(layout_for(GameScreen::Paused), TouchLayout::Menus);
        assert_eq!(layout_for(GameScreen::Title), TouchLayout::Menus);
        let mut controls = VirtualControls::new();
        assert_eq!(current_layout(&controls), None);
        apply_layout(&mut controls, TouchLayout::Play);
        assert_eq!(current_layout(&controls), Some(TouchLayout::Play));
        assert_eq!(controls.sticks.len(), 1);
        apply_layout(&mut controls, TouchLayout::Menus);
        assert_eq!(current_layout(&controls), Some(TouchLayout::Menus));
        assert!(controls.sticks.is_empty() && controls.buttons.len() == 6);
        assert!(controls.is_visible(InputDeviceKind::Touch) && !controls.is_visible(InputDeviceKind::Gamepad));
    }
}
