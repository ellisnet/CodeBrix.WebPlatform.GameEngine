//! Turning loaded assets into what the painters and the sound table use: atlas frames and loose
//! pictures in the game's image library, sound keys in the engine's sound facade.
//!
//! IMAGE KEYS. Every picture the painters draw has ONE key with no frame name: an atlas frame is
//! `"<atlas key>#<frame name>"` (the frame name without `.png`), a loose picture is its own asset
//! key (as the desktop game). [`register_atlas`] also keeps each frame under its atlas key and
//! frame name, for code that asks that way.

use codebrix_gameengine::audio::AudioManager;
use codebrix_gameengine::draw::{DrawImageLibrary, ImageRegion};
use codebrix_gameengine::ids::TextureId;
use codebrix_gameengine::math::RectangleF;
use codebrix_gameengine::tilesheet::atlas::TextureAtlas;

use super::manifest;

/// Separates an atlas key from a frame name in an image key.
pub const FRAME_SEPARATOR: char = '#';

/// The image key of an atlas frame.
pub fn frame_key(atlas_key: &str, frame_name: &str) -> String {
    format!("{atlas_key}{FRAME_SEPARATOR}{frame_name}")
}

/// Splits an image key into its atlas key and frame name (`None` for a loose picture's key).
pub fn split_frame_key(image_key: &str) -> (&str, Option<&str>) {
    match image_key.split_once(FRAME_SEPARATOR) {
        Some((atlas, frame)) => (atlas, Some(frame)),
        None => (image_key, None),
    }
}

/// An atlas picture's name as the game knows it: the XML name without a `.png` ending.
pub fn frame_name(sub_texture_name: &str) -> &str {
    sub_texture_name.strip_suffix(".png").unwrap_or(sub_texture_name)
}

/// Registers every picture of an atlas whose sheet is `texture` (`width` x `height` pixels) in
/// the library, under `"<atlas key>#<frame>"` and under (`atlas key`, `frame`). Pictures outside
/// the sheet are left out. Returns how many were registered.
pub fn register_atlas(images: &mut DrawImageLibrary, atlas_key: &str, atlas: &TextureAtlas, texture: TextureId, width: u32, height: u32) -> usize {
    let mut count = 0;
    for sub in &atlas.sub_textures {
        let r = sub.rect;
        if r.x < 0 || r.y < 0 || (r.x + r.width) as u32 > width || (r.y + r.height) as u32 > height {
            continue;
        }
        let region = ImageRegion::new(texture, RectangleF::new(r.x as f32, r.y as f32, r.width as f32, r.height as f32));
        let name = frame_name(&sub.name);
        images.add_image(&frame_key(atlas_key, name), None, region);
        images.add_image(atlas_key, Some(name), region);
        count += 1;
    }
    count
}

/// Registers a loose picture (the whole of `texture`, `width` x `height` pixels) under its key.
pub fn register_picture(images: &mut DrawImageLibrary, key: &str, texture: TextureId, width: u32, height: u32) {
    images.add_image(key, None, ImageRegion::new(texture, RectangleF::new(0.0, 0.0, width as f32, height as f32)));
}

/// Registers every sound of the manifest with the sound facade: the key is both the sound-effect
/// key and the name the audio engine loaded the sound under.
pub fn register_sounds(audio: &mut AudioManager) {
    for sound in manifest::SOUNDS {
        audio.register_sound(sound.key, sound.key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::keys;
    use crate::rendering::sprite_catalog;
    use crate::test_support::{extension_atlas, main_atlas};
    use std::collections::HashSet;

    #[test]
    fn frame_keys_round_trip() {
        let key = frame_key("atlas", "frame");
        assert_eq!(split_frame_key(&key), ("atlas", Some("frame")));
        assert_eq!(split_frame_key("kenney:planets/Preview"), ("kenney:planets/Preview", None));
        assert_eq!(frame_name("beam0.png"), "beam0");
        assert_eq!(frame_name("plain"), "plain");
    }

    #[test]
    fn the_real_atlases_read_without_warnings() {
        let main = main_atlas();
        let extension = extension_atlas();
        assert!(main.warnings.is_empty(), "{:?}", main.warnings);
        assert!(extension.warnings.is_empty(), "{:?}", extension.warnings);
        assert_eq!(main.image_path, "sheet.png");
        assert!(main.sub_textures.len() > 250);
        assert!(extension.sub_textures.len() > 250);
    }

    #[test]
    fn the_engines_own_xml_reader_reads_the_real_atlases_as_the_test_reader_does() {
        use crate::test_support::{EXTENSION_ATLAS_XML, MAIN_ATLAS_XML};
        let main = TextureAtlas::from_bytes(MAIN_ATLAS_XML).expect("the engine reads the main atlas");
        let extension = TextureAtlas::from_bytes(EXTENSION_ATLAS_XML).expect("the engine reads the extension atlas");
        assert_eq!(main, main_atlas());
        assert_eq!(extension, extension_atlas());
    }

    #[test]
    fn the_copied_main_atlas_carries_kenneys_frame_names_and_every_picture_of_the_pack() {
        let main = main_atlas();
        let names: HashSet<&str> = main.sub_textures.iter().map(|s| frame_name(&s.name)).collect();
        for i in 0..=10 {
            assert!(names.contains(format!("gun{i:02}").as_str()));
        }
        assert!(names.contains("turretBase_big") && names.contains("turretBase_small"));
        assert_eq!(names.len(), 294, "the copy keeps every one of the pack's 294 pictures, each name once");
    }

    #[test]
    fn every_frame_the_game_draws_is_in_the_real_atlases() {
        let main: HashSet<String> = main_atlas().sub_textures.iter().map(|s| frame_name(&s.name).to_string()).collect();
        let extension: HashSet<String> = extension_atlas().sub_textures.iter().map(|s| frame_name(&s.name).to_string()).collect();
        for key in sprite_catalog::all_atlas_frames() {
            let (atlas, frame) = split_frame_key(&key);
            let frame = frame.expect("an atlas frame key");
            let set = if atlas == keys::MAIN_ATLAS { &main } else { &extension };
            assert!(set.contains(frame), "{key} is not a frame of its atlas");
        }
    }

    #[test]
    fn registering_an_atlas_fills_both_key_forms() {
        let mut images = DrawImageLibrary::new();
        let atlas = main_atlas();
        let count = register_atlas(&mut images, keys::MAIN_ATLAS, &atlas, TextureId(3), 1024, 1024);
        assert_eq!(count, atlas.sub_textures.len());
        let ship = images.get(&frame_key(keys::MAIN_ATLAS, "playerShip1_blue"), None).expect("by image key");
        assert_eq!(ship.texture, TextureId(3));
        assert_eq!(images.get(keys::MAIN_ATLAS, Some("playerShip1_blue")), Some(ship));
        let none = register_atlas(&mut DrawImageLibrary::new(), keys::MAIN_ATLAS, &atlas, TextureId(3), 10, 10);
        assert!(none < count, "pictures outside a too-small sheet are left out");
        register_picture(&mut images, keys::BACKGROUNDS[0], TextureId(4), 256, 256);
        assert_eq!(images.get(keys::BACKGROUNDS[0], None).map(|r| r.source.width), Some(256.0));
    }

    #[test]
    fn every_manifest_sound_is_registered() {
        let mut audio = AudioManager::default();
        register_sounds(&mut audio);
        assert_eq!(audio.sound_keys().len(), manifest::SOUNDS.len());
        assert_eq!(audio.sound(keys::sfx::BOMB).map(|s| s.name.as_str()), Some(keys::sfx::BOMB));
    }
}
