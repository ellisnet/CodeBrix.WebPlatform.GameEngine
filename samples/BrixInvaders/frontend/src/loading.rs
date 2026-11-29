//! Loading the game's files BY THE GAME'S ASSET MANIFEST (`brixinvaders_game::assets::manifest`), through the
//! generated client of the backend's file source, into the page's game host:
//!
//! 1. the source's list gives every file's size (the loading screen's byte count, and each music stream's size);
//! 2. the engine's asset loader downloads the atlases (PNG + XML), the loose pictures, the fonts and the sound
//!    effects, a few at a time, reporting progress after each;
//! 3. then each is handed over: the fonts to the text facility under their manifest keys (the keys the painters write
//!    with), each atlas's PNG decoded and its XML read with `TextureAtlas::from_bytes` into
//!    `BrixInvadersGame::add_atlas`, the pictures into `add_picture`, the sounds into the page's audio engine under
//!    their manifest keys (the names the game's sound table plays);
//! 4. the ten music tracks are NOT downloaded: each is registered as a STREAM under its manifest key, answered by
//!    ranges and downloads-from-an-offset of its file (`files::music_source`), so the audio engine fetches only what
//!    it is about to play (each track is about ten megabytes).
//!
//! Progress goes to the loading screen through [`LoadStage`].

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use brixinvaders_game::assets::manifest;
use codebrix_gameengine::assets::{AssetKind, AssetLoader};
use codebrix_gameengine::browser::codebrix_webgpu::decode_png;
use codebrix_gameengine::browser::{asset_fetch, load_assets, GameHost};
use codebrix_gameengine::tilesheet::atlas::TextureAtlas;

use crate::files;

/// Where the loading stands (what the loading screen shows).
#[derive(Clone, Debug, PartialEq)]
pub enum LoadStage {
    /// Asking the backend for the list of the game's files.
    Listing,
    /// Downloading: files done of all, bytes received of all.
    Downloading {
        /// Files finished.
        done: usize,
        /// Files in all.
        total: usize,
        /// Bytes received.
        bytes: u64,
        /// Bytes in all (from the source's list).
        expected: u64,
    },
    /// Handing the files to the game: steps done of all.
    Preparing {
        /// Steps finished.
        done: usize,
        /// Steps in all.
        total: usize,
        /// What is being prepared.
        what: String,
    },
    /// Everything is in: the canvas shows the game.
    Ready,
    /// Something could not be loaded (the message says what).
    Failed(String),
}

/// What was loaded (the self-test's check).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LoadSummary {
    /// Pictures registered from the atlases.
    pub atlas_pictures: usize,
    /// Atlases registered.
    pub atlases: usize,
    /// Loose pictures registered.
    pub pictures: usize,
    /// Fonts added.
    pub fonts: usize,
    /// Sounds loaded into the audio engine.
    pub sounds: usize,
    /// Music streams registered.
    pub streams: usize,
    /// Bytes downloaded (the music is not).
    pub bytes: u64,
    /// The sizes of the source's files, by path.
    pub sizes: HashMap<String, u64>,
}

/// Every file the asset loader downloads: (path, kind) - atlases, pictures, fonts and sounds; not the music.
fn downloads() -> Vec<(&'static str, AssetKind)> {
    let mut list = Vec::new();
    for atlas in manifest::ATLASES {
        list.push((atlas.image_path, AssetKind::SpriteAtlas));
        list.push((atlas.xml_path, AssetKind::Document));
    }
    list.extend(manifest::PICTURES.iter().map(|p| (p.path, AssetKind::Image)));
    list.extend(manifest::FONTS.iter().map(|f| (f.path, AssetKind::Font)));
    list.extend(manifest::SOUNDS.iter().map(|s| (s.path, AssetKind::Audio)));
    list
}

/// Runs `f` with the game and its engine (an error while the host is busy, which it is not before the canvas is
/// shown).
fn with_game<R>(host: &GameHost, f: impl FnOnce(&mut brixinvaders_game::BrixInvadersGame, &mut codebrix_gameengine::Engine) -> R) -> Result<R, String> {
    host.with_game(|g: &mut brixinvaders_game::BrixInvadersGame, engine| f(g, engine)).ok_or_else(|| "the game is not ready (the host is busy or the game was not made)".to_string())
}

/// Lets the page draw (the loading screen) between two pieces of work.
async fn breathe() {
    crate::web::sleep_ms(0.0).await;
}

