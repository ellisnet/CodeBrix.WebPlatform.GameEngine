//! Artwork to textures: the seam and the browser-free cache policy.
//!
//! Each piece of artwork (an SVG face, back, die face or symbol) is drawn ONCE into a texture at
//! the size the table needs, then moved as a sprite. This module holds the parts that need no
//! browser:
//!
//! - [`ArtworkTextures`], the SEAM: "the artwork's own size" and "a texture for this artwork key at
//!   this pixel size". The engine-backed renderer implements it over the Animation package's SVG
//!   reader and offscreen renderer; tests implement it with plain numbers.
//! - [`TexturePolicy`]: the sizes. By default, as the .NET add-on: cards 480 pixels wide (height
//!   from the artwork's shape, at most 840), symbols (`symbols/...`) 144 wide. A card shown
//!   larger (an inspected card, a bigger window, a high pixel ratio) is redrawn larger, in steps,
//!   up to a largest side.
//! - [`ArtworkCache`]: the textures by key, with a budget in bytes (4 bytes a pixel) and
//!   least-recently-used eviction that never evicts a texture used in the present frame;
//!   requests spread over frames ([`ArtworkCache::pump`]) and preparations with progress
//!   ([`ArtworkPreparation`]), so a large deck (the tarot) loads without stalling a frame. The
//!   keys of a preparation are PROTECTED while it runs and for
//!   [`TexturePolicy::preparation_grace_frames`] frames after it completes: other textures are
//!   evicted first. Every list the cache keeps is bounded.
//!
//! Not in .NET: the budget and eviction (there the cache lives as long as the table), redrawing
//! larger, and spreading the drawing over frames (there a worker thread draws).

use crate::error::{CardsError, CardsResult};
use crate::geometry::{SizeExt, SizeF};
use std::collections::{HashMap, HashSet, VecDeque};

/// The width of a card texture at the standard size (.NET 480).
pub const CARD_TEXTURE_WIDTH: u32 = 480;
/// The largest height of a card texture at the standard size (.NET 840).
pub const CARD_TEXTURE_MAX_HEIGHT: u32 = 840;
/// The width of a symbol texture at the standard size (.NET 144).
pub const SYMBOL_TEXTURE_WIDTH: u32 = 144;
/// Bytes per texture pixel (RGBA, 8 bits each).
pub const BYTES_PER_PIXEL: u64 = 4;
/// The evicted keys kept for [`ArtworkCache::take_evicted`]: beyond it the oldest are dropped.
pub const MAX_EVICTED_RECORD: usize = 1024;
/// The finished preparations [`ArtworkCache::preparation`] still answers for: beyond it the oldest
/// finished one is forgotten (a running one never is).
pub const MAX_FINISHED_PREPARATIONS: usize = 64;

/// A texture size in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct PixelSize {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
}

impl PixelSize {
    /// A size from its two parts.
    pub const fn new(width: u32, height: u32) -> PixelSize {
        PixelSize { width, height }
    }

    /// The texture's memory: width x height x [`BYTES_PER_PIXEL`].
    pub fn bytes(self) -> u64 {
        self.width as u64 * self.height as u64 * BYTES_PER_PIXEL
    }

    /// Whether this size is at least `other` in both directions.
    pub fn covers(self, other: PixelSize) -> bool {
        self.width >= other.width && self.height >= other.height
    }
}

/// The two standard texture sizes (.NET: by key, symbols narrower).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArtworkClass {
    /// Cards, backs and dice: [`CARD_TEXTURE_WIDTH`] wide.
    Card,
    /// Keys under `symbols/`: [`SYMBOL_TEXTURE_WIDTH`] wide.
    Symbol,
}

impl ArtworkClass {
    /// The class of an artwork key: [`ArtworkClass::Symbol`] for keys starting `symbols/`.
    pub fn of_key(key: &str) -> ArtworkClass {
        if key.starts_with("symbols/") {
            ArtworkClass::Symbol
        } else {
            ArtworkClass::Card
        }
    }
}

/// The standard texture size of artwork whose own size is `intrinsic` (the .NET rule): the
/// class's width, and a height from the artwork's shape, clamped to 1..840.
pub fn standard_texture_size(class: ArtworkClass, intrinsic: SizeF) -> PixelSize {
    let width = match class {
        ArtworkClass::Card => CARD_TEXTURE_WIDTH,
        ArtworkClass::Symbol => SYMBOL_TEXTURE_WIDTH,
    };
    let ratio = if intrinsic.is_positive() {
        intrinsic.height / intrinsic.width
    } else {
        1.0
    };
    let height = ((width as f32 * ratio) as i64).clamp(1, CARD_TEXTURE_MAX_HEIGHT as i64) as u32;
    PixelSize::new(width, height)
}

