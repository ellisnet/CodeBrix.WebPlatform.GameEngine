//! The keyboard: [`KeyCode`] (PHYSICAL key positions, the W3C `KeyboardEvent.code` names),
//! [`KeyboardState`], [`KeyEvent`] and [`KeyAction`].
//!
//! Bindings use the key's POSITION, so W-A-S-D is the same four keys on any layout; the label to
//! show the player comes from [`KeyboardState::display_name`], which uses the character the
//! browser last reported for that position (a French layout shows "A" for [`KeyCode::KeyQ`]).

use std::collections::{BTreeMap, HashMap};

use super::latch::Latched;
use super::Modifiers;

macro_rules! key_codes {
    ($( $variant:ident => $code:literal, $vk:expr, $label:literal; )*) => {
        /// A physical key position (the W3C `KeyboardEvent.code` names).
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum KeyCode {
            $(
                #[doc = concat!("The key at the `", $code, "` position (\"", $label, "\" on a US layout).")]
                $variant,
            )*
        }

        impl KeyCode {
            /// Every key code, in declaration order.
            pub const ALL: &'static [KeyCode] = &[$( KeyCode::$variant, )*];

            /// The W3C `code` name ("KeyW", "ArrowLeft", "Space").
            pub fn code(self) -> &'static str {
                match self { $( KeyCode::$variant => $code, )* }
            }

            /// The .NET `Windows.System.VirtualKey` name of the key, where one exists ("W",
            /// "Left", "Space", "LeftShift", "Number1", "NumberPad0"); the shared profile format
            /// writes keys with it.
            pub fn virtual_key_name(self) -> Option<&'static str> {
                match self { $( KeyCode::$variant => $vk, )* }
            }

            /// The key's English label for display ("W", "Left", "Space", "Left Shift").
            pub fn default_name(self) -> &'static str {
                match self { $( KeyCode::$variant => $label, )* }
            }
        }
    };
}

