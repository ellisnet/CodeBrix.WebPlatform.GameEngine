//! The input-profile data shape both engines can read: JSON, written and read with
//! [`crate::json`]. (DESIGN: the .NET engine has no file form of `InputBindingProfile` today; a C#
//! reader of this shape is a few lines of System.Text.Json.)
//!
//! ```text
//! { "format": "codebrix-input-profile", "version": 1, "name": "Classic",
//!   "actions": {
//!     "MoveLeft": [ { "key": "Left" }, { "key": "A" }, { "dpad": "Left" } ],
//!     "Fire":     [ { "key": "Space", "display": "Space" }, { "button": "A" } ],
//!     "MenuUp":   [ { "key": "Up" }, { "dpad": "Up" }, { "stick": "Left", "direction": "Up" } ],
//!     "Click":    [ { "mouse": "Left" } ],
//!     "Bomb":     [ { "touch": "bomb" } ],
//!     "Dash":     [ { "stick": "Left", "direction": "Up|Right" }, { "gesture": "Swipe", "direction": "Right" } ],
//!     "Jump":     [ { "gesture": "Tap" } ] } }
//! ```
//!
//! - Keys are written with the .NET `Windows.System.VirtualKey` names where one exists (`Left`,
//!   `A`, `Space`, `LeftShift`, `Number1`, `NumberPad0`, `Enter`, `Escape`), else the W3C code name
//!   (`Minus`, `BracketLeft`, `NumpadEnter`); reading accepts either. The generic VirtualKey names
//!   `Shift`, `Control` and `Menu` read as two bindings (the left and the right key).
//! - Buttons are the .NET Sdl2 names (`A`, `LeftShoulder`, `DPadUp`); D-pad and stick directions
//!   are `Up`, `Down`, `Left`, `Right` (a diagonal `Up|Left`, for the D-pad AND a stick push;
//!   a direction naming opposite sides, `Up|Down`, is refused); sticks `Left`, `Right`.
//! - `mouse`, `touch` and `gesture` (`Tap`, or `Swipe` with a `direction` of `Up`, `Down`, `Left`,
//!   `Right`) bindings are this engine's own (a .NET reader skips them).
//! - A file holds one profile, or several: `{ "format": .., "version": 1, "profiles": [ .. ] }`.
//! - A reader of version 1 ignores members it does not know, so later versions can add some.

use super::actions::{InputBinding, InputBindingProfile};
use super::gamepad::{GamepadButton, GamepadStick, StickDirection};
use super::gestures::SwipeDirection;
use super::keyboard::KeyCode;
use super::mouse::MouseButton;
use crate::error::EngineError;
use crate::json::{self, JsonValue};

/// The `format` value of the shape.
pub const PROFILE_FORMAT: &str = "codebrix-input-profile";

/// The version this engine writes and reads.
pub const PROFILE_VERSION: i64 = 1;

fn error(message: impl Into<String>) -> EngineError {
    EngineError::format("input profile", message)
}

fn binding_to_json(binding: &InputBinding) -> JsonValue {
    let mut members: Vec<(String, JsonValue)> = Vec::new();
    match binding {
        InputBinding::Key { code, display_name } => {
            members.push(("key".into(), code.profile_name().into()));
            if let Some(d) = display_name {
                members.push(("display".into(), d.as_str().into()));
            }
        }
        InputBinding::GamepadButton(b) => members.push(("button".into(), b.name().into())),
        InputBinding::DPad(d) => members.push(("dpad".into(), d.name().into())),
        InputBinding::StickPush { stick, direction } => {
            members.push(("stick".into(), stick.name().into()));
            members.push(("direction".into(), direction.name().into()));
        }
        InputBinding::MouseButton(b) => members.push(("mouse".into(), b.name().into())),
        InputBinding::VirtualButton(id) => members.push(("touch".into(), id.as_str().into())),
        InputBinding::Tap => members.push(("gesture".into(), "Tap".into())),
        InputBinding::Swipe(d) => {
            members.push(("gesture".into(), "Swipe".into()));
            members.push(("direction".into(), d.name().into()));
        }
    }
    JsonValue::Object(members)
}

