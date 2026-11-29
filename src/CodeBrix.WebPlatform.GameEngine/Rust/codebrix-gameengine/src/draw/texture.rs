//! [`TextureRegistry`]: the engine's record of textures and render targets. The engine knows each
//! texture's name and size; the pixels go to the renderer ONCE through
//! [`TextureRegistry::take_uploads`], and the browser module keeps the GPU textures.

use std::collections::HashMap;

use crate::error::EngineError;
use crate::ids::{RenderTargetId, TextureId};
use crate::math::Size;

/// The largest width or height of a texture (the canvas crate's decoders accept the same).
pub const MAX_TEXTURE_DIMENSION: u32 = 8192;

/// What the engine knows of one texture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextureInfo {
    /// The name it was registered under.
    pub name: String,
    /// Its size in texels.
    pub size: Size,
}

/// Pixels for the renderer to make a texture from: tightly packed 8-bit RGBA, straight alpha,
/// rows from top to bottom (the canvas crate's pixel contract), sRGB-encoded colour.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextureUpload {
    /// The texture's id.
    pub id: TextureId,
    /// The width.
    pub width: u32,
    /// The height.
    pub height: u32,
    /// The pixels.
    pub rgba: Vec<u8>,
}

/// The registry of textures and render targets.
#[derive(Debug, Default)]
pub struct TextureRegistry {
    textures: HashMap<TextureId, TextureInfo>,
    by_name: HashMap<String, TextureId>,
    targets: HashMap<RenderTargetId, Size>,
    uploads: Vec<TextureUpload>,
    removed: Vec<TextureId>,
    removed_targets: Vec<RenderTargetId>,
    next_texture: u32,
    next_target: u32,
}

impl TextureRegistry {
    /// An empty registry.
    pub fn new() -> TextureRegistry {
        TextureRegistry::default()
    }

    /// Registers pixels under a name and queues them for the renderer. A name already registered
    /// is REPLACED (same id; the renderer receives the new pixels).
    pub fn register_rgba(&mut self, name: &str, width: u32, height: u32, rgba: Vec<u8>) -> Result<TextureId, EngineError> {
        if width == 0 || height == 0 || width > MAX_TEXTURE_DIMENSION || height > MAX_TEXTURE_DIMENSION {
            return Err(EngineError::invalid(format!(
                "texture \"{name}\" is {width} x {height}; each side must be 1 to {MAX_TEXTURE_DIMENSION}"
            )));
        }
        let expected = width as usize * height as usize * 4;
        if rgba.len() != expected {
            return Err(EngineError::invalid(format!(
                "texture \"{name}\" has {} bytes; {width} x {height} RGBA needs {expected}",
                rgba.len()
            )));
        }
        let id = match self.by_name.get(name) {
            Some(id) => *id,
            None => {
                if self.next_texture >= super::text::TEXT_TEXTURE_ID_BASE {
                    return Err(EngineError::invalid("the texture registry has handed out every texture id it may"));
                }
                let id = TextureId(self.next_texture);
                self.next_texture += 1;
                self.by_name.insert(name.to_string(), id);
                id
            }
        };
        self.textures.insert(id, TextureInfo { name: name.to_string(), size: Size::new(width as i32, height as i32) });
        self.uploads.retain(|u| u.id != id);
        self.uploads.push(TextureUpload { id, width, height, rgba });
        Ok(id)
    }

    /// The id of a name.
    pub fn get(&self, name: &str) -> Option<TextureId> {
        self.by_name.get(name).copied()
    }

    /// What the registry knows of a texture.
    pub fn info(&self, id: TextureId) -> Option<&TextureInfo> {
        self.textures.get(&id)
    }

    /// A texture's size.
    pub fn size(&self, id: TextureId) -> Option<Size> {
        self.textures.get(&id).map(|t| t.size)
    }

    /// Every texture, sorted by id.
    pub fn textures(&self) -> Vec<(TextureId, &TextureInfo)> {
        let mut all: Vec<(TextureId, &TextureInfo)> = self.textures.iter().map(|(id, info)| (*id, info)).collect();
        all.sort_by_key(|(id, _)| *id);
        all
    }

    /// Forgets a texture (the renderer is told through [`take_removed`](Self::take_removed)).
    pub fn remove(&mut self, id: TextureId) -> bool {
        match self.textures.remove(&id) {
            Some(info) => {
                self.by_name.remove(&info.name);
                self.uploads.retain(|u| u.id != id);
                self.removed.push(id);
                true
            }
            None => false,
        }
    }

    /// Takes the pixels waiting for the renderer.
    pub fn take_uploads(&mut self) -> Vec<TextureUpload> {
        std::mem::take(&mut self.uploads)
    }

    /// Takes the ids of textures removed since the last call.
    pub fn take_removed(&mut self) -> Vec<TextureId> {
        std::mem::take(&mut self.removed)
    }

