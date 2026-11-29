//! [`CardsArtwork`]: the SVG documents of the artwork the game handed over (bytes by catalog key,
//! fetched by the GAME - this crate never fetches), read once by the Animation package's
//! `DrawingSvg`, and drawn ONCE into a texture by its `OffscreenRenderer` at the size the table
//! needs; each texture is handed to the engine as a render target
//! ([`codebrix_gameengine::browser::adopt_render_target`]), which the engine's renderer draws as a
//! sprite.
//!
//! The documents that state no size (the catalog's `NaturalSource` entries: the Kenney symbols and
//! info icons, drawn around (0, 0)) are drawn through their NATURAL SOURCE (the drawn bounds joined
//! with the origin), so the whole drawing lands in the texture.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::rc::{Rc, Weak};
use std::sync::Arc;

use codebrix_gameengine::browser::codebrix_webgpu::{
    wgpu, CanvasFrame, CanvasRenderer, CanvasTarget, GpuContext, RendererHandle,
};
use codebrix_gameengine::browser::codebrix_webgpu_graphics::{
    GraphicsContext, RenderTextureOptions,
};
use codebrix_gameengine::browser::{adopt_render_target, RENDER_TARGET_FORMAT};
use codebrix_gameengine::ids::RenderTargetId;
use codebrix_gameengine::Engine;
use codebrix_webgpu_animation::rendering::{OffscreenRenderer, VectorScene};
use codebrix_webgpu_animation::svg::{
    DrawingSvg, DrawingSvgAspect, DrawingSvgOptions, DrawingSvgShape,
};
use codebrix_webgpu_animation::{DrawingSession, DrawingSessionOptions, RectangleF as SvgRect};

use crate::artwork::{ArtworkTextures, PixelSize};
use crate::catalog::{ArtworkFit, AssetCatalog};
use crate::error::{CardsError, CardsResult};
use crate::geometry::SizeF;

/// One artwork's texture: the engine's render target that shows it, its size, and the GPU texture
/// itself (kept for a read-back of its pixels).
#[derive(Debug)]
pub struct ArtworkTexture {
    /// The render target the engine draws (`DrawList::image_target`).
    pub target: RenderTargetId,
    /// Its size in pixels.
    pub size: PixelSize,
    texture: wgpu::Texture,
}

impl ArtworkTexture {
    /// The GPU texture (premultiplied linear colour stored sRGB-encoded, the engine's render-target
    /// format).
    pub fn gpu_texture(&self) -> &wgpu::Texture {
        &self.texture
    }
}

/// What the artwork store has done so far (for a statistics line or a self-test).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ArtworkStats {
    /// Documents read (by `add_svg` or `load`).
    pub documents: usize,
    /// Bytes of SVG text read.
    pub svg_bytes: u64,
    /// Documents that could not be read or fetched.
    pub failures: usize,
    /// Textures drawn (each artwork once, plus every larger redraw).
    pub textures_drawn: usize,
    /// Of those, the documents drawn through their natural source (no size stated).
    pub natural_source_draws: usize,
    /// Textures let go (evicted from the cache or replaced by a larger one).
    pub textures_released: usize,
    /// Pixels drawn into textures, in bytes (4 a pixel).
    pub texture_bytes_drawn: u64,
}

/// How a document is fitted into its texture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DocumentFit {
    /// The document rectangle shown (`None`: the document's own box).
    pub source: Option<SvgRect>,
    /// The shape of what is shown (the texture's aspect).
    pub size: SizeF,
}

struct Store {
    catalog: Option<Rc<AssetCatalog>>,
    documents: HashMap<String, Arc<DrawingSvg>>,
    loading: HashSet<String>,
    failed: HashMap<String, String>,
    gpu: Option<GpuContext>,
    graphics: Option<GraphicsContext>,
    renderer: Option<OffscreenRenderer>,
    options: DrawingSvgOptions,
    stats: ArtworkStats,
    device_generation: u64,
    replaced: HashSet<String>,
}