fn profile_value(profile: &InputBindingProfile) -> JsonValue {
    let actions = profile
        .entries()
        .iter()
        .map(|(action, bindings)| (action.clone(), JsonValue::Array(bindings.iter().map(binding_to_json).collect())))
        .collect();
    JsonValue::Object(vec![
        ("format".into(), PROFILE_FORMAT.into()),
        ("version".into(), JsonValue::Number(PROFILE_VERSION as f64)),
        ("name".into(), profile.name().into()),
        ("actions".into(), JsonValue::Object(actions)),
    ])
}

/// One profile as JSON (indented).
pub fn profile_to_json(profile: &InputBindingProfile) -> String {
    profile_value(profile).to_json_pretty()
}

/// Several profiles in one JSON document (indented).
pub fn profiles_to_json(profiles: &[InputBindingProfile]) -> String {
    JsonValue::Object(vec![
        ("format".into(), PROFILE_FORMAT.into()),
        ("version".into(), JsonValue::Number(PROFILE_VERSION as f64)),
        ("profiles".into(), JsonValue::Array(profiles.iter().map(profile_value).collect())),
    ])
    .to_json_pretty()
}

fn check_header(value: &JsonValue) -> Result<(), EngineError> {
    match value.get("format").and_then(JsonValue::as_str) {
        Some(PROFILE_FORMAT) | None => {}
        Some(other) => return Err(error(format!("\"format\" is \"{other}\", not \"{PROFILE_FORMAT}\""))),
    }
    match value.get("version") {
        None => Ok(()),
        Some(v) => match v.as_i64() {
            Some(1) => Ok(()),
            Some(n) => Err(error(format!("version {n} is not supported (this engine reads version {PROFILE_VERSION})"))),
            None => Err(error("\"version\" must be a whole number")),
        },
    }
}

fn text_member<'a>(binding: &'a JsonValue, name: &str, context: &str) -> Result<&'a str, EngineError> {
    binding.get(name).and_then(JsonValue::as_str).ok_or_else(|| error(format!("{context}: \"{name}\" must be a string")))
}

fn bindings_from_json(value: &JsonValue, action: &str) -> Result<Vec<InputBinding>, EngineError> {
    let context = format!("action \"{action}\"");
    let mut out = Vec::new();
    if value.get("key").is_some() {
        let name = text_member(value, "key", &context)?;
        let display = value.get("display").and_then(JsonValue::as_str).map(str::to_string);
        let mut codes = KeyCode::from_virtual_key_name_all(name);
        if codes.is_empty() {
            codes.extend(KeyCode::from_code(name));
        }
        if codes.is_empty() {
            return Err(error(format!("{context}: no key is named \"{name}\"")));
        }
        out.extend(codes.into_iter().map(|code| InputBinding::Key { code, display_name: display.clone() }));
    } else if value.get("button").is_some() {
        let name = text_member(value, "button", &context)?;
        let button = GamepadButton::from_name(name).ok_or_else(|| error(format!("{context}: no gamepad button is named \"{name}\"")))?;
        out.push(InputBinding::GamepadButton(button));
    } else if value.get("dpad").is_some() {
        let name = text_member(value, "dpad", &context)?;
        let direction = StickDirection::from_name(name).filter(|d| !d.is_none() && !is_opposite(*d)).ok_or_else(|| error(format!("{context}: \"{name}\" is not a direction")))?;
        out.push(InputBinding::DPad(direction));
    } else if value.get("stick").is_some() {
        let stick_name = text_member(value, "stick", &context)?;
        let stick = GamepadStick::from_name(stick_name).ok_or_else(|| error(format!("{context}: no stick is named \"{stick_name}\"")))?;
        let dir_name = text_member(value, "direction", &context)?;
        let direction = StickDirection::from_name(dir_name)
            .filter(|d| !d.is_none() && !is_opposite(*d))
            .ok_or_else(|| error(format!("{context}: a stick push needs one direction or a diagonal, not \"{dir_name}\"")))?;
        out.push(InputBinding::StickPush { stick, direction });
    } else if value.get("mouse").is_some() {
        let name = text_member(value, "mouse", &context)?;
        let button = MouseButton::from_name(name).ok_or_else(|| error(format!("{context}: no mouse button is named \"{name}\"")))?;
        out.push(InputBinding::MouseButton(button));
    } else if value.get("touch").is_some() {
        let id = text_member(value, "touch", &context)?;
        out.push(InputBinding::VirtualButton(id.to_string()));
    } else if value.get("gesture").is_some() {
        let name = text_member(value, "gesture", &context)?;
        match name {
            "Tap" => out.push(InputBinding::Tap),
            "Swipe" => {
                let dir_name = text_member(value, "direction", &context)?;
                let direction = SwipeDirection::from_name(dir_name).ok_or_else(|| error(format!("{context}: a swipe goes \"Up\", \"Down\", \"Left\" or \"Right\", not \"{dir_name}\"")))?;
                out.push(InputBinding::Swipe(direction));
            }
            other => return Err(error(format!("{context}: no gesture is named \"{other}\" (\"Tap\" or \"Swipe\")"))),
        }
    } else {
        return Err(error(format!("{context}: a binding needs one of \"key\", \"button\", \"dpad\", \"stick\", \"mouse\", \"touch\", \"gesture\"")));
    }
    Ok(out)
}

