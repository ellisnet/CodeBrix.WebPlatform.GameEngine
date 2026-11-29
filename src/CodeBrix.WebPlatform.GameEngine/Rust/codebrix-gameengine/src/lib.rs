//! # codebrix-gameengine
//!
//! A 2D / 2.5D game engine for the Rust-to-WebAssembly frontend of a CodeBrix.WebPlatform
//! application, with built-in game controller support. It is "similarly capable" to the .NET
//! CodeBrix.Platform.GameEngine and uses the same concept names, in Rust casing, so that one team
//! can design for both engines at once and share design, data tables and assets.
//!
//! TWO PARTS, as the audio crate has them.
//!
//! - `browser` (compiled for `wasm32` only): the game canvas component, the engine layer, the
//!   renderer over the graphics crate's sprite batch, gamepad polling, fullscreen, pointer lock,
//!   cursor hiding, wake lock, page visibility, external links and the bridge to the audio engine.
//! - Everything else is browser-free plain Rust, tested on the host. A game's rules crate that
//!   uses only these modules depends on nothing from the browser.
//!
//! The browser-free modules:
//!
//! - Shared primitives: [`math`] (vectors, rectangles, colours, 2D transforms), [`handle`]
//!   (generational handles), [`ids`] (every typed id), [`error`], [`logging`], [`json`] (a small
//!   JSON reader and writer), [`xml`] (the element tree every XML reader consumes), [`config`]
//!   ([`EngineConfiguration`]) and [`time`] (frame time and the fixed-step clock).
//! - The engine: [`engine`] ([`Engine`], the [`Game`] trait, the start action, the pause system,
//!   platform requests) and [`presentation`] (render resolution and letterboxing).
//! - Input: [`input`] - keyboard by physical key, mouse, touch with gestures, gamepads with the
//!   standard mapping and rumble, on-screen controls, and input actions with binding profiles.
//! - Drawing: [`draw`] - draw lists with hit regions, the image library, textures, and the text
//!   seam over the canvas crate's text facility.
//! - The world: [`scene`], [`view`], [`tilesheet`], [`sprite`], [`animation`], [`movement`],
//!   [`collision`].
//! - The rest: [`particles`], [`lighting`], [`effects`], [`components`], [`audio`], [`music`],
//!   [`timers`], [`value_bag`], [`plugins`], [`assets`], [`tiled`], [`pixel_frame`].
//!
//! The engine never fetches and never stores: assets are bytes the game hands over, and every
//! piece of state is readable and settable through the public API, so a developer can build a
//! save of their own.
//!
//! # How a game uses the engine
//!
//! ```
//! use codebrix_gameengine::draw::{DrawList, TextOptions};
//! use codebrix_gameengine::ids::FontKey;
//! use codebrix_gameengine::input::actions::{InputActionMap, InputBinding, InputBindingProfile};
//! use codebrix_gameengine::input::keyboard::KeyCode;
//! use codebrix_gameengine::input::{InputEvent, PointerKind};
//! use codebrix_gameengine::math::{Color, Rectangle, Size, Vector2};
//! use codebrix_gameengine::presentation::RenderResolution;
//! use codebrix_gameengine::scene::CoordinateSystemType;
//! use codebrix_gameengine::view::FollowTarget;
//! use codebrix_gameengine::{Engine, EngineConfiguration, FixedUpdateStep, FrameTime, Game};
//!
//! struct MyGame { map: InputActionMap, hud: DrawList, player: Option<codebrix_gameengine::ids::SpriteId> }
//!
//! impl Game for MyGame {
//!     fn on_fixed_update(&mut self, engine: &mut Engine, step: FixedUpdateStep) {
//!         self.map.update(&mut engine.input, step.delta_seconds); // FIRST in every step
//!         let run = self.map.get_axis("Left", "Right", None, false);
//!         if let Some(p) = self.player.and_then(|id| engine.managers.sprites.get_mut(id)) {
//!             p.movement.set_velocity(Vector2::new(run * 4.0, 0.0)); // grid cells per second
//!         }
//!     }
//!     fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
//!         self.hud.clear();
//!         self.hud.text("SCORE 0", 60.0, 12.0, &FontKey::new("ui"), 12.0, Color::WHITE, TextOptions::default());
//!         if engine.is_waiting_for_start() {
//!             self.hud.hit_region(160.0, 90.0, 120.0, 40.0, "continue"); // the game's own button
//!         }
//!         let snapshot = self.hud.publish();
//!         engine.submit(10, snapshot); // over the world (z 0)
//!     }
//! }
//!
//! let mut config = EngineConfiguration::default();
//! config.render_resolution = RenderResolution::Fixed { width: 320, height: 180 };
//! config.start_gate.hit_region = Some("continue".to_string());
//! let mut engine = Engine::new(config);
//! engine.set_canvas_size(640.0, 360.0, 1.0); // the browser module, on every resize
//!
//! // Assets are BYTES the game hands over: here, pixels for a 2 x 1 tile sheet of 16 px tiles.
//! let m = &mut engine.managers;
//! let texture = m.textures.register_rgba("tiles", 32, 16, vec![255; 32 * 16 * 4]).unwrap();
//! let sheet = m.tilesheets.add("tiles", texture, Size::new(32, 16));
//! m.tilesheets.get_mut(sheet).unwrap().default_region_mut().tile_size = Size::new(16, 16);
//! let (floor, hero) = { let s = m.tilesheets.get(sheet).unwrap(); (s.frame(0, 0), s.frame(1, 0)) };
//! let scene = m.scenes.create_scene(); // the first scene is the active one
//! let layer = m.scenes.scene_mut(scene).unwrap().add_layer(40, 12, 16.0, 16.0, 0, 1.0, CoordinateSystemType::Orthogonal);
//! for c in 0..40 {
//!     m.scenes.layer_mut(layer).unwrap().tile_mut(c, 11).unwrap().frame = Some(floor);
//! }
//! let player = m.sprites.create_sprite(layer, hero, Some("player"), None).unwrap();
//! m.sprites.get_mut(player).unwrap().set_position(Vector2::new(3.0, 10.0)).unwrap();
//! let view = m.views.first_view().unwrap(); // one full view to begin with
//! m.views.view_mut(view).unwrap().camera_mut().follow_centered(FollowTarget::Sprite(player), None, false);
//!
//! let profile = InputBindingProfile::new("Classic")
//!     .bind("Left", [InputBinding::key(KeyCode::ArrowLeft)])
//!     .bind("Right", [InputBinding::key(KeyCode::ArrowRight)]);
//! let mut game = MyGame { map: InputActionMap::new(profile), hud: DrawList::new(), player: Some(player) };
//!
//! // The browser module's loop: frames, events, requests, drawing.
//! engine.run_frame(&mut game, FrameTime::new(1, 0.0, 0.0)); // waiting for the start action
//! let outcome = engine.handle_input(InputEvent::pointer_down(1, PointerKind::Mouse, 320.0, 180.0));
//! assert!(outcome.started.is_some()); // the click on "continue": start the audio NOW
//! let _requests = engine.take_platform_requests(); // StartAudio, StartGamepads, ...
//! for n in 2..30 {
//!     if n == 4 {
//!         // (a key held when the action map first looks does not count until released)
//!         engine.handle_input(InputEvent::key_down(KeyCode::ArrowRight));
//!     }
//!     engine.run_frame(&mut game, FrameTime::new(n, n as f64 / 60.0, 1.0 / 60.0));
//! }
//! for list in engine.frame_output().in_draw_order() {
//!     let _ = list.snapshot.commands(); // the renderer draws these (see the draw module)
//! }
//! assert!(engine.managers.sprites.get(player).unwrap().position().x > 3.0);
//! # let _ = Rectangle::new(0, 0, 1, 1);
//! ```

#![warn(missing_docs)]
#![forbid(unsafe_code)]

pub mod math;
pub mod handle;
pub mod ids;
pub mod error;
pub mod logging;
pub mod json;
pub mod xml;
pub mod config;
pub mod time;
pub mod presentation;
pub mod engine;
pub mod input;
pub mod draw;

pub mod scene;
pub mod view;

pub mod tilesheet;
pub mod sprite;
pub mod animation;
pub mod movement;
pub mod collision;

pub mod particles;
pub mod lighting;
pub mod effects;
pub mod components;
pub mod audio;
pub mod music;
pub mod timers;
pub mod value_bag;
pub mod plugins;
pub mod assets;
pub mod tiled;
pub mod pixel_frame;

pub mod browser_support;

#[cfg(target_arch = "wasm32")]
pub mod browser;

// The end-to-end tests use the crate by its public name only, as a game would.
#[cfg(test)]
extern crate self as codebrix_gameengine;
#[cfg(test)]
mod end_to_end_tests;

pub use config::EngineConfiguration;
pub use engine::{Engine, Game};
pub use error::EngineError;
pub use math::{Color, Point, Rectangle, RectangleF, Size, SizeF, Transform2D, Vector2};
pub use time::{FixedUpdateStep, FrameTime};