/// The texture sizes and the memory budget. Every field is public; [`Default`] holds the values
/// documented on each.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TexturePolicy {
    /// The most texture memory the cache keeps, in bytes, before it evicts the least recently
    /// used textures (never one used in the present frame). Default 256 MiB.
    pub budget_bytes: u64,
    /// The largest side of any texture, in pixels. Default 2048.
    pub max_dimension: u32,
    /// The factor between redraw sizes when artwork is shown larger than its standard size
    /// (1.5: the standard size, x1.5, x2.25, ...), so a growing window does not redraw at every
    /// pixel. Values at or below 1 count as 1.5. Default 1.5.
    pub size_step: f32,
    /// How many frames ([`ArtworkCache::begin_frame`] calls) the keys of a COMPLETED preparation
    /// stay protected from eviction (they are protected all the while it runs), so that a deck
    /// prepared on another screen is still there when the table shows it. Default 600 (ten
    /// seconds at 60 frames a second).
    pub preparation_grace_frames: u64,
}

impl Default for TexturePolicy {
    fn default() -> TexturePolicy {
        TexturePolicy {
            budget_bytes: 256 * 1024 * 1024,
            max_dimension: 2048,
            size_step: 1.5,
            preparation_grace_frames: 600,
        }
    }
}

impl TexturePolicy {
    /// The size to draw artwork at: the standard size, or - when it is shown at `display`
    /// device pixels and that is larger - the standard size times the smallest power of
    /// `size_step` that covers it, shrunk to fit `max_dimension`. Keeps the artwork's shape.
    pub fn size_for(&self, key: &str, intrinsic: SizeF, display: Option<SizeF>) -> PixelSize {
        let standard = standard_texture_size(ArtworkClass::of_key(key), intrinsic);
        let mut scale = 1.0f64;
        if let Some(display) = display.filter(|d| d.is_positive()) {
            let needed = (display.width as f64 / standard.width as f64)
                .max(display.height as f64 / standard.height as f64);
            if needed > 1.0 {
                let step = if self.size_step > 1.0 {
                    self.size_step as f64
                } else {
                    1.5
                };
                let mut s = 1.0;
                while s < needed - 1e-9 && s < 64.0 {
                    s *= step;
                }

                scale = s;
            }
        }

        let limit = self.max_dimension.max(1) as f64;
        let largest = standard.width.max(standard.height) as f64 * scale;
        if largest > limit {
            scale *= limit / largest;
        }

        PixelSize::new(
            ((standard.width as f64 * scale).round() as u32).max(1),
            ((standard.height as f64 * scale).round() as u32).max(1),
        )
    }
}

/// The SEAM between the table and the renderer: what the cache needs to turn an artwork key into
/// a texture. The engine-backed renderer implements it (SVG through the Animation package, drawn
/// once into a texture); the artwork's bytes are the game's to fetch and hand over.
pub trait ArtworkTextures {
    /// The renderer's handle for a texture (a texture id, for one).
    type Texture;

    /// The artwork's own size, in its own units: the document size, or the size of its natural
    /// source for art that states none (see [`crate::catalog::ArtworkFit`]). Gives the shape of
    /// the texture.
    fn intrinsic_size(&mut self, key: &str) -> CardsResult<SizeF>;

    /// A texture for this artwork key at this pixel size.
    fn draw(&mut self, key: &str, size: PixelSize) -> CardsResult<Self::Texture>;

    /// The cache no longer holds this texture (evicted, replaced by a larger one, or cleared).
    fn release(&mut self, key: &str, texture: Self::Texture);
}

/// One cached texture's bookkeeping, as [`ArtworkCache::entries`] reports it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CachedArtworkInfo {
    /// The texture's size.
    pub size: PixelSize,
    /// The artwork's own size.
    pub intrinsic: SizeF,
    /// The use counter's value when it was last used (higher = more recent).
    pub last_used: u64,
    /// The frame number it was last used in.
    pub used_in_frame: u64,
}

struct CacheEntry<T> {
    texture: T,
    info: CachedArtworkInfo,
}

/// The identity of an [`ArtworkPreparation`] in its cache.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PreparationId(pub u32);

/// The progress of preparing a set of artwork ahead of use (.NET `ArtworkPreparation`).
#[derive(Debug, Clone, PartialEq)]
pub struct ArtworkPreparation {
    /// The number of keys that were not cached when it began.
    pub total: usize,
    /// The number drawn so far.
    pub completed: usize,
    /// Whether it was cancelled.
    pub canceled: bool,
    /// The first failure; nothing more is drawn for it after one. Start no action that needs the
    /// artwork when this is set.
    pub error: Option<CardsError>,
    remaining: VecDeque<String>,
    keys: Vec<String>,
    finished_frame: Option<u64>,
}

impl ArtworkPreparation {
    /// Whether it has finished: everything drawn, cancelled, or failed.
    pub fn is_complete(&self) -> bool {
        self.remaining.is_empty()
    }

    /// The fraction drawn, 0 to 1 (1 when there was nothing to draw).
    pub fn progress(&self) -> f64 {
        if self.total == 0 {
            1.0
        } else {
            self.completed as f64 / self.total as f64
        }
    }

    /// The keys still to draw, in order.
    pub fn remaining(&self) -> impl Iterator<Item = &str> {
        self.remaining.iter().map(String::as_str)
    }

    /// Every key of the set (cached already when it began, or to draw), in order.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.keys.iter().map(String::as_str)
    }

    /// The frame it finished in (`None` while it runs).
    pub fn finished_frame(&self) -> Option<u64> {
        self.finished_frame
    }
}