fn is_opposite(d: StickDirection) -> bool {
    (d.contains(StickDirection::UP) && d.contains(StickDirection::DOWN)) || (d.contains(StickDirection::LEFT) && d.contains(StickDirection::RIGHT))
}

fn profile_from_value(value: &JsonValue) -> Result<InputBindingProfile, EngineError> {
    check_header(value)?;
    let name = value.get("name").and_then(JsonValue::as_str).ok_or_else(|| error("a profile needs a \"name\" string"))?;
    let actions = value.get("actions").and_then(JsonValue::as_object).ok_or_else(|| error(format!("profile \"{name}\" needs an \"actions\" object")))?;
    let mut profile = InputBindingProfile::new(name);
    for (action, bindings) in actions {
        let list = bindings.as_array().ok_or_else(|| error(format!("action \"{action}\" must be an array of bindings")))?;
        let mut all = Vec::new();
        for binding in list {
            all.extend(bindings_from_json(binding, action)?);
        }
        profile.add_bindings(action, all);
    }
    Ok(profile)
}

/// Reads one profile (a document of several gives its first).
pub fn profile_from_json(text: &str) -> Result<InputBindingProfile, EngineError> {
    let mut all = profiles_from_json(text)?;
    if all.is_empty() {
        return Err(error("the document holds no profile"));
    }
    Ok(all.remove(0))
}

