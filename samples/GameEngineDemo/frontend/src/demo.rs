//! What the pages share: the page's ONE audio engine (made at start-up, started by the first page's start action),
//! the demo's files once fetched, and the loading of a game host's assets - the font, Kenney's sheet with its atlas,
//! the sounds and the music streams - through the generated client of the backend's file source.
//!
//! Each page makes its own game host over the shared audio engine (`HostAudio::Use`): the engine of the page, its
//! game, its canvas. The sounds a page's host started are stopped when the page is left (`use_page_host`).

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use codebrix_gameengine::browser::codebrix_audio::browser::{AudioEngine, EngineOptions};
use codebrix_gameengine::browser::{ConsoleLogSink, GameHost, GameHostOptions, HostAudio};
use codebrix_gameengine::logging::{LogLevel, LogSink};
use codebrix_gameengine::draw::ImageRegion;
use codebrix_gameengine::music::MusicTransitionQuantize;
use codebrix_gameengine::tilesheet::atlas::TextureAtlas;
use codebrix_gameengine::{EngineConfiguration, Game};
use dioxus::prelude::*;

use crate::files::{self, names};

/// The shared state of the application.
#[derive(Clone)]
pub struct Demo {
    /// The page's one audio engine (None when the browser has no audio).
    pub audio: Option<AudioEngine>,
    /// Files fetched once, by name.
    cache: Rc<RefCell<HashMap<String, Rc<Vec<u8>>>>>,
    /// Sounds the audio engine holds already.
    loaded_sounds: Rc<RefCell<HashSet<String>>>,
    /// File sizes from the source's list.
    sizes: Rc<RefCell<HashMap<String, u64>>>,
}

impl Demo {
    /// The application's shared state (the audio engine made here; it starts at a game's start action).
    pub fn new() -> Demo {
        let options = EngineOptions { start_on_first_action: false, ..EngineOptions::default() };
        let audio = match AudioEngine::new(options) {
            Ok(a) => Some(a),
            Err(e) => {
                crate::web::console_log(&format!("no audio: {e}"));
                None
            }
        };
        Demo { audio, cache: Rc::default(), loaded_sounds: Rc::default(), sizes: Rc::default() }
    }

    /// The options of a page's game host: the shared audio engine (or none).
    pub fn host_options(&self) -> GameHostOptions {
        // The engine's log goes to the console through the application's own sink (`install_log`), which also keeps
        // the lines for the self-test: the host must not replace it with its plain console sink.
        GameHostOptions { audio: self.audio.clone().map(HostAudio::Use).unwrap_or(HostAudio::Off), console_log: false, ..GameHostOptions::default() }
    }

    /// A file's bytes, fetched once.
    pub async fn file(&self, name: &str) -> Result<Rc<Vec<u8>>, String> {
        if let Some(b) = self.cache.borrow().get(name) {
            return Ok(b.clone());
        }
        let bytes = Rc::new(files::bytes(name).await?);
        self.cache.borrow_mut().insert(name.to_string(), bytes.clone());
        Ok(bytes)
    }

    /// A file's size, from the source's list (asked once).
    pub async fn size(&self, name: &str) -> Result<u64, String> {
        if self.sizes.borrow().is_empty() {
            let list = files::list().await?;
            let mut sizes = self.sizes.borrow_mut();
            for f in list {
                sizes.insert(f.name, f.length);
            }
        }
        self.sizes.borrow().get(name).copied().ok_or_else(|| format!("{name} is not in the file source"))
    }

    /// Adds the demo's font under the key "ui".
    pub async fn add_font(&self, host: &GameHost) -> Result<(), String> {
        let bytes = self.file(names::ROBOTO_TTF).await?;
        host.fonts().add_font("ui", (*bytes).clone()).map_err(|e| e.to_string())
    }

