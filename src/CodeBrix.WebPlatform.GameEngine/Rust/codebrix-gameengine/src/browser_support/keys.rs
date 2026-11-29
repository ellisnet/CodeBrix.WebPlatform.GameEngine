//! KEY CLAIMING: which key presses must not reach the page (a claimed key does not scroll the
//! page, move the focus or open the browser's find bar). The canvas host asks every layer
//! (`CanvasRenderer::claims_key`, with the modifiers the browser's key event carries); the engine's
//! layer answers from the engine's claimed keys through [`should_prevent_default`].

use crate::input::keyboard::KeyCode;
use crate::input::Modifiers;

/// Whether the browser's default action of a key press must be prevented: the key is claimed
/// (by the game's action map, say) and no Ctrl, Meta or Alt is held (so the browser's own
/// shortcuts - copy, reload, close tab, Alt+Left for Back, Alt+D for the address bar - keep
/// working whatever the game claims; the key still reaches the game). F5 and F12 and the browser's
/// fullscreen key F11 are never prevented.
pub fn should_prevent_default(code: &str, modifiers: Modifiers, is_claimed: &dyn Fn(KeyCode) -> bool) -> bool {
    if modifiers.ctrl || modifiers.meta || modifiers.alt || matches!(code, "F5" | "F11" | "F12") {
        return false;
    }
    KeyCode::from_code(code).is_some_and(is_claimed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_claimed_keys_without_shortcut_modifiers_are_kept_from_the_page() {
        let claimed = |k: KeyCode| k == KeyCode::from_code("Tab").unwrap() || k == KeyCode::from_code("F5").unwrap();
        assert!(should_prevent_default("Tab", Modifiers::default(), &claimed));
        assert!(should_prevent_default("Tab", Modifiers { shift: true, ..Modifiers::default() }, &claimed));
        assert!(!should_prevent_default("Tab", Modifiers { ctrl: true, ..Modifiers::default() }, &claimed));
        assert!(!should_prevent_default("Tab", Modifiers { meta: true, ..Modifiers::default() }, &claimed));
        assert!(!should_prevent_default("KeyA", Modifiers::default(), &claimed));
        assert!(!should_prevent_default("F5", Modifiers::default(), &claimed), "reload stays the browser's");
        assert!(!should_prevent_default("Unidentified", Modifiers::default(), &|_| true));
    }

    #[test]
    fn alt_combinations_reach_the_browser() {
        let claimed = |k: KeyCode| k == KeyCode::from_code("ArrowLeft").unwrap() || k == KeyCode::from_code("KeyD").unwrap();
        let alt = Modifiers { alt: true, ..Modifiers::default() };
        assert!(should_prevent_default("ArrowLeft", Modifiers::default(), &claimed));
        assert!(!should_prevent_default("ArrowLeft", alt, &claimed), "Alt+Left is the browser's Back");
        assert!(!should_prevent_default("KeyD", alt, &claimed), "Alt+D is the address bar");
    }
}