/// Reads every profile of a document (one profile, or a `profiles` array).
pub fn profiles_from_json(text: &str) -> Result<Vec<InputBindingProfile>, EngineError> {
    let value = json::parse(text).map_err(|e| error(e.to_string()))?;
    if value.as_object().is_none() {
        return Err(error("the document must be a JSON object"));
    }
    match value.get("profiles") {
        Some(list) => {
            check_header(&value)?;
            let items = list.as_array().ok_or_else(|| error("\"profiles\" must be an array"))?;
            items.iter().map(profile_from_value).collect()
        }
        None => Ok(vec![profile_from_value(&value)?]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn classic() -> InputBindingProfile {
        InputBindingProfile::new("Classic")
            .bind("MoveLeft", [InputBinding::key(KeyCode::ArrowLeft), InputBinding::key(KeyCode::KeyA), InputBinding::dpad(StickDirection::LEFT)])
            .bind("Fire", [InputBinding::key_named(KeyCode::Space, "Space"), InputBinding::gamepad_button(GamepadButton::A)])
            .bind("MenuUp", [InputBinding::key(KeyCode::ArrowUp), InputBinding::stick_push(GamepadStick::Left, StickDirection::UP)])
            .bind("Other", [InputBinding::key(KeyCode::Minus), InputBinding::key(KeyCode::NumpadEnter)])
            .bind("Click", [InputBinding::mouse_button(MouseButton::Left)])
            .bind("Bomb", [InputBinding::virtual_button("bomb")])
            .bind("Diag", [InputBinding::dpad(StickDirection::UP | StickDirection::LEFT)])
            .bind("StickDiag", [InputBinding::stick_push(GamepadStick::Left, StickDirection::UP | StickDirection::LEFT)])
            .bind("Gestures", [InputBinding::tap(), InputBinding::swipe(SwipeDirection::Left)])
    }

    #[test]
    fn a_profile_round_trips() {
        let json = profile_to_json(&classic());
        assert!(json.contains("\"key\": \"Left\""));
        assert!(json.contains("\"key\": \"Minus\""));
        assert!(json.contains("\"button\": \"A\""));
        assert!(json.contains("\"direction\": \"Up\""));
        assert_eq!(profile_from_json(&json).unwrap(), classic());
    }

    #[test]
    fn several_profiles_round_trip() {
        let shoulder = classic().copy("Shoulder").rebind("Fire", [InputBinding::gamepad_button(GamepadButton::RightShoulder)]);
        let json = profiles_to_json(&[classic(), shoulder.clone()]);
        let back = profiles_from_json(&json).unwrap();
        assert_eq!(back, vec![classic(), shoulder]);
        assert_eq!(profile_from_json(&json).unwrap().name(), "Classic");
    }

    #[test]
    fn readers_accept_both_key_forms_and_generic_modifiers() {
        let text = r#"{ "name": "X", "actions": { "Bomb": [ { "key": "Shift" }, { "key": "ShiftLeft" }, { "key": "KeyW" } ], "Extra": [], "future": [ { "key": "A", "newMember": 1 } ] }, "notes": "ignored" }"#;
        let p = profile_from_json(text).unwrap();
        let bombs = p.get_bindings("Bomb");
        assert_eq!(bombs.len(), 3, "ShiftLeft is not added twice: {bombs:?}");
        assert!(bombs.contains(&InputBinding::key(KeyCode::ShiftRight)));
        assert!(bombs.contains(&InputBinding::key(KeyCode::KeyW)));
        assert!(p.contains_action("Extra"));
        assert_eq!(p.get_bindings("future"), [InputBinding::key(KeyCode::KeyA)]);
    }

    #[test]
    fn bad_documents_are_refused_in_plain_words() {
        let cases = [
            ("[1]", "must be a JSON object"),
            ("{", "could not be read"),
            (r#"{"actions":{}}"#, "needs a \"name\""),
            (r#"{"name":"x"}"#, "needs an \"actions\" object"),
            (r#"{"name":"x","actions":{"a":{}}}"#, "must be an array"),
            (r#"{"name":"x","actions":{"a":[{"key":"Banana"}]}}"#, "no key is named \"Banana\""),
            (r#"{"name":"x","actions":{"a":[{"button":"Z"}]}}"#, "no gamepad button"),
            (r#"{"name":"x","actions":{"a":[{"dpad":"None"}]}}"#, "not a direction"),
            (r#"{"name":"x","actions":{"a":[{"stick":"Middle","direction":"Up"}]}}"#, "no stick"),
            (r#"{"name":"x","actions":{"a":[{"stick":"Left","direction":"Up|Down"}]}}"#, "one direction or a diagonal"),
            (r#"{"name":"x","actions":{"a":[{"stick":"Left","direction":"None"}]}}"#, "one direction or a diagonal"),
            (r#"{"name":"x","actions":{"a":[{"dpad":"Left|Right"}]}}"#, "not a direction"),
            (r#"{"name":"x","actions":{"a":[{"gesture":"Wave"}]}}"#, "no gesture is named"),
            (r#"{"name":"x","actions":{"a":[{"gesture":"Swipe","direction":"Up|Left"}]}}"#, "a swipe goes"),
            (r#"{"name":"x","actions":{"a":[{"mouse":"Huge"}]}}"#, "no mouse button"),
            (r#"{"name":"x","actions":{"a":[{"wheel":1}]}}"#, "needs one of"),
            (r#"{"name":"x","actions":{"a":[{"key":3}]}}"#, "must be a string"),
            (r#"{"format":"other","name":"x","actions":{}}"#, "\"format\" is \"other\""),
            (r#"{"version":2,"name":"x","actions":{}}"#, "version 2 is not supported"),
            (r#"{"version":"1","name":"x","actions":{}}"#, "whole number"),
            (r#"{"profiles":{}}"#, "must be an array"),
            (r#"{"profiles":[]}"#, "no profile"),
        ];
        for (text, expected) in cases {
            let message = profile_from_json(text).unwrap_err().to_string();
            assert!(message.contains(expected), "{text}: {message}");
        }
    }
}
