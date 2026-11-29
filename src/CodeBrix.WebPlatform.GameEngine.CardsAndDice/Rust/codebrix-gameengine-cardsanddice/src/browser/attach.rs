//! [`CardsAndDice`]: a table ATTACHED to a running engine, in the shape of the .NET add-on's
//! `UseCardsAndDice`: the game owns it and calls it from its `Game` callbacks.
//!
//! - [`CardsAndDice::update`] every frame (from `on_frame` AND `on_paused_frame`): the table's time
//!   is the engine's simulated time, so a pause stops it (and cancels a drag, as the .NET add-on
//!   does on `Engine.Paused`); the mouse and touch of the frame go to the table's `pointer` through
//!   a [`crate::pointer_feed::PointerFeed`] (a right click or a long press - timed on the input
//!   clock, real time - asks for inspection; a contact the browser cancels drops nothing); the
//!   table's sound requests are played through the engine's sound facade. Then DRAIN THE TABLE'S
//!   EVENTS (`cards.table.take_events()`) in the same frame: the queue of steps holds until they
//!   are taken.
//! - [`CardsAndDice::draw`] from `on_render`: draws the artwork that is waiting (a few textures a
//!   frame), then turns `table.frame()` into draw-list commands of the game's list - artwork as
//!   rotated sprites of their render targets, rectangles, circles and labels in the GAME's font.

use std::collections::HashMap;

use codebrix_gameengine::draw::{
    CircleOptions, DrawImageFit, DrawList, ImageOptions, RectangleOptions, TextOptions,
};
use codebrix_gameengine::ids::FontKey;
use codebrix_gameengine::logging;
use codebrix_gameengine::Engine;

use super::artwork::{ArtworkTexture, CardsArtwork};
use crate::artwork::{ArtworkCache, ArtworkPreparation, PixelSize, PreparationId, TexturePolicy};
use crate::geometry::{Color, SizeF, Vector2};
use crate::pointer_feed::{PointerFeed, PointerFeedOptions, PointerFrame};
use crate::table::{ArtworkFitMode, DrawContent, TableSound};
use crate::CardsAndDiceTable;

/// How an attached table is placed and behaves.
#[derive(Debug, Clone, PartialEq)]
pub struct AttachOptions {
    /// Where the table's (0, 0) is, in playfield pixels.
    pub origin: Vector2,
    /// Playfield pixels per table unit.
    pub scale: f32,
    /// Textures drawn at most per frame (the rest wait for later frames).
    pub draws_per_frame: usize,
    /// How long a touch must stay down, still, to ask for inspection (seconds of the input clock:
    /// real time, not the game's simulated time).
    pub long_press_seconds: f64,
    /// How far (playfield pixels) a touch may move and still be a long press.
    pub long_press_slop: f32,
    /// What is drawn where a card's artwork is not drawn yet (`None`: nothing).
    pub placeholder: Option<Color>,
    /// The texture cache's policy (budget, largest side, step, the grace period of a preparation).
    /// Read at every [`CardsAndDice::update`] and [`CardsAndDice::draw`]: a change applies at once
    /// (a lower budget evicts down to it), as does [`CardsAndDice::set_policy`].
    pub policy: TexturePolicy,
}

impl Default for AttachOptions {
    fn default() -> Self {
        AttachOptions {
            origin: Vector2::ZERO,
            scale: 1.0,
            draws_per_frame: 2,
            long_press_seconds: 0.5,
            long_press_slop: 10.0,
            placeholder: Some(Color::from_rgba(32, 58, 64, 255)),
            policy: TexturePolicy::default(),
        }
    }
}

/// What an attached table did in its last frames (for a statistics line or a self-test).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AttachStats {
    /// Frames drawn.
    pub frames: u64,
    /// Artwork items drawn from their textures in the last frame.
    pub artwork_drawn: usize,
    /// Artwork items whose texture was not ready in the last frame.
    pub artwork_waiting: usize,
    /// Artwork items whose document is not loaded (in the last frame).
    pub artwork_missing: usize,
    /// Sounds the table asked for and the facade played.
    pub sounds_played: u64,
    /// Sounds the facade refused (not loaded, or no audio).
    pub sounds_refused: u64,
    /// Inspections asked for by a long press.
    pub long_presses: u64,
    /// Drags cancelled by an engine pause.
    pub drags_cancelled_by_pause: u64,
    /// Touch contacts let go without a release (cancelled by the browser, lifted while paused, or
    /// gone unseen).
    pub contacts_let_go: u64,
    /// Textures evicted from the cache (over the budget).
    pub textures_evicted: u64,
    /// Times every texture was let go because the GPU device changed (a lost device replaced).
    pub device_resets: u64,
}

