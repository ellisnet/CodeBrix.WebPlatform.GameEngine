//! The one layout: the navigation and the page.

use dioxus::prelude::*;

use crate::routes::Route;

/// The navigation entries: route and label.
fn entries() -> Vec<(Route, &'static str)> {
    vec![(Route::Start {}, "Start"), (Route::LoopTime {}, "Loop"), (Route::DrawingPage {}, "Drawing"), (Route::InputPage {}, "Input"), (Route::GamepadPage {}, "Gamepad"), (Route::AudioPage {}, "Sound"), (Route::ScenesPage {}, "Scenes"), (Route::EffectsPage {}, "Effects"), (Route::PlatformerPage {}, "Maps (game: platformer)"), (Route::PixelFramesPage {}, "Mode B"), (Route::PageServicesPage {}, "Page"), (Route::SaveRestorePage {}, "Save"), (Route::SliderPage {}, "Game: slider"), (Route::CoordinatesPage {}, "Game: coordinates"), (Route::ParticlePage {}, "Game: particles"), (Route::SelfTest {}, "Self-test")]
}

/// The layout around every page.
#[component]
pub fn SiteLayout() -> Element {
    rsx! {
        div { class: "min-h-dvh",
            header { class: "border-b border-slate-200 bg-slate-50",
                nav { class: "mx-auto flex max-w-6xl flex-wrap gap-x-4 gap-y-1 px-4 py-3 text-sm",
                    span { class: "font-semibold text-indigo-700", "GameEngineDemo" }
                    for (route, label) in entries() {
                        Link { to: route, class: "text-slate-700 hover:text-indigo-700", active_class: "font-semibold text-indigo-700", "{label}" }
                    }
                }
            }
            main { class: "mx-auto max-w-6xl px-4 py-6", Outlet::<Route> {} }
        }
    }
}