key_codes! {
    KeyA => "KeyA", Some("A"), "A"; KeyB => "KeyB", Some("B"), "B"; KeyC => "KeyC", Some("C"), "C";
    KeyD => "KeyD", Some("D"), "D"; KeyE => "KeyE", Some("E"), "E"; KeyF => "KeyF", Some("F"), "F";
    KeyG => "KeyG", Some("G"), "G"; KeyH => "KeyH", Some("H"), "H"; KeyI => "KeyI", Some("I"), "I";
    KeyJ => "KeyJ", Some("J"), "J"; KeyK => "KeyK", Some("K"), "K"; KeyL => "KeyL", Some("L"), "L";
    KeyM => "KeyM", Some("M"), "M"; KeyN => "KeyN", Some("N"), "N"; KeyO => "KeyO", Some("O"), "O";
    KeyP => "KeyP", Some("P"), "P"; KeyQ => "KeyQ", Some("Q"), "Q"; KeyR => "KeyR", Some("R"), "R";
    KeyS => "KeyS", Some("S"), "S"; KeyT => "KeyT", Some("T"), "T"; KeyU => "KeyU", Some("U"), "U";
    KeyV => "KeyV", Some("V"), "V"; KeyW => "KeyW", Some("W"), "W"; KeyX => "KeyX", Some("X"), "X";
    KeyY => "KeyY", Some("Y"), "Y"; KeyZ => "KeyZ", Some("Z"), "Z";
    Digit0 => "Digit0", Some("Number0"), "0"; Digit1 => "Digit1", Some("Number1"), "1";
    Digit2 => "Digit2", Some("Number2"), "2"; Digit3 => "Digit3", Some("Number3"), "3";
    Digit4 => "Digit4", Some("Number4"), "4"; Digit5 => "Digit5", Some("Number5"), "5";
    Digit6 => "Digit6", Some("Number6"), "6"; Digit7 => "Digit7", Some("Number7"), "7";
    Digit8 => "Digit8", Some("Number8"), "8"; Digit9 => "Digit9", Some("Number9"), "9";
    F1 => "F1", Some("F1"), "F1"; F2 => "F2", Some("F2"), "F2"; F3 => "F3", Some("F3"), "F3";
    F4 => "F4", Some("F4"), "F4"; F5 => "F5", Some("F5"), "F5"; F6 => "F6", Some("F6"), "F6";
    F7 => "F7", Some("F7"), "F7"; F8 => "F8", Some("F8"), "F8"; F9 => "F9", Some("F9"), "F9";
    F10 => "F10", Some("F10"), "F10"; F11 => "F11", Some("F11"), "F11"; F12 => "F12", Some("F12"), "F12";
    ArrowLeft => "ArrowLeft", Some("Left"), "Left"; ArrowRight => "ArrowRight", Some("Right"), "Right";
    ArrowUp => "ArrowUp", Some("Up"), "Up"; ArrowDown => "ArrowDown", Some("Down"), "Down";
    Space => "Space", Some("Space"), "Space"; Enter => "Enter", Some("Enter"), "Enter";
    Escape => "Escape", Some("Escape"), "Esc"; Tab => "Tab", Some("Tab"), "Tab";
    Backspace => "Backspace", Some("Back"), "Backspace";
    ShiftLeft => "ShiftLeft", Some("LeftShift"), "Left Shift"; ShiftRight => "ShiftRight", Some("RightShift"), "Right Shift";
    ControlLeft => "ControlLeft", Some("LeftControl"), "Left Ctrl"; ControlRight => "ControlRight", Some("RightControl"), "Right Ctrl";
    AltLeft => "AltLeft", Some("LeftMenu"), "Left Alt"; AltRight => "AltRight", Some("RightMenu"), "Right Alt";
    MetaLeft => "MetaLeft", Some("LeftWindows"), "Left Meta"; MetaRight => "MetaRight", Some("RightWindows"), "Right Meta";
    CapsLock => "CapsLock", Some("CapitalLock"), "Caps Lock";
    Insert => "Insert", Some("Insert"), "Insert"; Delete => "Delete", Some("Delete"), "Delete";
    Home => "Home", Some("Home"), "Home"; End => "End", Some("End"), "End";
    PageUp => "PageUp", Some("PageUp"), "Page Up"; PageDown => "PageDown", Some("PageDown"), "Page Down";
    Numpad0 => "Numpad0", Some("NumberPad0"), "Num 0"; Numpad1 => "Numpad1", Some("NumberPad1"), "Num 1";
    Numpad2 => "Numpad2", Some("NumberPad2"), "Num 2"; Numpad3 => "Numpad3", Some("NumberPad3"), "Num 3";
    Numpad4 => "Numpad4", Some("NumberPad4"), "Num 4"; Numpad5 => "Numpad5", Some("NumberPad5"), "Num 5";
    Numpad6 => "Numpad6", Some("NumberPad6"), "Num 6"; Numpad7 => "Numpad7", Some("NumberPad7"), "Num 7";
    Numpad8 => "Numpad8", Some("NumberPad8"), "Num 8"; Numpad9 => "Numpad9", Some("NumberPad9"), "Num 9";
    NumpadAdd => "NumpadAdd", Some("Add"), "Num +"; NumpadSubtract => "NumpadSubtract", Some("Subtract"), "Num -";
    NumpadMultiply => "NumpadMultiply", Some("Multiply"), "Num *"; NumpadDivide => "NumpadDivide", Some("Divide"), "Num /";
    NumpadDecimal => "NumpadDecimal", Some("Decimal"), "Num ."; NumpadEnter => "NumpadEnter", None, "Num Enter";
    Minus => "Minus", None, "-"; Equal => "Equal", None, "="; BracketLeft => "BracketLeft", None, "[";
    BracketRight => "BracketRight", None, "]"; Backslash => "Backslash", None, "\\"; Semicolon => "Semicolon", None, ";";
    Quote => "Quote", None, "'"; Backquote => "Backquote", None, "`"; Comma => "Comma", None, ",";
    Period => "Period", None, "."; Slash => "Slash", None, "/"; IntlBackslash => "IntlBackslash", None, "\\";
    ContextMenu => "ContextMenu", Some("Application"), "Menu"; PrintScreen => "PrintScreen", Some("Snapshot"), "Print Screen";
    ScrollLock => "ScrollLock", Some("Scroll"), "Scroll Lock"; Pause => "Pause", Some("Pause"), "Pause";
    NumLock => "NumLock", Some("NumberKeyLock"), "Num Lock";
}