/// The game's artwork: SVG documents by key and the GPU they are drawn with. A shared handle
/// (clones are the same store): the page's own code hands documents in ([`CardsArtwork::load`],
/// [`CardsArtwork::add_svg`]) while the table attached to the engine draws them
/// ([`super::CardsAndDice`]).
///
/// The GPU comes from the canvas: put [`CardsArtwork::gpu_layer`] among the game canvas's layers
/// (`GameCanvas { under: vec![artwork.gpu_layer()], .. }`); it draws nothing itself.
#[derive(Clone)]
pub struct CardsArtwork {
    inner: Rc<RefCell<Store>>,
}

impl CardsArtwork {
    /// An empty store. With a catalog, each key's fit (document box or natural source) is the
    /// catalog's; keys it lacks are fitted by whether the document states its size.
    pub fn new(catalog: Option<Rc<AssetCatalog>>) -> CardsArtwork {
        CardsArtwork {
            inner: Rc::new(RefCell::new(Store {
                catalog,
                documents: HashMap::new(),
                loading: HashSet::new(),
                failed: HashMap::new(),
                gpu: None,
                graphics: None,
                renderer: None,
                options: DrawingSvgOptions::default(),
                stats: ArtworkStats::default(),
                device_generation: 0,
                replaced: HashSet::new(),
            })),
        }
    }

    /// Sets the options documents are read with from now on (fonts for SVG `<text>`: the GAME's
    /// font bytes; there is never a system font).
    pub fn set_svg_options(&self, options: DrawingSvgOptions) {
        self.inner.borrow_mut().options = options;
    }

    /// Gives the store its catalog (read after the store was made: the game fetched it).
    pub fn set_catalog(&self, catalog: Rc<AssetCatalog>) {
        self.inner.borrow_mut().catalog = Some(catalog);
    }

    /// The catalog, when the store has one.
    pub fn catalog(&self) -> Option<Rc<AssetCatalog>> {
        self.inner.borrow().catalog.clone()
    }

    /// The canvas layer that gives the store the canvas's GPU (it draws nothing). The store keeps
    /// the first device it is given while that device lives: a canvas that prepares again (a new
    /// surface, a remount) changes nothing; a LOST device is replaced by the next one prepared, and
    /// every texture drawn on the old one is let go by the attached table (see
    /// [`device_generation`](CardsArtwork::device_generation)). One store serves one device.
    pub fn gpu_layer(&self) -> RendererHandle {
        RendererHandle::new(GpuLayer {
            store: Rc::downgrade(&self.inner),
        })
    }

    /// Gives the store a GPU directly (an application with a context of its own). Replacing a GPU
    /// the store had starts a new device generation: the attached table lets go of every texture.
    pub fn set_gpu(&self, gpu: &GpuContext) {
        self.inner.borrow_mut().set_gpu(gpu);
    }

    /// The device generation: 0 before the store has a GPU, then one more each time it is given
    /// a GPU to replace another. Textures drawn in an earlier generation are of no use.
    pub fn device_generation(&self) -> u64 {
        self.inner.borrow().device_generation
    }

    /// Takes the keys whose documents were REPLACED (read again under a key already read) since
    /// the last call: their textures still show the old document (the attached table evicts them).
    pub fn take_replaced(&self) -> Vec<String> {
        self.inner.borrow_mut().replaced.drain().collect()
    }

    /// Whether the store has a GPU to draw with.
    pub fn has_gpu(&self) -> bool {
        self.inner.borrow().gpu.is_some()
    }

    /// Reads one SVG document's bytes under a key. Replacing a document of a key already read is
    /// allowed (not in .NET, whose `RegisterSvg` refuses a key twice): the attached table lets go of
    /// the old texture at its next draw, and the new document is drawn when it is next shown.
    pub fn add_svg(&self, key: &str, bytes: &[u8]) -> CardsResult<()> {
        self.inner.borrow_mut().add(key, bytes)
    }