/// A [`CardsAndDiceTable`] attached to an engine, with its artwork and its texture cache.
pub struct CardsAndDice {
    /// The table (deal, shuffle, roll... and drain its events with `take_events`).
    pub table: CardsAndDiceTable,
    /// The artwork store (shared with the page's loading code).
    pub artwork: CardsArtwork,
    /// Placement and behaviour.
    pub options: AttachOptions,
    /// The sound-facade key of each table sound (default: the sound's catalog key; the GAME loads
    /// the five Ogg files into the audio engine under these names and registers them, e.g. with
    /// [`CardsAndDice::register_sounds`]).
    pub sound_keys: HashMap<TableSound, String>,
    cache: ArtworkCache<ArtworkTexture>,
    last_time: Option<f64>,
    feed: PointerFeed,
    device_generation: u64,
    stats: AttachStats,
}

impl CardsAndDice {
    /// Attaches a table (.NET `UseCardsAndDice`): the table, the artwork it draws, the options.
    pub fn attach(
        table: CardsAndDiceTable,
        artwork: CardsArtwork,
        options: AttachOptions,
    ) -> CardsAndDice {
        let sound_keys = TableSound::ALL
            .iter()
            .map(|s| (*s, s.asset_key().to_string()))
            .collect();
        let cache = ArtworkCache::new(options.policy);
        CardsAndDice {
            table,
            artwork,
            options,
            sound_keys,
            cache,
            last_time: None,
            feed: PointerFeed::default(),
            device_generation: 0,
            stats: AttachStats::default(),
        }
    }

    /// Changes the texture cache's policy now (a lower budget evicts down to it at once). Same as
    /// setting [`AttachOptions::policy`], which is read at every update and draw.
    pub fn set_policy(&mut self, engine: &mut Engine, policy: TexturePolicy) {
        self.options.policy = policy;
        self.sync_policy(engine);
    }

    fn sync_policy(&mut self, engine: &mut Engine) {
        if *self.cache.policy() != self.options.policy {
            let artwork = self.artwork.clone();
            let cache = &mut self.cache;
            let policy = self.options.policy;
            artwork.with_source(engine, |source| cache.set_policy(source, policy));
        }
    }

    /// The pointer feed (its held contact; its options follow [`AttachOptions`]).
    pub fn pointer_feed(&self) -> &PointerFeed {
        &self.feed
    }

    /// Registers the five table sounds with the engine's sound facade under [`Self::sound_keys`]
    /// (each name is the key: load each Ogg file into the audio engine under the same name).
    pub fn register_sounds(&self, engine: &mut Engine) {
        for key in self.sound_keys.values() {
            engine.managers.audio.register_sound(key, key);
        }
    }

    /// The texture cache.
    pub fn cache(&self) -> &ArtworkCache<ArtworkTexture> {
        &self.cache
    }

    /// What the attached table did.
    pub fn stats(&self) -> AttachStats {
        self.stats
    }

    /// A playfield point as a table point.
    pub fn table_point(&self, playfield: Vector2) -> Vector2 {
        table_point_of(self.options.origin, self.options.scale, playfield)
    }

    /// A table point as a playfield point.
    pub fn playfield_point(&self, table: Vector2) -> Vector2 {
        self.options.origin + table * self.options.scale
    }