impl KeyCode {
    /// The key of a W3C `code` name.
    pub fn from_code(code: &str) -> Option<KeyCode> {
        KeyCode::ALL.iter().copied().find(|k| k.code() == code)
    }

    /// The key of a .NET `VirtualKey` name (the generic "Shift", "Control" and "Menu" are not
    /// one key: see [`KeyCode::from_virtual_key_name_all`]).
    pub fn from_virtual_key_name(name: &str) -> Option<KeyCode> {
        KeyCode::ALL.iter().copied().find(|k| k.virtual_key_name() == Some(name))
    }

    /// Every key a .NET `VirtualKey` name stands for: one key, or the left and right keys for the
    /// generic "Shift", "Control", "Menu" (Alt) and "LeftWindows"-less "Windows".
    pub fn from_virtual_key_name_all(name: &str) -> Vec<KeyCode> {
        match name {
            "Shift" => vec![KeyCode::ShiftLeft, KeyCode::ShiftRight],
            "Control" => vec![KeyCode::ControlLeft, KeyCode::ControlRight],
            "Menu" => vec![KeyCode::AltLeft, KeyCode::AltRight],
            _ => KeyCode::from_virtual_key_name(name).into_iter().collect(),
        }
    }

    /// A best guess at the key from the browser's `key` VALUE, for an event whose `code` is
    /// empty or unknown (some on-screen keyboards): letters, digits, the space, and the named
    /// keys.
    pub fn from_key_value(key: &str) -> Option<KeyCode> {
        let mut chars = key.chars();
        if let (Some(c), None) = (chars.next(), chars.next()) {
            let upper = c.to_ascii_uppercase();
            if upper.is_ascii_uppercase() {
                return KeyCode::from_code(&format!("Key{upper}"));
            }
            if c.is_ascii_digit() {
                return KeyCode::from_code(&format!("Digit{c}"));
            }
            if c == ' ' {
                return Some(KeyCode::Space);
            }
            return None;
        }
        match key {
            "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown" | "Enter" | "Escape" | "Tab" | "Backspace" | "Insert"
            | "Delete" | "Home" | "End" | "PageUp" | "PageDown" | "CapsLock" | "ContextMenu" | "PrintScreen" | "ScrollLock"
            | "Pause" | "NumLock" => KeyCode::from_code(key),
            "Esc" => Some(KeyCode::Escape),
            "Shift" => Some(KeyCode::ShiftLeft),
            "Control" => Some(KeyCode::ControlLeft),
            "Alt" => Some(KeyCode::AltLeft),
            "Meta" => Some(KeyCode::MetaLeft),
            f if f.len() <= 3 && f.starts_with('F') => KeyCode::from_code(f),
            _ => None,
        }
    }

    /// Whether this is a modifier key on its own (Shift, Control, Alt, Meta - left or right).
    pub fn is_modifier(self) -> bool {
        matches!(
            self,
            KeyCode::ShiftLeft
                | KeyCode::ShiftRight
                | KeyCode::ControlLeft
                | KeyCode::ControlRight
                | KeyCode::AltLeft
                | KeyCode::AltRight
                | KeyCode::MetaLeft
                | KeyCode::MetaRight
        )
    }

    /// The name the shared profile format writes: the VirtualKey name where one exists, else the
    /// W3C code name.
    pub fn profile_name(self) -> &'static str {
        self.virtual_key_name().unwrap_or(self.code())
    }

    fn index(self) -> usize {
        self as usize
    }
}

/// What happened to a key (the .NET `KeyAction`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KeyAction {
    /// It went down.
    Pressed,
    /// It went up.
    Released,
    /// The keyboard's auto-repeat while it is held.
    Repeated,
}

/// One key event of this frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyEvent {
    /// The physical key.
    pub code: KeyCode,
    /// The browser's key VALUE ("a", "A", "ArrowLeft", " "), for typing text.
    pub key: String,
    /// What happened.
    pub action: KeyAction,
    /// The modifier keys held.
    pub modifiers: Modifiers,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct KeyRecord {
    down: bool,
    presses: u64,
    releases: u64,
    repeats: u64,
}

