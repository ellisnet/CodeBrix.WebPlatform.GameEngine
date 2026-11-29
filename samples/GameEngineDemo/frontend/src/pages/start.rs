//! The Start page: the first run - the smallest whole game, with its own Continue splash (the start action), a ship
//! from a texture atlas, text, a sound on a key and streamed music.

use codebrix_gameengine::browser::{GameCanvas, GameHost};
use dioxus::prelude::*;

use crate::demo::{use_demo, use_page_host, use_ticker, Demo};
use crate::files::names;
use crate::games::first_run::{self, FirstRun};
use crate::ui::{PageHead, GAME_BOX, GAME_CANVAS, READOUT, UNAVAILABLE};

/// Loads what the first run needs into its host, then lets it show its Continue button.
pub async fn load_first_run(demo: Demo, host: GameHost) -> Result<String, String> {
    demo.add_font(&host).await?;
    let frames = demo.add_sheet(&host, first_run::SHEET).await?;
    demo.add_sound(&host, first_run::ZAP, names::ZAP_OGG).await?;
    demo.add_music(&host, first_run::MUSIC_STREAM, names::MUSIC_A_OGG).await?;
    host.with_game(|g: &mut FirstRun, _| g.ready = true).ok_or("the game host is busy")?;
    Ok(format!("loaded: the font, the sheet ({frames} frames), the sound, the music stream"))
}

/// The page.
#[component]
pub fn Start() -> Element {
    let demo = use_demo();
    let host = use_page_host(first_run::configuration, FirstRun::new);
    let mut loaded = use_signal(|| "loading...".to_string());
    {
        let (demo, host) = (demo.clone(), host.clone());
        use_future(move || {
            let (demo, host) = (demo.clone(), host.clone());
            async move {
                let text = match load_first_run(demo, host).await {
                    Ok(t) => t,
                    Err(e) => format!("Error: {e}"),
                };
                loaded.set(text);
            }
        });
    }
    let _ = use_ticker(250.0);
    let stats = host.stats();
    let game = host.with_game(|g: &mut FirstRun, e| (g.ship_x, g.sounds_played, e.managers.music.is_playing(), e.time())).unwrap_or_default();
    rsx! {
        PageHead { title: "Start: the first run",
            p { "The smallest whole game on the engine. It opens on its own \"Continue\" splash: the click (or tap) on the button is the START ACTION, which starts the sound and the gamepads in the same moment. Then a ship from Kenney's texture atlas flies over the playfield (arrows, A / D or a pad's left stick steer it), Space (or a pad's A) plays a sound, and music streams from the backend." }
        }
        GameCanvas { host: host.clone(), class: GAME_BOX, canvas_class: GAME_CANVAS, label: "The first-run game: click Continue to begin", unavailable_class: UNAVAILABLE }
        p { id: "start-loaded", class: "mt-3 {READOUT}", "{loaded}" }
        p { id: "start-stats", class: READOUT,
            "frames {stats.frames}, started by {stats.started_by:?}, audio started in the event: {stats.audio_started_in_event}, input events {stats.input_events}, last frame: {stats.last_render.passes} passes, {stats.last_render.batches} batches, {stats.last_render.items} items"
        }
        p { id: "start-game", class: READOUT, "ship x {game.0:.1}, sounds played {game.1}, music playing {game.2}, engine time {game.3:.2} s" }
    }
}
