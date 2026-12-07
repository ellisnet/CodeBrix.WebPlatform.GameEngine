# CodeBrix.WebPlatform.GameEngine Blueprints: Saves, settings and assets

These recipes cover what a game keeps and what it loads. The engine never
fetches anything itself: the backend serves the game's files through a file
source, the frontend fetches them with the generated client, and the recipes
show a small `files.rs` that names the files and turns the client's errors
into readable messages, a cache that fetches each file once per page load, one
asset manifest in the game crate that the loader, the painters and the backend
all agree on, and an optional feature switched on only when the backend lists
its file.

Loading takes time, so the next recipes show it on screen: a loading screen
driven by one stage signal with file and byte progress, the engine's asset
loader running a few downloads at a time and handing each file to its place,
a level loaded behind a loading screen the game draws itself, a progress
signal read by an HTML pane, parallel fetches counted once per frame, and many
pictures composed within a time budget per animation frame so the page never
freezes.

The engine stores nothing either. Settings, options and high-score tables are
turned into plain key and text pairs - in the rules crate where they are rules
- and kept in the browser's local storage behind a two-method storage seam,
with every access guarded so a refused store means defaults rather than an
error. A settings menu model changes stored values and reports what kind of
change it made, high-score tables are stored as JSON without a JSON crate, and
the last recipes save a running game into plain data with public getters and
restore it into a fresh engine with public setters. Reach for this file when
the game needs files before it can start, when something must survive a
reload, or when you are adding a save.

