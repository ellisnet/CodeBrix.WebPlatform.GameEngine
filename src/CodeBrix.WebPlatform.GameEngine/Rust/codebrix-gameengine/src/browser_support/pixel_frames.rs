//! Mode B hosting: [`PixelFrameHost`] puts the newest frame of a
//! [`PixelFramePresenter`] on the screen - uploaded as ONE texture of the engine's registry (the
//! same id every frame) and drawn as one image over the whole playfield, letterboxed by the
//! engine's presentation like everything else. Set the render resolution to the frame's size
//! (`RenderResolution::Fixed`) and integer scaling or the nearest filter as the game wants.

use crate::draw::{DrawList, DrawListSnapshot, ImageOptions, ImageRegion, TextureRegistry};
use crate::error::EngineError;
use crate::ids::TextureId;
use crate::math::{RectangleF, Size};
use crate::pixel_frame::PixelFramePresenter;

/// The texture name a host uses unless told otherwise.
pub const DEFAULT_PIXEL_FRAME_TEXTURE: &str = "codebrix-gameengine/pixel-frame";

/// Puts a presenter's frames on the screen (see the module documentation).
#[derive(Debug)]
pub struct PixelFrameHost {
    /// The name of the frame's texture in the registry.
    pub texture_name: String,
    /// The z order the frame is submitted at (the default 0 is the world's place: a Mode B game
    /// has no world).
    pub z_order: i32,
    texture: Option<TextureId>,
    frame_size: (u32, u32),
    uploads: u64,
    list: DrawList,
}

impl Default for PixelFrameHost {
    fn default() -> Self {
        PixelFrameHost { texture_name: DEFAULT_PIXEL_FRAME_TEXTURE.to_string(), z_order: 0, texture: None, frame_size: (0, 0), uploads: 0, list: DrawList::new() }
    }
}

impl PixelFrameHost {
    /// A host with the default texture name.
    pub fn new() -> PixelFrameHost {
        PixelFrameHost::default()
    }

    /// Uploads the presenter's newest frame when there is one not yet taken (call it once per
    /// animation frame); whether a frame was uploaded.
    pub fn update(&mut self, presenter: &mut PixelFramePresenter, textures: &mut TextureRegistry) -> Result<bool, EngineError> {
        let Some(frame) = presenter.take_frame() else { return Ok(false) };
        let id = textures.register_rgba(&self.texture_name, frame.width, frame.height, frame.rgba.clone())?;
        self.texture = Some(id);
        self.frame_size = (frame.width, frame.height);
        self.uploads += 1;
        Ok(true)
    }

    /// The texture of the frame, once one was uploaded.
    pub fn texture(&self) -> Option<TextureId> {
        self.texture
    }

    /// Frames uploaded so far.
    pub fn uploads(&self) -> u64 {
        self.uploads
    }

    /// The draw list of the frame stretched over a playfield of `render_size` (submit it with
    /// `engine.submit(host.z_order, snapshot)` from `Game::on_render`); `None` before the first
    /// frame or without a render size.
    pub fn draw(&mut self, render_size: Option<Size>) -> Option<DrawListSnapshot> {
        let texture = self.texture?;
        let size = render_size.filter(|s| s.width > 0 && s.height > 0)?;
        let (w, h) = (self.frame_size.0 as f32, self.frame_size.1 as f32);
        let region = ImageRegion::new(texture, RectangleF::new(0.0, 0.0, w, h));
        self.list.clear();
        self.list.image_region(region, size.width as f32 / 2.0, size.height as f32 / 2.0, size.width as f32, size.height as f32, ImageOptions::default());
        Some(self.list.publish())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw::{DrawCommand, ImageSource};
    use crate::math::Color;
    use crate::pixel_frame::{FrameOrientation, PixelFrameFormat, PixelFrameScaleMode};

    #[test]
    fn a_presented_frame_is_uploaded_once_as_one_texture_and_drawn_over_the_playfield() {
        let mut presenter = PixelFramePresenter::new();
        presenter.configure(2, 1, PixelFrameFormat::Rgba8888, FrameOrientation::Identity, PixelFrameScaleMode::Fit, crate::presentation::RenderScalingFilter::NearestNeighbor).unwrap();
        let mut textures = TextureRegistry::new();
        let mut host = PixelFrameHost::new();
        assert!(host.draw(Some(Size::new(2, 1))).is_none(), "nothing before the first frame");
        assert!(!host.update(&mut presenter, &mut textures).unwrap());
        presenter.present_frame(&[255, 0, 0, 255, 0, 255, 0, 255]).unwrap();
        assert!(host.update(&mut presenter, &mut textures).unwrap());
        assert!(!host.update(&mut presenter, &mut textures).unwrap(), "the same frame is not uploaded twice");
        let first = textures.take_uploads();
        presenter.present_frame(&[0, 0, 255, 255, 0, 0, 0, 255]).unwrap();
        assert!(host.update(&mut presenter, &mut textures).unwrap());
        let second = textures.take_uploads();
        assert_eq!((first.len(), second.len()), (1, 1));
        assert_eq!(first[0].id, second[0].id, "one texture, replaced");
        assert_eq!(second[0].rgba[..4], [0, 0, 255, 255]);
        let snapshot = host.draw(Some(Size::new(320, 200))).unwrap();
        let DrawCommand::Image(image) = &snapshot.commands()[0] else { panic!() };
        assert_eq!((image.center.x, image.center.y, image.width, image.height), (160.0, 100.0, 320.0, 200.0));
        assert!(matches!(image.source, ImageSource::Region(r) if r.source == RectangleF::new(0.0, 0.0, 2.0, 1.0)));
        assert_eq!(image.tint, Color::WHITE);
        assert_eq!(host.uploads(), 2);
        assert!(host.texture().is_some());
    }
}
