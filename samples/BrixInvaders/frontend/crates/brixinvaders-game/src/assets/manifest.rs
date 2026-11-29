//! THE ASSET MANIFEST: every file the game loads, by key, with its path relative to the sample
//! backend's `BrixInvaders.Assets` folder. The frontend's loader asks the backend for each path
//! and hands the bytes to the game under the key; the backend serves exactly these files. Both
//! sides take the names from here, so they cannot drift apart.
//!
//! What the loader does with each kind:
//!
//! - [`ATLASES`]: decode the PNG to RGBA, read the XML with the engine's atlas reader
//!   (`TextureAtlas::from_bytes`), then [`crate::BrixInvadersGame::add_atlas`].
//! - [`PICTURES`]: decode the PNG, then [`crate::BrixInvadersGame::add_picture`].
//! - [`FONTS`]: hand the TTF bytes to the text facility under the key (the key is the
//!   [`codebrix_gameengine::ids::FontKey`] the painters write with).
//! - [`SOUNDS`]: load the Ogg/Vorbis bytes into the audio engine UNDER THE KEY (the key is the
//!   name the sound table and the stingers play).
//! - [`MUSIC`]: open each as a STREAM named by the key (the music director plays streams by
//!   that name); the stream's range and stream-from requests are answered from the path.
//!
//! The licence files beside the Kenney packs ([`LICENCE_FILES`]) are not loaded by the game; they
//! are listed so the tree can be checked whole.

/// An XML texture atlas: the sheet picture, its XML and the picture's size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AtlasAsset {
    /// The atlas key (the image keys of its frames start with it).
    pub key: &'static str,
    /// The sheet picture (PNG).
    pub image_path: &'static str,
    /// The atlas document (XML).
    pub xml_path: &'static str,
    /// The sheet picture's width in pixels.
    pub width: u32,
    /// The sheet picture's height in pixels.
    pub height: u32,
}

/// One file by key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileAsset {
    /// The key the game knows it by.
    pub key: &'static str,
    /// The path under `BrixInvaders.Assets`.
    pub path: &'static str,
}

const fn file(key: &'static str, path: &'static str) -> FileAsset {
    FileAsset { key, path }
}

/// The two atlases.
pub const ATLASES: [AtlasAsset; 2] = [
    AtlasAsset {
        key: crate::assets::keys::MAIN_ATLAS,
        image_path: "Kenney/space-shooter-remastered/Spritesheet/sheet.png",
        xml_path: "Kenney/space-shooter-remastered/Spritesheet/sheet.xml",
        width: 1024,
        height: 1024,
    },
    AtlasAsset {
        key: crate::assets::keys::EXTENSION_ATLAS,
        image_path: "Kenney/space-shooter-extension/Spritesheet/spaceShooter2_spritesheet.png",
        xml_path: "Kenney/space-shooter-extension/Spritesheet/spaceShooter2_spritesheet.xml",
        width: 1133,
        height: 1134,
    },
];

/// The loose pictures: backgrounds, the painted planets, the pack previews, the bundle picture.
pub const PICTURES: [FileAsset; 16] = [
    file("kenney:space-shooter-remastered/Backgrounds/black", "Kenney/space-shooter-remastered/Backgrounds/black.png"),
    file("kenney:space-shooter-remastered/Backgrounds/blue", "Kenney/space-shooter-remastered/Backgrounds/blue.png"),
    file("kenney:space-shooter-remastered/Backgrounds/darkPurple", "Kenney/space-shooter-remastered/Backgrounds/darkPurple.png"),
    file("kenney:space-shooter-remastered/Backgrounds/purple", "Kenney/space-shooter-remastered/Backgrounds/purple.png"),
    file("kenney:planets/Planets/planet00", "Kenney/planets/Planets/planet00.png"),
    file("kenney:planets/Planets/planet01", "Kenney/planets/Planets/planet01.png"),
    file("kenney:planets/Planets/planet02", "Kenney/planets/Planets/planet02.png"),
    file("kenney:planets/Planets/planet03", "Kenney/planets/Planets/planet03.png"),
    file("kenney:planets/Planets/planet04", "Kenney/planets/Planets/planet04.png"),
    file("kenney:planets/Planets/planet05", "Kenney/planets/Planets/planet05.png"),
    file("kenney:planets/Planets/planet07", "Kenney/planets/Planets/planet07.png"),
    file("kenney:planets/Planets/planet09", "Kenney/planets/Planets/planet09.png"),
    file("kenney:space-shooter-remastered/preview", "Kenney/space-shooter-remastered/preview.png"),
    file("kenney:space-shooter-extension/Preview", "Kenney/space-shooter-extension/Preview.png"),
    file("kenney:planets/Preview", "Kenney/planets/Preview.png"),
    file("promo/Kenney_asset_bundle", "Kenney/Kenney_asset_bundle.png"),
];