    /// Starts drawing the textures of `keys` over the next frames (their documents must be loaded
    /// first: a key that is not makes the preparation fail with its error).
    pub fn prepare<'k>(&mut self, keys: impl IntoIterator<Item = &'k str>) -> PreparationId {
        self.cache.prepare(keys)
    }

    /// A preparation's progress.
    pub fn preparation(&self, id: PreparationId) -> Option<&ArtworkPreparation> {
        self.cache.preparation(id)
    }

    /// Cancels a preparation (what is drawn stays drawn).
    pub fn cancel_preparation(&mut self, id: PreparationId) {
        self.cache.cancel_preparation(id);
    }

    /// Lets go of every texture (the engine's render targets with them).
    pub fn clear_textures(&mut self, engine: &mut Engine) {
        let artwork = self.artwork.clone();
        let cache = &mut self.cache;
        artwork.with_source(engine, |source| cache.clear(source));
    }

    /// Advances the table by the engine's time since the last call and hands it the frame's
    /// pointer input; plays its sound requests. Call it every frame, from `on_frame` and from
    /// `on_paused_frame` (while paused, time stands still, input is not given to the table, a
    /// drag in progress is cancelled once, and a touch that ends is let go). Drain
    /// `table.take_events()` after it, every frame.
    pub fn update(&mut self, engine: &mut Engine) {
        self.sync_policy(engine);
        let now = engine.time();
        let paused = engine.is_paused() || !engine.is_running();
        let delta = self.last_time.map_or(0.0, |t| (now - t).max(0.0));
        self.last_time = Some(now);
        self.feed.options = PointerFeedOptions {
            long_press_seconds: self.options.long_press_seconds,
            long_press_slop: self.options.long_press_slop,
        };
        let input = &engine.input;
        let frame = PointerFrame {
            now: input.now(),
            paused,
            mouse_is_touch: engine.config().emulate_mouse_as_touch,
            mouse: input.mouse.events(),
            touches_began: input.touch.began_this_frame(),
            touches_ended: input.touch.ended_this_frame(),
            touches_active: input.touch.active_touches(),
        };
        let (origin, scale) = (self.options.origin, self.options.scale);
        let to_table = move |p: Vector2| table_point_of(origin, scale, p);
        let out = self.feed.feed(&mut self.table, frame, to_table);
        self.stats.long_presses += out.long_presses as u64;
        self.stats.drags_cancelled_by_pause += out.drags_cancelled_by_pause as u64;
        self.stats.contacts_let_go += out.contacts_let_go as u64;
        if !paused {
            if let Err(e) = self.table.update(delta) {
                logging::warn_once(
                    "cards-table-update",
                    &format!("the cards table could not be updated: {e}"),
                );
            }
        }
        for request in self.table.take_sound_requests() {
            let Some(key) = self.sound_keys.get(&request.sound) else {
                continue;
            };
            if engine
                .managers
                .audio
                .try_play_sfx(key, request.volume, 0.0, 0)
            {
                self.stats.sounds_played += 1;
            } else {
                self.stats.sounds_refused += 1;
            }
        }
    }

    /// The size in DEVICE pixels a box of `size` table units is shown at.
    fn device_size(&self, engine: &Engine, size: SizeF) -> SizeF {
        let k = self.options.scale * engine.presentation().device_transform().scale.max(0.0);
        SizeF::new(size.width * k, size.height * k)
    }

    /// Draws waiting artwork (up to `draws_per_frame` textures), then the table into `list`
    /// (call from `on_render`, between the game's own commands: what comes before is under the
    /// table, what comes after over it). Every artwork item whose texture is not ready is asked
    /// for, and drawn as the placeholder meanwhile.
    pub fn draw(&mut self, engine: &mut Engine, list: &mut DrawList) {
        self.sync_policy(engine);
        self.forget_stale_textures(engine);
        // Waiting artwork first (with the previous frame's number: what that frame showed is not
        // evicted to make room), so that a texture drawn now is shown in this very frame.
        self.pump(engine);
        self.stats.textures_evicted += self.cache.take_evicted().len() as u64;
        self.cache.begin_frame();
        for key in self.table.take_artwork_requests() {
            if self.artwork.contains(&key) {
                self.cache.request(key, None);
            }
        }
        let mut frame = self.table.frame();
        frame.items.sort_by_key(|i| i.z);
        let (mut drawn, mut waiting, mut missing) = (0, 0, 0);
        for item in &frame.items {
            let c = self.playfield_point(item.center);
            let (w, h) = (
                item.size.width * self.options.scale,
                item.size.height * self.options.scale,
            );
            match &item.content {
                DrawContent::Artwork { key, fit } => {
                    let fit = match fit {
                        ArtworkFitMode::Stretch => DrawImageFit::Stretch,
                        ArtworkFitMode::Contain => DrawImageFit::Contain,
                    };
                    match self.artwork_at(
                        engine,
                        list,
                        key,
                        c,
                        SizeF::new(w, h),
                        item.rotation_degrees,
                        item.alpha,
                        fit,
                    ) {
                        ArtworkState::Drawn => drawn += 1,
                        ArtworkState::Waiting => waiting += 1,
                        ArtworkState::Missing => missing += 1,
                    }
                }
                DrawContent::Rectangle {
                    fill,
                    stroke,
                    stroke_width,
                    corner_radius,
                } => {
                    let options = RectangleOptions {
                        stroke: stroke.unwrap_or(Color::TRANSPARENT),
                        stroke_width: if stroke.is_some() {
                            stroke_width * self.options.scale
                        } else {
                            0.0
                        },
                        corner_radius: corner_radius * self.options.scale,
                        alpha: item.alpha,
                        rotation: item.rotation_degrees,
                    };
                    list.rectangle(c.x, c.y, w, h, *fill, options);
                }
                DrawContent::Circle {
                    fill,
                    stroke,
                    stroke_width,
                } => {
                    let options = CircleOptions {
                        stroke: stroke.unwrap_or(Color::TRANSPARENT),
                        stroke_width: if stroke.is_some() {
                            stroke_width * self.options.scale
                        } else {
                            0.0
                        },
                        alpha: item.alpha,
                    };
                    list.circle(c.x, c.y, w / 2.0, *fill, options);
                }
                DrawContent::Label {
                    text,
                    font_size,
                    color,
                    font,
                } => match font.as_deref().or(self.table.label_font.as_deref()) {
                    Some(font) => list.text(
                        text,
                        c.x,
                        c.y,
                        &FontKey::new(font),
                        font_size * self.options.scale,
                        *color,
                        TextOptions {
                            alpha: item.alpha,
                            rotation: item.rotation_degrees,
                            ..TextOptions::default()
                        },
                    ),
                    None => {
                        logging::warn_once("cards-table-no-font", "the cards table has labels to draw but no font: set table.label_font to a font the game added (there is no system font)");
                    }
                },
            }
        }
        self.stats.frames += 1;
        self.stats.artwork_drawn = drawn;
        self.stats.artwork_waiting = waiting;
        self.stats.artwork_missing = missing;
    }

    /// Draws one artwork key into the game's list at a playfield box (an inspector, a gallery, a
    /// picture of the game's own), asking for a texture large enough for the box. Returns whether
    /// its texture was ready (else the placeholder was drawn, or nothing).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_artwork(
        &mut self,
        engine: &mut Engine,
        list: &mut DrawList,
        key: &str,
        center: Vector2,
        size: SizeF,
        rotation: f32,
        alpha: f32,
        fit: DrawImageFit,
    ) -> bool {
        matches!(
            self.artwork_at(engine, list, key, center, size, rotation, alpha, fit),
            ArtworkState::Drawn
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn artwork_at(
        &mut self,
        engine: &mut Engine,
        list: &mut DrawList,
        key: &str,
        c: Vector2,
        size: SizeF,
        rotation: f32,
        alpha: f32,
        fit: DrawImageFit,
    ) -> ArtworkState {
        let display = self.device_size(engine, size);
        if !self.artwork.contains(key) {
            self.placeholder(list, c, size, rotation, alpha);
            return ArtworkState::Missing;
        }
        self.cache.request(key.to_string(), Some(display));
        match self.cache.cached(key) {
            Some((texture, _)) => {
                list.image_target(
                    texture.target,
                    c.x,
                    c.y,
                    size.width,
                    size.height,
                    ImageOptions {
                        rotation,
                        alpha,
                        fit,
                        tint: Color::WHITE,
                    },
                );
                ArtworkState::Drawn
            }
            None => {
                self.placeholder(list, c, size, rotation, alpha);
                ArtworkState::Waiting
            }
        }
    }

    fn placeholder(&self, list: &mut DrawList, c: Vector2, size: SizeF, rotation: f32, alpha: f32) {
        if let Some(colour) = self.options.placeholder {
            let radius = self.table.style.card_corner_radius * self.options.scale;
            list.rectangle(
                c.x,
                c.y,
                size.width,
                size.height,
                colour,
                RectangleOptions {
                    corner_radius: radius,
                    alpha: alpha * 0.85,
                    rotation,
                    ..RectangleOptions::default()
                },
            );
        }
    }

    /// Lets go of textures that no longer show their artwork: all of them when the GPU device
    /// changed (a lost device replaced: the old textures are of no use), and a key's texture when
    /// its document was replaced ([`CardsArtwork::add_svg`] on a key already read).
    fn forget_stale_textures(&mut self, engine: &mut Engine) {
        let generation = self.artwork.device_generation();
        let replaced = self.artwork.take_replaced();
        if generation != self.device_generation {
            if self.device_generation != 0 || !self.cache.is_empty() {
                self.stats.device_resets += 1;
            }
            self.device_generation = generation;
            self.clear_textures(engine);
            return;
        }
        if !replaced.is_empty() {
            let artwork = self.artwork.clone();
            let cache = &mut self.cache;
            artwork.with_source(engine, |source| {
                for key in &replaced {
                    cache.evict(source, key);
                }
            });
        }
    }

    fn pump(&mut self, engine: &mut Engine) {
        if !self.artwork.has_gpu() || self.cache.pending_requests() == 0 {
            return;
        }
        let artwork = self.artwork.clone();
        let cache = &mut self.cache;
        let n = self.options.draws_per_frame.max(1);
        artwork.with_source(engine, |source| {
            cache.pump(source, n);
        });
    }

    /// The texture of a key, when it is drawn: its render target and size.
    pub fn texture_of(&self, key: &str) -> Option<&ArtworkTexture> {
        self.cache.peek(key).map(|(t, _)| t)
    }

    /// The size of a key's texture, when it is drawn.
    pub fn texture_size(&self, key: &str) -> Option<PixelSize> {
        self.cache.size_of(key)
    }
}

fn table_point_of(origin: Vector2, scale: f32, playfield: Vector2) -> Vector2 {
    let s = if scale > 0.0 { scale } else { 1.0 };
    (playfield - origin) / s
}

enum ArtworkState {
    Drawn,
    Waiting,
    Missing,
}
