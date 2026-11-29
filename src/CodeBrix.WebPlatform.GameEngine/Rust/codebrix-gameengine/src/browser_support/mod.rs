//! The browser-free half of the browser module: every decision the browser module makes that
//! needs no browser, written here so that it is tested on the host. The browser module (wasm32
//! only) carries these out with web-sys, the canvas crate, the graphics crate and the audio
//! crate.
//!
//! - [`render_plan`]: one frame's drawing (the renderer contract of [`crate::draw`]) worked out
//!   as render passes, batches and sprite-batch items - the ordering, the blends, the clips, the
//!   render targets, text placement, rounded rectangles and polygons;
//! - [`gamepads`]: what `navigator.getGamepads()` reports, as the engine's raw snapshots, and a
//!   rumble request as the browser's `dual-rumble` numbers;
//! - [`keys`]: key claiming (which presses are kept from the page);
//! - [`sounds`]: the sound-instance table of the audio bridge, volume ramps, and the audio
//!   crate's byte spans as the engine's ranges;
//! - [`links`]: which external addresses are opened;
//! - [`frames`]: the animation frame and the canvas size as the engine takes them, and the one
//!   audio tick per animation frame;
//! - [`pixel_frames`]: Mode B - a pixel-frame presenter's frames as one texture and one image;
//! - [`text_atlas`]: the raster size of text and a frame's plan built so that no glyph quad names
//!   a cell of a cleared glyph atlas;
//! - [`page`]: the page requests that need a user action (fullscreen, pointer lock) and the screen
//!   wake lock's state.

pub mod frames;
pub mod gamepads;
pub mod keys;
pub mod links;
pub mod page;
pub mod pixel_frames;
pub mod render_plan;
pub mod sounds;
pub mod text_atlas;