    /// Whether a key's document is read.
    pub fn contains(&self, key: &str) -> bool {
        self.inner.borrow().documents.contains_key(key)
    }

    /// The keys among `keys` whose documents are not read yet (and not being fetched).
    pub fn missing<'k>(&self, keys: impl IntoIterator<Item = &'k str>) -> Vec<String> {
        let s = self.inner.borrow();
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        for key in keys {
            if !s.documents.contains_key(key) && !s.loading.contains(key) && seen.insert(key) {
                out.push(key.to_string());
            }
        }
        out
    }

    /// Fetches and reads the documents of `keys` that are not read yet, one after another, with
    /// the GAME's fetch (its generated client, by catalog key: the file name of the backend's file
    /// source). Returns how many were read; the first failure is the error (the rest are still
    /// tried). Several loads may run at once (each takes different keys). A load that is dropped
    /// before it finishes (its page left) gives its keys back: a later load fetches them.
    pub async fn load<F, Fut>(&self, keys: &[String], fetch: F) -> Result<usize, String>
    where
        F: Fn(String) -> Fut,
        Fut: Future<Output = Result<Vec<u8>, String>>,
    {
        let wanted = self.missing(keys.iter().map(String::as_str));
        self.inner
            .borrow_mut()
            .loading
            .extend(wanted.iter().cloned());
        let mut guard = LoadingGuard {
            store: Rc::downgrade(&self.inner),
            keys: wanted.iter().cloned().collect(),
        };
        let mut read = 0;
        let mut first_error = None;
        for key in wanted {
            let fetched = fetch(key.clone()).await;
            guard.keys.remove(&key);
            let mut s = self.inner.borrow_mut();
            s.loading.remove(&key);
            let outcome = fetched.and_then(|bytes| s.add(&key, &bytes).map_err(|e| e.to_string()));
            match outcome {
                Ok(()) => read += 1,
                Err(e) => {
                    s.stats.failures += 1;
                    s.failed.insert(key.clone(), e.clone());
                    first_error.get_or_insert(format!("{key}: {e}"));
                }
            }
        }
        match first_error {
            Some(e) => Err(e),
            None => Ok(read),
        }
    }

    /// Why a key could not be read, when it could not.
    pub fn failure(&self, key: &str) -> Option<String> {
        self.inner.borrow().failed.get(key).cloned()
    }

    /// A read document.
    pub fn document(&self, key: &str) -> Option<Arc<DrawingSvg>> {
        self.inner.borrow().documents.get(key).cloned()
    }

    /// How a key's document is fitted into its texture (`None` when it is not read).
    pub fn fit_of(&self, key: &str) -> Option<DocumentFit> {
        let s = self.inner.borrow();
        let svg = s.documents.get(key)?;
        Some(s.fit(key, svg))
    }

    /// What the store has done so far.
    pub fn stats(&self) -> ArtworkStats {
        self.inner.borrow().stats
    }

    /// Draws a document into a NEW texture of the engine's render-target format, at `size`, showing
    /// `source` of the document (`None`: its own box) stretched over the texture, clipped to it. The
    /// texture is the caller's (not cached, not handed to the engine): for a check or a picture of
    /// the application's own.
    pub fn draw_document(
        &self,
        svg: &Arc<DrawingSvg>,
        source: Option<SvgRect>,
        size: PixelSize,
    ) -> CardsResult<wgpu::Texture> {
        self.inner.borrow_mut().draw(svg, source, size)
    }

    /// Reads a texture's pixels back (RGBA, rows top to bottom, as stored: premultiplied,
    /// sRGB-encoded). Asynchronous: the GPU answers later.
    pub async fn read_pixels(&self, texture: &wgpu::Texture) -> CardsResult<Vec<u8>> {
        let graphics = self.inner.borrow().graphics.clone().ok_or_else(|| {
            CardsError::state(
                "the artwork store has no GPU yet (put its gpu_layer among the canvas's layers)",
            )
        })?;
        let wrapped = graphics.wrap_texture(texture.clone(), Some("cards artwork read-back"));
        wrapped
            .read_rgba()
            .await
            .map_err(|e| CardsError::state(format!("the texture could not be read back: {e}")))
    }

    pub(super) fn with_source<R>(
        &self,
        engine: &mut Engine,
        f: impl FnOnce(&mut dyn ArtworkTextures<Texture = ArtworkTexture>) -> R,
    ) -> R {
        let mut s = self.inner.borrow_mut();
        let mut source = EngineArtwork {
            store: &mut s,
            engine,
        };
        f(&mut source)
    }
}