This file is one of the CodeBrix.WebPlatform.GameEngine blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Fetch a game's files once through the generated file-source client](#fetch-a-games-files-once-through-the-generated-file-source-client)
- [Fetch every game file through the generated file-source client](#fetch-every-game-file-through-the-generated-file-source-client)
- [Keep one asset manifest that the frontend loads and the backend serves](#keep-one-asset-manifest-that-the-frontend-loads-and-the-backend-serves)
- [Switch a feature on only when the backend lists its file](#switch-a-feature-on-only-when-the-backend-lists-its-file)
- [Show a loading screen with file and byte progress before the canvas](#show-a-loading-screen-with-file-and-byte-progress-before-the-canvas)
- [Load every game file by the asset manifest through the engine's asset loader](#load-every-game-file-by-the-asset-manifest-through-the-engines-asset-loader)
- [Load a level's files with the asset loader behind a loading screen](#load-a-levels-files-with-the-asset-loader-behind-a-loading-screen)
- [Show a loading pane driven by a progress signal](#show-a-loading-pane-driven-by-a-progress-signal)
- [Fetch many files in parallel lanes and report progress every frame](#fetch-many-files-in-parallel-lanes-and-report-progress-every-frame)
- [Compose many pictures within a time budget per animation frame](#compose-many-pictures-within-a-time-budget-per-animation-frame)
- [Keep settings and high scores in local storage behind the game crate's storage seam](#keep-settings-and-high-scores-in-local-storage-behind-the-game-crates-storage-seam)
- [Persist settings and high scores as plain text through a two-method storage trait](#persist-settings-and-high-scores-as-plain-text-through-a-two-method-storage-trait)
- [Turn stored settings into key and text pairs and read them back through a closure](#turn-stored-settings-into-key-and-text-pairs-and-read-them-back-through-a-closure)
- [Keep settings as key/value text behind a storage seam, with defaults and clamping](#keep-settings-as-keyvalue-text-behind-a-storage-seam-with-defaults-and-clamping)
- [Let a settings menu model change stored values and report what changed](#let-a-settings-menu-model-change-stored-values-and-report-what-changed)
- [Keep ranked high-score tables in the rules and store them as JSON without a JSON crate](#keep-ranked-high-score-tables-in-the-rules-and-store-them-as-json-without-a-json-crate)
- [Keep a list of records in one storage key as JSON](#keep-a-list-of-records-in-one-storage-key-as-json)
- [Save a running game into plain data with public getters only](#save-a-running-game-into-plain-data-with-public-getters-only)
- [Restore a save into a fresh engine with public setters](#restore-a-save-into-a-fresh-engine-with-public-setters)

## Related blueprints

- [BLUEPRINTS-GameHostingAndLoop.md](BLUEPRINTS-GameHostingAndLoop.md) - the host the loader hands its files to, and the canvas that appears when loading is done
- [BLUEPRINTS-GameRulesCratesAndState.md](BLUEPRINTS-GameRulesCratesAndState.md) - the rules crate and the session that own the stored values
- [BLUEPRINTS-GameSoundAndMusic.md](BLUEPRINTS-GameSoundAndMusic.md) - sounds loaded into the audio engine and music registered as streams rather than downloaded
- [BLUEPRINTS-GameGraphicsAndText.md](BLUEPRINTS-GameGraphicsAndText.md) - the atlases, pictures and fonts once they are loaded
- [BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md](BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md) - the backend file sources the files come from
- [BLUEPRINTS-TestingGames-RulesAndBackendTests.md](BLUEPRINTS-TestingGames-RulesAndBackendTests.md) - tests that hold the manifest and the asset folder together
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - the storage and loading features no sample uses yet

---

## Fetching the game's files

### Fetch a game's files once through the generated file-source client

**Also seen in.** CodeBrix.WebPlatform/samples/SoundAndPicture/frontend (file-source client)

**When you want this.** Several pages need the same font, sheet and sounds; fetch each file once
per page load and hand the engine bytes (the engine never fetches).

**The shape.** `files.rs` wraps the generated module `generated::file_sources::game_engine_demo`
(`bytes`, `list`) and turns its errors into strings; the file names are constants in one
module (paths in the backend's file source - the backend tests scan for them). `Demo::file`
caches bytes by name in an `Rc<RefCell<HashMap>>`; `Demo::size` asks for the source's list
once and keeps every file's length.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/files.rs
/// The file names the pages use (paths in the backend's file source).
pub mod names {
    /// Kenney's space sprite sheet (CC0).
    pub const SHEET_PNG: &str = "Kenney/space-shooter-remastered/Spritesheet/sheet.png";
    /// Its texture atlas (the Kenney XML form).
    pub const SHEET_XML: &str = "Kenney/space-shooter-remastered/Spritesheet/sheet.xml";
    /// A short sound (CC0).
    pub const ZAP_OGG: &str = "Kenney/space-shooter-remastered/Bonus/sfx_zap.ogg";
    /// Another short sound (CC0).
    pub const SHIELD_UP_OGG: &str = "Kenney/space-shooter-remastered/Bonus/sfx_shieldUp.ogg";
    /// Another short sound (CC0).
    pub const SHIELD_DOWN_OGG: &str = "Kenney/space-shooter-remastered/Bonus/sfx_shieldDown.ogg";
    /// The demo's font (Roboto, SIL Open Font License; its licence file is beside it in the source).
    pub const ROBOTO_TTF: &str = "Fonts/Roboto/Roboto-Regular.ttf";
    /// A music track (the repository's own work, streamed).
    pub const MUSIC_A_OGG: &str = "Music/a-signal-from-the-helicopter.ogg";
    /// A second music track (the repository's own work, streamed).
    pub const MUSIC_B_OGG: &str = "Music/out-of-the-flood.ogg";
}

/// A file's bytes, or the error's message.
pub async fn bytes(name: &str) -> Result<Vec<u8>, String> {
    game_engine_demo::bytes(name).await.map_err(|e| format!("{name}: {}", e.message()))
}

/// The source's list of files (names, sizes, ETags).
pub async fn list() -> Result<Vec<FileSourceEntry>, String> {
    game_engine_demo::list().await.map_err(|e| format!("the file list: {}", e.message()))
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/demo.rs
    /// A file's bytes, fetched once.
    pub async fn file(&self, name: &str) -> Result<Rc<Vec<u8>>, String> {
        if let Some(b) = self.cache.borrow().get(name) {
            return Ok(b.clone());
        }
        let bytes = Rc::new(files::bytes(name).await?);
        self.cache.borrow_mut().insert(name.to_string(), bytes.clone());
        Ok(bytes)
    }

    /// A file's size, from the source's list (asked once).
    pub async fn size(&self, name: &str) -> Result<u64, String> {
        if self.sizes.borrow().is_empty() {
            let list = files::list().await?;
            let mut sizes = self.sizes.borrow_mut();
            for f in list {
                sizes.insert(f.name, f.length);
            }
        }
        self.sizes.borrow().get(name).copied().ok_or_else(|| format!("{name} is not in the file source"))
    }
```

**Watch for.** The list gives each file's size, which a streamed music file needs (see "Stream music
from the backend in parts as it plays" in BLUEPRINTS-GameSoundAndMusic.md).

**See also.** "Fetch every game file through the generated file-source client" (two file sources
and no cache).

### Fetch every game file through the generated file-source client

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/files.rs, CodeBrix.WebPlatform.GameEngine/samples/CardsAndDiceDemo/frontend/src/files.rs

**When you want this.** The game's art and fonts, and an add-on's artwork, are
served by the backend as file sources, and you want one place in the frontend
that knows their names and turns the client's errors into readable messages.

**The shape.** The backend declares two file sources with
`[assembly: WireFileSource(..)]`; the build generates one Rust module per
source under `generated::file_sources` (`list()`, `bytes(name)`, `url(name)`,
`stream`, `range`). `files.rs` wraps the few calls the game makes, names the
fixed files with constants, and maps each `ApiError` to a `String` that names
the file. Nothing else in the frontend fetches; the engine and the CardsAndDice
crate are handed bytes.

**Code.**

The backend's half:

```csharp
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/backend/GoddessTempleDiscovery.Api/WireDeclarations.cs
//The game's art and fonts (GoddessTempleDiscovery.Assets), served by the platform below
//api/file-sources/goddess-temple, open to everyone; the generated module is file_sources::goddess_temple.
[assembly: WireFileSource(typeof(GoddessTempleFileSource), FileSourceAccess.AllowAnonymous)]

//The CardsAndDice artwork (the card backs, the dice, the sounds), served below api/file-sources/cards-and-dice,
//open to everyone; the generated module is file_sources::cards_and_dice.
[assembly: WireFileSource(typeof(CardsAndDiceFileSource), FileSourceAccess.AllowAnonymous)]
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/files.rs
//! The game's files, fetched with the GENERATED CLIENT of the backend's two file sources
//! (`[assembly: WireFileSource(..)]` lines in its WireDeclarations.cs): `goddess_temple` (the game's art and fonts)
//! and `cards_and_dice` (the CardsAndDice package's card backs, dice, sounds and catalog). Nothing else fetches:
//! the engine and the CardsAndDice crate are handed bytes.

use crate::generated::file_sources::{cards_and_dice, goddess_temple, FileSourceEntry};

/// The catalog's file name in the CardsAndDice source.
pub const CATALOG: &str = "catalog.json";
/// The Noto Sans Cuneiform font's file name in the game's source (THE CUNEIFORM SWITCH: the backend embeds it; the card
/// faces set their cuneiform line only when it is listed).
pub const CUNEIFORM_FONT: &str = "fonts/noto-sans-cuneiform/NotoSansCuneiform-Regular.ttf";
/// Merriweather Regular.
pub const MERRIWEATHER_REGULAR: &str = "fonts/merriweather/Merriweather-Regular.ttf";
/// Merriweather Bold.
pub const MERRIWEATHER_BOLD: &str = "fonts/merriweather/Merriweather-Bold.ttf";
/// Merriweather Italic.
pub const MERRIWEATHER_ITALIC: &str = "fonts/merriweather/Merriweather-Italic.ttf";

/// A CardsAndDice file's bytes by its catalog key, or the error's message.
pub async fn cards_bytes(key: String) -> Result<Vec<u8>, String> {
    cards_and_dice::bytes(&key).await.map_err(|e| format!("{key}: {}", e.message()))
}

/// A file of the game's own source.
pub async fn game_bytes(name: &str) -> Result<Vec<u8>, String> {
    goddess_temple::bytes(name).await.map_err(|e| format!("{name}: {}", e.message()))
}

/// A file of the game's own source as text.
pub async fn game_text(name: &str) -> Result<String, String> {
    String::from_utf8(game_bytes(name).await?).map_err(|_| format!("{name} is not UTF-8 text"))
}

/// The game source's list of files.
pub async fn game_list() -> Result<Vec<FileSourceEntry>, String> {
    goddess_temple::list().await.map_err(|e| format!("the list of the game's files: {}", e.message()))
}

/// The address of a file of the game's own source (an art picture, for an `<img>`).
pub fn game_url(name: &str) -> String {
    goddess_temple::url(name)
}

/// The CardsAndDice catalog's text.
pub async fn catalog_text() -> Result<String, String> {
    String::from_utf8(cards_bytes(CATALOG.to_string()).await?).map_err(|_| "catalog.json is not UTF-8 text".to_string())
}
```

**Watch for.**
- `game_url(name)` gives an address for an `<img src>` (the gallery shows the
  art straight from the backend); `bytes(name)` reads the whole file.
- `cards_bytes` takes an owned `String` because the CardsAndDice store calls
  it as a fetch closure (`artwork.load(&keys, files::cards_bytes)`,
  `load_table_sounds(.., files::cards_bytes)`).
- The backend compresses whole-file answers of compressible types (SVG,
  fonts, the lists) as they are sent (MAINTAINER-README, THE FILE SOURCES).

### Keep one asset manifest that the frontend loads and the backend serves

**When you want this.** Dozens of pictures, fonts, sounds and music tracks,
each with a key the game code uses and a path the backend serves. You want one
list, so that the loader, the painters, the sound table and the backend can
never disagree about a name.

**The shape.** A module in the browser-free game crate declares `const`
arrays of small structs: atlases (key, PNG path, XML path, sheet size), and
files (key, path) grouped by kind - pictures, fonts, sounds, music - plus the
licence files that sit beside the packs. Paths are relative to the backend's
assets folder, which is also the file source's file name. The frontend's
loader iterates the arrays; tests on both sides check the folder against them.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/assets/manifest.rs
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
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/assets/manifest.rs
/// The two font faces.
pub const FONTS: [FileAsset; 2] = [
    file("kenney:space-shooter-remastered/Bonus/kenvector_future", "Kenney/space-shooter-remastered/Bonus/kenvector_future.ttf"),
    file(
        "kenney:space-shooter-remastered/Bonus/kenvector_future_thin",
        "Kenney/space-shooter-remastered/Bonus/kenvector_future_thin.ttf",
    ),
];
```

```rust
// Adapted from CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/assets/manifest.rs
/// The ten music tracks (Ogg/Vorbis, 48 kHz stereo, each about ten minutes), streamed. Which
/// track plays when is [`crate::audio::music_table`]'s business.
pub const MUSIC: [FileAsset; 10] = [
    file("music:a-signal-from-the-helicopter", "Music/a-signal-from-the-helicopter.ogg"),
    file("music:a-way-through-the-smoke", "Music/a-way-through-the-smoke.ogg"),
    // ...
];

/// Kenney's licence text of each pack, beside its files (not loaded by the game).
pub const LICENCE_FILES: [&str; 5] = [
    "Kenney/space-shooter-remastered/license.txt",
    // ...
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
```

The module comment is the contract for the loader:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/assets/manifest.rs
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
```

**Watch for.**
- Keys follow one convention (`kenney:<pack>/<path without extension>`,
  `music:<name>`), and are constants in the keys module, so the painters and
  the sound table never spell a key twice.
- ADDING A FILE: put it in the backend's folder AND in the manifest; the game
  crate's tests and the Assets tests fail until both agree
  (MAINTAINER-README, THE ASSETS).
- The sheet size is in the manifest so the loader can check the decoded PNG,
  and a test checks it against the PNG header.

**See also.** "Test the manifest against the backend's asset folder from cargo
test" in BLUEPRINTS-TestingGames-RulesAndBackendTests.md; "Serve every game file from one file
source on disk" in BLUEPRINTS-ApplicationAndBuild-BackendAssetsAndBuild.md. The sample's
MAINTAINER-README, THE ASSET MANIFEST.

### Switch a feature on only when the backend lists its file

**When you want this.** An optional asset (here a cuneiform font) may or may
not be deployed; the game should use it when it is there and quietly leave
the feature out when it is not, with no configuration flag to keep in step.

**The shape.** The loader reads the file source's list first and sets
`has_cuneiform` when the font's file name is in it. Only then is the font
fetched and the cuneiform `VectorText` made (with the Latin face as its
fallback); the card composer is given `Option<VectorText>` and leaves the
line out for `None`. The backend has the same switch on its side.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/assets.rs
    set(0.01, "Reading the list of the game's files…");
    let list = files::game_list().await?;
    let has_cuneiform = list.iter().any(|f| f.name == files::CUNEIFORM_FONT);
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/assets.rs
    let cuneiform = if has_cuneiform {
        let (_, c) = font(files::CUNEIFORM_FONT).await?;
        Some(VectorText::with_fallback(c, VectorText::new(regular.clone())))
    } else {
        None
    };
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/composer.rs
//! THE CUNEIFORM SWITCH: the composer is given the cuneiform face or not. The web sample carries the font, so it is
//! given; without it (a backend whose files lack the Noto Sans Cuneiform font) the cuneiform line is LEFT OUT and the
//! card text starts where it would have started without one; the inspector still prints the reading.
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/composer.rs
    fn body(&self, face: &mut Face, cuneiform: &str, text: &str) {
        let mut y = TEXT_TOP + 3.0;
        if let Some(cuneiform_face) = self.cuneiform.as_ref().filter(|_| !cuneiform.trim().is_empty()) {
            let mut size = 12f32;
            while size > 6.0 && cuneiform_face.measure(cuneiform, size, 0.0) > PLATE_INNER_WIDTH {
                size -= 0.5;
            }
            y += size;
            face.body.push_str(&path(&cuneiform_face.centred_path_data(cuneiform.trim(), size, WIDTH as f32 / 2.0, y, 0.0), palette::GOLD_DEEP, "cuneiform"));
            y += 3.0;
        }
```

**Watch for.** The credits pane also reads the switch
(`screens::credit_items(has_cuneiform)`), so the credits never name a font the
deployment does not carry.

## Loading screens and progress

### Show a loading screen with file and byte progress before the canvas

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src (its pages load through the engine's asset loader)

**When you want this.** The game needs megabytes of pictures, fonts and sounds
before it can draw its first frame. The player should see what is loading and
how far it is, and a failure should say which file could not be loaded.

**The shape.** A `LoadStage` enum is the page's one signal: listing,
downloading (files and bytes), preparing (handing files to the game), ready,
or failed with a message. The game area starts the loading in `use_future`
and passes a closure that sets the signal; the area renders the loading
screen, the canvas, or an alert from the current stage. A Dioxus `progress`
element shows bytes during the download and steps while preparing.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/loading.rs
/// Where the loading stands (what the loading screen shows).
#[derive(Clone, Debug, PartialEq)]
pub enum LoadStage {
    /// Asking the backend for the list of the game's files.
    Listing,
    /// Downloading: files done of all, bytes received of all.
    Downloading {
        /// Files finished.
        done: usize,
        /// Files in all.
        total: usize,
        /// Bytes received.
        bytes: u64,
        /// Bytes in all (from the source's list).
        expected: u64,
    },
    /// Handing the files to the game: steps done of all.
    Preparing {
        /// Steps finished.
        done: usize,
        /// Steps in all.
        total: usize,
        /// What is being prepared.
        what: String,
    },
    /// Everything is in: the canvas shows the game.
    Ready,
    /// Something could not be loaded (the message says what).
    Failed(String),
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/game_page.rs
    let mut stage = use_signal(|| LoadStage::Listing);
    {
        let host = host.clone();
        use_future(move || {
            let host = host.clone();
            async move {
                match loading::load_all(host.clone(), |s| stage.set(s)).await {
                    Ok(summary) => {
                        stage.set(LoadStage::Ready);
                        if let Some(phase) = mode {
                            spawn(selftest::run(phase, host, summary));
                        }
                    }
                    Err(message) => {
                        crate::web::console_log(&format!("BrixInvaders: loading failed: {message}"));
                        if let Some(phase) = mode {
                            spawn(selftest::run_after_failed_load(phase, message.clone()));
                        }
                        stage.set(LoadStage::Failed(message));
                    }
                }
            }
        });
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/game_page.rs
        LoadStage::Failed(message) => rsx! {
            div { role: "alert", class: "mx-auto mt-24 max-w-xl rounded-lg border border-red-400/60 bg-slate-900 p-6 text-red-100",
                h2 { class: "text-xl font-semibold", "The game could not be loaded" }
                p { class: "mt-2 text-sm leading-relaxed", "{message}" }
                p { class: "mt-2 text-sm leading-relaxed", "Reload the page to try again." }
            }
        },
        other => rsx! { LoadingScreen { stage: other } },
    }
}

/// The loading screen: the game's name, what is loading and how far it is.
#[component]
fn LoadingScreen(stage: LoadStage) -> Element {
    let (line, value, max) = match &stage {
        LoadStage::Listing => ("Asking for the game's files...".to_string(), 0.0, 1.0),
        LoadStage::Downloading { done, total, bytes, expected } => (
            format!("Downloading the game's files: {done} of {total} ({:.1} of {:.1} MB)", *bytes as f64 / 1_000_000.0, *expected as f64 / 1_000_000.0),
            *bytes as f64,
            (*expected).max(1) as f64,
        ),
        LoadStage::Preparing { done, total, what } => (format!("Preparing {done} of {total}: {what}"), *done as f64, (*total).max(1) as f64),
        _ => (String::new(), 1.0, 1.0),
    };
    rsx! {
        div { id: "loading", class: "flex h-full w-full flex-col items-center justify-center gap-4",
            h1 { class: "text-4xl font-semibold tracking-widest text-sky-300", "BRIXINVADERS" }
            p { class: "text-sm text-slate-300", "{line}" }
            progress { class: "h-2 w-80 accent-sky-400", value: "{value}", max: "{max}" }
        }
    }
}
```

**Watch for.**
- The host is made before loading starts (the loader hands bytes to it), but
  the `GameCanvas` appears only at `Ready`; until then nothing draws.
- Guard the progress bar's maximum with `.max(1)` so an empty total does not
  divide by zero.
- The whole loading runs inside the `WebGpuBoundary`, so a browser without
  WebGPU downloads nothing.
- The failed stage is a `role: "alert"` element with the file named in the
  message.

### Load every game file by the asset manifest through the engine's asset loader

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/demo.rs (the engine's asset loader)

**When you want this.** The game's files are served by one backend file source
and named in one manifest in the game crate. You want them downloaded a few at
a time with progress, then each handed to the right place: fonts to the text
facility, atlases decoded and registered, loose pictures registered, sounds
decoded into the audio engine.

**The shape.** The frontend asks the file source's generated `list` for every
file's size, enqueues each manifest download on the engine's `AssetLoader`
with its kind and size, and runs `browser::load_assets` with an `asset_fetch`
closure over the generated `bytes` function. The engine never fetches by
itself: the closure is the only place a request is made. Once everything has
arrived, each file's bytes are taken out of the loader and handed over in
manifest order, with a `breathe()` between heavy steps so the loading screen
can repaint.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/loading.rs
/// Every file the asset loader downloads: (path, kind) - atlases, pictures, fonts and sounds; not the music.
fn downloads() -> Vec<(&'static str, AssetKind)> {
    let mut list = Vec::new();
    for atlas in manifest::ATLASES {
        list.push((atlas.image_path, AssetKind::SpriteAtlas));
        list.push((atlas.xml_path, AssetKind::Document));
    }
    list.extend(manifest::PICTURES.iter().map(|p| (p.path, AssetKind::Image)));
    list.extend(manifest::FONTS.iter().map(|f| (f.path, AssetKind::Font)));
    list.extend(manifest::SOUNDS.iter().map(|s| (s.path, AssetKind::Audio)));
    list
}

/// Runs `f` with the game and its engine (an error while the host is busy, which it is not before the canvas is
/// shown).
fn with_game<R>(host: &GameHost, f: impl FnOnce(&mut brixinvaders_game::BrixInvadersGame, &mut codebrix_gameengine::Engine) -> R) -> Result<R, String> {
    host.with_game(|g: &mut brixinvaders_game::BrixInvadersGame, engine| f(g, engine)).ok_or_else(|| "the game is not ready (the host is busy or the game was not made)".to_string())
}

/// Lets the page draw (the loading screen) between two pieces of work.
async fn breathe() {
    crate::web::sleep_ms(0.0).await;
}

/// Loads everything into `host`, telling `progress` where it stands.
pub async fn load_all(host: GameHost, mut progress: impl FnMut(LoadStage)) -> Result<LoadSummary, String> {
    progress(LoadStage::Listing);
    let sizes = files::sizes().await?;
    let mut summary = LoadSummary::default();

    // 2. Download (the engine's loader: a few at a time, progress after each).
    let wanted = downloads();
    let loader = Rc::new(RefCell::new(AssetLoader::new()));
    let mut expected = 0u64;
    for (path, kind) in &wanted {
        let size = sizes.get(*path).copied().ok_or_else(|| format!("{path} is not served by the backend's file source"))?;
        expected += size;
        loader.borrow_mut().enqueue_sized(path, *kind, Some(size)).map_err(|e| e.to_string())?;
    }
    let fetch = asset_fetch(|request| async move { files::bytes(&request.key).await });
    let total = wanted.len();
    let done = load_assets(loader.clone(), fetch, |p| progress(LoadStage::Downloading { done: p.done + p.failed, total, bytes: p.bytes_received, expected })).await;
    if done.failed > 0 {
        let failures: Vec<String> = loader.borrow().entries().iter().filter_map(|e| match &e.state {
            codebrix_gameengine::assets::AssetLoadState::Failed(message) => Some(format!("{} ({message})", e.key)),
            _ => None,
        }).collect();
        return Err(format!("{} of the game's files could not be downloaded: {}", done.failed, failures.join("; ")));
    }
    summary.bytes = done.bytes_received;
    let take = |path: &str| loader.borrow_mut().take_bytes(path).ok_or_else(|| format!("{path} was downloaded but its bytes are gone"));
```

Then each kind is handed over. Fonts go to the host's text facility under the
manifest key the painters write with; an atlas PNG is decoded with the WebGpu
crate's `decode_png` (straight alpha), checked against the manifest's size,
and its XML read with `TextureAtlas::from_bytes`; sounds are decoded into the
page's audio engine under the key the game's sound table plays:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/loading.rs
    for font in manifest::FONTS {
        tell(format!("font {}", font.path), &mut step);
        host.fonts().add_font(font.key, take(font.path)?).map_err(|e| format!("{}: {e}", font.path))?;
        summary.fonts += 1;
    }

    for atlas in manifest::ATLASES {
        tell(format!("atlas {}", atlas.image_path), &mut step);
        breathe().await;
        let image = decode_png(&take(atlas.image_path)?).map_err(|e| format!("{}: {e}", atlas.image_path))?;
        if (image.width, image.height) != (atlas.width, atlas.height) {
            return Err(format!("{} is {} x {}, the manifest says {} x {}", atlas.image_path, image.width, image.height, atlas.width, atlas.height));
        }
        let xml = TextureAtlas::from_bytes(&take(atlas.xml_path)?).map_err(|e| format!("{}: {e}", atlas.xml_path))?;
        let count = with_game(&host, |game, engine| game.add_atlas(engine, atlas.key, &xml, image.width, image.height, image.rgba))?.map_err(|e| format!("{}: {e}", atlas.key))?;
        summary.atlases += 1;
        summary.atlas_pictures += count;
    }

    for picture in manifest::PICTURES {
        tell(format!("picture {}", picture.path), &mut step);
        breathe().await;
        let image = decode_png(&take(picture.path)?).map_err(|e| format!("{}: {e}", picture.path))?;
        with_game(&host, |game, engine| game.add_picture(engine, picture.key, image.width, image.height, image.rgba))?.map_err(|e| format!("{}: {e}", picture.key))?;
        summary.pictures += 1;
    }

    let audio = host.audio().map(|bridge| bridge.engine());
    for sound in manifest::SOUNDS {
        tell(format!("sound {}", sound.path), &mut step);
        let bytes = take(sound.path)?;
        if let Some(audio) = audio.as_ref() {
            audio.load_sound(sound.key, &bytes, Default::default()).await.map_err(|e| format!("{}: {e}", sound.path))?;
            summary.sounds += 1;
        }
    }
```

The imports name the engine pieces used:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/loading.rs
use brixinvaders_game::assets::manifest;
use codebrix_gameengine::assets::{AssetKind, AssetLoader};
use codebrix_gameengine::browser::codebrix_webgpu::decode_png;
use codebrix_gameengine::browser::{asset_fetch, load_assets, GameHost};
use codebrix_gameengine::tilesheet::atlas::TextureAtlas;
```

**Watch for.**
- A manifest path the backend's list does not have is an error before any
  download starts ("... is not served by the backend's file source").
- `host.with_game` returns `None` while the host is busy (inside a frame); it
  is not busy before the canvas is shown, which is why the hand-over happens
  before `Ready`.
- Sounds are loaded only when the host has an audio bridge
  (`host.audio()`); with `HostAudio::Off` they are skipped.
- `take_bytes` moves the bytes out of the loader, so each file is held once.
- The sizes the list gives are reused for the music streams, which are
  registered, not downloaded.

**See also.** "Keep one asset manifest that the frontend loads and the
backend serves"; "Load a level's files with the asset loader behind a loading
screen"; "Stream music from the backend in parts as it plays" in
BLUEPRINTS-GameSoundAndMusic.md. The AGENT-README sections THE BACKEND SIDE
and the asset loader.

### Load a level's files with the asset loader behind a loading screen

**Also seen in.** selftest/checks_pixels.rs (taking bytes inside the progress callback)

**When you want this.** A level that needs several files before it can start, with a progress bar
while they arrive, a bounded number of fetches at once, and a clear failure.

**The shape.** An `AssetLoader` gets `enqueue(key, AssetKind::..)` for each file and
`set_max_in_flight(n)`. `asset_fetch(|request| async { bytes })` wraps the application's fetch
(the generated client: the engine never fetches). `load_assets(loader, fetch, |progress| ..)`
runs them and calls back with a `LoadProgress`; the callback writes the fraction into the game,
which draws the loading screen. Afterwards `take_bytes(key)` hands each file over.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/pages/platformer.rs
/// Loads the level through the engine's asset loader (the fetches are the generated client's; at most the loader's
/// number at once), showing its progress in the game's loading screen, then imports the map. `slow_ms`: a pause
/// before each file (so a person - or the self-test - sees the loading screen move).
pub async fn load_level(host: &GameHost, slow_ms: f64) -> Result<LoadProgress, String> {
    let loader = Rc::new(RefCell::new(AssetLoader::new()));
    for (key, kind) in [(map_files::TMX, AssetKind::TiledMap), (map_files::TSX, AssetKind::TiledMap), (map_files::PNG, AssetKind::Image), (files::names::ROBOTO_TTF, AssetKind::Font)] {
        loader.borrow_mut().enqueue(key, kind).map_err(|e| e.to_string())?;
    }
    loader.borrow_mut().set_max_in_flight(2);
    let fetch = asset_fetch(move |request| async move {
        if slow_ms > 0.0 {
            web::sleep_ms(slow_ms).await;
        }
        files::bytes(&request.key).await
    });
    let h = host.clone();
    let done = load_assets(loader.clone(), fetch, move |p| {
        h.with_game(|g: &mut Platformer, _| {
            g.progress = p.fraction;
            g.loaded_files = (p.done, p.total);
        });
    })
    .await;
    if done.failed > 0 {
        return Err(format!("{} of {} files failed", done.failed, done.total));
    }
    let take = |k: &str| loader.borrow_mut().take_bytes(k).ok_or_else(|| format!("{k} is missing"));
    let (tmx, tsx, png, font) = (take(map_files::TMX)?, take(map_files::TSX)?, take(map_files::PNG)?, take(files::names::ROBOTO_TTF)?);
    host.fonts().add_font("ui", font).map_err(|e| e.to_string())?;
    let texture = host.load_image("meadow-tiles", &png, None).map_err(|e| e.to_string())?;
    let size = codebrix_gameengine::browser::codebrix_webgpu::decode_image(&png).map(|i| Size::new(i.width as i32, i.height as i32)).map_err(|e| e.to_string())?;
    host.with_game(|g: &mut Platformer, e| g.import(e, &tmx, &tsx, texture, size)).ok_or("the host is busy")?.map_err(|e| e.to_string())?;
    Ok(done)
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/platformer.rs
    fn on_render(&mut self, engine: &mut Engine, _frame: &FrameTime) {
        let l = &mut self.hud;
        l.clear();
        if self.import.is_none() {
            // THE LOADING SCREEN: the asset loader's progress, drawn by the game.
            l.rectangle(160.0, 90.0, 320.0, 180.0, Color::rgb(20, 24, 40), RectangleOptions::default());
            hud::line(l, &format!("Loading the level... {} of {} files", self.loaded_files.0, self.loaded_files.1), 70.0, 80.0, 10.0, Color::WHITE);
            l.rectangle(160.0, 100.0, 182.0, 12.0, Color::rgb(60, 60, 80), RectangleOptions { corner_radius: 3.0, ..RectangleOptions::default() });
            let w = 180.0 * self.progress.clamp(0.0, 1.0) as f32;
            l.rectangle(70.0 + w / 2.0, 100.0, w, 10.0, Color::rgb(90, 200, 120), RectangleOptions { corner_radius: 3.0, ..RectangleOptions::default() });
        } else {
```

**Watch for.**
- The loader is shared as `Rc<RefCell<..>>`; the progress callback may borrow it and take bytes
  as they land (a screen that decodes as it goes) - the self-test checks exactly that.
- `slow_ms` exists only so a person (or the self-test) sees the screen move; a real game drops
  it.
- `decode_image` (WebGpu, through the engine's re-export) gives the picture's size for the
  import; `load_image` registers the texture.

### Show a loading pane driven by a progress signal

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/loading.rs

**When you want this.** Loading takes seconds; the player should see a bar, a
line saying what is happening, and the error if something failed - and the
loader should not know about markup.

**The shape.** `LoadProgress` is plain data (fraction, line, error). The
loader takes the `Signal<LoadProgress>` and sets it through a small closure;
the root's `start_page` writes the error into the same signal when loading
fails. `LoadingPane` reads it and draws the bar as a width percentage.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/assets.rs
/// How far loading got (the loading pane's bar).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LoadProgress {
    /// 0 to 1.
    pub fraction: f64,
    /// What is happening.
    pub line: String,
    /// The error that stopped it.
    pub error: Option<String>,
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/assets.rs
pub async fn load(host: codebrix_gameengine::browser::GameHost, artwork: CardsArtwork, mut progress: Signal<LoadProgress>) -> Result<Rc<Assets>, String> {
    let started_ms = web::now_ms();
    let mut set = move |fraction: f64, line: &str| progress.set(LoadProgress { fraction, line: line.to_string(), error: None });
    set(0.01, "Reading the list of the game's files…");
    let list = files::game_list().await?;
    let has_cuneiform = list.iter().any(|f| f.name == files::CUNEIFORM_FONT);

```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/panes.rs
#[component]
pub fn LoadingPane() -> Element {
    let ui = use_context::<Ui>();
    let p = ui.loading.read().clone();
    let width = (p.fraction.clamp(0.0, 1.0) * 100.0).round();
    rsx! {
        div { id: "pane-loading", class: COVER,
            div { class: "{PANEL} max-w-xl items-center gap-4",
                Corners {}
                div { class: "text-3xl font-bold text-[#EDE6D6]", "{screens::WORDMARK}" }
                div { class: "h-3 w-full border border-[#A8761F] bg-[#2A4B8D]/60",
                    div { id: "loading-bar", class: "h-full bg-[#D9A441]", width: "{width}%" }
                }
                div { id: "loading-line", class: "text-sm italic text-[#A9A089]", "{p.line}" }
                if let Some(e) = p.error {
                    div { id: "loading-error", class: "text-sm text-[#B8322A]", "{e}" }
                }
            }
        }
    }
}
```

**Watch for.** The ids `loading-bar`, `loading-line` and `loading-error` are
there for the self-test and for browser tests to read the page.

### Fetch many files in parallel lanes and report progress every frame

**When you want this.** A few hundred small files must arrive before the game
can start, and you want both speed (several requests in flight) and a bar that
moves smoothly.

**The shape.** The file list is split round-robin into six lanes; each lane is
a `spawn`ed task that fetches its files one after another into a shared
`Rc<RefCell<BTreeMap>>` (failures into a shared `Vec`). The loader itself
loops once per animation frame, counts what arrived, sets the progress
signal, and stops when every file is accounted for. The first failure stops
loading with its message.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/assets.rs
    // Every art picture, a few fetches at a time.
    let art_files: Vec<String> = list.iter().map(|f| f.name.clone()).filter(|n| n.starts_with("art/") && n.ends_with(".svg")).collect();
    let fetched: Rc<RefCell<BTreeMap<String, String>>> = Rc::new(RefCell::new(BTreeMap::new()));
    let failed: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let lanes = 6usize;
    let total = art_files.len();
    for lane in 0..lanes {
        let mine: Vec<String> = art_files.iter().skip(lane).step_by(lanes).cloned().collect();
        let (fetched, failed) = (fetched.clone(), failed.clone());
        spawn(async move {
            for name in mine {
                match files::game_text(&name).await {
                    Ok(t) => {
                        fetched.borrow_mut().insert(name, t);
                    }
                    Err(e) => failed.borrow_mut().push(e),
                }
            }
        });
    }
    loop {
        let done = fetched.borrow().len() + failed.borrow().len();
        set(0.05 + 0.25 * done as f64 / total.max(1) as f64, &format!("Fetching the art… {done} of {total}"));
        if done >= total {
            break;
        }
        web::next_frame().await;
    }
    if let Some(e) = failed.borrow().first() {
        return Err(format!("the art: {e}"));
    }
```

**Watch for.** `spawn` here is Dioxus's: the tasks belong to the component
scope that is running the loader.

### Compose many pictures within a time budget per animation frame

**When you want this.** Hundreds of SVG card faces must be built and read
before the title shows; doing it in one go would freeze the page and the bar.

**The shape.** The loader keeps an index into the job list. Each pass works
until 12 ms of the frame are spent, then updates the progress signal and
awaits the next animation frame. Each composed face is handed to the
CardsAndDice store with `add_svg`, and the store's reading report for that
document is collected; oversized faces are collected too. The self-test later
asserts that the problem list is empty.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/assets.rs
    // THE CARD FACES, composed and read a few at a time within a budget per frame.
    let svg_of: Rc<BTreeMap<String, String>> = Rc::new(art.iter().map(|(k, a)| (k.clone(), a.svg.clone())).collect());
    let source = {
        let svg_of = svg_of.clone();
        move |key: &str| svg_of.get(key).cloned()
    };
    let mut composer = CardFaceComposer::new(fonts.bold.clone(), fonts.regular.clone(), fonts.cuneiform.clone(), Box::new(source));
    let jobs = all_face_jobs();
    let mut faces = Vec::new();
    let mut face_problems = Vec::new();
    let mut next = 0;
    while next < jobs.len() {
        let frame_start = web::now_ms();
        while next < jobs.len() && web::now_ms() - frame_start < 12.0 {
            let job = jobs[next];
            next += 1;
            let key = job.key();
            let svg = composer.compose(&job);
            if svg.len() >= MAX_BYTES {
                face_problems.push(format!("{key}: {} bytes, over the limit", svg.len()));
            }
            artwork.add_svg(&key, svg.as_bytes()).map_err(|e| format!("{key}: {e}"))?;
            if let Some(report) = artwork.document(&key).map(|d| d.report()) {
                for line in report {
                    face_problems.push(format!("{key}: {line}"));
                }
            }
            faces.push((key, svg.len()));
        }
        set(0.35 + 0.55 * next as f64 / jobs.len() as f64, &format!("Composing the card faces… {next} of {}", jobs.len()));
        web::next_frame().await;
    }
    let faces_ms = web::now_ms();
```

**Watch for.**
- The budget is measured with `performance.now()` (`web::now_ms`), not the
  engine's clock, because the engine has not started yet.
- `add_svg` reads the document at once; the GPU texture is drawn later, a few
  per frame, when the table first needs it (see "Prepare a new game's first
  cards before dealing them" in BLUEPRINTS-CardsAndDice.md).

## Settings in local storage

### Keep settings and high scores in local storage behind the game crate's storage seam

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/storage.rs

**When you want this.** The game has settings and per-difficulty high scores,
the engine stores nothing, and the backend should keep nothing either. The
browser's local storage is the store - but a browser can refuse it (a private
window, blocked site data, a full quota), and reaching it then throws.

**The shape.** The browser-free game crate declares a two-method
`GameStorage` trait (read a key, write a key) and does all its own
serialization to plain text. The frontend implements it over `web_sys`'s
`Storage`, reaching local storage afresh at every access and turning every
refusal into "nothing stored" or a failed write. The page hands a boxed
`LocalStorage` to the game when it makes it.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/storage.rs
use brixinvaders_game::persistence::GameStorage;

/// The prefix of every key the game stores.
pub const KEY_PREFIX: &str = "BrixInvaders.";

/// The browser's local storage, reached afresh at every access.
#[derive(Clone, Copy, Debug, Default)]
pub struct LocalStorage;

impl LocalStorage {
    /// The page's local storage, or None when the browser refuses it (the call throws or answers null).
    fn storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok().flatten()
    }

    /// Whether the browser lets the page use local storage at all.
    pub fn is_available() -> bool {
        LocalStorage::storage().is_some()
    }

    /// The stored text of a key, read straight from the browser (the self-test's check).
    pub fn raw(key: &str) -> Option<String> {
        LocalStorage::storage()?.get_item(key).ok().flatten()
    }

    /// Every stored key that starts with [`KEY_PREFIX`].
    pub fn game_keys() -> Vec<String> {
        let Some(storage) = LocalStorage::storage() else { return Vec::new() };
        let count = storage.length().unwrap_or(0);
        let mut keys: Vec<String> = (0..count).filter_map(|i| storage.key(i).ok().flatten()).filter(|k| k.starts_with(KEY_PREFIX)).collect();
        keys.sort();
        keys
    }

    /// Removes every key of the game (the self-test starts from an empty store); returns how many went.
    pub fn clear_game_keys() -> usize {
        let Some(storage) = LocalStorage::storage() else { return 0 };
        LocalStorage::game_keys().into_iter().filter(|k| storage.remove_item(k).is_ok()).count()
    }
}

impl GameStorage for LocalStorage {
    fn read(&self, key: &str) -> Option<String> {
        LocalStorage::raw(key)
    }

    fn write(&mut self, key: &str, value: &str) -> bool {
        LocalStorage::storage().map(|s| s.set_item(key, value).is_ok()).unwrap_or(false)
    }
}
```

The frontend's Cargo.toml turns on the `Storage` and `Window` features of
`web-sys` for this. GoddessTempleDiscovery has the same type over its own
`KeyValueStore` seam, and its module documentation states the rule for every
access:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/storage.rs
//! THE GAME'S STORAGE: the game crate's key/value seam over the browser's LOCAL STORAGE (the settings and the last
//! setup, under the `GoddessTempleDiscovery.*` keys). The engine keeps
//! nothing; this sample keeps these in the browser.
//!
//! EVERY ACCESS IS GUARDED: a browser can refuse local storage (a private window, blocked site data, a full quota),
//! and reaching it then throws. A refused read is "nothing stored" (`None`), a refused write is `false`; the game then
//! starts from its defaults and keeps nothing between visits. Nothing here panics.
```

**Watch for.**
- `local_storage()` returns `Result<Option<Storage>>`: both the error and the
  `None` mean "refused"; `.ok().flatten()` folds them into one `None`.
- Nothing here panics; the game starts from its defaults and says so once in
  its log when storage is refused (see "Persist settings and high scores as
  plain text through a two-method storage trait").
- One key prefix for the whole game makes "clear everything of this game" a
  filter over the keys - the self-test uses it to start from an empty store.
- The MAINTAINER-README lists every key and its text form (LOCAL STORAGE).
- The self-test helpers (`raw`, `game_keys`, `clear_game_keys`) read and
  clear only the game's own keys, so a walkthrough can start from an empty
  store and check what was written without touching any other key the
  page's origin holds.

**See also.** "Keep settings as key/value text behind a storage seam, with
defaults and clamping" (the GoddessTempleDiscovery seam this type fills).

### Persist settings and high scores as plain text through a two-method storage trait

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/storage.rs

**When you want this.** The engine stores nothing. The game wants its
settings, its own extra options and per-difficulty high-score tables to
survive a visit, wherever the store is (browser local storage, memory in a
test, nothing at all), and it must run when the store refuses.

**The shape.** The browser-free game crate declares `GameStorage` (read a key,
write a key, `false` on refusal) and two ready implementations: `NoStorage`
(never there) and `MemoryStorage` (shared between clones, writes can be made
to fail). Everything is turned into `(key, text)` pairs by the rules crate's
functions and read back with defaults for anything missing or unreadable.
`load` reads everything at start-up; `save_settings` returns how many writes
failed; the session logs the first failure once and carries on.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/persistence.rs
/// THE SEAM to a key / value store (the browser's local storage in the sample).
pub trait GameStorage {
    /// The stored text of a key, or `None` (nothing stored, or the store cannot be read).
    fn read(&self, key: &str) -> Option<String>;

    /// Stores the text of a key; `false` when the store refused (full, blocked, unavailable).
    fn write(&mut self, key: &str, value: &str) -> bool;
}

/// A store that is never there: reads give nothing, writes fail. The game must (and does) run
/// with it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NoStorage;

impl GameStorage for NoStorage {
    fn read(&self, _key: &str) -> Option<String> {
        None
    }

    fn write(&mut self, _key: &str, _value: &str) -> bool {
        false
    }
}
```

The game's own options sit beside the rules crate's settings, with the same
text-in, text-out shape and a forgiving reader:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/persistence.rs
impl GameOptions {
    /// The rumble option's key.
    pub const RUMBLE_KEY: &'static str = "BrixInvaders.Rumble";

    /// The options as (key, text) pairs.
    pub fn to_stored_values(&self) -> Vec<(String, String)> {
        vec![(Self::RUMBLE_KEY.to_string(), if self.rumble { "On" } else { "Off" }.to_string())]
    }

    /// Reads the options; anything missing or unreadable is the default.
    pub fn from_stored_values<F: Fn(&str) -> Option<String>>(read: F) -> GameOptions {
        let mut options = GameOptions::default();
        if let Some(text) = read(Self::RUMBLE_KEY) {
            match text.trim().to_ascii_lowercase().as_str() {
                "on" | "true" => options.rumble = true,
                "off" | "false" => options.rumble = false,
                _ => {}
            }
        }
        options
    }
}

/// Everything the game reads at start-up.
#[derive(Clone, Debug, PartialEq)]
pub struct StoredState {
    /// The settings.
    pub settings: GameSettings,
    /// The game's own options.
    pub options: GameOptions,
    /// The high-score tables.
    pub high_scores: HighScoreTable,
}

/// Reads the settings, options and high-score tables (defaults where nothing readable is stored).
pub fn load(storage: &dyn GameStorage) -> StoredState {
    StoredState {
        settings: GameSettings::from_stored_values(|k| storage.read(k)),
        options: GameOptions::from_stored_values(|k| storage.read(k)),
        high_scores: load_high_scores(|k| storage.read(k)),
    }
}

/// Stores the settings and options; returns how many writes failed.
pub fn save_settings(storage: &mut dyn GameStorage, settings: &GameSettings, options: &GameOptions) -> usize {
    settings
        .to_stored_values()
        .into_iter()
        .chain(options.to_stored_values())
        .filter(|(k, v)| !storage.write(k, v))
        .count()
}

/// Stores one difficulty's high-score table; `false` when the write failed.
pub fn save_high_scores(storage: &mut dyn GameStorage, table: &HighScoreTable, difficulty: Difficulty) -> bool {
    let (key, value) = high_score_values(table, difficulty);
    storage.write(&key, &value)
}
```

The session saves at natural points (a new game, a sector cleared, a high
score entered, a setting changed) and says once when the store refuses:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/session/game_session.rs
    fn save_settings(&mut self) {
        let failures = persistence::save_settings(self.storage.as_mut(), &self.settings, &self.options);
        self.note_storage(failures);
    }

    fn save_table(&mut self, difficulty: Difficulty) {
        let ok = persistence::save_high_scores(self.storage.as_mut(), &self.high_scores, difficulty);
        self.note_storage(usize::from(!ok));
    }

    fn note_storage(&mut self, failures: usize) {
        if failures > 0 {
            if self.storage_failures == 0 {
                self.log.write("storage: the browser's storage refused a write - nothing will be kept after this visit");
            }
            self.storage_failures += failures as u64;
        }
    }
```

A test pins the stored text exactly, through a shared in-memory store:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/persistence.rs
    #[test]
    fn settings_options_and_tables_round_trip_through_a_store() {
        let storage = MemoryStorage::new();
        let mut settings = GameSettings::default();
        settings.set_ship_shape(2);
        settings.set_music_volume(0.3);
        settings.record_sector_cleared(Difficulty::Ace, 4);
        let options = GameOptions { rumble: false };
        let mut table = HighScoreTable::new();
        table.insert(Difficulty::Ace, "JER", 48210, 4);
        let mut writer = storage.clone();
        assert_eq!(save_settings(&mut writer, &settings, &options), 0);
        assert!(save_high_scores(&mut writer, &table, Difficulty::Ace));
        let state = load(&storage);
        assert_eq!(state.settings, settings);
        assert_eq!(state.options, options);
        assert_eq!(state.high_scores.entries_for(Difficulty::Ace)[0].name(), "JER");
        assert_eq!(storage.get(GameOptions::RUMBLE_KEY).as_deref(), Some("Off"));
        assert_eq!(storage.get(&storage_keys::high_scores(Difficulty::Ace)).as_deref(), Some("[{\"Name\":\"JER\",\"Score\":48210,\"Sector\":4}]"));
    }
```

**Watch for.**
- The read side takes a closure (`Fn(&str) -> Option<String>`), not the
  trait, so the rules crate's readers need no knowledge of the store.
- Unreadable text reads as the default (`"maybe"` for a flag, `"x"` for a
  number); a bad value never stops the game from starting.
- Save a high-score table the moment the name is entered, so nothing later in
  the run can lose it.
- `MemoryStorage` shares one map between clones (`Rc<RefCell<..>>`): the test
  keeps one clone to read what the game wrote through the other.
- The keys and their text forms are listed in the MAINTAINER-README (LOCAL
  STORAGE); the high-score tables are JSON per difficulty.

**See also.** "Keep settings and high scores in local storage behind the game
crate's storage seam" (the browser side); "Turn stored settings into key and
text pairs and read them back through a closure" (the rules crate's side).

### Turn stored settings into key and text pairs and read them back through a closure

**When you want this.** Your game keeps preferences and records between visits,
and you want the defaults, the ranges and the stored form decided and tested in
the rules crate, while the actual store (the browser's local storage, a test's
map, nothing at all) belongs to the code that has it.

**The shape.** In the rules crate, `storage_keys` holds every key under one
application prefix; `GameSettings` holds the values with clamping setters and
two conversions - `to_stored_values()` gives `(key, text)` pairs, and
`from_stored_values(read)` rebuilds the settings from any `Fn(&str) ->
Option<String>`, treating a missing or unreadable value as its default. In the
game crate a two-method `GameStorage` trait (read text, write text) is the seam;
`load` and `save_settings` connect the two, and the frontend implements the
trait over local storage.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/settings.rs
/// The stored keys. Every key is namespaced `BrixInvaders.*`.
pub mod storage_keys {
    use crate::difficulty::Difficulty;

    /// The application name the values are kept under.
    pub const APP_NAME: &str = "BrixInvaders";

    /// The prefix of every key.
    pub const KEY_PREFIX: &str = "BrixInvaders.";

    /// The chosen ship shape, 0..2.
    pub const SHIP_SHAPE: &str = "BrixInvaders.ShipShape";
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/settings.rs
    /// The key of one difficulty's high-score table.
    pub fn high_scores(difficulty: Difficulty) -> String {
        format!("{HIGH_SCORES_PREFIX}{}", difficulty.name())
    }
```

The setters clamp exactly as a stored value is clamped when read back, so a
value in a `GameSettings` is always valid:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/settings.rs
    /// Sets the master volume (clamped to 0..1, NaN reads as 0, rounded to two decimals).
    pub fn set_master_volume(&mut self, value: f64) {
        self.master_volume = round_volume(value);
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/settings.rs
    /// Reads every value through `read` (key -> stored text, or `None` when nothing is stored).
    /// A missing or unreadable value reads as its default; out-of-range values are clamped as
    /// the setters clamp.
    pub fn from_stored_values<F>(read: F) -> GameSettings
    where
        F: Fn(&str) -> Option<String>,
    {
        let mut settings = GameSettings::default();
        let int = |key: &str| read(key).and_then(|text| text.trim().parse::<i32>().ok());
        let real = |key: &str| read(key).and_then(|text| text.trim().parse::<f64>().ok());
        if let Some(value) = int(storage_keys::SHIP_SHAPE) {
            settings.set_ship_shape(value);
        }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/settings.rs
fn round_volume(value: f64) -> f64 {
    let clamped = if value.is_nan() { 0.0 } else { value.clamp(0.0, 1.0) };
    (clamped * 100.0).round_ties_even() / 100.0
}
```

The game crate's seam is two methods, and loading and saving are plain
functions over it (`GameStorage`, `load` and `save_settings`, shown in
"Persist settings and high scores as plain text through a two-method storage
trait"): `load` passes `|k| storage.read(k)` as the closure.

The rules crate's tests stand in a `HashMap` for the store:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/tests/game_settings_tests.rs
/// A stand-in for the game's storage.
#[derive(Default)]
struct Store(HashMap<String, String>);

impl Store {
    fn save(&mut self, values: Vec<(String, String)>) {
        self.0.extend(values);
    }

    fn read(&self) -> impl Fn(&str) -> Option<String> + '_ {
        |key| self.0.get(key).cloned()
    }
}
```

and feed it text no build would write, to prove it never fails:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/tests/game_settings_tests.rs
    let settings = GameSettings::from_stored_values(store.read());
    assert_eq!(settings.ship_shape(), 0);
    assert_eq!(settings.ship_colour(), 3);
    assert_eq!(settings.difficulty(), Difficulty::Ace);
    assert_eq!(settings.master_volume(), 0.8);
    assert_eq!(settings.music_volume(), 0.0);
    assert_eq!(settings.effects_volume(), 0.46);
```

**Watch for.**
- Store enums by name and parse them case-insensitively (`Difficulty::parse_ignore_case`,
  `GamepadProfile::parse`); an unknown name reads as the default.
- Round a stepped value when you store it: volumes are kept to two decimals, so
  three steps of 0.1 down from 0.6 land exactly on 0.3 (`volume_steps_land_on_whole_tenths`).
- A value that only grows (`record_sector_cleared`) and a value derived from it
  (`unlocked_start_sector`) are rules, so they live here and are tested here;
  the screen machine is handed the derived value.
- A game's own additions stay in the game crate in the same style: the browser
  game's rumble option is `GameOptions` with its own `to_stored_values` and
  `from_stored_values` under the same key prefix.
- The game must run with a store that always fails (`NoStorage` in the game
  crate): every read is "nothing stored", and the session counts failed writes
  and says so once in its log. The MAINTAINER-README's LOCAL STORAGE section
  lists the keys.

**See also.** "Persist settings and high scores as plain text through a
two-method storage trait"; "Keep ranked high-score tables in the rules and
store them as JSON without a JSON crate"; "Let a settings menu model change
stored values and report what changed".

### Keep settings as key/value text behind a storage seam, with defaults and clamping

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/src/storage.rs

**When you want this.** Settings and a remembered setup must survive a reload,
the game crate must stay browser-free and host-testable, and a store that
refuses or holds nonsense must give sensible defaults instead of an error.

**The shape.** The game crate defines `KeyValueStore` (read text by key,
write text and report refusal) and a `MemoryStore` for tests. `Settings::load`
reads each key with a typed helper that falls back to the default and clamps
the range; `Settings::save` writes every key and answers whether all writes
were accepted. Every key starts with the application's prefix. The frontend
loads them once, before the first render, in the root's `use_hook`.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/settings.rs
/// The application name the keys start with.
pub const APP_NAME: &str = "GoddessTempleDiscovery";
/// The prefix of every key.
pub const KEY_PREFIX: &str = "GoddessTempleDiscovery.";
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/settings.rs
/// Where the settings are kept: text by key. A refused read is `None`; a refused write answers false.
pub trait KeyValueStore {
    /// The text stored under a key.
    fn read(&self, key: &str) -> Option<String>;
    /// Stores text under a key; false when the store refused.
    fn write(&mut self, key: &str, value: &str) -> bool;
}

/// A store in memory (tests, and a page whose browser refuses local storage).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MemoryStore {
    /// The stored values.
    pub values: std::collections::BTreeMap<String, String>,
}

impl KeyValueStore for MemoryStore {
    fn read(&self, key: &str) -> Option<String> {
        self.values.get(key).cloned()
    }
    fn write(&mut self, key: &str, value: &str) -> bool {
        self.values.insert(key.to_string(), value.to_string());
        true
    }
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/settings.rs
fn read_bool(store: &dyn KeyValueStore, key: &str, default: bool) -> bool {
    match store.read(key).as_deref().map(str::trim) {
        Some(t) if t.eq_ignore_ascii_case("true") => true,
        Some(t) if t.eq_ignore_ascii_case("false") => false,
        _ => default,
    }
}

fn read_int(store: &dyn KeyValueStore, key: &str, default: i32) -> i32 {
    store.read(key).and_then(|t| t.trim().parse().ok()).unwrap_or(default)
}

impl Settings {
    /// The settings in a store (defaults for what it lacks or refuses), each clamped to its range.
    pub fn load(store: &dyn KeyValueStore) -> Settings {
        let d = Settings::default();
        Settings {
            sound_enabled: read_bool(store, SOUND_ENABLED_KEY, d.sound_enabled),
            reduced_motion: read_bool(store, REDUCED_MOTION_KEY, d.reduced_motion),
            animation_speed: clamp_speed(store.read(ANIMATION_SPEED_KEY).and_then(|t| t.trim().parse().ok()).unwrap_or(d.animation_speed)),
            reveal_computer_discoveries: read_bool(store, REVEAL_COMPUTER_DISCOVERIES_KEY, d.reveal_computer_discoveries),
            human_headlines_auto_dismiss: read_bool(store, HUMAN_HEADLINES_AUTO_DISMISS_KEY, d.human_headlines_auto_dismiss),
            human_headlines_seconds: clamp_headline_seconds(read_int(store, HUMAN_HEADLINES_SECONDS_KEY, d.human_headlines_seconds)),
            computer_headlines_auto_dismiss: read_bool(store, COMPUTER_HEADLINES_AUTO_DISMISS_KEY, d.computer_headlines_auto_dismiss),
            computer_headlines_seconds: clamp_headline_seconds(read_int(store, COMPUTER_HEADLINES_SECONDS_KEY, d.computer_headlines_seconds)),
            turns_per_season: read_int(store, TURNS_PER_SEASON_KEY, d.turns_per_season).clamp(game_rules::MIN_TURNS_PER_SEASON, game_rules::MAX_TURNS_PER_SEASON),
            difficulty: store
                .read(DIFFICULTY_KEY)
                .and_then(|t| Difficulty::ALL.iter().copied().find(|x| x.name().eq_ignore_ascii_case(t.trim())))
                .unwrap_or(Difficulty::Standard),
            last_seats_json: store.read(LAST_SEATS_KEY).unwrap_or_default(),
        }
    }

    /// Writes every setting (clamped; the speed to two decimals); false when the store refused any of them.
    pub fn save(&self, store: &mut dyn KeyValueStore) -> bool {
        let speed = (clamp_speed(self.animation_speed) * 100.0).round() / 100.0;
        let mut ok = true;
        ok &= store.write(SOUND_ENABLED_KEY, &self.sound_enabled.to_string());
        ok &= store.write(REDUCED_MOTION_KEY, &self.reduced_motion.to_string());
        ok &= store.write(ANIMATION_SPEED_KEY, &speed.to_string());
        ok &= store.write(REVEAL_COMPUTER_DISCOVERIES_KEY, &self.reveal_computer_discoveries.to_string());
        ok &= store.write(HUMAN_HEADLINES_AUTO_DISMISS_KEY, &self.human_headlines_auto_dismiss.to_string());
        ok &= store.write(HUMAN_HEADLINES_SECONDS_KEY, &clamp_headline_seconds(self.human_headlines_seconds).to_string());
        ok &= store.write(COMPUTER_HEADLINES_AUTO_DISMISS_KEY, &self.computer_headlines_auto_dismiss.to_string());
        ok &= store.write(COMPUTER_HEADLINES_SECONDS_KEY, &clamp_headline_seconds(self.computer_headlines_seconds).to_string());
        ok &= store.write(TURNS_PER_SEASON_KEY, &self.turns_per_season.clamp(game_rules::MIN_TURNS_PER_SEASON, game_rules::MAX_TURNS_PER_SEASON).to_string());
        ok &= store.write(DIFFICULTY_KEY, self.difficulty.name());
        ok &= store.write(LAST_SEATS_KEY, &self.last_seats_json);
        ok
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/settings.rs
    #[test]
    fn a_refusing_store_gives_the_defaults() {
        struct Refusing;
        impl KeyValueStore for Refusing {
            fn read(&self, _: &str) -> Option<String> {
                None
            }
            fn write(&mut self, _: &str, _: &str) -> bool {
                false
            }
        }
        assert_eq!(Settings::load(&Refusing), Settings::default());
        assert!(!Settings::default().save(&mut Refusing));
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/src/main.rs
    let (settings, first_setup) = use_hook(move || {
        if selftest && web::query_value("selftest").as_deref() != Some("after-reload") {
            // The walkthrough starts from an empty store (it checks what it writes, and what a reload reads back).
            LocalStorage::clear_game_keys();
        }
        let settings = Settings::load(&LocalStorage);
        let setup = Setup::open(&settings.last_seats(), settings.difficulty);
        (settings, setup)
    });
```

**Watch for.**
- Parse booleans case-insensitively and numbers after `trim()`; anything else
  is the default. NaN speeds read as the default too (`clamp_speed`).
- The speed is stored to two decimals so a slider's float noise does not
  churn the store.

### Let a settings menu model change stored values and report what changed

**When you want this.** A settings screen is a list of rows - volumes, a choice
between named options, the defaults for the next game, a destructive reset - and
each change must reach a different part of the game: the mixer, the input
mapping, the next screen machine, the stored tables. You want what each row
means in one tested place and the code that reacts in another.

**The shape.** The screen machine only moves the cursor and emits "adjust row N
by -1/+1" and "activate row N". `SettingsMenu` in the rules crate owns what
each row means: it changes a `GameSettings` (or the high-score table) and
returns a `SettingsChange` saying what kind of change it was. The game session
routes that value - new mixer levels, a rebuilt machine, saving every table -
and the painter asks the menu for each row's label and value text. A game can
add rows of its own after the rules' rows.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/settings.rs
/// What a settings-screen action changed, so the game knows what to apply again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SettingsChange {
    /// Nothing changed.
    None = 0,
    /// A volume changed.
    Volumes = 1,
    /// The gamepad profile changed.
    GamepadProfile = 3,
    /// The default ship or difficulty changed.
    Defaults = 4,
    /// "Reset high scores" is armed: the next confirm clears them.
    ResetArmed = 5,
    /// The high-score tables were cleared.
    HighScoresReset = 6,
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/settings.rs
    /// Confirm on a row. Only "reset high scores" reacts: the first confirm arms it, the second
    /// clears every table of `high_scores` (the game then stores the empty tables).
    pub fn activate(&mut self, row: i32, high_scores: &mut HighScoreTable) -> SettingsChange {
        if row != Self::RESET_HIGH_SCORES_ROW {
            self.reset_armed = false;
            return SettingsChange::None;
        }
        if !self.reset_armed {
            self.reset_armed = true;
            self.reset_done = false;
            return SettingsChange::ResetArmed;
        }
        self.reset_armed = false;
        self.reset_done = true;
        high_scores.clear_all();
        SettingsChange::HighScoresReset
    }
```

The game crate adds its own row after the rules' rows and routes the change:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/session/game_session.rs
/// The settings row the browser game adds after the rules crate's seven: rumble on / off.
pub const RUMBLE_ROW: i32 = SettingsMenu::ROW_COUNT;

/// The settings screen's rows: the rules crate's seven and the rumble row.
pub const SETTINGS_ROW_COUNT: i32 = SettingsMenu::ROW_COUNT + 1;
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/session/game_session.rs
    fn adjust_setting(&mut self, row: i32, delta: i32) {
        if row == RUMBLE_ROW {
            if delta != 0 {
                self.toggle_rumble();
            }
            return;
        }
        let change = self.settings_menu.adjust(row, delta, &mut self.settings);
        self.apply(change);
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-game/src/session/game_session.rs
    fn apply(&mut self, change: SettingsChange) {
        match change {
            SettingsChange::None | SettingsChange::ResetArmed => return,
            SettingsChange::Volumes => {
                let levels = self.volume_levels();
                self.requests.push(SessionRequest::Levels(levels));
            }
            SettingsChange::GamepadProfile => self.log.write(format!("settings: gamepad profile {}", self.settings.gamepad_profile().name())),
            SettingsChange::Defaults => self.rebuild_machine = true,
            SettingsChange::HighScoresReset => {
                for level in Difficulty::ALL {
                    self.save_table(level);
                }
                self.log.write("settings: every high-score table cleared");
            }
```

**Watch for.**
- A destructive row needs an armed state that everything else clears: an adjust,
  a confirm on another row and reopening the screen (`open()`) all disarm it, and
  the row's value text says "Confirm again to clear" while armed.
- Keep the row count in one place: the machine's default count is
  `SettingsMenu::ROW_COUNT` and a test asserts they agree
  (`there_is_one_row_per_setting_in_the_design`); the game passes its own larger
  count when it adds rows.
- The menu takes the settings and the table as `&mut` arguments rather than
  holding them, so it stays a two-boolean value with no references and every
  row is testable with a fresh `GameSettings`.
- The value texts are rules too (`"Ship 2 - orange"`, `"80%"`), pinned by
  `the_rows_show_the_documented_texts`, so the painter never formats a value.

**See also.** "Turn stored settings into key and text pairs and read them back
through a closure"; "Drive the screens with a state machine that hands the
game commands" in BLUEPRINTS-GameRulesCratesAndState.md.

## High scores and other stored records

### Keep ranked high-score tables in the rules and store them as JSON without a JSON crate

**When you want this.** Your game keeps a top-ten table per difficulty in the
browser's local storage, the stored form must be stable, and the rules crate
has no dependencies, so `serde` is not available.

**The shape.** `HighScoreTable` holds one ranked `Vec` per difficulty and owns
the ranking rules: a score of zero never qualifies, an equal score goes below
the earlier one, the eleventh entry is dropped. The settings module writes one
difficulty's entries as a compact JSON array under one key per difficulty, and
reads them with a small private JSON reader that is strict about types and
returns no records at all for anything malformed. Loading goes back through the
table's own `insert`, so a stored table in the wrong order or too long still
loads correctly.

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/scoring.rs
    /// The 0-based rank a score would take, or `None` when it does not make the table (a score of
    /// 0 or less never does).
    pub fn rank_for(&self, difficulty: Difficulty, score: i64) -> Option<usize> {
        if score <= 0 {
            return None;
        }
        let table = &self.tables[difficulty.index()];
        let rank = table.iter().take_while(|entry| entry.score >= score).count();
        (rank < Self::MAX_ENTRIES).then_some(rank)
    }

    /// True when the score makes the table.
    pub fn qualifies(&self, difficulty: Difficulty, score: i64) -> bool {
        self.rank_for(difficulty, score).is_some()
    }

    /// Inserts a score, dropping the 11th entry. Returns the 0-based rank taken, or `None` when
    /// the score did not qualify.
    pub fn insert(&mut self, difficulty: Difficulty, name: &str, score: i64, sector: i32) -> Option<usize> {
        let rank = self.rank_for(difficulty, score)?;
        let table = &mut self.tables[difficulty.index()];
        table.insert(rank, HighScoreEntry::new(name, score, sector));
        table.truncate(Self::MAX_ENTRIES);
        Some(rank)
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/settings.rs
/// The stored JSON form of high-score entries: an array of
/// `{"Name":"JER","Score":48210,"Sector":4}` objects, no white space.
pub fn high_scores_to_json(entries: &[HighScoreEntry]) -> String {
    let records: Vec<String> = entries
        .iter()
        .map(|entry| {
            format!("{{\"Name\":{},\"Score\":{},\"Sector\":{}}}", json::quote(entry.name()), entry.score(), entry.sector())
        })
        .collect();
    format!("[{}]", records.join(","))
}

/// Reads the stored JSON form. Anything malformed (not JSON, not an array, a property of the
/// wrong type, a number that is not a whole number in range) yields no records at all; null
/// elements and records with a score of 0 or less are left out.
pub fn high_scores_from_json(text: &str) -> Vec<HighScoreRecord> {
    if text.trim().is_empty() {
        return Vec::new();
    }
    json::parse(text).and_then(|value| records_of(&value)).unwrap_or_default()
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/settings.rs
/// Reads every difficulty's table through `read` (key -> stored JSON, or `None`). Malformed
/// stored data reads as an empty table for that difficulty.
pub fn load_high_scores<F>(read: F) -> HighScoreTable
where
    F: Fn(&str) -> Option<String>,
{
    let mut table = HighScoreTable::new();
    for level in Difficulty::ALL {
        let stored = read(&storage_keys::high_scores(level)).unwrap_or_else(|| "[]".to_string());
        for record in high_scores_from_json(&stored) {
            table.insert(level, &record.name, record.score, record.sector);
        }
    }
    table
}

/// One difficulty's table as its (key, JSON) pair, ready to store.
pub fn high_score_values(table: &HighScoreTable, difficulty: Difficulty) -> (String, String) {
    (storage_keys::high_scores(difficulty), high_scores_to_json(table.entries_for(difficulty)))
}
```

The reader keeps numbers as text so it can refuse a fraction or an exponent
where a whole number is expected, and it limits nesting depth:

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/settings.rs
    /// A number property read as a whole number: integer text only (no fraction, no exponent)
    /// that fits the type.
    pub(super) fn whole_number<T: std::str::FromStr>(value: &Value) -> Option<T> {
        match value {
            Value::Number(text) if !text.contains(['.', 'e', 'E']) => text.parse::<T>().ok(),
            _ => None,
        }
    }
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/tests/high_score_json_tests.rs
#[test]
fn a_wrongly_typed_property_spoils_the_whole_array() {
    for json in [
        "[{\"Name\":\"A\",\"Score\":\"5\",\"Sector\":1}]",
        "[{\"Name\":\"A\",\"Score\":5.5,\"Sector\":1}]",
        "[{\"Name\":\"A\",\"Score\":5e2,\"Sector\":1}]",
        "[{\"Name\":7,\"Score\":5,\"Sector\":1}]",
        "[{\"Name\":\"A\",\"Score\":5,\"Sector\":99999999999}]",
        "[{\"Name\":\"A\",\"Score\":null,\"Sector\":1}]",
        "[{\"Name\":\"OK\",\"Score\":5,\"Sector\":1}, 3]",
    ] {
        assert!(high_scores_from_json(json).is_empty(), "{json}");
    }
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders/frontend/crates/brixinvaders-rules/src/tests/high_score_json_tests.rs
#[test]
fn deeply_nested_documents_are_refused_without_harm() {
    let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
    assert!(high_scores_from_json(&deep).is_empty());
}
```

**Watch for.**
- Separate the stored record (`HighScoreRecord`, plain public fields, the JSON
  shape) from the domain entry (`HighScoreEntry`, normalised name, read through
  getters). The record is what a test pins byte for byte; the entry is what the
  rules rank.
- One key per difficulty means a malformed value spoils one table, not all four
  (`malformed_stored_tables_read_as_empty_tables_for_that_difficulty_only`).
- Save a table the moment a score is entered; the game session does, so a page
  closed later in the visit cannot lose it.
- The table also converts to and from plain text lines
  (`Difficulty|Name|Score|Sector`, `to_lines` / `from_lines`); the tests use
  that form to compare whole tables.
- A hand-written reader is worth it only for a small, fixed shape. Keep it
  private to the module (`mod json` is not `pub`) so nothing else starts to
  depend on it.

### Keep a list of records in one storage key as JSON

**When you want this.** A small list (the last game's seats) belongs in the
same key/value store, and the browser-free crate should not need serde for it.

**The shape.** The list is written by hand as a JSON array, each string value
escaped through the engine's own `json::JsonValue::String(..).to_json_string()`,
and read back with `codebrix_gameengine::json::parse`. Anything malformed reads
as an empty list.

**Code.**

```rust
// Adapted from CodeBrix.WebPlatform.GameEngine/samples/GoddessTempleDiscovery/frontend/crates/goddesstemplediscovery-game/src/settings.rs
fn json_string(text: &str) -> String {
    JsonValue::String(text.to_string()).to_json_string()
}

/// The seats as a JSON array (...).
pub fn seats_to_json(seats: &[SeatRecord]) -> String {
    let items: Vec<String> = seats
        .iter()
        .map(|s| {
            format!(
                "{{\"TeamName\":{},\"TeamProfileId\":{},\"EmblemProfileId\":{},\"IsComputer\":{},\"Temperament\":{}}}",
                json_string(&s.team_name),
                json_string(&s.team_profile_id),
                json_string(&s.emblem_profile_id),
                s.is_computer,
                json_string(&s.temperament)
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

/// The seats of a JSON array; anything malformed reads as none.
pub fn seats_from_json(text: &str) -> Vec<SeatRecord> {
    if text.trim().is_empty() {
        return Vec::new();
    }
    let Ok(value) = json::parse(text) else { return Vec::new() };
    let Some(items) = value.as_array() else { return Vec::new() };
    let mut seats = Vec::new();
    for item in items {
        if item.as_object().is_none() {
            if item.is_null() {
                continue;
            }
            return Vec::new();
        }
        let text = |k: &str| item.get(k).and_then(|v| v.as_str()).unwrap_or_default().to_string();
        seats.push(SeatRecord {
            team_name: text("TeamName"),
            team_profile_id: text("TeamProfileId"),
            emblem_profile_id: text("EmblemProfileId"),
            is_computer: item.get("IsComputer").and_then(|v| v.as_bool()).unwrap_or(false),
            temperament: text("Temperament"),
        });
    }
    seats
}
```

**Watch for.**
- The property names are fixed PascalCase strings (`TeamName`, `IsComputer`)
  written by hand on both sides; a renamed field in `SeatRecord` does not
  change the stored form.
- A `null` item is skipped, but any other item that is not an object spoils
  the whole list, so a damaged value never yields half a setup.

**See also.** "Keep settings as key/value text behind a storage seam, with
defaults and clamping" (the store the list lives in); "Keep ranked
high-score tables in the rules and store them as JSON without a JSON crate"
(the same need met with a reader of the rules crate's own).

## Saving a running game

### Save a running game into plain data with public getters only

**Also seen in.** CodeBrix.WebPlatform.GameEngine/samples/BrixInvaders (settings and high scores in local storage)

**When you want this.** Save and continue. The engine stores nothing and has no save or load;
every piece of its state is readable through its public API, so the game reads what IT needs
into a struct of its own - and decides where that lives (local storage, a backend).

**The shape.** A `SavedWorld` struct of plain values (tiles, the runner's position, velocity,
acceleration, frame and animation, camera and zoom, a timer, a value-bag entry, the game's
counters, the engine's time). `save(game, engine)` reads them through getters and fields.
The value bag holds the game's own typed values (`ValueKey<f32>`).

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/save_restore.rs
/// The value-bag entry the demo keeps (a "best distance" a game might store).
pub fn best_key() -> ValueKey<f32> {
    ValueKey::new("best-distance")
}

/// One saved tile.
#[derive(Clone, Debug, PartialEq)]
pub struct SavedTile {
    /// Column.
    pub column: i32,
    /// Row.
    pub row: i32,
    /// Its picture.
    pub frame: Option<FrameRef>,
    /// Its collision type.
    pub collision: TileCollisionType,
}

/// The whole save (plain data of the page's own).
#[derive(Clone, Debug, PartialEq)]
pub struct SavedWorld {
    /// The ground layer's tiles that hold something.
    pub ground: Vec<SavedTile>,
    /// The runner's grid position.
    pub position: Vector2,
    /// Its velocity.
    pub velocity: Vector2,
    /// Its acceleration (gravity).
    pub acceleration: Vector2,
    /// Its frame.
    pub frame: FrameRef,
    /// Its animation's frame index and time in that frame.
    pub animation: (usize, f64),
    /// The camera's position (world px) and the view's zoom.
    pub camera: (Vector2, f32),
    /// Whether the collision boxes show.
    pub boxes: bool,
    /// The "drain" timer's elapsed seconds and ticks.
    pub timer: Option<(f64, u64)>,
    /// The value-bag entry.
    pub best: f32,
    /// The game's own counters (jumps, coins).
    pub counters: (u32, u32),
    /// The engine's time.
    pub time: f64,
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/save_restore.rs
/// Reads the state (public getters and fields only).
pub fn save(game: &ScenesGame, engine: &Engine) -> Option<SavedWorld> {
    let world = game.world?;
    let m = &engine.managers;
    let layer = m.scenes.layer(world.ground)?;
    let mut ground = Vec::new();
    for c in 0..scenes::COLUMNS {
        for r in 0..scenes::ROWS {
            if let Some(t) = layer.tile(c, r) {
                if t.frame.is_some() || t.collision_type != TileCollisionType::None {
                    ground.push(SavedTile { column: c, row: r, frame: t.frame, collision: t.collision_type });
                }
            }
        }
    }
    let s = m.sprites.get(world.runner)?;
    let animation = s.animator.as_ref().map(|a| (a.frame_index(), a.elapsed_in_frame())).unwrap_or_default();
    let v = m.views.view(world.view)?;
    let timer = m.timers.find("drain").and_then(|id| m.timers.timer(id)).map(|t| (t.elapsed_seconds, t.tick_count));
    Some(SavedWorld {
        ground,
        position: s.position(),
        velocity: s.movement.velocity(),
        acceleration: s.movement.acceleration(),
        frame: s.frame(),
        animation,
        camera: (v.camera().position_px(), v.viewport().zoom()),
        boxes: layer.show_collision_boxes(),
        timer,
        best: m.values.get(&best_key(), 0.0),
        counters: (game.jumps, game.coins),
        time: engine.time(),
    })
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/pages/save_restore.rs
/// Saves the host's game (the value bag first gets the runner's x as the "best distance").
pub fn save_host(host: &GameHost) -> Option<SavedWorld> {
    host.with_game(|g: &mut ScenesGame, e| {
        if let Some(x) = g.world.and_then(|w| e.managers.sprites.get(w.runner)).map(|s| s.position().x) {
            let best = e.managers.values.get(&save_restore::best_key(), 0.0).max(x);
            e.managers.values.set(&save_restore::best_key(), best);
        }
        save_restore::save(g, e)
    })
    .flatten()
}
```

**Watch for.**
- Assets are never part of a save: load them again as at first.
- The sample keeps the save in a page signal; serializing it (JSON) and storing it is the
  application's part (AGENT-README, SAVING A GAME, points at local storage through web-sys's
  `Storage`, every access guarded).

**See also.** "Restore a save into a fresh engine with public setters"; "Keep settings and high
scores in local storage behind the game crate's storage seam" (a guarded store to keep it in).

### Restore a save into a fresh engine with public setters

**When you want this.** Continue a saved game, or load a checkpoint, in a new engine and game.

**The shape.** A new host made with `with_game_factory`: the factory builds the world with the
same calls in the same order (so ids come out the same), then sets every saved value back:
tiles, sprite position, velocity, acceleration, frame, animator index and time in frame,
camera position, zoom, timer elapsed and tick count, the value bag, and `engine.set_time`.
`collisions.forget_motion(Sprite(id))` after placing the sprite. The page reads the restored
game back and compares, then `start_now()` (the player had started before).

**Code.**

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/games/save_restore.rs
/// Makes a FRESH game over a fresh engine and puts the saved state back (public setters only). The world is built
/// the same way as at first (the assets are not part of a save: the game loads them again), then every saved value
/// is set.
pub fn restore(engine: &mut Engine, saved: &SavedWorld) -> ScenesGame {
    let mut game = ScenesGame::default();
    let Some(frames) = scenes::load_sheet(engine) else { return game };
    let Some(world) = scenes::build_world(engine, frames) else { return game };
    add_extras(engine);
    apply(engine, world, saved);
    game.world = Some(world);
    game.jumps = saved.counters.0;
    game.coins = saved.counters.1;
    game
}

fn apply(engine: &mut Engine, world: World, saved: &SavedWorld) {
    let m = &mut engine.managers;
    if let Some(layer) = m.scenes.layer_mut(world.ground) {
        // Every cell from the save (a cell the save does not hold is empty).
        for c in 0..scenes::COLUMNS {
            for r in 0..scenes::ROWS {
                if let Some(t) = layer.tile_mut(c, r) {
                    t.frame = None;
                    t.collision_type = TileCollisionType::None;
                }
            }
        }
        for t in &saved.ground {
            if let Some(tile) = layer.tile_mut(t.column, t.row) {
                tile.frame = t.frame;
                tile.collision_type = t.collision;
            }
        }
        layer.set_show_collision_boxes(saved.boxes);
    }
    if let Some(s) = m.sprites.get_mut(world.runner) {
        let _ = s.set_position(saved.position);
        s.movement.set_velocity(saved.velocity);
        s.movement.set_acceleration(saved.acceleration);
        s.set_frame(saved.frame);
        if let Some(a) = s.animator.as_mut() {
            a.set_frame_index(saved.animation.0);
            a.set_elapsed_in_frame(saved.animation.1);
        }
    }
    m.collisions.forget_motion(codebrix_gameengine::collision::ColliderOwner::Sprite(world.runner));
    if let Some(v) = m.views.view_mut(world.view) {
        v.camera_mut().set_position_px(saved.camera.0);
        v.viewport_mut().snap_zoom(saved.camera.1);
    }
    if let (Some((elapsed, ticks)), Some(id)) = (saved.timer, m.timers.find("drain")) {
        if let Some(t) = m.timers.timer_mut(id) {
            t.elapsed_seconds = elapsed;
            t.tick_count = ticks;
        }
    }
    m.values.set(&best_key(), saved.best);
    engine.set_time(saved.time);
}
```

```rust
// From CodeBrix.WebPlatform.GameEngine/samples/GameEngineDemo/frontend/src/pages/save_restore.rs
/// Restores a save into a FRESH host; the host and what differs between the save and the restored game read back.
pub fn restore_host(demo: &Demo, saved: &SavedWorld) -> (GameHost, Vec<String>) {
    let saved2 = saved.clone();
    let host = GameHost::with_game_factory(scenes::configuration(), demo.host_options(), move |e| save_restore::restore(e, &saved2));
    let back = host.with_game(|g: &mut ScenesGame, e| save_restore::save(g, e)).flatten();
    let differences = match back {
        Some(b) => save_restore::differences(saved, &b),
        None => vec!["nothing to read back".to_string()],
    };
    // The player had started the game before: the restored one runs at once.
    host.start_now();
    (host, differences)
}
```

**Watch for.**
- Without `forget_motion` the collision sweep treats the jump to the saved place as a fast
  move and stops the sprite at the first wall on the way (COMMON PITFALLS).
- For music, `play(..)` then `seek(..)`; for a running duck, `restore_duck` (AGENT-README).

**See also.** "Show a different game host in the same place by keying the canvas" in
BLUEPRINTS-GameHostingAndLoop.md (how the page shows the restored host).