/// The keyboard's state: what is held, monotonic press / release / repeat COUNTS per key (so an
/// edge between two frames is never lost: compare a count with the one read last time), this
/// frame's events, the modifiers, display labels and key CLAIMS.
#[derive(Clone, Debug)]
pub struct KeyboardState {
    keys: Vec<KeyRecord>,
    events: Latched<KeyEvent>,
    modifiers: Modifiers,
    labels: HashMap<KeyCode, String>,
    claims: BTreeMap<KeyCode, u32>,
    claims_changed: bool,
}

impl Default for KeyboardState {
    fn default() -> Self {
        KeyboardState {
            keys: vec![KeyRecord::default(); KeyCode::ALL.len()],
            events: Latched::default(),
            modifiers: Modifiers::NONE,
            labels: HashMap::new(),
            claims: BTreeMap::new(),
            claims_changed: false,
        }
    }
}

impl KeyboardState {
    /// A keyboard with nothing held.
    pub fn new() -> KeyboardState {
        KeyboardState::default()
    }

    /// A key went down (`repeat`: the keyboard's auto-repeat). A repeat for a key not known to be
    /// down counts as a press; a second press without a release counts as a repeat.
    pub fn key_down(&mut self, code: KeyCode, key: &str, repeat: bool, modifiers: Modifiers) {
        self.modifiers = modifiers;
        if let Some(label) = display_label(key) {
            self.labels.insert(code, label);
        }
        let record = &mut self.keys[code.index()];
        let action = if record.down {
            record.repeats += 1;
            KeyAction::Repeated
        } else {
            record.down = true;
            record.presses += 1;
            KeyAction::Pressed
        };
        let _ = repeat;
        self.events.push(KeyEvent { code, key: key.to_string(), action, modifiers });
    }

    /// A key went up (ignored when it was not down).
    pub fn key_up(&mut self, code: KeyCode, key: &str, modifiers: Modifiers) {
        self.modifiers = modifiers;
        let record = &mut self.keys[code.index()];
        if record.down {
            record.down = false;
            record.releases += 1;
            self.events.push(KeyEvent { code, key: key.to_string(), action: KeyAction::Released, modifiers });
        }
    }

    /// Releases every held key (focus lost: a key-up that happens elsewhere never arrives).
    pub fn release_all(&mut self) {
        for (i, record) in self.keys.iter_mut().enumerate() {
            if record.down {
                record.down = false;
                record.releases += 1;
                self.events.push(KeyEvent {
                    code: KeyCode::ALL[i],
                    key: String::new(),
                    action: KeyAction::Released,
                    modifiers: Modifiers::NONE,
                });
            }
        }
        self.modifiers = Modifiers::NONE;
    }

    /// Whether a key is held.
    pub fn is_down(&self, code: KeyCode) -> bool {
        self.keys[code.index()].down
    }

    /// Every held key.
    pub fn held_keys(&self) -> Vec<KeyCode> {
        KeyCode::ALL.iter().copied().filter(|k| self.is_down(*k)).collect()
    }

    /// How many times the key has gone down, ever.
    pub fn press_count(&self, code: KeyCode) -> u64 {
        self.keys[code.index()].presses
    }

    /// How many times the key has gone up, ever.
    pub fn release_count(&self, code: KeyCode) -> u64 {
        self.keys[code.index()].releases
    }

    /// How many auto-repeats the key has had, ever.
    pub fn repeat_count(&self, code: KeyCode) -> u64 {
        self.keys[code.index()].repeats
    }

    /// The key events, in order: inside a fixed step those since the previous step, outside a
    /// step this frame's (THE INPUT LATCH, [`crate::input::latch`]).
    pub fn key_events(&self) -> &[KeyEvent] {
        self.events.view()
    }

    /// Whether the key went down: inside a fixed step since the previous step, outside a step
    /// this frame (THE INPUT LATCH).
    pub fn was_pressed_this_frame(&self, code: KeyCode) -> bool {
        self.events.view().iter().any(|e| e.code == code && e.action == KeyAction::Pressed)
    }

    /// The modifier keys held at the last key event.
    pub fn modifiers(&self) -> Modifiers {
        self.modifiers
    }

    /// The label to show for a key: the character the browser last reported for that position
    /// (upper-cased), else the key's English name.
    pub fn display_name(&self, code: KeyCode) -> String {
        self.labels.get(&code).cloned().unwrap_or_else(|| code.default_name().to_string())
    }