/// Textures by artwork key, within a memory budget. See the [module documentation](self).
pub struct ArtworkCache<T> {
    policy: TexturePolicy,
    entries: HashMap<String, CacheEntry<T>>,
    used_bytes: u64,
    frame: u64,
    use_counter: u64,
    requests: VecDeque<String>,
    request_sizes: HashMap<String, Option<SizeF>>,
    preparations: Vec<(PreparationId, ArtworkPreparation)>,
    next_preparation: u32,
    evicted: VecDeque<String>,
}

impl<T> std::fmt::Debug for ArtworkCache<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ArtworkCache")
            .field("policy", &self.policy)
            .field("textures", &self.entries.len())
            .field("used_bytes", &self.used_bytes)
            .field("frame", &self.frame)
            .finish()
    }
}

impl<T> ArtworkCache<T> {
    /// An empty cache with a policy.
    pub fn new(policy: TexturePolicy) -> ArtworkCache<T> {
        ArtworkCache {
            policy,
            entries: HashMap::new(),
            used_bytes: 0,
            frame: 0,
            use_counter: 0,
            requests: VecDeque::new(),
            request_sizes: HashMap::new(),
            preparations: Vec::new(),
            next_preparation: 0,
            evicted: VecDeque::new(),
        }
    }

    /// The policy.
    pub fn policy(&self) -> &TexturePolicy {
        &self.policy
    }

    /// Sets the policy, then evicts down to the new budget.
    pub fn set_policy(
        &mut self,
        source: &mut dyn ArtworkTextures<Texture = T>,
        policy: TexturePolicy,
    ) {
        self.policy = policy;
        self.evict_over_budget(source, None);
    }

    /// Starts a new frame: textures used from now on are protected from eviction until the next
    /// call. The renderer calls it once per frame, before drawing. Finished preparations beyond
    /// [`MAX_FINISHED_PREPARATIONS`] are forgotten here.
    pub fn begin_frame(&mut self) {
        self.frame += 1;
        self.forget_old_preparations();
    }

    /// The present frame number.
    pub fn frame(&self) -> u64 {
        self.frame
    }

    /// The texture for an artwork key, drawn now if it is not cached or is cached smaller than
    /// `display` (the size it is shown at, in DEVICE pixels; `None` = the standard size) needs.
    /// A larger texture replaces the smaller one (released through the seam). Then evicts the
    /// least recently used textures over the budget, never one used in this frame.
    pub fn texture(
        &mut self,
        source: &mut dyn ArtworkTextures<Texture = T>,
        key: &str,
        display: Option<SizeF>,
    ) -> CardsResult<(&T, PixelSize)> {
        self.ensure(source, key, display)?;
        self.evict_over_budget(source, Some(key));
        let entry = self.entries.get(key).expect("ensured above");
        Ok((&entry.texture, entry.info.size))
    }

    /// The cached texture for a key, if any, without drawing (marks it used).
    pub fn cached(&mut self, key: &str) -> Option<(&T, PixelSize)> {
        let (frame, counter) = (self.frame, self.next_use());
        let entry = self.entries.get_mut(key)?;
        entry.info.last_used = counter;
        entry.info.used_in_frame = frame;
        Some((&entry.texture, entry.info.size))
    }

    /// The cached texture of a key without marking it used (for a read-out or a check).
    pub fn peek(&self, key: &str) -> Option<(&T, PixelSize)> {
        self.entries.get(key).map(|e| (&e.texture, e.info.size))
    }

    /// Asks for a texture to be drawn later, in [`pump`](ArtworkCache::pump) (at `display`
    /// device pixels; `None` = the standard size) - for an inspected card shown large, say, or
    /// the artwork a table action is about to show.
    pub fn request(&mut self, key: impl Into<String>, display: Option<SizeF>) {
        let key = key.into();
        match self.request_sizes.get_mut(&key) {
            Some(existing) => *existing = larger_display(*existing, display),
            None => {
                // Asked for at a size it already has: nothing to do (and nothing kept).
                if !self.needs_draw(&key, display) {
                    return;
                }

                self.request_sizes.insert(key.clone(), display);
                self.requests.push_back(key);
            }
        }
    }

    /// The requests not yet drawn.
    pub fn pending_requests(&self) -> usize {
        self.requests.len()
            + self
                .preparations
                .iter()
                .filter(|(_, p)| !p.is_complete())
                .map(|(_, p)| p.remaining.len())
                .sum::<usize>()
    }

