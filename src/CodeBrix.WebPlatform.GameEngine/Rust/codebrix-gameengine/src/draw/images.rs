//! Pictures for draw lists: [`ImageRegion`], [`DrawImageFit`], [`fitted_size`] and the named
//! store [`DrawImageLibrary`].

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};

use crate::ids::TextureId;
use crate::math::{RectangleF, SizeF};

/// A picture: a texture and the part of it to draw (an atlas cell, or the whole texture).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImageRegion {
    /// The texture.
    pub texture: TextureId,
    /// The part of the texture, in texels (top-left origin).
    pub source: RectangleF,
}

impl ImageRegion {
    /// A region of a texture.
    pub fn new(texture: TextureId, source: RectangleF) -> ImageRegion {
        ImageRegion { texture, source }
    }

    /// The picture's size in texels.
    pub fn size(&self) -> SizeF {
        self.source.size()
    }
}

/// How an image fills its box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DrawImageFit {
    /// As large as fits inside the box, keeping its aspect, centred (the default).
    #[default]
    Contain,
    /// Stretched to the box.
    Stretch,
}

/// The size an image of `image` size is drawn at in a `box_width` x `box_height` box.
pub fn fitted_size(fit: DrawImageFit, box_width: f32, box_height: f32, image: SizeF) -> SizeF {
    match fit {
        DrawImageFit::Stretch => SizeF::new(box_width, box_height),
        DrawImageFit::Contain => {
            if image.is_empty() {
                return SizeF::new(0.0, 0.0);
            }
            let scale = (box_width / image.width).min(box_height / image.height);
            if !scale.is_finite() || scale <= 0.0 {
                return SizeF::new(0.0, 0.0);
            }
            SizeF::new(image.width * scale, image.height * scale)
        }
    }
}

/// Named pictures for draw lists, by ASSET KEY and FRAME NAME (the .NET `DrawImageLibrary`): an
/// atlas registered under a key with one picture per frame name, or a loose picture under a key
/// with no frame name.
///
/// A key or frame it cannot find draws nothing, is listed in [`missing`](Self::missing) ("key" or
/// "key / frame") and is logged ONCE as a warning naming the frames the key does have; it never
/// fails mid-frame. [`preload`](Self::preload) at load time finds spelling mistakes early.
#[derive(Debug, Default)]
pub struct DrawImageLibrary {
    images: HashMap<(String, Option<String>), ImageRegion>,
    missing: RefCell<BTreeSet<String>>,
}

impl DrawImageLibrary {
    /// An empty library.
    pub fn new() -> DrawImageLibrary {
        DrawImageLibrary::default()
    }

    /// Registers a picture under a key and an optional frame name (replacing what was there).
    pub fn add_image(&mut self, asset_key: &str, frame_name: Option<&str>, image: ImageRegion) {
        self.images.insert((asset_key.to_string(), frame_name.map(str::to_string)), image);
        self.missing.borrow_mut().remove(&missing_name(asset_key, frame_name));
    }