/// Gives a dropped load's unfetched keys back (they are no longer "being fetched").
struct LoadingGuard {
    store: Weak<RefCell<Store>>,
    keys: HashSet<String>,
}

impl Drop for LoadingGuard {
    fn drop(&mut self) {
        if self.keys.is_empty() {
            return;
        }
        if let Some(store) = self.store.upgrade() {
            if let Ok(mut s) = store.try_borrow_mut() {
                for key in &self.keys {
                    s.loading.remove(key);
                }
            }
        }
    }
}

impl Store {
    fn set_gpu(&mut self, gpu: &GpuContext) {
        if self.gpu.is_some() {
            self.device_generation += 1;
        } else {
            self.device_generation = 1;
        }
        self.graphics = Some(GraphicsContext::wrap_gpu_context(gpu));
        self.renderer = Some(OffscreenRenderer::new(gpu, RENDER_TARGET_FORMAT));
        self.gpu = Some(gpu.clone());
    }

    /// A canvas layer's prepare: the first GPU is taken; a later one only replaces a LOST device
    /// (a canvas that merely prepares again keeps the store's renderer and textures).
    fn offer_gpu(&mut self, gpu: &GpuContext) {
        match &self.gpu {
            None => self.set_gpu(gpu),
            Some(current) if current.is_lost() && !gpu.is_lost() => self.set_gpu(gpu),
            Some(_) => {}
        }
    }

    fn add(&mut self, key: &str, bytes: &[u8]) -> CardsResult<()> {
        let svg = DrawingSvg::load(bytes, &self.options)
            .map_err(|e| CardsError::format("SVG", format!("{key}: {e}")))?;
        if self.documents.contains_key(key) {
            self.replaced.insert(key.to_string());
        }
        self.documents.insert(key.to_string(), Arc::new(svg));
        self.failed.remove(key);
        self.stats.documents += 1;
        self.stats.svg_bytes += bytes.len() as u64;
        Ok(())
    }

    fn natural(&self, key: &str, svg: &DrawingSvg) -> bool {
        match self.catalog.as_ref().and_then(|c| c.get(key)) {
            Some(entry) => entry.fit() == ArtworkFit::NaturalSource,
            None => !svg.declares_size(),
        }
    }

    fn fit(&self, key: &str, svg: &DrawingSvg) -> DocumentFit {
        let (source, b) = if self.natural(key, svg) {
            (svg.natural_source(), svg.natural_bounds())
        } else {
            (None, svg.bounds())
        };
        DocumentFit {
            source,
            size: SizeF::new(b.width, b.height),
        }
    }