    /// Draws up to `max_draws` textures: requests first, then the preparations' keys in order.
    /// Returns how many were drawn. Call once per frame (a few at a time keeps a frame short).
    /// A request that fails is dropped; a preparation that fails stops with its error.
    pub fn pump(
        &mut self,
        source: &mut dyn ArtworkTextures<Texture = T>,
        max_draws: usize,
    ) -> usize {
        let mut drawn = 0;
        while drawn < max_draws {
            if let Some(key) = self.requests.pop_front() {
                let display = self.request_sizes.remove(&key).flatten();
                if self.needs_draw(&key, display) && self.ensure(source, &key, display).is_ok() {
                    drawn += 1;
                }

                continue;
            }

            let Some(index) = self
                .preparations
                .iter()
                .position(|(_, p)| !p.remaining.is_empty())
            else {
                break;
            };

            let key = self.preparations[index]
                .1
                .remaining
                .pop_front()
                .expect("not empty");
            let already = self.entries.contains_key(&key);
            match if already {
                Ok(())
            } else {
                self.ensure(source, &key, None)
            } {
                Ok(()) => {
                    self.preparations[index].1.completed += 1;
                    if !already {
                        drawn += 1;
                    }
                }
                Err(error) => {
                    let p = &mut self.preparations[index].1;
                    p.error = Some(error);
                    p.remaining.clear();
                }
            }

            let frame = self.frame;
            let p = &mut self.preparations[index].1;
            if p.remaining.is_empty() && p.finished_frame.is_none() {
                p.finished_frame = Some(frame);
            }

            // Each texture drawn for the set makes room by evicting OTHER textures first.
            self.evict_over_budget(source, None);
        }

        self.evict_over_budget(source, None);
        drawn
    }