    /// Loads Kenney's sheet as a texture and its atlas into the image library under `key`.
    pub async fn add_sheet(&self, host: &GameHost, key: &str) -> Result<usize, String> {
        let png = self.file(names::SHEET_PNG).await?;
        let xml = self.file(names::SHEET_XML).await?;
        let texture = host.load_image(key, &png, None).map_err(|e| e.to_string())?;
        let atlas = TextureAtlas::from_bytes(&xml).map_err(|e| e.to_string())?;
        let regions: Vec<(String, ImageRegion)> = atlas.image_regions(texture);
        let count = regions.len();
        host.with_engine(|e| e.managers.images.add_atlas(key, regions.iter().map(|(n, r)| (n.as_str(), *r)))).ok_or("the game host is busy")?;
        Ok(count)
    }

    /// Loads a sound file into the audio engine under `key` (once) and registers it with the host's sound facade.
    pub async fn add_sound(&self, host: &GameHost, key: &str, file: &str) -> Result<(), String> {
        let Some(audio) = self.audio.clone() else { return Err("no audio".to_string()) };
        if !self.loaded_sounds.borrow().contains(key) {
            let bytes = self.file(file).await?;
            audio.load_sound(key, &bytes, Default::default()).await.map_err(|e| format!("{file}: {e}"))?;
            self.loaded_sounds.borrow_mut().insert(key.to_string());
        }
        host.with_engine(|e| e.managers.audio.register_sound(key, key)).ok_or("the game host is busy")?;
        Ok(())
    }

    /// Registers a music file of the file source as a stream of the host's sound bridge (the music director plays
    /// it by `stream`).
    pub async fn add_music(&self, host: &GameHost, stream: &str, file: &'static str) -> Result<(), String> {
        let size = self.size(file).await?;
        let bridge = host.audio().ok_or("no audio")?;
        bridge.register_stream(stream, files::music_source(file, size));
        Ok(())
    }
}

/// The application's shared state.
pub fn use_demo() -> Demo {
    use_context::<Demo>()
}

/// A page's game host, made once, over the shared audio engine; when the page is left its music and sounds stop.
pub fn use_page_host<G: Game + 'static>(config: impl FnOnce() -> EngineConfiguration, game: impl FnOnce() -> G) -> GameHost {
    let demo = use_demo();
    let host = use_hook(|| GameHost::with_options(config(), game(), demo.host_options()));
    let leaving = host.clone();
    use_drop(move || {
        leaving.with_engine(|e| {
            e.managers.music.stop(0.2, MusicTransitionQuantize::Immediate);
            e.managers.audio.stop_all_sfx();
        });
    });
    host
}

/// Re-renders the calling component about every `ms` milliseconds (for read-outs of a running game).
pub fn use_ticker(ms: f64) -> u64 {
    let mut tick = use_signal(|| 0u64);
    use_future(move || async move {
        loop {
            crate::web::sleep_ms(ms).await;
            tick += 1;
        }
    });
    tick()
}

thread_local! {
    static LOG: RefCell<Vec<(LogLevel, String)>> = const { RefCell::new(Vec::new()) };
}

/// The engine's log: written to the browser's console (as the engine's own console sink does) AND kept, so that the
/// self-test can check what the engine reported (a missing glyph reported once, no warning where none is due).
struct TeeSink;

impl LogSink for TeeSink {
    fn write(&mut self, level: LogLevel, message: &str) {
        ConsoleLogSink.write(level, message);
        LOG.with(|l| {
            let mut l = l.borrow_mut();
            if l.len() < 4096 {
                l.push((level, message.to_string()));
            }
        });
    }
}

/// Installs the application's log sink (once, at start-up).
pub fn install_log() {
    codebrix_gameengine::logging::with_logger(|l| l.set_sink(Box::new(TeeSink)));
}

/// The engine's log lines so far (level, message).
pub fn log_lines() -> Vec<(LogLevel, String)> {
    LOG.with(|l| l.borrow().clone())
}

/// Loads the font into a page's host (every demo game writes its read-outs in it): `None` while it loads, then
/// `Some(Ok(()))` or the error. Show the game's canvas only once it is in - text drawn before the font is there is
/// not drawn, and the engine warns about it.
pub fn use_font(host: &GameHost) -> Signal<Option<Result<(), String>>> {
    let demo = use_demo();
    let mut state = use_signal(|| None);
    let host = host.clone();
    use_future(move || {
        let (demo, host) = (demo.clone(), host.clone());
        async move {
            state.set(Some(demo.add_font(&host).await));
        }
    });
    state
}
