//! THE BROWSER PART (wasm32 only): the tabletop on the game engine.
//!
//! - [`CardsArtwork`] - the artwork store: SVG documents by catalog key, handed in by the GAME
//!   (its generated client of the backend's `cards-and-dice` file source fetches them; this crate
//!   never fetches), read by the Animation package's `DrawingSvg` and drawn ONCE each into a
//!   texture by its `OffscreenRenderer`, which the engine then draws as a sprite (a render target
//!   handed over with `codebrix_gameengine::browser::adopt_render_target`). Its
//!   [`CardsArtwork::gpu_layer`] goes among the game canvas's layers and gives it the canvas's GPU.
//! - [`CardsAndDice`] - a table attached to the engine (.NET `UseCardsAndDice`): its time is the
//!   engine's (pause-safe), the mouse and touch reach the table (a right click or a long press
//!   inspects), its sounds play through the engine's sound facade, and every frame it becomes
//!   draw-list commands of the game's list; the texture cache with its budget, drawing spread over
//!   frames, and a larger redraw for an inspected card.
//! - [`load_table_sounds`] - the five table sounds into the page's audio engine, from bytes the
//!   game's fetch returns.
//! - [`WebCardFont`] - the card composer's font (`crate::compose`) over the WebGpu package's text
//!   facility, from the font bytes the game supplies: composed cards are written in it, every
//!   letter an outline, and registered with [`CardsArtwork::add_svg`] like any artwork.
//!
//! A game, in short:
//!
//! ```ignore
//! let artwork = CardsArtwork::new(Some(catalog.clone()));            // shared with the page
//! let mut cards = CardsAndDice::attach(CardsAndDiceTable::new(Some(7)), artwork.clone(), AttachOptions::default());
//! cards.table.label_font = Some("ui".into());                       // the game's font (no system font)
//! // page: GameCanvas { host, under: vec![artwork.gpu_layer()], .. }
//! // page, async: artwork.load(&keys, |k| async move { cards_and_dice::bytes(&k).await.map_err(..) }).await
//! // game: on_frame / on_paused_frame -> cards.update(engine); on_render -> cards.draw(engine, &mut list)
//! ```

mod artwork;
mod attach;
mod card_font;

pub use artwork::{ArtworkStats, ArtworkTexture, CardsArtwork, DocumentFit};
pub use attach::{AttachOptions, AttachStats, CardsAndDice};
pub use card_font::WebCardFont;

/// The Animation package's crate (SVG documents, the offscreen renderer), re-exported so that a
/// frontend that names only this crate reaches its types: the same crate, not a copy.
pub use codebrix_webgpu_animation;

use std::future::Future;

use codebrix_gameengine::browser::codebrix_audio::browser::AudioEngine;

use crate::table::TableSound;

/// Loads the five table sounds into the page's audio engine, each under its catalog key (what
/// [`CardsAndDice::register_sounds`] registers with the engine's sound facade), with the GAME's
/// fetch (by catalog key). Sounds the audio engine holds already are not fetched again. Returns how
/// many were loaded; the first failure is the error (the rest are still tried).
pub async fn load_table_sounds<F, Fut>(audio: &AudioEngine, fetch: F) -> Result<usize, String>
where
    F: Fn(String) -> Fut,
    Fut: Future<Output = Result<Vec<u8>, String>>,
{
    let mut loaded = 0;
    let mut first_error = None;
    let held = audio.sound_names();
    for sound in TableSound::ALL {
        let key = sound.asset_key();
        if held.iter().any(|n| n == key) {
            continue;
        }
        let outcome = match fetch(key.to_string()).await {
            Ok(bytes) => audio
                .load_sound(key, &bytes, Default::default())
                .await
                .map_err(|e| e.to_string()),
            Err(e) => Err(e),
        };
        match outcome {
            Ok(_) => loaded += 1,
            Err(e) => {
                first_error.get_or_insert(format!("{key}: {e}"));
            }
        }
    }
    match first_error {
        Some(e) => Err(e),
        None => Ok(loaded),
    }
}