    /// Begins preparing artwork ahead of use (.NET `BeginPrepareCards`): every key not yet cached
    /// (repeats ignored) is drawn at the standard size by [`pump`](ArtworkCache::pump). EVERY key
    /// of the set - those cached already and those drawn for it - is PROTECTED from eviction while
    /// the preparation runs and for [`TexturePolicy::preparation_grace_frames`] frames after it
    /// completes (not after a cancel): to keep the budget the cache evicts every other texture not
    /// used in the present frame first. Only when protected textures alone are over the budget (a
    /// set larger than the budget) does it evict the least recently used of them.
    pub fn prepare<'k>(&mut self, keys: impl IntoIterator<Item = &'k str>) -> PreparationId {
        let mut remaining = VecDeque::new();
        let mut all = Vec::new();
        let mut seen = HashSet::new();
        for key in keys {
            if !seen.insert(key) {
                continue;
            }

            all.push(key.to_string());
            if self.entries.contains_key(key) {
                let counter = self.next_use();
                if let Some(entry) = self.entries.get_mut(key) {
                    entry.info.last_used = counter;
                }
            } else {
                remaining.push_back(key.to_string());
            }
        }

        let id = PreparationId(self.next_preparation);
        self.next_preparation += 1;
        let finished_frame = remaining.is_empty().then_some(self.frame);
        self.preparations.push((
            id,
            ArtworkPreparation {
                total: remaining.len(),
                completed: 0,
                canceled: false,
                error: None,
                remaining,
                keys: all,
                finished_frame,
            },
        ));
        id
    }

    /// A preparation's progress.
    pub fn preparation(&self, id: PreparationId) -> Option<&ArtworkPreparation> {
        self.preparations
            .iter()
            .find(|(i, _)| *i == id)
            .map(|(_, p)| p)
    }

    /// Cancels a preparation (what was drawn stays cached).
    pub fn cancel_preparation(&mut self, id: PreparationId) {
        let frame = self.frame;
        if let Some((_, p)) = self.preparations.iter_mut().find(|(i, _)| *i == id) {
            if !p.remaining.is_empty() {
                p.canceled = true;
                p.remaining.clear();
                p.finished_frame = Some(frame);
            }
        }
    }

    /// Whether a key is protected from eviction by a preparation (running, or completed within
    /// the grace period).
    pub fn is_protected(&self, key: &str) -> bool {
        self.protected_keys().contains(key)
    }

    fn protected_keys(&self) -> HashSet<&str> {
        let grace = self.policy.preparation_grace_frames;
        let mut out = HashSet::new();
        for (_, p) in &self.preparations {
            let protecting = match p.finished_frame {
                None => true,
                Some(_) if p.canceled => false,
                Some(done) => self.frame <= done.saturating_add(grace),
            };
            if protecting {
                out.extend(p.keys.iter().map(String::as_str));
            }
        }

        out
    }

    fn forget_old_preparations(&mut self) {
        let mut finished = self
            .preparations
            .iter()
            .filter(|(_, p)| p.is_complete())
            .count();
        while finished > MAX_FINISHED_PREPARATIONS {
            let oldest = self
                .preparations
                .iter()
                .position(|(_, p)| p.is_complete())
                .expect("counted above");
            self.preparations.remove(oldest);
            finished -= 1;
        }
    }

    /// Forgets finished preparations (their progress can no longer be read).
    pub fn forget_finished_preparations(&mut self) {
        self.preparations.retain(|(_, p)| !p.is_complete());
    }

    /// Whether a texture for this key is cached.
    pub fn contains(&self, key: &str) -> bool {
        self.entries.contains_key(key)
    }

    /// The cached texture's size for a key.
    pub fn size_of(&self, key: &str) -> Option<PixelSize> {
        self.entries.get(key).map(|e| e.info.size)
    }

    /// The number of cached textures.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether nothing is cached.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The texture memory in use, in bytes.
    pub fn used_bytes(&self) -> u64 {
        self.used_bytes
    }

    /// Whether the memory in use is over the budget (possible when everything is in use this
    /// frame).
    pub fn over_budget(&self) -> bool {
        self.used_bytes > self.policy.budget_bytes
    }

    /// Every cached key with its bookkeeping, most recently used first.
    pub fn entries(&self) -> Vec<(&str, CachedArtworkInfo)> {
        let mut out: Vec<(&str, CachedArtworkInfo)> = self
            .entries
            .iter()
            .map(|(k, e)| (k.as_str(), e.info))
            .collect();
        out.sort_by(|a, b| b.1.last_used.cmp(&a.1.last_used).then(a.0.cmp(b.0)));
        out
    }

    /// The keys evicted since the last call (for the renderer's own bookkeeping or a log; the
    /// last [`MAX_EVICTED_RECORD`] are kept).
    pub fn take_evicted(&mut self) -> Vec<String> {
        std::mem::take(&mut self.evicted).into()
    }

    /// Evicts one texture now. Returns whether it was cached.
    pub fn evict(&mut self, source: &mut dyn ArtworkTextures<Texture = T>, key: &str) -> bool {
        match self.entries.remove(key) {
            Some(entry) => {
                self.used_bytes -= entry.info.size.bytes();
                if self.evicted.len() >= MAX_EVICTED_RECORD {
                    self.evicted.pop_front();
                }

                self.evicted.push_back(key.to_string());
                source.release(key, entry.texture);
                true
            }
            None => false,
        }
    }

    /// Releases every texture and forgets every request and preparation.
    pub fn clear(&mut self, source: &mut dyn ArtworkTextures<Texture = T>) {
        let keys: Vec<String> = self.entries.keys().cloned().collect();
        for key in keys {
            self.evict(source, &key);
        }

        self.requests.clear();
        self.request_sizes.clear();
        let frame = self.frame;
        for (_, p) in &mut self.preparations {
            if !p.remaining.is_empty() {
                p.canceled = true;
                p.remaining.clear();
                p.finished_frame = Some(frame);
            }
        }
    }

    fn next_use(&mut self) -> u64 {
        self.use_counter += 1;
        self.use_counter
    }

    fn needs_draw(&self, key: &str, display: Option<SizeF>) -> bool {
        match self.entries.get(key) {
            None => true,
            Some(entry) => {
                !entry
                    .info
                    .size
                    .covers(self.policy.size_for(key, entry.info.intrinsic, display))
            }
        }
    }

    fn ensure(
        &mut self,
        source: &mut dyn ArtworkTextures<Texture = T>,
        key: &str,
        display: Option<SizeF>,
    ) -> CardsResult<()> {
        let (frame, counter) = (self.frame, self.next_use());
        let intrinsic = match self.entries.get(key) {
            Some(entry) => entry.info.intrinsic,
            None => source.intrinsic_size(key)?,
        };
        let wanted = self.policy.size_for(key, intrinsic, display);
        if let Some(entry) = self.entries.get_mut(key) {
            if entry.info.size.covers(wanted) {
                entry.info.last_used = counter;
                entry.info.used_in_frame = frame;
                return Ok(());
            }
        }

        let size = match self.entries.get(key) {
            Some(entry) => PixelSize::new(
                wanted.width.max(entry.info.size.width),
                wanted.height.max(entry.info.size.height),
            ),
            None => wanted,
        };
        let texture = source.draw(key, size)?;
        if let Some(old) = self.entries.remove(key) {
            self.used_bytes -= old.info.size.bytes();
            source.release(key, old.texture);
        }

        self.used_bytes += size.bytes();
        self.entries.insert(
            key.to_string(),
            CacheEntry {
                texture,
                info: CachedArtworkInfo {
                    size,
                    intrinsic,
                    last_used: counter,
                    used_in_frame: frame,
                },
            },
        );
        Ok(())
    }

    fn evict_over_budget(
        &mut self,
        source: &mut dyn ArtworkTextures<Texture = T>,
        keep: Option<&str>,
    ) {
        if self.used_bytes <= self.policy.budget_bytes {
            return;
        }

        let protected: HashSet<String> = self
            .protected_keys()
            .into_iter()
            .map(str::to_string)
            .collect();
        while self.used_bytes > self.policy.budget_bytes {
            let frame = self.frame;
            // Unprotected textures go first (oldest use first); protected ones only when nothing
            // else is left to evict.
            let victim = self
                .entries
                .iter()
                .filter(|(k, e)| e.info.used_in_frame != frame && Some(k.as_str()) != keep)
                .min_by_key(|(k, e)| (protected.contains(k.as_str()), e.info.last_used))
                .map(|(k, _)| k.clone());
            match victim {
                Some(key) => {
                    self.evict(source, &key);
                }
                None => break,
            }
        }
    }
}

