//! One frame's draw lists, in playfield pixels (1280 x 720), and the picture library they draw
//! from: the WORLD list (backdrop, every object; drawn under the particles), the PARTICLES list
//! (the engine's particle surface, filled by the game) and the OVERLAY list (HUD, menus, cards
//! and the clickable links as hit regions; drawn over everything). The painters add to them
//! through the small helpers here, in the desktop game's argument order and units (f64, ARGB).

use codebrix_gameengine::draw::{
    CircleOptions, DrawImageLibrary, DrawList, DrawListSnapshot, ImageOptions, RectangleOptions, TextAlign, TextOptions,
};
use codebrix_gameengine::ids::FontKey;

use crate::assets::keys;
use crate::palette::color;

/// The world list's z order in the engine's frame output.
pub const WORLD_Z: i32 = 10;

/// The particle list's z order.
pub const PARTICLES_Z: i32 = 50;

/// The overlay list's z order.
pub const OVERLAY_Z: i32 = 100;

/// Which of the two lists a helper draws into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    /// The world (under the particles).
    World,
    /// The overlay (over everything).
    Overlay,
}

/// Which face of the Kenney future font.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    /// The regular face.
    Future,
    /// The thin face.
    Thin,
}

/// The frame's lists and picture library (see the module documentation).
#[derive(Debug)]
pub struct FrameLists {
    /// The world list.
    pub world: DrawList,
    /// The particle list (filled by the game from the engine's particle surface).
    pub particles: DrawList,
    /// The overlay list.
    pub overlay: DrawList,
    /// The pictures (atlas frames and loose pictures, by image key).
    pub images: DrawImageLibrary,
    /// The regular font face.
    pub font: FontKey,
    /// The thin font face.
    pub thin_font: FontKey,
}

impl Default for FrameLists {
    fn default() -> Self {
        FrameLists::new(DrawImageLibrary::new())
    }
}

impl FrameLists {
    /// Empty lists over a picture library, writing with the two Kenney faces.
    pub fn new(images: DrawImageLibrary) -> FrameLists {
        FrameLists {
            world: DrawList::with_capacity(1024),
            particles: DrawList::with_capacity(1024),
            overlay: DrawList::with_capacity(512),
            images,
            font: FontKey::new(keys::fonts::FUTURE),
            thin_font: FontKey::new(keys::fonts::FUTURE_THIN),
        }
    }

    /// Starts a new frame on every list.
    pub fn clear(&mut self) {
        self.world.clear();
        self.particles.clear();
        self.overlay.clear();
    }

    /// Publishes the three lists: (world, particles, overlay).
    pub fn publish(&mut self) -> (DrawListSnapshot, DrawListSnapshot, DrawListSnapshot) {
        (self.world.publish(), self.particles.publish(), self.overlay.publish())
    }

    fn list(&mut self, layer: Layer) -> (&mut DrawList, &DrawImageLibrary) {
        match layer {
            Layer::World => (&mut self.world, &self.images),
            Layer::Overlay => (&mut self.overlay, &self.images),
        }
    }

    /// Draws a picture by image key, centred on x, y in a w x h box (aspect kept), turned
    /// clockwise by `rotation` degrees, at `alpha`. A key the library lacks draws nothing (the
    /// library records the miss).
    #[allow(clippy::too_many_arguments)]
    pub fn image(&mut self, layer: Layer, key: &str, x: f64, y: f64, width: f64, height: f64, rotation: f64, alpha: f64) {
        let (list, images) = self.list(layer);
        let options = ImageOptions { rotation: rotation as f32, alpha: alpha.clamp(0.0, 1.0) as f32, ..ImageOptions::default() };
        list.image(images, key, None, x as f32, y as f32, width as f32, height as f32, options);
    }

    /// Draws a picture multiplied by a colour (`tint`, ARGB; white leaves it as it is): the
    /// splash's fleet silhouettes.
    #[allow(clippy::too_many_arguments)]
    pub fn image_tinted(&mut self, layer: Layer, key: &str, x: f64, y: f64, width: f64, height: f64, tint: u32, alpha: f64) {
        let (list, images) = self.list(layer);
        let options = ImageOptions { alpha: alpha.clamp(0.0, 1.0) as f32, tint: color(tint), ..ImageOptions::default() };
        list.image(images, key, None, x as f32, y as f32, width as f32, height as f32, options);
    }

    /// Draws a filled (and optionally outlined) rectangle centred on x, y.
    #[allow(clippy::too_many_arguments)]
    pub fn rectangle(&mut self, layer: Layer, x: f64, y: f64, width: f64, height: f64, fill: u32, stroke: u32, stroke_width: f64, corner_radius: f64, alpha: f64) {
        let (list, _) = self.list(layer);
        let options = RectangleOptions {
            stroke: color(stroke),
            stroke_width: stroke_width as f32,
            corner_radius: corner_radius as f32,
            alpha: alpha.clamp(0.0, 1.0) as f32,
            rotation: 0.0,
        };
        list.rectangle(x as f32, y as f32, width as f32, height as f32, color(fill), options);
    }

    /// Draws a filled circle.
    pub fn circle(&mut self, layer: Layer, x: f64, y: f64, radius: f64, fill: u32, alpha: f64) {
        let (list, _) = self.list(layer);
        list.circle(x as f32, y as f32, radius as f32, color(fill), CircleOptions { alpha: alpha.clamp(0.0, 1.0) as f32, ..CircleOptions::default() });
    }

    /// Writes one line of text in the overlay; y is the middle of the line.
    #[allow(clippy::too_many_arguments)]
    pub fn text(&mut self, text: &str, x: f64, y: f64, face: Face, size: f64, argb: u32, align: TextAlign, alpha: f64) {
        let font = match face {
            Face::Future => self.font.clone(),
            Face::Thin => self.thin_font.clone(),
        };
        let options = TextOptions { align, alpha: alpha.clamp(0.0, 1.0) as f32, rotation: 0.0 };
        self.overlay.text(text, x as f32, y as f32, &font, size as f32, color(argb), options);
    }

    /// Writes centred text in the overlay at full opacity.
    pub fn centred(&mut self, text: &str, x: f64, y: f64, face: Face, size: f64, argb: u32) {
        self.text(text, x, y, face, size, argb, TextAlign::Center, 1.0);
    }

    /// Adds a clickable region to the overlay, centred on x, y, whose id is what a click opens
    /// or does.
    pub fn hit_region(&mut self, x: f64, y: f64, width: f64, height: f64, id: &str) {
        self.overlay.hit_region(x as f32, y as f32, width as f32, height as f32, id);
    }
}
