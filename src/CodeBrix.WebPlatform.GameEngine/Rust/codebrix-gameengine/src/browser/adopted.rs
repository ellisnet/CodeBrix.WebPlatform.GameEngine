//! [`adopt_render_target`]: a picture the game (or an add-on) drew on the GPU itself - with the
//! Animation package's `OffscreenRenderer`, say - handed to the engine as a RENDER TARGET, so that
//! draw lists draw it like any target's picture (`DrawList::image_target`, premultiplied).
//!
//! The engine's registry records the target at the texture's size; the texture itself waits in a
//! queue in the engine's value bag until the renderer's next frame takes it in place of the target
//! it would otherwise make. Remove it as any target (`managers.textures.remove_render_target`): the
//! renderer lets go of the texture then.

use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

use codebrix_webgpu_graphics::GpuTexture;

use super::renderer::RENDER_TARGET_FORMAT;
use crate::engine::Engine;
use crate::error::EngineError;
use crate::ids::RenderTargetId;
use crate::value_bag::ValueKey;

/// The textures handed over and not yet taken by the renderer.
#[derive(Clone, Default)]
struct AdoptedQueue(Rc<RefCell<Vec<(RenderTargetId, GpuTexture)>>>);

impl fmt::Debug for AdoptedQueue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "AdoptedQueue({} waiting)", self.0.try_borrow().map(|q| q.len()).unwrap_or(0))
    }
}

/// The value-bag entry that carries the queue from the game to the renderer.
const ADOPTED: ValueKey<AdoptedQueue> = ValueKey::from_static("codebrix.gameengine.adopted-render-targets");

/// Hands a texture the caller drew on the GPU to the engine as a new render target, and returns
/// the target's id. Draw it with `DrawList::image_target` (its colour is taken as PREMULTIPLIED,
/// as every target's: what the canvas crates' renderers write).
///
/// The texture must be of the engine's render-target format ([`RENDER_TARGET_FORMAT`]), made on
/// the canvas's device, and usable as a sampled texture (the graphics context's
/// `create_render_texture` makes such a texture; `wrap_texture` wraps one made with wgpu). Never
/// draw INTO the adopted target with a draw list (`begin_target`): that would clear or overwrite
/// the caller's picture. Resizing it (`resize_render_target`) makes the renderer replace it with an
/// empty target of the new size.
pub fn adopt_render_target(engine: &mut Engine, texture: GpuTexture) -> Result<RenderTargetId, EngineError> {
    if texture.format() != RENDER_TARGET_FORMAT {
        return Err(EngineError::invalid(format!("a texture of format {:?} cannot be adopted as a render target; the engine's targets are {RENDER_TARGET_FORMAT:?}", texture.format())));
    }
    if !texture.usage().contains(codebrix_webgpu::wgpu::TextureUsages::TEXTURE_BINDING) {
        return Err(EngineError::invalid("a texture without TEXTURE_BINDING use cannot be drawn: it cannot be adopted as a render target"));
    }
    let id = engine.managers.textures.create_render_target(texture.width(), texture.height())?;
    let values = &mut engine.managers.values;
    if !values.contains_key(&ADOPTED) {
        values.set(&ADOPTED, AdoptedQueue::default());
    }
    let queue = values.get_or_default(&ADOPTED);
    queue.0.borrow_mut().push((id, texture));
    Ok(id)
}

/// The textures handed over since the last call (the renderer takes them each frame).
pub(super) fn take_adopted(engine: &mut Engine) -> Vec<(RenderTargetId, GpuTexture)> {
    match engine.managers.values.try_get(&ADOPTED) {
        Some(queue) => std::mem::take(&mut *queue.0.borrow_mut()),
        None => Vec::new(),
    }
}