/// Loads everything into `host`, telling `progress` where it stands.
pub async fn load_all(host: GameHost, mut progress: impl FnMut(LoadStage)) -> Result<LoadSummary, String> {
    progress(LoadStage::Listing);
    let sizes = files::sizes().await?;
    let mut summary = LoadSummary::default();

    // 2. Download (the engine's loader: a few at a time, progress after each).
    let wanted = downloads();
    let loader = Rc::new(RefCell::new(AssetLoader::new()));
    let mut expected = 0u64;
    for (path, kind) in &wanted {
        let size = sizes.get(*path).copied().ok_or_else(|| format!("{path} is not served by the backend's file source"))?;
        expected += size;
        loader.borrow_mut().enqueue_sized(path, *kind, Some(size)).map_err(|e| e.to_string())?;
    }
    let fetch = asset_fetch(|request| async move { files::bytes(&request.key).await });
    let total = wanted.len();
    let done = load_assets(loader.clone(), fetch, |p| progress(LoadStage::Downloading { done: p.done + p.failed, total, bytes: p.bytes_received, expected })).await;
    if done.failed > 0 {
        let failures: Vec<String> = loader.borrow().entries().iter().filter_map(|e| match &e.state {
            codebrix_gameengine::assets::AssetLoadState::Failed(message) => Some(format!("{} ({message})", e.key)),
            _ => None,
        }).collect();
        return Err(format!("{} of the game's files could not be downloaded: {}", done.failed, failures.join("; ")));
    }
    summary.bytes = done.bytes_received;
    let take = |path: &str| loader.borrow_mut().take_bytes(path).ok_or_else(|| format!("{path} was downloaded but its bytes are gone"));

    // 3. Hand everything over.
    let steps = manifest::FONTS.len() + manifest::ATLASES.len() + manifest::PICTURES.len() + manifest::SOUNDS.len() + manifest::MUSIC.len();
    let mut step = 0usize;
    let mut tell = |what: String, step: &mut usize| {
        progress(LoadStage::Preparing { done: *step, total: steps, what });
        *step += 1;
    };

    for font in manifest::FONTS {
        tell(format!("font {}", font.path), &mut step);
        host.fonts().add_font(font.key, take(font.path)?).map_err(|e| format!("{}: {e}", font.path))?;
        summary.fonts += 1;
    }

    for atlas in manifest::ATLASES {
        tell(format!("atlas {}", atlas.image_path), &mut step);
        breathe().await;
        let image = decode_png(&take(atlas.image_path)?).map_err(|e| format!("{}: {e}", atlas.image_path))?;
        if (image.width, image.height) != (atlas.width, atlas.height) {
            return Err(format!("{} is {} x {}, the manifest says {} x {}", atlas.image_path, image.width, image.height, atlas.width, atlas.height));
        }
        let xml = TextureAtlas::from_bytes(&take(atlas.xml_path)?).map_err(|e| format!("{}: {e}", atlas.xml_path))?;
        let count = with_game(&host, |game, engine| game.add_atlas(engine, atlas.key, &xml, image.width, image.height, image.rgba))?.map_err(|e| format!("{}: {e}", atlas.key))?;
        summary.atlases += 1;
        summary.atlas_pictures += count;
    }

    for picture in manifest::PICTURES {
        tell(format!("picture {}", picture.path), &mut step);
        breathe().await;
        let image = decode_png(&take(picture.path)?).map_err(|e| format!("{}: {e}", picture.path))?;
        with_game(&host, |game, engine| game.add_picture(engine, picture.key, image.width, image.height, image.rgba))?.map_err(|e| format!("{}: {e}", picture.key))?;
        summary.pictures += 1;
    }

    let audio = host.audio().map(|bridge| bridge.engine());
    for sound in manifest::SOUNDS {
        tell(format!("sound {}", sound.path), &mut step);
        let bytes = take(sound.path)?;
        if let Some(audio) = audio.as_ref() {
            audio.load_sound(sound.key, &bytes, Default::default()).await.map_err(|e| format!("{}: {e}", sound.path))?;
            summary.sounds += 1;
        }
    }

    // 4. The music: streams, never downloaded up front.
    if let Some(bridge) = host.audio() {
        for track in manifest::MUSIC {
            tell(format!("music stream {}", track.path), &mut step);
            let size = sizes.get(track.path).copied().ok_or_else(|| format!("{} is not served by the backend's file source", track.path))?;
            bridge.register_stream(track.key, files::music_source(track.path, size));
            summary.streams += 1;
        }
    }
    summary.sizes = sizes;
    progress(LoadStage::Ready);
    Ok(summary)
}