    /// Claims a key: while the canvas has the focus, the browser module stops the key's default
    /// action (scrolling, focus moves). Claims are COUNTED: each claim needs its own unclaim.
    pub fn claim_key(&mut self, code: KeyCode) {
        let count = self.claims.entry(code).or_insert(0);
        *count += 1;
        if *count == 1 {
            self.claims_changed = true;
        }
    }

    /// Withdraws one claim of a key.
    pub fn unclaim_key(&mut self, code: KeyCode) {
        if let Some(count) = self.claims.get_mut(&code) {
            *count -= 1;
            if *count == 0 {
                self.claims.remove(&code);
                self.claims_changed = true;
            }
        }
    }

    /// Withdraws every claim of every key.
    pub fn unclaim_all_keys(&mut self) {
        if !self.claims.is_empty() {
            self.claims.clear();
            self.claims_changed = true;
        }
    }

    /// Whether a key is claimed.
    pub fn is_key_claimed(&self, code: KeyCode) -> bool {
        self.claims.contains_key(&code)
    }

    /// Every claimed key.
    pub fn claimed_keys(&self) -> Vec<KeyCode> {
        self.claims.keys().copied().collect()
    }

    /// Whether the claimed set changed since the last call (the engine turns it into a
    /// platform request).
    pub fn take_claims_changed(&mut self) -> bool {
        std::mem::take(&mut self.claims_changed)
    }

    /// Clears this frame's events (the engine calls it at the end of each frame; events not yet
    /// seen by a fixed step keep waiting for one).
    pub fn end_frame(&mut self) {
        self.events.end_frame();
    }

    /// A fixed step begins (the engine calls it): the step view holds the events since the
    /// previous step.
    pub fn begin_step(&mut self) {
        self.events.begin_step();
    }

    /// The fixed step ended (the engine calls it).
    pub fn end_step(&mut self) {
        self.events.end_step();
    }

    /// Drops the events waiting for a step (the engine calls it after a frame that did not step
    /// the simulation).
    pub fn discard_step_events(&mut self) {
        self.events.discard_pending();
    }
}