/// The two font faces.
pub const FONTS: [FileAsset; 2] = [
    file("kenney:space-shooter-remastered/Bonus/kenvector_future", "Kenney/space-shooter-remastered/Bonus/kenvector_future.ttf"),
    file(
        "kenney:space-shooter-remastered/Bonus/kenvector_future_thin",
        "Kenney/space-shooter-remastered/Bonus/kenvector_future_thin.ttf",
    ),
];

/// Every sound effect and stinger (Ogg/Vorbis).
pub const SOUNDS: [FileAsset; 36] = [
    file("kenney:space-shooter-remastered/Bonus/sfx_laser1", "Kenney/space-shooter-remastered/Bonus/sfx_laser1.ogg"),
    file("kenney:space-shooter-remastered/Bonus/sfx_laser2", "Kenney/space-shooter-remastered/Bonus/sfx_laser2.ogg"),
    file("kenney:space-shooter-remastered/Bonus/sfx_shieldUp", "Kenney/space-shooter-remastered/Bonus/sfx_shieldUp.ogg"),
    file("kenney:space-shooter-remastered/Bonus/sfx_shieldDown", "Kenney/space-shooter-remastered/Bonus/sfx_shieldDown.ogg"),
    file("kenney:space-shooter-remastered/Bonus/sfx_zap", "Kenney/space-shooter-remastered/Bonus/sfx_zap.ogg"),
    file("kenney:space-shooter-remastered/Bonus/sfx_lose", "Kenney/space-shooter-remastered/Bonus/sfx_lose.ogg"),
    file("kenney:sci-fi-sounds/Audio/laserLarge_000", "Kenney/sci-fi-sounds/Audio/laserLarge_000.ogg"),
    file("kenney:sci-fi-sounds/Audio/thrusterFire_000", "Kenney/sci-fi-sounds/Audio/thrusterFire_000.ogg"),
    file("kenney:sci-fi-sounds/Audio/explosionCrunch_000", "Kenney/sci-fi-sounds/Audio/explosionCrunch_000.ogg"),
    file("kenney:sci-fi-sounds/Audio/explosionCrunch_002", "Kenney/sci-fi-sounds/Audio/explosionCrunch_002.ogg"),
    file("kenney:sci-fi-sounds/Audio/explosionCrunch_004", "Kenney/sci-fi-sounds/Audio/explosionCrunch_004.ogg"),
    file("kenney:sci-fi-sounds/Audio/lowFrequency_explosion_000", "Kenney/sci-fi-sounds/Audio/lowFrequency_explosion_000.ogg"),
    file("kenney:sci-fi-sounds/Audio/lowFrequency_explosion_001", "Kenney/sci-fi-sounds/Audio/lowFrequency_explosion_001.ogg"),
    file("kenney:sci-fi-sounds/Audio/spaceEngineLow_000", "Kenney/sci-fi-sounds/Audio/spaceEngineLow_000.ogg"),
    file("kenney:sci-fi-sounds/Audio/forceField_000", "Kenney/sci-fi-sounds/Audio/forceField_000.ogg"),
    file("kenney:sci-fi-sounds/Audio/forceField_001", "Kenney/sci-fi-sounds/Audio/forceField_001.ogg"),
    file("kenney:sci-fi-sounds/Audio/impactMetal_000", "Kenney/sci-fi-sounds/Audio/impactMetal_000.ogg"),
    file("kenney:sci-fi-sounds/Audio/impactMetal_002", "Kenney/sci-fi-sounds/Audio/impactMetal_002.ogg"),
    file("kenney:digital-audio/Audio/powerUp2", "Kenney/digital-audio/Audio/powerUp2.ogg"),
    file("kenney:digital-audio/Audio/powerUp7", "Kenney/digital-audio/Audio/powerUp7.ogg"),
    file("kenney:digital-audio/Audio/phaserDown2", "Kenney/digital-audio/Audio/phaserDown2.ogg"),
    file("kenney:digital-audio/Audio/phaserDown3", "Kenney/digital-audio/Audio/phaserDown3.ogg"),
    file("kenney:digital-audio/Audio/lowThreeTone", "Kenney/digital-audio/Audio/lowThreeTone.ogg"),
    file("kenney:digital-audio/Audio/threeTone1", "Kenney/digital-audio/Audio/threeTone1.ogg"),
    file("kenney:digital-audio/Audio/pepSound1", "Kenney/digital-audio/Audio/pepSound1.ogg"),
    file("kenney:digital-audio/Audio/pepSound2", "Kenney/digital-audio/Audio/pepSound2.ogg"),
    file("kenney:digital-audio/Audio/pepSound3", "Kenney/digital-audio/Audio/pepSound3.ogg"),
    file("kenney:digital-audio/Audio/pepSound4", "Kenney/digital-audio/Audio/pepSound4.ogg"),
    file("kenney:digital-audio/Audio/pepSound5", "Kenney/digital-audio/Audio/pepSound5.ogg"),
    file("kenney:digital-audio/Audio/lowDown", "Kenney/digital-audio/Audio/lowDown.ogg"),
    file("kenney:digital-audio/Audio/twoTone1", "Kenney/digital-audio/Audio/twoTone1.ogg"),
    file("kenney:digital-audio/Audio/zapThreeToneDown", "Kenney/digital-audio/Audio/zapThreeToneDown.ogg"),
    file("kenney:digital-audio/Audio/zapThreeToneUp", "Kenney/digital-audio/Audio/zapThreeToneUp.ogg"),
    file("kenney:digital-audio/Audio/tone1", "Kenney/digital-audio/Audio/tone1.ogg"),
    file("kenney:digital-audio/Audio/highUp", "Kenney/digital-audio/Audio/highUp.ogg"),
    file("kenney:digital-audio/Audio/highDown", "Kenney/digital-audio/Audio/highDown.ogg"),
];