    /// Makes a render target of a size (each side 1 to the maximum).
    pub fn create_render_target(&mut self, width: u32, height: u32) -> Result<RenderTargetId, EngineError> {
        if width == 0 || height == 0 || width > MAX_TEXTURE_DIMENSION || height > MAX_TEXTURE_DIMENSION {
            return Err(EngineError::invalid(format!("a render target of {width} x {height}; each side must be 1 to {MAX_TEXTURE_DIMENSION}")));
        }
        let id = RenderTargetId(self.next_target);
        self.next_target += 1;
        self.targets.insert(id, Size::new(width as i32, height as i32));
        Ok(id)
    }

    /// A render target's size.
    pub fn render_target_size(&self, id: RenderTargetId) -> Option<Size> {
        self.targets.get(&id).copied()
    }

    /// Changes a render target's size (the renderer makes it again).
    pub fn resize_render_target(&mut self, id: RenderTargetId, width: u32, height: u32) -> Result<(), EngineError> {
        if width == 0 || height == 0 || width > MAX_TEXTURE_DIMENSION || height > MAX_TEXTURE_DIMENSION {
            return Err(EngineError::invalid("a render target's sides must be 1 to the maximum"));
        }
        match self.targets.get_mut(&id) {
            Some(size) => {
                *size = Size::new(width as i32, height as i32);
                Ok(())
            }
            None => Err(EngineError::not_found("no such render target")),
        }
    }

    /// Every render target and its size, sorted by id.
    pub fn render_targets(&self) -> Vec<(RenderTargetId, Size)> {
        let mut all: Vec<(RenderTargetId, Size)> = self.targets.iter().map(|(id, s)| (*id, *s)).collect();
        all.sort_by_key(|(id, _)| *id);
        all
    }

    /// Forgets a render target (the renderer is told through
    /// [`take_removed_render_targets`](Self::take_removed_render_targets)).
    pub fn remove_render_target(&mut self, id: RenderTargetId) -> bool {
        let removed = self.targets.remove(&id).is_some();
        if removed {
            self.removed_targets.push(id);
        }
        removed
    }

    /// Takes the ids of render targets removed since the last call.
    pub fn take_removed_render_targets(&mut self) -> Vec<RenderTargetId> {
        std::mem::take(&mut self.removed_targets)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registering_queues_an_upload_and_replacing_keeps_the_id() {
        let mut registry = TextureRegistry::new();
        let id = registry.register_rgba("sheet", 2, 1, vec![0; 8]).unwrap();
        assert_eq!(registry.get("sheet"), Some(id));
        assert_eq!(registry.size(id), Some(Size::new(2, 1)));
        let again = registry.register_rgba("sheet", 1, 1, vec![255; 4]).unwrap();
        assert_eq!(again, id);
        let uploads = registry.take_uploads();
        assert_eq!(uploads.len(), 1);
        assert_eq!(uploads[0].rgba, vec![255; 4]);
        assert!(registry.take_uploads().is_empty());
        assert_eq!(registry.textures().len(), 1);
        assert_eq!(registry.info(id).unwrap().name, "sheet");
    }

    #[test]
    fn bad_sizes_are_refused() {
        let mut registry = TextureRegistry::new();
        assert!(registry.register_rgba("a", 0, 1, vec![]).is_err());
        assert!(registry.register_rgba("a", 2, 2, vec![0; 15]).is_err());
        assert!(registry.register_rgba("a", MAX_TEXTURE_DIMENSION + 1, 1, vec![]).is_err());
        assert!(registry.create_render_target(0, 5).is_err());
    }

    #[test]
    fn removal_and_render_targets() {
        let mut registry = TextureRegistry::new();
        let id = registry.register_rgba("x", 1, 1, vec![0; 4]).unwrap();
        assert!(registry.remove(id));
        assert!(!registry.remove(id));
        assert_eq!(registry.take_removed(), vec![id]);
        assert!(registry.take_uploads().is_empty());
        assert_eq!(registry.get("x"), None);
        let t = registry.create_render_target(64, 32).unwrap();
        assert_eq!(registry.render_target_size(t), Some(Size::new(64, 32)));
        registry.resize_render_target(t, 10, 10).unwrap();
        assert_eq!(registry.render_target_size(t), Some(Size::new(10, 10)));
        assert!(registry.resize_render_target(RenderTargetId(99), 1, 1).is_err());
        assert!(registry.resize_render_target(t, 0, 1).is_err());
        assert_eq!(registry.render_targets(), vec![(t, Size::new(10, 10))]);
        assert!(registry.remove_render_target(t));
        assert!(!registry.remove_render_target(t));
        assert_eq!(registry.take_removed_render_targets(), vec![t]);
        assert!(registry.render_targets().is_empty());
    }
}
