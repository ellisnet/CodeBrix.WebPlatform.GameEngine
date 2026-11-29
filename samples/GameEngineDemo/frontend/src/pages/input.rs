//! The Input page: keyboard, mouse, touch and gestures, the on-screen controls, gamepads and the action map.

use dioxus::prelude::*;

use crate::demo::{use_font, use_page_host, use_ticker};
use crate::games::input::{self, InputGame};
use crate::ui::{PageCanvas, PageHead, READOUT};

/// The page.
#[component]
pub fn InputPage() -> Element {
    let host = use_page_host(input::configuration, InputGame::default);
    let font = use_font(&host);
    let _ = use_ticker(250.0);
    let stats = host.stats();
    let line = host.with_game(|g: &mut InputGame, e| format!("dot {:.0},{:.0}; jumps {}; last device {}; claimed keys {:?}; touches began {} ended {}; gestures {:?}, last \"{}\"", g.dot.x, g.dot.y, g.jumps, g.map.last_device().name(), e.input.keyboard.claimed_keys().iter().map(|k| k.code()).collect::<Vec<_>>(), g.touches_began, g.touches_ended, e.input.gestures.counts(), g.last_gesture)).unwrap_or_default();
    rsx! {
        PageHead { title: "Input",
            p { "Click (or tap, or press a key) to begin. Keys are bound by their PHYSICAL place: W-A-S-D (or the arrows, the D-pad or the left stick) move the yellow dot on any keyboard layout; the read-out shows the physical code and the key's name. Space, a pad's A, the right mouse button or the on-screen Jump button jump; ArrowDown or S held repeats \"Down\" after 0.3 s every 0.1 s." }
            p { "Touch it: taps, swipes (a swipe to the right is also bound to an action) and pinches are recognised, and the on-screen stick and button appear once the last device used is touch. The game's keys (arrows, Space) are CLAIMED: they do not scroll the page while the canvas has the focus. A gamepad shows once a button on it is pressed after the start (see the Gamepad page for the live state and rumble)." }
        }
        PageCanvas { host: host.clone(), font, label: "The input demo: click to begin, then use the keyboard, mouse, touch or a gamepad" }
        p { id: "input-state", class: "mt-2 {READOUT}", "{line}; keys kept from the page {stats.keys_kept_from_page}, input events {stats.input_events}" }
    }
}