fn display_label(key: &str) -> Option<String> {
    let mut chars = key.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) if !c.is_whitespace() && !c.is_control() => Some(c.to_uppercase().collect()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_and_virtual_key_names_round_trip() {
        for key in KeyCode::ALL {
            assert_eq!(KeyCode::from_code(key.code()), Some(*key));
            if let Some(vk) = key.virtual_key_name() {
                assert_eq!(KeyCode::from_virtual_key_name(vk), Some(*key), "{vk}");
            }
            assert_eq!(KeyCode::from_virtual_key_name_all(key.profile_name()).first().copied().or(KeyCode::from_code(key.profile_name())), Some(*key));
        }
        assert_eq!(KeyCode::from_code("Nope"), None);
        assert_eq!(KeyCode::from_virtual_key_name_all("Shift"), vec![KeyCode::ShiftLeft, KeyCode::ShiftRight]);
        assert_eq!(KeyCode::from_virtual_key_name_all("Control").len(), 2);
        assert_eq!(KeyCode::from_virtual_key_name_all("Menu").len(), 2);
        assert!(KeyCode::from_virtual_key_name_all("Nothing").is_empty());
        assert_eq!(KeyCode::Minus.profile_name(), "Minus");
        assert_eq!(KeyCode::ArrowLeft.profile_name(), "Left");
    }

    #[test]
    fn key_values_guess_a_position() {
        assert_eq!(KeyCode::from_key_value("w"), Some(KeyCode::KeyW));
        assert_eq!(KeyCode::from_key_value("W"), Some(KeyCode::KeyW));
        assert_eq!(KeyCode::from_key_value("7"), Some(KeyCode::Digit7));
        assert_eq!(KeyCode::from_key_value(" "), Some(KeyCode::Space));
        assert_eq!(KeyCode::from_key_value("ArrowUp"), Some(KeyCode::ArrowUp));
        assert_eq!(KeyCode::from_key_value("Esc"), Some(KeyCode::Escape));
        assert_eq!(KeyCode::from_key_value("F11"), Some(KeyCode::F11));
        assert_eq!(KeyCode::from_key_value("Shift"), Some(KeyCode::ShiftLeft));
        assert_eq!(KeyCode::from_key_value("é"), None);
        assert_eq!(KeyCode::from_key_value("Dead"), None);
        assert!(KeyCode::AltRight.is_modifier());
        assert!(!KeyCode::Space.is_modifier());
    }

    #[test]
    fn presses_releases_and_repeats_are_counted() {
        let mut kb = KeyboardState::new();
        kb.key_down(KeyCode::KeyW, "w", false, Modifiers::NONE);
        kb.key_down(KeyCode::KeyW, "w", true, Modifiers::NONE);
        kb.key_down(KeyCode::KeyW, "w", false, Modifiers::NONE);
        assert!(kb.is_down(KeyCode::KeyW));
        assert_eq!((kb.press_count(KeyCode::KeyW), kb.repeat_count(KeyCode::KeyW)), (1, 2));
        kb.key_up(KeyCode::KeyW, "w", Modifiers::NONE);
        kb.key_up(KeyCode::KeyW, "w", Modifiers::NONE);
        assert_eq!(kb.release_count(KeyCode::KeyW), 1);
        let actions: Vec<KeyAction> = kb.key_events().iter().map(|e| e.action).collect();
        assert_eq!(actions, [KeyAction::Pressed, KeyAction::Repeated, KeyAction::Repeated, KeyAction::Released]);
        assert!(kb.was_pressed_this_frame(KeyCode::KeyW));
        kb.end_frame();
        assert!(kb.key_events().is_empty());
        assert_eq!(kb.press_count(KeyCode::KeyW), 1, "counts survive the frame");
    }

    #[test]
    fn a_repeat_without_a_press_counts_as_a_press() {
        let mut kb = KeyboardState::new();
        kb.key_down(KeyCode::Space, " ", true, Modifiers::NONE);
        assert_eq!(kb.press_count(KeyCode::Space), 1);
        assert_eq!(kb.key_events()[0].action, KeyAction::Pressed);
    }

    #[test]
    fn release_all_lets_go_of_everything() {
        let mut kb = KeyboardState::new();
        let shift = Modifiers { shift: true, ..Modifiers::NONE };
        kb.key_down(KeyCode::ShiftLeft, "Shift", false, shift);
        kb.key_down(KeyCode::KeyA, "A", false, shift);
        assert_eq!(kb.modifiers(), shift);
        assert_eq!(kb.held_keys(), vec![KeyCode::KeyA, KeyCode::ShiftLeft]);
        kb.release_all();
        assert!(kb.held_keys().is_empty());
        assert_eq!(kb.release_count(KeyCode::KeyA), 1);
        assert_eq!(kb.modifiers(), Modifiers::NONE);
    }

    #[test]
    fn display_names_follow_the_layout() {
        let mut kb = KeyboardState::new();
        assert_eq!(kb.display_name(KeyCode::KeyQ), "Q");
        kb.key_down(KeyCode::KeyQ, "a", false, Modifiers::NONE);
        assert_eq!(kb.display_name(KeyCode::KeyQ), "A");
        kb.key_down(KeyCode::Space, " ", false, Modifiers::NONE);
        assert_eq!(kb.display_name(KeyCode::Space), "Space");
        kb.key_down(KeyCode::ArrowLeft, "ArrowLeft", false, Modifiers::NONE);
        assert_eq!(kb.display_name(KeyCode::ArrowLeft), "Left");
    }

    #[test]
    fn claims_are_counted() {
        let mut kb = KeyboardState::new();
        kb.claim_key(KeyCode::Tab);
        kb.claim_key(KeyCode::Tab);
        assert!(kb.take_claims_changed());
        assert!(!kb.take_claims_changed());
        kb.unclaim_key(KeyCode::Tab);
        assert!(kb.is_key_claimed(KeyCode::Tab));
        assert!(!kb.take_claims_changed());
        kb.unclaim_key(KeyCode::Tab);
        assert!(!kb.is_key_claimed(KeyCode::Tab));
        assert!(kb.take_claims_changed());
        kb.unclaim_key(KeyCode::Tab);
        kb.claim_key(KeyCode::F1);
        assert_eq!(kb.claimed_keys(), vec![KeyCode::F1]);
        kb.unclaim_all_keys();
        assert!(kb.claimed_keys().is_empty());
    }
}