    fn draw(
        &mut self,
        svg: &Arc<DrawingSvg>,
        source: Option<SvgRect>,
        size: PixelSize,
    ) -> CardsResult<wgpu::Texture> {
        let (Some(gpu), Some(graphics), Some(renderer)) = (
            self.gpu.as_ref(),
            self.graphics.as_ref(),
            self.renderer.as_mut(),
        ) else {
            return Err(CardsError::state(
                "the artwork store has no GPU yet (put its gpu_layer among the canvas's layers)",
            ));
        };
        let (width, height) = (size.width.max(1), size.height.max(1));
        let texture = graphics
            .create_render_texture(
                width,
                height,
                RenderTextureOptions {
                    format: RENDER_TARGET_FORMAT,
                    label: Some("cards artwork".to_string()),
                },
            )
            .map_err(|e| {
                CardsError::state(format!(
                    "a {width} x {height} texture could not be made: {e}"
                ))
            })?;
        // FULLY OPAQUE: the session's default layer opacity is 100 of 255 (the drawing tools'
        // highlighter look), which would draw every artwork at 39 % coverage.
        let mut session = DrawingSession::new(DrawingSessionOptions {
            calibration_size: (width, height),
            layer_opacity: 255,
            ..DrawingSessionOptions::default()
        });
        let mut shape = DrawingSvgShape::new(
            svg.clone(),
            SvgRect::new(0.0, 0.0, width as f32, height as f32),
            DrawingSvgAspect::Stretch,
        );
        shape.source = source;
        shape.clip_to_document = true;
        session.draw_svg_shape(shape);
        let mut scene = VectorScene::new();
        session.render(&mut scene, width, height);
        let view = texture
            .handle()
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = gpu
            .device()
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("cards artwork"),
            });
        {
            let _clear = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("cards artwork clear"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
        }
        renderer.render(gpu, &mut encoder, &view, width, height, &scene);
        gpu.queue().submit([encoder.finish()]);
        self.stats.texture_bytes_drawn += size.bytes();
        Ok(texture.handle().clone())
    }
}

/// The store and the engine together: the texture source the table's cache draws through.
struct EngineArtwork<'a> {
    store: &'a mut Store,
    engine: &'a mut Engine,
}

impl ArtworkTextures for EngineArtwork<'_> {
    type Texture = ArtworkTexture;

    fn intrinsic_size(&mut self, key: &str) -> CardsResult<SizeF> {
        let svg = self.store.documents.get(key).ok_or_else(|| {
            CardsError::not_found(format!(
                "the artwork \"{key}\" is not loaded (hand its bytes to CardsArtwork first)"
            ))
        })?;
        Ok(self.store.fit(key, svg).size)
    }

    fn draw(&mut self, key: &str, size: PixelSize) -> CardsResult<ArtworkTexture> {
        let svg = self.store.documents.get(key).cloned().ok_or_else(|| {
            CardsError::not_found(format!(
                "the artwork \"{key}\" is not loaded (hand its bytes to CardsArtwork first)"
            ))
        })?;
        let fit = self.store.fit(key, &svg);
        let natural = fit.source.is_some();
        let texture = self.store.draw(&svg, fit.source, size)?;
        let graphics = self
            .store
            .graphics
            .clone()
            .expect("drawn above, so the GPU is there");
        let handed = graphics.wrap_texture(texture.clone(), Some("cards artwork"));
        let target = adopt_render_target(self.engine, handed).map_err(|e| {
            CardsError::state(format!(
                "the texture of \"{key}\" could not be handed to the engine: {e}"
            ))
        })?;
        self.store.stats.textures_drawn += 1;
        if natural {
            self.store.stats.natural_source_draws += 1;
        }
        Ok(ArtworkTexture {
            target,
            size,
            texture,
        })
    }

    fn release(&mut self, _key: &str, texture: ArtworkTexture) {
        // The engine's renderer lets go of its handle at its next frame; the GPU memory is freed
        // when the last handle is gone.
        self.engine
            .managers
            .textures
            .remove_render_target(texture.target);
        drop(texture);
        self.store.stats.textures_released += 1;
    }
}

/// The canvas layer that hands the canvas's GPU to the store.
struct GpuLayer {
    store: Weak<RefCell<Store>>,
}

impl CanvasRenderer for GpuLayer {
    fn prepare(&mut self, context: &GpuContext, _target: &CanvasTarget) {
        if let Some(store) = self.store.upgrade() {
            if let Ok(mut s) = store.try_borrow_mut() {
                s.offer_gpu(context);
            }
        }
    }

    fn render(&mut self, _frame: &mut CanvasFrame<'_>) {}
}