    /// Registers every frame of an atlas under one key.
    pub fn add_atlas<'a>(&mut self, asset_key: &str, frames: impl IntoIterator<Item = (&'a str, ImageRegion)>) {
        for (name, image) in frames {
            self.add_image(asset_key, Some(name), image);
        }
    }

    /// Removes every picture of a key; returns how many there were.
    pub fn remove_key(&mut self, asset_key: &str) -> usize {
        let before = self.images.len();
        self.images.retain(|(key, _), _| key != asset_key);
        before - self.images.len()
    }

    /// The picture of a key and frame (`None` frame = the loose picture of the key). A miss is
    /// recorded and warned about once.
    pub fn get(&self, asset_key: &str, frame_name: Option<&str>) -> Option<ImageRegion> {
        let key = (asset_key.to_string(), frame_name.map(str::to_string));
        if let Some(image) = self.images.get(&key) {
            return Some(*image);
        }
        let name = missing_name(asset_key, frame_name);
        if self.missing.borrow_mut().insert(name.clone()) {
            let mut known: Vec<&str> =
                self.images.keys().filter(|(k, _)| k == asset_key).filter_map(|(_, f)| f.as_deref()).collect();
            known.sort_unstable();
            known.truncate(5);
            let hint = if known.is_empty() { String::from("the key has no pictures") } else { format!("the key has: {}", known.join(", ")) };
            crate::logging::warn_once(&format!("draw-image:{name}"), &format!("No picture \"{name}\" ({hint}); it draws nothing."));
        }
        None
    }

    /// Whether a key and frame exist (recording nothing).
    pub fn contains(&self, asset_key: &str, frame_name: Option<&str>) -> bool {
        self.images.contains_key(&(asset_key.to_string(), frame_name.map(str::to_string)))
    }

    /// Looks up every frame name of a key now; returns the names that are missing (also recorded).
    pub fn preload<'a>(&self, asset_key: &str, frame_names: impl IntoIterator<Item = &'a str>) -> Vec<String> {
        frame_names
            .into_iter()
            .filter(|f| self.get(asset_key, Some(f)).is_none())
            .map(|f| missing_name(asset_key, Some(f)))
            .collect()
    }

    /// Every key / frame asked for and not found, sorted.
    pub fn missing(&self) -> Vec<String> {
        self.missing.borrow().iter().cloned().collect()
    }

    /// The number of pictures registered.
    pub fn count(&self) -> usize {
        self.images.len()
    }
}

fn missing_name(asset_key: &str, frame_name: Option<&str>) -> String {
    match frame_name {
        Some(frame) => format!("{asset_key} / {frame}"),
        None => asset_key.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn region(t: u32) -> ImageRegion {
        ImageRegion::new(TextureId(t), RectangleF::new(0.0, 0.0, 10.0, 20.0))
    }

    #[test]
    fn contain_and_stretch_fits() {
        let image = SizeF::new(10.0, 20.0);
        assert_eq!(fitted_size(DrawImageFit::Contain, 40.0, 40.0, image), SizeF::new(20.0, 40.0));
        assert_eq!(fitted_size(DrawImageFit::Stretch, 40.0, 40.0, image), SizeF::new(40.0, 40.0));
        assert_eq!(fitted_size(DrawImageFit::Contain, 40.0, 40.0, SizeF::new(0.0, 5.0)), SizeF::new(0.0, 0.0));
        assert_eq!(fitted_size(DrawImageFit::Contain, -1.0, 40.0, image), SizeF::new(0.0, 0.0));
        assert_eq!(region(1).size(), SizeF::new(10.0, 20.0));
    }

    #[test]
    fn library_finds_atlas_frames_and_loose_pictures() {
        let mut library = DrawImageLibrary::new();
        library.add_atlas("ships", [("blue.png", region(1)), ("red.png", region(2))]);
        library.add_image("logo", None, region(3));
        assert_eq!(library.get("ships", Some("red.png")).unwrap().texture, TextureId(2));
        assert_eq!(library.get("logo", None).unwrap().texture, TextureId(3));
        assert!(library.contains("ships", Some("blue.png")));
        assert_eq!(library.count(), 3);
    }

    #[test]
    fn misses_are_recorded_once_and_cleared_when_added() {
        let mut library = DrawImageLibrary::new();
        library.add_atlas("ships", [("blue.png", region(1))]);
        assert!(library.get("ships", Some("green.png")).is_none());
        assert!(library.get("ships", Some("green.png")).is_none());
        assert!(library.get("nothing", None).is_none());
        assert_eq!(library.missing(), vec!["nothing".to_string(), "ships / green.png".to_string()]);
        assert_eq!(library.preload("ships", ["blue.png", "pink.png"]), vec!["ships / pink.png".to_string()]);
        library.add_image("ships", Some("green.png"), region(4));
        assert!(!library.missing().contains(&"ships / green.png".to_string()));
        assert_eq!(library.remove_key("ships"), 2);
        assert!(!library.contains("ships", Some("blue.png")));
    }
}
