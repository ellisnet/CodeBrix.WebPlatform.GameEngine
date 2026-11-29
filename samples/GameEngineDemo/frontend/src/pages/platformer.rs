//! The Maps page: the platformer level - a Tiled map loaded by the asset loader behind a loading screen.

use std::cell::RefCell;
use std::rc::Rc;

use codebrix_gameengine::assets::{AssetKind, AssetLoader, LoadProgress};
use codebrix_gameengine::browser::{asset_fetch, load_assets, GameHost};
use codebrix_gameengine::math::Size;
use dioxus::prelude::*;

use crate::demo::{use_demo, use_font, use_ticker, Demo};
use crate::files;
use crate::games::platformer::{self, files as map_files, Platformer};
use crate::ui::{PageCanvas, PageHead, READOUT};
use crate::web;

/// Loads the level through the engine's asset loader (the fetches are the generated client's; at most the loader's
/// number at once), showing its progress in the game's loading screen, then imports the map. `slow_ms`: a pause
/// before each file (so a person - or the self-test - sees the loading screen move).
pub async fn load_level(demo: &Demo, host: &GameHost, slow_ms: f64) -> Result<LoadProgress, String> {
    let loader = Rc::new(RefCell::new(AssetLoader::new()));
    for (key, kind) in [(map_files::TMX, AssetKind::TiledMap), (map_files::TSX, AssetKind::TiledMap), (map_files::PNG, AssetKind::Image), (files::names::ROBOTO_TTF, AssetKind::Font)] {
        loader.borrow_mut().enqueue(key, kind).map_err(|e| e.to_string())?;
    }
    loader.borrow_mut().set_max_in_flight(2);
    let fetch = asset_fetch(move |request| async move {
        if slow_ms > 0.0 {
            web::sleep_ms(slow_ms).await;
        }
        files::bytes(&request.key).await
    });
    let h = host.clone();
    let done = load_assets(loader.clone(), fetch, move |p| {
        h.with_game(|g: &mut Platformer, _| {
            g.progress = p.fraction;
            g.loaded_files = (p.done, p.total);
        });
    })
    .await;
    if done.failed > 0 {
        return Err(format!("{} of {} files failed", done.failed, done.total));
    }
    let take = |k: &str| loader.borrow_mut().take_bytes(k).ok_or_else(|| format!("{k} is missing"));
    let (tmx, tsx, png, font) = (take(map_files::TMX)?, take(map_files::TSX)?, take(map_files::PNG)?, take(files::names::ROBOTO_TTF)?);
    let _ = demo;
    host.fonts().add_font("ui", font).map_err(|e| e.to_string())?;
    let texture = host.load_image("meadow-tiles", &png, None).map_err(|e| e.to_string())?;
    let size = codebrix_gameengine::browser::codebrix_webgpu::decode_image(&png).map(|i| Size::new(i.width as i32, i.height as i32)).map_err(|e| e.to_string())?;
    host.with_game(|g: &mut Platformer, e| g.import(e, &tmx, &tsx, texture, size)).ok_or("the host is busy")?.map_err(|e| e.to_string())?;
    Ok(done)
}

/// The page.
#[component]
pub fn PlatformerPage() -> Element {
    let demo = use_demo();
    let host = crate::demo::use_page_host(platformer::configuration, Platformer::default);
    let font = use_font(&host);
    {
        let (demo, host) = (demo.clone(), host.clone());
        use_future(move || {
            let (demo, host) = (demo.clone(), host.clone());
            async move {
                if let Err(e) = load_level(&demo, &host, 250.0).await {
                    host.with_game(|g: &mut Platformer, _| g.error = Some(e));
                }
            }
        });
    }
    let _ = use_ticker(250.0);
    let line = host.with_game(|g: &mut Platformer, _| format!("loaded {:?}, layers {:?}, spawn {:?}, goal {:?}, coins {} of {}, won {}", g.loaded_files, g.import.as_ref().map(|i| i.layer_names.clone()), g.spawn, g.goal, g.coins, g.coins_total, g.won)).unwrap_or_default();
    rsx! {
        PageHead { title: "Maps: the platformer level",
            p { "A small sample game on a TILED MAP of the sample's own (Maps/meadow.tmx, an external tile set meadow.tsx and its picture). The engine's ASSET LOADER fetches the files (two at a time, slowed down on purpose so the LOADING SCREEN is seen) and reports its progress; then the map is IMPORTED into a scene: one layer per tile layer, collisions from the tiles' \"collision\" properties, and the object layer handed back as data - the player's spawn point and the goal." }
            p { "Click to begin; arrows or A / D run, Space jumps. Collect the coins and reach the sign at the far right." }
        }
        PageCanvas { host: host.clone(), font, label: "The platformer level: click, then run and jump" }
        p { id: "platformer-state", class: "mt-2 {READOUT}", "{line}" }
    }
}
