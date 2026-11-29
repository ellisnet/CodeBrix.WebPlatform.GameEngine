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
