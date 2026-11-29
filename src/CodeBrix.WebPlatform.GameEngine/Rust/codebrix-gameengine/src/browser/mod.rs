//! THE BROWSER MODULE (wasm32 only): the engine in a page. Every decision it makes that needs no
//! browser is in [`crate::browser_support`] and tested on the host; this module carries those
//! decisions out with web-sys, the canvas crate (`codebrix-webgpu`), the graphics crate
//! (`codebrix-webgpu-graphics`) and the audio crate (`codebrix-audio`).
//!
//! - [`GameCanvas`] - the one Dioxus component: the canvas host's `WebGpuCanvas` with the
//!   engine's layer ([`EngineLayer`]), inside a WebGPU boundary (the "WebGPU is not available"
//!   message where there is none); the game may add layers of its own under or over it.
//! - [`GameHost`] - the engine, the game and the page services of one canvas, shared: it drives
//!   the engine from animation frames (fixed step, hidden-tab cut and pause when hidden are the
//!   engine's), feeds it the canvas's input (keys by physical code, mouse / pen / touch pointers
//!   by id, the wheel, page visibility and focus, relative mouse under pointer lock) and carries
//!   out its platform requests - THE START ACTION starts the page's audio engine inside the same
//!   DOM event handler and begins the gamepad reads; fullscreen, pointer lock, cursor hiding,
//!   the screen wake lock, external links, key claiming.
//! - [`GameRenderer`] - the renderer contract of [`crate::draw`] over the graphics crate's
//!   `SpriteBatch`: textures from the engine's registry, render targets, the glyph atlas,
//!   letterboxed presentation with linear or nearest filtering, one render pass where it can.
//! - [`GameFonts`] - the engine's text seam over the canvas crate's text facility (fonts from
//!   bytes only, `.notdef` for missing glyphs, reported once).
//! - [`BrowserGamepads`] - `navigator.getGamepads()` once per frame (up to four pads, the
//!   standard mapping), rumble through the released `GamepadHapticActuator` declarations.
//! - [`AudioBridge`] - the engine's sound seam over the page's ONE `AudioEngine`, and the stream
//!   helper ([`run_stream_requests`], [`StreamSource`]) that answers a stream's requests with the
//!   game's own two closures (the engine never fetches).
//! - [`load_assets`] and [`BrowserImageDecoder`] - asynchronous loading with progress from the
//!   game's fetch closure, PNG / JPEG into the engine's textures.
//! - [`PageServices`], [`ConsoleLogSink`] - the page: fullscreen, pointer lock, cursor, wake lock,
//!   visibility, focus, links; the engine's log on the console.
//!
//! A frontend:
//!
//! ```no_run
//! use codebrix_gameengine::browser::{GameCanvas, GameHost};
//! use codebrix_gameengine::{EngineConfiguration, Game};
//! use dioxus::prelude::*;
//!
//! struct MyGame;
//! impl Game for MyGame {}
//!
//! #[component]
//! fn Play() -> Element {
//!     let host = use_hook(|| GameHost::new(EngineConfiguration::default(), MyGame));
//!     rsx! { GameCanvas { host, canvas_class: "game-canvas" } }
//! }
//! ```

mod adopted;
mod assets;
mod audio;
mod gamepads;
mod host;
mod page;
mod renderer;
mod text;

pub use adopted::adopt_render_target;
pub use assets::{asset_fetch, load_assets, AssetFetch, BrowserImageDecoder};
pub use audio::{run_stream_requests, AudioBridge, DownloadStarter, LocalFuture, NextChunk, RangeReader, StreamDownload, StreamSource};
pub use gamepads::BrowserGamepads;
pub use host::{AnyGame, EngineLayer, GameCanvas, GameCanvasProps, GameHost, GameHostOptions, HostAudio, HostStats};
pub use page::{use_console_log, ConsoleLogSink, PageServices, PageSignal};
pub use renderer::{affine, GameRenderer, RenderStats, RENDER_TARGET_FORMAT};
pub use text::{GameFonts, GLYPH_ATLAS_TEXTURE};

/// The audio crate (the page's `AudioEngine`, its options, streams), re-exported - with the canvas
/// and graphics crates below - so that a frontend that names only `codebrix-gameengine` reaches
/// their types: the same crates, not copies.
pub use codebrix_audio;
/// The canvas crate (WebGPU context, canvas host, clock, decoders, text facility).
pub use codebrix_webgpu;
/// The graphics crate (sprite batch, textures, 3D layers a game may add under or over).
pub use codebrix_webgpu_graphics;
