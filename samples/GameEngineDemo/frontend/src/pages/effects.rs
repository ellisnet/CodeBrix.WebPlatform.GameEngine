//! The Effects page (particles, light and darkness, display effects, a splash, a health bar, timers) and the
//! particle test (a sample game).

use dioxus::prelude::*;

use crate::demo::{use_demo, use_font, use_page_host, use_ticker};
use crate::games::effects::{EffectsGame, EFFECTS};
use crate::games::first_run::SHEET;
use crate::games::particle_test::{self, ParticleTest};
use crate::games::scenes;
use crate::ui::{PageCanvas, PageHead, Row, BUTTON, BUTTON_QUIET, READOUT};

/// The page.
#[component]
pub fn EffectsPage() -> Element {
    let demo = use_demo();
    let host = {
        let demo = demo.clone();
        use_hook(move || codebrix_gameengine::browser::GameHost::with_game_factory(scenes::configuration(), demo.host_options(), EffectsGame::build))
    };
    let font = use_font(&host);
    {
        let (demo, host) = (demo.clone(), host.clone());
        use_future(move || {
            let (demo, host) = (demo.clone(), host.clone());
            async move {
                let _ = demo.add_sheet(&host, SHEET).await;
            }
        });
    }
    let _ = use_ticker(250.0);
    let (d, s) = (host.clone(), host.clone());
    let line = host.with_game(|g: &mut EffectsGame, e| format!("particles {}, burst {}, darkness {}, health {:?}, timer ticks {} (once {}), effect {:?}, splash events {:?}", g.surface.and_then(|s| e.managers.particles.surface(s)).map(|s| s.particles().len()).unwrap_or(0), g.burst, g.darkness.is_some(), g.bar.and_then(|b| e.managers.components.health_bar(b)).map(|b| b.value()), g.ticks, g.once_ticks, g.effect.and_then(|x| e.managers.effects.status(x)), g.component_events)).unwrap_or_default();
    rsx! {
        PageHead { title: "Particles, light and effects",
            p { "The scene of the Scenes page with a PARTICLE fountain on its ground layer (click for a burst), a TORCH that follows the mouse and DARKNESS over the view that the torch reveals (the button or key L), the DISPLAY EFFECTS on the view, a SPLASH overlay (Kenney's ship), a HEALTH BAR over the runner, and TIMERS: one every 0.25 s takes 5 health away (it refills at the bottom), one ticks once, after a second." }
            p { "Click the canvas first (it starts the game). The runner still runs and jumps (arrows, Space)." }
        }
        PageCanvas { host: host.clone(), font, label: "The effects demo: click, move the mouse, press L" }
        Row {
            button { class: BUTTON, onclick: move |_| { d.with_game(|g: &mut EffectsGame, e| g.toggle_darkness(e)); }, "Darkness" }
            button { class: BUTTON, onclick: move |_| { s.with_game(|g: &mut EffectsGame, e| g.show_splash(e)); }, "Splash" }
            for name in EFFECTS {
                EffectButton { host: host.clone(), name }
            }
        }
        p { id: "effects-state", class: "mt-2 {READOUT}", "{line}" }
    }
}

/// A button that runs one display effect.
#[component]
fn EffectButton(host: codebrix_gameengine::browser::GameHost, name: &'static str) -> Element {
    rsx! { button { class: BUTTON_QUIET, onclick: move |_| { host.with_game(|g: &mut EffectsGame, e| g.run_effect(e, name)); }, "{name}" } }
}

/// The particle test page.
#[component]
pub fn ParticlePage() -> Element {
    let host = use_page_host(particle_test::configuration, ParticleTest::default);
    let font = use_font(&host);
    let _ = use_ticker(250.0);
    let line = host.with_game(|g: &mut ParticleTest, e| format!("particles {}, rate {}, fireworks {}", g.surface.and_then(|s| e.managers.particles.surface(s)).map(|s| s.particles().len()).unwrap_or(0), g.rate, g.fireworks)).unwrap_or_default();
    rsx! {
        PageHead { title: "Particle test",
            p { "A small sample game: three fountains on a particle surface the game draws itself (the middle one additive), fireworks where you click, Up / Down for the rate, Space clears everything (click the canvas first so it has the keyboard)." }
        }
        PageCanvas { host: host.clone(), font, label: "The particle test: click for fireworks" }
        p { id: "particles-state", class: "mt-2 {READOUT}", "{line}" }
    }
}