/// The ten music tracks (Ogg/Vorbis, 48 kHz stereo, each about ten minutes), streamed. Which
/// track plays when is [`crate::audio::music_table`]'s business.
pub const MUSIC: [FileAsset; 10] = [
    file("music:a-signal-from-the-helicopter", "Music/a-signal-from-the-helicopter.ogg"),
    file("music:a-way-through-the-smoke", "Music/a-way-through-the-smoke.ogg"),
    file("music:across-the-collapsing-bridge", "Music/across-the-collapsing-bridge.ogg"),
    file("music:everyone-on-the-other-side", "Music/everyone-on-the-other-side.ogg"),
    file("music:out-of-the-flood", "Music/out-of-the-flood.ogg"),
    file("music:running-toward-the-light", "Music/running-toward-the-light.ogg"),
    file("music:safe-beyond-the-searchlights", "Music/safe-beyond-the-searchlights.ogg"),
    file("music:the-boat-is-still-waiting", "Music/the-boat-is-still-waiting.ogg"),
    file("music:the-last-door-opens", "Music/the-last-door-opens.ogg"),
    file("music:the-rope-reaches-the-window", "Music/the-rope-reaches-the-window.ogg"),
];

/// Kenney's licence text of each pack, beside its files (not loaded by the game).
pub const LICENCE_FILES: [&str; 5] = [
    "Kenney/space-shooter-remastered/license.txt",
    "Kenney/space-shooter-extension/License.txt",
    "Kenney/planets/License.txt",
    "Kenney/sci-fi-sounds/License.txt",
    "Kenney/digital-audio/License.txt",
];