fn larger_display(a: Option<SizeF>, b: Option<SizeF>) -> Option<SizeF> {
    match (a, b) {
        (Some(a), Some(b)) => Some(SizeF::new(a.width.max(b.width), a.height.max(b.height))),
        (a, None) => a,
        (None, b) => b,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct FakeTextures {
        next: u32,
        drawn: Vec<(String, PixelSize)>,
        released: Vec<(String, u32)>,
        failing: Vec<String>,
    }

    impl ArtworkTextures for FakeTextures {
        type Texture = u32;

        fn intrinsic_size(&mut self, key: &str) -> CardsResult<SizeF> {
            if self.failing.iter().any(|k| k == key) {
                return Err(CardsError::not_found(key.to_string()));
            }

            Ok(if key.starts_with("symbols/") {
                SizeF::new(64.0, 64.0)
            } else {
                SizeF::new(250.0, 400.0)
            })
        }

        fn draw(&mut self, key: &str, size: PixelSize) -> CardsResult<u32> {
            self.next += 1;
            self.drawn.push((key.to_string(), size));
            Ok(self.next)
        }

        fn release(&mut self, key: &str, texture: u32) {
            self.released.push((key.to_string(), texture));
        }
    }

    #[test]
    fn standard_sizes_follow_the_dotnet_rule() {
        assert_eq!(
            standard_texture_size(ArtworkClass::Card, SizeF::new(250.0, 400.0)),
            PixelSize::new(480, 768)
        );
        assert_eq!(
            standard_texture_size(ArtworkClass::Card, SizeF::new(579.0, 1000.0)),
            PixelSize::new(480, 829)
        );
        assert_eq!(
            standard_texture_size(ArtworkClass::Card, SizeF::new(100.0, 1000.0)),
            PixelSize::new(480, 840),
            "height capped at 840"
        );
        assert_eq!(
            standard_texture_size(ArtworkClass::Symbol, SizeF::new(128.0, 128.0)),
            PixelSize::new(144, 144)
        );
        assert_eq!(
            standard_texture_size(ArtworkClass::Card, SizeF::new(0.0, 0.0)),
            PixelSize::new(480, 480)
        );
        assert_eq!(
            ArtworkClass::of_key("symbols/info/ages.svg"),
            ArtworkClass::Symbol
        );
        assert_eq!(ArtworkClass::of_key("dice/d6.svg"), ArtworkClass::Card);
        assert_eq!(PixelSize::new(480, 768).bytes(), 480 * 768 * 4);
    }

    #[test]
    fn larger_display_sizes_redraw_in_steps_up_to_the_largest_side() {
        let policy = TexturePolicy::default();
        let card = SizeF::new(250.0, 400.0);
        assert_eq!(
            policy.size_for("c.svg", card, None),
            PixelSize::new(480, 768)
        );
        assert_eq!(
            policy.size_for("c.svg", card, Some(SizeF::new(110.0, 168.0))),
            PixelSize::new(480, 768)
        );
        assert_eq!(
            policy.size_for("c.svg", card, Some(SizeF::new(500.0, 800.0))),
            PixelSize::new(720, 1152)
        );
        assert_eq!(
            policy.size_for("c.svg", card, Some(SizeF::new(900.0, 1300.0))),
            PixelSize::new(1080, 1728)
        );
        let huge = policy.size_for("c.svg", card, Some(SizeF::new(5000.0, 8000.0)));
        assert_eq!(huge.height, 2048);
        assert_eq!(huge.width, 1280);
        let odd = TexturePolicy {
            size_step: 0.5,
            ..TexturePolicy::default()
        };
        assert_eq!(
            odd.size_for("c.svg", card, Some(SizeF::new(500.0, 800.0))),
            PixelSize::new(720, 1152)
        );
        assert_eq!(
            policy.size_for("c.svg", card, Some(SizeF::new(f32::NAN, 9.0))),
            PixelSize::new(480, 768)
        );
    }

    #[test]
    fn a_texture_is_drawn_once_then_reused() {
        let mut source = FakeTextures::default();
        let mut cache = ArtworkCache::new(TexturePolicy::default());
        cache.begin_frame();
        let (t, size) = cache.texture(&mut source, "backs/royal.svg", None).unwrap();
        assert_eq!((*t, size), (1, PixelSize::new(480, 768)));
        let (t, _) = cache.texture(&mut source, "backs/royal.svg", None).unwrap();
        assert_eq!(*t, 1);
        assert_eq!(source.drawn.len(), 1);
        assert_eq!(cache.used_bytes(), 480 * 768 * 4);
        assert!(cache.contains("backs/royal.svg"));
        assert_eq!(cache.cached("backs/royal.svg").map(|(t, _)| *t), Some(1));
        assert!(cache.cached("other").is_none());
    }

    #[test]
    fn an_inspected_card_is_redrawn_larger_and_the_small_one_released() {
        let mut source = FakeTextures::default();
        let mut cache = ArtworkCache::new(TexturePolicy::default());
        cache.texture(&mut source, "a.svg", None).unwrap();
        let (t, size) = cache
            .texture(&mut source, "a.svg", Some(SizeF::new(600.0, 960.0)))
            .unwrap();
        assert_eq!(*t, 2);
        assert_eq!(size, PixelSize::new(720, 1152));
        assert_eq!(source.released, vec![("a.svg".to_string(), 1)]);
        assert_eq!(cache.used_bytes(), PixelSize::new(720, 1152).bytes());
        // Shown small again, the large texture is kept (it covers the small size).
        let (t, _) = cache.texture(&mut source, "a.svg", None).unwrap();
        assert_eq!(*t, 2);
    }

    #[test]
    fn least_recently_used_textures_are_evicted_over_the_budget_but_not_this_frames() {
        let one = PixelSize::new(480, 768).bytes();
        let mut source = FakeTextures::default();
        let mut cache = ArtworkCache::new(TexturePolicy {
            budget_bytes: one * 2,
            ..TexturePolicy::default()
        });
        cache.begin_frame();
        cache.texture(&mut source, "a", None).unwrap();
        cache.begin_frame();
        cache.texture(&mut source, "b", None).unwrap();
        cache.begin_frame();
        cache.texture(&mut source, "a", None).unwrap();
        cache.texture(&mut source, "c", None).unwrap();
        assert!(!cache.contains("b"), "b was the least recently used");
        assert!(cache.contains("a") && cache.contains("c"));
        assert_eq!(cache.take_evicted(), vec!["b".to_string()]);
        // Everything in use this frame: the cache goes over the budget rather than evict.
        cache.texture(&mut source, "d", None).unwrap();
        assert_eq!(cache.len(), 3);
        assert!(cache.over_budget());
        cache.begin_frame();
        cache.texture(&mut source, "e", None).unwrap();
        assert_eq!(cache.len(), 2);
        assert!(!cache.over_budget());
        let order: Vec<&str> = cache.entries().iter().map(|(k, _)| *k).collect();
        assert_eq!(order[0], "e");
    }

    #[test]
    fn requests_and_preparations_are_spread_over_pumps() {
        let mut source = FakeTextures::default();
        let mut cache: ArtworkCache<u32> = ArtworkCache::new(TexturePolicy::default());
        cache.texture(&mut source, "k0", None).unwrap();
        let id = cache.prepare(["k0", "k1", "k2", "k1", "k3"]);
        let p = cache.preparation(id).unwrap();
        assert_eq!((p.total, p.completed, p.is_complete()), (3, 0, false));
        cache.request("big", Some(SizeF::new(700.0, 1100.0)));
        cache.request("big", None);
        assert_eq!(cache.pending_requests(), 4);
        assert_eq!(cache.pump(&mut source, 2), 2);
        assert_eq!(cache.size_of("big"), Some(PixelSize::new(720, 1152)));
        assert_eq!(cache.preparation(id).unwrap().completed, 1);
        assert!((cache.preparation(id).unwrap().progress() - 1.0 / 3.0).abs() < 1e-9);
        assert_eq!(cache.pump(&mut source, 10), 2);
        let p = cache.preparation(id).unwrap();
        assert!(p.is_complete() && p.error.is_none() && !p.canceled);
        assert_eq!(p.progress(), 1.0);
        assert_eq!(cache.pump(&mut source, 10), 0);
        cache.forget_finished_preparations();
        assert!(cache.preparation(id).is_none());
        let empty = cache.prepare(["k0"]);
        assert_eq!(cache.preparation(empty).unwrap().progress(), 1.0);
    }

    #[test]
    fn a_failing_preparation_stops_with_its_error_and_cancel_stops_it() {
        let mut source = FakeTextures {
            failing: vec!["bad".to_string()],
            ..FakeTextures::default()
        };
        let mut cache: ArtworkCache<u32> = ArtworkCache::new(TexturePolicy::default());
        let id = cache.prepare(["ok", "bad", "never"]);
        cache.pump(&mut source, 10);
        let p = cache.preparation(id).unwrap();
        assert!(p.is_complete());
        assert_eq!(p.completed, 1);
        assert!(p.error.is_some());
        assert!(!cache.contains("never"));
        let second = cache.prepare(["x", "y"]);
        assert_eq!(cache.preparation(second).unwrap().remaining().count(), 2);
        cache.cancel_preparation(second);
        let p = cache.preparation(second).unwrap();
        assert!(p.canceled && p.is_complete());
        assert!(cache.texture(&mut source, "bad", None).is_err());
    }

    #[test]
    fn a_preparation_keeps_the_cached_part_of_its_set_and_evicts_older_textures_first() {
        // Room for three standard card textures.
        let one = PixelSize::new(480, 768).bytes();
        let policy = TexturePolicy {
            budget_bytes: one * 3,
            ..TexturePolicy::default()
        };
        let mut source = FakeTextures::default();
        let mut cache: ArtworkCache<u32> = ArtworkCache::new(policy);
        cache.texture(&mut source, "deck/a.svg", None).unwrap();
        cache.begin_frame();
        cache.texture(&mut source, "old/x.svg", None).unwrap();
        cache.begin_frame();
        cache.texture(&mut source, "old/y.svg", None).unwrap();
        cache.begin_frame();
        // The deck's "a" was used longest ago, but it belongs to the set being prepared now.
        let id = cache.prepare(["deck/a.svg", "deck/b.svg"]);
        cache.begin_frame();
        cache.pump(&mut source, 4);
        assert!(cache.preparation(id).unwrap().is_complete());
        assert!(
            cache.contains("deck/a.svg"),
            "the set's cached texture is kept"
        );
        assert!(cache.contains("deck/b.svg"));
        assert!(
            !cache.contains("old/x.svg"),
            "the oldest other texture made room"
        );
        assert!(cache.contains("old/y.svg"));
    }

    /// Review finding 6: a set member drawn earlier in a preparation was evicted while a more
    /// recently used outsider (not in use this frame) survived.
    #[test]
    fn a_preparation_keeps_every_member_over_a_recently_used_outsider() {
        let one = PixelSize::new(480, 768).bytes();
        let mut src = FakeTextures::default();
        let mut cache: ArtworkCache<u32> = ArtworkCache::new(TexturePolicy {
            budget_bytes: one * 3,
            ..Default::default()
        });
        cache.begin_frame();
        cache.texture(&mut src, "o", None).unwrap();
        let id = cache.prepare(["a", "b"]);
        cache.pump(&mut src, 1);
        cache.begin_frame();
        cache.texture(&mut src, "x", None).unwrap();
        cache.begin_frame();
        cache.cached("o");
        cache.begin_frame();
        cache.pump(&mut src, 1);
        assert!(cache.preparation(id).unwrap().is_complete());
        assert!(
            cache.contains("a") && cache.contains("b"),
            "{:?}",
            cache.entries()
        );
        assert!(cache.is_protected("a"));
        assert!(!cache.over_budget());
    }

    #[test]
    fn protection_ends_after_the_grace_period_and_never_breaks_the_budget() {
        let one = PixelSize::new(480, 768).bytes();
        let mut src = FakeTextures::default();
        let mut cache: ArtworkCache<u32> = ArtworkCache::new(TexturePolicy {
            budget_bytes: one * 2,
            preparation_grace_frames: 3,
            ..Default::default()
        });
        let id = cache.prepare(["a", "b"]);
        cache.pump(&mut src, 4);
        let done = cache.preparation(id).unwrap().finished_frame().unwrap();
        for _ in 0..3 {
            cache.begin_frame();
            cache.texture(&mut src, "c", None).unwrap();
            assert!(cache.contains("a") || cache.contains("b"));
        }
        assert!(cache.frame() <= done + 3);
        cache.begin_frame();
        assert!(!cache.is_protected("a"), "the grace period is over");
        cache.texture(&mut src, "d", None).unwrap();
        cache.texture(&mut src, "e", None).unwrap();
        assert!(
            !cache.contains("a") && !cache.contains("b"),
            "ordinary entries again"
        );
        // A set larger than the budget cannot be held whole: the budget is kept.
        // (Drawn one a frame: what a frame draws is in use in it and is never evicted in it.)
        let big = cache.prepare(["p", "q", "r", "s"]);
        for _ in 0..4 {
            cache.begin_frame();
            cache.pump(&mut src, 1);
            assert!(!cache.over_budget());
        }
        assert!(cache.preparation(big).unwrap().is_complete());
        // A cancelled preparation protects nothing.
        let c = cache.prepare(["t", "u"]);
        cache.cancel_preparation(c);
        assert!(!cache.is_protected("t"));
    }

    /// Review finding 7: the evicted list, the finished preparations and the requests grew for
    /// the length of a session.
    #[test]
    fn the_caches_lists_stay_bounded_and_requests_are_kept_once() {
        let one = PixelSize::new(480, 768).bytes();
        let mut src = FakeTextures::default();
        let mut cache: ArtworkCache<u32> = ArtworkCache::new(TexturePolicy {
            budget_bytes: one,
            ..Default::default()
        });
        for i in 0..(MAX_EVICTED_RECORD + 50) {
            cache.begin_frame();
            cache.texture(&mut src, &format!("k{i}"), None).unwrap();
        }
        assert_eq!(cache.take_evicted().len(), MAX_EVICTED_RECORD);
        for i in 0..(MAX_FINISHED_PREPARATIONS + 20) {
            let id = cache.prepare([format!("k{}", MAX_EVICTED_RECORD + 49).as_str()]);
            assert!(
                cache.preparation(id).unwrap().is_complete(),
                "{i}: all cached already"
            );
            cache.begin_frame();
        }
        assert!(cache.preparations.len() <= MAX_FINISHED_PREPARATIONS);
        // The same request every frame is kept once; a request for what is drawn is dropped.
        for _ in 0..1000 {
            cache.request("big", Some(SizeF::new(600.0, 960.0)));
        }
        assert_eq!(cache.pending_requests(), 1);
        cache.pump(&mut src, 1);
        cache.request("big", Some(SizeF::new(600.0, 960.0)));
        assert_eq!(cache.pending_requests(), 0, "already drawn at that size");
    }

    #[test]
    fn clear_and_evict_release_through_the_seam() {
        let mut source = FakeTextures::default();
        let mut cache: ArtworkCache<u32> = ArtworkCache::new(TexturePolicy::default());
        cache.texture(&mut source, "a", None).unwrap();
        cache.texture(&mut source, "b", None).unwrap();
        assert!(cache.evict(&mut source, "a"));
        assert!(!cache.evict(&mut source, "a"));
        let id = cache.prepare(["c"]);
        cache.clear(&mut source);
        assert!(cache.is_empty());
        assert_eq!(cache.used_bytes(), 0);
        assert_eq!(source.released.len(), 2);
        assert!(cache.preparation(id).unwrap().canceled);
        // Lowering the budget evicts at once.
        cache.texture(&mut source, "d", None).unwrap();
        cache.begin_frame();
        cache.set_policy(
            &mut source,
            TexturePolicy {
                budget_bytes: 0,
                ..TexturePolicy::default()
            },
        );
        assert!(cache.is_empty());
        assert!(format!("{cache:?}").contains("ArtworkCache"));
    }
}