/// Every file the game loads (atlas pictures and documents, pictures, fonts, sounds, music), as
/// `(key, path)`; an atlas gives two entries under its key.
pub fn all_files() -> Vec<(&'static str, &'static str)> {
    let mut files = Vec::new();
    for atlas in ATLASES {
        files.push((atlas.key, atlas.image_path));
        files.push((atlas.key, atlas.xml_path));
    }
    for group in [&PICTURES[..], &FONTS[..], &SOUNDS[..], &MUSIC[..]] {
        files.extend(group.iter().map(|f| (f.key, f.path)));
    }
    files
}

/// The path of a picture, font, sound or music key (`None` for an atlas key or an unknown key).
pub fn path_of(key: &str) -> Option<&'static str> {
    [&PICTURES[..], &FONTS[..], &SOUNDS[..], &MUSIC[..]].into_iter().flatten().find(|f| f.key == key).map(|f| f.path)
}

/// The atlas with a key.
pub fn atlas(key: &str) -> Option<&'static AtlasAsset> {
    ATLASES.iter().find(|a| a.key == key)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    use std::path::PathBuf;

    /// The sample backend's asset folder, from this crate's folder.
    pub(crate) fn assets_folder() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../backend/BrixInvaders.Assets")
    }

    fn files_under(folder: &std::path::Path, base: &std::path::Path, out: &mut Vec<String>) {
        for entry in std::fs::read_dir(folder).expect("readable folder") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                files_under(&path, base, out);
            } else {
                out.push(path.strip_prefix(base).expect("under base").to_string_lossy().replace('\\', "/"));
            }
        }
    }

    #[test]
    fn every_manifest_file_is_in_the_backend_asset_folder() {
        let base = assets_folder();
        for (key, path) in all_files() {
            assert!(base.join(path).is_file(), "{key}: {path} is missing from BrixInvaders.Assets");
        }
        for path in LICENCE_FILES {
            assert!(base.join(path).is_file(), "{path} is missing");
        }
    }

    #[test]
    fn the_asset_folder_holds_nothing_the_manifest_does_not_name() {
        let base = assets_folder();
        let mut found = Vec::new();
        // Only the two asset folders: the folder is also the .NET project's (its project file,
        // its code, bin/ and obj/ sit beside them).
        for top in ["Kenney", "Music"] {
            files_under(&base.join(top), &base, &mut found);
        }
        let named: HashSet<&str> = all_files().into_iter().map(|(_, p)| p).chain(LICENCE_FILES).collect();
        let extra: Vec<&String> = found.iter().filter(|f| !named.contains(f.as_str())).collect();
        assert!(extra.is_empty(), "files not in the manifest: {extra:?}");
        assert_eq!(found.len(), named.len());
    }

    #[test]
    fn keys_are_unique_within_each_kind_and_paths_are_unique() {
        let paths: Vec<&str> = all_files().into_iter().map(|(_, p)| p).collect();
        assert_eq!(paths.iter().collect::<HashSet<_>>().len(), paths.len());
        for group in [&PICTURES[..], &FONTS[..], &SOUNDS[..], &MUSIC[..]] {
            assert_eq!(group.iter().map(|f| f.key).collect::<HashSet<_>>().len(), group.len());
        }
        assert_eq!(path_of("kenney:planets/Preview"), Some("Kenney/planets/Preview.png"));
        assert_eq!(path_of(crate::assets::keys::MAIN_ATLAS), None);
        assert_eq!(atlas(crate::assets::keys::EXTENSION_ATLAS).map(|a| a.width), Some(1133));
    }

    #[test]
    fn the_atlas_sizes_are_the_sizes_of_the_sheet_pictures() {
        for atlas in ATLASES {
            let bytes = std::fs::read(assets_folder().join(atlas.image_path)).expect("sheet");
            let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
            let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
            assert_eq!((width, height), (atlas.width, atlas.height), "{}", atlas.image_path);
        }
    }
}
